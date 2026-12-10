# GPU step (docs/plans/gpu.md §6). The only synchronisation point is copyto!(b.out_h, b.out).

lif_args(b::GpuBackend, g::GLif, p::LifPop, n::Int64) = (g.v, g.refr, g.isyn, g.G, g.ring, g.ring_off_d, g.D_d,
    g.erev_d, g.psyn_d, Int32(length(g.inc)), n, g.n, p.par[3], p.par[4], p.par[5], p.par[7], p.rm, p.p_m,
    p.n_ref, b.out, g.woff, g.nwords, g.flag)
# outside [t_start, t_stop) the source is off: no cell spikes
poisson_args(b::GpuBackend, g::GPoisson, p::PoissonPop, n::Int64, dt::Float64) =
    (b.out, g.woff, g.nwords, p.key, n % UInt64, g.n, p.par[2] <= Float64(n) * dt < p.par[3] ? p.p_spike : 0.0)
deposit_args(b::GpuBackend, gq::GProj) =
    ((b.pops[gq.post]::GLif).cnt, b.out, gq.pre_woff, gq.pre_nwords, gq.row_ptr, gq.targets)
function finalize_args(b::GpuBackend, gq::GProj, n::Int64)
    g = b.pops[gq.post]::GLif
    return (g.ring, g.ring_off[gq.r], (n + gq.d) % gq.D, g.n, g.cnt, gq.T)
end

function refresh_inputs!(g::GLif, sim::Sim)
    changed = false
    @inbounds for r in eachindex(g.inc)
        q = sim.projs[g.inc[r]]::BuiltinProj
        e = q.e_rev[]
        ps = q.p_syn
        if e !== g.erev_h[r] || ps !== g.psyn_h[r]
            g.erev_h[r] = e
            g.psyn_h[r] = ps
            changed = true
        end
    end
    if changed
        copyto!(g.erev_d, 1, g.erev_h, 1, length(g.erev_h))
        copyto!(g.psyn_d, 1, g.psyn_h, 1, length(g.psyn_h))
    end
    return nothing
end

function launch_pop!(b::GpuBackend, g::GLif, sim::Sim, n::Int64)
    refresh_inputs!(g, sim)
    @cuda threads=THREADS blocks=nblocks(g.n) lif_kernel!(lif_args(b, g, sim.pops[g.pop]::LifPop, n)...)
    return nothing
end
function launch_pop!(b::GpuBackend, g::GPoisson, sim::Sim, n::Int64)
    @cuda threads=THREADS blocks=nblocks(g.n) poisson_kernel!(poisson_args(b, g, sim.pops[g.pop]::PoissonPop, n, sim.dt)...)
    return nothing
end
function launch_proj!(b::GpuBackend, gq::GProj, n::Int64)
    @cuda threads=THREADS blocks=max(1, cld(Int(gq.pre_nwords), 8)) deposit_kernel!(deposit_args(b, gq)...)
    @cuda threads=THREADS blocks=nblocks((b.pops[gq.post]::GLif).n) finalize_kernel!(finalize_args(b, gq, n)...)
    return nothing
end

# Compile every kernel at Build (the host's Build timeout is 60 s; heartbeat during Run is only 10 s).
function compile_kernels!(b::GpuBackend, sim::Sim)
    for g in b.pops
        if g isa GLif
            @cuda launch=false lif_kernel!(lif_args(b, g, sim.pops[g.pop]::LifPop, Int64(0))...)
        else
            @cuda launch=false poisson_kernel!(poisson_args(b, g, sim.pops[g.pop]::PoissonPop, Int64(0), sim.dt)...)
        end
    end
    for gq in b.projs
        @cuda launch=false deposit_kernel!(deposit_args(b, gq)...)
        @cuda launch=false finalize_kernel!(finalize_args(b, gq, Int64(0))...)
    end
    return nothing
end

function decode_spikes!(sl::SpikeList, out::Vector{UInt32}, woff::Int32, nwords::Int32)
    c = 0
    idx = sl.idx
    @inbounds for w in 1:Int(nwords)
        m = out[Int(woff) + w]
        while m != 0x00000000
            c += 1
            idx[c] = Int32(32 * (w - 1) + trailing_zeros(m) + 1)
            m &= m - 0x00000001
        end
    end
    sl.n = c
    return nothing
end

function row_events(rp::Vector{Int64}, sl::SpikeList)::Int64
    ev = Int64(0)
    @inbounds for m in 1:sl.n
        i = Int(sl.idx[m])
        ev += rp[i + 1] - rp[i]
    end
    return ev
end

function backend_step!(b::GpuBackend, sim::Sim)
    n = sim.n
    apply_pending_log!(sim)                         # S0
    for g in b.pops                                 # S1 + S2 + S3
        launch_pop!(b, g, sim, n)
    end
    for gq in b.projs                               # S4
        launch_proj!(b, gq, n)
    end
    copyto!(b.out_h, b.out)                         # sync point
    b.host_stale = true
    bad = 0
    for g in b.pops                                 # S6 spikes
        decode_spikes!(g.spikes, b.out_h, g.woff, g.nwords)
        (g isa GLif && b.out_h[g.flag] != 0x00000000) && (bad = g.pop)
    end
    sim.n = n + 1
    sim.horizon = max(sim.horizon, sim.n)
    bad == 0 || throw(NonFiniteError(sim.pops[bad].id, n))
    ev = Int64(0)
    for gq in b.projs
        ev += row_events(gq.row_ptr_h, gq.pre_spikes)
    end
    sim.ctr_neuron_steps += sim.neurons
    sim.ctr_syn_events += ev
    return nothing
end
