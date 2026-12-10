using BioNetEngine: state_hash, take_snapshot, restore!, set_param!, param, seek!, checkpoint!, maybe_branch!,
    maybe_auto_snapshot!, snapshot_bytes, REPLAY_STEPS

adv!(sim) = (stepsim!(sim); BNE.maybe_auto_snapshot!(sim); nothing)

@testset "seek, log and branch (N1)" begin
    sim = build(N1()...)
    marks = [0, 1, 999, 1000, 1001, 1233, 1234, 1235, 1700, 2999, 3000]
    rec = Dict{Int,UInt64}()
    haskey(rec, 0) || (rec[0] = state_hash(sim))
    for _ in 1:3000
        sim.n == 1234 && set_param!(sim, "E", "i_e", 50.0)
        adv!(sim)
        sim.n in marks && (rec[Int(sim.n)] = state_hash(sim))
    end
    @test sort(collect(keys(rec))) == marks
    for T in [3000, 1700, 1235, 1234, 1, 0, 2999, 1000, 3000]
        seek!(sim, Int64(T))
        @test sim.n == T
        @test state_hash(sim) == rec[T]
        if T == 1234
            @test param(sim, "E", "i_e") == 0.0
            adv!(sim)
            @test param(sim, "E", "i_e") == 50.0
            @test state_hash(sim) == rec[1235]
        end
    end
    # branch: go back to 1000, branch, rerun without the SetParam
    seek!(sim, Int64(1000))
    maybe_branch!(sim)
    @test isempty(sim.log)
    @test all(s -> s.step <= 1000, sim.auto) && all(s -> s.step <= 1000, sim.pinned)
    for _ in 1:2000
        adv!(sim)
    end
    fresh = build(N1()...)
    for _ in 1:3000
        adv!(fresh)
    end
    @test state_hash(sim) == state_hash(fresh)
end

@testset "fresh engine seek" begin
    a = build(N1()...)
    for _ in 1:2000
        adv!(a)
    end
    b = build(N1()...)
    seek!(b, Int64(2000))
    @test b.n == 2000 && state_hash(b) == state_hash(a)
    @test any(s -> s.step == 1000, b.auto) && any(s -> s.step == 2000, b.auto)
end

@testset "pinned snapshot and thinning" begin
    sim = build(N1()...)
    sim.ckpt_interval = 10
    sim.max_auto = 4
    sim.auto = [first(sim.auto)]
    for _ in 1:55
        adv!(sim)
    end
    checkpoint!(sim)
    for _ in 56:200
        adv!(sim)
    end
    @test [s.step for s in sim.auto] == [0, 80, 160]
    @test [s.step for s in sim.pinned] == [55]
    REPLAY_STEPS[] = 0
    seek!(sim, Int64(60))
    @test REPLAY_STEPS[] == 5
    @test sim.n == 60
end

@testset "snapshot bytes" begin
    a = build(G2()...)
    for _ in 1:1000
        adv!(a)
    end
    b = build(G2()...)
    seek!(b, Int64(1000))
    @test snapshot_bytes(a) == snapshot_bytes(b)
    @test state_hash(a) == state_hash(b)
end

@testset "rollback after kernel error" begin
    for (P, thr) in [(1, false), (4, true)]
        eng = new_engine()
        hello!(eng)
        eng.sim = build_gen1(; P = P, threaded = thr, post = "test.lif_err")
        r = feed(eng, "{\"Step\":{\"steps\":20}}")
        @test length(r) == 11
        @test [x["Frame"]["step"] for x in r[1:10]] == 1:10
        @test r[11]["Error"]["code"] == "kernel_runtime"
        @test eng.sim.n == 10
        ref = build_gen1(; P = P, threaded = thr, post = "test.lif_err")
        for _ in 1:10
            stepsim!(ref)
        end
        @test state_hash(eng.sim) == state_hash(ref)
        r = feed(eng, "{\"Step\":{\"steps\":1}}")
        @test length(r) == 1 && r[1]["Error"]["code"] == "kernel_runtime"
        @test eng.sim.n == 10
    end
end

@testset "rollback after non-finite state" begin
    for (P, thr) in [(1, false), (4, true)]
        eng = new_engine()
        hello!(eng)
        eng.sim = build_gen1(; P = P, threaded = thr, post = "test.lif_nan")
        r = feed(eng, "{\"Step\":{\"steps\":10}}")
        @test length(r) == 6
        @test [x["Frame"]["step"] for x in r[1:5]] == 1:5
        @test r[6]["Error"]["code"] == "nonfinite_state" && occursin("post", r[6]["Error"]["message"])
        @test eng.sim.n == 5
    end
end
