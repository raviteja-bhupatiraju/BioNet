# Projection probes (CONTRACT A2, docs/plans/l-plasticity.md §3.4): Probe{pop: <proj id>, state, neurons},
# frame key "<proj>.<state>". Stored in sim.probes with owner index -qi. Index domains per state:
# synapse states use the canonical synapse id (BNSS-1 3.6), post/pre traces the neuron index.

# (valid states, index-domain size of a state) per projection type.
proj_states(q::BuiltinProj) = q.stdp ? ["w", "g", "x_pre", "y_post"] : ["w", "g"]
proj_states(q::GenProj) = q.gm.state_names
proj_states(q::PlastProj) = q.gm.state_names
proj_states(::AbstractProj) = String[]

function proj_domain(q::BuiltinProj, state::String)::Int
    state == "w" && return length(q.w)
    state == "x_pre" && return q.n_pre
    return q.n_post
end
proj_domain(q::GenProj, ::String) = q.n_post
proj_domain(q::PlastProj, ::String) = nsyn(q)

function add_proj_probe!(sim::Sim, id::String, state::String, neurons::Vector{Int})
    qi = sim.proj_by_id[id]
    q = sim.projs[qi]
    sim.backend isa CpuBackend || throw(ProtoError("unsupported", "projection probes need the cpu backend"))
    state in proj_states(q) || throw(ProtoError("unknown_state", "projection \"$id\" has no state \"$state\""))
    ei = findfirst(pr -> pr.pop == -qi && pr.state == state, sim.probes)
    if isempty(neurons)
        ei === nothing || deleteat!(sim.probes, ei)
        return nothing
    end
    length(neurons) > 4096 && throw(ProtoError("probe_too_large", "at most 4096 indices per probe"))
    n = proj_domain(q, state)
    for x in neurons
        (0 <= x < n) || throw(ProtoError("bad_neuron_index", "index $x out of range for \"$id\".$state (size $n)"))
    end
    spec = ProbeSpec(string(id, ".", state), -qi, state, Int[x + 1 for x in neurons], zeros(Float32, length(neurons)))
    sample_proj_probe!(q, spec)
    ei === nothing ? push!(sim.probes, spec) : (sim.probes[ei] = spec)
    return nothing
end

function _sample_vec!(pr::ProbeSpec, x::Vector{Float64})
    @inbounds for m in eachindex(pr.idx)
        pr.vals[m] = _f32(x[pr.idx[m]])
    end
    return nothing
end

function sample_proj_probe!(q::BuiltinProj, pr::ProbeSpec)
    st = pr.state
    _sample_vec!(pr, st == "w" ? q.w : st == "g" ? q.g : st == "x_pre" ? q.x_pre : q.y_post)
    return nothing
end

# Lumped generated synapse: rows are post neurons, chunked like the post population.
function sample_proj_probe!(q::GenProj, pr::ProbeSpec)
    col = findfirst(==(pr.state), q.gm.state_names)
    col === nothing && return nothing
    for m in eachindex(pr.idx)
        j = pr.idx[m]
        for k in eachindex(q.post_lo)
            if q.post_lo[k] <= j <= q.post_hi[k]
                pr.vals[m] = _f32(q.G[k][j - q.post_lo[k] + 1, col])
                break
            end
        end
    end
    return nothing
end

# Plasticity: canonical synapse id -> post-major position -> (chunk, row).
function sample_proj_probe!(q::PlastProj, pr::ProbeSpec)
    col = findfirst(==(pr.state), q.gm.state_names)
    col === nothing && return nothing
    for m in eachindex(pr.idx)
        c = Int(q.csc_of[pr.idx[m]])
        for k in eachindex(q.S)
            if c < q.cstart[k + 1]
                pr.vals[m] = _f32(q.S[k][c - q.cstart[k] + 1, col])
                break
            end
        end
    end
    return nothing
end
sample_proj_probe!(::AbstractProj, ::ProbeSpec) = nothing
