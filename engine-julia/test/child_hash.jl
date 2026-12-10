# Subprocess helper for test_threads.jl: builds G2, runs 2000 steps, prints the state hash.
include(joinpath(@__DIR__, "common.jl"))
P = Threads.threadpoolsize(:default)
sim = build(G2()...; P = P, threaded = P > 1)
for _ in 1:2000
    sim_step!(sim)
end
println(repr(state_hash(sim)))
