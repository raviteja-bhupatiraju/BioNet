# Probes (plan D9): upsert by (pop, state), sampled after every step.

@inline function _f32(x::Float64)::Float32
    isfinite(x) || return 0.0f0
    y = Float32(x)
    return isfinite(y) ? y : copysign(floatmax(Float32), y)
end

function _valid_states(p::AbstractPop)::Vector{String}
    p isa LifPop && return ["v", "i_syn", "refr"]
    p isa PoissonPop && return String[]
    p isa CablePop && return CABLE_STATES
    return (p.gm::GenModule).state_names
end

function add_probe!(sim::Sim, pop::String, state::String, neurons::Vector{Int})
    oi = get(sim.pop_by_id, pop, 0)
    oi == 0 && haskey(sim.proj_by_id, pop) && return add_proj_probe!(sim, pop, state, neurons)   # CONTRACT A2
    oi == 0 && throw(ProtoError("unknown_pop", "no population or projection with id \"$pop\""))
    p = sim.pops[oi]
    state in _valid_states(p) || throw(ProtoError("unknown_state", "population \"$pop\" has no state \"$state\""))
    key = string(pop, ".", state)
    ei = findfirst(pr -> pr.pop == oi && pr.state == state, sim.probes)
    if isempty(neurons)
        ei === nothing || deleteat!(sim.probes, ei)
        probes_changed!(sim.backend, sim)
        return nothing
    end
    length(neurons) > 4096 && throw(ProtoError("probe_too_large", "at most 4096 neurons per probe"))
    for x in neurons
        (0 <= x < p.n) || throw(ProtoError("bad_neuron_index", "neuron index $x out of range for \"$pop\" (size $(p.n))"))
    end
    sync_host!(sim)
    spec = ProbeSpec(key, oi, state, Int[x + 1 for x in neurons], zeros(Float32, length(neurons)))
    sample_probe!(p, spec)
    if ei === nothing
        push!(sim.probes, spec)
    else
        sim.probes[ei] = spec
    end
    probes_changed!(sim.backend, sim)
    return nothing
end

function sample_probe!(p::LifPop, pr::ProbeSpec)
    st = pr.state
    for m in eachindex(pr.idx)
        j = pr.idx[m]
        x = st == "v" ? p.v[j] : (st == "i_syn" ? p.i_syn[j] : Float64(p.refr[j]))
        pr.vals[m] = _f32(x)
    end
    return nothing
end
sample_probe!(p::PoissonPop, pr::ProbeSpec) = nothing
function sample_probe!(p::CablePop, pr::ProbeSpec)
    x = cable_state(p, pr.state)
    for m in eachindex(pr.idx)
        pr.vals[m] = _f32(x[pr.idx[m]])
    end
    return nothing
end
function sample_probe!(p::GenPop, pr::ProbeSpec)
    col = findfirst(==(pr.state), p.gm.state_names)
    col === nothing && return nothing
    for m in eachindex(pr.idx)
        j = pr.idx[m]
        for k in eachindex(p.lo)
            if p.lo[k] <= j <= p.hi[k]
                pr.vals[m] = _f32(p.S[k][j - p.lo[k] + 1, col])
                break
            end
        end
    end
    return nothing
end

sample_probes!(sim::Sim) = sim.backend isa CpuBackend ? cpu_sample_probes!(sim) : sample_probes!(sim.backend, sim)

function cpu_sample_probes!(sim::Sim)
    for pr in sim.probes
        if pr.pop > 0
            sample_probe!(sim.pops[pr.pop], pr)
        else
            sample_proj_probe!(sim.projs[-pr.pop], pr)
        end
    end
    return nothing
end
