# GPU backend tests (docs/plans/gpu.md §9). Part A always runs; Part B needs a functional CUDA device.
using BioNetEngine: state_hash, spikes_hash, take_snapshot, restore!, set_param!, seek!, sync_host!, upload_state!,
    backend_name, short_device_name, gpu_bytes_estimate, gpu_structural_reason, sample_probes!, add_probe!, rollback!,
    bn_exp, round_ties_away
using Random: Xoshiro

lif1(; kw...) = (0.1, 1, [("n", 1, "bionet.lif", Pair{String,Float64}[String(k) => Float64(v) for (k, v) in kw])], [])

@testset "backend helpers" begin
    @test short_device_name("NVIDIA GeForce RTX 4090") == "RTX4090"
    @test short_device_name("Tesla P100-PCIE-16GB") == "P100-PCIE-16GB"
    withenv("BIONET_BACKEND" => "cpu") do; @test BNE.env_backend_mode() === :cpu; end
    withenv("BIONET_BACKEND" => "GPU") do; @test BNE.env_backend_mode() === :gpu; end
    withenv("BIONET_BACKEND" => nothing) do; @test BNE.env_backend_mode() === :auto; end
    withenv("BIONET_BACKEND" => "bogus") do; @test BNE.env_backend_mode() === :auto; end
    withenv("BIONET_GPU_MIN_NEURONS" => "123") do; @test BNE.gpu_min_neurons() == 123; end
    withenv("BIONET_GPU_MIN_NEURONS" => nothing) do; @test BNE.gpu_min_neurons() == BNE.GPU_MIN_NEURONS_DEFAULT; end
    sim = build(N1()...)
    @test gpu_structural_reason(sim) === nothing
    @test occursin("exp_cond_stdp", gpu_structural_reason(build(G2()...)))
    @test gpu_bytes_estimate(sim) == 67_179_160
    @test backend_name(sim) == "cpu"
    @test_throws ArgumentError BNE.choose_backend(sim, :fast)
end

const GPU_OK = BNE.load_gpu_support!(force = true)
const GX = GPU_OK ? Base.get_extension(BNE, :BioNetEngineCUDAExt) : nothing

gbuild(dt, seed, pops, projs; backend = :gpu, P = 1) =
    Base.invokelatest(BNE.build_sim, spec_of(dt, seed, pops, projs), default_registry(); P = P, threaded = false,
        backend = backend)
gbuild(t::Tuple; kw...) = gbuild(t...; kw...)
cbuild(t::Tuple) = gbuild(t...; backend = :cpu)
counts_of(rec, np) = (c = zeros(Int, np); for r in rec; c[r[2] + 1] += 1; end; c)
function G2ns()
    dt, seed, pops, projs = G2()
    projs = copy(projs)
    q = projs[1]
    projs[1] = (q[1], q[2], q[3], "bionet.exp_cond", q[5], q[6], q[7], q[8])
    return (dt, seed, pops, projs)
end
MIX() = (0.1, 77,
    [("in", 200, "bionet.poisson", ["rate" => 0.05]), ("a", 300, "bionet.lif", ["i_e" => 150.0]),
        ("b", 100, "bionet.lif", ["tau_m" => 10.0, "c_m" => 100.0, "i_e" => 100.0])],
    [("in_a", "in", "a", "bionet.exp_cond", (:prob, 0.1), 1.0, 0.5, []),
        ("in_a2", "in", "a", "bionet.exp_cond", (:indeg, 7), 0.3, 2.3, ["e_rev" => -10.0]),
        ("a_b", "a", "b", "bionet.exp_cond", :all, 0.2, 1.0, []),
        ("b_a", "b", "a", "bionet.exp_cond", (:indeg, 3), 2.0, 0.1, ["e_rev" => -80.0, "tau_syn" => 3.0]),
        ("a_a", "a", "a", "bionet.exp_cond", (:prob, 0.05), 0.5, 3.7, [])])
DENSE() = (0.1, 3,
    [("in", 20000, "bionet.poisson", ["rate" => 0.05]), ("a", 20000, "bionet.lif", [])],
    [("in_a", "in", "a", "bionet.exp_cond", (:indeg, 100), 0.5, 1.0, []),
        ("a_a", "a", "a", "bionet.exp_cond", (:indeg, 20), 0.5, 1.5, [])])
galloc(sim, n) = @allocated (for _ in 1:n; BNE.sim_step!(sim); end)
gpu_alloc_bound(sim) = 384 * (length(sim.pops) + 2 * length(sim.projs)) + 512

function seek_run(mk)
    sim = mk(N1())
    marks = [0, 1, 999, 1000, 1001, 1233, 1234, 1235, 1700, 2000, 2001, 2500, 2501, 2999, 3000]
    rec = Dict{Int,UInt64}(0 => state_hash(sim))
    for _ in 1:3000
        sim.n == 1234 && set_param!(sim, "E", "i_e", 50.0)
        sim.n == 2000 && set_param!(sim, "I_E", "e_rev", -75.0)
        sim.n == 2500 && set_param!(sim, "E_E", "tau_syn", 2.0)
        stepsim!(sim); BNE.maybe_auto_snapshot!(sim)
        sim.n in marks && (rec[Int(sim.n)] = state_hash(sim))
    end
    return sim, rec
end

if !GPU_OK
    @testset "gpu (skipped)" begin
        @test_skip "CUDA not functional or gpu environment not instantiated"
    end
else
    @testset "gpu selection" begin
        @test backend_name(gbuild(G1())) == "gpu"
        @test backend_name(gbuild(G2())) == "cpu"
        withenv("BIONET_GPU_MIN_NEURONS" => "100") do
            @test backend_name(gbuild(N1(); backend = :auto)) == "gpu"
        end
        withenv("BIONET_GPU_MIN_NEURONS" => "1000") do
            @test backend_name(gbuild(N1(); backend = :auto)) == "cpu"
        end
        withenv("BIONET_BACKEND" => "cpu") do
            @test backend_name(gbuild(N1(); backend = :env)) == "cpu"
        end
        withenv("BIONET_BACKEND" => "gpu", "BIONET_GPU_MIN_NEURONS" => "1000000") do
            @test backend_name(gbuild(N1(); backend = :env)) == "gpu"
        end
        withenv("BIONET_BACKEND" => nothing) do
            @test endswith(BNE.engine_version(), "+gpu-" * BNE.GPU_SUPPORT[].device)
        end
        withenv("BIONET_BACKEND" => "cpu") do
            @test !occursin("+gpu", BNE.engine_version())
        end
        if isdefined(@__MODULE__, :GEN1_AVAILABLE)
            @test occursin("generated", gpu_structural_reason(build_gen1()))
        end
    end

    @testset "gpu arithmetic" begin
        rng = Xoshiro(11)
        mk() = (rand(rng, 100_000) .- 0.5) .* 10.0 .^ rand(rng, -8:8, 100_000)
        a = mk(); b = mk()
        m, s, d = GX.check_ops(a, b)
        @test reinterpret(UInt64, m) == reinterpret(UInt64, a .* b)
        @test reinterpret(UInt64, s) == reinterpret(UInt64, a .+ b)
        @test reinterpret(UInt64, d) == reinterpret(UInt64, a .- b)
    end

    @testset "gpu ptx" begin
        p = GX.lif_ptx()
        @test !occursin("fma.", p)
        @test !occursin(r"\b(add|sub|mul)\.f64\b", p)
        @test occursin("mul.rn.f64", p)
        @test occursin("add.rn.f64", p)
        @test !occursin("fma.", GX.poisson_ptx())
    end

    @testset "gpu A1 rest" begin
        sim = gbuild(lif1()...)
        @test backend_name(sim) == "gpu"
        ok = true
        for _ in 1:10000
            stepsim!(sim)
            sync_host!(sim)
            ok &= sim.pops[1].v[1] === -65.0 && sim.pops[1].spikes.n == 0
        end
        @test ok
    end

    @testset "gpu A2 constant current" begin
        sim = gbuild(lif1(i_e = 100.0, v_th = 0.0)...)
        @test backend_name(sim) == "gpu"
        @test bits(sim.pops[1].p_m) == 0x3FEFD7246927D28B
        vs = Float64[]
        for _ in 1:2000
            stepsim!(sim)
            sync_host!(sim)
            push!(vs, sim.pops[1].v[1])
        end
        worst = 0.0
        for k in 0:1999
            t = (k + 1) * 0.1
            worst = max(worst, abs(vs[k + 1] - (-65 + 8 * (1 - exp(-t / 20)))))
        end
        @test worst <= 1e-10
        @test vs[1] === -64.96009983354146
        @test vs[200] === -59.943035529371535
        @test vs[2000] === -57.00036319943809
    end

    @testset "gpu A3 conductance step convergence" begin
        expect = Dict(0.4 => -57.142163248277534, 0.2 => -57.2978406694658, 0.1 => -57.374549369813906,
            0.05 => -57.41262485926519, 0.025 => -57.43159333893836)
        for (dt, v) in expect
            sim = gbuild(dt, 1, [("src", 1, "bionet.poisson", ["rate" => 0.0]), ("n", 1, "bionet.lif", ["v_th" => 0.0])],
                [("s", "src", "n", "bionet.exp_cond", :one, 1.0, 1.0, [])])
            @test backend_name(sim) == "gpu"
            sync_host!(sim)
            add_conductance!(sim, "s", 0, 10.0)
            upload_state!(sim)
            for _ in 1:Int(round_ties_away(10.0 / dt))
                stepsim!(sim)
            end
            sync_host!(sim)
            @test sim.pops[2].v[1] === v
        end
    end

    @testset "gpu A4 f-I curve" begin
        table = [(150, 0, nothing, nothing), (187.5, 0, nothing, nothing), (190, 10, 866, 944), (200, 16, 554, 629),
            (250, 29, 277, 342), (300, 39, 196, 255), (400, 57, 126, 176), (500, 72, 94, 138), (1000, 135, 41, 74)]
        for (I, cnt, first, isi) in table
            sim = gbuild(lif1(i_e = Float64(I))...)
            @test backend_name(sim) == "gpu"
            rec = run_record!(sim, 10000)
            @test length(rec) == cnt
            if cnt > 0
                steps = [r[1] for r in rec]
                @test steps[1] == first
                cnt > 1 && @test all(==(isi), diff(steps))
            end
        end
    end

    @testset "gpu A5 refractory" begin
        sim = gbuild(lif1(i_e = 1000.0)...)
        @test backend_name(sim) == "gpu"
        pop = sim.pops[1]
        vs = Float64[]; rs = Int[]
        spike_steps = Int[]
        for k in 0:70
            stepsim!(sim)
            sync_host!(sim)
            push!(vs, pop.v[1]); push!(rs, Int(pop.refr[1]))
            pop.spikes.n > 0 && push!(spike_steps, k)
        end
        @test spike_steps[1] == 41
        for k in 42:61
            @test vs[k + 1] === -70.0
            @test rs[k + 1] == 61 - k
        end
        @test vs[63] > -70.0
    end

    @testset "gpu S1 delay and delivery" begin
        sim = gbuild(S1net()...)
        @test backend_name(sim) == "gpu"
        rec = run_record!(sim, 287)
        sync_host!(sim)
        @test sim.projs[1].g[1] == 0.0
        @test rec == [(277, 0, 0)]
        stepsim!(sim)
        sync_host!(sim)
        @test bits(sim.projs[1].g[1]) == bits(2.9405960199202656)
    end

    @testset "gpu S2 reversal potential" begin
        sim = gbuild(S1net(e_rev = -80.0)...)
        @test backend_name(sim) == "gpu"
        run_record!(sim, 288)
        sync_host!(sim)
        @test sim.pops[2].i_syn[1] === 3.0 * (-80.0 - (-65.0))
    end

    @testset "gpu S3 decay recurrence" begin
        sim = gbuild(S3net()...)
        @test backend_name(sim) == "gpu"
        p_syn = bn_exp(-(0.1 / 5.0))
        @test sim.projs[1].d == 2 && sim.projs[1].D == 3
        spiked = Set{Int}()
        gs = Float64[]
        for m in 0:999
            stepsim!(sim)
            sync_host!(sim)
            sim.pops[1].spikes.n > 0 && push!(spiked, m)
            push!(gs, sim.projs[1].g[1])
        end
        ok = true
        prev = 0.0
        for m in 0:999
            dep = (m - 2) in spiked ? 1.0 : 0.0
            ok &= gs[m + 1] === (prev + dep) * p_syn
            prev = gs[m + 1]
        end
        @test ok
        @test length(spiked) >= 13
    end

    @testset "gpu G1/P4 poisson" begin
        sim = gbuild(G1()...)
        @test backend_name(sim) == "gpu"
        @test bits(sim.pops[1].p_spike) == 0x3F9446CC8A4274A0
        rec = run_record!(sim, 200)
        @test rec == [(8,0,4),(42,0,0),(52,0,2),(52,0,3),(72,0,4),(74,0,3),(77,0,2),(77,0,4),(92,0,0),(101,0,4),(144,0,0),(147,0,3),(148,0,4),(176,0,3),(181,0,1),(198,0,1)]
        @test spikes_hash(rec) == 0xFDBDAE50FEB8B92C
        @test state_hash(sim) == 0xDCB37742B30C238D
        sim2 = gbuild(0.1, 12345, [("a", 5, "bionet.poisson", ["rate" => 0.0]), ("in", 5, "bionet.poisson", ["rate" => 0.2])], [])
        @test backend_name(sim2) == "gpu"
        rec2 = [(s, 0, j) for (s, p, j) in run_record!(sim2, 200) if p == 1]
        @test rec2 == rec
    end

    @testset "gpu P2/P3 poisson statistics" begin
        sim = gbuild(0.1, 42, [("in", 1000, "bionet.poisson", ["rate" => 0.02])], [])
        @test backend_name(sim) == "gpu"
        rec = run_record!(sim, 10000)
        @test length(rec) == 20103
        @test spikes_hash(rec) == 0x275FFC9E34FFEFF4
        @test abs(length(rec) - 19980.01) < 5 * 141.2
        sim = gbuild(0.1, 3, [("in", 10, "bionet.poisson", ["rate" => 0.0])], [])
        @test length(run_record!(sim, 10000)) == 0
        sim = gbuild(0.1, 3, [("in", 10, "bionet.poisson", ["rate" => 1.0])], [])
        cnt = length(run_record!(sim, 10000))
        p = sim.pops[1].p_spike
        @test abs(cnt - 10 * 10000 * p) < 5 * sqrt(10 * 10000 * p * (1 - p))
    end

    @testset "gpu N1" begin
        sim = gbuild(N1()...)
        @test backend_name(sim) == "gpu"
        @test [length(q.targets) for q in sim.projs] == [3200, 800, 640, 160, 400, 100]
        rec = run_record!(sim, 5000)
        c = counts_of(rec, 3)
        @test c[2] == 446 && c[3] == 110 && c[1] == 832
        @test state_hash(sim) == 0x92E00A1BD9C8055D
        @test spikes_hash(rec) == 0x6ECAA09204E23947
        @test [r for r in rec if r[2] != 0][1:5] == [(302,1,37),(308,2,9),(311,1,72),(317,1,66),(318,1,79)]
        sync_host!(sim)
        @test sim.pops[2].v[1] == -53.56970626037274
        sim = gbuild(N1(wI = 0.0)...)
        @test backend_name(sim) == "gpu"
        @test counts_of(run_record!(sim, 5000), 3)[2] == 1168
        sim = gbuild(N1(ext_rate = 0.03)...)
        @test backend_name(sim) == "gpu"
        @test counts_of(run_record!(sim, 5000), 3)[2] == 974
    end

    @testset "gpu planner references" begin
        rows = [(G2ns, 2000, 0xf1585985d4ff9225, 0xee072defc574c34c, 0xe39466864f6e6af0, [182, 29, 50]),
            (MIX, 2000, 0x70b525fff6b2a108, 0xf6896cce5e514868, 0xd54b714407470707, [2049, 4188, 5300]),
            (DENSE, 500, 0x06e32587eb3f8bc5, 0x6a160b045fab4fcf, 0xbceceba4eee57921, [49739, 123279])]
        for (mk, steps, h0, h, kh, cnt) in rows
            net = mk()
            sim = gbuild(net)
            @test backend_name(sim) == "gpu"
            @test state_hash(sim) == h0
            rec = run_record!(sim, steps)
            @test state_hash(sim) == h
            @test spikes_hash(rec) == kh
            @test counts_of(rec, length(sim.pops)) == cnt
            csim = cbuild(net)
            run_record!(csim, steps)
            @test state_hash(csim) == h
        end
    end

    @testset "gpu K1 snapshot replay (G2ns)" begin
        c = cbuild(G2ns())
        run_record!(c, 1000)
        h1 = state_hash(c)
        rc = run_record!(c, 1000)
        h2 = state_hash(c)
        g = gbuild(G2ns())
        run_record!(g, 1000)
        @test state_hash(g) == h1
        s = take_snapshot(g)
        ra = run_record!(g, 1000)
        @test state_hash(g) == h2 && ra == rc
        restore!(g, s)
        @test g.n == 1000 && state_hash(g) == h1
        rb = run_record!(g, 1000)
        @test state_hash(g) == h2 && rb == rc
        @test BNE.snapshot_bytes(g) == BNE.snapshot_bytes(c)
    end

    @testset "gpu seek and live params (N1)" begin
        gs, gr = seek_run(gbuild)
        cs, cr = seek_run(cbuild)
        @test gr == cr
        for T in [3000, 1700, 1235, 1234, 1, 0, 2999, 1000, 2001, 2501, 3000]
            seek!(gs, Int64(T))
            @test state_hash(gs) == cr[T]
        end
        seek!(gs, Int64(1234))
        @test BNE.param(gs, "E", "i_e") == 0.0
        stepsim!(gs)
        @test state_hash(gs) == cr[1235]
    end

    @testset "gpu non-finite and rollback (N1)" begin
        res = Any[]
        for mk in (gbuild, cbuild)
            sim = mk(N1())
            run_record!(sim, 100)
            sync_host!(sim)
            fill!(sim.projs[sim.proj_by_id["ext_E"]].g, NaN)
            upload_state!(sim)
            err = try stepsim!(sim); nothing catch e; e end
            @test (typeof(err), err.owner, err.step, sim.n) == (BNE.NonFiniteError, "E", 100, 101)
            rollback!(sim, Int64(100))
            run_record!(sim, 100)
            push!(res, state_hash(sim))
        end
        fresh = cbuild(N1())
        run_record!(fresh, 200)
        @test res[1] == res[2] == state_hash(fresh)
    end

    @testset "gpu server frames" begin
        lines = ["{\"Hello\":{\"protocol\":1}}", spec_json(N1()...),
            "{\"Probe\":{\"pop\":\"E\",\"state\":\"v\",\"neurons\":[0,5,79]}}",
            "{\"Probe\":{\"pop\":\"I\",\"state\":\"i_syn\",\"neurons\":[3]}}",
            "{\"Probe\":{\"pop\":\"E\",\"state\":\"refr\",\"neurons\":[1,2]}}",
            "{\"Step\":{\"steps\":300}}", "{\"Seek\":{\"step\":120}}", "{\"Step\":{\"steps\":10}}",
            "{\"SetParam\":{\"pop\":\"E\",\"name\":\"i_e\",\"value\":120.0}}", "{\"Step\":{\"steps\":200}}"]
        function drive(mode)
            eng = BNE.Engine(IOBuffer())
            out = String[]
            for l in lines
                withenv("BIONET_BACKEND" => mode) do
                    BNE.handle_line!(eng, l)
                end
                append!(out, split(String(take!(eng.io)), '\n'; keepempty = false))
            end
            return eng, filter(l -> !startswith(l, "{\"Stats\"") && !startswith(l, "{\"Ready\""), out)
        end
        eng_cpu, oc = drive("cpu")
        eng_gpu, og = drive("gpu")
        @test oc == og
        @test count(l -> startswith(l, "{\"Frame\""), og) == 511
        @test backend_name(eng_gpu.sim) == "gpu" && backend_name(eng_cpu.sim) == "cpu"
    end

    @testset "gpu allocation bound" begin
        sim = gbuild(N1())
        for _ in 1:3
            stepsim!(sim)
        end
        a = Base.invokelatest(galloc, sim, 1000)
        @test a <= 1000 * gpu_alloc_bound(sim)
        @info "gpu step allocation" bytes_per_step = a / 1000 bound = gpu_alloc_bound(sim)
    end

    @testset "cpu unchanged with gpu loaded" begin
        sim = build(N1()...)
        @test backend_name(sim) == "cpu"
        run_record!(sim, 5000)
        @test state_hash(sim) == 0x92E00A1BD9C8055D
        @test Base.invokelatest(galloc, sim, 1000) == 0
    end

    @testset "gpu release" begin
        sim = gbuild(N1())
        @test BNE.release_backend!(sim.backend) === nothing
    end
end
