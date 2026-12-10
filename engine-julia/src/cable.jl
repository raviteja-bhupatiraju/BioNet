# Native cable / compartment / branch intrinsic `bionet.cable` (docs/plans/l-cable.md, book-gap D3, CONTRACT A3).
# Julia-only, CPU-only. Book: Maida, Brain Simulation, ch. 5 (theta-method cable) and ch. 6 (compartments, Hines).

const CABLE_IDS = ("bionet.cable", "bionet.cable_passive", "bionet.cable_hh")
const CABLE_MAX_SEG = 32
const CABLE_MAX_INJ = 4
const CABLE_MAX_COMP = 4096
const CABLE_IN_PORTS = (("i_syn", :Current), ("g_e", :Conductance), ("g_i", :Conductance))
const CABLE_STATES = ["v", "m", "h", "n"]

# ---------------------------------------------------------------- parameter table
# (name, default, min, max, live, integer)

const _CABLE_GLOBAL = (
    ("nseg", 1.0, 1.0, 32.0, false, true),
    ("heat_mode", 0.0, 0.0, 1.0, false, true),
    ("scheme", 0.0, 0.0, 1.0, false, true),
    ("active", 0.0, 0.0, 1.0, true, true),
    ("theta", 0.5, 0.0, 1.0, true, false),
    ("rL", 100.0, 0.1, 1.0e6, true, false),
    ("cm", 1.0, 1.0e-6, 1.0e3, true, false),
    ("gL", 0.3, 0.0, 1.0e4, true, false),
    ("gna", 120.0, 0.0, 1.0e5, true, false),
    ("gk", 36.0, 0.0, 1.0e5, true, false),
    ("e_na", 50.0, -200.0, 200.0, true, false),
    ("e_k", -77.0, -200.0, 200.0, true, false),
    ("e_l", -54.387, -200.0, 200.0, true, false),
    ("e_e", 0.0, -200.0, 200.0, true, false),
    ("e_i", -80.0, -200.0, 200.0, true, false),
    ("v_init", -65.0, -1000.0, 1000.0, false, false),
    ("v_rest", -65.0, -200.0, 200.0, true, false),
    ("phi", 1.0, 1.0e-3, 1.0e3, true, false),
    ("spike_thresh", 0.0, -200.0, 200.0, true, false),
    ("spike_comp", -1.0, -1.0, 4095.0, true, true),
    ("input_comp", -1.0, -1.0, 4095.0, true, true),
)
const _CABLE_SEG = (
    ("parent", 0.0, 0.0, 32.0, false, true),
    ("attach", 1.0, 0.0, 1.0, false, true),
    ("rev", 0.0, 0.0, 1.0, false, true),
    ("ncomp", 1.0, 1.0, 4096.0, false, true),
    ("bc0", 0.0, 0.0, 3.0, false, true),
    ("bc1", 0.0, 0.0, 3.0, false, true),
    ("len_um", 100.0, 1.0e-6, 1.0e7, true, false),
    ("radius_um", 1.0, 1.0e-3, 1.0e4, true, false),
    ("cm_scale", 1.0, 1.0e-6, 1.0e4, true, false),
    ("gna_scale", 1.0, 0.0, 1.0e4, true, false),
    ("gk_scale", 1.0, 0.0, 1.0e4, true, false),
    ("gl_scale", 1.0, 0.0, 1.0e4, true, false),
    ("vb0", 0.0, -1000.0, 1000.0, true, false),
    ("vb1", 0.0, -1000.0, 1000.0, true, false),
    ("vi0", 0.0, -1000.0, 1000.0, false, false),
    ("vi1", 0.0, -1000.0, 1000.0, false, false),
    ("iline", 0.0, -1.0e6, 1.0e6, true, false),
)
const _CABLE_INJ = (
    ("comp", -1.0, -1.0, 4095.0, true, true),
    ("kind", 0.0, 0.0, 3.0, true, true),
    ("amp", 0.0, -1.0e7, 1.0e7, true, false),
    ("t0", 0.0, 0.0, 1.0e9, true, false),
    ("tau", 1.0, 1.0e-6, 1.0e9, true, false),
)

_spec_index(spec) = NamedTuple{Tuple(Symbol(s[1]) for s in spec)}(Tuple(1:length(spec)))
const CG = _spec_index(_CABLE_GLOBAL)   # global param index
const CS = _spec_index(_CABLE_SEG)      # segment field offset
const CI = _spec_index(_CABLE_INJ)      # injection field offset
const NCG = length(_CABLE_GLOBAL)
const NCS = length(_CABLE_SEG)
const NCI = length(_CABLE_INJ)

@inline sidx(K::Int, f::Int) = NCG + (K - 1) * NCS + f
@inline iidx(J::Int, f::Int) = NCG + CABLE_MAX_SEG * NCS + (J - 1) * NCI + f

function _cable_table()
    rows = Tuple{String,Float64,Float64,Float64,Bool,Bool}[]
    append!(rows, _CABLE_GLOBAL)
    for K in 1:CABLE_MAX_SEG, s in _CABLE_SEG
        push!(rows, ("seg$(K)_" * s[1], s[2], s[3], s[4], s[5], s[6]))
    end
    for J in 1:CABLE_MAX_INJ, s in _CABLE_INJ
        push!(rows, ("inj$(J)_" * s[1], s[2], s[3], s[4], s[5], s[6]))
    end
    return ParamInfo[ParamInfo(r[1], r[2], r[3], r[4], r[5]) for r in rows], Bool[r[6] for r in rows]
end
const CABLE_INFOS, CABLE_INT = _cable_table()
const CABLE_COMP_PARAMS = (CG.spike_comp, CG.input_comp, ntuple(J -> iidx(J, CI.comp), CABLE_MAX_INJ)...)

function cable_infos(id::String)::Vector{ParamInfo}
    infos = copy(CABLE_INFOS)
    id == "bionet.cable_hh" && (infos[CG.active] = ParamInfo("active", 1.0, 0.0, 1.0, true))
    id == "bionet.cable_passive" && (infos[CG.active] = ParamInfo("active", 0.0, 0.0, 0.0, true))
    return infos
end

struct CableEntry <: ComponentEntry
    id::String
    params::Vector{ParamInfo}
    hash::String
end
default_cable_entry(id::String) = CableEntry(id, cable_infos(id), fnv16("builtin:" * id))

# LoadComponent of a cable id: declared params override default/min/max inside the engine range; undeclared keep theirs.
function load_cable(cmd::LoadComponentCmd)::CableEntry
    cmd.kind === :Neuron || _irbad("wrong kind: expected Neuron, got $(cmd.kind)")
    base = cable_infos(cmd.id)
    infos = copy(base)
    params = get(cmd.tree, "params", Any[])
    params isa Vector{Any} || _irbad("malformed params")
    num(x) = x isa Union{Float64,Int64,UInt64}
    for p in params
        (p isa Dict{String,Any} && get(p, "name", nothing) isa String) || _irbad("malformed param declaration")
        nm = p["name"]::String
        k = findfirst(pi -> pi.name == nm, base)
        if k === nothing
            println(stderr, "ignored param ", nm, " of ", cmd.id)
            continue
        end
        b = base[k]
        def = get(p, "default", b.default)
        mn = get(p, "min", nothing)
        mx = get(p, "max", nothing)
        (num(def) && (mn === nothing || num(mn)) && (mx === nothing || num(mx))) || _irbad("param $nm: bad numbers")
        lo = mn === nothing ? b.min : max(b.min, Float64(mn))
        hi = mx === nothing ? b.max : min(b.max, Float64(mx))
        d = Float64(def)
        (lo <= d <= hi && (!CABLE_INT[k] || isinteger(d))) || _irbad("param $nm: default out of range")
        live = get(p, "live", true)
        live isa Bool || _irbad("param $nm: bad live flag")
        infos[k] = ParamInfo(nm, d, lo, hi, b.live && live)
    end
    return CableEntry(cmd.id, infos, fnv16(cmd.ir_json))
end

# Defaults, then overrides with range checks (the builtin rules). Returns (values, error message or nothing).
function resolve_cable_params(e::CableEntry, overrides::Vector{Tuple{String,Float64}})
    par = Float64[pi.default for pi in e.params]
    seen = Set{String}()
    for (name, val) in overrides
        name in seen && return par, "duplicate param $name"
        push!(seen, name)
        k = findfirst(pi -> pi.name == name, e.params)
        k === nothing && return par, "unknown param $name"
        pi = e.params[k]
        (isfinite(val) && pi.min <= val <= pi.max) || return par, "param out of range: $name = $val"
        par[k] = val
    end
    return par, nothing
end

# ---------------------------------------------------------------- topology (build time, pure)

struct CableEnd
    q::Int32        # solver index of the end compartment
    kind::Int8      # 1 Dirichlet, 2 sealed_ghost, 3 ap_drive (0 never stored)
    vb::Int         # param index of the end's vb
    link::Int32     # solver index of the child of the link to the single neighbour (0 for Dirichlet)
    up::Bool        # the end compartment is that child (its row entry is au), else the parent (entry ad)
end

struct CableTopo
    perm::Vector{Int32}     # solver q -> population index
    ipos::Vector{Int32}     # population index -> solver q
    par::Vector{Int32}      # solver q -> solver parent (0 = root); par[q] > q (Hines order)
    seg::Vector{Int32}      # solver q -> segment
    frac::Vector{Float64}   # population index -> position in its segment, 0 proximal .. 1 distal
    ends::Vector{CableEnd}
end

function cable_scalar_check(par::Vector{Float64}, n::Int)::Union{Nothing,String}
    for i in eachindex(par)
        (CABLE_INT[i] && !isinteger(par[i])) && return "param $(CABLE_INFOS[i].name) must be an integer"
    end
    n <= CABLE_MAX_COMP || return "at most $CABLE_MAX_COMP compartments"
    for i in CABLE_COMP_PARAMS
        par[i] < n || return "param $(CABLE_INFOS[i].name) = $(Int(par[i])) is not a compartment (size $n)"
    end
    (par[CG.heat_mode] == 1.0 && par[CG.active] == 1.0) && return "heat_mode requires active = 0"
    return nothing
end

# Post-order DFS from each root: children get lower numbers than parents (book §6.6).
function hines_order(adj::Vector{Vector{Int}}, roots::Vector{Int})
    n = length(adj)
    up = zeros(Int, n)
    next = ones(Int, n)
    seen = falses(n)
    order = Int[]
    for r0 in roots
        stack = [r0]
        seen[r0] = true
        while !isempty(stack)
            x = stack[end]
            if next[x] <= length(adj[x])
                y = adj[x][next[x]]
                next[x] += 1
                if !seen[y]
                    seen[y] = true
                    up[y] = x
                    push!(stack, y)
                end
            else
                pop!(stack)
                push!(order, x)
            end
        end
    end
    ipos = zeros(Int32, n)
    for (q, j) in enumerate(order)
        ipos[j] = q
    end
    par = Int32[up[j] == 0 ? 0 : ipos[up[j]] for j in order]
    return Int32.(order), ipos, par
end

function cable_topology(par::Vector{Float64}, n::Int)::Union{CableTopo,String}
    msg = cable_scalar_check(par, n)
    msg === nothing || return msg
    nseg = Int(par[CG.nseg])
    sp(K, f) = Int(par[sidx(K, f)])
    ncomp = [sp(K, CS.ncomp) for K in 1:nseg]
    parent = [sp(K, CS.parent) for K in 1:nseg]
    sum(ncomp) == n || return "population size $n does not equal the total compartment count $(sum(ncomp))"
    for K in 1:nseg
        parent[K] <= nseg || return "seg$(K)_parent = $(parent[K]) exceeds nseg = $nseg"
        parent[K] == K && return "seg$(K)_parent refers to itself"
        P, steps = parent[K], 0
        while P != 0
            steps += 1
            steps > nseg && return "segment parents form a cycle (seg$K)"
            P = parent[P]
        end
    end
    base = cumsum([0; ncomp[1:(end - 1)]])
    cidx(K, c) = base[K] + (sp(K, CS.rev) == 1 ? ncomp[K] - c + 1 : c)
    adj = [Int[] for _ in 1:n]
    link!(a, b) = (push!(adj[a], b); push!(adj[b], a))
    connected = falses(nseg, 2)
    for K in 1:nseg
        for c in 1:(ncomp[K] - 1)
            link!(cidx(K, c), cidx(K, c + 1))
        end
        P = parent[K]
        P == 0 && continue
        side = sp(K, CS.attach)
        link!(cidx(K, 1), cidx(P, side == 0 ? 1 : ncomp[P]))
        connected[K, 1] = true
        connected[P, side + 1] = true
    end
    foreach(sort!, adj)
    perm, ipos, hpar = hines_order(adj, [cidx(K, 1) for K in 1:nseg if parent[K] == 0])
    segj = zeros(Int32, n)
    frac = zeros(n)
    for K in 1:nseg, c in 1:ncomp[K]
        segj[cidx(K, c)] = K
        frac[cidx(K, c)] = ncomp[K] == 1 ? 0.0 : (c - 1) / (ncomp[K] - 1)
    end
    ends = CableEnd[]
    dirichlet = Dict{Int,Float64}()
    for K in 1:nseg, side in 0:1
        kind = sp(K, side == 0 ? CS.bc0 : CS.bc1)
        kind == 0 && continue
        who = "seg$(K)_bc$(side)"
        connected[K, side + 1] && return "$who: a connected segment end cannot have a boundary condition"
        j = cidx(K, side == 0 ? 1 : ncomp[K])
        vbi = sidx(K, side == 0 ? CS.vb0 : CS.vb1)
        q = ipos[j]
        if kind == 1
            get(dirichlet, j, par[vbi]) == par[vbi] || return "$who: two Dirichlet ends of compartment $(j - 1) differ"
            dirichlet[j] = par[vbi]
            push!(ends, CableEnd(q, Int8(1), vbi, Int32(0), false))
        else
            length(adj[j]) == 1 || return "$who = $kind needs an end compartment with exactly one neighbour"
            qn = ipos[adj[j][1]]
            up = hpar[q] == qn
            push!(ends, CableEnd(q, Int8(kind), vbi, up ? q : qn, up))
        end
    end
    return CableTopo(perm, ipos, hpar, Int32[segj[j] for j in perm], frac, ends)
end

# ---------------------------------------------------------------- population

# Derived constants, solver order (recomputed by derive! on every parameter change).
struct CableCoef
    len::Vector{Float64}     # compartment length (cm; dimensionless in heat mode)
    rad::Vector{Float64}     # radius (cm)
    phi::Vector{Float64}     # dt / cm
    pa::Vector{Float64}      # 1e-6 / area: pA -> uA/cm2, nS -> mS/cm2
    xs::Vector{Float64}      # pa masked by input_comp (In-port inputs)
    cs::Vector{Float64}      # phi * sum of coupling densities of the row (with BC terms)
    au::Vector{Float64}      # phi_q g_{q,par q}: row q, column par q
    ad::Vector{Float64}      # phi_p g_{p,q}: row par q, column q
    u::Vector{Float64}       # A[q, par q]
    l::Vector{Float64}       # A[par q, q]
    fu::Vector{Float64}      # D[q, par q]
    fd::Vector{Float64}      # D[par q, q]
    gna::Vector{Float64}
    gk::Vector{Float64}
    gl::Vector{Float64}
    vbias::Vector{Float64}   # constant rhs term (mV): uniform segment injection and ap_drive potential
    clamped::Vector{Bool}
    clamp_q::Vector{Int32}
    clamp_v::Vector{Float64}
    inj_q::Vector{Int32}
    inj_s::Vector{Float64}   # phi * pa of the injection compartment (mV per pA)
end
function CableCoef(n::Int, nclamp::Int)
    z() = zeros(n)
    return CableCoef(z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), z(), fill(false, n),
        zeros(Int32, nclamp), zeros(nclamp), zeros(Int32, CABLE_MAX_INJ), zeros(CABLE_MAX_INJ))
end

# Dynamic state, population order. s* are the book-scheme conductance sums (scheme 1; zero otherwise).
struct CableState
    v::Vector{Float64}
    m::Vector{Float64}
    h::Vector{Float64}
    n::Vector{Float64}
    s1p::Vector{Float64}
    s2p::Vector{Float64}
    s1c::Vector{Float64}
    s2c::Vector{Float64}
end
CableState(n::Int) = CableState(zeros(n), zeros(n), zeros(n), zeros(n), zeros(n), zeros(n), zeros(n), zeros(n))
cable_arrays(s::CableState) = (s.v, s.m, s.h, s.n, s.s1p, s.s2p, s.s1c, s.s2c)

mutable struct CablePop <: AbstractPop
    id::String
    index::Int
    n::Int
    info::Vector{ParamInfo}
    par::Vector{Float64}
    topo::CableTopo
    co::CableCoef
    st::CableState
    d::Vector{Float64}       # work: diagonal, solver order
    r::Vector{Float64}       # work: rhs, then solution, solver order
    X::Matrix{Float64}       # In-port inputs (n x 3: i_syn, g_e, g_i), population order
    in_src::Vector{Tuple{Int,Vector{Matrix{Float64}},Int}}
    lo::Vector{Int}
    hi::Vector{Int}
    cspk::Vector{Vector{Int32}}
    ccnt::Vector{Int}
    spikes::SpikeList
    hist::Union{Nothing,SpikeHist}
end

function make_cable_pop(id::String, index::Int, n::Int, info::Vector{ParamInfo}, par::Vector{Float64},
                        dt::Float64, P::Int)
    topo = cable_topology(par, n)::CableTopo
    nclamp = count(e -> e.kind == 1, topo.ends)
    lo = [k == 1 ? 1 : n + 1 for k in 1:P]   # one serial solve: every compartment lives in chunk 1
    hi = fill(n, P)
    pop = CablePop(id, index, n, info, copy(par), topo, CableCoef(n, nclamp), CableState(n), zeros(n), zeros(n),
        zeros(n, length(CABLE_IN_PORTS)), Tuple{Int,Vector{Matrix{Float64}},Int}[], lo, hi,
        [Vector{Int32}(undef, k == 1 ? n : 0) for k in 1:P], zeros(Int, P), SpikeList(Vector{Int32}(undef, n), 0),
        nothing)
    derive!(pop, dt)
    cable_init!(pop)
    return pop
end

cable_in_col(name::String, type::Symbol) = something(findfirst(==((name, type)), CABLE_IN_PORTS), 0)

# Coupling density between compartments of different radius and length (book 6.11), S/cm2 -> mS/cm2.
@inline g_axial(aq, Lq, ap, Lp, rL) = 1.0e3 * aq * ap * ap / (rL * Lq * (ap * ap * Lq + aq * aq * Lp))

function derive!(c::CablePop, dt::Float64)
    par = c.par
    t = c.topo
    co = c.co
    heat = par[CG.heat_mode] == 1.0
    θ = par[CG.theta]
    rL = par[CG.rL]
    ic = Int(par[CG.input_comp])
    @inbounds for q in 1:c.n
        K = Int(t.seg[q])
        j = Int(t.perm[q])
        lu = par[sidx(K, CS.len_um)] / par[sidx(K, CS.ncomp)]
        co.cs[q] = 0.0
        if heat
            co.len[q] = lu; co.rad[q] = 0.0; co.phi[q] = dt; co.pa[q] = 0.0; co.xs[q] = 0.0
            co.gna[q] = 0.0; co.gk[q] = 0.0; co.gl[q] = 0.0; co.vbias[q] = 0.0
        else
            L = lu * 1.0e-4
            a = par[sidx(K, CS.radius_um)] * 1.0e-4
            pa = 1.0e-6 / (2.0 * pi * a * L)
            phi = dt / (par[CG.cm] * par[sidx(K, CS.cm_scale)])
            co.len[q] = L; co.rad[q] = a; co.phi[q] = phi; co.pa[q] = pa
            co.xs[q] = (ic < 0 || j == ic + 1) ? pa : 0.0
            co.gna[q] = par[CG.gna] * par[sidx(K, CS.gna_scale)]
            co.gk[q] = par[CG.gk] * par[sidx(K, CS.gk_scale)]
            co.gl[q] = par[CG.gL] * par[sidx(K, CS.gl_scale)]
            co.vbias[q] = phi * pa * par[sidx(K, CS.iline)] * lu
        end
    end
    @inbounds for q in 1:c.n
        p = Int(t.par[q])
        if p == 0
            co.au[q] = 0.0; co.ad[q] = 0.0
            continue
        end
        Lq, Lp = co.len[q], co.len[p]
        gqp, gpq = heat ? (2.0 / (Lq * (Lq + Lp)), 2.0 / (Lp * (Lp + Lq))) :
                   (g_axial(co.rad[q], Lq, co.rad[p], Lp, rL), g_axial(co.rad[p], Lp, co.rad[q], Lq, rL))
        co.au[q] = co.phi[q] * gqp
        co.ad[q] = co.phi[p] * gpq
        co.cs[q] += co.au[q]
        co.cs[p] += co.ad[q]
    end
    fill!(co.clamped, false)
    m = 0
    @inbounds for e in t.ends
        q = Int(e.q)
        vb = par[e.vb]
        if e.kind == 1
            m += 1
            co.clamp_q[m] = e.q; co.clamp_v[m] = vb; co.clamped[q] = true
            continue
        end
        lk = Int(e.link)
        g = e.up ? co.au[lk] : co.ad[lk]
        w = e.kind == 2 ? 2.0 * g : 0.0          # ghost point doubles the entry; ap_drive cuts it ...
        e.up ? (co.au[lk] = w) : (co.ad[lk] = w)
        e.kind == 2 ? (co.cs[q] += g) : (co.vbias[q] += g * vb)   # ... and links the row to a node held at vb
    end
    @inbounds for q in 1:c.n
        p = Int(t.par[q])
        uq = (p == 0 || co.clamped[q]) ? 0.0 : co.au[q]
        lq = (p == 0 || co.clamped[p]) ? 0.0 : co.ad[q]
        co.u[q] = -θ * uq; co.fu[q] = (1.0 - θ) * uq
        co.l[q] = -θ * lq; co.fd[q] = (1.0 - θ) * lq
    end
    @inbounds for J in 1:CABLE_MAX_INJ
        comp = Int(par[iidx(J, CI.comp)])
        if comp < 0 || heat
            co.inj_q[J] = 0; co.inj_s[J] = 0.0
        else
            q = Int(t.ipos[comp + 1])
            co.inj_q[J] = q; co.inj_s[J] = co.phi[q] * co.pa[q]
        end
    end
    return nothing
end

# ---------------------------------------------------------------- HH channels (book Figs. 5.23, 5.24)

@inline _xexpm1(x::Float64) = x == 0.0 ? 1.0 : x / expm1(x)

@inline function hh_rates(vp::Float64, ph::Float64)
    am = ph * _xexpm1((25.0 - vp) / 10.0)
    bm = ph * 4.0 * exp(-vp / 18.0)
    ah = ph * 0.07 * exp(-vp / 20.0)
    bh = ph / (exp((30.0 - vp) / 10.0) + 1.0)
    an = ph * 0.1 * _xexpm1((10.0 - vp) / 10.0)
    bn = ph * 0.125 * exp(-vp / 80.0)
    return am, bm, ah, bh, an, bn
end

@inline _gate(x::Float64, a::Float64, b::Float64, dt::Float64) = (s = a + b; xi = a / s; xi + (x - xi) * exp(-dt * s))

@inline function gates_step(m::Float64, h::Float64, n::Float64, vp::Float64, ph::Float64, dt::Float64)
    am, bm, ah, bh, an, bn = hh_rates(vp, ph)
    return _gate(m, am, bm, dt), _gate(h, ah, bh, dt), _gate(n, an, bn, dt)
end

@inline function gates_inf(vp::Float64)
    am, bm, ah, bh, an, bn = hh_rates(vp, 1.0)
    return am / (am + bm), ah / (ah + bh), an / (an + bn)
end

# Membrane conductance sums sigma1 (mS/cm2) and sigma2 (uA/cm2), book 6.48/6.49.
@inline function chan_sigma(gna, gk, gl, m, h, n, act::Bool, ena, ek, el)
    act || return gl, gl * el
    gn = gna * m * m * m * h
    gK = gk * n * n * n * n
    return gn + gK + gl, gn * ena + gK * ek + gl * el
end

function cable_init!(c::CablePop)
    par = c.par
    st = c.st
    t = c.topo
    for j in 1:c.n
        K = Int(t.seg[t.ipos[j]])
        vi0 = par[sidx(K, CS.vi0)]
        st.v[j] = par[CG.v_init] + vi0 + (par[sidx(K, CS.vi1)] - vi0) * t.frac[j]
    end
    for (m, q) in enumerate(c.co.clamp_q)
        st.v[t.perm[q]] = c.co.clamp_v[m]
    end
    act = par[CG.active] == 1.0
    book = par[CG.scheme] == 1.0
    for j in 1:c.n
        st.m[j], st.h[j], st.n[j] = gates_inf(st.v[j] - par[CG.v_rest])
        q = Int(t.ipos[j])
        s1, s2 = book ? chan_sigma(c.co.gna[q], c.co.gk[q], c.co.gl[q], st.m[j], st.h[j], st.n[j], act,
                                   par[CG.e_na], par[CG.e_k], par[CG.e_l]) : (0.0, 0.0)
        st.s1p[j] = s1; st.s1c[j] = s1; st.s2p[j] = s2; st.s2c[j] = s2
    end
    return nothing
end

# ---------------------------------------------------------------- the step (chunk 1 only; plan §4)

function update_chunk!(c::CablePop, ctx::ChunkCtx)
    k = ctx.k
    if k != 1
        c.ccnt[k] = 0
        return nothing
    end
    gather_inputs!(c)
    book = c.par[CG.scheme] == 1.0
    book ? assemble_book!(c) : assemble_staggered!(c, ctx.dt)
    add_injections!(c, ctx.n, ctx.dt)
    add_neighbours!(c)
    apply_clamps!(c)
    hines_solve!(c.d, c.r, c.co.u, c.co.l, c.topo.par)
    cnt, bad = scatter_voltage!(c)
    book && advance_book_gates!(c, ctx.dt)
    c.ccnt[1] = cnt
    if bad
        ctx.nonfinite = true
        ctx.bad_owner = c.index
    end
    return nothing
end

function gather_inputs!(c::CablePop)
    X = c.X
    fill!(X, 0.0)
    for (col, Gs, ocol) in c.in_src
        G = Gs[1]
        @inbounds for r in 1:size(X, 1)
            X[r, col] += G[r, ocol]
        end
    end
    return nothing
end

# Scheme 0: gates advance over dt with V^n, then sigma^n = sigma^{n+1} = sigma(gates).
function assemble_staggered!(c::CablePop, dt::Float64)
    par = c.par; co = c.co; st = c.st; X = c.X; perm = c.topo.perm; d = c.d; r = c.r
    θ = par[CG.theta]; act = par[CG.active] == 1.0
    ena = par[CG.e_na]; ek = par[CG.e_k]; el = par[CG.e_l]; ee = par[CG.e_e]; ei = par[CG.e_i]
    vr = par[CG.v_rest]; ph = par[CG.phi]
    @inbounds for q in eachindex(d)
        j = Int(perm[q])
        vj = st.v[j]
        if act
            st.m[j], st.h[j], st.n[j] = gates_step(st.m[j], st.h[j], st.n[j], vj - vr, ph, dt)
        end
        s1, s2 = chan_sigma(co.gna[q], co.gk[q], co.gl[q], st.m[j], st.h[j], st.n[j], act, ena, ek, el)
        x = co.xs[q]
        ge = x * X[j, 2]
        gi = x * X[j, 3]
        s1 += ge + gi
        s2 += ge * ee + gi * ei + x * X[j, 1]
        a = co.cs[q] + co.phi[q] * s1
        d[q] = 1.0 + θ * a
        r[q] = (1.0 - (1.0 - θ) * a) * vj + co.phi[q] * s2 + co.vbias[q]
    end
    return nothing
end

# Scheme 1 (book Fig. 5.22, bug-fixed): D uses sigma_prev, A uses sigma_cur.
function assemble_book!(c::CablePop)
    par = c.par; co = c.co; st = c.st; X = c.X; perm = c.topo.perm; d = c.d; r = c.r
    θ = par[CG.theta]; ee = par[CG.e_e]; ei = par[CG.e_i]
    @inbounds for q in eachindex(d)
        j = Int(perm[q])
        x = co.xs[q]
        ge = x * X[j, 2]
        gi = x * X[j, 3]
        sx = ge * ee + gi * ei + x * X[j, 1]
        ph = co.phi[q]
        d[q] = 1.0 + θ * (co.cs[q] + ph * (st.s1c[j] + ge + gi))
        r[q] = (1.0 - (1.0 - θ) * (co.cs[q] + ph * (st.s1p[j] + ge + gi))) * st.v[j] +
               ph * ((1.0 - θ) * st.s2p[j] + θ * st.s2c[j] + sx) + co.vbias[q]
    end
    return nothing
end

function advance_book_gates!(c::CablePop, dt::Float64)
    par = c.par; co = c.co; st = c.st; ipos = c.topo.ipos
    act = par[CG.active] == 1.0
    ena = par[CG.e_na]; ek = par[CG.e_k]; el = par[CG.e_l]; vr = par[CG.v_rest]; ph = par[CG.phi]
    @inbounds for j in 1:c.n
        if act
            st.m[j], st.h[j], st.n[j] = gates_step(st.m[j], st.h[j], st.n[j], st.v[j] - vr, ph, dt)
        end
        q = Int(ipos[j])
        st.s1p[j] = st.s1c[j]
        st.s2p[j] = st.s2c[j]
        st.s1c[j], st.s2c[j] = chan_sigma(co.gna[q], co.gk[q], co.gl[q], st.m[j], st.h[j], st.n[j], act, ena, ek, el)
    end
    return nothing
end

# Injection waveform at time s after t0 (const, alpha with peak 1 at s = tau, step, pulse of length tau).
@inline function inj_wave(kind::Float64, s::Float64, τ::Float64)
    kind == 0.0 && return 1.0
    s < 0.0 && return 0.0
    kind == 1.0 && return (s / τ) * exp(1.0 - s / τ)
    kind == 2.0 && return 1.0
    return s < τ ? 1.0 : 0.0
end

function add_injections!(c::CablePop, n::Int64, dt::Float64)
    par = c.par; co = c.co
    θ = par[CG.theta]
    t0 = Float64(n) * dt
    t1 = Float64(n + 1) * dt
    @inbounds for J in 1:CABLE_MAX_INJ
        q = Int(co.inj_q[J])
        q == 0 && continue
        kind = par[iidx(J, CI.kind)]
        s0 = par[iidx(J, CI.t0)]
        τ = par[iidx(J, CI.tau)]
        w = (1.0 - θ) * inj_wave(kind, t0 - s0, τ) + θ * inj_wave(kind, t1 - s0, τ)
        c.r[q] += co.inj_s[J] * par[iidx(J, CI.amp)] * w
    end
    return nothing
end

function add_neighbours!(c::CablePop)
    co = c.co; v = c.st.v; perm = c.topo.perm; hpar = c.topo.par; r = c.r
    @inbounds for q in eachindex(r)
        p = Int(hpar[q])
        p == 0 && continue
        r[q] += co.fu[q] * v[perm[p]]
        r[p] += co.fd[q] * v[perm[q]]
    end
    return nothing
end

function apply_clamps!(c::CablePop)
    co = c.co
    @inbounds for m in eachindex(co.clamp_q)
        q = Int(co.clamp_q[m])
        c.d[q] = 1.0
        c.r[q] = co.clamp_v[m]
    end
    return nothing
end

# Hines elimination (book Fig. 6.17, O(n) storage): row q has diagonal d[q], upper u[q] = A[q,par q] and the
# parent row holds l[q] = A[par q,q]. Children precede parents. The solution overwrites r.
function hines_solve!(d::Vector{Float64}, r::Vector{Float64}, u::Vector{Float64}, l::Vector{Float64}, hpar::Vector{Int32})
    n = length(d)
    @inbounds for q in 1:n
        p = Int(hpar[q])
        p == 0 && continue
        f = l[q] / d[q]
        d[p] -= f * u[q]
        r[p] -= f * r[q]
    end
    @inbounds for q in n:-1:1
        p = Int(hpar[q])
        r[q] = p == 0 ? r[q] / d[q] : (r[q] - u[q] * r[p]) / d[q]
    end
    return nothing
end

function scatter_voltage!(c::CablePop)
    v = c.st.v; r = c.r; ipos = c.topo.ipos; cs = c.cspk[1]
    thr = c.par[CG.spike_thresh]
    sc = Int(c.par[CG.spike_comp])
    cnt = 0
    bad = false
    @inbounds for j in 1:c.n
        vn = r[ipos[j]]
        if v[j] < thr && vn >= thr && (sc < 0 || j == sc + 1)
            cnt += 1
            cs[cnt] = Int32(j)
        end
        v[j] = vn
        isfinite(vn) || (bad = true)
    end
    return cnt, bad
end

# ---------------------------------------------------------------- SetParam checks, inputs, bytes

function cable_live_check(c::CablePop, k::Int, value::Float64)::Union{Nothing,String}
    (CABLE_INT[k] && !isinteger(value)) && return "param $(CABLE_INFOS[k].name) must be an integer"
    (k in CABLE_COMP_PARAMS && value >= c.n) && return "$(Int(value)) is not a compartment (size $(c.n))"
    (k == CG.active && value == 1.0 && c.par[CG.heat_mode] == 1.0) && return "heat_mode requires active = 0"
    return nothing
end

add_input!(c::CablePop, col::Int, G::Vector{Matrix{Float64}}, ocol::Int) = (push!(c.in_src, (col, G, ocol)); nothing)

cable_state(c::CablePop, s::String) = s == "v" ? c.st.v : s == "m" ? c.st.m : s == "h" ? c.st.h : c.st.n
