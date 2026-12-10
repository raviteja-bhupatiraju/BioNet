using BioNetEngine: state_hash, spikes_hash

const CONFIGS = [(1, false), (3, false), (4, false), (4, true), (7, true)]

@testset "P-invariance builtin" begin
    for (net, steps, sh, kh) in [(G2(), 2000, 0x03CDD1FB45399207, 0x45F5C37FDAB1F675),
                                 (N1(), 5000, 0x92E00A1BD9C8055D, 0x6ECAA09204E23947)]
        for (P, thr) in CONFIGS
            sim = build(net...; P = P, threaded = thr)
            rec = run_record!(sim, steps)
            @test state_hash(sim) == sh
            @test spikes_hash(rec) == kh
        end
    end
end

@testset "subprocess thread counts" begin
    pkg = dirname(@__DIR__)
    for t in (1, 4)
        cmd = `$(Base.julia_cmd()) --startup-file=no --project=$pkg --threads=$t $(joinpath(@__DIR__, "child_hash.jl"))`
        out = read(cmd, String)
        @test strip(out) == "0x03cdd1fb45399207"
    end
end

@testset "P-invariance generated" begin
    if isdefined(@__MODULE__, :GEN1_AVAILABLE)
        ref = nothing
        for (P, thr) in CONFIGS
            sim = build_gen1(; P = P, threaded = thr)
            rec = run_record!(sim, 2000)
            cur = (state_hash(sim), rec)
            ref === nothing && (ref = cur)
            @test cur == ref
        end
        @test !isempty(ref[2])
    end
end

@testset "P-invariance with HAS_CTX_ARGS (rand_*, idx, pop_size)" begin
    reg, real = ctx_registry()
    @info "ctx fixture" real_codegen = real
    gm = reg["bionet.test.rng_events"].base
    @test gm.ctx_args
    ref = nothing
    for (P, thr) in [(1, false), (3, false), (4, true), (7, true)]
        sim = Base.invokelatest(build_sim, spec_of(0.1, 3, [("r", 50, "bionet.test.rng_events", [])], []), reg; P = P, threaded = thr)
        S = vcat(sim.pops[1].S...)
        @test S[:, 1] == 0:49 && all(==(50.0), S[:, 2]) && length(unique(S[:, 3])) == 50
        rec = run_record!(sim, 400)
        cur = (state_hash(sim), rec)
        ref === nothing && (ref = cur)
        @test cur == ref
    end
    @test length(ref[2]) > 50
end
