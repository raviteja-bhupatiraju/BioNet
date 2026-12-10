# Wire protocol: command decoding and event writers (plan sections 3 and 5.3).

struct ProtoError <: Exception
    code::String
    msg::String
end
Base.showerror(io::IO, e::ProtoError) = print(io, e.msg)

struct ConnSpec
    kind::Symbol   # :all_to_all, :fixed_prob, :one_to_one, :fixed_indegree
    p::Float64
    k::Int
end
struct PopSpecJ
    id::String
    size::Int
    component::String
    params::Vector{Tuple{String,Float64}}
end
struct ProjSpecJ
    id::String
    pre::String
    post::String
    synapse::String
    conn::ConnSpec
    weight::Float64
    delay_ms::Float64
    params::Vector{Tuple{String,Float64}}
end
struct NetworkSpecJ
    dt_ms::Float64
    seed::UInt64
    pops::Vector{PopSpecJ}
    projs::Vector{ProjSpecJ}
end

abstract type Cmd end
struct HelloCmd <: Cmd
    protocol::Int
end
struct LoadComponentCmd <: Cmd
    tree::Dict{String,Any}
    ir_json::String
    id::String
    version::String
    kind::Symbol
end
struct BuildCmd <: Cmd
    spec::NetworkSpecJ
end
struct RunCmd <: Cmd
    speed::Float64
end
struct PauseCmd <: Cmd end
struct StepCmd <: Cmd
    steps::Int
end
struct SetParamCmd <: Cmd
    target::String
    name::String
    value::Float64
end
struct ProbeCmd <: Cmd
    pop::String
    state::String
    neurons::Vector{Int}
end
struct CheckpointCmd <: Cmd end
struct SeekCmd <: Cmd
    step::Int64
end
struct ShutdownCmd <: Cmd end

@noinline _bad(msg::String) = throw(ProtoError("bad_command", msg))

function as_f64(@nospecialize(x))::Float64
    x isa Float64 && return x
    x isa Int64 && return Float64(x)
    x isa UInt64 && return Float64(x)
    _bad("expected a number")
end
function as_u64(@nospecialize(x))::UInt64
    x isa UInt64 && return x
    x isa Int64 && x >= 0 && return UInt64(x)
    _bad("expected an unsigned integer")
end
function as_u32(@nospecialize(x))::UInt32
    u = as_u64(x)
    u <= 0xffffffff || _bad("integer exceeds u32")
    return UInt32(u)
end
function as_str(@nospecialize(x))::String
    x isa String && return x
    _bad("expected a string")
end
function as_obj(@nospecialize(x))::Dict{String,Any}
    x isa Dict{String,Any} && return x
    _bad("expected an object")
end
function as_arr(@nospecialize(x))::Vector{Any}
    x isa Vector{Any} && return x
    _bad("expected an array")
end
function field(d::Dict{String,Any}, name::String)
    haskey(d, name) || _bad("missing field \"$name\"")
    return d[name]
end

function decode_params(@nospecialize(x))::Vector{Tuple{String,Float64}}
    out = Tuple{String,Float64}[]
    for e in as_arr(x)
        a = as_arr(e)
        length(a) == 2 || _bad("param must be [name, value]")
        push!(out, (as_str(a[1]), as_f64(a[2])))
    end
    return out
end

function decode_conn(@nospecialize(x))::ConnSpec
    if x isa String
        x == "AllToAll" && return ConnSpec(:all_to_all, 0.0, 0)
        x == "OneToOne" && return ConnSpec(:one_to_one, 0.0, 0)
        _bad("unknown connectivity \"$x\"")
    end
    d = as_obj(x)
    length(d) == 1 || _bad("connectivity object needs exactly one key")
    k, v = first(d)
    k == "FixedProb" && return ConnSpec(:fixed_prob, as_f64(v), 0)
    k == "FixedInDegree" && return ConnSpec(:fixed_indegree, 0.0, Int(as_u32(v)))
    _bad("unknown connectivity \"$k\"")
end

function decode_spec(@nospecialize(x))::NetworkSpecJ
    d = as_obj(x)
    pops = PopSpecJ[]
    for e in as_arr(field(d, "pops"))
        o = as_obj(e)
        push!(pops, PopSpecJ(as_str(field(o, "id")), Int(as_u32(field(o, "size"))),
            as_str(field(o, "component")), decode_params(field(o, "params"))))
    end
    projs = ProjSpecJ[]
    for e in as_arr(field(d, "projs"))
        o = as_obj(e)
        push!(projs, ProjSpecJ(as_str(field(o, "id")), as_str(field(o, "pre")), as_str(field(o, "post")),
            as_str(field(o, "synapse")), decode_conn(field(o, "conn")), as_f64(field(o, "weight")),
            as_f64(field(o, "delay_ms")), decode_params(field(o, "params"))))
    end
    return NetworkSpecJ(as_f64(field(d, "dt_ms")), as_u64(field(d, "seed")), pops, projs)
end

function decode_tree(@nospecialize(tree))::Cmd
    if tree isa String
        tree == "Pause" && return PauseCmd()
        tree == "Checkpoint" && return CheckpointCmd()
        tree == "Shutdown" && return ShutdownCmd()
        if tree in ("Hello", "LoadComponent", "Build", "Run", "Step", "SetParam", "Probe", "Seek")
            _bad("variant \"$tree\" needs fields")
        end
        throw(ProtoError("unknown_command", "unknown command \"$tree\""))
    end
    tree isa Dict{String,Any} || _bad("command must be a string or an object")
    length(tree) == 1 || _bad("command object must have exactly one key")
    name, v = first(tree)
    if name == "Hello"
        return HelloCmd(Int(as_u32(field(as_obj(v), "protocol"))))
    elseif name == "LoadComponent"
        o = as_obj(v)
        return LoadComponentCmd(o, json_string(o), as_str(field(o, "id")), as_str(field(o, "version")),
            Symbol(as_str(field(o, "kind"))))
    elseif name == "Build"
        return BuildCmd(decode_spec(v))
    elseif name == "Run"
        return RunCmd(as_f64(field(as_obj(v), "speed")))
    elseif name == "Step"
        return StepCmd(Int(as_u32(field(as_obj(v), "steps"))))
    elseif name == "SetParam"
        o = as_obj(v)
        return SetParamCmd(as_str(field(o, "pop")), as_str(field(o, "name")), as_f64(field(o, "value")))
    elseif name == "Probe"
        o = as_obj(v)
        ns = Int[Int(as_u32(e)) for e in as_arr(field(o, "neurons"))]
        return ProbeCmd(as_str(field(o, "pop")), as_str(field(o, "state")), ns)
    elseif name == "Seek"
        s = as_u64(field(as_obj(v), "step"))
        s <= UInt64(typemax(Int64)) || _bad("step too large")
        return SeekCmd(Int64(s))
    elseif name in ("Pause", "Checkpoint", "Shutdown")
        _bad("variant \"$name\" is a bare string")
    end
    throw(ProtoError("unknown_command", "unknown command \"$name\""))
end

function decode_command(line::String)::Cmd
    tree = try
        parse_json(line)
    catch e
        e isa JSONError && throw(ProtoError("bad_json", sprint(showerror, e)))
        rethrow()
    end
    return decode_tree(tree)
end

# ---------------------------------------------------------------- events

engine_version() = string(ENGINE_VERSION, "+julia", VERSION, "+threads", Threads.threadpoolsize(:default), gpu_version_suffix())

function write_ready(io::IO)
    print(io, "{\"Ready\":{\"protocol\":", PROTOCOL_VERSION, ",\"engine\":")
    write_json_string(io, ENGINE_NAME)
    print(io, ",\"engine_version\":")
    write_json_string(io, engine_version())
    print(io, "}}\n")
    return nothing
end

@inline _fin(x::Real) = isfinite(x) ? Float64(x) : 0.0

function write_component_loaded(io::IO, id::String, hash::String, ms::Real)
    print(io, "{\"ComponentLoaded\":{\"id\":")
    write_json_string(io, id)
    print(io, ",\"hash\":")
    write_json_string(io, hash)
    print(io, ",\"compile_ms\":", _fin(ms), "}}\n")
    return nothing
end

function write_built(io::IO, neurons::Integer, synapses::Integer, bytes::Integer)
    print(io, "{\"Built\":{\"neurons\":", neurons, ",\"synapses\":", synapses, ",\"bytes\":", bytes, "}}\n")
    return nothing
end

function write_error(io::IO, code::AbstractString, msg::AbstractString)
    m = length(msg) > 4000 ? String(first(msg, 4000)) : String(msg)
    print(io, "{\"Error\":{\"code\":")
    write_json_string(io, code)
    print(io, ",\"message\":")
    write_json_string(io, m)
    print(io, "}}\n")
    return nothing
end

function write_stats(io::IO, a::Real, b::Real, c::Real)
    print(io, "{\"Stats\":{\"ns_per_neuron_step\":", _fin(a), ",\"ns_per_syn_event\":", _fin(b),
        ",\"realtime_factor\":", _fin(c), "}}\n")
    return nothing
end

# Duck-typed on Sim (types.jl is included later): uses sim.n, sim.dt, sim.pops, sim.probes.
function write_frame(io::IO, sim, seek::Bool)
    print(io, "{\"Frame\":{\"step\":", sim.n, ",\"t_ms\":", Float64(sim.n) * sim.dt, ",\"spikes\":[")
    if !seek
        first = true
        for pop in sim.pops
            sl = pop.spikes
            sl.n > 0 || continue
            first || write(io, ',')
            first = false
            write(io, '[')
            write_json_string(io, pop.id)
            write(io, ",[")
            for m in 1:sl.n
                m > 1 && write(io, ',')
                print(io, Int(sl.idx[m]) - 1)
            end
            write(io, "]]")
        end
    end
    print(io, "],\"probes\":[")
    firstp = true
    for pr in sim.probes
        firstp || write(io, ',')
        firstp = false
        write(io, '[')
        write_json_string(io, pr.key)
        write(io, ",[")
        for m in 1:length(pr.vals)
            m > 1 && write(io, ',')
            print(io, pr.vals[m])
        end
        write(io, "]]")
    end
    print(io, "]}}\n")
    return nothing
end
