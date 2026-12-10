# CONTRACT A2/A4: per-synapse generated plasticity and projection probes (docs/plans/l-plasticity.md).
using BioNetEngine: add_probe!, seek!, checkpoint!, set_param!, ProtoError, PlastProj, plast_src_cols, PopPlan

# Vendored fixtures: crates/bionet-codegen-julia/tests/fixtures/stdp_{add,curr}.bn through the real codegen.
function plast_fixture(name)
    dir = joinpath(@__DIR__, "fixtures")
    src = read(joinpath(dir, name * ".jl"), String)
    h = match(r"const CONTENT_HASH = \"([0-9a-f]{16})\"", src)[1]
    mname = match(r"^module (\S+)"m, src)[1]
    return src, String(mname), String(h), String(strip(read(joinpath(dir, name * ".ir.json"), String)))
end

function plast_registry()
    reg = gen_registry("lif")
    for name in ("stdp_add", "stdp_curr")
        src, mname, h, ir = plast_fixture(name)
        script = write_fake_codegen(mktempdir(); source = src, module_name = mname, hash = h)
        withenv("BIONET_CODEGEN_JULIA" => script) do
            BNE.load_component!(reg, decode_command("{\"LoadComponent\":" * ir * "}"))
        end
    end
    return reg
end
const PREG = plast_registry()

pbuild(net; P = 1, threaded = false) = Base.invokelatest(build_sim, spec_of(net...), PREG; P = P, threaded = threaded)
pbuild_code(net) = try
    pbuild(net); "ok"
catch e
    e isa BuildError ? e.code : rethrow()
end

# Value of state column `col` of canonical synapse id s (1-based) of a plasticity projection.
function plast_state(q, s, col)
    c = q.csc_of[s]
    k = findfirst(k -> c < q.cstart[k + 1], eachindex(q.S))
    return q.S[k][c - q.cstart[k] + 1, col]
end

G2shadow() = (G2()[1:3]..., vcat(G2()[4], [("shadow", "in", "exc", "bionet.test.stdp_add", :all, 2.0, 0.1, [])]))
CURRNET(; w = 3.0) = (0.1, 11, [("src", 40, "bionet.poisson", ["rate" => 0.05]), ("post", 30, "test.lif", [])],
    [("pl", "src", "post", "bionet.test.stdp_curr", (:prob, 0.3), w, 1.0, [])])

@testset "load: plasticity kind accepted, on_post! warm-up" begin
    @test PREG["bionet.test.stdp_add"].ir_kind === :Plasticity
    @test PREG["bionet.test.stdp_curr"].base.ctx_args && !PREG["bionet.test.stdp_add"].base.ctx_args
end

@testset "generated additive STDP equals builtin exp_cond_stdp (G2, 10 s)" begin
    sim = pbuild(G2shadow())
    @test spikes_hash(run_record!(sim, 2000)) == 0x45F5C37FDAB1F675     # the observer does not perturb G2
    run_record!(sim, 98_000)
    b = sim.projs[sim.proj_by_id["in_exc"]]
    q = sim.projs[sim.proj_by_id["shadow"]]
    @test q isa PlastProj && length(q.targets) == 200
    maxdiff, maxmove = 0.0, 0.0
    for i in 1:b.n_pre, s in b.row_ptr[i]:(b.row_ptr[i + 1] - 1)
        j = Int(b.targets[s])
        ws = plast_state(q, (i - 1) * 10 + j, 1)
        maxdiff = max(maxdiff, abs(ws - b.w[s]))
        maxmove = max(maxmove, abs(b.w[s] - 2.0))
    end
    @info "STDP equivalence over 10 s" maxdiff maxmove
    @test maxdiff <= 1e-9
    @test maxmove > 0.05
end

@testset "projection probes (builtin and generated)" begin
    sim = pbuild(G2shadow())
    run_record!(sim, 500)
    add_probe!(sim, "in_exc", "w", [0, 1, 2])
    add_probe!(sim, "in_exc", "x_pre", [0, 19])
    add_probe!(sim, "in_exc", "y_post", [3])
    add_probe!(sim, "inh_exc", "g", [0])
    add_probe!(sim, "shadow", "w", [0, 7, 199])
    add_probe!(sim, "shadow", "x", [7])
    run_record!(sim, 700)
    BNE.sample_probes!(sim)
    b = sim.projs[sim.proj_by_id["in_exc"]]
    q = sim.projs[sim.proj_by_id["shadow"]]
    pr(key) = sim.probes[findfirst(p -> p.key == key, sim.probes)].vals
    @test pr("in_exc.w") == Float32.(b.w[1:3])
    @test pr("in_exc.x_pre") == Float32.(b.x_pre[[1, 20]])
    @test pr("in_exc.y_post") == Float32.([b.y_post[4]])
    @test pr("inh_exc.g") == Float32.([sim.projs[sim.proj_by_id["inh_exc"]].g[1]])
    @test pr("shadow.w") == Float32.([plast_state(q, s, 1) for s in (1, 8, 200)])
    @test pr("shadow.x") == Float32.([plast_state(q, 8, 2)])
    code(f) = try
        f(); "ok"
    catch e
        e isa ProtoError ? e.code : rethrow()
    end
    @test code(() -> add_probe!(sim, "in_exc", "nope", [0])) == "unknown_state"
    @test code(() -> add_probe!(sim, "exc_exc", "x_pre", [0])) == "unknown_state"
    @test code(() -> add_probe!(sim, "in_exc", "w", [length(b.w)])) == "bad_neuron_index"
    @test code(() -> add_probe!(sim, "in_exc", "x_pre", [20])) == "bad_neuron_index"
    @test code(() -> add_probe!(sim, "shadow", "w", [200])) == "bad_neuron_index"
    @test code(() -> add_probe!(sim, "zzz", "w", [0])) == "unknown_pop"
    add_probe!(sim, "in_exc", "w", Int[])
    @test findfirst(p -> p.key == "in_exc.w", sim.probes) === nothing
    # lumped generated synapse: states per post neuron
    g = build_gen1()
    run_record!(g, 50)
    BNE.sample_probes!(g)
    add_probe!(g, "ps", "i_syn", [0, 299])
    G = vcat(g.projs[1].G...)
    @test g.probes[1].key == "ps.i_syn" && g.probes[1].vals == Float32.(G[[1, 300], 1])
end

@testset "per-synapse init, post-state reads, output sum, P-invariance" begin
    ref = nothing
    for (P, thr) in [(1, false), (3, false), (4, true), (7, true)]
        sim = pbuild(CURRNET(); P = P, threaded = thr)
        q = sim.projs[1]
        @test q.p[1] == 3.0                                      # w0 <- ProjSpec.weight
        w0 = [plast_state(q, s, 1) for s in eachindex(q.targets)]
        @test all(x -> 1.5 <= x < 4.5, w0) && length(unique(w0)) == length(w0)
        rec = run_record!(sim, 3000)
        cur = (state_hash(sim), rec, [plast_state(q, s, 1) for s in eachindex(q.targets)], w0)
        ref === nothing && (ref = cur)
        @test cur == ref
    end
    @test count(r -> r[2] == 1, ref[2]) > 10                    # the post population spikes (driven by i_syn)
    @test ref[3] != ref[4]                                        # weights moved (on_pre with v, on_post)
end

@testset "seek and checkpoint reproduce weights bit-exactly" begin
    sim = pbuild(CURRNET())
    run_record!(sim, 400)
    checkpoint!(sim)
    run_record!(sim, 600)
    h = state_hash(sim)
    w = copy(sim.projs[1].S[1][:, 1])
    Base.invokelatest(seek!, sim, Int64(400))
    run_record!(sim, 600)
    @test state_hash(sim) == h && sim.projs[1].S[1][:, 1] == w
    Base.invokelatest(seek!, sim, Int64(0))
    run_record!(sim, 1000)
    @test state_hash(sim) == h
    set_param!(sim, "pl", "a_plus", 0.2)                          # live param of a plasticity projection
    @test BNE.param(sim, "pl", "a_plus") == 0.2
end

palloc_steps(sim, n) = @allocated (for _ in 1:n; BNE.sim_step!(sim); end)
function palloc(sim, n)
    for _ in 1:3
        stepsim!(sim)
    end
    return Base.invokelatest(palloc_steps, sim, n)
end

@testset "zero allocation" begin
    for P in (1, 3)
        @test palloc(pbuild(CURRNET(); P = P), 500) == 0
        @test palloc(pbuild(G2shadow(); P = P), 500) == 0
    end
end

@testset "build rules" begin
    @test pbuild_code(CURRNET()) == "ok"
    # output into a builtin post population
    lifpost = (0.1, 1, [("src", 5, "bionet.poisson", []), ("post", 3, "bionet.lif", [])],
        [("pl", "src", "post", "bionet.test.stdp_curr", :all, 1.0, 1.0, [])])
    @test pbuild_code(lifpost) == "build_failed"
    # observer onto bionet.poisson and bionet.lif
    obs(post) = (0.1, 1, [("src", 5, "bionet.poisson", []), ("post", 3, post, [])],
        [("pl", "src", "post", "bionet.test.stdp_add", :all, 1.0, 1.0, [])])
    @test pbuild_code(obs("bionet.poisson")) == "ok" && pbuild_code(obs("bionet.lif")) == "ok"
    # a plasticity component is not a population
    @test pbuild_code((0.1, 1, [("p", 3, "bionet.test.stdp_add", [])], [])) == "build_failed"
    # delay below one step
    bad = CURRNET()
    @test pbuild_code((bad[1:3]..., [(bad[4][1][1:6]..., 0.01, [])])) == "build_failed"
    # In port v cannot bind to a Poisson post (no states)
    gm = PREG["bionet.test.stdp_curr"].base
    spec = spec_of(0.1, 1, [("s", 1, "bionet.poisson", [])], []).pops[1]
    pp = PopPlan(spec, PREG["bionet.poisson"], nothing, Float64[0.01], 0.0)
    @test occursin("port mismatch", plast_src_cols(gm, pp))
end

@testset "server: projection probe frame key" begin
    eng = new_engine()
    hello!(eng)
    @test haskey(feed(eng, spec_json(G2()...))[1], "Built")
    @test isempty(feed(eng, "{\"Probe\":{\"pop\":\"in_exc\",\"state\":\"w\",\"neurons\":[0,1]}}"))
    r = feed(eng, "{\"Step\":{\"steps\":3}}")
    f = r[1]["Frame"]
    @test f["probes"][1][1] == "in_exc.w" && f["probes"][1][2] == [2.0, 2.0]
end

@testset "per-event overhead (1 thread, informational)" begin
    # Marginal cost of one arrival (on_pre!) = time difference between two pre rates over the event
    # difference (same synapse count, so per-synapse integration cancels); then the integration cost.
    net(rate; proj = true) = (0.1, 3, [("src", 1000, "bionet.poisson", ["rate" => rate]), ("post", 100, "test.lif", [])],
        proj ? [("obs", "src", "post", "bionet.test.stdp_add", :all, 1.0, 0.1, [])] : [])
    function tsim(n)
        s = pbuild(n)
        run_record!(s, 200)
        ev0, tstart = s.ctr_syn_events, time_ns()
        for _ in 1:2000
            stepsim!(s)
        end
        return Float64(time_ns() - tstart), s.ctr_syn_events - ev0
    end
    best(n) = (r = [tsim(n) for _ in 1:3]; (minimum(first, r), r[1][2]))
    tb, _ = best(net(0.05; proj = false))
    t1, e1 = best(net(0.05))
    t2, e2 = best(net(0.2))
    per_event = (t2 - t1) / (e2 - e1)
    per_syn_step = (t1 - tb - e1 * per_event) / (100_000 * 2000)
    @info "plasticity cost (1 thread)" ns_per_event = per_event ns_per_synapse_step = per_syn_step events = e2
    @test e2 > e1 > 0
end
