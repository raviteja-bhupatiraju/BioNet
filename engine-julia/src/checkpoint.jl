# Snapshots, Seek, rollback, branch, byte format (plan sections 10 and 14.3).

const REPLAY_STEPS = Base.RefValue{Int}(0)   # test-only counter incremented by the replay loop of seek!

# ---------------------------------------------------------------- snapshot contents

snap_pop(p::LifPop) = (copy(p.par), copy(p.v), copy(p.refr), copy(p.i_syn))
snap_pop(p::PoissonPop) = (copy(p.par),)
snap_pop(p::CablePop) = (copy(p.par), map(copy, cable_arrays(p.st))...)
snap_pop(p::GenPop) = (copy(p.p), Matrix{Float64}[copy(s) for s in p.S], Vector{Int32}[copy(r) for r in p.R])
snap_proj(q::BuiltinProj) = (copy(q.par), copy(q.g), copy(q.ring), copy(q.w), copy(q.x_pre), copy(q.y_post))
snap_proj(q::GenProj) = (copy(q.p), Matrix{Float64}[copy(s) for s in q.G], Vector{Int32}[copy(r) for r in q.R])

function restore_pop!(p::LifPop, s, dt::Float64)
    copyto!(p.par, s[1]); copyto!(p.v, s[2]); copyto!(p.refr, s[3]); copyto!(p.i_syn, s[4])
    derive!(p, dt)
    return nothing
end
function restore_pop!(p::PoissonPop, s, dt::Float64)
    copyto!(p.par, s[1])
    derive!(p, dt)
    return nothing
end
function restore_pop!(p::CablePop, s, dt::Float64)
    copyto!(p.par, s[1])
    for (a, b) in zip(cable_arrays(p.st), s[2:end])
        copyto!(a, b)
    end
    derive!(p, dt)
    return nothing
end
function restore_pop!(p::GenPop, s, dt::Float64)
    copyto!(p.p, s[1])
    for k in eachindex(p.S)
        copyto!(p.S[k], s[2][k])
        copyto!(p.R[k], s[3][k])
    end
    return nothing
end
function restore_proj!(q::BuiltinProj, s, dt::Float64)
    copyto!(q.par, s[1]); copyto!(q.g, s[2]); copyto!(q.ring, s[3]); copyto!(q.w, s[4])
    copyto!(q.x_pre, s[5]); copyto!(q.y_post, s[6])
    derive!(q, dt)
    return nothing
end
function restore_proj!(q::GenProj, s, dt::Float64)
    copyto!(q.p, s[1])
    for k in eachindex(q.G)
        copyto!(q.G[k], s[2][k])
        copyto!(q.R[k], s[3][k])
    end
    return nothing
end

function take_snapshot(sim::Sim; pinned::Bool = false)::Snapshot
    sync_host!(sim)
    pops = Any[snap_pop(p) for p in sim.pops]
    projs = Any[snap_proj(q) for q in sim.projs]
    hists = Any[]
    for i in sim.hist_pops
        h = sim.pops[i].hist::SpikeHist
        push!(hists, (copy(h.buf), copy(h.cnt), copy(h.step)))
    end
    return Snapshot(sim.n, sim.log_cursor - 1, pinned, pops, projs, hists)
end

function restore!(sim::Sim, s::Snapshot)
    for (i, p) in enumerate(sim.pops)
        restore_pop!(p, s.pops[i], sim.dt)
    end
    for (i, q) in enumerate(sim.projs)
        restore_proj!(q, s.projs[i], sim.dt)
    end
    for (m, i) in enumerate(sim.hist_pops)
        h = sim.pops[i].hist::SpikeHist
        copyto!(h.buf, s.hists[m][1]); copyto!(h.cnt, s.hists[m][2]); copyto!(h.step, s.hists[m][3])
    end
    sim.n = s.step
    sim.log_cursor = s.log_len + 1
    for p in sim.pops
        p.spikes.n = 0
    end
    upload_state!(sim)
    return nothing
end

function snapshot_nbytes(s::Snapshot)::Int
    b = 0
    for t in s.pops, x in t
        b += _nb(x)
    end
    for t in s.projs, x in t
        b += _nb(x)
    end
    for t in s.hists, x in t
        b += _nb(x)
    end
    return b
end
_nb(x::AbstractArray{<:Number}) = sizeof(x)
_nb(x::AbstractVector{<:AbstractArray}) = sum(_nb, x; init = 0)

# ---------------------------------------------------------------- policy

function maybe_auto_snapshot!(sim::Sim)
    n = sim.n
    if n % sim.ckpt_interval == 0 && !any(s -> s.step == n, sim.auto)
        push!(sim.auto, take_snapshot(sim))
        if length(sim.auto) > sim.max_auto
            iv2 = 2 * sim.ckpt_interval
            filter!(s -> s.step == 0 || s.step % iv2 == 0, sim.auto)
            sim.ckpt_interval *= 2
        end
    end
    return nothing
end

function checkpoint!(sim::Sim)
    filter!(s -> s.step != sim.n, sim.pinned)
    push!(sim.pinned, take_snapshot(sim; pinned = true))
    while length(sim.pinned) > 16
        popfirst!(sim.pinned)
    end
    return nothing
end

function best_snapshot(sim::Sim, T::Int64)::Union{Nothing,Snapshot}
    best = nothing
    for s in sim.auto
        s.step <= T && (best === nothing || s.step > best.step) && (best = s)
    end
    for s in sim.pinned
        s.step <= T && (best === nothing || s.step > best.step) && (best = s)
    end
    return best
end

function maybe_branch!(sim::Sim)
    if sim.n < sim.horizon || (!isempty(sim.log) && sim.log[end].step > sim.n)
        while !isempty(sim.log) && sim.log[end].step > sim.n
            pop!(sim.log)
        end
        sim.log_cursor = min(sim.log_cursor, length(sim.log) + 1)
        filter!(s -> s.step <= sim.n, sim.auto)
        filter!(s -> s.step <= sim.n, sim.pinned)
        sim.horizon = sim.n
    end
    return nothing
end

# ---------------------------------------------------------------- seek and rollback

function seek!(sim::Sim, T::Int64)
    T >= 0 || throw(EngineError("seek_failed", "negative step"))
    sim.n == T && return nothing
    base = best_snapshot(sim, T)
    from = sim.n
    if sim.n <= T && (base === nothing || sim.n >= base.step)
        from = sim.n
    else
        base === nothing && throw(EngineError("seek_failed", "no snapshot at or before step $T"))
        from = base.step
    end
    T - from > 100_000_000 && throw(EngineError("seek_failed", "seek too far"))
    if from != sim.n || (base !== nothing && sim.n > T)
        restore!(sim, base)
    end
    old_horizon = sim.horizon
    while sim.n < T
        sim_step!(sim)
        REPLAY_STEPS[] += 1
        sim.n > old_horizon && maybe_auto_snapshot!(sim)
    end
    return nothing
end

# Restore the base snapshot <= target and replay to target (no frames). Used after a failed step.
function rollback!(sim::Sim, target::Int64)
    base = best_snapshot(sim, target)
    base === nothing && throw(EngineError("internal", "no snapshot for rollback to step $target"))
    restore!(sim, base)
    while sim.n < target
        sim_step!(sim)
    end
    sim.horizon = target
    return nothing
end

# ---------------------------------------------------------------- byte format (engine specific)

function _farr(io::IO, a::AbstractVector{Float64})
    write(io, UInt32(length(a)))
    write(io, a)
end
function _uarr(io::IO, a::AbstractVector{UInt32})
    write(io, UInt32(length(a)))
    write(io, a)
end
function _iarr(io::IO, a::AbstractVector{Int32})
    write(io, UInt32(length(a)))
    write(io, a)
end
function _shards(io::IO, S::Vector{Matrix{Float64}}, R::Vector{Vector{Int32}})
    write(io, UInt32(length(S)))
    for k in eachindex(S)
        write(io, UInt32(size(S[k], 1)))
        write(io, UInt32(size(S[k], 2)))
        write(io, S[k])
        _iarr(io, R[k])
    end
end

function sim_fingerprint(sim::Sim)::UInt64
    f = Fnv()
    feed!(f, reinterpret(UInt64, sim.dt))
    feed!(f, sim.seed)
    for p in sim.pops
        feed!(f, UInt32(p.n))
        feed!(f, UInt32(p isa LifPop ? 0 : (p isa PoissonPop ? 1 : (p isa CablePop ? 3 : 2))))
    end
    for q in sim.projs
        feed!(f, UInt32(q.pre))
        feed!(f, UInt32(q.post))
        feed!(f, UInt32(q.d))
        feed!(f, UInt32(q isa BuiltinProj ? (q.stdp ? 1 : 0) : (q isa PlastProj ? 3 : 2)))
        for x in q.row_ptr
            feed!(f, UInt64(x))
        end
        for x in q.targets
            feed!(f, UInt32(x))
        end
    end
    return f.h
end

function snapshot_bytes(sim::Sim)::Vector{UInt8}
    sync_host!(sim)
    io = IOBuffer()
    write(io, b"BNJCK001")
    write(io, sim_fingerprint(sim))
    write(io, UInt64(sim.n))
    write(io, UInt64(sim.log_cursor - 1))
    write(io, UInt32(length(sim.pops)))
    for p in sim.pops
        if p isa LifPop
            write(io, UInt8(0)); _farr(io, p.par); _farr(io, p.v); _uarr(io, p.refr); _farr(io, p.i_syn)
        elseif p isa PoissonPop
            write(io, UInt8(1)); _farr(io, p.par)
        elseif p isa CablePop
            write(io, UInt8(3)); _farr(io, p.par)
            foreach(a -> _farr(io, a), cable_arrays(p.st))
        else
            write(io, UInt8(2)); _farr(io, p.p); _shards(io, p.S, p.R)
        end
    end
    write(io, UInt32(length(sim.projs)))
    for q in sim.projs
        if q isa BuiltinProj
            write(io, UInt8(q.stdp ? 1 : 0)); _farr(io, q.par); _farr(io, q.g); _farr(io, vec(q.ring)); _farr(io, q.w)
            write(io, UInt8(q.stdp ? 1 : 0))
            if q.stdp
                _farr(io, q.x_pre); _farr(io, q.y_post)
            end
        elseif q isa PlastProj
            write(io, UInt8(3)); _farr(io, q.p); _shards(io, q.S, q.R)
        else
            write(io, UInt8(2)); _farr(io, q.p); _shards(io, q.G, q.R)
        end
    end
    write(io, UInt32(length(sim.hist_pops)))
    for i in sim.hist_pops
        h = sim.pops[i].hist::SpikeHist
        write(io, UInt32(i - 1)); write(io, UInt32(h.D)); write(io, UInt32(size(h.buf, 1)))
        write(io, h.buf)
        for c in h.cnt
            write(io, UInt32(c))
        end
        write(io, h.step)
    end
    return take!(io)
end
