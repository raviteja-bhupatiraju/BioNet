# Audit: algorithms outside the simulation core (for the BioNet Julia library)

Date 2026-11-30. Read-only audit. Paths relative to repo root.

## 1. Inventory (Rust)

### crates/bionet-analysis (pure, no I/O; header `src/lib.rs:1-4`)
| Algorithm | Where | Computes / IO | Used by |
|---|---|---|---|
| Expression eval + symbolic `diff`/`simplify` | `src/expr.rs:1-8` | IR `Expr` + scope -> f64, codegen-Julia semantics | tutorial widgets (`tutorial/explain.rs:62`, `widgets/explorer.rs:45`, `widgets/spec.rs:554`), phase tools |
| `OdeModel`, `rk4`, `rk4_step`, Jacobian | `src/model.rs:39,158,183,194` | ComponentIr -> x'=f(t,x); RK4 ignoring resets | phase/bifurcation |
| Phase plane: `Plane::vector_field/nullclines/newton/fixed_points`, `eigen2`, `classify` (book §7.3.1), marching squares | `src/plane.rs:106,125,213,227,242,273,295` | 2 states, others frozen -> field, nullcline polylines, classified fixed points | `bionet-app/src/instruments/phase.rs:219`, `tutorial/widgets/field2d.rs:119` |
| Bifurcation: `scan_fixed_points`, `hopf_crossings`, `limit_cycle_amplitude`, `period` | `src/bifurcation.rs:15,38,60,98` | param grid -> fixed points + stability, Hopf candidates, cycle amplitude | `instruments/phase.rs:454` |
| Spike metrics: `spike_count`, `spike_times`, `rate_hz`, `isis`, `isi_mean`, `isi_cv` (pooled), `first_spike`, `histogram`, `psth` | `src/spikes.rs:37-113` | `(neuron,t_ms)` list + `Window` -> scalars/histograms | `instruments/compute.rs` (Histogram `:417`, Rate `:481`), `instruments/sweep.rs:152-154`, `research/log.rs:214` |
| Sweeps: `linspace`, `fi_curve`, `first_above`, `monotone` | `src/sweep.rs:21,30,36,41` | per-point spikes -> SweepTable | `research/sweep_ui.rs:92`, sweep instrument |
| Traces: interpolation, window stats, `crossings_up`, `conduction_velocity`, `compare_to_reference`, `max_abs_diff` | `src/trace.rs:36-116` | sampled y(t) -> stats/diff | instruments, `tutorial/figure.rs:148` |
| Numeric CSV | `src/csv.rs:3-41` | parse/write | overlays (`instruments/overlay.rs`), figures |

Parity with Julia codegen is already tested: `tests/suite/codegen_parity.rs:1-10` (1000 random points per expression, 1e-12).

### crates/bionet-host (process host + headless experiments; `src/lib.rs:1-6`)
- Supervision, restart, replay, limits, wire: `supervisor.rs`, `replay.rs`, `limits.rs`, `wire.rs`. Infrastructure, not science.
- Headless runner `run_headless` (`runner.rs:248`): RunInput (network, probes, protocol) -> RunResult (spikes, probes).
- Timed protocols (`protocol.rs:1-6`, `ProtocolCursor` `:15`; `record.rs:25` `ProtocolStep`, `step_at` `:59`): SetParam at exact step by slicing `Step`; change at `at_ms` sent at step `round(at_ms/dt)`.
- Parameter sweeps (`sweep.rs:1-12`): axes on `network` (dt, seed), pop params, proj `weight`/`delay_ms`/params, `protocol[i]` value/at_ms; Grid or Zip (`:31`); `apply_axis` `:123`, `expand` `:182`, `run_sweep` `:240` (parallel jobs, each a full engine run), `sweep_summary_csv` `:318`. Used by app via `instruments/sweep.rs:96,134` (HostBackend).
- Run summary `summarize` (`summary.rs:50`): per pop spikes, rate, mean ISI, pooled CV, ISI-rate, first spike; per probe min/max/mean/last.
- CSV export of spikes/probes (`export.rs:1-6`), SHA-256 content hashes (`sha256.rs`), mock/synthetic engines (`mock.rs`, `synth.rs`, `fake.rs`).

### crates/bionet-app (analysis/lab code)
- Instrument kinds (`instruments/spec.rs:126-237`): Trace, Raster, Phase, SpaceTime, Profile, Histogram (ISI / last trace value), Rate, Difference, SweepCurve (measures IsiRate/Rate/Count `:102-109`), Bifurcation, Gating. All computed by `compute(spec, env)` (`instruments/compute.rs:110`), pure.
- Analytic LIF f-I `lif_rate_hz` (`instruments/sweep.rs:160`) drawn as `lif_analytic` overlay (`compute.rs:508`).
- Phase-plane extras: hybrid trajectories with event resets (`instruments/phase.rs:50,100`), nullcline refinement (`:132`), gating curves / steady states (`:361,427`), bifurcation scan (`:454`).
- Research panel: protocol table and playback (`research/protocol.rs:13,25,43`, duplicates `bionet_host::step_at`), sweep UI (`research/sweep_ui.rs`), run log with per-pop rates (`research/log.rs:207-214`).
- Live canvas rate label `group_rates` (`canvas.rs:92`): spikes in window, but a single firing cell uses 1000/ISI. Raster series and min/max decimation (`plots.rs:28,81`) are pure UI.
- Figure reproduction fit: RMSE / max deviation vs book CSV (`tutorial/figure.rs:57-114,177`).
- No cross-correlation, synchrony index or curve fitting (least squares) anywhere in the app; the only regression is the lesson `Slope` curve condition.

### crates/bionet-lesson (how lessons measure results; `src/lib.rs:1-15`)
- Basic metrics `evaluate` (`metrics.rs:40`, defs `:3-10`): spike_count, mean_rate, first_spike_time, isi_cv (**per neuron, then averaged**), v_max.
- Extended `XMetric` (`ext.rs:136-157`, `evaluate_x` `xmetrics.rs:99`): adds isi_mean, spike_time, last_spike_time, active_fraction, trace max/min/mean/first/last/at, frac_in, crossing time/count/period/velocity (interpolated up-crossings `xmetrics.rs:52-63`).
- `XCondition` (`ext.rs:348`): Metric, Ratio, Difference, Reference (trace vs CSV, MaxAbs/Rms, `xmetrics.rs:219`), structure HasProj/PathExists/CountPops (`structure.rs:59`, graph-only, live per edit), Behaviour.
- `CurveCondition` on sweep curves (`ext.rs:605-635`, `evaluate_curve` `xmetrics.rs:255`): CrossingX, FirstAbove, YAt, YMax/YMin, XAtMax, Slope (least squares), Monotonic, MaxDev, ReferenceCurve.
- Behaviour judges (`behaviour.rs:12-27`, `judge` `:174`): TakeTurns `:199`, Coincidence `:243`, Rhythm `:272`, Memory `:289`, Wave `:320`, Brake `:365`, Learn `:386`; topology-role matching + spike tests, verdict text in student words. Called from `check.rs:225`.
- Grading `check_with` (`check.rs:358`) used by app `lesson/run.rs:1029`, `lesson/live.rs:62`, `lesson/plan.rs:615`. Run plans (`plan.rs`), probe decimation (`sampling.rs`), reference CSV (`refdata.rs`).

### crates/bionet-dsl
Compiler only: lexer/parser/units/dimension check/whitelist/lowering `.bn` -> `ComponentIr` (`src/lib.rs:1`, `lower.rs`, `dims.rs`, `units.rs`). No numerical algorithms. Julia depends on it indirectly: generated components go IR -> Rust `bionet-codegen-julia` CLI (`engine-julia/src/loader.jl:20-29`).

**Inconsistency to fix before porting:** three CV-of-ISI definitions (pooled: `bionet-analysis/src/spikes.rs:84`, `bionet-host/src/summary.rs:1-5`; per-neuron averaged: `bionet-lesson/src/metrics.rs:7`) and three rate definitions (window count, ISI-rate `instruments/sweep.rs:154`, hybrid `canvas.rs:92`). The Julia library should name them distinctly (`cv_pooled`, `cv_mean`; `rate`, `isi_rate`).

## 2. What exists in Julia (engine-julia)
Present: protocol decode/encode (`proto.jl`), server loop (`server.jl:263-352`), builtins lif/poisson/exp_cond/exp_cond_stdp (`registry.jl:68-84`), generated components via codegen (`loader.jl`), build/connectivity (`build.jl:190`, `connect.jl`), stepping (`step.jl:20`), plasticity (`plasticity.jl`), cable (`cable.jl`), probes and projection probes (`probes.jl`, `proj_probes.jl`), checkpoint/seek (`checkpoint.jl`), GPU ext. **No analysis code at all**: grep for isi/psth/rate/cv/fixed point/nullcline/bifurcation/sweep/jacobian in `src/` finds nothing; ISI only appears as test assertions (`test/test_builtin.jl:51-58`). No exports, no in-process user API: everything is reached through the socket server. Protocols and sweeps are host-side (Rust); adaptive_lif, regular_input, single_spike need the Rust codegen binary at runtime.

## 3. Proposed library layout

```
BioNet.jl (umbrella, student API, re-exports)
├─ BioNetEngine      existing core: Registry, build_sim, step, probes, plasticity, cable, checkpoint, server
├─ Models            shelf catalogue: Neuron, TiringNeuron, RandomSpikes, SteadyBeat, OneSpike; link kinds; friendly param names (Push = i_e, Hz <-> per-ms for poisson)
├─ Networks          Network value, add!/excite!/inhibit!/learn!, -> NetworkSpecJ (same as proto Build)
├─ Inputs            push schedules, at!(...) protocol steps (port of host protocol.rs, step_at rule)
├─ Simulate          run(net, ms) -> Run (spikes, traces, weights); in-process, no socket
├─ Measure           spike + trace + crossing metrics (spikes.rs, trace.rs, metrics.rs, xmetrics.rs), PSTH, histograms
├─ Analysis
│   ├─ Sweeps        grid/zip sweeps, f-I, first_above, monotone, curve conditions; threads, reuse compiled kernels
│   ├─ PhasePlane    field, nullclines, fixed points, classify, hybrid trajectories (on generated RHS)
│   └─ Bifurcation   fixed-point scans, Hopf, cycle amplitude, period
├─ Experiments       RunInput/Protocol/Sweep specs (JSON-compatible with bionet-host record.rs/sweep.rs), summaries, CSV export
└─ Checks            Metric/XCondition/CurveCondition evaluation, Reference/RMSE fit, Behaviour judges (7), Verdict text
```
Style for implementers: functional Julia (immutable structs, small pure functions, dispatch on condition/behaviour types), with explicit `@inbounds` kernels for hot loops.

**Move to Julia (canonical, golden-tested against Rust during transition):** all of `bionet-analysis` spikes/trace/sweep/bifurcation; host `summary`, `sweep` expansion and execution, `protocol` timing; lesson metrics, xmetrics, curve conditions, Reference/RMSE, Behaviour judges; analytic LIF rate; figure fit. Rationale: exercises must call the same code the grader uses, and engine-side sweeps avoid one engine process per point.

**Stay in Rust:** DSL compiler and codegen (Julia needs them anyway); lesson file format, validation, structure conditions and build goals (graph checks on every edit, `structure.rs:1-2`); host supervision/replay/limits/hash; UI-only work (raster layout, decimation, live `group_rates`, math layout, instrument figure assembly). Keep the Rust `expr`/`plane` path for interactive phase-plane dragging (no round trip), held equal by the existing parity test; Julia gets its own PhasePlane for scripts. Also keep a thin Rust copy of the basic spike metrics while `bionet-ref` (in-process practice engine) and the mock engine remain, or route lesson grading to Julia once those go.

**Protocol today** (`crates/bionet-proto/src/lib.rs`, v1; `engine-julia/src/proto.jl:151-190`): JSON lines over loopback TCP. Commands Hello, LoadComponent(IR), Build(NetworkSpec), Run{speed}, Pause, Step{steps}, SetParam{pop,name,value}, Probe{pop,state,neurons} (pop may be a projection id), Checkpoint, Seek{step}, Shutdown. Events Ready, ComponentLoaded, Built, Frame{step,t_ms,spikes,probes}, Error, Stats. No request ids, no analysis.

**Additions (bump PROTOCOL_VERSION to 2):**
- `Schedule{changes:[{at_ms,pop,name,value}]}`: engine applies SetParams at `step_at`, replacing host/app slicing (`research/protocol.rs`, `bionet-host/src/protocol.rs`).
- `Sweep{id, spec: SweepSpec, measures, window_from_ms}` -> `SweepProgress{id,done,total}`, `SweepDone{id, points:[{values, summary}]}`; runs in-engine with threads against the already loaded components; keep `bionet_host::run_sweep` as fallback.
- `Measure{id, run: current|sweep id, queries:[XQuery]}` -> `Measured{id, values}`, and `Check{id, conditions:[XCondition|CurveCondition], topology}` -> `Checked{id, reports}` for lesson grading (Behaviour needs the stamped topology).
- Optional `Analyze{id, kind: phase|bifurcation|fi, ...}` for heavy scans (bifurcation with limit-cycle simulation).
- A request `id` on every new command; responses carry it. Rust side: new variants in `bionet-proto`, typed calls in `bionet-host` client, the app's instrument backends switch from local compute to these replies.

## 4. Student-facing API (sketch)

Names follow the shelf (`bionet-app/src/palette.rs:577-583`): Neuron = bionet.lif, Tiring neuron = adaptive_lif, Random spikes = poisson, Steady beat = regular_input, One spike = single_spike; Excite/Inhibit = exp_cond (e_rev 0 / -80 mV, `defaults.rs:88-93`), Learn = exp_cond_stdp; Push = i_e (`inspector.rs:389`). Times in ms, rates in spikes per second.

**1. One neuron with a push**
```julia
using BioNet
net = Network()
n = add!(net, Neuron("cell"; push = 400))      # pA
at!(net, 300, n, push = 0)                      # stop pushing at 300 ms
r = run(net, 500)
rate(r, n, from = 0, to = 300)                  # spikes per second
first_spike(r, n), isi_cv(r, n)
plot(voltage(r, n))
fi = sweep(net, n, :push, 0:50:800; measure = rate, ms = 500)
first_above(fi, 0)                              # smallest push that makes it fire
```

**2. Two neurons taking turns**
```julia
net = Network(seed = 1)
a = add!(net, TiringNeuron("left";  push = 500))
b = add!(net, TiringNeuron("right"; push = 500))
inhibit!(net, a => b; strength = 3)
inhibit!(net, b => a; strength = 3)
r = run(net, 3000)
raster(r)
check(r, TakeTurns())       # Verdict: passed, or what is missing in plain words
```

**3. A learning link**
```julia
net = Network(seed = 7)
rain = add!(net, RandomSpikes("rain"; rate = 20))
beat = add!(net, SteadyBeat("teacher"; rate = 10))
n    = add!(net, Neuron("cell"))
excite!(net, beat => n; strength = 4)
l = learn!(net, rain => n; strength = 0.5)
r = run(net, 10_000)
w = weight(r, l)            # trace of the link strength
w[end] > w[1]
check(r, Learn())
```
The same calls back exercise code tasks: a task supplies a starter `net`, the student edits it, and the grader runs `check(r, conditions...)` from the `Checks` module, the same code the app uses through `Check{}`.
