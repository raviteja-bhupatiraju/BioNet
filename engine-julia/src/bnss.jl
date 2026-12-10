# BNSS-1 primitives (plan section 5.2). Bit-exact with bionet-ref.

const GAMMA = 0x9e3779b97f4a7c15

@inline function mix64(z::UInt64)
    z = (z ⊻ (z >> 30)) * 0xbf58476d1ce4e5b9
    z = (z ⊻ (z >> 27)) * 0x94d049bb133111eb
    return z ⊻ (z >> 31)
end
@inline sm64_at(s::UInt64, i::UInt64) = mix64(s + GAMMA * (i + one(UInt64)))
sm64_at(s::Integer, i::Integer) = sm64_at(UInt64(s), UInt64(i))

function fnv1a64(bytes)::UInt64   # bytes: AbstractVector{UInt8}
    h = 0xcbf29ce484222325
    for b in bytes
        h = (h ⊻ UInt64(b)) * 0x00000100000001b3
    end
    return h
end

stream_key(seed::UInt64, name::String) = sm64_at(seed, fnv1a64(codeunits(name)))
stream_key(seed::Integer, name::String) = stream_key(UInt64(seed), name)

@inline uniform_index(x::UInt64, n::UInt32) = UInt32(((x >> 32) * UInt64(n)) >> 32)
uniform_index(x::Integer, n::Integer) = uniform_index(UInt64(x), UInt32(n))

@inline u53(x::UInt64) = Float64(x >> 11) * reinterpret(Float64, 0x3CA0000000000000)

@inline function round_ties_away(x::Float64)::Int64
    a = x < 0.0 ? -x : x
    t = unsafe_trunc(Int64, a)        # caller guarantees finite and |x| < 2^62
    fr = a - Float64(t)
    if fr >= 0.5
        t += 1
    end
    return x < 0.0 ? -t : t
end

@inline bn_clamp(x::Float64, lo::Float64, hi::Float64) = x < lo ? lo : (x > hi ? hi : x)

struct ExpDomainError <: Exception
    x::Float64
end
Base.showerror(io::IO, e::ExpDomainError) = print(io, "bn_exp argument ", e.x, " outside [-700, 700]")

const LOG2E = reinterpret(Float64, 0x3FF71547652B82FE)
const LN2_HI = reinterpret(Float64, 0x3FE62E42FEE00000)
const LN2_LO = reinterpret(Float64, 0x3DEA39EF35793C76)
const EXP_C = (reinterpret(Float64, 0x3FF0000000000000), reinterpret(Float64, 0x3FF0000000000000),
    reinterpret(Float64, 0x3FE0000000000000), reinterpret(Float64, 0x3FC5555555555555),
    reinterpret(Float64, 0x3FA5555555555555), reinterpret(Float64, 0x3F81111111111111),
    reinterpret(Float64, 0x3F56C16C16C16C17), reinterpret(Float64, 0x3F2A01A01A01A01A),
    reinterpret(Float64, 0x3EFA01A01A01A01A), reinterpret(Float64, 0x3EC71DE3A556C734),
    reinterpret(Float64, 0x3E927E4FB7789F5C), reinterpret(Float64, 0x3E5AE64567F544E4),
    reinterpret(Float64, 0x3E21EED8EFF8D898), reinterpret(Float64, 0x3DE6124613A86D09))

function bn_exp(x::Float64)::Float64
    (-700.0 <= x && x <= 700.0) || throw(ExpDomainError(x))   # NaN fails too
    k = round_ties_away(x * LOG2E)
    kf = Float64(k)
    r = (x - kf * LN2_HI) - kf * LN2_LO
    p = EXP_C[14]
    for i in 13:-1:1
        p = p * r + EXP_C[i]          # two roundings, never fused
    end
    return p * reinterpret(Float64, UInt64(k + 1023) << 52)
end
