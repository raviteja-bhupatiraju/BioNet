# Component registry (plan section 5.4 / 6).

struct ParamInfo
    name::String
    default::Float64
    min::Float64
    max::Float64
    live::Bool
end

abstract type ComponentEntry end

struct BuiltinEntry <: ComponentEntry
    id::String
    kind::Symbol               # :lif | :poisson | :exp_cond | :exp_cond_stdp
    ir_kind::Symbol            # :Neuron | :Input | :Synapse
    params::Vector{ParamInfo}
    v_init::Any
    max_dt::Float64
    hash::String
    extra_params::Vector{String}   # IR params that are not canonical (ignored at Build)
end

struct GenKernel{FI,FS,FP}
    init!::FI
    step!::FS
    on_pre!::FP
end

struct GenModule
    mod::Module
    module_name::String
    hash::String
    component_id::String
    max_dt::Float64
    state_names::Vector{String}
    live::Vector{ParamInfo}
    baked_names::Vector{String}
    baked_values::Vector{Float64}
    in_names::Vector{String}
    in_types::Vector{Symbol}
    nspkin::Int
    nspkout::Int
    out_names::Vector{String}
    out_types::Vector{Symbol}
    out_cols::Vector{Int}
    has_refractory::Bool
    has_on_pre::Bool
    has_on_post::Bool
    has_on_input_spike::Bool
    kernel::Any
    ctx_args::Bool    # HAS_CTX_ARGS: entry points take trailing (i0, npop[, nstep]) (L-whitelist loader delta)
end

struct GenEntry <: ComponentEntry
    id::String
    version::String
    ir_kind::Symbol
    ir_json::String
    base::GenModule
    modules::Dict{String,GenModule}
end

const Registry = Dict{String,ComponentEntry}

fnv16(s::AbstractString) = string(fnv1a64(codeunits(s)); base = 16, pad = 16)

const BUILTIN_TABLE = Dict{String,Tuple{Symbol,Symbol,Float64,Vector{ParamInfo}}}(
    "bionet.lif" => (:lif, :Neuron, 0.5, [
        ParamInfo("tau_m", 20.0, 1.0, 200.0, true), ParamInfo("c_m", 250.0, 1.0, 10000.0, true),
        ParamInfo("v_rest", -65.0, -100.0, 0.0, true), ParamInfo("v_reset", -70.0, -100.0, 0.0, true),
        ParamInfo("v_th", -50.0, -100.0, 20.0, true), ParamInfo("t_ref", 2.0, 0.0, 50.0, true),
        ParamInfo("i_e", 0.0, -5000.0, 5000.0, true)]),
    "bionet.poisson" => (:poisson, :Input, 1.0, [ParamInfo("rate", 0.01, 0.0, 1.0, true),
        ParamInfo("t_start", 0.0, 0.0, 1.0e7, true), ParamInfo("t_stop", 1.0e7, 0.0, 1.0e7, true)]),
    "bionet.exp_cond" => (:exp_cond, :Synapse, 0.5, [
        ParamInfo("tau_syn", 5.0, 0.1, 100.0, true), ParamInfo("e_rev", 0.0, -100.0, 50.0, true)]),
    "bionet.exp_cond_stdp" => (:exp_cond_stdp, :Synapse, 0.5, [
        ParamInfo("tau_syn", 5.0, 0.1, 100.0, true), ParamInfo("e_rev", 0.0, -100.0, 50.0, true),
        ParamInfo("tau_plus", 20.0, 1.0, 200.0, true), ParamInfo("tau_minus", 20.0, 1.0, 200.0, true),
        ParamInfo("a_plus", 0.01, 0.0, 1.0, true), ParamInfo("a_minus", 0.012, 0.0, 1.0, true),
        ParamInfo("w_min", 0.0, 0.0, 100.0, true), ParamInfo("w_max", 5.0, 0.0, 100.0, true)]),
)
const BUILTIN_IDS = ("bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp")

function default_registry()::Registry
    reg = Registry()
    for id in BUILTIN_IDS
        kind, irk, maxdt, params = BUILTIN_TABLE[id]
        v_init = kind === :lif ? Dict{String,Any}("Var" => "v_rest") : nothing
        reg[id] = BuiltinEntry(id, kind, irk, copy(params), v_init, maxdt, fnv16("builtin:" * id), String[])
    end
    for id in CABLE_IDS
        reg[id] = default_cable_entry(id)
    end
    return reg
end

@noinline _irbad(msg::String) = throw(ProtoError("ir_invalid", msg))

# Evaluate a LIF `v` init expression against resolved params (Num, Var, Neg, Bin Add/Sub/Mul/Div).
function eval_init(@nospecialize(e), vars::Dict{String,Float64})::Float64
    e isa Dict{String,Any} && length(e) == 1 || _irbad("unsupported init expression")
    tag, v = first(e)
    if tag == "Num"
        v isa Union{Float64,Int64,UInt64} || _irbad("unsupported init expression")
        return Float64(v)
    elseif tag == "Var"
        v isa String && haskey(vars, v) || _irbad("unsupported init expression")
        return vars[v]
    elseif tag == "Neg"
        return -eval_init(v, vars)
    elseif tag == "Bin"
        (v isa Vector{Any} && length(v) == 3 && v[1] isa String) || _irbad("unsupported init expression")
        a = eval_init(v[2], vars)
        b = eval_init(v[3], vars)
        op = v[1]
        op == "Add" && return a + b
        op == "Sub" && return a - b
        op == "Mul" && return a * b
        op == "Div" && return a / b
    end
    _irbad("unsupported init expression")
end

# LoadComponent of a builtin id (plan 6.2). Returns the new entry (caller stores it).
function load_builtin(reg::Registry, cmd::LoadComponentCmd)::BuiltinEntry
    old = reg[cmd.id]::BuiltinEntry
    cmd.kind === old.ir_kind || _irbad("wrong kind: expected $(old.ir_kind), got $(cmd.kind)")
    tree = cmd.tree
    params = get(tree, "params", nothing)
    params isa Vector{Any} || _irbad("missing params")
    decls = Dict{String,Dict{String,Any}}()
    for p in params
        p isa Dict{String,Any} && haskey(p, "name") && p["name"] isa String || _irbad("malformed param declaration")
        decls[p["name"]] = p
    end
    canon = Set(pi.name for pi in old.params)
    extra = String[]
    for p in params
        nm = p["name"]::String
        if !(nm in canon) && !(nm in extra)
            push!(extra, nm)
            println(stderr, "ignored param ", nm, " of ", cmd.id)
        end
    end
    infos = ParamInfo[]
    vars = Dict{String,Float64}()
    for pi in old.params
        haskey(decls, pi.name) || _irbad("missing param $(pi.name)")
        d = decls[pi.name]
        def = get(d, "default", nothing)
        def isa Union{Float64,Int64,UInt64} || _irbad("param $(pi.name): bad default")
        def = Float64(def)
        mn = get(d, "min", nothing)
        mx = get(d, "max", nothing)
        (mn === nothing || mn isa Union{Float64,Int64,UInt64}) || _irbad("param $(pi.name): bad min")
        (mx === nothing || mx isa Union{Float64,Int64,UInt64}) || _irbad("param $(pi.name): bad max")
        mnf = mn === nothing ? -Inf : Float64(mn)
        mxf = mx === nothing ? Inf : Float64(mx)
        live = get(d, "live", true)
        live isa Bool || _irbad("param $(pi.name): bad live flag")
        (isfinite(def) && mnf <= def <= mxf) || _irbad("param $(pi.name): default out of range")
        push!(infos, ParamInfo(pi.name, def, mnf, mxf, live))
        vars[pi.name] = def
    end
    v_init = nothing
    if old.kind === :lif
        states = get(tree, "states", nothing)
        states isa Vector{Any} || _irbad("missing states")
        vst = nothing
        for s in states
            if s isa Dict{String,Any} && get(s, "name", nothing) == "v"
                vst = s
            end
        end
        vst === nothing && _irbad("missing state v")
        v_init = get(vst, "init", nothing)
        eval_init(v_init, vars)
    end
    md = get(tree, "max_dt_ms", nothing)
    maxdt = (md isa Union{Float64,Int64,UInt64} && isfinite(Float64(md)) && Float64(md) > 0.0) ? Float64(md) : 0.0
    return BuiltinEntry(cmd.id, old.kind, old.ir_kind, infos, v_init, maxdt, fnv16(cmd.ir_json), extra)
end
