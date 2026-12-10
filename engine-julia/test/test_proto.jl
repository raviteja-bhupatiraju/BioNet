using BioNetEngine: decode_command, ProtoError, HelloCmd, LoadComponentCmd, BuildCmd, RunCmd, PauseCmd, StepCmd,
    SetParamCmd, ProbeCmd, CheckpointCmd, SeekCmd, ShutdownCmd, write_ready, write_component_loaded, write_built,
    write_error, write_stats, write_frame, engine_version, ProbeSpec

function code_of(line)
    try
        decode_command(line)
        return "ok"
    catch e
        e isa ProtoError && return e.code
        rethrow()
    end
end

@testset "decode examples" begin
    @test decode_command("""{"Hello":{"protocol":1}}""") == HelloCmd(1)
    lc = decode_command(CMD_EXAMPLES[2])
    @test lc isa LoadComponentCmd && lc.id == "bionet.syn.exp_cond" && lc.kind === :Synapse && lc.version == "0.1.0"
    b = decode_command(CMD_EXAMPLES[3])
    @test b isa BuildCmd
    sp = b.spec
    @test sp.dt_ms == 0.1 && sp.seed === UInt64(2026)
    @test [p.id for p in sp.pops] == ["in", "exc"] && sp.pops[1].size == 20
    @test sp.pops[1].params == [("rate", 0.05)] && sp.pops[2].params == [("i_e", 120.0)]
    q = sp.projs[1]
    @test q.id == "in_exc" && q.conn.kind === :fixed_prob && q.conn.p == 0.3 && q.weight == 2.0 && q.delay_ms == 1.5
    @test decode_command("""{"Run":{"speed":0.0}}""") == RunCmd(0.0)
    @test decode_command("\"Pause\"") isa PauseCmd
    @test decode_command("""{"Step":{"steps":10}}""") == StepCmd(10)
    @test decode_command("""{"SetParam":{"pop":"exc","name":"i_e","value":300.0}}""") == SetParamCmd("exc", "i_e", 300.0)
    pc = decode_command("""{"Probe":{"pop":"exc","state":"v","neurons":[0,3]}}""")
    @test pc isa ProbeCmd && pc.pop == "exc" && pc.state == "v" && pc.neurons == [0, 3]
    @test decode_command("\"Checkpoint\"") isa CheckpointCmd
    @test decode_command("""{"Seek":{"step":1000}}""") == SeekCmd(1000)
    @test decode_command("\"Shutdown\"") isa ShutdownCmd
    for (js, k) in [("\"AllToAll\"", :all_to_all), ("\"OneToOne\"", :one_to_one), ("{\"FixedInDegree\":7}", :fixed_indegree)]
        s = replace(CMD_EXAMPLES[3], "{\"FixedProb\":0.3}" => js)
        @test decode_command(s).spec.projs[1].conn.kind === k
    end
end

@testset "decode errors and coercions" begin
    @test decode_command("""{"Run":{"speed":0}}""") == RunCmd(0.0)
    @test code_of("""{"Seek":{"step":18446744073709551615}}""") == "bad_command"
    @test code_of("""{"Frobnicate":{}}""") == "unknown_command"
    @test code_of("""{"Step":{}}""") == "bad_command"
    @test code_of("\"Nope\"") == "unknown_command"
    @test code_of("""{"Hello":{"protocol":1},"x":1}""") == "bad_command"
    @test code_of("{not json") == "bad_json"
end

@testset "writers" begin
    s(f, args...) = String(take!(let io = IOBuffer(); f(io, args...); io end))
    @test s(write_ready) == "{\"Ready\":{\"protocol\":1,\"engine\":\"bionet-julia\",\"engine_version\":\"$(engine_version())\"}}\n"
    @test occursin(r"^0\.1\.0\+julia1\.\d+\.\d+\+threads\d+$", engine_version())
    @test s(write_component_loaded, "bionet.syn.exp_cond", "0123456789abcdef", 812.5) ==
          "{\"ComponentLoaded\":{\"id\":\"bionet.syn.exp_cond\",\"hash\":\"0123456789abcdef\",\"compile_ms\":812.5}}\n"
    @test s(write_built, 35, 165, 123456) == "{\"Built\":{\"neurons\":35,\"synapses\":165,\"bytes\":123456}}\n"
    @test s(write_error, "unknown_pop", "no population or projection with id \"x\"") ==
          "{\"Error\":{\"code\":\"unknown_pop\",\"message\":\"no population or projection with id \\\"x\\\"\"}}\n"
    @test s(write_stats, NaN, Inf, 1.0) == "{\"Stats\":{\"ns_per_neuron_step\":0.0,\"ns_per_syn_event\":0.0,\"realtime_factor\":1.0}}\n"
    sim = build(0.1, 1, [("exc", 6, "bionet.lif", [])], [])
    sim.n = 10
    sl = sim.pops[1].spikes
    sl.idx[1] = 1; sl.idx[2] = 6; sl.n = 2
    push!(sim.probes, ProbeSpec("exc.v", 1, "v", [1, 2], Float32[-65.5, -70.0]))
    @test s(write_frame, sim, false) ==
          "{\"Frame\":{\"step\":10,\"t_ms\":1.0,\"spikes\":[[\"exc\",[0,5]]],\"probes\":[[\"exc.v\",[-65.5,-70.0]]]}}\n"
    @test s(write_frame, sim, true) ==
          "{\"Frame\":{\"step\":10,\"t_ms\":1.0,\"spikes\":[],\"probes\":[[\"exc.v\",[-65.5,-70.0]]]}}\n"
end
