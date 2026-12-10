module BioNetEngine

using Sockets

const ENGINE_NAME = "bionet-julia"
const ENGINE_VERSION = "0.1.0"
const PROTOCOL_VERSION = 1

# Host module for generated kernels (modules are included here at runtime).
module GeneratedHost end

include("json.jl")
include("bnss.jl")
include("proto.jl")
include("registry.jl")
include("types.jl")
include("cable.jl")
include("connect.jl")
include("params.jl")
include("build.jl")
include("step.jl")
include("hash.jl")
include("checkpoint.jl")
include("plasticity.jl")
include("probes.jl")
include("proj_probes.jl")
include("backend.jl")
include("loader.jl")
include("server.jl")
include("precompile.jl")

end # module
