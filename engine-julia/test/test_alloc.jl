using BioNetEngine: sim_step!, set_param!, seek!

alloc_steps(sim, n) = @allocated (for _ in 1:n; sim_step!(sim); end)
alloc_one(sim) = @allocated sim_step!(sim)

function measure(sim, n)
    for _ in 1:3
        stepsim!(sim)
    end
    return Base.invokelatest(alloc_steps, sim, n)
end

@testset "serial zero allocation" begin
    @test measure(build(G2()...; P = 1), 2000) == 0
    @test measure(build(N1()...; P = 1), 1000) == 0
    @test measure(build(N1()...; P = 4), 1000) == 0
end

@testset "threaded bound" begin
    sim = build(N1()...; P = 4, threaded = true)
    @test measure(sim, 200) <= 200 * 2 * (1024 + 512 * 4)
end

@testset "pending log is allocation free" begin
    sim = build(N1()...)
    for _ in 1:10
        stepsim!(sim)
    end
    seek!(sim, Int64(5))
    set_param!(sim, "E", "i_e", 10.0)
    set_param!(sim, "E", "v_th", -49.0)
    set_param!(sim, "I_E", "e_rev", -75.0)
    seek!(sim, Int64(0))
    seek!(sim, Int64(5))
    @test length(sim.log) == 3 && sim.log_cursor <= 3
    stepsim!(sim); sim_step!(sim)   # compile
    seek!(sim, Int64(5))
    @test sim.log_cursor == 1
    @test alloc_one(sim) == 0
    @test sim.log_cursor == 4
end

if isdefined(@__MODULE__, :GEN1_AVAILABLE)
    @testset "generated zero allocation" begin
        @test measure(build_gen1(P = 1), 1000) == 0
        @test measure(build_gen1(P = 3), 1000) == 0
    end
end
