using Test
using BioNetEngine
const BNE = BioNetEngine

include("common.jl")

const ALL_STEMS = ["json", "bnss", "proto", "connect", "builtin", "golden", "generated", "threads", "checkpoint", "alloc", "server", "gpu", "cable", "ctx", "plasticity"]
stems = isempty(ARGS) ? ALL_STEMS : ARGS
@testset "BioNetEngine" begin
    for s in stems
        f = joinpath(@__DIR__, "test_$s.jl")
        isfile(f) || error("no test file for stem $s")
        @testset "$s" begin
            include(f)
        end
    end
end
