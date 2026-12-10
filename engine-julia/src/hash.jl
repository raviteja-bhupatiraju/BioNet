# State hash (BNSS-1 3.9 extended for generated parts, plan 14.1) and spikes hash (3.10).

mutable struct Fnv
    h::UInt64
end
Fnv() = Fnv(0xcbf29ce484222325)

@inline function feed!(f::Fnv, x::UInt64)
    h = f.h
    for s in 0:8:56
        h = (h ⊻ ((x >> s) & 0xff)) * 0x00000100000001b3
    end
    f.h = h
    return nothing
end
@inline function feed!(f::Fnv, x::UInt32)
    h = f.h
    for s in 0:8:24
        h = (h ⊻ UInt64((x >> s) & 0xff)) * 0x00000100000001b3
    end
    f.h = h
    return nothing
end
@inline feed!(f::Fnv, x::Float64) = feed!(f, reinterpret(UInt64, x))
@inline feed!(f::Fnv, x::Int32) = feed!(f, reinterpret(UInt32, x))
@inline feed!(f::Fnv, x::Int64) = feed!(f, reinterpret(UInt64, x))

function feed_matrix!(f::Fnv, shards::Vector{Matrix{Float64}})
    isempty(shards) && return nothing
    for c in 1:size(shards[1], 2)
        for k in eachindex(shards)
            S = shards[k]
            for r in 1:size(S, 1)
                feed!(f, S[r, c])
            end
        end
    end
    return nothing
end
function feed_R!(f::Fnv, R::Vector{Vector{Int32}})
    for k in eachindex(R)
        for x in R[k]
            feed!(f, x)
        end
    end
    return nothing
end

function hash_pop!(f::Fnv, p::LifPop)
    for x in p.v
        feed!(f, x)
    end
    for x in p.refr
        feed!(f, x)
    end
    return nothing
end
hash_pop!(f::Fnv, p::PoissonPop) = nothing
function hash_pop!(f::Fnv, p::CablePop)
    for a in cable_arrays(p.st), x in a
        feed!(f, x)
    end
    return nothing
end
function hash_pop!(f::Fnv, p::GenPop)
    feed_matrix!(f, p.S)
    feed_R!(f, p.R)
    return nothing
end
function hash_proj!(f::Fnv, q::BuiltinProj)
    for x in q.g
        feed!(f, x)
    end
    for x in q.ring
        feed!(f, x)
    end
    for x in q.w
        feed!(f, x)
    end
    if q.stdp
        for x in q.x_pre
            feed!(f, x)
        end
        for x in q.y_post
            feed!(f, x)
        end
    end
    return nothing
end
function hash_proj!(f::Fnv, q::GenProj)
    feed_matrix!(f, q.G)
    feed_R!(f, q.R)
    return nothing
end

function _pop_hist(p::AbstractPop)
    return p.hist
end

function state_hash(sim::Sim)::UInt64
    sync_host!(sim)
    f = Fnv()
    feed!(f, UInt64(sim.n))
    for p in sim.pops
        hash_pop!(f, p)
    end
    for q in sim.projs
        hash_proj!(f, q)
    end
    for pi in sim.hist_pops
        h = sim.pops[pi].hist::SpikeHist
        feed!(f, UInt32(h.D))
        for q in 1:h.D
            feed!(f, h.step[q])
            feed!(f, UInt32(h.cnt[q]))
            for m in 1:h.cnt[q]
                feed!(f, UInt32(h.buf[m, q] - 1))
            end
        end
    end
    return f.h
end

# record: iterable of (step, pop0, neuron0) tuples (0-based)
function spikes_hash(record)::UInt64
    f = Fnv()
    for (s, p, j) in record
        feed!(f, UInt64(s))
        feed!(f, UInt32(p))
        feed!(f, UInt32(j))
    end
    return f.h
end
