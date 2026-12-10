# Benchmarks B1-B5 (plan section 16). Usage: julia -t N bench/bench.jl <case|all>
include(joinpath(@__DIR__, "..", "test", "common.jl"))
using BioNetEngine: sim_step!, build_sim

run_steps!(sim, n) = (for _ in 1:n; sim_step!(sim); end; nothing)
alloc_steps(sim, n) = @allocated run_steps!(sim, n)

function measure(sim, tsteps)
    Base.invokelatest(run_steps!, sim, 200)
    times = Float64[]
    ev0 = sim.ctr_syn_events
    for _ in 1:3
        t0 = time_ns()
        Base.invokelatest(run_steps!, sim, tsteps)
        push!(times, Float64(time_ns() - t0))
    end
    sort!(times)
    events = (sim.ctr_syn_events - ev0) / (3 * tsteps)
    alloc = Base.invokelatest(alloc_steps, sim, 100) / 100
    return (t_ns = times[2], ns_step = times[2] / tsteps, events_per_step = events, alloc_per_step = alloc)
end

function kv(case, pairs...)
    println("case=", case, " ", join(["$k=$(v isa AbstractFloat ? round(v; digits = 4) : v)" for (k, v) in pairs], " "),
        " threads=", Threads.threadpoolsize(:default), " maxrss_mb=", round(Sys.maxrss() / 2^20; digits = 1))
    flush(stdout)
end

function build_timed(net, reg = default_registry())
    P = Threads.threadpoolsize(:default)
    t0 = time()
    sim = Base.invokelatest(build_sim, spec_of(net...), reg; P = P)
    return sim, time() - t0
end

b2_net(rate; proj = true) = (0.1, 1,
    [("src", 100_000, "bionet.poisson", ["rate" => rate]), ("dst", 100_000, "bionet.lif", [])],
    proj ? [("p", "src", "dst", "bionet.exp_cond", (:indeg, 100), 0.1, 1.0, [])] : [])

function b4_net(; proj = true)
    return (0.1, 1,
        [("src", 100_000, "bionet.poisson", ["rate" => 0.1]), ("post", 100_000, "test.lif", [])],
        proj ? [("p", "src", "post", "test.syn.exp_curr", (:indeg, 100), 1.0, 1.0, [])] : [])
end

const RES = Dict{String,Any}()

function case_b1()
    sim, bs = build_timed((0.1, 1, [("n", 100_000, "bionet.lif", ["i_e" => 1000.0])], []))
    m = measure(sim, 2000)
    kv("B1", "build_s" => bs, "ns_per_neuron_step" => m.t_ns / (1e5 * 2000), "step_ms" => m.ns_step / 1e6,
        "alloc_per_step" => m.alloc_per_step, "synapses" => sim.synapses)
end

function case_b2base()
    sim, bs = build_timed(b2_net(0.1; proj = false))
    m = measure(sim, 1000)
    RES["B2base"] = m
    kv("B2base", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "alloc_per_step" => m.alloc_per_step)
end

function case_b2()
    haskey(RES, "B2base") || case_b2base()
    sim, bs = build_timed(b2_net(0.1))
    m = measure(sim, 1000)
    base = RES["B2base"]
    ns_ev = (m.ns_step - base.ns_step) / max(1.0, m.events_per_step)
    kv("B2", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "events_per_step" => m.events_per_step,
        "ns_per_syn_event" => ns_ev, "alloc_per_step" => m.alloc_per_step, "synapses" => sim.synapses)
end

function case_b3()
    sim, bs = build_timed(b2_net(0.01))
    m = measure(sim, 2000)
    rt = (1.0 * 0.1) / (m.ns_step / 1e6)
    kv("B3", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "events_per_step" => m.events_per_step,
        "realtime_factor" => rt, "alloc_per_step" => m.alloc_per_step)
end

function case_b4base()
    reg = gen_registry("lif", "curr")
    sim, bs = build_timed(b4_net(; proj = false), reg)
    m = measure(sim, 1000)
    RES["B4base"] = m
    kv("B4base", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "ns_per_neuron_step" => m.t_ns / (1e5 * 1000),
        "alloc_per_step" => m.alloc_per_step)
end

function case_b4()
    haskey(RES, "B4base") || case_b4base()
    reg = gen_registry("lif", "curr")
    sim, bs = build_timed(b4_net(), reg)
    m = measure(sim, 1000)
    base = RES["B4base"]
    ns_ev = (m.ns_step - base.ns_step) / max(1.0, m.events_per_step)
    kv("B4", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "events_per_step" => m.events_per_step,
        "ns_per_on_pre_event" => ns_ev, "ns_per_neuron_step_total" => m.t_ns / (1e5 * 1000),
        "alloc_per_step" => m.alloc_per_step, "synapses" => sim.synapses)
end

function case_b5()
    sim, bs = build_timed(N1(scale = 100))
    m = measure(sim, 5000)
    rt = (1.0 * 0.1) / (m.ns_step / 1e6)
    kv("B5", "build_s" => bs, "step_ms" => m.ns_step / 1e6, "events_per_step" => m.events_per_step,
        "realtime_factor" => rt, "alloc_per_step" => m.alloc_per_step, "synapses" => sim.synapses)
end

const CASES = Dict("B1" => case_b1, "B2base" => case_b2base, "B2" => case_b2, "B3" => case_b3,
    "B4base" => case_b4base, "B4" => case_b4, "B5" => case_b5)
const ORDER = ["B1", "B2base", "B2", "B3", "B4base", "B4", "B5"]

function main_bench(args)
    cases = (isempty(args) || args == ["all"]) ? ORDER : args
    for c in cases
        haskey(CASES, c) || error("unknown case $c")
        CASES[c]()
        GC.gc()
    end
end
main_bench(ARGS)
