# The BNSS-1 step (plan section 8).
# No fused ops, no library exponential, no reductions over state in this file (see plan 9).

# Unwrap task failures to the root exception.
function root_exception(e)
    while true
        if e isa CompositeException && !isempty(e.exceptions)
            e = e.exceptions[1]
        elseif e isa TaskFailedException
            e = e.task.exception
        else
            return e
        end
    end
end

# Backend dispatch (docs/plans/gpu.md D10): the CPU path is a direct call and stays allocation-free.
sim_step!(sim::Sim) = sim.backend isa CpuBackend ? cpu_step!(sim) : backend_step!(sim.backend, sim)

function cpu_step!(sim::Sim)
    n = sim.n
    apply_pending_log!(sim)
    t = Float64(n) * sim.dt
    for c in sim.ctxs
        c.n = n
        c.t = t
        c.nonfinite = false
        c.bad_owner = 0
        c.syn_events = 0
    end
    region1!(sim)
    for pop in sim.pops
        merge_spikes!(pop, sim)
    end
    check_nonfinite!(sim)
    isempty(sim.builtin_projs) || region2!(sim)
    for q in sim.stdp_projs
        stdp_step!(q)
    end
    for pi in sim.hist_pops
        write_hist!(sim.pops[pi], sim)
    end
    sim.n = n + 1
    sim.horizon = max(sim.horizon, sim.n)
    sim.ctr_neuron_steps += sim.neurons
    ev = Int64(0)
    for c in sim.ctxs
        ev += c.syn_events
    end
    sim.ctr_syn_events += ev
    return nothing
end

function region1!(sim::Sim)
    if sim.threaded
        region1_threaded!(sim)
    else
        for c in sim.ctxs
            region1_chunk!(sim, c)
        end
    end
    return nothing
end
function region1_threaded!(sim::Sim)
    Threads.@threads :static for k in 1:sim.P
        region1_chunk!(sim, sim.ctxs[k])
    end
    return nothing
end
function region1_chunk!(sim::Sim, ctx::ChunkCtx)
    for q in sim.projs
        deliver_chunk!(q, ctx)
    end
    for p in sim.pops
        update_chunk!(p, ctx)
    end
    for q in sim.projs
        decay_chunk!(q, ctx)
    end
    return nothing
end

function region2!(sim::Sim)
    if sim.threaded
        region2_threaded!(sim)
    else
        for c in sim.ctxs
            region2_chunk!(sim, c)
        end
    end
    return nothing
end
function region2_threaded!(sim::Sim)
    Threads.@threads :static for k in 1:sim.P
        region2_chunk!(sim, sim.ctxs[k])
    end
    return nothing
end
function region2_chunk!(sim::Sim, ctx::ChunkCtx)
    for q in sim.builtin_projs
        deposit_chunk!(q, ctx)
    end
    return nothing
end

# ---------------------------------------------------------------- S1 delivery

function deliver_chunk!(q::BuiltinProj, ctx::ChunkCtx)
    k = ctx.k
    slot = Int(ctx.n % q.D) + 1
    ring = q.ring
    g = q.g
    @inbounds for j in q.post_lo[k]:q.post_hi[k]
        g[j] = g[j] + ring[j, slot]
        ring[j, slot] = 0.0
    end
    return nothing
end

function deliver_chunk!(q::GenProj{K}, ctx::ChunkCtx) where {K}
    src = ctx.n - q.d
    src < 0 && return nothing
    h = q.pre_hist
    slot = Int(src % h.D) + 1
    h.step[slot] == src || throw(ErrorException("internal: spike history slot mismatch"))
    k = ctx.k
    cnt = Int(h.cnt[slot])
    G = q.G[k]
    R = q.R[k]
    X = q.X[k]
    pp = q.part_ptr
    lo = q.post_lo[k]
    targets = q.targets
    p = q.p
    kern = q.kernel
    t = ctx.t
    dt = ctx.dt
    ctxa = q.gm.ctx_args
    npop = q.n_post
    ev = 0
    for m in 1:cnt
        i = Int(h.buf[m, slot])
        for s in pp[k, i]:(pp[k + 1, i] - 1)
            j = Int(targets[s])
            if ctxa
                kern.on_pre!(G, R, p, X, j - lo + 1, t, dt, lo - 1, npop, Int(ctx.n))
            else
                kern.on_pre!(G, R, p, X, j - lo + 1, t, dt)
            end
            ev += 1
        end
    end
    ctx.syn_events += ev
    return nothing
end

# ---------------------------------------------------------------- S2 population update

function update_chunk!(pop::LifPop, ctx::ChunkCtx)
    k = ctx.k
    par = pop.par
    v_rest = par[3]
    v_reset = par[4]
    v_th = par[5]
    i_e = par[7]
    rm = pop.rm
    p_m = pop.p_m
    n_ref = pop.n_ref
    v = pop.v
    refr = pop.refr
    i_syn = pop.i_syn
    inc = pop.inc
    cs = pop.cspk[k]
    cnt = 0
    bad = false
    @inbounds for j in pop.lo[k]:pop.hi[k]
        vj = v[j]
        isyn = 0.0
        for r in inc
            isyn = isyn + r.g[j] * (r.e_rev[] - vj)
        end
        i_syn[j] = isyn
        if refr[j] > 0
            refr[j] -= 0x00000001
            v[j] = v_reset
        else
            i_tot = isyn + i_e
            v_inf = v_rest + i_tot * rm
            vn = v_inf + (vj - v_inf) * p_m
            if vn >= v_th
                vn = v_reset
                refr[j] = n_ref
                cnt += 1
                cs[cnt] = Int32(j)
            end
            v[j] = vn
            isfinite(vn) || (bad = true)
        end
    end
    pop.ccnt[k] = cnt
    if bad
        ctx.nonfinite = true
        ctx.bad_owner = pop.index
    end
    return nothing
end

function update_chunk!(pop::PoissonPop, ctx::ChunkCtx)
    k = ctx.k
    key = pop.key
    N = UInt64(pop.n)
    nn = UInt64(ctx.n)
    p_spike = pop.p_spike
    cs = pop.cspk[k]
    cnt = 0
    # on from t_start to t_stop; the stream is keyed by step and cell, so the spikes while on are the untimed ones
    on = pop.par[2] <= ctx.t < pop.par[3]
    @inbounds for j in pop.lo[k]:(on ? pop.hi[k] : pop.lo[k] - 1)
        x = sm64_at(key, nn * N + UInt64(j - 1))
        if u53(x) < p_spike
            cnt += 1
            cs[cnt] = Int32(j)
        end
    end
    pop.ccnt[k] = cnt
    return nothing
end

function update_chunk!(pop::GenPop{K}, ctx::ChunkCtx) where {K}
    gen_pop_update!(pop, ctx)
    return nothing
end

function gen_pop_update!(pop::GenPop{K}, ctx::ChunkCtx) where {K}
    k = ctx.k
    X = pop.X[k]
    S = pop.S[k]
    fill!(X, 0.0)
    for (col, Gs, ocol) in pop.in_src
        Gk = Gs[k]
        for r in 1:size(X, 1)
            X[r, col] += Gk[r, ocol]
        end
    end
    if pop.gm.ctx_args
        pop.kernel.step!(S, pop.R[k], pop.p, X, pop.SPK[k], pop.NSPK[k], ctx.t, ctx.dt, pop.lo[k] - 1, pop.n, Int(ctx.n))
    else
        pop.kernel.step!(S, pop.R[k], pop.p, X, pop.SPK[k], pop.NSPK[k], ctx.t, ctx.dt)
    end
    bad = false
    for x in S
        isfinite(x) || (bad = true)
    end
    if bad
        ctx.nonfinite = true
        ctx.bad_owner = pop.index
    end
    return nothing
end

# ---------------------------------------------------------------- S3 decay

function decay_chunk!(q::BuiltinProj, ctx::ChunkCtx)
    k = ctx.k
    g = q.g
    p_syn = q.p_syn
    @inbounds for j in q.post_lo[k]:q.post_hi[k]
        g[j] = g[j] * p_syn
    end
    return nothing
end

function decay_chunk!(q::GenProj{K}, ctx::ChunkCtx) where {K}
    gen_proj_decay!(q, ctx)
    return nothing
end

function gen_proj_decay!(q::GenProj{K}, ctx::ChunkCtx) where {K}
    k = ctx.k
    G = q.G[k]
    if q.gm.ctx_args
        q.kernel.step!(G, q.R[k], q.p, q.X[k], q.SPK[k], q.NSPK[k], ctx.t, ctx.dt, q.post_lo[k] - 1, q.n_post, Int(ctx.n))
    else
        q.kernel.step!(G, q.R[k], q.p, q.X[k], q.SPK[k], q.NSPK[k], ctx.t, ctx.dt)
    end
    bad = false
    for x in G
        isfinite(x) || (bad = true)
    end
    if bad
        ctx.nonfinite = true
        ctx.bad_owner = -q.index
    end
    return nothing
end

# One on_pre! call for warm-up (instance j of chunk 1).
function gen_on_pre_one!(q::GenProj{K}, ctx::ChunkCtx, j::Int) where {K}
    k = ctx.k
    if q.gm.ctx_args
        q.kernel.on_pre!(q.G[k], q.R[k], q.p, q.X[k], j, ctx.t, ctx.dt, q.post_lo[k] - 1, q.n_post, Int(ctx.n))
    else
        q.kernel.on_pre!(q.G[k], q.R[k], q.p, q.X[k], j, ctx.t, ctx.dt)
    end
    return nothing
end

# ---------------------------------------------------------------- merge

function _merge_chunks!(sl::SpikeList, cspk::Vector{Vector{Int32}}, ccnt::Vector{Int})
    pos = 0
    idx = sl.idx
    for k in eachindex(cspk)
        c = ccnt[k]
        c > 0 || continue
        copyto!(idx, pos + 1, cspk[k], 1, c)
        pos += c
    end
    sl.n = pos
    return nothing
end

function merge_spikes!(pop::LifPop, sim::Sim)
    _merge_chunks!(pop.spikes, pop.cspk, pop.ccnt)
    return nothing
end
function merge_spikes!(pop::PoissonPop, sim::Sim)
    _merge_chunks!(pop.spikes, pop.cspk, pop.ccnt)
    return nothing
end
function merge_spikes!(pop::CablePop, sim::Sim)
    _merge_chunks!(pop.spikes, pop.cspk, pop.ccnt)
    return nothing
end
function merge_spikes!(pop::GenPop{K}, sim::Sim) where {K}
    sl = pop.spikes
    pos = 0
    if pop.gm.nspkout >= 1
        for k in eachindex(pop.SPK)
            off = Int32(pop.lo[k] - 1)
            spk = pop.SPK[k]
            for m in 1:pop.NSPK[k][1]
                pos += 1
                sl.idx[pos] = off + spk[m, 1]
            end
        end
    end
    sl.n = pos
    return nothing
end

# ---------------------------------------------------------------- non-finite check

function check_nonfinite!(sim::Sim)
    for c in sim.ctxs
        if c.nonfinite
            b = c.bad_owner
            owner = b > 0 ? sim.pops[b].id : sim.projs[-b].id
            n = sim.n
            sim.n = n + 1
            sim.horizon = max(sim.horizon, sim.n)
            throw(NonFiniteError(owner, n))
        end
    end
    return nothing
end

# ---------------------------------------------------------------- S4 spike propagation

function deposit_chunk!(q::BuiltinProj, ctx::ChunkCtx)
    k = ctx.k
    slot = Int((ctx.n + q.d) % q.D) + 1
    ps = q.pre_spikes
    idx = ps.idx
    pp = q.part_ptr
    ring = q.ring
    w = q.w
    targets = q.targets
    ev = 0
    @inbounds for m in 1:ps.n
        i = Int(idx[m])
        a = pp[k, i]
        b = pp[k + 1, i] - 1
        for s in a:b
            j = Int(targets[s])
            ring[j, slot] = ring[j, slot] + w[s]
        end
        if b >= a
            ev += Int(b - a + 1)
        end
    end
    ctx.syn_events += ev
    return nothing
end

# ---------------------------------------------------------------- S5 plasticity

function stdp_step!(q::BuiltinProj)
    par = q.par
    a_plus = par[5]
    a_minus = par[6]
    w_min = par[7]
    w_max = par[8]
    x_pre = q.x_pre
    y_post = q.y_post
    w = q.w
    targets = q.targets
    p_plus = q.p_plus
    p_minus = q.p_minus
    @inbounds for i in eachindex(x_pre)
        x_pre[i] = x_pre[i] * p_plus
    end
    @inbounds for j in eachindex(y_post)
        y_post[j] = y_post[j] * p_minus
    end
    pre = q.pre_spikes
    post = q.post_spikes
    @inbounds for m in 1:pre.n
        i = Int(pre.idx[m])
        for s in q.row_ptr[i]:(q.row_ptr[i + 1] - 1)
            w[s] = bn_clamp(w[s] - a_minus * y_post[targets[s]], w_min, w_max)
        end
    end
    @inbounds for m in 1:post.n
        j = Int(post.idx[m])
        for e in q.col_ptr[j]:(q.col_ptr[j + 1] - 1)
            s = q.col_syn[e]
            w[s] = bn_clamp(w[s] + a_plus * x_pre[q.sources[s]], w_min, w_max)
        end
    end
    @inbounds for m in 1:pre.n
        i = Int(pre.idx[m])
        x_pre[i] = x_pre[i] + 1.0
    end
    @inbounds for m in 1:post.n
        j = Int(post.idx[m])
        y_post[j] = y_post[j] + 1.0
    end
    return nothing
end

# ---------------------------------------------------------------- spike history for generated delivery

function write_hist!(pop::LifPop, sim::Sim)
    _write_hist!(pop.hist, pop.spikes, sim.n)
    return nothing
end
function write_hist!(pop::PoissonPop, sim::Sim)
    _write_hist!(pop.hist, pop.spikes, sim.n)
    return nothing
end
function write_hist!(pop::CablePop, sim::Sim)
    _write_hist!(pop.hist, pop.spikes, sim.n)
    return nothing
end
function write_hist!(pop::GenPop{K}, sim::Sim) where {K}
    _write_hist!(pop.hist, pop.spikes, sim.n)
    return nothing
end
function _write_hist!(h::SpikeHist, sl::SpikeList, n::Int64)
    q = Int(n % h.D) + 1
    for m in 1:sl.n
        h.buf[m, q] = sl.idx[m]
    end
    h.cnt[q] = Int32(sl.n)
    h.step[q] = n
    return nothing
end
_write_hist!(::Nothing, sl::SpikeList, n::Int64) = nothing
