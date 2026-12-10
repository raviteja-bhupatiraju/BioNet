# GPU vs CPU benchmarks (docs/plans/gpu.md §10). Usage: julia --project=. -t 8 bench/bench_gpu.jl [all] [GB1] [GB2] [GB2hi] [sweep]
# Every case builds once on the GPU, measures, then restores the step-0 snapshot onto the CPU backend and measures
# the same number of steps; hash_equal compares the two state hashes (bit-exactness at scale).
get!(ENV, "BIONET_MAX_BYTES", "200000000000")
include(joinpath(@__DIR__, "..", "test", "common.jl"))
using BioNetEngine: sim_step!, build_sim, state_hash, restore!, release_backend!, CpuBackend, backend_name

const GPU_OK = BNE.load_gpu_support!(force = true)
const DEVICE = GPU_OK ? BNE.GPU_SUPPORT[].device : "none"

run_steps!(sim, n) = (for _ in 1:n; sim_step!(sim); end; nothing)
alloc_steps(sim, n) = @allocated run_steps!(sim, n)
inv_run(sim, n) = Base.invokelatest(run_steps!, sim, n)

# One measurement: first step, 100 warm-up steps, median of 3 repetitions of T steps, allocation over 50 steps, hash.
function measure(sim, T)
    first_s = @elapsed inv_run(sim, 1)
    inv_run(sim, 100)
    ev0 = sim.ctr_syn_events
    times = Float64[]
    for _ in 1:3
        t0 = time_ns()
        inv_run(sim, T)
        push!(times, Float64(time_ns() - t0))
    end
    sort!(times)
    events = (sim.ctr_syn_events - ev0) / (3T)
    alloc = Base.invokelatest(alloc_steps, sim, 50) / 50
    return (first_s = first_s, ns_step = times[2] / T, events = events, alloc = alloc, hash = state_hash(sim))
end

lifnet(N) = (0.1, 1, [("n", N, "bionet.lif", ["i_e" => 1000.0])], [])
ffnet(N, K, rate; proj = true) = (0.1, 1,
    [("src", N, "bionet.poisson", ["rate" => rate]), ("dst", N, "bionet.lif", [])],
    proj ? [("p", "src", "dst", "bionet.exp_cond", (:indeg, K), 0.1, 1.0, [])] : [])

# Estimated synapse count of a spec (used by the host-RAM skip rule).
function syn_estimate(net)
    size_of(id) = only(p[2] for p in net[3] if p[1] == id)
    est(q) = q[5] === :all ? size_of(q[2]) * size_of(q[3]) :
             q[5] === :one ? size_of(q[3]) :
             q[5][1] === :indeg ? size_of(q[3]) * q[5][2] : round(Int, q[5][2] * size_of(q[2]) * size_of(q[3]))
    return sum(est, net[4]; init = 0)
end
host_bytes(net) = 24 * syn_estimate(net) + 200 * sum(p[2] for p in net[3])

rn(x) = x isa AbstractFloat ? round(x; digits = 4) : x
function kvline(prefix, pairs)
    println(prefix, isempty(prefix) ? "" : " ", join(["$k=$(rn(v))" for (k, v) in pairs], " "))
    flush(stdout)
end

# Returns (gpu, cpu) measurements; gpu === nothing when the build fell back to the CPU.
function run_case(name, net, T; extra = Pair{String,Any}[])
    if host_bytes(net) > 0.5 * Sys.total_memory()
        println("case=", name, " ", join(["$k=$v" for (k, v) in extra], " "), " skipped=host_ram"); flush(stdout)
        return nothing
    end
    t0 = time()
    sim = Base.invokelatest(build_sim, spec_of(net...), default_registry(); P = 8, backend = :gpu)
    build_s = time() - t0
    on_gpu = backend_name(sim) == "gpu"
    g = nothing
    if on_gpu
        g = measure(sim, T)
        release_backend!(sim.backend)
        sim.backend = CpuBackend()
        restore!(sim, sim.auto[1])
    else
        println("case=", name, " skipped=gpu (", something(BNE.gpu_structural_reason(sim), "setup failed, see stderr"), ")")
    end
    c = measure(sim, T)
    syn = sim.synapses; neurons = sim.neurons
    steps_eq = g === nothing ? true : g.hash == c.hash
    pairs = vcat(Pair{String,Any}["case" => name], extra, Pair{String,Any}["neurons" => neurons, "synapses" => syn,
        "build_s" => build_s, "first_step_s" => g === nothing ? NaN : g.first_s,
        "gpu_ns_step" => g === nothing ? NaN : g.ns_step, "cpu_ns_step" => c.ns_step,
        "speedup" => g === nothing ? NaN : c.ns_step / g.ns_step,
        "gpu_realtime" => g === nothing ? NaN : 0.1 / (g.ns_step / 1e6), "cpu_realtime" => 0.1 / (c.ns_step / 1e6),
        "events_per_step" => c.events, "gpu_alloc_per_step" => g === nothing ? NaN : g.alloc,
        "cpu_alloc_per_step" => c.alloc, "hash_equal" => steps_eq, "threads" => Threads.threadpoolsize(:default),
        "device" => DEVICE])
    kvline("", pairs)
    sim = nothing; GC.gc()
    return (g = g, c = c, neurons = neurons)
end

const BASE = Dict{Tuple{Int,Float64},Any}()

function case_gb1()
    for (N, T) in ((100_000, 1000), (1_000_000, 300), (10_000_000, 100))
        r = run_case("GB1", lifnet(N), T; extra = Pair{String,Any}["N" => N])
        r === nothing && continue
        kvline("derived", ["case" => "GB1", "N" => N,
            "gpu_ns_per_neuron_step" => r.g === nothing ? NaN : r.g.ns_step / N, "cpu_ns_per_neuron_step" => r.c.ns_step / N])
    end
end

function base_for(N, rate, T)
    get!(BASE, (N, rate)) do
        run_case("GB2base", ffnet(N, 0, rate; proj = false), T; extra = Pair{String,Any}["N" => N, "rate" => rate])
    end
end

function gb2(name, N, K, rate, T)
    b = base_for(N, rate, T)
    r = run_case(name, ffnet(N, K, rate), T; extra = Pair{String,Any}["N" => N, "K" => K, "rate" => rate])
    (r === nothing || b === nothing) && return nothing
    ns_ev(m, bm) = m === nothing || bm === nothing ? NaN : (m.ns_step - bm.ns_step) / max(1.0, r.c.events)
    kvline("derived", ["case" => name, "N" => N, "K" => K, "gpu_ns_per_syn_event" => ns_ev(r.g, b.g),
        "cpu_ns_per_syn_event" => ns_ev(r.c, b.c)])
end

function case_gb2()
    for (N, K, T) in ((100_000, 100, 1000), (100_000, 1000, 500), (1_000_000, 100, 300), (1_000_000, 1000, 100))
        base_for(N, 0.01, N == 100_000 ? 1000 : 300)
        gb2("GB2", N, K, 0.01, T)
    end
end
case_gb2hi() = gb2("GB2hi", 100_000, 100, 0.1, 1000)

# GPU vs CPU-8T crossover on N1-shaped networks (§10.4).
function case_sweep()
    rows = Tuple{Int,Float64,Float64}[]
    for s in (10, 30, 100, 300, 1000, 3000)
        r = run_case("sweep", N1(scale = s), s <= 300 ? 2000 : 500; extra = Pair{String,Any}["scale" => s])
        r === nothing || r.g === nothing || push!(rows, (r.neurons, r.g.ns_step, r.c.ns_step))
    end
    sort!(rows; by = first)
    k = findfirst(i -> all(j -> rows[j][2] < rows[j][3], i:length(rows)), eachindex(rows))
    println("suggested_gpu_min_neurons=", k === nothing ? 1_000_000_000 : rows[k][1])
end

const CASES = Dict("GB1" => case_gb1, "GB2" => case_gb2, "GB2hi" => case_gb2hi, "sweep" => case_sweep)

function main_bench(args)
    cases = String[]
    for a in (isempty(args) ? ["all"] : args)
        a == "all" ? append!(cases, ["GB1", "GB2", "GB2hi"]) : push!(cases, a)
    end
    GPU_OK || println("note: no functional GPU; only CPU numbers are meaningful")
    for c in cases
        haskey(CASES, c) || error("unknown case $c")
        CASES[c]()
    end
end
main_bench(ARGS)
