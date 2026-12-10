# Network build: validation and allocation (plan section 7).

struct PopPlan
    spec::PopSpecJ
    entry::ComponentEntry
    gm::Union{Nothing,GenModule}
    par::Vector{Float64}
    v0::Float64
end

struct ProjPlan
    spec::ProjSpecJ
    entry::ComponentEntry
    gm::Union{Nothing,GenModule}
    par::Vector{Float64}
    pre::Int
    post::Int
    d::Int
    xcol::Int          # generated only: X column of the post In port
end

@noinline _bf(msg::String) = throw(BuildError("build_failed", msg))

function _entry_kind(e::BuiltinEntry)::Symbol
    return e.kind
end

# Resolve builtin params: defaults, then overrides, with all range/semantic checks.
function resolve_builtin_params(e::BuiltinEntry, overrides::Vector{Tuple{String,Float64}}, dt::Float64, who::String)
    par = Float64[pi.default for pi in e.params]
    seen = Set{String}()
    for (name, val) in overrides
        name in seen && _bf("$who: duplicate param $name")
        push!(seen, name)
        idx = findfirst(pi -> pi.name == name, e.params)
        if idx === nothing
            if name in e.extra_params
                println(stderr, "ignored param ", name, " of ", who)
                continue
            end
            _bf("$who: unknown param $name")
        end
        pi = e.params[idx]
        (isfinite(val) && pi.min <= val <= pi.max) || _bf("$who: param out of range: $name = $val")
        par[idx] = val
    end
    msg = builtin_semantics(e.kind, par)
    msg === nothing || _bf("$who: invalid param: $msg")
    try
        check_derived(e.kind, par, dt)
    catch ex
        (ex isa ExpDomainError || ex isa ArgumentError) || rethrow()
        _bf("$who: exp domain: " * sprint(showerror, ex))
    end
    return par
end

# Resolve generated params: returns (module, live values). Baked overrides select an override module.
function resolve_gen_params(e::GenEntry, overrides::Vector{Tuple{String,Float64}}, who::String; skip_live::Set{String} = Set{String}())
    base = e.base
    live = Float64[pi.default for pi in base.live]
    baked = Tuple{String,Float64}[]
    seen = Set{String}()
    for (name, val) in overrides
        name in seen && _bf("$who: duplicate param $name")
        push!(seen, name)
        li = findfirst(pi -> pi.name == name, base.live)
        if li !== nothing
            pi = base.live[li]
            (isfinite(val) && pi.min <= val <= pi.max) || _bf("$who: param out of range: $name = $val")
            live[li] = val
        elseif name in base.baked_names
            isfinite(val) || _bf("$who: param out of range: $name = $val")
            push!(baked, (name, val))
        else
            _bf("$who: unknown param $name")
        end
    end
    gm = base
    if !isempty(baked)
        gm = try
            get_override_module(e, baked)
        catch ex
            if ex isa ProtoError
                throw(BuildError(ex.code, who * ": " * ex.msg))
            end
            rethrow()
        end
    end
    return gm, live
end

# In-port column of a post population for a generated synapse out port (name and type must match), 0 if none.
function in_port_col(pp::PopPlan, name::String, type::Symbol)::Int
    pp.entry isa CableEntry && return cable_in_col(name, type)
    pg = pp.gm::GenModule
    for (ci, nm) in enumerate(pg.in_names)
        (nm == name && pg.in_types[ci] === type) && return ci
    end
    return 0
end

add_input!(pop::GenPop, col::Int, G::Vector{Matrix{Float64}}, ocol::Int) = (push!(pop.in_src, (col, G, ocol)); nothing)

function _delay_steps(delay_ms::Float64, dt::Float64, who::String)::Int
    x = delay_ms / dt
    (isfinite(x) && x >= 0.0 && x < 4.611686018427388e18) || _bf("$who: invalid delay")
    d = round_ties_away(x)
    d < 1 && _bf("$who: delay too short")
    d > 2^20 && _bf("$who: invalid delay")
    return Int(d)
end

function make_lif_pop(id::String, index::Int, n::Int, info::Vector{ParamInfo}, par::Vector{Float64},
                      v0::Float64, dt::Float64, P::Int)
    lo, hi = chunk_bounds(n, P)
    pop = LifPop(id, index, n, info, copy(par), 0.0, 0.0, UInt32(0), fill(v0, n), zeros(UInt32, n), zeros(n),
        BuiltinProjRef[], lo, hi, [Vector{Int32}(undef, hi[k] - lo[k] + 1) for k in 1:P], zeros(Int, P),
        SpikeList(Vector{Int32}(undef, n), 0), nothing)
    derive!(pop, dt)
    return pop
end

function make_poisson_pop(id::String, index::Int, n::Int, info::Vector{ParamInfo}, par::Vector{Float64},
                          seed::UInt64, dt::Float64, P::Int)
    lo, hi = chunk_bounds(n, P)
    pop = PoissonPop(id, index, n, info, copy(par), 0.0, stream_key(seed, "pop:" * id), lo, hi,
        [Vector{Int32}(undef, hi[k] - lo[k] + 1) for k in 1:P], zeros(Int, P),
        SpikeList(Vector{Int32}(undef, n), 0), nothing)
    derive!(pop, dt)
    return pop
end

function make_gen_pop(id::String, index::Int, n::Int, gm::GenModule, p::Vector{Float64}, P::Int)
    return _make_gen_pop(gm.kernel, id, index, n, gm, p, P)
end
function _make_gen_pop(kernel::K, id::String, index::Int, n::Int, gm::GenModule, p::Vector{Float64}, P::Int) where {K}
    lo, hi = chunk_bounds(n, P)
    NS = length(gm.state_names)
    NI = length(gm.in_names)
    NO = gm.nspkout
    rows(k) = hi[k] - lo[k] + 1
    return GenPop{K}(id, index, n, gm, kernel, copy(p), lo, hi,
        [zeros(rows(k), NS) for k in 1:P], [zeros(Int32, rows(k)) for k in 1:P],
        [zeros(rows(k), NI) for k in 1:P], [zeros(Int32, rows(k), NO) for k in 1:P],
        [zeros(Int, NO) for k in 1:P], Tuple{Int,Vector{Matrix{Float64}},Int}[],
        SpikeList(Vector{Int32}(undef, n), 0), nothing)
end

function gen_init!(pop::GenPop{K}) where {K}
    for k in eachindex(pop.S)
        if pop.gm.ctx_args
            pop.kernel.init!(pop.S[k], pop.R[k], pop.p, pop.lo[k] - 1, pop.n)
        else
            pop.kernel.init!(pop.S[k], pop.R[k], pop.p)
        end
    end
    return nothing
end

function make_gen_proj(id::String, index::Int, pre::Int, post::Int, n_pre::Int, n_post::Int, gm::GenModule,
                       p::Vector{Float64}, P::Int, row_ptr, targets, part_ptr, d::Int, hist::SpikeHist,
                       post_lo::Vector{Int}, post_hi::Vector{Int})
    return _make_gen_proj(gm.kernel, id, index, pre, post, n_pre, n_post, gm, p, P, row_ptr, targets,
        part_ptr, d, hist, post_lo, post_hi)
end
function _make_gen_proj(kernel::K, id, index, pre, post, n_pre, n_post, gm::GenModule, p, P, row_ptr, targets,
                        part_ptr, d, hist, post_lo, post_hi) where {K}
    NS = length(gm.state_names)
    rows(k) = post_hi[k] - post_lo[k] + 1
    return GenProj{K}(id, index, pre, post, n_pre, n_post, gm, kernel, copy(p), row_ptr, targets, part_ptr, d,
        [zeros(rows(k), NS) for k in 1:P], [zeros(Int32, rows(k)) for k in 1:P],
        [zeros(rows(k), 0) for k in 1:P], [zeros(Int32, rows(k), 0) for k in 1:P],
        [Int[] for k in 1:P], hist, post_lo, post_hi, (isempty(gm.out_cols) ? 0 : gm.out_cols[1]))
end

function gen_proj_init!(q::GenProj{K}) where {K}
    for k in eachindex(q.G)
        if q.gm.ctx_args
            q.kernel.init!(q.G[k], q.R[k], q.p, q.post_lo[k] - 1, q.n_post)
        else
            q.kernel.init!(q.G[k], q.R[k], q.p)
        end
    end
    return nothing
end

_arrbytes(a::AbstractArray) = sizeof(a)

function build_sim(spec::NetworkSpecJ, reg::Registry; P::Int = Threads.threadpoolsize(:default),
                   threaded::Union{Nothing,Bool} = nothing, backend::Symbol = :env)::Sim
    P >= 1 || _bf("invalid chunk count")
    dt = spec.dt_ms
    (isfinite(dt) && dt > 0.0) || _bf("invalid dt")
    max_bytes = parse(Int, get(ENV, "BIONET_MAX_BYTES", "8589934592"))

    # 2. ids
    pop_by_id = Dict{String,Int}()
    for (i, ps) in enumerate(spec.pops)
        haskey(pop_by_id, ps.id) && _bf("duplicate id \"$(ps.id)\"")
        pop_by_id[ps.id] = i
    end
    proj_by_id = Dict{String,Int}()
    for (i, qs) in enumerate(spec.projs)
        haskey(proj_by_id, qs.id) && _bf("duplicate id \"$(qs.id)\"")
        proj_by_id[qs.id] = i
    end

    # 3/4. pops
    pplans = PopPlan[]
    for ps in spec.pops
        who = "pop $(ps.id)"
        e = get(reg, ps.component, nothing)
        e === nothing && throw(BuildError("unknown_component", "unknown component \"$(ps.component)\""))
        if e isa BuiltinEntry
            (e.kind === :lif || e.kind === :poisson) || _bf("$who: component \"$(ps.component)\" has the wrong role")
            ps.size >= 1 || _bf("$who: empty pop")
            (e.max_dt > 0.0 && dt > e.max_dt) && _bf("$who: dt exceeds max_dt $(e.max_dt)")
            par = resolve_builtin_params(e, ps.params, dt, who)
            v0 = 0.0
            if e.kind === :lif
                vars = Dict{String,Float64}(pi.name => par[k] for (k, pi) in enumerate(e.params))
                v0 = try
                    eval_init(e.v_init, vars)
                catch ex
                    ex isa ProtoError && _bf("$who: " * ex.msg)
                    rethrow()
                end
            end
            push!(pplans, PopPlan(ps, e, nothing, par, v0))
        elseif e isa CableEntry
            ps.size >= 1 || _bf("$who: empty pop")
            par, msg = resolve_cable_params(e, ps.params)
            msg === nothing || _bf("$who: $msg")
            topo = cable_topology(par, ps.size)
            topo isa String && _bf("$who: $topo")
            push!(pplans, PopPlan(ps, e, nothing, par, 0.0))
        else
            ge = e::GenEntry
            (ge.ir_kind === :Neuron || ge.ir_kind === :Input) || _bf("$who: component \"$(ps.component)\" has the wrong role")
            b = ge.base
            if b.nspkin != 0 || b.has_on_input_spike || b.has_on_pre || b.has_on_post
                throw(BuildError("unsupported", "$who: generated population uses spike inputs or synaptic events (unsupported in v0)"))
            end
            ps.size >= 1 || _bf("$who: empty pop")
            dt > b.max_dt && _bf("$who: dt exceeds max_dt $(b.max_dt)")
            gm, live = resolve_gen_params(ge, ps.params, who)
            push!(pplans, PopPlan(ps, e, gm, live, 0.0))
        end
    end

    # 5/6. projections
    qplans = ProjPlan[]
    for qs in spec.projs
        who = "proj $(qs.id)"
        e = get(reg, qs.synapse, nothing)
        e === nothing && throw(BuildError("unknown_component", "unknown component \"$(qs.synapse)\""))
        pre = get(pop_by_id, qs.pre, 0)
        post = get(pop_by_id, qs.post, 0)
        (pre == 0 || post == 0) && _bf("$who: pop not found (pre \"$(qs.pre)\", post \"$(qs.post)\")")
        prep = pplans[pre]
        postp = pplans[post]
        e isa CableEntry && _bf("$who: component \"$(qs.synapse)\" has the wrong role")
        if e isa BuiltinEntry
            (e.kind === :exp_cond || e.kind === :exp_cond_stdp) || _bf("$who: component \"$(qs.synapse)\" has the wrong role")
            (postp.entry isa BuiltinEntry && (postp.entry::BuiltinEntry).kind === :lif) ||
                _bf("$who: a builtin synapse must target a bionet.lif population")
            (e.max_dt > 0.0 && dt > e.max_dt) && _bf("$who: dt exceeds max_dt $(e.max_dt)")
            par = resolve_builtin_params(e, qs.params, dt, who)
            (isfinite(qs.weight) && qs.weight >= 0.0) || _bf("$who: invalid weight $(qs.weight)")
            if e.kind === :exp_cond_stdp
                (par[7] <= qs.weight <= par[8]) || _bf("$who: invalid weight $(qs.weight) outside [w_min, w_max]")
            end
            d = _delay_steps(qs.delay_ms, dt, who)
            push!(qplans, ProjPlan(qs, e, nothing, par, pre, post, d, 0))
        else
            ge = e::GenEntry
            if ge.ir_kind === :Plasticity   # CONTRACT A4 (plasticity.jl)
                push!(qplans, plan_plast_proj(qs, ge, pre, post, prep, postp, dt, who))
                continue
            end
            ge.ir_kind === :Synapse || _bf("$who: component \"$(qs.synapse)\" has the wrong role")
            b = ge.base
            if !(length(b.out_names) == 1 && isempty(b.in_names) && b.nspkout == 0 && !b.has_on_post && !b.has_on_input_spike)
                throw(BuildError("unsupported", "$who: generated synapse shape unsupported in v0"))
            end
            (postp.gm !== nothing || postp.entry isa CableEntry) ||
                _bf("$who: a generated synapse must target a generated or cable population")
            dt > b.max_dt && _bf("$who: dt exceeds max_dt $(b.max_dt)")
            "w" in b.baked_names && _bf("$who: param w is recompile-only; the weight cannot be set")
            isfinite(qs.weight) || _bf("$who: invalid weight $(qs.weight)")
            gparams = qs.params
            if any(pr -> pr[1] == "w", gparams) && any(pi -> pi.name == "w", b.live)
                println(stderr, "ignored param w of proj ", qs.id, ": ProjSpec.weight wins")
                gparams = Tuple{String,Float64}[pr for pr in gparams if pr[1] != "w"]
            end
            gm, live = resolve_gen_params(ge, gparams, who)
            wi = findfirst(pi -> pi.name == "w", gm.live)
            wi === nothing || (live[wi] = qs.weight)
            xcol = in_port_col(postp, gm.out_names[1], gm.out_types[1])
            xcol == 0 && _bf("$who: port mismatch: synapse out port \"$(gm.out_names[1])\" ($(gm.out_types[1])) has no matching In port on population \"$(qs.post)\"")
            if prep.gm !== nothing && (prep.gm::GenModule).nspkout < 1
                _bf("$who: pre population \"$(qs.pre)\" cannot emit spikes")
            end
            d = _delay_steps(qs.delay_ms, dt, who)
            push!(qplans, ProjPlan(qs, e, gm, live, pre, post, d, xcol))
        end
    end

    # 7. memory estimate
    est = 0
    for pp in pplans
        est += pp.spec.size * 64
    end
    hist_dmax = zeros(Int, length(pplans))
    for qp in qplans
        n_post = pplans[qp.post].spec.size
        if qp.gm === nothing
            est += n_post * (qp.d + 1) * 8 + n_post * 8
        else
            est += n_post * (length(qp.gm.state_names) + 1) * 8
            hist_dmax[qp.pre] = max(hist_dmax[qp.pre], qp.d)
        end
    end
    for (i, dm) in enumerate(hist_dmax)
        dm > 0 && (est += pplans[i].spec.size * (dm + 1) * 4)
    end
    est > max_bytes && _bf("network too large: $est bytes")

    # allocation: populations
    neurons = sum(pp.spec.size for pp in pplans; init = 0)
    thr = threaded === nothing ?
          (P > 1 && neurons >= 4096 && get(ENV, "BIONET_FORCE_SERIAL", "") != "1") : threaded
    pops = AbstractPop[]
    for (i, pp) in enumerate(pplans)
        n = pp.spec.size
        if pp.entry isa CableEntry
            push!(pops, make_cable_pop(pp.spec.id, i, n, (pp.entry::CableEntry).params, pp.par, dt, P))
        elseif pp.gm === nothing
            e = pp.entry::BuiltinEntry
            if e.kind === :lif
                push!(pops, make_lif_pop(pp.spec.id, i, n, e.params, pp.par, pp.v0, dt, P))
            else
                push!(pops, make_poisson_pop(pp.spec.id, i, n, e.params, pp.par, spec.seed, dt, P))
            end
        else
            pop = make_gen_pop(pp.spec.id, i, n, pp.gm::GenModule, pp.par, P)
            Base.invokelatest(gen_init!, pop)
            push!(pops, pop)
        end
    end
    hist_pops = Int[]
    for (i, dm) in enumerate(hist_dmax)
        dm > 0 || continue
        n = pplans[i].spec.size
        D = dm + 1
        pops[i].hist = SpikeHist(D, zeros(Int32, n, D), zeros(Int32, D), fill(Int64(-1), D))
        push!(hist_pops, i)
    end

    # allocation: projections
    projs = AbstractProj[]
    bprojs = BuiltinProj[]
    sprojs = BuiltinProj[]
    for (qi, qp) in enumerate(qplans)
        qs = qp.spec
        pre_pop = pops[qp.pre]
        post_pop = pops[qp.post]
        n_pre = pre_pop.n
        n_post = post_pop.n
        key = stream_key(spec.seed, "proj:" * qs.id)
        row_ptr, targets = build_connectivity(qs.conn, key, n_pre, n_post, qp.pre == qp.post, qs.id)
        S = length(targets)
        est += S * (qp.gm === nothing ? 12 : 4) + (P + 1) * n_pre * 8
        is_plast_plan(qp) && (est += S * (length((qp.gm::GenModule).state_names) + length((qp.gm::GenModule).in_names) + 3) * 8)
        est > max_bytes && _bf("network too large: $est bytes")
        part_ptr = build_part_ptr(row_ptr, targets, n_pre, post_pop.lo, P)
        if qp.gm === nothing
            e = qp.entry::BuiltinEntry
            stdp = e.kind === :exp_cond_stdp
            if stdp
                sources, col_ptr, col_syn = build_csc(row_ptr, targets, n_pre, n_post)
            else
                sources, col_ptr, col_syn = Int32[], Int64[], Int64[]
            end
            q = BuiltinProj(qs.id, qi, qp.pre, qp.post, n_pre, n_post, stdp, e.params, copy(qp.par), 0.0,
                Ref(0.0), 0.0, 0.0, row_ptr, targets, fill(qs.weight, S), part_ptr, qp.d, qp.d + 1,
                zeros(n_post, qp.d + 1), zeros(n_post), pre_pop.spikes, copy(post_pop.lo), copy(post_pop.hi),
                sources, col_ptr, col_syn, stdp ? zeros(n_pre) : Float64[], stdp ? zeros(n_post) : Float64[],
                stdp ? post_pop.spikes : SpikeList(Int32[], 0))
            derive!(q, dt)
            push!((post_pop::LifPop).inc, BuiltinProjRef(q.g, q.e_rev))
            push!(projs, q)
            push!(bprojs, q)
            stdp && push!(sprojs, q)
        elseif is_plast_plan(qp)
            push!(projs, build_plast_proj!(qp, qi, pops, pplans, P, row_ptr, targets, part_ptr))
        else
            h = pre_pop.hist::SpikeHist
            q = make_gen_proj(qs.id, qi, qp.pre, qp.post, n_pre, n_post, qp.gm::GenModule, qp.par, P, row_ptr,
                targets, part_ptr, qp.d, h, copy(post_pop.lo), copy(post_pop.hi))
            Base.invokelatest(gen_proj_init!, q)
            add_input!(post_pop, qp.xcol, q.G, q.out_col)
            push!(projs, q)
        end
    end

    synapses = sum(length(q.targets) for q in projs; init = 0)
    bytes = 0
    for pop in pops
        bytes += _pop_bytes(pop)
    end
    for q in projs
        bytes += _proj_bytes(q)
    end
    sim = Sim(spec = spec, dt = dt, seed = spec.seed, P = P, threaded = thr, pops = pops, projs = projs,
        builtin_projs = bprojs, stdp_projs = sprojs, hist_pops = hist_pops, pop_by_id = pop_by_id,
        proj_by_id = proj_by_id, ctxs = ChunkCtx[ChunkCtx(k, P, dt) for k in 1:P], n = 0, horizon = 0,
        log = ParamChange[], log_cursor = 1, auto = Snapshot[], pinned = Snapshot[], ckpt_interval = 1000,
        max_auto = 64, probes = ProbeSpec[], neurons = neurons, synapses = synapses, bytes = bytes,
        ctr_neuron_steps = 0, ctr_syn_events = 0)
    sim.backend = choose_backend(sim, backend)
    snap0 = take_snapshot(sim)
    push!(sim.auto, snap0)
    sim.max_auto = clamp(div(2^31, max(1, snapshot_nbytes(snap0))), 2, 64)
    return sim
end

_pop_bytes(p::LifPop) = sizeof(p.v) + sizeof(p.refr) + sizeof(p.i_syn) + sizeof(p.spikes.idx) + sum(sizeof, p.cspk; init = 0)
_pop_bytes(p::PoissonPop) = sizeof(p.spikes.idx) + sum(sizeof, p.cspk; init = 0)
_pop_bytes(p::CablePop) = sizeof(p.spikes.idx) + sizeof(p.X) + 10 * sizeof(p.d) + sum(sizeof, cable_arrays(p.st))
function _pop_bytes(p::GenPop)
    b = sizeof(p.spikes.idx)
    for k in eachindex(p.S)
        b += sizeof(p.S[k]) + sizeof(p.R[k]) + sizeof(p.X[k]) + sizeof(p.SPK[k])
    end
    return b
end
function _proj_bytes(q::BuiltinProj)
    return sizeof(q.row_ptr) + sizeof(q.targets) + sizeof(q.w) + sizeof(q.part_ptr) + sizeof(q.ring) +
           sizeof(q.g) + sizeof(q.sources) + sizeof(q.col_ptr) + sizeof(q.col_syn) + sizeof(q.x_pre) + sizeof(q.y_post)
end
function _proj_bytes(q::GenProj)
    b = sizeof(q.row_ptr) + sizeof(q.targets) + sizeof(q.part_ptr)
    for k in eachindex(q.G)
        b += sizeof(q.G[k]) + sizeof(q.R[k])
    end
    return b
end
