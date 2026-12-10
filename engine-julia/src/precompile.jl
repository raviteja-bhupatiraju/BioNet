# Precompile workload (plan section 12). Runs only while the package is being precompiled.

function _default_ir_line(id::String)
    kind, irk, maxdt, params = BUILTIN_TABLE[id]
    ps = Any[Dict("name" => p.name, "dim" => Any[0, 0, 0], "unit_label" => "", "default" => p.default,
        "min" => p.min, "max" => p.max, "live" => true, "doc" => "") for p in params]
    states = kind === :lif ? Any[Dict("name" => "v", "dim" => Any[0, 1, 0], "unit_label" => "mV",
        "init" => Dict("Var" => "v_rest"), "doc" => "")] : Any[]
    return json_string(Dict("LoadComponent" => Dict("id" => id, "name" => id, "kind" => String(irk),
        "version" => "0.1.0", "rung" => 4, "params" => ps, "states" => states, "ports" => Any[], "odes" => Any[],
        "solver" => "ExactLinear", "max_dt_ms" => maxdt, "events" => Any[], "differentiable" => "None")))
end

const _PRECOMPILE_BUILD = """{"Build":{"dt_ms":0.1,"seed":2026,"pops":[{"id":"in","size":50,"component":"bionet.poisson","params":[["rate",0.05]]},{"id":"exc","size":40,"component":"bionet.lif","params":[["i_e",120.0]]},{"id":"inh","size":10,"component":"bionet.lif","params":[["i_e",120.0]]}],"projs":[{"id":"in_exc","pre":"in","post":"exc","synapse":"bionet.exp_cond","conn":{"FixedProb":0.2},"weight":2.0,"delay_ms":1.5,"params":[]},{"id":"exc_exc","pre":"exc","post":"exc","synapse":"bionet.exp_cond_stdp","conn":{"FixedInDegree":5},"weight":1.0,"delay_ms":2.0,"params":[]},{"id":"exc_inh","pre":"exc","post":"inh","synapse":"bionet.exp_cond","conn":"AllToAll","weight":1.0,"delay_ms":1.0,"params":[]}]}}"""

function _precompile_workload()
    eng = Engine(IOBuffer())
    lines = String[
        "{\"Hello\":{\"protocol\":1}}",
        _default_ir_line("bionet.lif"),
        _PRECOMPILE_BUILD,
        "{\"Probe\":{\"pop\":\"exc\",\"state\":\"v\",\"neurons\":[0,3]}}",
        "{\"Probe\":{\"pop\":\"exc\",\"state\":\"i_syn\",\"neurons\":[1]}}",
        "{\"Step\":{\"steps\":20}}",
        "{\"SetParam\":{\"pop\":\"exc\",\"name\":\"i_e\",\"value\":130.0}}",
        "{\"SetParam\":{\"pop\":\"zzz\",\"name\":\"i_e\",\"value\":130.0}}",
        "\"Checkpoint\"",
        "{\"Step\":{\"steps\":5}}",
        "{\"Seek\":{\"step\":3}}",
        "{\"Seek\":{\"step\":25}}",
        "{not json",
        "{\"Frobnicate\":{}}",
        "{\"Run\":{\"speed\":0.0}}",
        "\"Pause\"",
    ]
    for l in lines
        handle_line!(eng, l)
    end
    for _ in 1:3
        run_slice!(eng)
    end
    flush_out!(eng)
    handle_line!(eng, "\"Pause\"")
    spec = decode_command(_PRECOMPILE_BUILD).spec
    sim = build_sim(spec, default_registry(); P = 2, threaded = true)
    for _ in 1:3
        sim_step!(sim)
    end
    state_hash(sim)
    snapshot_bytes(sim)
    seek!(sim, Int64(1))
    json_string(parse_json(_PRECOMPILE_BUILD))
    return nothing
end

if ccall(:jl_generating_output, Cint, ()) == 1
    let
        ccall(:jl_tag_newly_inferred_enable, Cvoid, ())
        try
            _precompile_workload()
        finally
            ccall(:jl_tag_newly_inferred_disable, Cvoid, ())
        end
    end
end

# Explicit statements for the process-start path, which the in-process workload does not run (no sockets there).
precompile(main, (Vector{String},))
precompile(run_loop!, (Engine, Channel{String}))
precompile(Base.write, (Sockets.TCPSocket, Vector{UInt8}))
precompile(Base.flush, (Sockets.TCPSocket,))
precompile(Base.readline, (Sockets.TCPSocket,))
precompile(Base.eof, (Sockets.TCPSocket,))
precompile(Base.take!, (Channel{String},))
precompile(Base.put!, (Channel{String}, String))
precompile(Engine, (Sockets.TCPSocket,))
