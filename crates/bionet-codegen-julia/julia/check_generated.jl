# Checks generated BioNet component modules against analytic solutions.
# Usage: julia --startup-file=no check_generated.jl <dir with emitted .jl files>
# The script may use include/println; generated code may not.
using Test

function load(path)
    host = Module(:Host)
    Base.include(host, path)
    # bindings created by the include are newer than this function's world age
    nm = only(filter(n -> startswith(String(n), "BN_"), Base.invokelatest(names, host; all=true)))
    return Base.invokelatest(getglobal, host, nm)
end

# --- function-barrier helpers (module functions arrive as arguments) ---------------------------

measure(f::F, args...) where {F} = (f(args...); @allocated f(args...))
infer_check(f::F, args...) where {F} = (Test.@inferred f(args...))

# Subthreshold LIF vs the analytic solution. Returns (max error over all steps and instances,
# error at the final step for instance 1, total spikes).
function lif_run(step!::F1, init!::F2, S, R, p, X, SPK, nspk, I::Vector{Float64}, dt::Float64, nsteps::Int, cm::Float64) where {F1,F2}
    init!(S, R, p)
    for j in eachindex(I)
        X[j, 1] = I[j]
    end
    tau, vr = p[1], p[2]
    v0 = vr
    maxerr = 0.0
    finalerr = 0.0
    nsp = 0
    for k in 1:nsteps
        step!(S, R, p, X, SPK, nspk, (k - 1) * dt, dt)
        nsp += nspk[1]
        for j in eachindex(I)
            vinf = vr + tau * I[j] / cm
            ve = vinf + (v0 - vinf) * exp(-k * dt / tau)
            e = abs(S[j, 1] - ve)
            maxerr = max(maxerr, e)
            j == 1 && (finalerr = e)
        end
    end
    return maxerr, finalerr, nsp
end

# Suprathreshold LIF: spike step indices and exactness of the clamped reset value.
function lif_spikes(step!::F1, init!::F2, S, R, p, X, SPK, nspk, I::Float64, dt::Float64, nsteps::Int, nref::Int) where {F1,F2}
    init!(S, R, p)
    X[1, 1] = I
    vreset = p[3]
    steps = Int[]
    reset_ok = true
    last = 0
    for k in 1:nsteps
        step!(S, R, p, X, SPK, nspk, (k - 1) * dt, dt)
        if nspk[1] == 1
            push!(steps, k)
            last = k
            SPK[1, 1] == 1 || (reset_ok = false)
        end
        if last > 0 && k - last <= nref && S[1, 1] != vreset
            reset_ok = false
        end
    end
    return steps, reset_ok
end

function exp_cond_run(step!::F1, init!::F2, on_pre!::F3, S, R, p, X, SPK, nspk, dt::Float64) where {F1,F2,F3}
    init!(S, R, p)
    on_pre!(S, R, p, X, 1, 0.0, dt)
    tau = p[1]
    w = p[2]
    maxrel = 0.0
    inactive = true
    for k in 1:100
        step!(S, R, p, X, SPK, nspk, (k - 1) * dt, dt)
        g = w * exp(-k * dt / tau)
        maxrel = max(maxrel, abs(S[1, 1] - g) / g)
        S[2, 1] == 0.0 || (inactive = false)
    end
    # linearity: a second on_pre! on instance 1 after step 50
    init!(S, R, p)
    on_pre!(S, R, p, X, 1, 0.0, dt)
    maxrel2 = 0.0
    for k in 1:100
        step!(S, R, p, X, SPK, nspk, (k - 1) * dt, dt)
        if k == 50
            on_pre!(S, R, p, X, 1, k * dt, dt)
        end
        if k >= 50
            g = w * exp(-k * dt / tau) + w * exp(-(k - 50) * dt / tau)
            maxrel2 = max(maxrel2, abs(S[1, 1] - g) / g)
        end
    end
    return maxrel, maxrel2, inactive
end

function izh_run(step!::F1, init!::F2, S, R, p, X, SPK, nspk, I::Float64, dt::Float64, nsteps::Int) where {F1,F2}
    init!(S, R, p)
    X[1, 1] = I
    steps = Int[]
    ok = true
    for k in 1:nsteps
        step!(S, R, p, X, SPK, nspk, (k - 1) * dt, dt)
        if nspk[1] == 1
            push!(steps, k)
            S[1, 1] == -65.0 || (ok = false)
        end
        (isnan(S[1, 1]) || isnan(S[1, 2])) && (ok = false)
    end
    return steps, ok
end

# --- CONTRACT A1: counter-based RNG, idx/pop_size, sin/cos -------------------------------------

# Independent reference of loader contract 0.9 (BNSS-1 SplitMix64, refengine 3.3).
ref_mix64(z::UInt64) = (z = (z ⊻ (z >> 30)) * 0xbf58476d1ce4e5b9; z = (z ⊻ (z >> 27)) * 0x94d049bb133111eb; z ⊻ (z >> 31))
ref_sm64(s::UInt64, i::UInt64) = ref_mix64(s + 0x9e3779b97f4a7c15 * (i + UInt64(1)))
ref_u53(x::UInt64) = Float64(x >> 11) / 2.0^53
ref_bits(seed::Float64) = reinterpret(UInt64, seed == 0.0 ? 0.0 : seed)
ref_ksite(seed, site) = ref_sm64(ref_bits(seed), UInt64(site))
ref_uniform(seed, site, j, n) = ref_u53(ref_sm64(ref_sm64(ref_ksite(seed, site), UInt64(j)), reinterpret(UInt64, Int64(n))))
ref_shared(seed, site, n) = ref_u53(ref_sm64(ref_ksite(seed, site), reinterpret(UInt64, Int64(n))))
function ref_normal(seed, site, j, n)
    k = ref_sm64(ref_ksite(seed, site), UInt64(j))
    u1 = (Float64(ref_sm64(k, reinterpret(UInt64, Int64(2n))) >> 11) + 0.5) / 2.0^53
    u2 = ref_u53(ref_sm64(k, reinterpret(UInt64, Int64(2n + 1))))
    return sqrt(-2.0 * log(u1)) * cos(6.283185307179586 * u2)
end

# engine-julia chunk_bounds
chunk_bounds(n::Int, P::Int) = ([div((k - 1) * n, P) + 1 for k in 1:P], [div(k * n, P) for k in 1:P])

# Runs nsteps on N instances split into P chunks like the engine, with the context methods
# (or the legacy methods when legacy = true, P = 1). Returns (S, spikes per step as global 1-based indices).
function run_chunked(init!::F1, step!::F2, NS::Int, NIN::Int, NSPKOUT::Int, p::Vector{Float64}, N::Int, P::Int,
                     nsteps::Int, dt::Float64, xval::Float64; legacy::Bool = false) where {F1,F2}
    lo, hi = chunk_bounds(N, P)
    rows = [hi[k] - lo[k] + 1 for k in 1:P]
    Ss = [zeros(rows[k], NS) for k in 1:P]
    Rs = [zeros(Int32, rows[k]) for k in 1:P]
    Xs = [fill(xval, rows[k], NIN) for k in 1:P]
    SPKs = [zeros(Int32, rows[k], NSPKOUT) for k in 1:P]
    nspks = [zeros(Int, NSPKOUT) for k in 1:P]
    for k in 1:P
        legacy ? init!(Ss[k], Rs[k], p) : init!(Ss[k], Rs[k], p, lo[k] - 1, N)
    end
    spikes = Vector{Vector{Int}}()
    for n in 0:nsteps-1
        t = Float64(n) * dt
        merged = Int[]
        for k in 1:P
            if legacy
                step!(Ss[k], Rs[k], p, Xs[k], SPKs[k], nspks[k], t, dt)
            else
                step!(Ss[k], Rs[k], p, Xs[k], SPKs[k], nspks[k], t, dt, lo[k] - 1, N, n)
            end
            for m in 1:nspks[k][1]
                push!(merged, lo[k] - 1 + Int(SPKs[k][m, 1]))
            end
        end
        push!(spikes, merged)
    end
    return reduce(vcat, Ss), spikes
end

bits(A) = reinterpret(UInt64, vec(copy(A)))

# rng_events statistics over N instances x nsteps steps, and bit checks against the reference.
function rng_stats(step!::F1, init!::F2, S, R, p, X, SPK, nspk, dt::Float64, nsteps::Int, freq::Float64) where {F1,F2}
    N = size(S, 1)
    init!(S, R, p)
    seed = p[1]
    key_ok = true
    for j in 0:N-1
        S[j + 1, 1] == Float64(j) || (key_ok = false)
        S[j + 1, 2] == Float64(N) || (key_ok = false)
        S[j + 1, 3] === ref_uniform(seed, 0, j, -1) || (key_ok = false)
    end
    su = 0.0; umin = 1.0; umax = 0.0; sz = 0.0; szz = 0.0; nsp = 0
    shared_equal = true; shared_vals = Float64[]; trig_ok = true
    for n in 0:nsteps-1
        t = Float64(n) * dt
        step!(S, R, p, X, SPK, nspk, t, dt)
        nsp += nspk[1]
        te = t + dt
        for i in 1:N
            u = S[i, 4]; z = S[i, 5]
            su += u; umin = min(umin, u); umax = max(umax, u)
            sz += z; szz += z * z
            S[i, 6] === S[1, 6] || (shared_equal = false)
            S[i, 7] === sin(freq * te) || (trig_ok = false)
            S[i, 8] === cos(freq * te) || (trig_ok = false)
        end
        push!(shared_vals, S[1, 6])
        if n < 5 || n == nsteps - 1
            for j in (0, 1, N - 1)
                S[j + 1, 4] === ref_uniform(seed, 1, j, n) || (key_ok = false)
                S[j + 1, 5] === ref_normal(seed, 2, j, n) || (key_ok = false)
            end
            S[1, 6] === ref_shared(seed, 3, n) || (key_ok = false)
        end
    end
    M = N * nsteps
    zmean = sz / M
    return (umean = su / M, umin = umin, umax = umax, zmean = zmean, zvar = szz / M - zmean^2, nsp = nsp,
            shared_equal = shared_equal, shared_distinct = length(unique(shared_vals)), trig_ok = trig_ok, key_ok = key_ok)
end

# --- driver -----------------------------------------------------------------------------------

const dir = ARGS[1]
const SOLVERS = Dict("lif_exact_linear" => :exact_linear, "lif_exp_euler" => :exp_euler, "lif_euler" => :euler,
    "lif_rk4" => :rk4, "exp_cond" => :exact_linear, "izh_rk4" => :rk4, "izh_euler" => :euler, "izh_exp_euler" => :exp_euler,
    "rng_events" => :euler, "noisy_lif" => :exp_euler, "noisy_lif_rk4" => :rk4,
    "stdp_add" => :exact_linear, "stdp_curr" => :exact_linear)
const TOL = Dict("lif_exact_linear" => 1e-9, "lif_exp_euler" => 1e-9, "lif_rk4" => 1e-8, "lif_euler" => 0.05)

mods = Dict{String,Module}()
for name in keys(SOLVERS)
    mods[name] = load(joinpath(dir, name * ".jl"))
end

@testset "bionet codegen" begin
    @testset "interface + allocation: $name" for name in sort(collect(keys(mods)))
        M = mods[name]
        @test M.NSTATE == length(M.STATE_NAMES)
        @test length(M.default_params()) == M.NLIVE
        @test eltype(M.default_params()) == Float64
        @test M.SOLVER == SOLVERS[name]
        b = Base.invokelatest(M.alloc_buffers, 4)
        @test size(b.S) == (4, M.NSTATE) && eltype(b.S) == Float64
        @test size(b.R) == (4,) && eltype(b.R) == Int32
        @test size(b.X) == (4, M.NIN) && eltype(b.X) == Float64
        @test size(b.SPK) == (4, M.NSPKOUT) && eltype(b.SPK) == Int32
        @test size(b.nspk) == (M.NSPKOUT,) && eltype(b.nspk) == Int
        p = Base.invokelatest(M.default_params)
        Base.invokelatest(M.init!, b.S, b.R, p)
        args = (b.S, b.R, p, b.X, b.SPK, b.nspk, 0.0, 0.1)
        @test Base.invokelatest(measure, M.step!, args...) == 0
        @test Base.invokelatest(measure, M.init!, b.S, b.R, p) == 0
        @test Base.invokelatest(measure, M.on_pre!, b.S, b.R, p, b.X, 1, 0.0, 0.1) == 0
        @test Base.invokelatest(infer_check, M.step!, args...) === nothing
        @test_throws DimensionMismatch Base.invokelatest(M.step!, b.S, b.R, zeros(Float64, M.NLIVE + 1), b.X, b.SPK, b.nspk, 0.0, 0.1)
    end

    @testset "LIF subthreshold vs analytic: $name" for name in ["lif_exact_linear", "lif_exp_euler", "lif_rk4", "lif_euler"]
        M = mods[name]
        b = Base.invokelatest(M.alloc_buffers, 3)
        p = Base.invokelatest(M.default_params)
        maxerr, _, nsp = Base.invokelatest(lif_run, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, [0.0, 100.0, 200.0], 0.1, 1000, only(M.BAKED_PARAM_VALUES))
        println(rpad(name, 18), "max err = ", maxerr, " mV (tol ", TOL[name], ")")
        @test maxerr <= TOL[name]
        @test nsp == 0
    end

    @testset "convergence order" begin
        function errs(M, dts, T)
            b = Base.invokelatest(M.alloc_buffers, 1)
            p = Base.invokelatest(M.default_params)
            [Base.invokelatest(lif_run, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, [200.0], dt, round(Int, T / dt), only(M.BAKED_PARAM_VALUES))[2] for dt in dts]
        end
        orders(e) = [log2(e[i] / e[i+1]) for i in 1:length(e)-1]
        eE = errs(mods["lif_euler"], (0.4, 0.2, 0.1, 0.05), 20.0)
        oE = orders(eE)
        println("euler orders = ", oE)
        @test all(o -> 0.9 <= o <= 1.1, oE)
        eR = errs(mods["lif_rk4"], (1.6, 0.8, 0.4, 0.2), 32.0)
        oR = orders(eR)
        println("rk4 orders   = ", oR)
        @test all(o -> 3.7 <= o <= 4.3, oR)
        eX = errs(mods["lif_exact_linear"], (0.4, 0.2, 0.1, 0.05), 20.0)
        println("exact_linear final errors = ", eX)
        @test all(e -> e <= 1e-10, eX)
    end

    @testset "LIF spiking / refractory" begin
        M = mods["lif_exact_linear"]
        b = Base.invokelatest(M.alloc_buffers, 1)
        p = Base.invokelatest(M.default_params)
        dt = 0.1
        steps, reset_ok = Base.invokelatest(lif_spikes, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, 500.0, dt, 2000, round(Int, p[5] / dt))
        tau, vr, vreset, vth, tref = p[1], p[2], p[3], p[4], p[5]
        vinf = vr + tau * 500.0 / only(M.BAKED_PARAM_VALUES)
        k1 = ceil(Int, tau * log((vinf - vr) / (vinf - vth)) / dt)
        isi = round(Int, tref / dt) + ceil(Int, tau * log((vinf - vreset) / (vinf - vth)) / dt)
        println("spike steps: first = ", steps[1], " (expected ", k1, "), ISI steps = ", unique(diff(steps)), " (expected ", isi, ")")
        # continuous ISI = t_ref + tau*log(35/20) = 13.19 ms; 132 steps * 0.1 = 13.2 ms (dt quantization)
        @test steps[1] == k1
        @test all(==(isi), diff(steps))
        @test length(steps) >= 10
        @test reset_ok
    end

    @testset "exp_cond" begin
        M = mods["exp_cond"]
        @test M.OUT_PORT_STATE_COLS == (1,)
        b = Base.invokelatest(M.alloc_buffers, 2)
        p = Base.invokelatest(M.default_params)
        r1, r2, inactive = Base.invokelatest(exp_cond_run, M.step!, M.init!, M.on_pre!, b.S, b.R, p, b.X, b.SPK, b.nspk, 0.1)
        println(rpad("exp_cond", 18), "max rel err = ", r1, ", linearity rel err = ", r2)
        @test r1 <= 1e-12
        @test r2 <= 1e-12
        @test inactive
    end

    @testset "izh: $name" for name in ["izh_rk4", "izh_euler", "izh_exp_euler"]
        M = mods[name]
        b = Base.invokelatest(M.alloc_buffers, 1)
        p = Base.invokelatest(M.default_params)
        steps, ok = Base.invokelatest(izh_run, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, 10.0, 0.1, 2000)
        println(rpad(name, 18), "spikes = ", length(steps), ", first at ", steps[1] * 0.1, " ms")
        @test length(steps) >= 3
        @test ok
        if name == "izh_rk4"
            steps2, ok2 = Base.invokelatest(izh_run, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, 10.0, 0.025, 8000)
            d = abs(steps[1] * 0.1 - steps2[1] * 0.025)
            println("izh_rk4 first spike dt=0.1 vs dt=0.025 differ by ", d, " ms")
            @test ok2
            @test d <= 1.0
        end
    end

    @testset "A1: reference SplitMix64 vectors (refengine 3.3)" begin
        @test [ref_sm64(UInt64(0), UInt64(i)) for i in 0:3] == [0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC]
        @test [ref_sm64(UInt64(1234567), UInt64(i)) for i in 0:1] == [0x599ED017FB08FC85, 0x2C73F08458540FA5]
        M = mods["rng_events"]
        @test Base.invokelatest(M._sm64, UInt64(1234567), UInt64(2)) == 0x883EBCE5A3F27C77
        @test Base.invokelatest(M._mix64, UInt64(1)) == 0x5692161D100B05E5
        @test Base.invokelatest(M._u53, typemax(UInt64)) < 1.0
        @test Base.invokelatest(M._rand_uniform, 7.0, 1, 5, 9) === ref_uniform(7.0, 1, 5, 9)
        @test Base.invokelatest(M._rand_uniform, -0.0, 1, 5, 9) === Base.invokelatest(M._rand_uniform, 0.0, 1, 5, 9)
        @test Base.invokelatest(M._rand_uniform, 7.0, 1, 5, 9) != Base.invokelatest(M._rand_uniform, 8.0, 1, 5, 9)
    end

    @testset "A1: context methods, allocation and inference: $name" for name in ["rng_events", "noisy_lif", "noisy_lif_rk4"]
        M = mods[name]
        @test M.HAS_CTX_ARGS === true
        b = Base.invokelatest(M.alloc_buffers, 5)
        p = Base.invokelatest(M.default_params)
        Base.invokelatest(M.init!, b.S, b.R, p, 3, 8)
        args = (b.S, b.R, p, b.X, b.SPK, b.nspk, 0.3, 0.1, 3, 8, 3)
        @test Base.invokelatest(measure, M.step!, args...) == 0
        @test Base.invokelatest(measure, M.init!, b.S, b.R, p, 3, 8) == 0
        @test Base.invokelatest(measure, M.on_pre!, b.S, b.R, p, b.X, 1, 0.3, 0.1, 3, 8, 3) == 0
        @test Base.invokelatest(measure, M.step!, b.S, b.R, p, b.X, b.SPK, b.nspk, 0.3, 0.1) == 0
        @test Base.invokelatest(infer_check, M.step!, args...) === nothing
        @test Base.invokelatest(infer_check, M.init!, b.S, b.R, p, 3, 8) === nothing
        # instance rows must fit in the population
        @test_throws DimensionMismatch Base.invokelatest(M.step!, b.S, b.R, p, b.X, b.SPK, b.nspk, 0.3, 0.1, 4, 8, 3)
        @test_throws DimensionMismatch Base.invokelatest(M.init!, b.S, b.R, p, -1, 8)
    end

    @testset "A4: plasticity on_post!, allocation and inference: $name" for name in ["stdp_add", "stdp_curr"]
        M = mods[name]
        @test M.HAS_ON_PRE && M.HAS_ON_POST && M.NSPKOUT == 0 && M.NSPKIN == 0 && "w" in M.STATE_NAMES
        b = Base.invokelatest(M.alloc_buffers, 6)
        p = Base.invokelatest(M.default_params)
        ctx = isdefined(M, :HAS_CTX_ARGS) ? (2, 9, 4) : ()
        Base.invokelatest(M.init!, b.S, b.R, p, ctx[1:min(2, length(ctx))]...)
        @test Base.invokelatest(measure, M.on_post!, b.S, b.R, p, b.X, 2, 0.5, 0.1, ctx...) == 0
        @test Base.invokelatest(measure, M.on_pre!, b.S, b.R, p, b.X, 3, 0.5, 0.1, ctx...) == 0
        @test Base.invokelatest(measure, M.step!, b.S, b.R, p, b.X, b.SPK, b.nspk, 0.5, 0.1, ctx...) == 0
        @test Base.invokelatest(infer_check, M.on_post!, b.S, b.R, p, b.X, 2, 0.5, 0.1, ctx...) === nothing
        @test Base.invokelatest(infer_check, M.on_pre!, b.S, b.R, p, b.X, 3, 0.5, 0.1, ctx...) === nothing
    end

    @testset "A4: stdp_add pair rule" begin
        M = mods["stdp_add"]
        b = Base.invokelatest(M.alloc_buffers, 1)
        p = Base.invokelatest(M.default_params)
        Base.invokelatest(M.init!, b.S, b.R, p)
        Base.invokelatest(M.on_pre!, b.S, b.R, p, b.X, 1, 1.0, 0.1)        # pre arrival: x = 1
        Base.invokelatest(M.step!, b.S, b.R, p, b.X, b.SPK, b.nspk, 1.0, 0.1)
        Base.invokelatest(M.on_post!, b.S, b.R, p, b.X, 1, 1.1, 0.1)       # post: w += a_plus * x
        @test b.S[1, 1] ≈ 2.0 + 0.01 * exp((-1.0 / 20.0) * 0.1) rtol = 1e-15
        Base.invokelatest(M.on_pre!, b.S, b.R, p, b.X, 1, 1.1, 0.1)        # same-step post is not paired
        @test b.S[1, 1] ≈ 2.0 + 0.01 * exp((-1.0 / 20.0) * 0.1) rtol = 1e-15
        @test b.S[1, 4] == 1.1
    end

    @testset "A1: rng statistics, keying, sin/cos" begin
        M = mods["rng_events"]
        N, nsteps, dt = 1000, 1000, 0.1
        b = Base.invokelatest(M.alloc_buffers, N)
        p = Base.invokelatest(M.default_params)
        r = Base.invokelatest(rng_stats, M.step!, M.init!, b.S, b.R, p, b.X, b.SPK, b.nspk, dt, nsteps, only(M.BAKED_PARAM_VALUES))
        println("rng: uniform mean = ", r.umean, " [", r.umin, ", ", r.umax, "], normal mean = ", r.zmean, " var = ", r.zvar, ", spikes = ", r.nsp)
        @test abs(r.umean - 0.5) <= 0.002
        @test 0.0 <= r.umin && r.umax < 1.0
        @test abs(r.zmean) <= 0.005
        @test abs(r.zvar - 1.0) <= 0.01
        expect = N * nsteps * p[2] * dt          # Bernoulli rate 0.05/ms, p = 0.005 per step
        @test abs(r.nsp - expect) <= 4 * sqrt(expect)
        @test r.shared_equal
        @test r.shared_distinct == nsteps
        @test r.trig_ok
        @test r.key_ok
    end

    @testset "A1: bit-identical across chunkings 1/3/7 and legacy: $name" for name in ["rng_events", "noisy_lif", "noisy_lif_rk4"]
        M = mods[name]
        N, nsteps, dt = 37, 400, 0.1
        xval = M.NIN == 0 ? 0.0 : 400.0          # noisy_lif: 400 pA drives spiking
        res = Dict{Tuple{Float64,Int},Any}()
        for seed in (7.0, 8.0), P in (1, 3, 7)
            p = Base.invokelatest(M.default_params)
            p[1] = seed
            res[(seed, P)] = Base.invokelatest(run_chunked, M.init!, M.step!, M.NSTATE, M.NIN, M.NSPKOUT, p, N, P, nsteps, dt, xval)
        end
        for seed in (7.0, 8.0), P in (3, 7)
            @test bits(res[(seed, P)][1]) == bits(res[(seed, 1)][1])
            @test res[(seed, P)][2] == res[(seed, 1)][2]
        end
        nsp = sum(length, res[(7.0, 1)][2])
        println(rpad(name, 18), "spikes over ", nsteps, " steps x ", N, " = ", nsp)
        @test nsp > 0
        @test bits(res[(7.0, 1)][1]) != bits(res[(8.0, 1)][1])
        p = Base.invokelatest(M.default_params)
        p[1] = 7.0
        leg = Base.invokelatest(run_chunked, M.init!, M.step!, M.NSTATE, M.NIN, M.NSPKOUT, p, N, 1, nsteps, dt, xval; legacy = true)
        @test bits(leg[1]) == bits(res[(7.0, 1)][1])
        @test leg[2] == res[(7.0, 1)][2]
    end

    @testset "A1: noisy_lif instance structure" begin
        M = mods["noisy_lif"]
        N = 16
        b = Base.invokelatest(M.alloc_buffers, N)
        p = Base.invokelatest(M.default_params)
        Base.invokelatest(M.init!, b.S, b.R, p)
        spread, seed, vrest, sigma = M.K_spread, p[1], p[3], p[5]
        @test all(j -> b.S[j + 1, 1] === vrest + spread * Float64(j) + sigma * ref_normal(seed, 0, j, -1), 0:N-1)
        @test all(==(0.0), b.S[:, 2])
        # w (shared drive, hoisted) is identical for every instance after any number of steps
        for n in 0:49
            Base.invokelatest(M.step!, b.S, b.R, p, b.X, b.SPK, b.nspk, n * 0.1, 0.1)
        end
        @test all(==(b.S[1, 2]), b.S[:, 2]) && b.S[1, 2] != 0.0
    end
end
