# GPU self-check (docs/plans/gpu.md §11.2). Usage: julia --project=engine-julia engine-julia/tools/gpu_check.jl
include(joinpath(@__DIR__, "..", "test", "common.jl"))   # defines BNE, spec_of, run_record!, G1, N1
ok = BNE.load_gpu_support!(force = true)
println("gpu support: ", ok, "   engine_version: ", BNE.engine_version())
ok || exit(1)
const CU = Base.require(Main, :CUDA)
Base.invokelatest(CU.versioninfo)
const GX = Base.get_extension(BNE, :BioNetEngineCUDAExt)
fails = 0
check(name, cond) = (println(rpad(name, 36), cond ? "PASS" : "FAIL"); cond || (global fails += 1); nothing)
p = GX.lif_ptx()
check("lif kernel: no fma, only .rn f64 ops", !occursin("fma.", p) && !occursin(r"\b(add|sub|mul)\.f64\b", p))
a = randn(10_000) .* 1e3; b = randn(10_000)
m, s, d = GX.check_ops(a, b)
check("device mul/add/sub bit-exact", reinterpret(UInt64, m) == reinterpret(UInt64, a .* b) &&
    reinterpret(UInt64, s) == reinterpret(UInt64, a .+ b) && reinterpret(UInt64, d) == reinterpret(UInt64, a .- b))
gb(net) = Base.invokelatest(BNE.build_sim, spec_of(net...), default_registry(); P = 1, threaded = false, backend = :gpu)
sim = gb(G1())
check("G1 runs on gpu", BNE.backend_name(sim) == "gpu")
rec = run_record!(sim, 200)
check("G1 state_hash", BNE.state_hash(sim) == 0xDCB37742B30C238D)
check("G1 spikes_hash", BNE.spikes_hash(rec) == 0xFDBDAE50FEB8B92C)
sim = gb(N1())
rec = run_record!(sim, 5000)
check("N1 state_hash", BNE.state_hash(sim) == 0x92E00A1BD9C8055D)
check("N1 spikes_hash", BNE.spikes_hash(rec) == 0x6ECAA09204E23947)
t = @elapsed for _ in 1:2000; stepsim!(sim); end
println("N1 gpu step: ", round(t / 2000 * 1e6; digits = 1), " us")
exit(fails == 0 ? 0 : 1)
