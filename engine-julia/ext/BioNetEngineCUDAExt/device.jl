# Device state (docs/plans/gpu.md §4). One G* entry per sim population, in spec order.

const DVec{T} = CuArray{T,1,CUDA.DeviceMemory}   # concrete field types: CuVector{T} alone is a UnionAll
const DMat{T} = CuArray{T,2,CUDA.DeviceMemory}
const THREADS = 256
nblocks(n::Integer) = max(1, cld(Int(n), THREADS))
dev(x::Array) = CuArray(x)
dev1(x::Vector{T}) where {T} = isempty(x) ? CuArray(T[zero(T)]) : CuArray(x)   # never pass a 0-length buffer
exclusive_offsets(v::Vector{Int64}) = cumsum(vcat(Int64(0), v))[1:end-1]

struct GLif
    pop::Int                     # index in sim.pops
    n::Int32
    v::DVec{Float64}
    refr::DVec{UInt32}
    isyn::DVec{Float64}
    G::DMat{Float64}             # n × max(nin,1); column r = g of the r-th incoming projection (spec order)
    ring::DVec{Float64}          # incoming rings concatenated; ring r element (slot, j) at ring_off[r] + slot*n + j
    inc::Vector{Int}             # sim.projs indices of incoming projections, spec order (= LifPop.inc order)
    ring_off::Vector{Int64}      # 0-based element offsets (host copy)
    ring_off_d::DVec{Int64}
    D_d::DVec{Int64}             # D = d + 1 per incoming projection
    erev_h::Vector{Float64}      # last uploaded e_rev / p_syn per incoming projection
    psyn_h::Vector{Float64}
    erev_d::DVec{Float64}
    psyn_d::DVec{Float64}
    cnt::DVec{UInt32}            # deposit counts, all zero between steps
    woff::Int32                  # 0-based word offset of this pop's bitmap in out
    nwords::Int32
    flag::Int32                  # 1-based index of this pop's non-finite flag in out
    spikes::SpikeList            # the host LifPop.spikes (decoded into every step)
end

struct GPoisson
    pop::Int
    n::Int32
    woff::Int32
    nwords::Int32
    flag::Int32                  # unused (Poisson state is never non-finite); kept so both types share fields
    spikes::SpikeList
end

struct GProj
    proj::Int                    # index in sim.projs
    pre::Int                     # index in sim.pops (pre)
    post::Int                    # index in sim.pops (post) = index in b.pops of the post GLif
    r::Int                       # position among the post's incoming projections
    pre_woff::Int32
    pre_nwords::Int32
    row_ptr::DVec{Int64}         # host row_ptr (1-based)
    targets::DVec{Int32}         # host targets (1-based post indices); length >= 1
    T::DVec{Float64}             # T[c+1] = sum of c copies of w0, added left to right from 0.0
    d::Int64
    D::Int64
    pre_spikes::SpikeList        # host spikes of the pre pop (for event counts)
    row_ptr_h::Vector{Int64}     # host row_ptr (for event counts)
end

mutable struct GpuBackend <: AbstractBackend
    device::String
    pops::Vector{Union{GLif,GPoisson}}
    projs::Vector{GProj}
    out::DVec{UInt32}            # [bitmaps of all pops ; one flag word per pop]
    out_h::Vector{UInt32}        # pinned host mirror of out
    pidx::Vector{DVec{Int32}}    # per sim.probes entry: 1-based neuron indices
    pbuf::DVec{Float64}
    pbuf_h::Vector{Float64}
    host_stale::Bool             # true after a device step until sync_host!
end

backend_name(::GpuBackend) = "gpu"

function make_gpop(sim::Sim, k::Int, woff::Int32, nw::Int32, flag::Int32)
    p = sim.pops[k]
    p isa PoissonPop && return GPoisson(k, Int32(p.n), woff, nw, flag, p.spikes)
    p = p::LifPop
    inc = Int[qi for qi in eachindex(sim.projs) if sim.projs[qi].post == k]
    qs = BuiltinProj[sim.projs[qi]::BuiltinProj for qi in inc]
    off = exclusive_offsets(Int64[length(q.ring) for q in qs])
    Gh = isempty(qs) ? zeros(p.n, 1) : reduce(hcat, [q.g for q in qs])
    Rh = isempty(qs) ? [0.0] : reduce(vcat, [vec(q.ring) for q in qs])
    erev = Float64[q.e_rev[] for q in qs]
    psyn = Float64[q.p_syn for q in qs]
    return GLif(k, Int32(p.n), dev(p.v), dev(p.refr), dev(p.i_syn), dev(Gh), dev(Rh), inc, off, dev1(off),
        dev1(Int64[q.D for q in qs]), erev, psyn, dev1(copy(erev)), dev1(copy(psyn)), CUDA.zeros(UInt32, p.n),
        woff, nw, flag, p.spikes)
end

function count_table(q::BuiltinProj)::Vector{Float64}
    w0 = isempty(q.w) ? 0.0 : q.w[1]
    all(x -> x === w0, q.w) || error("projection $(q.id) has non-uniform weights")
    indeg = zeros(Int, q.n_post)
    for t in q.targets
        indeg[t] += 1
    end
    kmax = isempty(indeg) ? 0 : maximum(indeg)
    T = Vector{Float64}(undef, kmax + 1)
    T[1] = 0.0
    for c in 2:(kmax + 1)
        T[c] = T[c - 1] + w0          # same additions, same order as the CPU ring sum
    end
    return T
end

function make_gproj(sim::Sim, qi::Int, pops::Vector{Union{GLif,GPoisson}})::GProj
    q = sim.projs[qi]::BuiltinProj
    g = pops[q.post]::GLif
    pre = pops[q.pre]
    return GProj(qi, q.pre, q.post, findfirst(==(qi), g.inc)::Int, pre.woff, pre.nwords, dev(q.row_ptr),
        dev1(q.targets), dev(count_table(q)), Int64(q.d), Int64(q.D), pre.spikes, q.row_ptr)
end

function pinned(n::Int)::Vector{UInt32}
    h = zeros(UInt32, n)
    try
        CUDA.pin(h)
    catch e
        println(stderr, "gpu: pinning the host spike buffer failed (", sprint(showerror, e), "); using pageable memory")
    end
    return h
end

function make_backend(sim::Sim)::GpuBackend
    npop = length(sim.pops)
    nw = Int32[cld(p.n, 32) for p in sim.pops]
    woff = Int32.(exclusive_offsets(Int64.(nw)))
    nwtot = Int(sum(nw; init = Int32(0)))
    pops = Union{GLif,GPoisson}[make_gpop(sim, k, woff[k], nw[k], Int32(nwtot + k)) for k in 1:npop]
    projs = GProj[make_gproj(sim, qi, pops) for qi in eachindex(sim.projs)]
    b = GpuBackend(short_device_name(CUDA.name(CUDA.device())), pops, projs, CUDA.zeros(UInt32, nwtot + npop),
        pinned(nwtot + npop), DVec{Int32}[], CUDA.zeros(Float64, 1), zeros(1), false)
    probes_changed!(b, sim)
    compile_kernels!(b, sim)
    return b
end
