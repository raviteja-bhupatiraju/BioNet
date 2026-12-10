using BioNetEngine: bn_exp, round_ties_away, spikes_hash, state_hash

lif1(; kw...) = (0.1, 1, [("n", 1, "bionet.lif", Pair{String,Float64}[String(k) => Float64(v) for (k, v) in kw])], [])

@testset "A1 rest" begin
    sim = build(lif1()...)
    ok = true
    for _ in 1:10000
        stepsim!(sim)
        ok &= sim.pops[1].v[1] === -65.0 && sim.pops[1].spikes.n == 0
    end
    @test ok
end

@testset "A2 constant current" begin
    sim = build(lif1(i_e = 100.0, v_th = 0.0)...)
    @test bits(sim.pops[1].p_m) == 0x3FEFD7246927D28B
    vs = Float64[]
    for _ in 1:2000
        stepsim!(sim)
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

@testset "A3 conductance step convergence" begin
    expect = Dict(0.4 => -57.142163248277534, 0.2 => -57.2978406694658, 0.1 => -57.374549369813906,
        0.05 => -57.41262485926519, 0.025 => -57.43159333893836)
    for (dt, v) in expect
        sim = build(dt, 1, [("src", 1, "bionet.poisson", ["rate" => 0.0]), ("n", 1, "bionet.lif", ["v_th" => 0.0])],
            [("s", "src", "n", "bionet.exp_cond", :one, 1.0, 1.0, [])])
        add_conductance!(sim, "s", 0, 10.0)
        for _ in 1:Int(round_ties_away(10.0 / dt))
            stepsim!(sim)
        end
        @test sim.pops[2].v[1] === v
    end
end

@testset "A4 f-I curve" begin
    table = [(150, 0, nothing, nothing), (187.5, 0, nothing, nothing), (190, 10, 866, 944), (200, 16, 554, 629),
        (250, 29, 277, 342), (300, 39, 196, 255), (400, 57, 126, 176), (500, 72, 94, 138), (1000, 135, 41, 74)]
    for (I, cnt, first, isi) in table
        sim = build(lif1(i_e = Float64(I))...)
        rec = run_record!(sim, 10000)
        @test length(rec) == cnt
        if cnt > 0
            steps = [r[1] for r in rec]
            @test steps[1] == first
            cnt > 1 && @test all(==(isi), diff(steps))
        end
    end
end

@testset "A5 refractory" begin
    sim = build(lif1(i_e = 1000.0)...)
    pop = sim.pops[1]
    vs = Float64[]; rs = Int[]
    spike_steps = Int[]
    for k in 0:70
        stepsim!(sim)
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

@testset "S1 delay and delivery" begin
    sim = build(S1net()...)
    rec = run_record!(sim, 287)
    @test sim.projs[1].g[1] == 0.0
    @test rec == [(277, 0, 0)]
    stepsim!(sim)
    @test bits(sim.projs[1].g[1]) == bits(2.9405960199202656)
end

@testset "S2 reversal potential" begin
    sim = build(S1net(e_rev = -80.0)...)
    run_record!(sim, 288)
    @test sim.pops[2].i_syn[1] === 3.0 * (-80.0 - (-65.0))
end

@testset "S3 decay recurrence" begin
    sim = build(S3net()...)
    p_syn = bn_exp(-(0.1 / 5.0))
    @test sim.projs[1].d == 2 && sim.projs[1].D == 3
    spiked = Set{Int}()
    gs = Float64[]
    for m in 0:999
        stepsim!(sim)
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

@testset "G1/P4 poisson" begin
    sim = build(G1()...)
    @test bits(sim.pops[1].p_spike) == 0x3F9446CC8A4274A0
    rec = run_record!(sim, 200)
    @test rec == [(8,0,4),(42,0,0),(52,0,2),(52,0,3),(72,0,4),(74,0,3),(77,0,2),(77,0,4),(92,0,0),(101,0,4),(144,0,0),(147,0,3),(148,0,4),(176,0,3),(181,0,1),(198,0,1)]
    @test spikes_hash(rec) == 0xFDBDAE50FEB8B92C
    @test state_hash(sim) == 0xDCB37742B30C238D
    # P4: a second poisson pop before it does not change the stream of "in"
    sim2 = build(0.1, 12345, [("a", 5, "bionet.poisson", ["rate" => 0.0]), ("in", 5, "bionet.poisson", ["rate" => 0.2])], [])
    rec2 = [(s, 0, j) for (s, p, j) in run_record!(sim2, 200) if p == 1]
    @test rec2 == rec
end

@testset "P2/P3 poisson statistics" begin
    sim = build(0.1, 42, [("in", 1000, "bionet.poisson", ["rate" => 0.02])], [])
    rec = run_record!(sim, 10000)
    @test length(rec) == 20103
    @test spikes_hash(rec) == 0x275FFC9E34FFEFF4
    @test abs(length(rec) - 19980.01) < 5 * 141.2
    sim = build(0.1, 3, [("in", 10, "bionet.poisson", ["rate" => 0.0])], [])
    @test length(run_record!(sim, 10000)) == 0
    sim = build(0.1, 3, [("in", 10, "bionet.poisson", ["rate" => 1.0])], [])
    cnt = length(run_record!(sim, 10000))
    p = sim.pops[1].p_spike
    @test abs(cnt - 10 * 10000 * p) < 5 * sqrt(10 * 10000 * p * (1 - p))
end

@testset "timed poisson (t_start, t_stop)" begin
    all = run_record!(build(0.1, 7, [("in", 20, "bionet.poisson", ["rate" => 0.05])], []), 5000)
    timed = run_record!(build(0.1, 7, [("in", 20, "bionet.poisson", ["rate" => 0.05, "t_start" => 100.0, "t_stop" => 300.0])], []), 5000)
    window = [r for r in all if 1000 <= r[1] < 3000]
    @test !isempty(window)
    @test timed == window
end

@testset "builtin validation" begin
    two = [("a", 2, "bionet.lif", [])]
    @test build_code(0.0, 1, two, []) == "build_failed"
    @test build_code(0.6, 1, two, []) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "nope", [])], []) == "unknown_component"
    @test build_code(0.1, 1, [("a", 2, "bionet.exp_cond", [])], []) == "build_failed"
    @test build_code(0.1, 1, two, [("p", "a", "a", "bionet.lif", :all, 1.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "bionet.lif", []), ("a", 2, "bionet.lif", [])], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 0, "bionet.lif", [])], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "bionet.lif", ["tau_x" => 1.0])], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "bionet.lif", ["tau_m" => 0.5])], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "bionet.lif", ["v_reset" => -40.0, "v_th" => -50.0])], []) == "build_failed"
    @test build_code(0.1, 1, [("a", 2, "bionet.lif", []), ("p", 2, "bionet.poisson", [])],
        [("q", "a", "p", "bionet.exp_cond", :all, 1.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, two, [("p", "a", "a", "bionet.exp_cond", :all, 1.0, 0.04, [])]) == "build_failed"
    @test build_code(0.1, 1, two, [("p", "a", "a", "bionet.exp_cond", :all, -1.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, two, [("p", "a", "a", "bionet.exp_cond_stdp", :all, 6.0, 1.0, [])]) == "build_failed"
    @test build_code(0.1, 1, two, [("p", "a", "a", "bionet.exp_cond", :all, 1.0, 1.0, [])]) == "ok"
end
