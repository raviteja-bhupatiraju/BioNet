# Per-synapse generated plasticity (CONTRACT A4, docs/plans/l-plasticity.md §3).
#
# A projection whose synapse component has IR kind Plasticity keeps one instance per synapse.
# Instances are stored in post-major (CSC) order and split by the post population's chunks, so every
# per-step operation of chunk k touches only its own synapses and post neurons (no locks, P-invariant).
# Schedule of step n for chunk k (region 1):
#   S1 deliver_chunk!: X <- post states at t_n; on_pre! for arrivals (spikes of step n-d) with t_n;
#                      gsum[k] <- per-post sum of the out-port column (ascending pre)
#   S2 post population update (reads gsum as an input source)
#   S3 decay_chunk!:   step!(t_n); on_post! for this step's post spikes with t_{n+1}

struct PlastKernel{FI,FS,FP,FQ}
    init!::FI
    step!::FS
    on_pre!::FP
    on_post!::FQ
end

plast_kernel(gm::GenModule) =
    PlastKernel(gm.kernel.init!, gm.kernel.step!, gm.kernel.on_pre!, Base.invokelatest(getglobal, gm.mod, :on_post!))

mutable struct PlastProj{K,PP<:AbstractPop} <: AbstractProj
    id::String
    index::Int
    pre::Int
    post::Int
    n_pre::Int
    n_post::Int
    gm::GenModule
    kernel::K
    ctxa::Bool
    p::Vector{Float64}
    row_ptr::Vector{Int64}
    targets::Vector{Int32}
    part_ptr::Matrix{Int64}
    d::Int
    col_ptr::Vector{Int64}       # CSC: synapses of post j are positions col_ptr[j]:col_ptr[j+1]-1
    csc_of::Vector{Int64}        # canonical synapse id s (1-based) -> CSC position
    cstart::Vector{Int}          # chunk k owns CSC positions cstart[k]:cstart[k+1]-1
    S::Vector{Matrix{Float64}}
    R::Vector{Vector{Int32}}
    X::Vector{Matrix{Float64}}
    SPK::Vector{Matrix{Int32}}
    NSPK::Vector{Vector{Int}}
    pre_hist::SpikeHist
    post_lo::Vector{Int}
    post_hi::Vector{Int}
    post_pop::PP                 # concrete post population type: static dispatch in the hot path
    out_col::Int                 # state column of the out port, 0 for an observer
    gsum::Vector{Matrix{Float64}}  # per post chunk: rows x 1, summed out port (only when out_col > 0)
    src_cols::Vector{Int}        # In port m -> post state column (GenPop) or 1 = v, 2 = i_syn (bionet.lif)
end

nsyn(q::PlastProj) = length(q.targets)
plast_t_post(ctx::ChunkCtx) = Float64(ctx.n + 1) * ctx.dt

# ---------------------------------------------------------------- build: validation (pure)

const PORT_DIMS = Dict(:Voltage => [0, 1, 0], :Current => [0, 0, 1], :Conductance => [0, -1, 1], :Rate => [-1, 0, 0])
port_dim(t::Symbol) = get(PORT_DIMS, t, [0, 0, 0])

# Declared state dimensions of a generated component's IR (name => [T, V, I]); empty if the IR has none.
function ir_state_dims(ir_json::String)::Dict{String,Vector{Int}}
    out = Dict{String,Vector{Int}}()
    tree = try
        parse_json(ir_json)
    catch
        return out
    end
    states = tree isa Dict{String,Any} ? get(tree, "states", nothing) : nothing
    states isa Vector{Any} || return out
    for s in states
        s isa Dict{String,Any} || continue
        nm, d = get(s, "name", nothing), get(s, "dim", nothing)
        (nm isa String && d isa Vector{Any} && length(d) == 3) || continue
        out[nm] = Int[Int(x) for x in d]
    end
    return out
end

# In port bindings to post states (l-plasticity §3.2 rule 4): Vector of columns, or an error message.
function plast_src_cols(gm::GenModule, post::PopPlan)::Union{String,Vector{Int}}
    cols = Int[]
    nomatch(nm, ty) = "port mismatch: plasticity In port \"$nm\" ($ty) has no post state \"$nm\" of that dimension"
    if post.gm !== nothing
        pg = post.gm::GenModule
        dims = ir_state_dims((post.entry::GenEntry).ir_json)
        for (nm, ty) in zip(gm.in_names, gm.in_types)
            c = findfirst(==(nm), pg.state_names)
            c === nothing && return nomatch(nm, ty)
            haskey(dims, nm) && dims[nm] != port_dim(ty) && return nomatch(nm, ty)
            push!(cols, c)
        end
    elseif post.entry isa BuiltinEntry && (post.entry::BuiltinEntry).kind === :lif
        for (nm, ty) in zip(gm.in_names, gm.in_types)
            c = (nm == "v" && ty === :Voltage) ? 1 : ((nm == "i_syn" && ty === :Current) ? 2 : 0)
            c == 0 && return nomatch(nm, ty)
            push!(cols, c)
        end
    else
        isempty(gm.in_names) || return nomatch(gm.in_names[1], gm.in_types[1])
    end
    return cols
end

# Validates a plasticity projection and returns its ProjPlan (l-plasticity §3.2).
function plan_plast_proj(qs::ProjSpecJ, ge::GenEntry, pre::Int, post::Int, prep::PopPlan, postp::PopPlan,
                         dt::Float64, who::String)::ProjPlan
    b = ge.base
    if !(b.nspkout == 0 && b.nspkin == 0 && !b.has_on_input_spike && length(b.out_names) <= 1 && "w" in b.state_names)
        throw(BuildError("unsupported", "$who: plasticity component shape unsupported (needs state w, no spike ports, at most one output port)"))
    end
    postp.entry isa CableEntry && _bf("$who: a plasticity projection cannot target a cable population")
    postp.entry isa GenEntry || (postp.entry::BuiltinEntry).kind in (:lif, :poisson) ||
        _bf("$who: a plasticity projection must target a generated, bionet.lif or bionet.poisson population")
    dt > b.max_dt && _bf("$who: dt exceeds max_dt $(b.max_dt)")
    "w0" in b.baked_names && _bf("$who: param w0 is recompile-only; the weight cannot be set")
    isfinite(qs.weight) || _bf("$who: invalid weight $(qs.weight)")
    has_w0 = any(pi -> pi.name == "w0", b.live)
    gparams = qs.params
    if has_w0 && any(pr -> pr[1] == "w0", gparams)
        println(stderr, "ignored param w0 of proj ", qs.id, ": ProjSpec.weight wins")
        gparams = Tuple{String,Float64}[pr for pr in gparams if pr[1] != "w0"]
    end
    has_w0 || println(stderr, "proj ", qs.id, ": component has no live param w0; ProjSpec.weight ignored")
    gm, live = resolve_gen_params(ge, gparams, who)
    wi = findfirst(pi -> pi.name == "w0", gm.live)
    wi === nothing || (live[wi] = qs.weight)
    xcol = 0
    if length(gm.out_names) == 1
        postp.gm === nothing && _bf("$who: plasticity output port \"$(gm.out_names[1])\" needs a generated post population (a builtin post population accepts no generated output)")
        xcol = in_port_col(postp, gm.out_names[1], gm.out_types[1])
        xcol == 0 && _bf("$who: port mismatch: plasticity out port \"$(gm.out_names[1])\" ($(gm.out_types[1])) has no matching In port on population \"$(qs.post)\"")
    end
    cols = plast_src_cols(gm, postp)
    cols isa String && _bf("$who: $cols")
    if prep.gm !== nothing && (prep.gm::GenModule).nspkout < 1
        _bf("$who: pre population \"$(qs.pre)\" cannot emit spikes")
    end
    d = _delay_steps(qs.delay_ms, dt, who)
    return ProjPlan(qs, ge, gm, live, pre, post, d, xcol)
end

is_plast_plan(qp::ProjPlan) = qp.entry isa GenEntry && (qp.entry::GenEntry).ir_kind === :Plasticity

# ---------------------------------------------------------------- build: allocation

function make_plast_proj(id::String, index::Int, pre::Int, post::Int, gm::GenModule, p::Vector{Float64}, P::Int,
                         row_ptr::Vector{Int64}, targets::Vector{Int32}, part_ptr::Matrix{Int64}, d::Int,
                         hist::SpikeHist, post_pop::AbstractPop, src_cols::Vector{Int})
    return _make_plast_proj(plast_kernel(gm), id, index, pre, post, gm, p, P, row_ptr, targets, part_ptr, d, hist,
        post_pop, src_cols)
end
function _make_plast_proj(kernel::K, id, index, pre, post, gm::GenModule, p, P, row_ptr, targets, part_ptr, d,
                          hist, post_pop::PP, src_cols) where {K,PP<:AbstractPop}
    n_pre = length(row_ptr) - 1
    n_post = post_pop.n
    _, col_ptr, col_syn = build_csc(row_ptr, targets, n_pre, n_post)
    csc_of = Vector{Int64}(undef, length(targets))
    for c in eachindex(col_syn)
        csc_of[col_syn[c]] = c
    end
    lo, hi = copy(post_pop.lo), copy(post_pop.hi)
    cstart = Int[Int(col_ptr[lo[k]]) for k in 1:P]
    push!(cstart, length(targets) + 1)
    rows(k) = cstart[k + 1] - cstart[k]
    NS, NI = length(gm.state_names), length(gm.in_names)
    oc = isempty(gm.out_cols) ? 0 : gm.out_cols[1]
    gsum = oc == 0 ? Matrix{Float64}[] : [zeros(hi[k] - lo[k] + 1, 1) for k in 1:P]
    return PlastProj{K,PP}(id, index, pre, post, n_pre, n_post, gm, kernel, gm.ctx_args, copy(p), row_ptr, targets,
        part_ptr, d, col_ptr, csc_of, cstart,
        [zeros(rows(k), NS) for k in 1:P], [zeros(Int32, rows(k)) for k in 1:P], [zeros(rows(k), NI) for k in 1:P],
        [zeros(Int32, rows(k), 0) for k in 1:P], [Int[] for k in 1:P], hist, lo, hi, post_pop, oc, gsum, src_cols)
end

function plast_init!(q::PlastProj{K,PP}) where {K,PP}
    for k in eachindex(q.S)
        if q.ctxa
            q.kernel.init!(q.S[k], q.R[k], q.p, q.cstart[k] - 1, nsyn(q))
        else
            q.kernel.init!(q.S[k], q.R[k], q.p)
        end
    end
    return nothing
end

# Allocates, initialises and wires one plasticity projection into the simulation under construction.
function build_plast_proj!(qp::ProjPlan, qi::Int, pops::Vector{AbstractPop}, pplans::Vector{PopPlan}, P::Int,
                           row_ptr, targets, part_ptr)
    post_pop = pops[qp.post]
    gm = qp.gm::GenModule
    cols = plast_src_cols(gm, pplans[qp.post])::Vector{Int}
    q = make_plast_proj(qp.spec.id, qi, qp.pre, qp.post, gm, qp.par, P, row_ptr, targets, part_ptr, qp.d,
        pops[qp.pre].hist::SpikeHist, post_pop, cols)
    Base.invokelatest(plast_init!, q)
    q.out_col > 0 && add_input!(post_pop::GenPop, qp.xcol, q.gsum, 1)
    return q
end

_proj_bytes(q::PlastProj) = sizeof(q.row_ptr) + sizeof(q.targets) + sizeof(q.part_ptr) + sizeof(q.col_ptr) +
    sizeof(q.csc_of) + sum(k -> sizeof(q.S[k]) + sizeof(q.R[k]) + sizeof(q.X[k]), eachindex(q.S); init = 0)

# ---------------------------------------------------------------- S1: inputs, arrivals, output sum

function deliver_chunk!(q::PlastProj{K,PP}, ctx::ChunkCtx) where {K,PP}
    isempty(q.src_cols) || plast_fill_x!(q, q.post_pop, ctx.k)
    plast_arrivals!(q, ctx)
    q.out_col > 0 && plast_sum_out!(q, ctx.k)
    return nothing
end

function plast_fill_x!(q::PlastProj, pop::GenPop, k::Int)
    X = q.X[k]
    Ps = pop.S[k]
    lo, cs, cp = q.post_lo[k], q.cstart[k], q.col_ptr
    @inbounds for (m, col) in enumerate(q.src_cols)
        for j in lo:q.post_hi[k]
            x = Ps[j - lo + 1, col]
            for c in cp[j]:(cp[j + 1] - 1)
                X[c - cs + 1, m] = x
            end
        end
    end
    return nothing
end
function plast_fill_x!(q::PlastProj, pop::LifPop, k::Int)
    X = q.X[k]
    cs, cp = q.cstart[k], q.col_ptr
    @inbounds for (m, col) in enumerate(q.src_cols)
        src = col == 1 ? pop.v : pop.i_syn
        for j in q.post_lo[k]:q.post_hi[k]
            x = src[j]
            for c in cp[j]:(cp[j + 1] - 1)
                X[c - cs + 1, m] = x
            end
        end
    end
    return nothing
end
plast_fill_x!(q::PlastProj, pop::AbstractPop, k::Int) = nothing

function plast_arrivals!(q::PlastProj{K,PP}, ctx::ChunkCtx) where {K,PP}
    src = ctx.n - q.d
    src < 0 && return nothing
    h = q.pre_hist
    slot = Int(src % h.D) + 1
    h.step[slot] == src || throw(ErrorException("internal: spike history slot mismatch"))
    k = ctx.k
    S, R, X, p, kern = q.S[k], q.R[k], q.X[k], q.p, q.kernel
    pp, csc_of = q.part_ptr, q.csc_of
    cs = q.cstart[k]
    t, dt, n, ns = ctx.t, ctx.dt, Int(ctx.n), nsyn(q)
    ev = 0
    for m in 1:Int(h.cnt[slot])
        i = Int(h.buf[m, slot])
        for s in pp[k, i]:(pp[k + 1, i] - 1)
            r = Int(csc_of[s]) - cs + 1
            if q.ctxa
                kern.on_pre!(S, R, p, X, r, t, dt, cs - 1, ns, n)
            else
                kern.on_pre!(S, R, p, X, r, t, dt)
            end
            ev += 1
        end
    end
    ctx.syn_events += ev
    return nothing
end

function plast_sum_out!(q::PlastProj, k::Int)
    S, G = q.S[k], q.gsum[k]
    lo, cs, cp, oc = q.post_lo[k], q.cstart[k], q.col_ptr, q.out_col
    @inbounds for j in lo:q.post_hi[k]
        acc = 0.0
        for c in cp[j]:(cp[j + 1] - 1)
            acc = acc + S[c - cs + 1, oc]
        end
        G[j - lo + 1, 1] = acc
    end
    return nothing
end

# ---------------------------------------------------------------- S3: integration and post spikes

function decay_chunk!(q::PlastProj{K,PP}, ctx::ChunkCtx) where {K,PP}
    plast_step!(q, ctx)
    plast_on_post!(q, q.post_pop, ctx)
    plast_check!(q, ctx)
    return nothing
end

function plast_step!(q::PlastProj{K,PP}, ctx::ChunkCtx) where {K,PP}
    k = ctx.k
    if q.ctxa
        q.kernel.step!(q.S[k], q.R[k], q.p, q.X[k], q.SPK[k], q.NSPK[k], ctx.t, ctx.dt, q.cstart[k] - 1, nsyn(q), Int(ctx.n))
    else
        q.kernel.step!(q.S[k], q.R[k], q.p, q.X[k], q.SPK[k], q.NSPK[k], ctx.t, ctx.dt)
    end
    return nothing
end

# on_post! on every synapse of post neuron j (global, 1-based) of chunk k, ascending pre.
function plast_post_one!(q::PlastProj{K,PP}, k::Int, j::Int, t::Float64, ctx::ChunkCtx) where {K,PP}
    S, R, X, p, kern = q.S[k], q.R[k], q.X[k], q.p, q.kernel
    cs = q.cstart[k]
    for c in q.col_ptr[j]:(q.col_ptr[j + 1] - 1)
        r = Int(c) - cs + 1
        if q.ctxa
            kern.on_post!(S, R, p, X, r, t, ctx.dt, cs - 1, nsyn(q), Int(ctx.n))
        else
            kern.on_post!(S, R, p, X, r, t, ctx.dt)
        end
    end
    return nothing
end

function plast_on_post!(q::PlastProj, pop::Union{LifPop,PoissonPop}, ctx::ChunkCtx)
    k = ctx.k
    cs = pop.cspk[k]
    t = plast_t_post(ctx)
    for m in 1:pop.ccnt[k]
        plast_post_one!(q, k, Int(cs[m]), t, ctx)
    end
    return nothing
end
function plast_on_post!(q::PlastProj, pop::GenPop, ctx::ChunkCtx)
    pop.gm.nspkout >= 1 || return nothing
    k = ctx.k
    spk = pop.SPK[k]
    off = pop.lo[k] - 1
    t = plast_t_post(ctx)
    for m in 1:pop.NSPK[k][1]
        plast_post_one!(q, k, off + Int(spk[m, 1]), t, ctx)
    end
    return nothing
end

function plast_check!(q::PlastProj, ctx::ChunkCtx)
    bad = false
    for x in q.S[ctx.k]
        isfinite(x) || (bad = true)
    end
    if bad
        ctx.nonfinite = true
        ctx.bad_owner = -q.index
    end
    return nothing
end

# ---------------------------------------------------------------- checkpoint and hash

snap_proj(q::PlastProj) = (copy(q.p), Matrix{Float64}[copy(s) for s in q.S], Vector{Int32}[copy(r) for r in q.R])
function restore_proj!(q::PlastProj, s, dt::Float64)
    copyto!(q.p, s[1])
    for k in eachindex(q.S)
        copyto!(q.S[k], s[2][k])
        copyto!(q.R[k], s[3][k])
    end
    return nothing
end
function hash_proj!(f::Fnv, q::PlastProj)
    feed_matrix!(f, q.S)
    feed_R!(f, q.R)
    return nothing
end

# ---------------------------------------------------------------- warm-up (LoadComponent)

function _plast_drive!(kern::K, ctxa::Bool, S, R, p, X, SPK, nspk, dt::Float64) where {K}
    N = size(S, 1)
    for n in 0:2
        t = n * dt
        if ctxa
            kern.on_pre!(S, R, p, X, 1, t, dt, 0, N, n)
            kern.step!(S, R, p, X, SPK, nspk, t, dt, 0, N, n)
            kern.on_post!(S, R, p, X, 2, t + dt, dt, 0, N, n)
        else
            kern.on_pre!(S, R, p, X, 1, t, dt)
            kern.step!(S, R, p, X, SPK, nspk, t, dt)
            kern.on_post!(S, R, p, X, 2, t + dt, dt)
        end
    end
    return nothing
end
_plast_measure(kern::K, ctxa, S, R, p, X, SPK, nspk, dt) where {K} =
    @allocated _plast_drive!(kern, ctxa, S, R, p, X, SPK, nspk, dt)

function warmup_plast(gm::GenModule)::Int
    isdefined(gm.mod, :on_post!) || throw(ProtoError("kernel_mismatch", "module $(gm.module_name) does not define on_post!"))
    kern = plast_kernel(gm)
    dt = min(0.1, gm.max_dt)
    S, R = zeros(2, length(gm.state_names)), zeros(Int32, 2)
    X, SPK, nspk = zeros(2, length(gm.in_names)), zeros(Int32, 2, 0), Int[]
    p = Float64[pi.default for pi in gm.live]
    if gm.ctx_args
        kern.init!(S, R, p, 0, 2)
    else
        kern.init!(S, R, p)
    end
    _plast_drive!(kern, gm.ctx_args, S, R, p, X, SPK, nspk, dt)
    return _plast_measure(kern, gm.ctx_args, S, R, p, X, SPK, nspk, dt)
end
