# bionet.cable intrinsic (docs/plans/l-cable.md §7). Oracles: the book's own matrices (Maida ch. 5-6), built densely
# here and solved by Gaussian elimination, plus closed-form steady states.
using BioNetEngine: CablePop, hines_solve!, cable_topology, add_probe!, set_param!, seek!, checkpoint!, param,
    snapshot_bytes, sim_fingerprint, gpu_structural_reason, maybe_auto_snapshot!

# ---------------------------------------------------------------- helpers

P_(ps...) = Pair{String,Float64}[String(k) => Float64(v) for (k, v) in ps]
seg(K; kw...) = Pair{String,Float64}["seg$(K)_$(k)" => Float64(v) for (k, v) in kw]
inj(J; kw...) = Pair{String,Float64}["inj$(J)_$(k)" => Float64(v) for (k, v) in kw]
cable_sim(dt, n, ps; id = "bionet.cable", kw...) = build(dt, 1, [("c", n, id, ps)], []; kw...)
cpop(sim) = sim.pops[sim.pop_by_id["c"]]::CablePop
cable_alloc(sim, n) = @allocated (for _ in 1:n; BNE.sim_step!(sim); end)

# V of compartments js (1-based) after each step; row 1 = initial state.
function trace(sim, steps, js)
    c = cpop(sim)
    out = zeros(steps + 1, length(js))
    out[1, :] = c.st.v[js]
    for s in 1:steps
        stepsim!(sim)
        out[s + 1, :] = c.st.v[js]
    end
    return out
end

function gauss_solve(A0::Matrix{Float64}, b0::Vector{Float64})
    A = copy(A0); b = copy(b0); n = length(b)
    for k in 1:n
        p = k - 1 + argmax(abs.(A[k:n, k]))
        if p != k
            A[[k, p], :] = A[[p, k], :]
            b[[k, p]] = b[[p, k]]
        end
        for i in (k + 1):n
            A[i, k] == 0.0 && continue
            f = A[i, k] / A[k, k]
            for j in k:n
                A[k, j] == 0.0 || (A[i, j] -= f * A[k, j])
            end
            b[i] -= f * b[k]
        end
    end
    x = zeros(n)
    for i in n:-1:1
        s = b[i]
        for j in (i + 1):n
            s -= A[i, j] * x[j]
        end
        x[i] = s / A[i, i]
    end
    return x
end

# Book HH (Figs. 5.23-5.24), written independently of the engine.
function book_rates(v)
    am = abs(25 - v) < 1e-12 ? 1.0 : (25 - v) / (10 * (exp((25 - v) / 10) - 1))
    an = abs(10 - v) < 1e-12 ? 0.1 : (10 - v) / (100 * (exp((10 - v) / 10) - 1))
    ah = 0.07 * exp(-v / 20); bm = 4 * exp(-v / 18); bh = 1 / (exp((30 - v) / 10) + 1); bn = 0.125 * exp(-v / 80)
    return (1 / (am + bm), 1 / (ah + bh), 1 / (an + bn), am / (am + bm), ah / (ah + bh), an / (an + bn))
end

# Dense compartment model (book 6.11, 6.41, 6.45, 6.47; BCs of Figs. 5.22, 6.20, 6.22-6.24).
mutable struct Dense
    G::Matrix{Float64}; gd::Vector{Float64}; vd::Vector{Float64}; clamp::Dict{Int,Float64}
    area::Vector{Float64}; cm::Vector{Float64}; gna::Vector{Float64}; gk::Vector{Float64}; gl::Vector{Float64}
    V::Vector{Float64}; m::Vector{Float64}; h::Vector{Float64}; n::Vector{Float64}
    s1p::Vector{Float64}; s2p::Vector{Float64}; s1c::Vector{Float64}; s2c::Vector{Float64}
end
function Dense(Lum, aum, rL, nbrs, bcs; cm = ones(length(Lum)), gna = zeros(length(Lum)), gk = zeros(length(Lum)),
               gl = zeros(length(Lum)), V0 = zeros(length(Lum)), scheme = 0, E = (50.0, -77.0, -54.387), vr = -65.0)
    n = length(Lum); L = Lum .* 1e-4; a = aum .* 1e-4
    G = zeros(n, n)
    for i in 1:n, j in nbrs[i]
        G[i, j] = a[i] * a[j]^2 / (rL * L[i] * (a[j]^2 * L[i] + a[i]^2 * L[j])) * 1e3
    end
    gd = vec(sum(G; dims = 2)); vd = zeros(n); clamp = Dict{Int,Float64}()
    for (j, kind, vb) in bcs
        if kind == 1
            clamp[j] = vb
        else
            k = only(nbrs[j])
            kind == 2 ? (gd[j] += G[j, k]; G[j, k] *= 2) : (vd[j] += G[j, k] * vb; G[j, k] = 0.0)
        end
    end
    V = copy(V0)
    for (j, vb) in clamp
        V[j] = vb
    end
    r = [book_rates(x - vr) for x in V]
    d = Dense(G, gd, vd, clamp, 2pi .* a .* L, cm, gna, gk, gl, V, [x[4] for x in r], [x[5] for x in r], [x[6] for x in r],
        zeros(n), zeros(n), zeros(n), zeros(n))
    if scheme == 1
        s1, s2 = dsigma(d, E)
        d.s1p .= s1; d.s1c .= s1; d.s2p .= s2; d.s2c .= s2
    end
    return d
end
function dsigma(d::Dense, E)
    gn = d.gna .* d.m .^ 3 .* d.h; gK = d.gk .* d.n .^ 4
    return gn .+ gK .+ d.gl, gn .* E[1] .+ gK .* E[2] .+ d.gl .* E[3]
end
function dgates!(d::Dense, dt, vr)
    for i in eachindex(d.V)
        tm, th, tn, mi, hi, ni = book_rates(d.V[i] - vr)
        d.m[i] = mi + (d.m[i] - mi) * exp(-dt / tm); d.h[i] = hi + (d.h[i] - hi) * exp(-dt / th)
        d.n[i] = ni + (d.n[i] - ni) * exp(-dt / tn)
    end
end
# One theta step; Ipa0/Ipa1 = injected current (pA) per compartment at t_n and t_{n+1}.
function dstep!(d::Dense, θ, dt, Ipa0, Ipa1; scheme = 0, active = false, E = (50.0, -77.0, -54.387), vr = -65.0)
    n = length(d.V); ϕ = dt ./ d.cm
    i0 = Ipa0 .* 1e-6 ./ d.area; i1 = Ipa1 .* 1e-6 ./ d.area
    if scheme == 0
        active && dgates!(d, dt, vr)
        s1, s2 = active ? dsigma(d, E) : (d.gl, d.gl .* E[3])
        s1p, s2p, s1c, s2c = s1, s2, s1, s2
    else
        s1p, s2p, s1c, s2c = d.s1p, d.s2p, d.s1c, d.s2c
    end
    A = zeros(n, n); b = zeros(n)
    for i in 1:n
        if haskey(d.clamp, i)
            A[i, i] = 1.0; b[i] = d.clamp[i]
            continue
        end
        A[i, i] = 1 + θ * ϕ[i] * (d.gd[i] + s1c[i])
        b[i] = (1 - (1 - θ) * ϕ[i] * (d.gd[i] + s1p[i])) * d.V[i] +
               ϕ[i] * ((1 - θ) * (s2p[i] + i0[i]) + θ * (s2c[i] + i1[i])) + ϕ[i] * d.vd[i]
        for j in 1:n
            d.G[i, j] == 0.0 && continue
            A[i, j] = -θ * ϕ[i] * d.G[i, j]
            b[i] += (1 - θ) * ϕ[i] * d.G[i, j] * d.V[j]
        end
    end
    d.V = gauss_solve(A, b)
    if scheme == 1
        active && dgates!(d, dt, vr)
        d.s1p, d.s2p = d.s1c, d.s2c
        d.s1c, d.s2c = active ? dsigma(d, E) : (d.gl, d.gl .* E[3])
    end
    return d
end
chain(n) = [[j for j in (i - 1, i + 1) if 1 <= j <= n] for i in 1:n]
book_alpha(t, τ) = t >= 0 ? (t / τ) * exp(1 - t / τ) : 0.0
crossing(v, dt; lev = 0.0) = (k = findfirst(>=(lev), v); k === nothing || k == 1 ? NaN : (k - 2 + (lev - v[k - 1]) / (v[k] - v[k - 1])) * dt)

# Passive physiology of Figs. 5.2-5.4, 5.12-5.14, 6.15: a = 2 um, rm = 2 Ohm m2 (gL = 0.05 mS/cm2), rL = 200 Ohm cm.
const PASSIVE = P_("rL" => 200.0, "gL" => 0.05, "e_l" => 0.0, "v_init" => 0.0, "cm" => 1.0)
const LAMBDA_MM = 1.0
v_point(I_pA, x_mm) = I_pA * 1e-12 * 2.0 / (4pi * 2e-6 * 1e-3) * exp(-abs(x_mm) / LAMBDA_MM) * 1e3   # eq. 5.35, mV

# ---------------------------------------------------------------- 1. steady states (Figs. 5.2-5.4)

@testset "steady state: point, two points, uniform segment" begin
    n = 801                                              # -10 .. 10 mm, dx = 25 um, Dirichlet at both ends
    x = [(j - 401) * 0.025 for j in 1:n]
    base = [PASSIVE; P_("theta" => 1.0); seg(1; ncomp = n, len_um = n * 25.0, radius_um = 2.0, bc0 = 1, bc1 = 1)]
    steady(ps; n = n) = (sim = cable_sim(50.0, n, ps); for _ in 1:60; stepsim!(sim); end; copy(cpop(sim).st.v))
    v = steady([base; inj(1; comp = 400, amp = 100.0)])
    near = findall(xx -> abs(xx) <= 3.0, x)
    @test maximum(abs.(v[near] ./ v[401] .- exp.(-abs.(x[near])))) < 0.01
    @test isapprox(v[401], v_point(100.0, 0.0); rtol = 0.01)                         # Vpeak = I R_lambda / 2
    v2 = steady([base; inj(1; comp = 360, amp = 100.0); inj(2; comp = 440, amp = 100.0)])
    ref = [v_point(100.0, xx + 1) + v_point(100.0, xx - 1) for xx in x]          # eq. 5.37
    near4 = findall(xx -> abs(xx) <= 4.0, x)
    @test maximum(abs.(v2[near4] .- ref[near4])) < 0.005 * maximum(ref)
    # uniform injection 1e-7 A/m = 0.1 pA/um over -1..1 mm (eqs. 5.42-5.44): three segments
    ps3 = [PASSIVE; P_("theta" => 1.0, "nseg" => 3); seg(1; ncomp = 360, len_um = 9000.0, radius_um = 2.0, bc0 = 1);
           seg(2; parent = 1, ncomp = 80, len_um = 2000.0, radius_um = 2.0, iline = 0.1);
           seg(3; parent = 2, ncomp = 360, len_um = 9000.0, radius_um = 2.0, bc1 = 1)]
    v3 = steady(ps3; n = 800)
    xs = [-10 + 0.0125 + 0.025 * (j - 1) for j in 1:800]
    rul = 2.0 / (2pi * 2e-6) * 1e-7 * 1e3                                          # r_m,ul * I_ul in mV
    ref3 = [abs(xx) <= 1 ? rul * (1 - exp(-1) * cosh(xx)) : rul * sinh(1) * exp(-abs(xx)) for xx in xs]
    @test maximum(abs.(v3 .- ref3)) < 0.01 * maximum(ref3)
    @test isapprox(maximum(v3), 10.06; atol = 0.1)
end

# ---------------------------------------------------------------- 2. heat equation (Figs. 5.5-5.11, Table 5.1)

# Triangle IC on 21 nodes, dx = 0.05 (two segments, linear initial profiles). bcl: 1 Dirichlet, 2 sealed_ghost.
heat_params(θ; bcl = 1) = [P_("heat_mode" => 1, "nseg" => 2, "theta" => θ, "v_init" => 0.0);
    seg(1; ncomp = 11, len_um = 0.55, vi0 = 0.0, vi1 = 0.5, bc0 = bcl); seg(2; parent = 1, ncomp = 10, len_um = 0.5, vi0 = 0.45, vi1 = 0.0, bc1 = 1)]
heat_ic() = [x <= 0.5 ? x : 1 - x for x in range(0, 1; length = 21)]
function heat_book(dt, θ, steps; sealed = false)                  # Figs. 5.7, 5.9, 5.11 (MATLAB, 1-based)
    η = dt / 0.05^2; D = zeros(21, 21); A = zeros(21, 21)
    for j in 2:20
        D[j, j] = 1 - 2η * (1 - θ); D[j, j - 1] = D[j, j + 1] = η * (1 - θ)
        A[j, j] = 1 + 2η * θ; A[j, j - 1] = A[j, j + 1] = -η * θ
    end
    if sealed
        D[1, 1] = 1 - 2η * (1 - θ); D[1, 2] = 2η * (1 - θ); A[1, 1] = 1 + 2η * θ; A[1, 2] = -2η * θ
    else
        D[1, 1] = A[1, 1] = 1.0
    end
    D[21, 21] = A[21, 21] = 1.0
    V = heat_ic()
    for _ in 1:steps
        V = gauss_solve(A, D * V)
    end
    return V
end
# Semi-discrete exact solution (eigen expansion of the discrete Laplacian = discrete Fourier series).
function heat_exact(T; sealed = false)
    V0 = heat_ic(); h2 = 0.05^2; out = zeros(21)
    for k in 1:(sealed ? 20 : 19)
        μ = sealed ? (k - 0.5) * pi / 20 : k * pi / 20
        λ = -4 / h2 * sin(μ / 2)^2
        mode(j) = sealed ? cos(μ * j) : sin(μ * j)            # node j = 0..20
        c = (2 / 20) * (sealed ? V0[1] / 2 : 0.0)
        for j in 1:19
            c += (2 / 20) * V0[j + 1] * mode(j)
        end
        for j in 0:20
            out[j + 1] += c * exp(λ * T) * mode(j)
        end
    end
    return out
end
heat_run(dt, θ, steps; bcl = 1) = (sim = cable_sim(dt, 21, heat_params(θ; bcl = bcl)); for _ in 1:steps; stepsim!(sim); end; copy(cpop(sim).st.v))
zigzag(v) = maximum(abs.(v[1:(end - 2)] .- 2 .* v[2:(end - 1)] .+ v[3:end]))

@testset "heat mode: book listings, stability, accuracy order" begin
    @test cpop(cable_sim(0.0012, 21, heat_params(0.0))).st.v ≈ heat_ic() atol = 1e-15
    @test heat_exact(0.0) ≈ heat_ic() atol = 1e-12
    @test heat_exact(0.0; sealed = true) ≈ heat_ic() atol = 1e-12
    for (dt, θ, steps, sealed) in [(0.0012, 0.0, 40, false), (0.0013, 0.0, 40, false), (0.0012, 1.0, 40, false),
                                   (0.0012, 0.5, 500, true), (0.0025, 0.5, 500, true)]
        @test maximum(abs.(heat_run(dt, θ, steps; bcl = sealed ? 2 : 1) .- heat_book(dt, θ, steps; sealed = sealed))) < 1e-12
    end
    fe12, fe13 = heat_run(0.0012, 0.0, 40), heat_run(0.0013, 0.0, 40)
    @test maximum(fe12) < 0.3 && zigzag(fe12) < 0.01
    @test zigzag(fe13) > 10 * zigzag(fe12)
    @test maximum(heat_run(0.0013, 0.0, 80)) > 0.5 && minimum(heat_run(0.0013, 0.0, 80)) < -0.1
    for θ in (0.5, 1.0), bcl in (1, 2)
        v = heat_run(0.0025, θ, 500; bcl = bcl)
        @test all(x -> -1e-6 <= x <= 0.5, v) && zigzag(v) < 0.01
    end
    T = 0.06
    for bcl in (1, 2), (θ, order) in ((0.0, 2.0), (1.0, 2.0), (0.5, 4.0))
        errs = [maximum(abs.(heat_run(dt, θ, round(Int, T / dt); bcl = bcl) .- heat_exact(T; sealed = bcl == 2)))
                for dt in (0.0012, 0.0006, 0.0003)]
        tol = order == 4.0 ? 0.6 : 0.3
        @test abs(errs[1] / errs[2] - order) < tol
        @test abs(errs[2] / errs[3] - order) < tol
    end
end

# ---------------------------------------------------------------- 3. Figs. 5.12-5.13: two constant sources, FE vs CN

@testset "Figs 5.12-5.13: FE and CN to steady state" begin
    n = 401
    x = [(j - 201) * 0.025 for j in 1:n]
    ps(θ) = [PASSIVE; P_("theta" => θ); seg(1; ncomp = n, len_um = n * 25.0, radius_um = 2.0, bc0 = 1, bc1 = 1);
             inj(1; comp = 160, amp = 100.0); inj(2; comp = 240, amp = 100.0)]
    cn = cable_sim(0.31, n, ps(0.5)); tr = trace(cn, 484, [201, 161])
    vcn = copy(cpop(cn).st.v)
    ref = [v_point(100.0, xx + 1) + v_point(100.0, xx - 1) for xx in x]
    near = findall(xx -> abs(xx) <= 4, x)
    @test maximum(abs.(vcn[near] .- ref[near])) < 0.01 * maximum(ref)
    @test isapprox(tr[end, 1], 5.86; atol = 0.06) && isapprox(tr[end, 2], 9.03; atol = 0.09)   # Fig. 5.13: x = 0, -1 mm
    fe = cable_sim(0.0062, n, ps(0.0))
    for _ in 1:24194
        stepsim!(fe)
    end
    @test maximum(abs.(cpop(fe).st.v .- vcn)) < 0.005 * maximum(vcn)
    hf(v) = abs(sum((-1)^j * v[j] for j in 2:(n - 1)))
    bad = cable_sim(0.00625, n, ps(0.0)); good = cable_sim(0.0062, n, ps(0.0))
    hb = Float64[]; hg = Float64[]
    for s in 1:24000
        stepsim!(bad); stepsim!(good)
        s % 6000 == 0 && (push!(hb, hf(cpop(bad).st.v)); push!(hg, hf(cpop(good).st.v)))
    end
    @test issorted(hb) && hb[end] > 10 * hb[1]
    @test hg[end] < hg[1]
end

# ---------------------------------------------------------------- 4. Figs. 5.14 / 6.19: alpha current, CN vs dense oracle

@testset "Fig 5.14: alpha input matches the book CN algorithm" begin
    n = 241; amp = 3000 * 0.5 / exp(1)                          # book 30*alphaFun(t, 0.5) in 1e-10 A
    sim = cable_sim(0.05, n, [PASSIVE; P_("theta" => 0.5); seg(1; ncomp = n, len_um = n * 25.0, radius_um = 2.0, bc0 = 1, bc1 = 1);
                              inj(1; comp = 120, kind = 1, amp = amp, tau = 0.5)])
    d = Dense(fill(25.0, n), fill(2.0, n), 200.0, chain(n), [(1, 1, 0.0), (n, 1, 0.0)]; gl = fill(0.05, n))
    I(t) = (z = zeros(n); z[121] = amp * book_alpha(t, 0.5); z)
    js = [121, 161, 201]
    err = 0.0; peak = 0.0; snaps = Dict{Int,Vector{Float64}}()
    vc = zeros(201)
    for s in 1:200
        stepsim!(sim); dstep!(d, 0.5, 0.05, I((s - 1) * 0.05), I(s * 0.05); E = (50.0, -77.0, 0.0))
        v = cpop(sim).st.v
        err = max(err, maximum(abs.(v[js] .- d.V[js]))); peak = max(peak, maximum(abs.(d.V)))
        s in (50, 200) && (snaps[s] = copy(v); @test maximum(abs.(v .- d.V)) < 1e-9 * peak)
        vc[s + 1] = v[121]
    end
    @test err < 1e-9 * peak
    @test argmax(vc) * 0.05 - 0.05 ≈ 1.0 atol = 0.2                  # "voltage response peaks at one millisecond"
    @test maximum(snaps[50]) > maximum(snaps[200]) > 0
end

# ---------------------------------------------------------------- 5. Fig. 5.16: colliding APs

const AXON = P_("active" => 1, "rL" => 100.0, "theta" => 0.5)
axon_params(scheme) = [AXON; P_("scheme" => scheme); seg(1; ncomp = 101, len_um = 4040.0, radius_um = 1.0, bc0 = 3, bc1 = 3)]

@testset "Fig 5.16: AP initiation at both ends, propagation, annihilation" begin
    for scheme in (0, 1)
        sim = cable_sim(0.02, 101, axon_params(scheme))
        tr = trace(sim, 400, 1:101)
        d = Dense(fill(40.0, 101), fill(1.0, 101), 100.0, chain(101), [(1, 3, 0.0), (101, 3, 0.0)];
                  gna = fill(120.0, 101), gk = fill(36.0, 101), gl = fill(0.3, 101), V0 = fill(-65.0, 101), scheme = scheme)
        err = 0.0
        for s in 1:400
            dstep!(d, 0.5, 0.02, zeros(101), zeros(101); scheme = scheme, active = true)
            err = max(err, maximum(abs.(d.V .- tr[s + 1, :])))
        end
        @test err < 1e-8
        tc = [crossing(tr[:, j], 0.02) for j in 1:101]
        @test isapprox(tc[26], 2.4; atol = 0.25)                       # 1 mm
        @test isapprox(1.0 / (tc[38] - tc[13]), 0.47; atol = 0.05)     # 0.5 -> 1.5 mm
        @test all(j -> isapprox(tc[j], tc[102 - j]; atol = 1e-6), 2:100)   # symmetric
        ups = [count(k -> tr[k - 1, j] < 0 <= tr[k, j], 2:401) for j in 1:101]
        @test all(==(1), ups)                                          # one AP per compartment: annihilation
        pk = [maximum(tr[:, j]) for j in 1:101]
        side = [13, 26, 38, 64, 76, 89]
        @test maximum(pk[side]) - minimum(pk[side]) < 2.0
        @test pk[51] > maximum(pk[side]) + 2.0                         # collision point
    end
end

# ---------------------------------------------------------------- 6. Fig. 6.10: myelinated axon

function myelin_params()
    ps = [AXON; P_("nseg" => 21, "gL" => 0.3)]
    K = 1
    push!(ps, seg(1; ncomp = 40, len_um = 1600.0, radius_um = 2.0, gna_scale = 2, gk_scale = 2, gl_scale = 2, bc0 = 3)...)
    for i in 1:10
        K += 1
        append!(ps, seg(K; parent = K - 1, ncomp = 10, len_um = 2000.0, radius_um = 2.0, cm_scale = 0.005, gna_scale = 0,
                        gk_scale = 0, gl_scale = 0.005))
        if i < 10
            K += 1
            append!(ps, seg(K; parent = K - 1, ncomp = 1, len_um = 3.0, radius_um = 2.0, gna_scale = 10, gk_scale = 10, gl_scale = 10))
        end
    end
    append!(ps, seg(21; parent = 20, ncomp = 40, len_um = 1600.0, radius_um = 2.0, gna_scale = 2, gk_scale = 2, gl_scale = 2))
    return ps
end

@testset "Fig 6.10: myelinated axon (189 compartments)" begin
    Lum = [fill(40.0, 40); vcat([[fill(200.0, 10); i < 10 ? [3.0] : Float64[]] for i in 1:10]...); fill(40.0, 40)]
    @test length(Lum) == 189
    kind = [fill(:u, 40); vcat([[fill(:m, 10); i < 10 ? [:n] : Symbol[]] for i in 1:10]...); fill(:u, 40)]
    sc(k, u, m, nn) = k === :u ? u : k === :m ? m : nn
    pos = cumsum(Lum) .- Lum ./ 2                                   # compartment centres, um
    sim = cable_sim(0.02, 189, myelin_params())
    d = Dense(Lum, fill(2.0, 189), 100.0, chain(189), [(1, 3, 0.0)];
              cm = [sc(k, 1.0, 0.005, 1.0) for k in kind], gna = [120 * sc(k, 2, 0, 10) for k in kind],
              gk = [36 * sc(k, 2, 0, 10) for k in kind], gl = [0.3 * sc(k, 2, 0.005, 10) for k in kind], V0 = fill(-65.0, 189))
    tr = trace(sim, 400, 1:189)
    err = 0.0; fronts_e = Float64[]; fronts_d = Float64[]
    reached_d = falses(189)
    for s in 1:400
        dstep!(d, 0.5, 0.02, zeros(189), zeros(189); active = true)
        err = max(err, maximum(abs.(d.V .- tr[s + 1, :])))
        reached_d .|= d.V .>= 0
        if s in (100, 200, 300)
            push!(fronts_d, maximum(pos[reached_d]; init = 0.0))
            push!(fronts_e, maximum(pos[[any(tr[1:(s + 1), j] .>= 0) for j in 1:189]]; init = 0.0))
        end
    end
    @test err < 1e-6
    @test maximum(abs.(fronts_e .- fronts_d)) < 500.0                     # 0.5 mm
    tc = [crossing(tr[:, j], 0.02) for j in 1:189]
    @test all(isfinite, tc[1:189])                                       # the AP reaches the far end
    v_un = (pos[30] - pos[10]) / (tc[30] - tc[10])
    nodes = findall(==(:n), kind)
    v_my = (pos[nodes[end]] - pos[nodes[1]]) / (tc[nodes[end]] - tc[nodes[1]])
    @test v_my > 5 * v_un
    @info "Fig 6.10" fronts_mm = Tuple(round.(fronts_e ./ 1000; digits = 3)) v_unmyelinated_mm_per_ms = v_un / 1000 v_myelinated_mm_per_ms = v_my / 1000
end

# ---------------------------------------------------------------- 7. Fig. 6.15: branched passive tree, Hines

# Book numbering (Figs. 6.13, 6.21-6.24): segments 1..4 of 40 compartments; 40-81, 80-81, 120-121 connect.
function tree_params(bc)
    return [PASSIVE; P_("theta" => 0.5, "nseg" => 4);
            seg(1; ncomp = 40, len_um = 1000.0, radius_um = 2.0, bc0 = bc);
            seg(2; parent = 3, attach = 0, rev = 1, ncomp = 40, len_um = 1000.0, radius_um = 2.0, bc1 = bc);
            seg(3; parent = 1, attach = 1, ncomp = 40, len_um = 1000.0, radius_um = 2.0);
            seg(4; parent = 3, attach = 1, ncomp = 40, len_um = 1000.0, radius_um = 2.0, bc1 = bc);
            inj(1; comp = 60, kind = 1, amp = 3000 * 0.5 / exp(1), tau = 0.5)]
end
function tree_nbrs()
    nb = [Int[] for _ in 1:160]
    lk(a, b) = (push!(nb[a], b); push!(nb[b], a))
    for s in 0:3, i in 1:39
        lk(40s + i, 40s + i + 1)
    end
    lk(40, 81); lk(80, 81); lk(120, 121)
    return nb
end

@testset "Fig 6.15: branched tree, Dirichlet and sealed ends" begin
    amp = 3000 * 0.5 / exp(1)
    for bc in (1, 2)
        sim = cable_sim(0.05, 160, tree_params(bc))
        d = Dense(fill(25.0, 160), fill(2.0, 160), 200.0, tree_nbrs(), [(1, bc, 0.0), (41, bc, 0.0), (160, bc, 0.0)];
                  gl = fill(0.05, 160))
        I(t) = (z = zeros(160); z[61] = amp * book_alpha(t, 0.5); z)
        for s in 1:200
            stepsim!(sim); dstep!(d, 0.5, 0.05, I((s - 1) * 0.05), I(s * 0.05); E = (50.0, -77.0, 0.0))
            if s in (50, 200)
                v = cpop(sim).st.v
                @test maximum(abs.(v .- d.V)) < 1e-9 * maximum(abs.(d.V))
            end
        end
        v = cpop(sim).st.v
        bc == 1 && @test v[1] == 0.0 && v[41] == 0.0 && v[160] == 0.0
        bc == 2 && @test v[1] > 0.0 && v[160] > 0.0
        @test isapprox(v[40], v[81]; rtol = 0.05) && isapprox(v[80], v[81]; rtol = 0.05)   # continuous at the junction
    end
end

function dense_of(d, u, l, par)
    n = length(d); A = zeros(n, n)
    for q in 1:n
        A[q, q] = d[q]
        p = par[q]
        p == 0 && continue
        A[q, p] = u[q]; A[p, q] = l[q]
    end
    return A
end

@testset "Hines solve equals dense solve" begin
    # random 32-segment tree, with random orientation flags
    lcg = Ref(UInt64(12345))
    rnd() = (lcg[] = lcg[] * 0x5851f42d4c957f2d + 0x14057b7ef767814f; Float64(lcg[] >> 11) / 2.0^53)
    ps = P_("nseg" => 32)
    n = 0
    for K in 1:32
        nc = 1 + floor(Int, 5 * rnd()); n += nc
        append!(ps, seg(K; parent = K == 1 ? 0 : 1 + floor(Int, (K - 1) * rnd()), attach = rnd() < 0.5 ? 0 : 1,
                        rev = rnd() < 0.3 ? 1 : 0, ncomp = nc))
    end
    topos = [(cable_topology(BNE.resolve_cable_params(BNE.default_cable_entry("bionet.cable"), [(k, v) for (k, v) in ps])[1], n)),
             cpop(cable_sim(0.05, 160, tree_params(1))).topo]
    for t in topos
        @test t isa BNE.CableTopo
        N = length(t.perm)
        @test all(q -> t.par[q] == 0 || t.par[q] > q, 1:N)
        @test sort(t.perm) == 1:N && all(j -> t.perm[t.ipos[j]] == j, 1:N)
        for trial in 1:3
            u = [-rnd() for _ in 1:N]; l = [-rnd() for _ in 1:N]; d = [3.0 + rnd() for _ in 1:N]; r = [rnd() - 0.5 for _ in 1:N]
            x = gauss_solve(dense_of(d, u, l, t.par), r)
            dd = copy(d); rr = copy(r)
            hines_solve!(dd, rr, u, l, t.par)
            @test maximum(abs.(rr .- x)) < 1e-10 * maximum(abs.(x))
        end
    end
end

# ---------------------------------------------------------------- 8. Fig. 6.8: one large compartment

@testset "Fig 6.8: a 0.2 mm compartment degrades the AP" begin
    ps = [AXON; P_("nseg" => 3); seg(1; ncomp = 24, len_um = 960.0, radius_um = 1.0, bc0 = 3);
          seg(2; parent = 1, ncomp = 1, len_um = 200.0, radius_um = 1.0); seg(3; parent = 2, ncomp = 75, len_um = 3000.0, radius_um = 1.0, bc1 = 3)]
    sim = cable_sim(0.02, 100, ps)
    tr = trace(sim, 400, 1:100)
    big, mirror = 25, 25 + 49           # centres 1.06 and 3.10 mm
    reg, regm = 13, 25 + 63             # centres 0.50 and 3.66 mm
    e_big = maximum(abs.(tr[:, big] .- tr[:, mirror]))
    e_reg = maximum(abs.(tr[:, reg] .- tr[:, regm]))
    @test e_big > 3 * e_reg && e_big > 1.0
    @info "Fig 6.8" e_big e_reg
end

# ---------------------------------------------------------------- 9. engine integration

const GE_SYN = replace(CURR_SYN, "fedcba9876543210" => "fedcba9876543211", "BN_test_syn_exp_curr" => "BN_test_syn_ge",
    "\"test.syn.exp_curr\"" => "\"test.syn.ge\"", "OUT_PORT_NAMES = (\"i_syn\",)" => "OUT_PORT_NAMES = (\"g_e\",)",
    "OUT_PORT_TYPES = (:Current,)" => "OUT_PORT_TYPES = (:Conductance,)")
FIXTURES["ge"] = ("test.syn.ge", :Synapse, GE_SYN, "BN_test_syn_ge_fedcba9876543211", "fedcba9876543211")

hh_tree() = [P_("active" => 1, "nseg" => 3, "spike_thresh" => 0.0);
             seg(1; ncomp = 10, len_um = 400.0, radius_um = 2.0, bc0 = 2);
             seg(2; parent = 1, ncomp = 8, len_um = 320.0, radius_um = 1.0);
             seg(3; parent = 1, attach = 1, ncomp = 6, len_um = 240.0, radius_um = 1.5, bc1 = 1, vb1 = -65.0);
             inj(1; comp = 0, kind = 3, amp = 400.0, t0 = 1.0, tau = 2.0)]
function mixed_net(; scheme = 0)
    return (0.025, 77,
        [("src", 20, "bionet.poisson", ["rate" => 0.05]), ("c", 24, "bionet.cable_hh", [hh_tree(); P_("scheme" => scheme)]),
            ("lif", 5, "bionet.lif", []), ("glif", 4, "test.lif", [])],
        [("src_c", "src", "c", "test.syn.exp_curr", (:indeg, 3), 200.0, 1.0, []),
            ("src_ge", "src", "c", "test.syn.ge", (:indeg, 2), 0.5, 1.0, []),
            ("c_lif", "c", "lif", "bionet.exp_cond", (:prob, 0.5), 2.0, 1.0, []),
            ("c_glif", "c", "glif", "test.syn.exp_curr", :all, 50.0, 1.0, [])])
end
mixed(; P = 1, threaded = false, scheme = 0) =
    Base.invokelatest(build_sim, spec_of(mixed_net(; scheme = scheme)...), cached_gen_registry("lif", "curr", "ge"); P = P, threaded = threaded)

@testset "synapses, electrodes and spikes interoperate" begin
    sim = mixed()
    rec = run_record!(sim, 800)
    ci = sim.pop_by_id["c"] - 1
    @test count(r -> r[2] == ci, rec) > 10                              # the cable spikes
    @test any(!=(0.0), sim.projs[sim.proj_by_id["c_glif"]].G[1])
    @test any(!=(0.0), sim.projs[sim.proj_by_id["c_lif"]].g) || any(r -> r[2] == sim.pop_by_id["lif"] - 1, rec)
    # input_comp: three isolated compartments (a forest), current electrode onto all, only compartment 1 listens
    for (ic, changed) in ((-1, [true, true, true]), (1, [false, true, false]))
        ps = [PASSIVE; P_("nseg" => 3, "input_comp" => ic); seg(1; ncomp = 1); seg(2; ncomp = 1); seg(3; ncomp = 1)]
        s = Base.invokelatest(build_sim, spec_of(0.1, 1, [("pre", 1, "bionet.lif", ["i_e" => 1000.0]), ("c", 3, "bionet.cable", ps)],
            [("e", "pre", "c", "test.syn.exp_curr", :all, 50.0, 1.0, [])]), cached_gen_registry("lif", "curr", "ge"))
        for _ in 1:200
            stepsim!(s)
        end
        @test (cpop(s).st.v .!= 0.0) == changed
    end
    # conductance input drives V toward e_e
    ps = [PASSIVE; P_("e_e" => 50.0); seg(1; ncomp = 1)]
    s = Base.invokelatest(build_sim, spec_of(0.1, 1, [("pre", 1, "bionet.lif", ["i_e" => 1000.0]), ("c", 1, "bionet.cable", ps)],
        [("g", "pre", "c", "test.syn.ge", :all, 5.0, 1.0, [])]), cached_gen_registry("lif", "curr", "ge"))
    for _ in 1:300
        stepsim!(s)
    end
    @test 0.0 < cpop(s).st.v[1] < 50.0
    # single-compartment HH point neuron with a pulse, spike_comp
    s = cable_sim(0.025, 1, [P_("active" => 1); seg(1; ncomp = 1, len_um = 100.0, radius_um = 10.0); inj(1; comp = 0, kind = 3, amp = 2000.0, t0 = 1.0, tau = 1.0)];
                  id = "bionet.cable_hh")
    rec = run_record!(s, 400)
    @test length(rec) == 1
    # superposition in one population (Fig. 5.20: three cables V1, V2, Vboth as a forest)
    n1 = 81
    one(K, extra...) = seg(K; ncomp = n1, len_um = n1 * 25.0, radius_um = 2.0, bc0 = 1, bc1 = 1)
    ps = [PASSIVE; P_("nseg" => 3); one(1); one(2); one(3); inj(1; comp = 30, amp = 100.0); inj(2; comp = n1 + 50, amp = 100.0);
          inj(3; comp = 2n1 + 30, amp = 100.0); inj(4; comp = 2n1 + 50, amp = 100.0)]
    s = cable_sim(0.31, 3n1, ps)
    for _ in 1:100
        stepsim!(s)
    end
    v = cpop(s).st.v
    @test maximum(abs.(v[1:n1] .+ v[(n1 + 1):(2n1)] .- v[(2n1 + 1):(3n1)])) < 1e-12 * maximum(v)
end

@testset "zero allocation per step" begin
    for sim in [cable_sim(0.02, 101, axon_params(0)), cable_sim(0.02, 101, axon_params(1)), cable_sim(0.05, 160, tree_params(2)),
                cable_sim(0.0012, 21, heat_params(0.0)), mixed(), mixed(; P = 4), mixed(; P = 4, threaded = true, scheme = 1)]
        threaded = sim.threaded
        for _ in 1:5
            stepsim!(sim)
        end
        a = Base.invokelatest(cable_alloc, sim, 200)
        threaded ? (@test a <= 200 * 2 * (1024 + 512 * 4)) : (@test a == 0)
    end
end

@testset "P-invariance and thread counts" begin
    for scheme in (0, 1)
        ref = nothing
        for (P, thr) in [(1, false), (3, false), (4, true), (7, true)]
            sim = mixed(; P = P, threaded = thr, scheme = scheme)
            rec = run_record!(sim, 600)
            cur = (state_hash(sim), rec)
            ref === nothing && (ref = cur)
            @test cur == ref
        end
    end
end

@testset "seek, checkpoint, set_param, probes, bytes" begin
    sim = mixed()
    hs = Dict{Int,UInt64}(0 => state_hash(sim))
    for _ in 1:1500
        sim.n == 700 && set_param!(sim, "c", "inj1_amp", 800.0)
        sim.n == 900 && set_param!(sim, "c", "theta", 1.0)
        stepsim!(sim); maybe_auto_snapshot!(sim)
        sim.n in (1, 699, 700, 701, 1000, 1500) && (hs[Int(sim.n)] = state_hash(sim))
    end
    checkpoint!(sim)
    for T in (1500, 701, 0, 1000, 699, 1, 1500)
        seek!(sim, Int64(T))
        @test state_hash(sim) == hs[T]
    end
    seek!(sim, Int64(700))
    @test param(sim, "c", "inj1_amp") == 400.0
    stepsim!(sim)
    @test param(sim, "c", "inj1_amp") == 800.0 && state_hash(sim) == hs[701]
    c = cpop(sim)
    add_probe!(sim, "c", "v", [0, 5, 23])
    add_probe!(sim, "c", "m", [3])
    BNE.sample_probes!(sim)
    @test sim.probes[1].vals == Float32.(c.st.v[[1, 6, 24]]) && sim.probes[2].vals == Float32.(c.st.m[[4]])
    @test_throws ProtoError add_probe!(sim, "c", "w", [0])
    @test_throws ProtoError add_probe!(sim, "c", "v", [24])
    perr(f) = try f(); "ok" catch e; e isa ProtoError ? e.code : rethrow() end
    @test perr(() -> set_param!(sim, "c", "seg1_ncomp", 5.0)) == "param_not_live"
    @test perr(() -> set_param!(sim, "c", "inj1_kind", 1.5)) == "bad_value"
    @test perr(() -> set_param!(sim, "c", "spike_comp", 24.0)) == "bad_value"
    @test perr(() -> set_param!(sim, "c", "theta", 1.5)) == "param_out_of_range"
    @test perr(() -> set_param!(sim, "c", "seg2_radius_um", 0.7)) == "ok"
    b = snapshot_bytes(sim)
    @test length(b) > 24 * 8 * 8
    @test sim_fingerprint(sim) != sim_fingerprint(build(G2()...))
    @test occursin("bionet.cable", gpu_structural_reason(sim))
    @test BNE.backend_name(sim) == "cpu"
    @test BNE.choose_backend(sim, :gpu) isa BNE.CpuBackend          # also when CUDA is loaded (gpu env run)
end

@testset "build validation and LoadComponent" begin
    bc(ps; n = 3) = build_code(0.1, 1, [("c", n, "bionet.cable", ps)], [])
    @test bc(seg(1; ncomp = 3)) == "ok"
    @test bc(seg(1; ncomp = 4)) == "build_failed"                                   # size mismatch
    @test bc([P_("nseg" => 2); seg(1; ncomp = 1, parent = 2); seg(2; ncomp = 2, parent = 1)]) == "build_failed"   # cycle
    @test bc([P_("nseg" => 2); seg(1; ncomp = 1); seg(2; ncomp = 2, parent = 3)]) == "build_failed"
    @test bc([P_("nseg" => 2); seg(1; ncomp = 1, bc1 = 1); seg(2; ncomp = 2, parent = 1)]) == "build_failed"    # connected end
    @test bc(seg(1; ncomp = 1, bc0 = 2); n = 1) == "build_failed"                     # ghost without a neighbour
    @test bc(seg(1; ncomp = 2.5)) == "build_failed"
    @test bc([seg(1; ncomp = 3); inj(1; comp = 3)]) == "build_failed"
    @test bc([seg(1; ncomp = 3); P_("heat_mode" => 1, "active" => 1)]) == "build_failed"
    @test bc([seg(1; ncomp = 3); P_("nope" => 1)]) == "build_failed"
    @test bc([P_("nseg" => 2); seg(1; ncomp = 1, bc0 = 1, bc1 = 1, vb1 = 3.0); seg(2; ncomp = 2)]) == "build_failed"   # Dirichlet clash
    @test build_code(0.1, 1, [("c", 1, "bionet.cable_passive", P_("active" => 1))], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 1, "bionet.lif", []), ("c", 1, "bionet.cable", [])],
                     [("x", "a", "c", "bionet.exp_cond", :all, 1.0, 1.0, [])]) == "build_failed"     # builtin -> cable
    @test build_code(0.1, 1, [("a", 1, "bionet.lif", []), ("b", 1, "bionet.lif", [])],
                     [("x", "a", "b", "bionet.cable", :all, 1.0, 1.0, [])]) == "build_failed"        # cable as synapse
    reg = cached_gen_registry("lif", "curr", "ge", "expcond")
    @test build_code(0.1, 1, [("a", 1, "bionet.lif", []), ("c", 1, "bionet.cable", [])],
                     [("x", "a", "c", "bionet.syn.exp_cond", :all, 1.0, 1.0, [])]; reg = reg) == "build_failed"   # port "g"
    # LoadComponent of a cable id: declared params override, unknown ones are ignored, kind is checked
    reg = default_registry()
    line(kind, params) = json_string(Dict("LoadComponent" => Dict("id" => "bionet.cable_hh", "name" => "cable", "kind" => kind,
        "version" => "0.1.0", "params" => params, "states" => Any[], "ports" => Any[], "odes" => Any[], "solver" => "ExactLinear",
        "max_dt_ms" => 1.0, "events" => Any[], "differentiable" => "None")))
    pd(nm, d, mn, mx) = Dict("name" => nm, "dim" => Any[0, 0, 0], "unit_label" => "", "default" => d, "min" => mn, "max" => mx,
                             "live" => true, "doc" => "")
    h, _ = BNE.load_component!(reg, decode_command(line("Neuron", Any[pd("theta", 1.0, 0.0, 1.0), pd("zzz", 1.0, 0.0, 2.0)])))
    e = reg["bionet.cable_hh"]
    @test e.params[BNE.CG.theta].default == 1.0 && e.params[BNE.CG.active].default == 1.0 && h != BNE.fnv16("builtin:bionet.cable_hh")
    @test_throws ProtoError BNE.load_component!(reg, decode_command(line("Synapse", Any[])))
    @test_throws ProtoError BNE.load_component!(reg, decode_command(line("Neuron", Any[pd("nseg", 1.5, 1.0, 32.0)])))
end
