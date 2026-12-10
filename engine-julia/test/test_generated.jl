using BioNetEngine: load_generated!, ProtoError, state_hash, GeneratedHost

function load_code(f)
    try
        f()
        return "ok"
    catch e
        e isa ProtoError && return e.code
        rethrow()
    end
end

@testset "1 direct module" begin
    gm = load_generated!("BN_bionet_test_lif_0123456789abcdef", "0123456789abcdef", GOLDEN_LIF)
    @test gm.component_id == "test.lif"
    @test length(gm.live) == 5 && gm.baked_names == ["c_m"] && gm.baked_values == [250.0]
    @test gm.in_names == ["i_syn"] && gm.nspkout == 1 && gm.state_names == ["v"]
    @test gm.max_dt == 0.5
    S = zeros(1, 1); R = zeros(Int32, 1); X = fill(600.0, 1, 1); SPK = zeros(Int32, 1, 1); nspk = zeros(Int, 1)
    p = Float64[pi.default for pi in gm.live]
    function drive(gm, S, R, p, X, SPK, nspk)
        gm.kernel.init!(S, R, p)
        spikes = Int[]
        for n in 0:399
            gm.kernel.step!(S, R, p, X, SPK, nspk, n * 0.1, 0.1)
            nspk[1] > 0 && push!(spikes, n)
        end
        return spikes
    end
    @test Base.invokelatest(drive, gm, S, R, p, X, SPK, nspk) == [107, 213, 319]
end

@testset "2 reload does not re-include" begin
    a = load_generated!("BN_bionet_test_lif_0123456789abcdef", "0123456789abcdef", GOLDEN_LIF)
    b = load_generated!("BN_bionet_test_lif_0123456789abcdef", "0123456789abcdef", GOLDEN_LIF)
    @test a.mod === b.mod
end

@testset "3 engine and fake codegen" begin
    eng = new_engine()
    @test feed(eng, "{\"Hello\":{\"protocol\":1}}")[1] isa Dict
    function load_with(key; mode = :ok, id = "test.lif", kind = :Neuron)
        script = fake_for(key; mode = mode)
        withenv("BIONET_CODEGEN_JULIA" => script) do
            feed(eng, ir_line(id, kind))
        end
    end
    r = load_with("lif")
    @test r[1]["ComponentLoaded"]["id"] == "test.lif" && r[1]["ComponentLoaded"]["hash"] == "0123456789abcdef"
    @test haskey(r[1]["ComponentLoaded"], "compile_ms")
    r = load_with("expcond")
    @test r[1]["Error"]["code"] == "kernel_mismatch"
    r = load_with("lif"; mode = :fail)
    @test r[1]["Error"]["code"] == "codegen_error" && occursin("UnknownVar", r[1]["Error"]["message"])
    @test feed(eng, "{\"Hello\":{\"protocol\":1}}")[1] isa Dict
    r = load_with("lif"; mode = :badinput)
    @test r[1]["Error"]["code"] == "codegen_bad_input"
    r = load_with("lif"; mode = :garbage)
    @test r[1]["Error"]["code"] == "codegen_error"
    r = withenv("BIONET_CODEGEN_JULIA" => nothing, "PATH" => "/nonexistent") do
        feed(eng, ir_line("test.lif", :Neuron))
    end
    @test r[1]["Error"]["code"] == "codegen_unavailable"
    r = feed(eng, "{\"Hello\":{\"protocol\":1}}")
    @test haskey(r[1], "Ready")
    r = feed(eng, ir_line("x.adapter", :Adapter))   # Plasticity is supported since CONTRACT A4
    @test r[1]["Error"]["code"] == "unsupported"
end

@testset "4 compile and alloc failures" begin
    eng = new_engine()
    hello!(eng)
    script = fake_for("badsyn")
    r = withenv("BIONET_CODEGEN_JULIA" => script) do
        feed(eng, ir_line("test.lif", :Neuron))
    end
    @test r[1]["Error"]["code"] == "kernel_compile"
    script = fake_for("alloc")
    r = withenv("BIONET_CODEGEN_JULIA" => script) do
        feed(eng, ir_line("test.lif_alloc", :Neuron))
    end
    @test r[1]["Error"]["code"] == "kernel_alloc"
    r = feed(eng, "{\"Hello\":{\"protocol\":1}}")
    @test haskey(r[1], "Ready")
end

@testset "5 generated timing" begin
    net = gen1_spec()
    net = (net[1], net[2], [net[3][1][1:3]..., ["rate" => 0.0]] |> x -> Any[(net[3][1][1], net[3][1][2], net[3][1][3], ["rate" => 0.0]), net[3][2], net[3][3]], net[4])
    reg = cached_gen_registry("lif", "curr")
    sim = Base.invokelatest(build_sim, spec_of(net...), reg; P = 1, threaded = false)
    post = sim.pops[3]
    pp = sim.projs[2]
    vs = Float64[]; gs = Float64[]
    pre_spikes = Int[]
    for k in 0:51
        stepsim!(sim)
        sim.pops[2].spikes.n > 0 && push!(pre_spikes, k)
        push!(vs, post.S[1][1, 1]); push!(gs, pp.G[1][1, 1])
    end
    @test pre_spikes == [41]
    @test abs(vs[51] + 70) < 1e-12
    a = -1 / 20; E = exp(a * 0.1); F = expm1(a * 0.1) / a
    v = -70.0
    for step in 0:51
        x = step == 51 ? 100.0 : 0.0
        b = -70 / 20 + x / 250
        v = E * v + F * b
    end
    @test vs[52] === v
    @test gs[52] === 100.0 * exp((-1.0 / 5.0) * 0.1)
end

@testset "6 port and family mismatches" begin
    reg = cached_gen_registry("lif", "curr", "expcond")
    pops = [("a", 5, "bionet.poisson", []), ("post", 3, "test.lif", [])]
    msg = try
        Base.invokelatest(build_sim, spec_of(0.1, 1, pops, [("p", "a", "post", "bionet.syn.exp_cond", :all, 1.0, 1.0, [])]), reg; P = 1)
        ""
    catch e
        e isa BuildError || rethrow()
        e.code * ":" * e.msg
    end
    @test startswith(msg, "build_failed") && occursin("port mismatch", msg)
    @test build_code(0.1, 1, pops, [("p", "a", "post", "bionet.exp_cond", :all, 1.0, 1.0, [])]; reg = reg) == "build_failed"
    pops2 = [("a", 5, "bionet.poisson", []), ("n", 3, "bionet.lif", [])]
    @test build_code(0.1, 1, pops2, [("p", "a", "n", "test.syn.exp_curr", :all, 1.0, 1.0, [])]; reg = reg) == "build_failed"
end

@testset "7 weight rule" begin
    reg = cached_gen_registry("lif", "curr")
    net = gen1_spec()
    # D4: a `w` entry in ProjSpec.params is ignored, ProjSpec.weight wins
    withw = (net[1], net[2], net[3], [("ps", "src", "post", "test.syn.exp_curr", (:indeg, 10), 50.0, 1.0, ["w" => 1.0]), net[4][2]])
    sim = Base.invokelatest(build_sim, spec_of(withw...), reg; P = 1)
    @test sim.projs[1].p[2] == 50.0
    sim = build_gen1()
    @test sim.projs[1].p[2] == 50.0 && sim.projs[2].p[2] == 100.0
    # builtin: declared-but-non-canonical params are ignored, undeclared ones fail
    ir = Dict{String,Any}("LoadComponent" => Dict{String,Any}("id" => "bionet.exp_cond", "name" => "exp_cond",
        "kind" => "Synapse", "version" => "0.1.0", "rung" => 3,
        "params" => Any[
            Dict{String,Any}("name" => "tau_syn", "dim" => Any[1, 0, 0], "unit_label" => "ms", "default" => 5.0, "min" => 0.1, "max" => 100.0, "live" => true, "doc" => ""),
            Dict{String,Any}("name" => "e_rev", "dim" => Any[0, 1, 0], "unit_label" => "mV", "default" => 0.0, "min" => -100.0, "max" => 50.0, "live" => true, "doc" => ""),
            Dict{String,Any}("name" => "tau_rise", "dim" => Any[1, 0, 0], "unit_label" => "ms", "default" => 0.5, "min" => 0.1, "max" => 100.0, "live" => true, "doc" => "")],
        "states" => Any[], "ports" => Any[], "odes" => Any[], "solver" => "ExactLinear", "max_dt_ms" => 0.5,
        "events" => Any[], "differentiable" => "None"))
    reg2 = default_registry()
    BNE.load_component!(reg2, decode_command(json_string(ir)))
    @test reg2["bionet.exp_cond"].extra_params == ["tau_rise"]
    pops = [("a", 5, "bionet.poisson", []), ("n", 3, "bionet.lif", [])]
    @test build_code(0.1, 1, pops, [("p", "a", "n", "bionet.exp_cond", :all, 1.0, 1.0, ["tau_rise" => 500.0])]; reg = reg2) == "ok"
    @test build_code(0.1, 1, pops, [("p", "a", "n", "bionet.exp_cond", :all, 1.0, 1.0, ["tau_x" => 1.0])]; reg = reg2) == "build_failed"
end

@testset "8 setparam on generated" begin
    eng = new_engine()
    hello!(eng)
    for key in ("lif", "curr")
        id, kind, = FIXTURES[key]
        withenv("BIONET_CODEGEN_JULIA" => fake_for(key)) do
            @test haskey(feed(eng, ir_line(id, kind))[1], "ComponentLoaded")
        end
    end
    r = feed(eng, spec_json(gen1_spec()...))
    @test haskey(r[1], "Built")
    sp(name, v) = feed(eng, "{\"SetParam\":{\"pop\":\"post\",\"name\":\"$name\",\"value\":$v}}")
    @test isempty(sp("tau_m", 10.0))
    @test eng.sim.pops[3].p[1] == 10.0
    @test sp("c_m", 100.0)[1]["Error"]["code"] == "param_not_live"
    @test sp("tau_m", 500.0)[1]["Error"]["code"] == "param_out_of_range"
    @test sp("nope", 1.0)[1]["Error"]["code"] == "unknown_param"
    r = feed(eng, "{\"Step\":{\"steps\":20}}")
    @test count(x -> haskey(x, "Frame"), r) == 20 && haskey(r[end], "Stats")
end

@testset "9 override module" begin
    eng = new_engine()
    hello!(eng)
    for key in ("lif", "curr")
        id, kind, = FIXTURES[key]
        withenv("BIONET_CODEGEN_JULIA" => fake_for(key)) do
            feed(eng, ir_line(id, kind))
        end
    end
    id, kind, src, mname, h = FIXTURES["override"]
    dir = mktempdir()
    script = write_fake_codegen(dir; mode = :ok_log, source = src, module_name = mname, hash = h)
    net = gen1_spec()
    net = (net[1], net[2], Any[net[3][1], net[3][2], ("post", 300, "test.lif", ["c_m" => 500.0])], net[4])
    r = withenv("BIONET_CODEGEN_JULIA" => script) do
        feed(eng, spec_json(net...))
    end
    @test haskey(r[1], "Built")
    @test eng.sim.pops[3].gm.module_name == "BN_bionet_test_lif_0123456789abcdea"
    @test strip(read(joinpath(dir, "args.txt"), String)) == "--override c_m=500.0"
end

@testset "10 edited component replaces the old module" begin
    # The module cache key is the module name, which embeds the content hash, so an edited
    # component (new hash) is included fresh and replaces the registry entry for its id.
    reg = BNE.default_registry()
    h1, _ = load_fixture!(reg, "lif")
    old = reg["test.lif"].base
    h2 = "fedcba9876543210"
    src = replace(GOLDEN_LIF, "0123456789abcdef" => h2, "const MAX_DT = 0.5" => "const MAX_DT = 0.25")
    script = write_fake_codegen(mktempdir(); source = src, module_name = "BN_bionet_test_lif_$h2", hash = h2)
    cmd = decode_command(ir_line("test.lif", :Neuron))
    h, _ = withenv("BIONET_CODEGEN_JULIA" => script) do
        BNE.load_component!(reg, cmd)
    end
    @test h1 == "0123456789abcdef" && h == h2
    new = reg["test.lif"].base
    @test new.mod !== old.mod && new.max_dt == 0.25 && new.module_name == "BN_bionet_test_lif_$h2"
end
