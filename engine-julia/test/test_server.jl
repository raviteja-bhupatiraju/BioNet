using BioNetEngine: parse_json
using Sockets

g2line() = spec_json(G2()...)

@testset "hello and framing" begin
    eng = new_engine()
    r = feed(eng, "{\"Step\":{\"steps\":1}}")
    @test r[1]["Error"]["code"] == "protocol_mismatch"
    r = feed(eng, "{\"Hello\":{\"protocol\":2}}")
    @test r[1]["Error"]["code"] == "protocol_mismatch"
    BNE.handle_line!(eng, "{\"Hello\":{\"protocol\":1}}")
    @test String(take!(eng.io)) == "{\"Ready\":{\"protocol\":1,\"engine\":\"bionet-julia\",\"engine_version\":\"$(BNE.engine_version())\"}}\n"
    @test feed(eng, "{not json")[1]["Error"]["code"] == "bad_json"
    @test feed(eng, "{\"Frobnicate\":{}}")[1]["Error"]["code"] == "unknown_command"
    @test isempty(feed(eng, ""))
    @test feed(eng, "{\"Step\":{\"steps\":1}}")[1]["Error"]["code"] == "not_built"
end

@testset "build, probe, step, seek" begin
    eng = new_engine()
    hello!(eng)
    r = feed(eng, g2line())
    @test r[1]["Built"]["neurons"] == 35 && r[1]["Built"]["synapses"] == 165 && r[1]["Built"]["bytes"] > 0
    @test isempty(feed(eng, "{\"Probe\":{\"pop\":\"exc\",\"state\":\"v\",\"neurons\":[0,3]}}"))
    r = feed(eng, "{\"Step\":{\"steps\":5}}")
    frames = [x["Frame"] for x in r if haskey(x, "Frame")]
    first5 = Dict(f["step"] => f["spikes"] for f in frames)
    @test length(frames) == 5 && [f["step"] for f in frames] == 1:5
    @test all(f -> f["t_ms"] === f["step"] * 0.1, frames)
    @test all(f -> length(f["probes"]) == 1 && f["probes"][1][1] == "exc.v" && length(f["probes"][1][2]) == 2, frames)
    @test haskey(r[end], "Stats") && length(r) == 6
    st = r[end]["Stats"]
    @test all(isfinite, (st["ns_per_neuron_step"], st["ns_per_syn_event"], st["realtime_factor"]))
    for (st_, code) in [("nope", "unknown_state"), ]
        @test feed(eng, "{\"Probe\":{\"pop\":\"exc\",\"state\":\"$st_\",\"neurons\":[0]}}")[1]["Error"]["code"] == code
    end
    @test feed(eng, "{\"Probe\":{\"pop\":\"exc\",\"state\":\"v\",\"neurons\":[10]}}")[1]["Error"]["code"] == "bad_neuron_index"
    @test feed(eng, "{\"Probe\":{\"pop\":\"in\",\"state\":\"v\",\"neurons\":[0]}}")[1]["Error"]["code"] == "unknown_state"
    @test feed(eng, "{\"Probe\":{\"pop\":\"zzz\",\"state\":\"v\",\"neurons\":[0]}}")[1]["Error"]["code"] == "unknown_pop"
    @test isempty(feed(eng, "\"Checkpoint\""))
    # run to a step with spikes and remember frames
    r = feed(eng, "{\"Step\":{\"steps\":2000}}")
    orig = merge(first5, Dict(x["Frame"]["step"] => x["Frame"]["spikes"] for x in r if haskey(x, "Frame")))
    busy = first(sort([s for (s, sp) in orig if !isempty(sp)]))
    r = feed(eng, "{\"Seek\":{\"step\":$(busy - 1)}}")
    @test length(r) == 1 && r[1]["Frame"]["step"] == busy - 1 && r[1]["Frame"]["spikes"] == Any[]
    r = feed(eng, "{\"Step\":{\"steps\":1}}")
    @test r[1]["Frame"]["step"] == busy && r[1]["Frame"]["spikes"] == orig[busy]
    r = feed(eng, "{\"Seek\":{\"step\":3}}")
    @test length(r) == 1 && r[1]["Frame"]["step"] == 3 && r[1]["Frame"]["spikes"] == Any[]
    @test BNE.json_string(r[1]["Frame"]["t_ms"]) == "0.30000000000000004"
    r = feed(eng, "{\"Step\":{\"steps\":1}}")
    @test r[1]["Frame"]["step"] == 4 && r[1]["Frame"]["spikes"] == orig[4]
end

@testset "setparam errors and failed build" begin
    eng = new_engine()
    hello!(eng)
    @test feed(eng, "{\"SetParam\":{\"pop\":\"exc\",\"name\":\"i_e\",\"value\":1.0}}")[1]["Error"]["code"] == "not_built"
    feed(eng, g2line())
    sp(pop, name, v) = feed(eng, "{\"SetParam\":{\"pop\":\"$pop\",\"name\":\"$name\",\"value\":$v}}")
    @test sp("zzz", "i_e", 1.0)[1]["Error"]["code"] == "unknown_pop"
    @test sp("exc", "zzz", 1.0)[1]["Error"]["code"] == "unknown_param"
    @test sp("exc", "i_e", 1.0e9)[1]["Error"]["code"] == "param_out_of_range"
    @test sp("exc", "v_reset", -40.0)[1]["Error"]["code"] == "bad_value"
    @test isempty(sp("exc", "i_e", 130.0))
    @test isempty(sp("inh_exc", "tau_syn", 8.0))
    feed(eng, "{\"Step\":{\"steps\":7}}")
    bad = spec_json(0.1, 1, [("a", 2, "no.such", [])], [])
    @test feed(eng, bad)[1]["Error"]["code"] == "unknown_component"
    r = feed(eng, "{\"Step\":{\"steps\":1}}")
    @test r[1]["Frame"]["step"] == 8
end

@testset "real-time run (speed > 0) does not crash" begin
    # Regression: run_slice! waited with timedwait(...; pollint = 0.0002), which Julia rejects (< 1 ms) and which
    # killed the engine as soon as the app pressed Run in real-time mode. speed = 0.01 forces the waiting path.
    for speed in (1.0, 0.01)
        eng = new_engine()
        hello!(eng)
        feed(eng, g2line())
        @test isempty(feed(eng, "{\"Run\":{\"speed\":$(speed)}}"))
        for _ in 1:30
            BNE.run_slice!(eng)
        end
        BNE.flush_out!(eng)
        lines = split(String(take!(eng.io)), '\n'; keepempty = false)
        frames = [parse_json(l)["Frame"]["step"] for l in lines if startswith(l, "{\"Frame\"")]
        @test frames == 1:length(frames)
        speed == 1.0 && @test length(frames) > 0
        @test eng.running
        feed(eng, "\"Pause\"")
    end
end

@testset "run, pause, order" begin
    eng = new_engine()
    hello!(eng)
    feed(eng, g2line())
    @test feed(eng, "{\"Run\":{\"speed\":-1.0}}")[1]["Error"]["code"] == "bad_value"
    @test isempty(feed(eng, "{\"Run\":{\"speed\":0.0}}"))
    @test eng.running
    for _ in 1:3
        BNE.run_slice!(eng)
    end
    BNE.flush_out!(eng)
    lines = split(String(take!(eng.io)), '\n'; keepempty = false)
    steps = [parse_json(l)["Frame"]["step"] for l in lines]
    @test steps == 1:length(steps) && length(steps) > 10
    r = feed(eng, "\"Pause\"")
    @test length(r) == 1 && haskey(r[1], "Stats")
    @test !eng.running
    @test isempty(feed(eng, "\"Pause\""))
    # errors are answered in command order
    r = Any[]
    for l in ["{\"SetParam\":{\"pop\":\"zzz\",\"name\":\"i_e\",\"value\":1.0}}", "{bad", "{\"Probe\":{\"pop\":\"qq\",\"state\":\"v\",\"neurons\":[0]}}"]
        BNE.push_line!(eng, l)
    end
    BNE.process_pending!(eng)
    out = [parse_json(l)["Error"]["code"] for l in split(String(take!(eng.io)), '\n'; keepempty = false)]
    @test out == ["unknown_pop", "bad_json", "unknown_pop"]
end

@testset "pause does not cut a step short" begin
    eng = new_engine()
    hello!(eng)
    feed(eng, g2line())
    push!(eng.pending, BNE.decode_command("{\"Step\":{\"steps\":3000}}"))
    push!(eng.pending, BNE.decode_command("\"Pause\""))
    BNE.process_pending!(eng)
    lines = split(String(take!(eng.io)), '\n'; keepempty = false)
    @test length(lines) == 3001
    steps = [parse_json(l)["Frame"]["step"] for l in lines[1:3000]]
    @test steps == 1:3000
    @test haskey(parse_json(lines[end]), "Stats")
    @test eng.sim.n == 3000
end

@testset "subprocess tcp smoke" begin
    if get(ENV, "BIONET_SKIP_SUBPROCESS", "") == "1"
        @test_skip false
    else
        pkg = dirname(@__DIR__)
        function spawn()
            cmd = `$(Base.julia_cmd()) --startup-file=no --project=$pkg --threads=2 $(joinpath(pkg, "src", "main.jl"))`
            proc = open(cmd, "r+")
            port = nothing
            t = Timer(180) do _
                try; kill(proc); catch; end
            end
            while port === nothing
                l = readline(proc)
                m = match(r"^LISTENING (\d+)$", l)
                m === nothing || (port = parse(Int, m.captures[1]))
                isempty(l) && port === nothing && eof(proc) && error("engine exited early")
            end
            close(t)
            return proc, port
        end
        proc, port = spawn()
        sock = connect(ip"127.0.0.1", port)
        println(sock, "{\"Hello\":{\"protocol\":1}}"); flush(sock)
        r = parse_json(readline(sock))
        @test occursin("+threads2", r["Ready"]["engine_version"])
        println(sock, g2line()); flush(sock)
        @test haskey(parse_json(readline(sock)), "Built")
        println(sock, "{\"Run\":{\"speed\":0.0}}"); flush(sock)
        frames = Int[]
        while length(frames) < 50
            x = parse_json(readline(sock))
            haskey(x, "Frame") && push!(frames, x["Frame"]["step"])
        end
        println(sock, "\"Pause\""); flush(sock)
        got_stats = false
        while !got_stats
            x = parse_json(readline(sock))
            haskey(x, "Frame") && push!(frames, x["Frame"]["step"])
            got_stats = haskey(x, "Stats")
        end
        @test frames == 1:length(frames)
        println(sock, "\"Shutdown\""); flush(sock)
        t0 = time()
        while process_running(proc) && time() - t0 < 10
            sleep(0.05)
        end
        @test !process_running(proc)
        @test proc.exitcode == 0
        # stdin close
        proc2, port2 = spawn()
        close(proc2.in)
        t0 = time()
        while process_running(proc2) && time() - t0 < 10
            sleep(0.05)
        end
        @test !process_running(proc2) && proc2.exitcode == 0
        # socket close
        proc3, port3 = spawn()
        s3 = connect(ip"127.0.0.1", port3)
        close(s3)
        t0 = time()
        while process_running(proc3) && time() - t0 < 10
            sleep(0.05)
        end
        @test !process_running(proc3) && proc3.exitcode == 0
        process_running(proc3) && kill(proc3)
        try; close(proc3.in); catch; end
    end
end
