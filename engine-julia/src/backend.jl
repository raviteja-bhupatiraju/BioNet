# Backend selection and the GPU support registry (docs/plans/gpu.md §1 D1-D4, §3.8).
# CpuBackend is the original engine. GpuBackend lives in ext/BioNetEngineCUDAExt and registers itself
# in GPU_SUPPORT when CUDA.jl is loaded. Nothing in this file depends on CUDA.

const GPU_MIN_NEURONS_DEFAULT = 180_000   # bench_gpu.jl sweep: RTX 4090 vs 8 CPU threads crossover (P100 on dn1: 54_000); docs/NEEDS.md ## gpu

struct GpuSupport
    functional::Bool
    device::String          # short device name, e.g. "RTX4090"
    free_bytes::Function    # () -> Int, free device memory in bytes
    make::Function          # (sim::Sim) -> AbstractBackend; throws on failure
end
const GPU_SUPPORT = Ref{Union{Nothing,GpuSupport}}(nothing)

# ---------------------------------------------------------------- hooks (the extension adds GpuBackend methods)

backend_name(::CpuBackend) = "cpu"
backend_name(sim::Sim) = backend_name(sim.backend)
backend_step!(b::AbstractBackend, sim::Sim) = throw(EngineError("internal", "backend $(typeof(b)) cannot step"))
sample_probes!(b::AbstractBackend, sim::Sim) = throw(EngineError("internal", "backend $(typeof(b)) cannot sample"))
sync_host!(sim::Sim) = sync_host!(sim.backend, sim)
sync_host!(::CpuBackend, ::Sim) = nothing
upload_state!(sim::Sim) = upload_state!(sim.backend, sim)
upload_state!(::CpuBackend, ::Sim) = nothing
probes_changed!(::CpuBackend, ::Sim) = nothing
release_backend!(::CpuBackend) = nothing

# ---------------------------------------------------------------- environment

function env_backend_mode()::Symbol
    raw = get(ENV, "BIONET_BACKEND", "")
    s = lowercase(strip(raw))
    (s == "" || s == "auto") && return :auto
    s == "cpu" && return :cpu
    s == "gpu" && return :gpu
    println(stderr, "backend: ignoring invalid BIONET_BACKEND=\"", raw, "\" (using auto)")
    return :auto
end

function gpu_min_neurons()::Int
    raw = get(ENV, "BIONET_GPU_MIN_NEURONS", "")
    isempty(raw) && return GPU_MIN_NEURONS_DEFAULT
    v = tryparse(Int, raw)
    if v === nothing || v < 0
        println(stderr, "backend: ignoring invalid BIONET_GPU_MIN_NEURONS=\"", raw, "\"")
        return GPU_MIN_NEURONS_DEFAULT
    end
    return v
end

gpu_env_dir()::String = get(ENV, "BIONET_GPU_ENV", joinpath(dirname(@__DIR__), "gpu"))
gpu_functional()::Bool = (s = GPU_SUPPORT[]; s !== nothing && s.functional)

function short_device_name(name::AbstractString)::String
    s = String(name)
    for p in ("NVIDIA ", "GeForce ", "Tesla ", "Quadro ")
        s = replace(s, p => "")
    end
    return filter(c -> isascii(c) && (isletter(c) || isdigit(c) || c == '-'), s)
end

gpu_version_suffix()::String =
    (gpu_functional() && env_backend_mode() !== :cpu) ? "+gpu-" * (GPU_SUPPORT[]::GpuSupport).device : ""

# Loads CUDA.jl from the stacked gpu environment (D1). Returns true when a functional GPU is available.
function load_gpu_support!(; force::Bool = false)::Bool
    GPU_SUPPORT[] === nothing || return gpu_functional()
    mode = env_backend_mode()
    (mode === :cpu && !force) && return false
    dir = gpu_env_dir()
    if !(isfile(joinpath(dir, "Project.toml")) && isfile(joinpath(dir, "Manifest.toml")))
        mode === :gpu && println(stderr, "gpu: no instantiated environment at ", dir)
        return false
    end
    dir in LOAD_PATH || push!(LOAD_PATH, dir)
    t0 = time()
    try
        Base.require(Main, :CUDA)
    catch e
        println(stderr, "gpu: loading CUDA.jl failed: ", sprint(showerror, e))
        return false
    end
    s = GPU_SUPPORT[]
    if s === nothing
        println(stderr, "gpu: CUDA.jl loaded but BioNetEngineCUDAExt did not register")
        return false
    end
    println(stderr, "gpu: ", s.functional ? "device " * s.device : "CUDA not functional",
        " (loaded in ", round(time() - t0; digits = 1), " s)")
    return s.functional
end

# ---------------------------------------------------------------- eligibility (pure)

function gpu_structural_reason(sim::Sim)::Union{Nothing,String}
    for p in sim.pops
        p isa CablePop && return "network contains bionet.cable (cpu only)"
        p isa GenPop && return "network contains generated components"
        p.n > 2^30 && return "population $(p.id) is too large for 32-bit thread indices"
    end
    for q in sim.projs
        (q isa GenProj || q isa PlastProj) && return "network contains generated components"
        (q::BuiltinProj).stdp && return "network contains bionet.exp_cond_stdp (cpu only)"
    end
    return nothing
end

# Device bytes of make_backend's allocations (T bounded by n_pre + 1 entries), plus a 64 MiB margin.
function gpu_bytes_estimate(sim::Sim)::Int
    b = 0
    for p in sim.pops
        b += 4 * cld(p.n, 32) + 4
        p isa LifPop && (b += p.n * 24 + p.n * 8 * length(p.inc))
    end
    for q in sim.projs
        q isa BuiltinProj || continue
        b += q.n_post * q.D * 8 + 2 * (q.n_pre + 1) * 8 + length(q.targets) * 4
    end
    return b + 64 * 2^20
end

_cpu(verbose::Bool, why::String) = (verbose && println(stderr, "backend: cpu (", why, ")"); CpuBackend())

function choose_backend(sim::Sim, req::Symbol)::AbstractBackend
    req in (:env, :cpu, :gpu, :auto) || throw(ArgumentError("backend must be :env, :cpu, :gpu or :auto"))
    mode = req === :env ? env_backend_mode() : req
    verbose = GPU_SUPPORT[] !== nothing || mode === :gpu
    mode === :cpu && return _cpu(verbose, "cpu requested")
    # Lazy CUDA load (auto mode): only for a network that would actually run on the GPU.
    if GPU_SUPPORT[] === nothing && mode === :auto && sim.neurons >= gpu_min_neurons() && gpu_structural_reason(sim) === nothing
        load_gpu_support!()
        verbose = true
    end
    s = GPU_SUPPORT[]
    s === nothing && return _cpu(verbose, "$mode: CUDA support not loaded")
    s.functional || return _cpu(verbose, "$mode: CUDA not functional")
    r = gpu_structural_reason(sim)
    r === nothing || return _cpu(verbose, "$mode: $r")
    thr = gpu_min_neurons()
    (mode === :auto && sim.neurons < thr) && return _cpu(verbose, "auto: $(sim.neurons) neurons < $thr")
    need = gpu_bytes_estimate(sim)
    free = s.free_bytes()
    need > 0.9 * free && return _cpu(verbose, "$mode: needs $(need >> 20) MiB, device has $(free >> 20) MiB free")
    b = try
        Base.invokelatest(s.make, sim)   # the extension may have been loaded during this very handler (world age)
    catch e
        return _cpu(verbose, "$mode: gpu setup failed: " * sprint(showerror, e))
    end
    println(stderr, "backend: gpu ", s.device, " (", mode, ", ", sim.neurons, " neurons, ", sim.synapses, " synapses)")
    return b
end
