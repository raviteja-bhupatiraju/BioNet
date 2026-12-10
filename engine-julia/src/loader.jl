# Codegen CLI invocation and hot loading of generated modules (plan sections 6.3-6.8).

function codegen_path()::Union{Nothing,String}
    p = get(ENV, "BIONET_CODEGEN_JULIA", "")
    (!isempty(p) && isfile(p)) && return p
    w = Sys.which("bionet-codegen-julia")
    return w === nothing ? nothing : String(w)
end

function _trunc(s::AbstractString, n::Int = 1000)
    s = strip(String(s))
    return length(s) > n ? String(first(s, n)) * "..." : s
end

function _codegen_error_text(so::String, se::String)::String
    try
        t = parse_json(strip(first(split(so, '\n'; limit = 2))))
        if t isa Dict{String,Any} && haskey(t, "error") && t["error"] isa Dict{String,Any}
            e = t["error"]
            return string(get(e, "code", "?"), ": ", get(e, "message", ""))
        end
    catch
    end
    return _trunc(so * " " * se)
end

# Runs the codegen CLI; returns the parsed GeneratedModule object or throws ProtoError.
function run_codegen(path::String, ir_json::String, overrides::Vector{Tuple{String,Float64}})::Dict{String,Any}
    args = String[]
    for (k, v) in overrides
        push!(args, "--override")
        push!(args, string(k, "=", repr(v)))
    end
    out = IOBuffer()
    err = IOBuffer()
    proc = try
        run(pipeline(ignorestatus(Base.Cmd(vcat(path, args))); stdin = IOBuffer(ir_json), stdout = out, stderr = err))
    catch e
        throw(ProtoError("codegen_error", "cannot run codegen: " * _trunc(sprint(showerror, e))))
    end
    so = String(take!(out))
    se = String(take!(err))
    code = proc.exitcode
    if code == 0
        local t
        try
            t = parse_json(String(first(split(so, '\n'; limit = 2))))
        catch
            throw(ProtoError("codegen_error", "malformed codegen output"))
        end
        ok = t isa Dict{String,Any} && get(t, "module_name", nothing) isa String &&
             get(t, "hash", nothing) isa String && get(t, "source", nothing) isa String
        ok || throw(ProtoError("codegen_error", "malformed codegen output"))
        occursin(r"^BN_[A-Za-z0-9_]+_[0-9a-f]{16}$", t["module_name"]) ||
            throw(ProtoError("codegen_error", "malformed codegen output: bad module_name"))
        occursin(r"^[0-9a-f]{16}$", t["hash"]) || throw(ProtoError("codegen_error", "malformed codegen output: bad hash"))
        return t
    elseif code == 1
        throw(ProtoError("codegen_error", _codegen_error_text(so, se)))
    elseif code == 3
        throw(ProtoError("codegen_bad_input", _codegen_error_text(so, se)))
    end
    throw(ProtoError("codegen_error", "codegen exited with code $code: " * _trunc(se)))
end

# ---------------------------------------------------------------- hot load

@noinline _mismatch(msg::String) = throw(ProtoError("kernel_mismatch", msg))

function read_module_interface(@nospecialize(M), name::String, hash::String)::GenModule
    g(s::Symbol) = getglobal(M, s)
    for s in (:CODEGEN_VERSION, :COMPONENT_ID, :COMPONENT_VERSION, :CONTENT_HASH, :SOLVER, :MAX_DT, :NSTATE,
              :STATE_NAMES, :NLIVE, :LIVE_PARAM_NAMES, :LIVE_PARAM_DEFAULTS, :LIVE_PARAM_MIN, :LIVE_PARAM_MAX,
              :NBAKED, :BAKED_PARAM_NAMES, :BAKED_PARAM_VALUES, :NIN, :IN_PORT_NAMES, :IN_PORT_TYPES, :NSPKIN,
              :SPIKE_IN_PORT_NAMES, :NSPKOUT, :SPIKE_OUT_PORT_NAMES, :NOUT, :OUT_PORT_NAMES, :OUT_PORT_TYPES,
              :OUT_PORT_STATE_COLS, :HAS_REFRACTORY, :HAS_ON_PRE, :HAS_ON_POST, :HAS_ON_INPUT_SPIKE,
              :init!, :step!, :on_pre!)
        isdefined(M, s) || _mismatch("module $name does not define $s")
    end
    NSTATE = g(:NSTATE); NLIVE = g(:NLIVE); NBAKED = g(:NBAKED); NIN = g(:NIN)
    NSPKOUT = g(:NSPKOUT); NOUT = g(:NOUT)
    NSTATE == length(g(:STATE_NAMES)) || _mismatch("NSTATE mismatch")
    (NLIVE == length(g(:LIVE_PARAM_NAMES)) == length(g(:LIVE_PARAM_DEFAULTS)) == length(g(:LIVE_PARAM_MIN)) ==
     length(g(:LIVE_PARAM_MAX))) || _mismatch("NLIVE mismatch")
    NBAKED == length(g(:BAKED_PARAM_NAMES)) == length(g(:BAKED_PARAM_VALUES)) || _mismatch("NBAKED mismatch")
    NIN == length(g(:IN_PORT_NAMES)) == length(g(:IN_PORT_TYPES)) || _mismatch("NIN mismatch")
    NSPKOUT == length(g(:SPIKE_OUT_PORT_NAMES)) || _mismatch("NSPKOUT mismatch")
    (NOUT == length(g(:OUT_PORT_NAMES)) == length(g(:OUT_PORT_TYPES)) == length(g(:OUT_PORT_STATE_COLS))) ||
        _mismatch("NOUT mismatch")
    for c in g(:OUT_PORT_STATE_COLS)
        (1 <= c <= NSTATE) || _mismatch("out port state column out of range")
    end
    g(:CONTENT_HASH) == hash || _mismatch("CONTENT_HASH does not match the codegen hash")
    g(:MAX_DT) > 0 || _mismatch("MAX_DT must be > 0")
    names = g(:LIVE_PARAM_NAMES); defs = g(:LIVE_PARAM_DEFAULTS); mins = g(:LIVE_PARAM_MIN); maxs = g(:LIVE_PARAM_MAX)
    live = ParamInfo[ParamInfo(String(names[i]), Float64(defs[i]), Float64(mins[i]), Float64(maxs[i]), true) for i in 1:NLIVE]
    kernel = GenKernel(g(:init!), g(:step!), g(:on_pre!))
    return GenModule(M, name, hash, String(g(:COMPONENT_ID)), Float64(g(:MAX_DT)),
        String[s for s in g(:STATE_NAMES)], live,
        String[s for s in g(:BAKED_PARAM_NAMES)], Float64[x for x in g(:BAKED_PARAM_VALUES)],
        String[s for s in g(:IN_PORT_NAMES)], Symbol[s for s in g(:IN_PORT_TYPES)],
        Int(g(:NSPKIN)), Int(NSPKOUT),
        String[s for s in g(:OUT_PORT_NAMES)], Symbol[s for s in g(:OUT_PORT_TYPES)],
        Int[c for c in g(:OUT_PORT_STATE_COLS)],
        Bool(g(:HAS_REFRACTORY)), Bool(g(:HAS_ON_PRE)), Bool(g(:HAS_ON_POST)), Bool(g(:HAS_ON_INPUT_SPIKE)), kernel,
        isdefined(M, :HAS_CTX_ARGS) && Bool(g(:HAS_CTX_ARGS)))
end

function load_generated!(name::String, hash::String, source::String)::GenModule
    occursin(r"^BN_[A-Za-z0-9_]+_[0-9a-f]{16}$", name) || throw(ProtoError("codegen_error", "bad module name"))
    sym = Symbol(name)
    try
        if !isdefined(GeneratedHost, sym)
            Base.include_string(GeneratedHost, source, name * ".jl")
        end
        M = Base.invokelatest(getglobal, GeneratedHost, sym)
        return Base.invokelatest(read_module_interface, M, name, hash)
    catch e
        e isa ProtoError && rethrow()
        throw(ProtoError("kernel_compile", _trunc(sprint(showerror, root_exception(e)), 4000)))
    end
end

# ---------------------------------------------------------------- warm-up and allocation check

_measure_pop(pop::GenPop, ctx::ChunkCtx) = @allocated gen_pop_update!(pop, ctx)
_measure_decay(q::GenProj, ctx::ChunkCtx) = @allocated gen_proj_decay!(q, ctx)
_measure_pre(q::GenProj, ctx::ChunkCtx) = @allocated gen_on_pre_one!(q, ctx, 1)

function warmup_and_measure(gm::GenModule, ir_kind::Symbol)::Int
    dt = min(0.1, gm.max_dt)
    ctx = ChunkCtx(1, 1, dt)
    p = Float64[pi.default for pi in gm.live]
    ir_kind === :Plasticity && return warmup_plast(gm)
    if ir_kind === :Synapse
        hist = SpikeHist(2, zeros(Int32, 1, 2), zeros(Int32, 2), fill(Int64(-1), 2))
        q = make_gen_proj("warmup", 1, 1, 1, 1, 2, gm, p, 1, Int64[1, 1], Int32[], zeros(Int64, 2, 1), 1, hist, [1], [2])
        gen_proj_init!(q)
        for i in 0:2
            ctx.t = i * dt
            gen_on_pre_one!(q, ctx, 1)
            gen_proj_decay!(q, ctx)
        end
        return max(_measure_pre(q, ctx), _measure_decay(q, ctx))
    else
        pop = make_gen_pop("warmup", 1, 2, gm, p, 1)
        gen_init!(pop)
        for i in 0:2
            ctx.t = i * dt
            gen_pop_update!(pop, ctx)
        end
        return _measure_pop(pop, ctx)
    end
end

function check_warmup(gm::GenModule, ir_kind::Symbol)
    a = try
        Base.invokelatest(warmup_and_measure, gm, ir_kind)
    catch e
        throw(ProtoError("kernel_runtime", _trunc(sprint(showerror, root_exception(e)), 4000)))
    end
    a > 0 && throw(ProtoError("kernel_alloc", "kernel allocates $a bytes per call"))
    return nothing
end

# ---------------------------------------------------------------- build-time override modules

function get_override_module(e::GenEntry, baked::Vector{Tuple{String,Float64}})::GenModule
    key = join(["$k=$(repr(v))" for (k, v) in baked], ",")
    haskey(e.modules, key) && return e.modules[key]
    path = codegen_path()
    path === nothing && throw(ProtoError("codegen_unavailable", "no codegen binary (set BIONET_CODEGEN_JULIA)"))
    res = run_codegen(path, e.ir_json, baked)
    gm = load_generated!(res["module_name"], res["hash"], res["source"])
    gm.component_id == e.id || throw(ProtoError("kernel_mismatch", "module COMPONENT_ID \"$(gm.component_id)\" != \"$(e.id)\""))
    check_warmup(gm, e.ir_kind)
    e.modules[key] = gm
    return gm
end

# ---------------------------------------------------------------- LoadComponent

# Returns (hash, compile_ms). Mutates the registry on success.
function load_component!(reg::Registry, cmd::LoadComponentCmd)::Tuple{String,Float64}
    t0 = time_ns()
    if cmd.id in CABLE_IDS
        entry = load_cable(cmd)
        reg[cmd.id] = entry
        return entry.hash, (time_ns() - t0) / 1e6
    end
    if cmd.id in BUILTIN_IDS
        entry = load_builtin(reg, cmd)
        reg[cmd.id] = entry
        return entry.hash, (time_ns() - t0) / 1e6
    end
    cmd.kind in (:Neuron, :Input, :Synapse, :Plasticity) ||
        throw(ProtoError("unsupported", "component kind $(cmd.kind) is not supported by the Julia engine in v0"))
    path = codegen_path()
    path === nothing && throw(ProtoError("codegen_unavailable", "no codegen binary (set BIONET_CODEGEN_JULIA)"))
    res = run_codegen(path, cmd.ir_json, Tuple{String,Float64}[])
    gm = load_generated!(res["module_name"], res["hash"], res["source"])
    gm.component_id == cmd.id ||
        throw(ProtoError("kernel_mismatch", "module COMPONENT_ID \"$(gm.component_id)\" does not match IR id \"$(cmd.id)\""))
    (cmd.kind === :Plasticity && !Base.invokelatest(isdefined, gm.mod, :on_post!)) &&
        throw(ProtoError("kernel_mismatch", "module $(gm.module_name) does not define on_post!"))
    check_warmup(gm, cmd.kind)
    reg[cmd.id] = GenEntry(cmd.id, cmd.version, cmd.kind, cmd.ir_json, gm, Dict{String,GenModule}("" => gm))
    return gm.hash, (time_ns() - t0) / 1e6
end
