# Derived constants, SetParam validation/apply, parameter log (plan 8.2, 10.3, 13.2).

# ---------------------------------------------------------------- semantics and derived constants

# Returns a message if the BNSS 3.5 semantic rules are violated, else nothing.
function builtin_semantics(kind::Symbol, par::Vector{Float64})::Union{Nothing,String}
    if kind === :lif
        par[1] > 0.0 || return "tau_m must be > 0"
        par[2] > 0.0 || return "c_m must be > 0"
        par[6] >= 0.0 || return "t_ref must be >= 0"
        par[4] < par[5] || return "v_reset must be < v_th"
    elseif kind === :poisson
        par[1] >= 0.0 || return "rate must be >= 0"
    elseif kind === :exp_cond
        par[1] > 0.0 || return "tau_syn must be > 0"
    elseif kind === :exp_cond_stdp
        par[1] > 0.0 || return "tau_syn must be > 0"
        par[3] > 0.0 || return "tau_plus must be > 0"
        par[4] > 0.0 || return "tau_minus must be > 0"
        par[5] >= 0.0 || return "a_plus must be >= 0"
        par[6] >= 0.0 || return "a_minus must be >= 0"
        par[7] >= 0.0 || return "w_min must be >= 0"
        par[7] <= par[8] || return "w_min must be <= w_max"
    end
    return nothing
end

# Throws ExpDomainError / ArgumentError when the derived constants would be invalid.
function check_derived(kind::Symbol, par::Vector{Float64}, dt::Float64)
    if kind === :lif
        bn_exp(-(dt / par[1]))
        x = par[6] / dt
        (isfinite(x) && x < 4.0e9) || throw(ArgumentError("t_ref/dt too large"))
    elseif kind === :poisson
        bn_exp(-(par[1] * dt))
    elseif kind === :exp_cond
        bn_exp(-(dt / par[1]))
    elseif kind === :exp_cond_stdp
        bn_exp(-(dt / par[1]))
        bn_exp(-(dt / par[3]))
        bn_exp(-(dt / par[4]))
    end
    return nothing
end

function derive!(p::LifPop, dt::Float64)
    par = p.par
    p.p_m = bn_exp(-(dt / par[1]))
    p.rm = par[1] / par[2]
    p.n_ref = UInt32(round_ties_away(par[6] / dt))
    return nothing
end
function derive!(p::PoissonPop, dt::Float64)
    p.p_spike = 1.0 - bn_exp(-(p.par[1] * dt))
    return nothing
end
function derive!(q::BuiltinProj, dt::Float64)
    par = q.par
    q.p_syn = bn_exp(-(dt / par[1]))
    q.e_rev[] = par[2]
    if q.stdp
        q.p_plus = bn_exp(-(dt / par[3]))
        q.p_minus = bn_exp(-(dt / par[4]))
    end
    return nothing
end

# ---------------------------------------------------------------- param lookup

function _param_infos(owner)::Vector{ParamInfo}
    owner isa LifPop && return owner.info
    owner isa PoissonPop && return owner.info
    owner isa CablePop && return owner.info
    owner isa BuiltinProj && return owner.info
    return (owner.gm::GenModule).live
end

function _owner_kind(owner)::Symbol
    owner isa LifPop && return :lif
    owner isa PoissonPop && return :poisson
    owner isa CablePop && return :cable
    if owner isa BuiltinProj
        return owner.stdp ? :exp_cond_stdp : :exp_cond
    end
    return :gen
end

function _owner_values(owner)::Vector{Float64}
    owner isa LifPop && return owner.par
    owner isa PoissonPop && return owner.par
    owner isa CablePop && return owner.par
    owner isa BuiltinProj && return owner.par
    return owner.p
end

# Returns (kind::UInt8, owner index, param index, owner object).
function resolve_param(sim::Sim, target::String, name::String)
    kind = 0x01
    oi = get(sim.pop_by_id, target, 0)
    owner = nothing
    if oi != 0
        owner = sim.pops[oi]
    else
        oi = get(sim.proj_by_id, target, 0)
        oi == 0 && throw(ProtoError("unknown_pop", "no population or projection with id \"$target\""))
        owner = sim.projs[oi]
        kind = 0x02
    end
    infos = _param_infos(owner)
    pidx = findfirst(pi -> pi.name == name, infos)
    if pidx === nothing
        if (owner isa GenPop || owner isa GenProj || owner isa PlastProj) && name in (owner.gm::GenModule).baked_names
            throw(ProtoError("param_not_live", "param \"$name\" of \"$target\" is recompile-only"))
        end
        throw(ProtoError("unknown_param", "\"$target\" has no param \"$name\""))
    end
    return kind, oi, pidx, owner
end

function param(sim::Sim, target::String, name::String)::Float64
    _, _, pidx, owner = resolve_param(sim, target, name)
    return _owner_values(owner)[pidx]
end

# ---------------------------------------------------------------- apply and log

function apply_change!(sim::Sim, ch::ParamChange)
    if ch.kind == 0x01
        pop = sim.pops[ch.target]
        if pop isa LifPop
            pop.par[ch.idx] = ch.value
            derive!(pop, sim.dt)
        elseif pop isa PoissonPop
            pop.par[ch.idx] = ch.value
            derive!(pop, sim.dt)
        elseif pop isa CablePop
            pop.par[ch.idx] = ch.value
            derive!(pop, sim.dt)
        else
            (pop::GenPop).p[ch.idx] = ch.value
        end
    else
        q = sim.projs[ch.target]
        if q isa BuiltinProj
            q.par[ch.idx] = ch.value
            derive!(q, sim.dt)
        else
            set_gen_proj_param!(q, ch.idx, ch.value)
        end
    end
    return nothing
end

function apply_pending_log!(sim::Sim)
    log = sim.log
    while sim.log_cursor <= length(log) && log[sim.log_cursor].step == sim.n
        apply_change!(sim, log[sim.log_cursor])
        sim.log_cursor += 1
    end
    return nothing
end

# SetParam (plan 13.2 + 10.3). Throws ProtoError with the plan's codes.
function set_param!(sim::Sim, target::String, name::String, value::Float64)
    kind, oi, pidx, owner = resolve_param(sim, target, name)
    info = _param_infos(owner)[pidx]
    info.live || throw(ProtoError("param_not_live", "param \"$name\" of \"$target\" is not live"))
    (isfinite(value) && info.min <= value <= info.max) ||
        throw(ProtoError("param_out_of_range", "value $value for \"$name\" outside [$(info.min), $(info.max)]"))
    ok = _owner_kind(owner)
    if ok === :cable
        msg = cable_live_check(owner::CablePop, pidx, value)
        msg === nothing || throw(ProtoError("bad_value", msg))
    elseif ok !== :gen
        trial = copy(_owner_values(owner))
        trial[pidx] = value
        msg = builtin_semantics(ok, trial)
        msg === nothing || throw(ProtoError("bad_value", msg))
        try
            check_derived(ok, trial, sim.dt)
        catch e
            (e isa ExpDomainError || e isa ArgumentError) || rethrow()
            throw(ProtoError("bad_value", "derived constant out of domain: " * sprint(showerror, e)))
        end
    end
    maybe_branch!(sim)
    apply_pending_log!(sim)
    ch = ParamChange(sim.n, kind, oi, pidx, value)
    apply_change!(sim, ch)
    push!(sim.log, ch)
    sim.log_cursor = length(sim.log) + 1
    return nothing
end

# GenProj and PlastProj (plasticity.jl): live params in q.p; dispatch keeps the log replay allocation-free.
set_gen_proj_param!(q::AbstractProj, i::Int, v::Float64) = (q.p[i] = v; nothing)
