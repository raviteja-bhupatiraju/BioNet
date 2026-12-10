# Lane L-harness: book verification harness and analysis library

Status: plan + implementation record. Spec: `docs/plans/book-gap.md` §5 (L-harness), §7.1, Appendix A/B, rulings D1–D10.
Owned paths: `crates/bionet-analysis/**`, `crates/bionet-book-check/**`, `book/**`, `docs/NEEDS.md` (my section), this file.

**Content lanes: sections 1 and 2 are the published contract (schema v0 and the `bionet-analysis` API). They are frozen for wave 1; additions only.**

---

## 1. Book fields in `example.json` (schema v0, final semantics)

A book example lives in `examples/book_chNN_<topic>/` with the usual `network.json`, `view.json` and `example.json`. `example.json` keeps every v1 field (`schema`, `title`, `one_line`, `difficulty`, `tags`, `what_to_watch`, `try_this`, `expected`) and adds exactly two top-level keys, `book` and `book_checks` (the two keys main's `bionet-content` passes through). Runs and sweeps live **inside** `book` (`book.runs`, `book.sweeps`). The JSON Schema is `book/schema/book_checks.v0.json`. (The checker also accepts legacy top-level `book_runs`/`book_sweeps`, but do not write them: `bionet-content` rejects them.)

```json
"book": {"items": ["2.14", "2.16"], "figures": ["2.14"], "tables": ["2.2"], "pages": [69, 70],
         "engine": "julia", "overlay": "book/reference/out/table2_2_rs_dt0p01.csv",
         "runs": [{"label": "dt=1", "dt_ms": 1.0}, {"label": "dt=0.01", "dt_ms": 0.01}],
         "sweeps": [{"id": "fI", "run": 0, "node": "cell", "name": "i_e", "values": [100, 200, 300]}]},
"book_checks": [ { "metric": "spike_times", "run": 1, "pop": "rs", "expect": [200.05, 347.85], "tol_ms": 0.02 } ]
```

### 1.1 `book` (required for a book example)
| key | type | meaning |
|---|---|---|
| `items` | `[string]`, ≥1 | Appendix-A ids this example covers (`"2.14"`). Every check counts for these items unless it lists its own. |
| `figures`, `tables` | `[string]` | Book figure/table numbers (`"2.12"`). Informational. |
| `pages` | `[int]` | Printed = PDF page numbers. |
| `engine` | `"julia"` | Only value in v0. |
| `overlay` | string | Optional repo-relative CSV under `book/reference/out/` for L-instruments figure overlays. |
| `runs` | `[run]` | §1.2 |
| `sweeps` | `[sweep]` | §1.3 |

### 1.2 `book.runs` (optional; default = one run with the document as is)
Each entry: `label` (string), `dt_ms` (overrides `sim.dt_ms`), `duration_ms` (overrides `protocol.duration_ms`), `seed` (u64), `params`: `[{"node": id, "name": p, "value": x}]` applied to the built `NetworkSpec` before `Build` (population param, or projection param; for a projection, name `"weight"` sets `ProjSpec.weight`, `"delay_ms"` sets the delay). All optional. Run index = position (0-based).
- Steps per run: `round(duration_ms / dt_ms)`.
- Document `protocol.steps` (`set_param` at `at_ms`) apply to every run: the checker runs `k = round_ties_away(at_ms/dt)` steps, then sends `SetParam` (same rule as L-host, D5). The new value first affects the frame with `step = k+1`.
- Every run starts with a fresh `Build`.

### 1.3 `book.sweeps` (optional)
`{"id", "run" (base run, default 0), "node", "name", "values": [..]}` or `"range": [lo, hi, n]` (n ≥ 2 evenly spaced, inclusive) instead of `values`. Each value is one extra run = base run + that parameter override (applied after the run's `params`). Only `sweep` checks read sweep runs.

### 1.4 `book_checks`
Common keys: `metric` (required), `run` (default 0), `items` (optional, overrides `book.items` for this check), `note`.

**Selectors**
- Spike metrics: `pop` (required), `neuron` (one index) or `neurons` (list; default all neurons of the population), `window_ms: [t0, t1]` half-open `[t0, t1)` on event time. Omitted = the whole run. A window whose end is at or beyond the run end (`t1 >= duration - dt/2`) also includes the last step (t = duration), so `[0, duration]` means the whole run.
- Probe metrics: `probe: "<pop>.<state>"` or `"<pop>.<state>[i]"`, `i` = neuron index in the population (default 0). The checker sends the `Probe` commands itself (union per pop/state); examples need no probe instruments for checks. Projection probes `"<proj>.w"` follow D2 (skipped with a clear message until the engine supports them).

**Time conventions** (engine frame convention, julia-engine D6/D9): `Frame{step k}` has `t = k·dt`. A spike is timed at the end of the step in which it occurred (`t = k·dt`); probe samples are taken at the end of each step (no sample at t = 0). **The book times a spike at the start of its step** (`t − dt`): Table 2.2 is reproduced exactly by the Jacobi Euler update with that convention (see `book/reference/out/table2_2_spikes.csv`, columns `t_end_ms` and `t_book_ms`). With book numbers as `expect`, either add `dt` or choose `tol_ms ≥ dt`.

**Expectations** (exactly one family per scalar check; inclusive bounds):
`"approx": x` with `"tol": abs` or `"rel_tol": r` · `"between": [lo, hi]` · any of `"ge"`, `"gt"`, `"le"`, `"lt"` · `"max_abs": m` (\|x\| ≤ m; natural for `trace_diff`) · `"undefined": true` (passes only if the metric is undefined, e.g. no spike). Several bounds may be combined; all must hold. Every expectation except `undefined` fails on an undefined metric.

**Metrics**
| metric | selector | value | notes |
|---|---|---|---|
| `spike_count` | pop | total spikes of the selected neurons in the window | |
| `rate_hz` | pop | count / (n_neurons · window length in s); an open-ended window ends at the run end | a count rate, not 1/ISI (use `isi_mean` for that) |
| `spike_times` | pop + single neuron | list of spike times in the window | `expect: [..]` + `tol_ms`: passes iff same length and every \|Δ\| ≤ tol_ms |
| `first_spike_ms` | pop | earliest spike time in the window | undefined if none |
| `isi_mean` | pop | mean ISI (ms), ISIs pooled over neurons, both spikes in the window | undefined if no ISI |
| `isi_cv` | pop | std/mean of pooled ISIs (population std, n) | undefined if < 2 ISIs |
| `probe_at` | probe | value at `t_ms` (linear interpolation between samples; exact at a sample) | |
| `probe_max`, `probe_min`, `probe_mean` | probe | over samples with t in the window | |
| `crossing_count` | probe + `level` | upward crossings (`y[k-1] < level <= y[k]`) in the window | |
| `crossing_time` | probe + `level` | first upward crossing time, linearly interpolated | `nth` (1-based, default 1) |
| `crossing_velocity` | `probes: [a, b]` + `level` + `distance_mm` | `distance_mm / (t_b − t_a)` in mm/ms (first crossings in the window) | |
| `trace_diff` | `probes: [a, b]` | max \|a − b\| over common samples in the window | |
| `reference_trace` | probe + `csv` | max \|sim − ref\| at the CSV times inside the window (sim interpolated) | `csv` repo-relative; `time_column` (default first column), `column` (default second); `t_offset_ms` (added to CSV times, default 0); expectation `max_abs` (and/or `rms`) |
| `ratio`, `difference` | `a`, `b`: inner metric objects (any scalar metric above without expectation) | a/b, a−b | |
| `sweep` | `sweep` id + `of`: inner scalar metric | one value per sweep point | `expect: [..]` + `tol`/`rel_tol` pointwise, or `monotone: "increasing"\|"nondecreasing"\|"decreasing"`, or `first_above: {"level": x, "between": [lo, hi]}` (first sweep value whose metric > level, e.g. rheobase) |
| `run_error` | run | engine error code of the run | `code: "nonfinite_state"`; passes iff the run stopped with that code. Without a `run_error` check, an engine error fails every check of that run. Other checks of a run with an expected error use the frames before the error. |
| `weight_mean` | `proj` | mean of probed `"<proj>.w"` (D2) | skipped until the engine answers projection probes |

Check status: `pass`, `fail`, `skipped` (reason, e.g. D2 not available), `error` (cannot evaluate: unknown pop/probe, bad CSV, missing run).

### 1.5 The v1 `expected` block
Still evaluated on run 0 (counts over the whole run, exact counts, relations; `weights` are skipped until D2). `engines` must be `"julia"` for book examples.

### 1.6 Lessons
`lessons/1N_book_*/lesson.json` (N = 0..9) are parsed with `bionet-lesson` (schema 1), run on Julia step by step (`network_for_step` with the step's `solution` or guided values, `probe_commands`, `SimResults::from_frames`) and graded with `bionet_lesson::check`. Lesson components are taken from `components/*.bn` by id.

---

## 2. `bionet-analysis` API (pure Rust; deps: `bionet-core`, `serde`)

```rust
// expr: IR expression evaluator, identical semantics to codegen (bionet-codegen-julia emit.rs/module.rs)
pub trait Scope { fn get(&self, name: &str) -> Option<f64>; }      // impl for HashMap/BTreeMap<String,f64>, FnScope(closure)
pub fn eval(e: &Expr, s: &dyn Scope) -> Result<f64, EvalError>;
pub fn eval_cond(c: &Cond, s: &dyn Scope) -> Result<bool, EvalError>;
pub fn diff(e: &Expr, var: &str) -> Expr;          // symbolic d/dvar; piecewise functions differentiate branchwise
pub fn simplify(e: &Expr) -> Expr;                 // constant folding, 0/1 identities
pub enum EvalError { UnknownVar(String), UnknownFunction(String), Arity { name: String, expected: usize, got: usize } }
```
Semantics: `heaviside(x) = x >= 0 ? 1 : 0`; `sigmoid(x) = 1/(1+exp(-x))`; `ln` natural log; `clamp(x, lo, hi)` = Julia `clamp`; `min`/`max` propagate NaN (Julia); `pow(a, b)`/`a^b` with a literal integral exponent |k| ≤ 16 is an integer power (`powi`), otherwise `powf`. Domain errors give NaN (Julia throws). `If(c, a, b)` evaluates only the taken branch.

```rust
// model: a component as an ODE system x' = f(t, x)
pub struct OdeModel { /* ir, params (defaults), inputs (0), states, rhs */ }
impl OdeModel {
    pub fn new(ir: &ComponentIr) -> OdeModel;
    pub fn set_param(&mut self, name: &str, v: f64) -> Result<(), ModelError>;
    pub fn set_input(&mut self, port: &str, v: f64) -> Result<(), ModelError>;
    pub fn states(&self) -> &[String];
    pub fn state_index(&self, name: &str) -> Option<usize>;
    pub fn initial_state(&self) -> Result<Vec<f64>, EvalError>;      // StateDecl.init in declaration order
    pub fn rhs(&self, t: f64, x: &[f64]) -> Result<Vec<f64>, EvalError>;   // 0 for states without an ODE
    pub fn rhs_expr(&self, state: &str) -> Option<&Expr>;
    pub fn jacobian(&self, t: f64, x: &[f64]) -> Result<Vec<Vec<f64>>, EvalError>;  // symbolic
}
pub fn rk4(m: &OdeModel, x0: &[f64], t0: f64, dt: f64, steps: usize, every: usize) -> Result<Trajectory, EvalError>;
pub struct Trajectory { pub t: Vec<f64>, pub x: Vec<Vec<f64>> }   // x[k] = state vector at t[k]

// plane: 2-D phase-plane tools on two states of a model (others frozen at given values)
pub struct Plane { /* model, ix, iy, base state, t */ }
impl Plane {
    pub fn new(m: OdeModel, x: &str, y: &str) -> Result<Plane, ModelError>;   // base = initial_state
    pub fn with_base(self, base: Vec<f64>) -> Plane;
    pub fn f(&self, x: f64, y: f64) -> Result<(f64, f64), EvalError>;
    pub fn vector_field(&self, xr: (f64, f64), yr: (f64, f64), nx: usize, ny: usize) -> Result<Vec<FieldSample>, EvalError>;
    pub fn nullclines(&self, xr: (f64, f64), yr: (f64, f64), nx: usize, ny: usize) -> Result<Nullclines, EvalError>; // marching squares
    pub fn jacobian(&self, x: f64, y: f64) -> Result<[[f64; 2]; 2], EvalError>;        // symbolic
    pub fn jacobian_fd(&self, x: f64, y: f64, h: f64) -> Result<[[f64; 2]; 2], EvalError>;
    pub fn fixed_points(&self, xr: (f64, f64), yr: (f64, f64), seeds: usize) -> Vec<FixedPoint>; // Newton from a seeds×seeds grid, dedup
    pub fn fixed_point_at(&self, x: f64, y: f64) -> Result<FixedPoint, EvalError>;
}
pub struct FieldSample { pub x: f64, pub y: f64, pub dx: f64, pub dy: f64 }
pub struct Nullclines { pub x_null: Vec<Vec<(f64, f64)>>, pub y_null: Vec<Vec<(f64, f64)>> }  // polylines where dx/dt = 0, dy/dt = 0
pub struct FixedPoint { pub x: f64, pub y: f64, pub jacobian: [[f64; 2]; 2], pub trace: f64, pub det: f64,
                        pub eigenvalues: [(f64, f64); 2], pub kind: FixedPointKind }
impl FixedPoint { pub fn readout(&self) -> String }   // "unstable spiral (τ = 0.268, Δ = 0.857)"
pub enum FixedPointKind { Saddle, StableNode, UnstableNode, StableSpiral, UnstableSpiral, Center,
                          StableStar, UnstableStar, StableDegenerateNode, UnstableDegenerateNode, NonIsolated }
pub fn classify(j: &[[f64; 2]; 2]) -> FixedPointKind;   // book §7.3.1; Display = "unstable spiral" etc.
pub fn eigen2(j: &[[f64; 2]; 2]) -> [(f64, f64); 2];    // (re, im), sorted by re descending

// bifurcation
pub struct BifPoint { pub value: f64, pub fixed_points: Vec<FixedPoint>, pub amplitude: Option<f64> }
pub fn scan_fixed_points(m: &OdeModel, param: &str, values: &[f64], x: &str, y: &str, xr: (f64,f64), yr: (f64,f64)) -> Result<Vec<BifPoint>, ModelError>;
pub fn hopf_crossings(scan: &[BifPoint]) -> Vec<f64>;    // parameter values (linear interpolation) where a fixed point's trace changes sign with det > 0
pub fn limit_cycle_amplitude(m: &OdeModel, state: &str, dt: f64, t_transient: f64, t_measure: f64) -> Result<f64, EvalError>; // max−min after transient (RK4)

// spikes: spike lists are (neuron, t_ms)
pub fn spike_count(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> usize;
pub fn spike_times(sp: &[(u32, f64)], neuron: u32, w: Window) -> Vec<f64>;
pub fn rate_hz(sp: &[(u32, f64)], neurons: &[u32], w: Window) -> f64;
pub fn isis(sp: &[(u32, f64)], neurons: Option<&[u32]>, w: Window) -> Vec<f64>;
pub fn isi_mean(..) -> Option<f64>;  pub fn isi_cv(..) -> Option<f64>;  pub fn first_spike(..) -> Option<f64>;
pub fn psth(sp: &[(u32, f64)], n_trials_or_neurons: usize, w: Window, bin_ms: f64) -> Histogram;  // rate in Hz per bin
pub fn histogram(values: &[f64], lo: f64, hi: f64, bins: usize) -> Histogram;
pub struct Window { pub t0: f64, pub t1: f64 }     // half-open [t0, t1)
pub struct Histogram { pub edges: Vec<f64>, pub counts: Vec<f64> }

// trace: one probed signal
pub struct Trace { pub t: Vec<f64>, pub y: Vec<f64> }
impl Trace { pub fn value_at(&self, t: f64) -> Option<f64>; pub fn window(&self, w: Window) -> Trace;
             pub fn max/min/mean(&self) -> Option<f64>; pub fn crossings_up(&self, level: f64) -> Vec<f64>; }
pub fn conduction_velocity(t_a: f64, t_b: f64, distance_mm: f64) -> f64;
pub fn compare_to_reference(sim: &Trace, reference: &Trace, w: Window) -> Option<TraceDiff>;  // TraceDiff { max_abs, rms, n }

// sweep
pub struct SweepTable { pub param: String, pub rows: Vec<(f64, Option<f64>)> }
pub fn fi_curve(values: &[f64], spikes: &[Vec<(u32, f64)>], neuron: u32, w: Window) -> SweepTable;
pub fn first_above(t: &SweepTable, level: f64) -> Option<f64>;
pub fn monotone(t: &SweepTable, kind: Monotone) -> bool;

// csv: minimal numeric CSV (header row, comma separated)
pub struct Csv { pub header: Vec<String>, pub rows: Vec<Vec<f64>> }
impl Csv { pub fn parse(s: &str) -> Result<Csv, String>; pub fn column(&self, name: &str) -> Option<Vec<f64>>; pub fn to_string(&self) -> String; }
```

---

## 3. `bionet-book-check` (crate + binary)

Deps: `bionet-core`, `bionet-proto`, `bionet-host`, `bionet-dsl`, `bionet-doc`, `bionet-lesson`, `bionet-analysis`, `serde`, `serde_json`. It does **not** use `bionet-content` (its `ExampleMeta` has `deny_unknown_fields` and fixed slug/stem lists, so it cannot load book examples; see NEEDS).

Modules:
- `schema`: serde types of §1 (`BookMeta`, `BookRun`, `BookSweep`, `BookCheck` with `deny_unknown_fields` so typos fail), plus a lenient copy of the v1 `Expected` block. `example.json` itself is read leniently (unknown top-level keys ignored).
- `library`: compiles every `components/*.bn` with `bionet_dsl::compile`; a file that fails is recorded (name + rendered diagnostics), not fatal.
- `discover`: book examples = `examples/*/example.json` with a `book` key; legacy examples (no `book`) with `--all`; lessons = `lessons/1[0-9]_book_*`.
- `plan`: per example and run: `NetworkSpec` (doc compile, dt/duration/seed/params overrides), component IRs (sorted), probe set (document probe instruments ∪ probes referenced by checks), protocol `SetParam` schedule by step, step count. A missing component id (not in the library or failed to compile) makes the example `error` with `missing components: book.x (not in components/), book.y (components/y.bn failed to compile: ...)`.
- `session`: drives any `EngineClient`. Sequence per run: `LoadComponent` (each id once per engine process; cached), `Build`, `Probe`s, then `Step` in chunks (≤ 1000) cut at protocol boundaries with `SetParam` in between. Frames are collected from the event stream only (the `request` reply is a duplicate). Engine `Error` on `Step` ends the run with that code (`run_error`). `Restarted`/`EngineLost` during a run: the run is retried once from scratch. Output `RunData { dt_ms, steps, spikes: BTreeMap<pop, Vec<(u32, f64)>>, probes: BTreeMap<"pop.state", (neurons, Vec<Vec<f32>>)>, error: Option<(code, msg)> }`.
- `checks`: evaluates `BookCheck` on `RunData` (and sweep runs) with `bionet-analysis`; the legacy `expected` block likewise.
- `lessons`: runs book lessons through `bionet-lesson`.
- `report`: JSON report, format `bionet-book-report/0`: summary, per example (status, items, runs with dt/steps/wall_ms/error, checks with metric/status/measured/expected/message, expected-block results), per lesson, and an item index `items: {"2.14": {status, examples, checks, failed}}` (item status = fail if any check for it fails, else pass if any passed, else skipped). Also a one-line-per-example human summary on stdout.
- `main`: `bionet-book-check [--root DIR] [--only SLUG]... [--all] [--no-lessons] [--report PATH] [--engine-program P] [--engine-arg A]... [--codegen PATH] [--chunk N] [--quiet]`. Engine defaults as `bionet-cli` (`$BIONET_JULIA` or `julia`, `--startup-file=no --project=engine-julia engine-julia/src/main.jl`, cwd = root, codegen next to the executable or `$BIONET_CODEGEN_JULIA`). Exit: 0 all pass/skipped, 1 some check failed or errored, 2 usage, 3 input, 4 engine startup.

One engine process serves all examples (Julia startup is the slow part).

## 4. Reference implementations (`book/reference`)

Python 3 + numpy, one script per chapter, each a faithful transcription of the book listing (line references in comments), writing CSVs to `book/reference/out/` (committed). `run_all.py` regenerates everything; `test_reference.py` asserts the acceptance numbers (plain `assert`, runs in seconds).

| script | listings | outputs (`book/reference/out/`) |
|---|---|---|
| `ch2_if_izh.py` | Fig 2.10 (IF, exp. Euler), Fig 2.11 (FE vs EE vs exact, V_th 0.9), Fig 2.12/2.13 (RS 85, IB 550, CH 600 pA; Gauss-Seidel FE of the listing), Table 2.2 (RS 70 pA, dt 1 and 0.01; Jacobi and Gauss-Seidel) | `fig2_10.csv`, `fig2_11.csv`, `fig2_11_spikes.csv`, `fig2_12_{rs,ib,ch}.csv`, `fig2_12_spikes.csv`, `table2_2_rs_dt1.csv`, `table2_2_rs_dt0p01.csv` (0.1 ms resolution), `table2_2_spikes.csv` |
| `ch4_hh.py` | Figs 4.11/4.12 (MATLAB staggered exp. Euler, dt 0.02), Fig 4.4 (100 µA/cm² × 0.1 ms at 0.5 ms), Fig 4.10 counts, Nernst (Table 4.1), rest gates, type II f-I sweep | `fig4_11.csv` (2.3 µA/cm², full resolution, columns t_ms, v, i_inj, g_na, g_k, m, h, n), `fig4_11_6p3.csv`, `fig4_4.csv`, `fig4_10_counts.csv`, `hh_fi_curve.csv`, `nernst.csv`, `hh_rest_gates.csv` |
| `ch5_cable.py` | Fig 5.7 (FE heat), Figs 5.11/5.18/5.19 (θ method: CN, BE), Table 5.1 (errors vs the time-exact semi-discrete solution and vs the Fourier series), Fig 5.20 (two constant sources; FE stability 0.0062 vs 0.00625), Fig 5.21 (α input), Figs 5.22–5.24 (AP propagation, literal bookkeeping) | `fig5_5_dt0p0012.csv`, `fig5_5_dt0p0013.csv`, `fig5_10_{cn,be}_dt{0p0012,0p0025}.csv`, `table5_1.csv`, `fig5_12.csv`, `fig5_14.csv`, `fig5_14_snapshots.csv`, `fig5_16.csv` (t, x, v every 0.1 ms) |
| `ch6_compartments.py` | Fig 6.19 (= Fig 5.21 in compartment form), Fig 6.20 (= Fig 5.22), Fig 6.17 Hines solver vs dense solve, Fig 6.15 branched passive (Figs 6.21–6.22, Dirichlet and sealed) | `fig6_19.csv`, `fig6_20.csv`, `fig6_15_dirichlet.csv`, `fig6_15_sealed.csv`, `hines_check.csv` |
| `ch7_dynamics.py` | RK4 (dt 0.01): linear oscillator, van der Pol c = 3, FHN at I = −0.4 and 0, FHN slow ramp (Fig 7.7a), Lotka-Volterra, Lorenz; fixed points, τ, Δ, Hopf point | `fig7_1.csv` … `fig7_4.csv`, `fig7_7a.csv`, `ch7_lotka.csv`, `ch7_lorenz.csv`, `ch7_numbers.csv` |

Not done (phase 2, before L-ch56 needs them): the myelinated axon of Fig 6.10 (Tables 6.1/6.2) and the soma + dendrite + axon neuron of §6.12. Book-listing errata found while transcribing are listed in each script's docstring (Fig 5.18 `A[20,20]`, Fig 6.17 back substitution, Fig 6.22 diagonals, undefined `alphaFun`).

CSV format: header row, comma separated, first column time in the listing's units (`t_ms` for neuron models, book time units for chapter 7, seconds for Figs 2.10/2.11). Spike and summary tables may have a leading text column; trace CSVs used by `reference_trace` are all-numeric. Each file stays under 1 MB (3.4 MB total).

## 5. Tests and acceptance mapping

| Acceptance | Test |
|---|---|
| A1 reference numbers (Table 2.2, Fig 4.10, Nernst, FE heat 0.0012/0.0013) | `book/reference/test_reference.py` |
| A2 Van der Pol J(0) eigenvalues 2.618/0.382 "unstable node"; FHN I=0 (1.199, −0.624) "stable spiral"; I=−0.4 (0.907, −0.258) "unstable spiral" | `bionet-analysis` tests on IRs compiled from `.bn` text inside the test (L-ch7's files are not required) |
| A2 IR evaluator = codegen on the 21 components × 1000 random points, 1e-12 rel. | `bionet-analysis` test `codegen_parity`: emits every ODE rhs, init, condition and effect expression with codegen's own printer (`bionet_codegen_julia::emit`) into a Julia script with Rust-evaluated values; runs `julia` when `BIONET_JULIA` is set (dn1), otherwise only builds the script. Plus a Rust-only check of the evaluator on every expression (finite where expected). |
| A3 checker on the 19 legacy examples (`--all`), headless on dn1 < 10 min, clear missing-component report | run on dn1 with the Julia engine; unit tests with a scripted fake `EngineClient` for session slicing, frame collection, errors, and every metric |

Rust tests run on dn1 only (`dn1-build check`, nextest in `~/code/targets/BioNet-book-harness-test`). Test layout: one `tests/suite` binary per crate plus unit tests.

## 6. Decisions and deviations from book-gap.md
1. **`example.json` keys.** §7.1 assumed `ExampleMeta` ignores extra fields; it had `deny_unknown_fields`. The coordinator amended main's `bionet-content` to pass `book` and `book_checks` through as JSON values (plus `book_*` slugs, `book.*` components, extra tags, and V7 now allows protocol steps in examples with a `book` key). Therefore §7.1's top-level `book_runs` moved to `book.runs` (and sweeps to `book.sweeps`). Typed structs live in `bionet-book-check::schema`.
2. Probe `[i]` means neuron index in the population, not position in a probe list.
3. `crossing_velocity` needs an explicit `distance_mm` (the harness does not know cable geometry).
4. Added metrics beyond §7.1: `crossing_count`, `crossing_time`, `trace_diff`, `ratio`, `difference`, `sweep`, `run_error`, `weight_mean`, `probe_min`, `probe_mean`, plus `book.sweeps`, run `params` and the `max_abs` bound. Needed by the acceptance lists of L-ch2/L-ch3syn/L-ch4 (FE vs EE difference, shunting ratio, diverging Euler, rheobase).
5. Weight checks wait for D2 (L-plasticity); they report `skipped` rather than fail.
6. The Julia side needs no new Julia code: the checker drives the existing engine through `bionet-host`. The only Julia written by this lane is the generated codegen-parity script.
7. **Book numbers corrected by the references** (for the lanes that own the acceptance bands):
   - Table 2.2 is the Jacobi update with spikes timed at the start of their step; the Gauss-Seidel order of the Fig 2.13 listing does not reproduce it.
   - Fig 5.16 velocity: the APs reach 1 mm at 2.41 ms and 2 mm at 4.39 ms, so the velocity is 0.505 mm/ms. "1 mm per 2.5 ms" is the time from initiation, which includes start-up. book-gap's 0.40 ± 0.04 for L-cable should become 0.505 ± 0.03, or arrival times 2.41/4.39 ± 0.1 ms.
   - Table 5.1 order checks: at Δx = 0.05 the spatial error (≈1.1e-3) dominates the error against the Fourier series, so the "halving Δt" ratios only show against the time-exact semi-discrete solution (FE/BE 2.0–2.2, CN 4.0). `table5_1.csv` has both.
   - FHN slow ramp (0.0005 per time unit): the oscillation starts at I ≈ −0.459 (slow passage through the Hopf point at −0.3465). That is outside L-ch7's band [−0.45, −0.33].
   - Nernst E_K = −75.98 mV (the book prints −75.9).

## 7. Results (2026-11-13)
- `bionet-analysis`: 17 tests pass on dn1. These include the chapter 7 numbers (van der Pol, FHN fixed points and readout "unstable spiral (τ = 0.268, Δ = 0.857)", period 11.23, Hopf −0.3465, nullclines) and codegen parity: every expression of the 21 library components × 1000 points agrees with the Julia printer's code to 1e-12 (Julia half run with `BIONET_JULIA` set). The symbolic Jacobian also matches finite differences.
- `bionet-book-check`: unit tests plus the suite (scripted fake engine: step slicing at protocol times, engine errors, every metric family, sweeps, expected block, missing components, schema typos, schema-file consistency) pass.
- Julia engine on dn1: `bionet-book-check --all` passes all 19 legacy examples (including the exact counts of the builtin-only examples) in 24 s. On main's merged book content (26 examples, 3 lessons): every lesson and every example passes except one band error in `book_ch04_rheobase`, reported to the coordinator.
- `book/reference/test_reference.py`: 36/36 checks.
- Commands: `dn1-build check`; on dn1, `cargo nextest run -p bionet-analysis -p bionet-book-check` with `BIONET_JULIA=$HOME/.juliaup/bin/julia`; `cargo build -p bionet-book-check -p bionet-codegen-julia && target/debug/bionet-book-check [--all] --report r.json` from the repository root; `python3 book/reference/test_reference.py`.
