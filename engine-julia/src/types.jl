# Simulation types (plan section 5.5).

# Compute backend (docs/plans/gpu.md §3). CpuBackend is the original engine; GPU backends live in ext/.
abstract type AbstractBackend end
struct CpuBackend <: AbstractBackend end

mutable struct SpikeList
    idx::Vector{Int32}
    n::Int
end

struct SpikeHist
    D::Int
    buf::Matrix{Int32}
    cnt::Vector{Int32}
    step::Vector{Int64}
end

mutable struct ChunkCtx
    k::Int
    P::Int
    n::Int64
    t::Float64
    dt::Float64
    nonfinite::Bool
    bad_owner::Int
    syn_events::Int64
    _pad::NTuple{12,Int64}
end
ChunkCtx(k::Int, P::Int, dt::Float64) = ChunkCtx(k, P, 0, 0.0, dt, false, 0, 0, ntuple(_ -> 0, 12))

struct ParamChange
    step::Int64
    kind::UInt8      # 1 = pop, 2 = proj
    target::Int
    idx::Int
    value::Float64
end
struct ProbeSpec
    key::String
    pop::Int
    state::String
    idx::Vector{Int}
    vals::Vector{Float32}
end

struct BuildError <: Exception
    code::String
    msg::String
end
Base.showerror(io::IO, e::BuildError) = print(io, e.msg)
struct EngineError <: Exception
    code::String
    msg::String
end
Base.showerror(io::IO, e::EngineError) = print(io, e.msg)
struct NonFiniteError <: Exception
    owner::String
    step::Int64
end
Base.showerror(io::IO, e::NonFiniteError) = print(io, "non-finite value in ", e.owner, " at step ", e.step)

abstract type AbstractPop end
abstract type AbstractProj end
struct BuiltinProjRef
    g::Vector{Float64}
    e_rev::Base.RefValue{Float64}
end

mutable struct LifPop <: AbstractPop
    id::String
    index::Int
    n::Int
    info::Vector{ParamInfo}
    par::Vector{Float64}
    p_m::Float64
    rm::Float64
    n_ref::UInt32
    v::Vector{Float64}
    refr::Vector{UInt32}
    i_syn::Vector{Float64}
    inc::Vector{BuiltinProjRef}
    lo::Vector{Int}
    hi::Vector{Int}
    cspk::Vector{Vector{Int32}}
    ccnt::Vector{Int}
    spikes::SpikeList
    hist::Union{Nothing,SpikeHist}
end

mutable struct PoissonPop <: AbstractPop
    id::String
    index::Int
    n::Int
    info::Vector{ParamInfo}
    par::Vector{Float64}
    p_spike::Float64
    key::UInt64
    lo::Vector{Int}
    hi::Vector{Int}
    cspk::Vector{Vector{Int32}}
    ccnt::Vector{Int}
    spikes::SpikeList
    hist::Union{Nothing,SpikeHist}
end

mutable struct GenPop{K} <: AbstractPop
    id::String
    index::Int
    n::Int
    gm::GenModule
    kernel::K
    p::Vector{Float64}
    lo::Vector{Int}
    hi::Vector{Int}
    S::Vector{Matrix{Float64}}
    R::Vector{Vector{Int32}}
    X::Vector{Matrix{Float64}}
    SPK::Vector{Matrix{Int32}}
    NSPK::Vector{Vector{Int}}
    in_src::Vector{Tuple{Int,Vector{Matrix{Float64}},Int}}
    spikes::SpikeList
    hist::Union{Nothing,SpikeHist}
end

mutable struct BuiltinProj <: AbstractProj
    id::String
    index::Int
    pre::Int
    post::Int
    n_pre::Int
    n_post::Int
    stdp::Bool
    info::Vector{ParamInfo}
    par::Vector{Float64}
    p_syn::Float64
    e_rev::Base.RefValue{Float64}
    p_plus::Float64
    p_minus::Float64
    row_ptr::Vector{Int64}
    targets::Vector{Int32}
    w::Vector{Float64}
    part_ptr::Matrix{Int64}
    d::Int
    D::Int
    ring::Matrix{Float64}
    g::Vector{Float64}
    pre_spikes::SpikeList
    post_lo::Vector{Int}
    post_hi::Vector{Int}
    sources::Vector{Int32}
    col_ptr::Vector{Int64}
    col_syn::Vector{Int64}
    x_pre::Vector{Float64}
    y_post::Vector{Float64}
    post_spikes::SpikeList
end

mutable struct GenProj{K} <: AbstractProj
    id::String
    index::Int
    pre::Int
    post::Int
    n_pre::Int
    n_post::Int
    gm::GenModule
    kernel::K
    p::Vector{Float64}
    row_ptr::Vector{Int64}
    targets::Vector{Int32}
    part_ptr::Matrix{Int64}
    d::Int
    G::Vector{Matrix{Float64}}
    R::Vector{Vector{Int32}}
    X::Vector{Matrix{Float64}}
    SPK::Vector{Matrix{Int32}}
    NSPK::Vector{Vector{Int}}
    pre_hist::SpikeHist
    post_lo::Vector{Int}
    post_hi::Vector{Int}
    out_col::Int
end

mutable struct Snapshot
    step::Int64
    log_len::Int
    pinned::Bool
    pops::Vector{Any}
    projs::Vector{Any}
    hists::Vector{Any}
end

Base.@kwdef mutable struct Sim
    spec::NetworkSpecJ
    dt::Float64
    seed::UInt64
    P::Int
    threaded::Bool
    pops::Vector{AbstractPop}
    projs::Vector{AbstractProj}
    builtin_projs::Vector{BuiltinProj}
    stdp_projs::Vector{BuiltinProj}
    hist_pops::Vector{Int}
    pop_by_id::Dict{String,Int}
    proj_by_id::Dict{String,Int}
    ctxs::Vector{ChunkCtx}
    n::Int64
    horizon::Int64
    log::Vector{ParamChange}
    log_cursor::Int
    auto::Vector{Snapshot}
    pinned::Vector{Snapshot}
    ckpt_interval::Int
    max_auto::Int
    probes::Vector{ProbeSpec}
    neurons::Int
    synapses::Int
    bytes::Int
    ctr_neuron_steps::Int64
    ctr_syn_events::Int64
    backend::AbstractBackend = CpuBackend()
end

# Chunk bounds for a population of size n split into P chunks (plan 7.2).
function chunk_bounds(n::Int, P::Int)
    lo = Vector{Int}(undef, P)
    hi = Vector{Int}(undef, P)
    for k in 1:P
        lo[k] = div((k - 1) * n, P) + 1
        hi[k] = div(k * n, P)
    end
    return lo, hi
end
