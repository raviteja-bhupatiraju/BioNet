module BioNetEngineCUDAExt

using BioNetEngine
using BioNetEngine: Sim, LifPop, PoissonPop, BuiltinProj, SpikeList, AbstractBackend, NonFiniteError, GpuSupport,
    GPU_SUPPORT, apply_pending_log!, sm64_at, u53, _f32, short_device_name
import BioNetEngine: backend_name, backend_step!, sample_probes!, sync_host!, upload_state!, probes_changed!,
    release_backend!
using CUDA
using CUDA: i32

include("devmath.jl")
include("kernels.jl")
include("device.jl")
include("step.jl")
include("sync.jl")
include("diag.jl")

function __init__()
    ok = try
        CUDA.functional()
    catch
        false
    end
    dev = ok ? short_device_name(CUDA.name(CUDA.device())) : ""
    GPU_SUPPORT[] = GpuSupport(ok, dev, () -> (CUDA.reclaim(); Int(CUDA.free_memory())), make_backend)
    return nothing
end

end # module
