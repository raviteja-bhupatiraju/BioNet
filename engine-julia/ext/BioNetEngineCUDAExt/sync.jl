# Host <-> device state transfers (docs/plans/gpu.md D9). The device is authoritative after a GPU step
# (host_stale = true) until sync_host!; the host is authoritative after upload_state!.

function pull_lif!(g::GLif, sim::Sim)
    p = sim.pops[g.pop]::LifPop
    copyto!(p.v, g.v)
    copyto!(p.refr, g.refr)
    copyto!(p.i_syn, g.isyn)
    N = Int(g.n)
    for (r, qi) in enumerate(g.inc)
        q = sim.projs[qi]::BuiltinProj
        copyto!(q.g, 1, g.G, (r - 1) * N + 1, N)
        copyto!(q.ring, 1, g.ring, g.ring_off[r] + 1, length(q.ring))
    end
    return nothing
end

function push_lif!(g::GLif, sim::Sim)
    p = sim.pops[g.pop]::LifPop
    copyto!(g.v, p.v)
    copyto!(g.refr, p.refr)
    copyto!(g.isyn, p.i_syn)
    N = Int(g.n)
    for (r, qi) in enumerate(g.inc)
        q = sim.projs[qi]::BuiltinProj
        copyto!(g.G, (r - 1) * N + 1, q.g, 1, N)
        copyto!(g.ring, g.ring_off[r] + 1, q.ring, 1, length(q.ring))
    end
    fill!(g.cnt, 0x00000000)
    return nothing
end

function sync_host!(b::GpuBackend, sim::Sim)
    b.host_stale || return nothing
    for g in b.pops
        g isa GLif && pull_lif!(g, sim)
    end
    b.host_stale = false
    return nothing
end

function upload_state!(b::GpuBackend, sim::Sim)
    for g in b.pops
        g isa GLif && push_lif!(g, sim)
    end
    L = length(b.out)
    fill!(view(b.out, (L - length(b.pops) + 1):L), 0x00000000)
    b.host_stale = false
    return nothing
end

function probes_changed!(b::GpuBackend, sim::Sim)
    foreach(CUDA.unsafe_free!, b.pidx)
    b.pidx = DVec{Int32}[CuArray(Int32.(pr.idx)) for pr in sim.probes]
    tot = max(1, sum(length(pr.idx) for pr in sim.probes; init = 0))
    if length(b.pbuf) < tot
        CUDA.unsafe_free!(b.pbuf)
        b.pbuf = CUDA.zeros(Float64, tot)
        b.pbuf_h = zeros(tot)
    end
    return nothing
end

function sample_probes!(b::GpuBackend, sim::Sim)
    isempty(sim.probes) && return nothing
    off = Int32(0)
    for (k, pr) in enumerate(sim.probes)
        g = b.pops[pr.pop]::GLif              # probes exist only on LIF pops (add_probe! rejects Poisson)
        M = Int32(length(pr.idx))
        idx = b.pidx[k]
        if pr.state == "v"
            @cuda threads=THREADS blocks=nblocks(M) gather_f64!(b.pbuf, off, g.v, idx, M)
        elseif pr.state == "i_syn"
            @cuda threads=THREADS blocks=nblocks(M) gather_f64!(b.pbuf, off, g.isyn, idx, M)
        else
            @cuda threads=THREADS blocks=nblocks(M) gather_u32!(b.pbuf, off, g.refr, idx, M)
        end
        off += M
    end
    copyto!(b.pbuf_h, 1, b.pbuf, 1, Int(off))
    m0 = 0
    for pr in sim.probes
        for m in eachindex(pr.vals)
            pr.vals[m] = _f32(b.pbuf_h[m0 + m])
        end
        m0 += length(pr.vals)
    end
    return nothing
end

function release_backend!(b::GpuBackend)
    for g in b.pops
        g isa GLif || continue
        foreach(CUDA.unsafe_free!, (g.v, g.refr, g.isyn, g.G, g.ring, g.ring_off_d, g.D_d, g.erev_d, g.psyn_d, g.cnt))
    end
    for gq in b.projs
        foreach(CUDA.unsafe_free!, (gq.row_ptr, gq.targets, gq.T))
    end
    foreach(CUDA.unsafe_free!, b.pidx)
    CUDA.unsafe_free!(b.out)
    CUDA.unsafe_free!(b.pbuf)
    return nothing
end
