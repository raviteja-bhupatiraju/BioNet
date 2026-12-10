# Plan: lane L-lessonfmt — lesson format extensions and Julia-side checking (D9)

Status: plan, then executed in the same lane. Author: L-lessonfmt agent, 2026-11-13.
Spec: docs/plans/book-gap.md §3 (D5, D9), §5 (L-lessonfmt), §6, §7; NEEDS S2–S5; library.md §4–6
(schema 1 and codes L0xx–L4xx); learn.md §5 (optional fields already merged).

Owned paths: `crates/bionet-lesson/**`, `crates/bionet-lessons-check/**`, `docs/NEEDS.md` (append
only), this file. Nothing else is edited.

## 0. Goal in one paragraph
Lessons and tutorials must be able to drive the book's experiments: change projection parameters
(S2), change parameters at a time inside a run (S4, D5), measure weights, minima, means, crossings
and periods (S3a/b), compare two measurements (S3c), sweep a parameter and grade the resulting curve
(rheobase, f-I, bifurcation), declare which instruments and plots a step shows (with figure overlays
from reference CSVs), cite equations of components, override `dt` per step, and say that a lesson
needs the Julia engine so that `bionet-book-check` (lane L-harness) checks it instead of
`bionet-lessons-check`. Everything is an **optional schema-1 field**; the seven existing lessons
parse, validate, grade and re-serialise byte-for-byte as before.

## 1. Decisions

**D-F1 Compatibility boundary (found in the code, not negotiable).** `bionet-app` (not owned) uses
these types in ways that break if they change, so they are **frozen**:
- struct literals: `ParamSet`, `MetricQuery`, `Condition`, `ProbeSpec`;
- exhaustive `match`: `Metric`, `Test`, `StepBody` (all six variants), `Answer`;
- destructuring without `..`: `StepBody::Prediction`, `StepBody::Reflection`, `StepBody::Narrative`.

Therefore no field or variant is added to those. All extensions live in **new fields on `Lesson`,
`Step`, `Controls`, `RecordSpec`, `SimResults`, `LessonResults` and `StepReport`** (never built by
struct literal outside this crate, checked by grep) and in **new types**. New enums are
`#[non_exhaustive]` so later variants do not break downstream matches. Every new field is
`#[serde(default, skip_serializing_if = ...)]`, so old files parse and serialise unchanged.
`deny_unknown_fields` stays on every struct, so a typo in a new field still fails.

**D-F2 `LESSON_SCHEMA_VERSION` stays 1.**

**D-F3 Semantic vs display features.** `Lesson::features()` returns the set of extensions a lesson
uses. `Feature::is_semantic()` is true for those a runner must implement or the grading is wrong
(`engine_julia`, `step_dt`, `proj_params`, `proj_probes`, `protocol`, `extra_conditions`, `sweep`)
and false for display-only ones (`instruments`, `equations`, `book`). A runner that lacks a semantic
feature must refuse the lesson (app: hide or mark "needs a newer BioNet"); it may ignore display
features. `Lesson::unsupported(&supported) -> Vec<Feature>` gives the semantic gap.

**D-F4 `engine`.** Lesson-level `"engine": "any" | "julia"`, default `any` (omitted). `any` means
every component is a BNSS-1 builtin (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`,
`bionet.exp_cond_stdp`) and the lesson must pass on bionet-ref (checked by `bionet-lessons-check`
for 02–06). `julia` means the lesson needs generated or native-Julia components; it is checked by
`bionet-book-check` on the Julia engine and the app must not fall back to bionet-ref. Rule L013
rejects `any` with a non-builtin component. `engine` speaks only about components; what the runner
must implement is D-F3.

**D-F5 Projection parameters (S2).** New, parallel types with `proj` instead of `pop`:
`ProjParamRef`, `ProjParamControl`, `ProjParamSet`, `ProjParamExpect`. Fields:
`Controls.proj_visible`, `Controls.proj_changeable`, `Step.proj_setup`, `Step.expect_proj`
(manipulation only), `Step.proj_solution` (manipulation and challenge). The name `weight` is a
pseudo-parameter for `ProjSpec.weight` (must be finite and ≥ 0); every other name is a synapse
parameter in `ProjSpec.params`, checked against the synapse IR. Order of application in
`network_for_run`: base network → `step.dt_ms` → `setup` → `proj_setup` → learner pop overrides →
learner proj overrides (replace in place, else append). `network_for_step(step, ov)` is kept and
equals `network_for_run(step, ov, &[])`; for old lessons it is unchanged. L323 (manipulation needs
an expectation) and L328 (challenge needs a knob) are relaxed to count the proj lists too.

**D-F6 Timed protocol (S4, D5).** `Step.protocol: [ProtocolEvent]`, each
`{"at_ms", "pop" | "proj", "name", "value"}`. Semantics are L-host's (book-gap §5 L-host, D5):
the change is applied after exactly `k = round_ties_away(at_ms / dt)` engine steps of the run have
completed, i.e. it governs integration from `t = k·dt` on; nothing is applied early. Events are
non-decreasing in `at_ms`; equal `k` keep file order; `k` must be `< run_steps` (L358). It is
sent as `Command::SetParam{pop: <pop or proj id>, name, value}` (engine-julia's `resolve_param`
already accepts projection ids; bionet-ref does not, which D-F3 handles). The target parameter must
be `live` (L412). Learn-then-test (S4) is a protocol that switches the teacher off plus windows that
measure the test phase.

`Lesson::run_plan(step, &Overrides, point) -> RunPlan` is the **single definition of how to run a
step**, shared by app, harness and tests:
```rust
pub struct Overrides { pub pops: Vec<ParamSet>, pub projs: Vec<ProjParamSet> }
pub struct RunPlan { pub network: NetworkSpec, pub probes: Vec<Command>,
                     pub segments: Vec<Segment>, pub total_steps: u64, pub duration_ms: f64 }
pub struct Segment { pub steps: u64, pub then: Vec<ScheduledSet> }  // run `steps`, then send `then`
pub struct ScheduledSet { pub at_step: u64, pub pop: Option<String>, pub proj: Option<String>,
                          pub name: String, pub value: f64 }       // .command() -> Command::SetParam
```
Runner loop: `Build(plan.network)`, send `plan.probes`, then for each segment `Step{steps}` (skip
when 0) followed by the `then` commands. The runner copies every applied `ScheduledSet` into
`SimResults.applied` and sets `SimResults.dt_ms`/`seed` from `plan.network`; the checker verifies
them (integrity), so a runner that ignores the protocol fails the step instead of passing it wrongly.

**D-F7 Projection probes (D2/A2).** `record.proj_probes: [{"proj", "state", "synapses"}]`. Sent as
`Command::Probe{pop: proj, state, neurons: synapses}`; frame key `"<proj>.<state>"`.
`Lesson::probe_specs()` returns `record.probes` followed by the projection probes as `ProbeSpec`s
(pop = proj id), which is what `SimResults::from_frames` needs; `probe_commands()` now includes
them (unchanged for old lessons). In `SimResults` a projection trace is a `ProbeTrace` whose `pop`
is the projection id and whose `neuron` is the synapse index. A projection id must not equal a
population id when projection probes exist (L209: frame keys would collide). State `w` is always
allowed (A2); any other state must be a state of the synapse component (L410).

**D-F8 Extended metrics and conditions (S3a–c, book checks).** New `XQuery` and `XCondition`
(the frozen `MetricQuery`/`Condition` stay as they are). Used by `Step.extra_conditions` (graded on
manipulation, challenge, checkpoint; appended after the body conditions) and `Step.extra_observe`
(prediction; appended to `observed`). L327/L329 (needs ≥ 1 condition) accept `extra_conditions` or
sweep conditions instead.

`XQuery` (flat JSON):
`{"metric", "pop" | "proj", "neurons"?, "state"?, "window"?, "t_ms"?, "index"?, "level"?,
"distance"?, "ranges"?}`. Exactly one of `pop`/`proj`. `neurons` = neuron indices (pop) or synapse
indices (proj); `None` = all (spike metrics: whole population; trace metrics: every probed trace of
that target and state). `state` defaults to `v` (pop) or `w` (proj). `window` is required except for
`trace_at`. Definitions (window half-open `[a, b)`, absolute ms; "per trace then averaged" means the
mean over the selected traces of the per-trace value, traces with no sample in the window skipped;
undefined = `None`):

| metric | target | value |
|---|---|---|
| `mean_rate`, `spike_count`, `isi_cv`, `first_spike_time` | pop | exactly as the base metrics |
| `isi_mean` | pop | mean of the ISIs pooled over the selected neurons (both spikes in the window); undefined if none |
| `spike_time` | pop | `index`-th (0-based) spike time of the merged sorted spikes of the selection |
| `last_spike_time` | pop | latest spike in the window |
| `active_fraction` | pop | fraction of selected neurons with ≥ 1 spike in the window |
| `trace_max`, `trace_min` | pop/proj | max/min sample over all selected traces in the window |
| `trace_mean` | pop/proj | per trace mean of its samples in the window, then averaged |
| `trace_first`, `trace_last` | pop/proj | per trace first/last sample in the window, then averaged (weights: `trace_last` of `w` = mean final weight) |
| `trace_at` | pop/proj | per trace value at `t_ms` (linear interpolation between samples, exact at a sample; undefined outside the sampled span), averaged |
| `frac_in` | pop/proj | fraction of traces (with a sample in the window) whose last sample lies in any `[lo, hi]` of `ranges` (bimodality) |
| `crossing_time` | pop/proj | exactly one trace: first upward crossing — consecutive samples y[k−1] < `level` ≤ y[k] with t[k] in the window — at the linearly interpolated time |
| `crossing_count` | pop/proj | exactly one trace: number of such upward crossings in the window |
| `crossing_period` | pop/proj | exactly one trace: mean interval between consecutive upward crossings in the window (≥ 2 crossings) |
| `crossing_velocity` | pop/proj | exactly two traces `[a, b]`: `distance / (t_b − t_a)` of their `crossing_time`s; undefined if either is undefined or the times are equal |

Frames stay step-quantised (D10); `trace_at` and crossing times interpolate between samples
exactly like the L-harness `probe_at`/`crossing_time` checks, and `isi_mean` pools ISIs like the
harness, so a lesson condition and a `book_checks` entry with the same name measure the same
number. Trace metrics error with "no probe" if the target/state is not recorded (and L365 rejects
it statically).

`XCondition` (tag `kind`):
- `{"kind":"metric","query":XQuery,"test":Test}`
- `{"kind":"ratio","num":XQuery,"den":XQuery,"test":Test}` → num/den (undefined if either is
  undefined or den = 0) — "A fires at least 3× B" (S3c);
- `{"kind":"difference","a":XQuery,"b":XQuery,"test":Test}` → a − b;
- `{"kind":"reference","trace":TraceRef,"csv","t_col","y_col","window"?,"stat"?,"test"}` →
  `stat` (`max_abs` default, or `rms`) of `trace(t) − ref(t)` over the CSV rows with t in the
  window and inside the trace's time span, the trace linearly interpolated at each row's t;
  undefined if no row is compared. `TraceRef = {"pop"|"proj", "state", "neuron"}`.

**D-F9 Reference data.** CSV paths are repository-relative (forward slashes, no leading `/`, no
`..`, end in `.csv`; L367), normally `book/reference/out/*.csv` (L-harness). Format: optional `#`
comment lines, one header line of column names, then rows of comma-separated numbers. The crate
parses it (`RefTable::parse`). Grading stays pure: `check(lesson, results)` is unchanged and a
`reference` condition without data fails with error "reference data not loaded";
`check_with(lesson, results, &CheckContext)` takes `CheckContext{references: path -> RefTable}`,
built by `CheckContext::load(lesson, repo_root)`.

**D-F10 In-lesson sweeps.** `Step.sweep`:
```json
{"pop": "cell", "name": "i_e",            // or "proj": "...", or neither with name "dt_ms" | "seed"
 "values": [100, 150, 200] | "range": {"from": 100, "to": 400, "n": 13},
 "y": XQuery,
 "label": "f-I curve",                    // optional
 "conditions": [CurveCondition, ...]}
```
Each point is one run of the step (`run_plan(step, ov, Some(i))`: the swept value is applied last,
after learner overrides). Results: `LessonResults.sweeps[step_id] = [SimResults; n]` in point order.
`y` is evaluated on each point; points where `y` is undefined are skipped by every curve measure.
Allowed on prediction (ungraded observation) and on manipulation, challenge and checkpoint (graded;
at least one curve condition, L374). A sweep step has no per-run queries (body `conditions`,
`observe`, `extra_*` must be empty; L372); the swept target must not also be learner-changeable or
in the protocol (L373). 2–200 points, finite, distinct; `seed` values are non-negative integers
(L371). Integrity per point: the usual setup/control/protocol checks plus "the swept value is the
point's value" (pop/proj params, or `SimResults.dt_ms`/`seed`); reported as one condition
"sweep: n points recorded with the right parameters".

`CurveCondition` (tag `kind`, each with a `test`):
- `crossing_x {level}`: first x where y ≥ level, linearly interpolated between the previous point
  and that one (x₀ if the first point already reaches it); undefined if never — rheobase;
- `first_above {level}`: x of the first point with y > level, no interpolation (= L-harness
  `first_above`);
- `y_at {x}`: y at the grid point x (x must be a grid point, L375);
- `y_max`, `y_min`, `x_at_max`;
- `slope {x_from, x_to}`: least-squares slope over points with x in [x_from, x_to] (≥ 2 points);
- `monotonic {direction: "increasing"|"decreasing"}`: number of violations (y_{i+1} < y_i for
  increasing), so the usual test is `{"op":"le","value":0}`;
- `max_dev {expect: [[x, y], ...], relative?: bool}`: max |y(x) − y_exp| (relative: divided by
  |y_exp|, points with y_exp = 0 skipped) over the expected points (x must be grid points) — f-I
  vs closed form;
- `reference_curve {csv, x_col, y_col, relative?}`: as `max_dev` with the CSV linearly interpolated
  at each grid x inside its x span.

`StepReport.sweep = {x: [...], y: [Option<f64>], label}` carries the curve for display.

**D-F11 Instruments and plots.** `Lesson.instruments` (default for every step) and
`Step.instruments` (non-empty replaces the default). `Instrument` (tag `kind`, `#[non_exhaustive]`,
optional `title` on all) names an L-instruments kind; the app maps it to a panel:
- `trace {traces: [TraceSel], overlays}` — time series; `TraceSel = {"pop"|"proj", "state", "neurons"?}`;
- `raster {pops: [..]}`;
- `phase {x: TraceRef, y: TraceRef, nullclines, vector_field, fixed_points (bools, default false), overlays}`
  — nullclines/vector field/fixed points need x and y on the same pop whose component has ODEs for
  both states (L413);
- `space_time {pop, state}` and `profile {pop, state, t_ms: [..]}` (V(x) snapshots; cable);
- `histogram {source: "isi"|"trace_last", "pop"|"proj", state?, bins (1..=1000), window?}`;
- `rate {pops: [..], bin_ms}` (population rate / PSTH);
- `difference {a: TraceRef, b: TraceRef, abs (bool)}`;
- `sweep_curve {overlays}` and `bifurcation {pop, state, window?}` — need the step's sweep (L382).
Every trace an instrument draws must be recorded (L381). `Overlay = {"csv", "x_col", "y_col",
"label", "figure"?}` (figure = book figure id such as "4.11"; path rules L367/L383).

**D-F12 Equations.** `Step.equations: [{"component", "ode"? | "event"?, "caption"?}]` — exactly one
of `ode`/`event` (0-based index into `ComponentIr.odes`/`events`); the component must be listed in
`lesson.components` (L384) and the index in range (L411). `EquationRef::resolve(&[ComponentIr])`
returns the `Ode` or `EventRule`; the app renders it with `bionet_dsl::render::{ode_latex,
event_latex}` (this crate does not depend on bionet-dsl).

**D-F13 Book metadata.** `Lesson.book` and `Step.book`: `{"items": ["2.14"], "figures": ["2.12"],
"pages": [65]}` (Appendix-A item ids `N.M`, figure ids `N.M` with optional letter suffix, pages ≥ 1;
L014). Used by L-harness for its JSON report and by the tutorial for citations.

**D-F14 Step `dt_ms`.** `Step.dt_ms` overrides `network.dt_ms` for that step's runs (Table 2.2 at
dt 1 vs 0.01, Fig. 5.5). `run_steps` uses the effective dt. Finite > 0 (L356) and ≤ every
component's `max_dt_ms` (L414; also for swept `dt_ms` values; the base network is not newly checked,
for strict compatibility). Integrity: if the step sets `dt_ms`, `SimResults.dt_ms` must be present
and equal.

## 2. Serde shapes (exact)
New fields (all `#[serde(default, skip_serializing_if = "<empty>")]`):

| Struct | Field | Type |
|---|---|---|
| `Lesson` | `engine` | `Engine` (`any` default, `julia`) |
| `Lesson` | `book` | `Option<BookRef>` |
| `Lesson` | `instruments` | `Vec<Instrument>` |
| `RecordSpec` | `proj_probes` | `Vec<ProjProbeSpec>` |
| `Controls` | `proj_visible`, `proj_changeable` | `Vec<ProjParamRef>`, `Vec<ProjParamControl>` |
| `Step` | `dt_ms` | `Option<f64>` |
| `Step` | `proj_setup`, `proj_solution` | `Vec<ProjParamSet>` |
| `Step` | `expect_proj` | `Vec<ProjParamExpect>` |
| `Step` | `protocol` | `Vec<ProtocolEvent>` |
| `Step` | `extra_conditions` / `extra_observe` | `Vec<XCondition>` / `Vec<XQuery>` |
| `Step` | `sweep` | `Option<Sweep>` |
| `Step` | `instruments`, `equations`, `book` | `Vec<Instrument>`, `Vec<EquationRef>`, `Option<BookRef>` |
| `SimResults` | `proj_params`, `applied`, `dt_ms`, `seed` | `Vec<ProjParamSet>`, `Vec<ScheduledSet>`, `Option<f64>`, `Option<u64>` |
| `LessonResults` | `sweeps` | `BTreeMap<String, Vec<SimResults>>` |
| `StepReport` | `sweep` | `Option<SweepReport>` |

Example (a Julia book step using most extensions; the full file is
`crates/bionet-lesson/tests/fixtures/book_ext.json`, which validates and is the sample for L-harness):
```json
{"id": "rheobase", "title": "Find the rheobase", "dt_ms": 0.02,
 "proj_setup": [{"proj": "electrode", "name": "weight", "value": 230.0}],
 "protocol": [{"at_ms": 50.0, "pop": "cell", "name": "phi", "value": 3.82}],
 "sweep": {"proj": "electrode", "name": "weight", "range": {"from": 200, "to": 260, "n": 7},
           "y": {"metric": "spike_count", "pop": "cell", "window": {"t_start_ms": 0, "t_end_ms": 100}},
           "conditions": [{"kind": "crossing_x", "level": 1, "test": {"op": "approx", "value": 230, "tol": 11.5}}]},
 "instruments": [{"kind": "sweep_curve", "overlays": [{"csv": "book/reference/out/fig4_10.csv",
                  "x_col": "i", "y_col": "spikes", "label": "book", "figure": "4.10"}]}],
 "equations": [{"component": "book.hh_book", "ode": 0}],
 "book": {"items": ["4.11"], "figures": ["4.10"], "pages": [140]},
 "body": {"type": "checkpoint", "conditions": [], "on_fail": "...", "explanation": "..."}}
```

## 3. Validation codes (new; stable). Existing codes keep their meaning.
Structural (`validate`):

| Code | Rule |
|---|---|
| L013 | `engine: any` but a listed component is not a BNSS-1 builtin |
| L014 | book ref malformed (item/figure id format, page 0, empty entry) |
| L206 | projection probe on an unknown projection |
| L207 | projection probe lists no synapses or more than 4096 |
| L208 | projection probe state empty, or (proj, state) listed twice |
| L209 | projection probes exist and a projection id equals a population id |
| L350 | projection knob (proj_visible/proj_changeable/proj_setup/expect_proj/proj_solution) names an unknown projection |
| L351 | proj_setup sets (proj, name) twice |
| L352 | projection value not finite, or `weight` < 0 |
| L353 | proj_changeable: min/max not finite or min > max, step ≤ 0, or not in proj_visible |
| L354 | expect_proj: not a manipulation, not proj-changeable, outside its range, or tol < 0 |
| L355 | proj_solution: not manipulation/challenge, not proj-changeable, outside range, or duplicate |
| L356 | step dt_ms not finite or ≤ 0 |
| L357 | protocol event: not exactly one of pop/proj, or unknown target |
| L358 | protocol event: at_ms not finite/negative/decreasing, value not finite, or round(at/dt) ≥ run steps |
| L360 | extra_conditions on a non-graded step, or extra_observe on a non-prediction step |
| L361 | XQuery target: not exactly one of pop/proj, or unknown id |
| L362 | XQuery neurons: empty list, or index out of range (pop size) |
| L363 | XQuery window missing (except trace_at) or not 0 ≤ start < end ≤ run length |
| L364 | XQuery metric/target mismatch or missing/invalid metric field (t_ms, index, level, distance, ranges, neuron count) |
| L365 | trace metric without a probe on target.state, or a listed neuron/synapse not probed |
| L367 | reference/overlay CSV path or column malformed |
| L370 | sweep target: not exactly one of pop/proj/global, unknown id, or global name not dt_ms/seed |
| L371 | sweep points: not exactly one of values/range, < 2 or > 200 points, non-finite, duplicate, bad seed/dt values |
| L372 | sweep on a narrative/reflection step, or with per-run queries |
| L373 | swept target also learner-changeable or in the protocol |
| L374 | graded sweep without curve conditions |
| L375 | curve condition malformed (y_at/max_dev x not a grid point, slope with < 2 points, non-finite fields) |
| L381 | instrument draws a trace that is not recorded, or names an unknown pop/proj |
| L382 | instrument constraints (sweep_curve/bifurcation without sweep, bins, bin_ms, profile t_ms, empty lists) |
| L383 | overlay label/columns empty |
| L385 | phase instrument: x_range/y_range not finite lo < hi, or bad/too many (> 16) seeds (LI3) |
| L386 | self-contained sweep_curve: pop/name missing or unmatched with values/range/duration_ms/window_from_ms, bad point list, duration, window_from_ms (LI3) |
| L387 | bifurcation IR scan: param/range unmatched or bad range, bad y, or (IR level) state/y not states of the component (LI3) |
| L388 | gating instrument: bad x/x_range, or (IR level) component without ODEs / x not a state (LI3) |
| L384 | equation ref: component not listed, or not exactly one of ode/event |

L318 (malformed test) is reused for tests inside the new conditions. Relaxed: L323 counts
`expect_proj`; L327/L329 count `extra_conditions` and sweep conditions; L328 counts
`proj_changeable`. L330 (checkpoint has no learner knobs) now also covers `proj_changeable`
(a new field, so no existing lesson is affected).

With components (`validate_with_components`): L402/L403/L404 are reused for projection knobs
(unknown synapse parameter, outside declared range, changeable not live), sweep targets (exists, in
range) and protocol targets (exists, in range); plus

| Code | Rule |
|---|---|
| L409 | a synapse declares a parameter named `weight` (clashes with the pseudo-parameter) while the lesson uses it |
| L410 | projection probe state is not `w` and not a state of the synapse component |
| L411 | equation index out of range (or component not provided) |
| L412 | protocol targets a parameter that is not `live` |
| L413 | phase instrument with nullclines/vector field/fixed points: x, y not on the same pop or the component lacks an ODE for either state |
| L414 | step dt_ms or swept dt_ms exceeds a used component's max_dt_ms |

## 4. Interface for L-harness (`bionet-book-check`)
1. Find lessons: `lessons/1N_book_*/lesson.json` (and any lesson with `engine: julia`).
   `Lesson::from_json`, then `validate_with_components(lesson, irs)` with the IRs compiled by
   `bionet-dsl` from `components/*.bn` plus the builtin IRs.
2. Simulated learner: `Overrides { pops: step.solution or expect_params values, projs:
   step.proj_solution or expect_proj values }` (`Lesson::learner_solution(step)` builds it).
3. Runs: for every step with `body.needs_run()` or a prediction with `observe`/`extra_observe`, and
   no sweep: `plan = lesson.run_plan(step, &ov, None)`, execute (D-F6 loop) through `bionet-host`,
   `SimResults::from_frames(events, &lesson.probe_specs(), plan.params(), plan.duration_ms)`, then
   set `applied`, `dt_ms`, `seed` (`plan.stamp(&mut results)` does all three plus `proj_params`).
   For a sweep step: one plan per point (`Some(i)`, i < `sweep.points().len()`), stored in
   `LessonResults.sweeps[step.id]`.
4. Answers: correct answers for predictions, any text for reflections.
5. Grade: `CheckContext::load(&lesson, repo_root)?` then `check_with(&lesson, &results, &ctx)`;
   `Report` (serde) goes into the harness JSON report with `lesson.book` items.
6. Capabilities: the harness supports every feature (`Feature::ALL`).

## 5. Interface for app lanes (L-instruments, L-tutorial-ui, app)
- Gate: `lesson.unsupported(&APP_FEATURES)` non-empty → do not offer the lesson (or show "needs a
  newer BioNet"); `engine == Julia` → never run on the RefClient fallback.
- Run with `run_plan` (protocol slicing, dt, proj params) and record with `probe_specs()`,
  `plan.stamp()`; collect sweep points into `LessonResults.sweeps`.
- Learner knobs: `controls.proj_visible`/`proj_changeable` alongside the pop lists; "Show me the
  answer" uses `proj_solution` too.
- Display: `lesson.instruments_for(step)`, `step.equations` (+ `EquationRef::resolve`),
  `StepReport.sweep`, overlays read from the CSV paths (same `RefTable::parse`).
- Wording: `XQuery::describe`, `XCondition::describe`, `CurveCondition::describe` give plain
  descriptions (the app may write friendlier ones).

## 6. Tests
- format: serde shape of every new type; unknown fields rejected in every new struct and variant;
  old lessons re-serialise without any new key; features of old lessons are empty.
- validate: one test per new code (positive and a negative control), relaxed rules, the fixture is
  valid with and without components.
- metrics_ext: every `XMetric` incl. undefined and error cases.
- curve: every `CurveCondition`.
- plan: protocol slicing (100 ms at dt 0.1 → 1000 steps then SetParam; ties 0.05/0.1 → step 1;
  same-k grouping; k = 0), dt override, proj params, sweep point application, globals.
- check: protocol integrity (missing `applied` fails), proj integrity, expect_proj, ratio/
  difference/reference with and without context, sweep pass/fail/missing/wrong count.
- Integration on bionet-ref (dev-dependency): a rheobase sweep on `bionet.lif` passes with the
  analytic rheobase; a protocol step-change in `i_e` executed through `run_plan` on `RefEngine`
  changes the firing exactly from the scheduled step; all seven existing lessons still parse,
  validate and have no features.
- bionet-lessons-check 02–06 and the bionet-app lesson tests unchanged and green.

## 7. Risks and alignment
- L-harness's plan (BioNet-book-harness docs/plans/l-harness.md) appeared during implementation.
  Its §1.6 runs lessons with `network_for_step` + `probe_commands` + `check`; that still works for
  plain lessons, but book lessons need §4 above (`run_plan`, `probe_specs`, `stamp`, sweeps,
  `check_with`). Recorded in NEEDS (LF1). Protocol timing (`k = round_ties_away(at/dt)`, value
  first visible in frame k+1), frame timing (t = k·dt) and the CSV format (header row, commas) are
  identical in both plans; this crate also accepts `#` comment lines.
- L-instruments has no plan yet; the instrument kinds of D-F11 are the contract it consumes (NEEDS LF2).
- tutorial.md (parallel) may need more; new kinds are additive (`#[non_exhaustive]`, optional fields).

## 8. Addendum: probe decimation (PF6, lane L-decim)
Long runs with many probes (lesson 16's Song step: 400 s at dt 0.1 ms, 932 probed values) held
every probe value of every step: about 3.7e9 samples, 85 GB in `bionet-book-check`, and the same
in the app. Decimation keeps one probe sample per `sample_every_ms`. Spikes are never decimated.
Backward compatible: every field is optional, old lessons and results re-serialise unchanged, and
it is not a `Feature` (a runner that ignores it records more samples and still grades correctly,
because the lesson only uses times on the sample grid, rule L212).

### 8.1 Fields
| Struct | Field | Meaning |
|---|---|---|
| `RecordSpec` | `sample_every_ms: Option<f64>` | lesson default for every probe and step |
| `ProbeSpec`, `ProjProbeSpec` | `sample_every_ms: Option<f64>` | this probe, in every step |
| `Step` | `sample_every_ms: Option<f64>` | every probe without its own value, in this step's runs |
| `RunPlan` | `sampling: Vec<ProbeSampling>`, `notes: Vec<String>` | per `probe_specs()` entry: key, `every` (k), `auto` |
| `SimResults` | `sample_every: BTreeMap<String, u64>` | decimated keys ("pop.state" -> k > 1), set by `plan.stamp` |

Precedence: probe, then step, then lesson (`Lesson::sample_every_ms_of`). With the run's dt,
`k = round(sample_every_ms / dt)`, at least 1 (`sampling::stride`).

### 8.2 Kept steps
A run of N steps keeps the probe values of frame `s` (1-based) when `s` is 1, N-1 or N, or
`s mod k` is k-1, 0 or 1 (`sampling::keeps`; every step for k <= 3). The neighbours of each grid
point are kept because windows are half-open (`[a, b)`: the last sample before b is step b/dt - 1)
and frame times are `step·dt` in floating point (a window start on the grid may fall just after
or before step a/dt). About 3N/k + 3 frames are kept (`sampling::kept_count`).

### 8.3 Metric semantics on a decimated trace
- `trace_last`, `frac_in` (last sample in the window), `trace_first` (first sample): exact, the
  same value as the full recording, when the window edge is the run end, 0, or on the grid.
- `trace_at`: the kept sample at or before `t_ms` (no interpolation; `SimResults.every(key) > 1`
  switches this); exact when `t_ms` is on the grid. Full-rate traces keep linear interpolation.
- `trace_max`, `trace_min`, `trace_mean`, `v_max`: over the kept samples only (an approximation;
  peaks between grid points are missed).
- Crossing metrics and `reference` conditions need every sample (L211).
- Spike metrics (`mean_rate`, `first_spike_time`, ...) are unaffected.
- Instruments draw the kept samples; histograms of `trace_last` are exact.

### 8.4 Automatic cap
If a run would hold more than `AUTO_SAMPLE_CAP` = 5e7 probe samples (values x kept steps, about
0.8 GB as `(f64, f32)`), every probe without any `sample_every_ms` gets one common automatic k
(`ProbeSampling.auto`) that brings the run under the cap (at least a tenth of the cap is left for
them), and `RunPlan.notes` carries a note. bionet-book-check adds it to the lesson message,
bionet-tutorial-check prints it, the app shows it as a toast when the run starts. Validation does
not apply L211/L212 to automatic decimation (it is a property of the run plan, not of the
file), so a long run whose metrics need exact times must set `sample_every_ms` itself; content
in this repository does, and no lesson triggers the cap.

### 8.5 Validation codes
| Code | Rule |
|---|---|
| L210 | `sample_every_ms` (record, probe, projection probe or step) not finite or <= 0 |
| L211 | a probe the lesson decimates in a step (k > 1 at the step's dt) is read by a crossing metric or a `reference` condition |
| L212 | on such a probe, `trace_at` `t_ms`, the end of a `trace_last`/`frac_in` window or the start of a `trace_first` window is not 0, the run end or a multiple of k steps |

### 8.6 Runners
- Contract: after `run_plan`, keep a Frame's probe values only where `plan.keeps(key, step)`
  (`plan.decimate(&mut frame)` does it for a whole Frame), build `SimResults` as before, and
  `plan.stamp` records `sample_every`. Show `plan.notes`.
- bionet-book-check `Session`: `ProbeReq.every`; values are dropped on arrival and stored
  row-major (`ProbeData.values: Vec<f32>`). A probe with `every >= GATE_MIN_EVERY` (200) is also
  gated at the engine with the frozen protocol: `Probe{neurons: []}` removes it after each kept
  stretch and a new `Probe` re-adds it just before the next (julia-engine D9 upsert semantics), so
  Frames on the socket carry its values only at kept steps. Cost: two `Probe` and one extra `Step`
  per kept stretch.
- bionet-tutorial-check: the Julia runner uses the same `Session`; the bionet-ref runner runs in
  chunks of 10 000 steps and decimates and clears the engine's probe buffer after each chunk.
- App (`lesson/run.rs` capture): `plan.decimate` on every remapped Frame; a Frame left without
  spikes and probe values only replaces a trailing empty one, so `frames.last()` stays the latest
  step. The app's own canvas probes (recording.rs) are capped separately.

### 8.7 Content and measurements (dn1, Julia 1.13.3, 2026-11-14)
- `lessons/16_book_ch3_plasticity`: `sample_every_ms: 100` on the five Song projection probes
  (b_stdp10, b_stdp20, b_mult, c_stdp_corr, c_stdp_indep; 880 synapses, read only through final
  values) and on the steps `ltp_ltd` (300 s; trace_at 900/3000 ms, trace_first from 0, trace_last
  to the end) and `song` (400 s). `bionet-book-check --only 16_book_ch3_plasticity`: peak RSS
  1.1 GB (process tree 1.4 GB), 456 s, PASS. Before: about 85 GB (PF6); the same lesson with
  `song` and `ltp_ltd` cut to a tenth measured 9.4 GB / 205 s before and 0.23 GB / 94 s after,
  with all 24 measured condition values bit-identical.
- `game/bosses/b3_learning_synapse`: `sample_every_ms: 100` on syn_corr and syn_indep (final
  values only); pins unchanged.
- `tutorial/.../t03_14_stdp_many_inputs`: the pending S4 (weights split) is now graded in step
  `balanced`: projection probes on stdp_10/stdp_20 (2000 synapses) at `sample_every_ms: 1000`,
  two weight histograms, `frac_in` within 20 % of a bound >= 0.3 (stdp_10; Julia seeds 1..5
  0.411-0.434) and >= 0.5 (stdp_20; 0.630-0.651), pinned for seed 1. t03_13 needs nothing (400-step runs, 5 probed values).
