using BioNetEngine: stream_key, spikes_hash, state_hash, take_snapshot, restore!, set_param!, param

function counts(rec)
    c = zeros(Int, 3)
    for r in rec
        c[r[2] + 1] += 1
    end
    return c
end

@testset "G2" begin
    sim = build(G2()...)
    @test sim.neurons == 35 && sim.synapses == 165
    key(s) = stream_key(UInt64(2026), s)
    @test key("pop:in") == 0xF421EB8D5FB477F9
    @test key("proj:in_exc") == 0xBA4FB9860112E46B
    @test key("proj:exc_exc") == 0xF92E5CE16D3E6D67
    @test key("proj:exc_inh") == 0x5624013E8A43ADDA
    @test key("proj:inh_exc") == 0x0889E4F8385702D4
    @test state_hash(sim) == 0x5ABE490AEED3E6E5
    rec = run_record!(sim, 1000)
    @test state_hash(sim) == 0xE711DDABAD73EE93
    @test length(rec) == 116
    @test spikes_hash(rec) == 0x1BEF1AEEF06329C1
    rec = vcat(rec, run_record!(sim, 1000))
    @test state_hash(sim) == 0x03CDD1FB45399207
    @test length(rec) == 261
    @test counts(rec) == [182, 29, 50]
    @test spikes_hash(rec) == 0x45F5C37FDAB1F675
    first15 = [r for r in rec if r[2] != 0][1:15]
    @test first15 == [(212,1,4),(264,1,1),(266,1,3),(280,2,0),(280,2,1),(280,2,2),(280,2,3),(280,2,4),(399,1,9),(400,1,5),(401,1,2),(403,1,7),(423,2,0),(423,2,1),(423,2,2)]
    w = sim.projs[sim.proj_by_id["in_exc"]].w
    @test w[1:4] == [1.995208008304719, 1.9902977967962752, 1.9905660418327689, 1.990572701574358]
    @test minimum(w) == 1.9588602090447185
    @test maximum(w) == 2.042756478081383
    @test sim.pops[2].v[1] == -55.37722123852709
    @test sim.pops[3].v[1] == -63.57262447472594
    @test sim.projs[sim.proj_by_id["inh_exc"]].g[1] == 4.825920526784884
end

@testset "N1" begin
    sim = build(N1()...)
    @test [length(q.targets) for q in sim.projs] == [3200, 800, 640, 160, 400, 100]
    rec = run_record!(sim, 5000)
    c = counts(rec)
    @test c[2] == 446 && c[3] == 110 && c[1] == 832
    @test state_hash(sim) == 0x92E00A1BD9C8055D
    @test spikes_hash(rec) == 0x6ECAA09204E23947
    @test [r for r in rec if r[2] != 0][1:5] == [(302,1,37),(308,2,9),(311,1,72),(317,1,66),(318,1,79)]
    @test sim.pops[2].v[1] == -53.56970626037274
    sim = build(N1(wI = 0.0)...)
    @test counts(run_record!(sim, 5000))[2] == 1168
    sim = build(N1(ext_rate = 0.03)...)
    @test counts(run_record!(sim, 5000))[2] == 974
end

@testset "T1 stdp" begin
    sim = build(T0()...)
    rec = run_record!(sim, 5000)
    @test counts(rec)[1:2] == [23, 9]
    @test sim.projs[1].w[1] === 2.3407086674271413
    @test state_hash(sim) == 0x6D8B5995032FED28
    sim = build(T0(weight = 0.5, a_plus = 0.0, a_minus = 1.0)...)
    run_record!(sim, 5000)
    @test sim.projs[1].w[1] === 0.0
    sim = build(T0(a_plus = 1.0, a_minus = 0.0, w_max = 3.0)...)
    run_record!(sim, 5000)
    @test sim.projs[1].w[1] === 3.0
    sim = build(T0(w_min = 2.0, w_max = 2.0)...)
    run_record!(sim, 5000)
    @test sim.projs[1].w[1] === 2.0
end

@testset "K1 snapshot replay" begin
    sim = build(G2()...)
    run_record!(sim, 1000)
    s = take_snapshot(sim)
    rec_a = run_record!(sim, 1000)
    h_a = state_hash(sim)
    restore!(sim, s)
    @test sim.n == 1000
    @test state_hash(sim) == 0xE711DDABAD73EE93
    rec_b = run_record!(sim, 1000)
    @test state_hash(sim) == h_a == 0x03CDD1FB45399207
    @test rec_b == rec_a
    # K4: param change after the snapshot is undone by restore
    restore!(sim, s)
    set_param!(sim, "exc", "i_e", 300.0)
    @test param(sim, "exc", "i_e") == 300.0
    restore!(sim, s)
    @test param(sim, "exc", "i_e") == 120.0
    @test state_hash(sim) == 0xE711DDABAD73EE93
end
