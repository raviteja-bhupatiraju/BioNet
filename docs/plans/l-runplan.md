# Plan: lane L-runplan — the app's lesson runner executes every L-lessonfmt feature (NEEDS TU1, LF3(b))

Status: plan, then executed in the same lane. Author: L-runplan agent, 2026-11-14.
Spec: `docs/plans/l-lessonfmt.md` D-F3..D-F14 and §5 (app interface), `docs/plans/l-tutorial-ui.md` U3/U4 (gate),
`docs/plans/learn.md` §12 (runner), `docs/plans/l-host.md` (timing rule LH2/LH4), `docs/plans/l-instruments.md` (I2,
LI5), NEEDS TU1, LF3, GA3-GA5, TU4. User mandate (tutorial.md, end): every part of the book is a hands-on lab, so no
step may stay hidden only because the runner is too simple.

Owned: `crates/bionet-app/src/lesson/**`, `crates/bionet-app/src/tutorial/avail.rs`, minimal edits in `app.rs`
(`run_transport` intercept, one `LessonEvent` arm), `refclient.rs` (probes keyed by (pop, state)), `docs/NEEDS.md`
(append), this file. Not touched: `bionet-lesson`, `hostclient.rs` (no change needed), engines, content.

## 0. Goal
Today the runner builds the app model, sends free `Run`, captures frames and grades with `check`. It therefore cannot
run protocols (exact SetParam stamps), sweeps, projection knobs/probes, per-step dt, extended conditions or reference
CSVs, and `tutorial::avail` hides every step that uses them. After this lane every step is built from
`Lesson::run_plan`, executed by a Step-driven player that cuts at protocol stamps, sweeps run point by point, results
are stamped (`RunPlan::stamp`) and graded with `check_with(.., &CheckContext)`, and the gate supports all features.

## 1. Decisions

**R1 One run definition.** Every experiment (manipulation, challenge, checkpoint, observing prediction; also demo
`RunExperiment`) computes `plan = lesson.run_plan(step, &overrides, point)` with `overrides = Overrides {pops: model
values of controls.changeable, projs: model values of controls.proj_changeable}` (clamped by the controls already).
The plan network is written into the app model (`apply_network`: pop params upserted, projection `weight` and params
upserted, `dt_ms`, `seed`), then the normal `do_build()` produces LoadComponent/Build/app probes from the model (so the
canvas, Scope and history show exactly the graded run). Lesson ids map to engine ids by `pop_map` (existing) and a new
`proj_map: lesson proj id -> ProjId` (spec order = allocation order of `NetworkModel::from_spec`).

**R2 Probes.** `lesson.probe_specs()` (pop probes then projection probes) is the probe contract. A pop probe whose state
is the pop component's first probe state is served by the app's own probe set (the lesson pins those neurons at
start, as today) and read out of the app's union layout. Every other probe (other states, projection probes) is an
*extra* probe: one `Command::Probe{engine id, state, union of neurons}` per (target, state) after `do_build()`'s
commands. A `ProbeRoute {lesson_key, engine_key, positions}` per spec remaps frames to `"<lesson id>.<state>"` keys.
Frame keys of projections are `"j<N>.<state>"` (engine-julia CONTRACT A2). RefClient keys probes by (pop, state)
(it kept one state per pop before; minimal edit) so a lesson can probe two states of one population on both engines.

**R3 Step-driven player (exact protocol timing, l-host LH2/LH4).** A run never uses free `Run`. After `Built` the
player sends `Step{n}` chunks; a chunk never crosses a segment end; when a segment's steps are all sent its `then`
changes are sent as `SetParam{engine id, name, value}` before the next `Step`, so a change stamped k is written while
the engine sits at step k (LH4). Pacing without a wall clock (tests drive no egui time): per `lesson_tick`
`due += speed * 16.667 ms / dt` steps (speed from the transport slider, `speed_from_slider`), `n = floor(due)`;
speed 0 ("max", also *Finish now*) sends `max_chunk = clamp(2e6 / neurons, 50, 5000)` steps. At most
`sent - received <= max_chunk` steps are in flight, so Stop and Pause react within one chunk. The run ends when the
frame of step `plan.total_steps` arrives. `transport.running` is true while a player runs (UI and game detectors see a
running simulation as before); `run_transport` is intercepted while a capture exists: Pause/Toggle/Run pause or resume
the player, SpeedChanged only changes the pacing, Step/Seek/Build stop the experiment first.

**R4 Sweeps (D-F10).** Sequential runs over the app's engine connection, for both engines: point i uses
`run_plan(step, ov, Some(i))`, a fresh Build (so dt and seed sweeps and build-time parameters are exact), the same
player, then the next point. Rationale: the host sweep API (`bionet_host::run_sweep`) needs a second engine client the
app does not have (the app talks to one `EngineClient`), and sequential runs give a live Scope, a progress bar
("point k of n") and Stop for free. Before the first point the swept target value, dt and seed of the model are saved
and restored after the last point or on Stop (only those, so other learner settings stay). Results go to
`LessonResults.sweeps[step.id]` in point order; a failed point aborts the sweep with a toast.

**R5 Grading.** After a run: `SimResults::from_frames(frames, &lesson.probe_specs(), plan.params(),
plan.duration_ms)` + `plan.stamp(&mut r)` (params, proj_params, applied protocol, dt, seed). `applied` is claimed only
because every SetParam was sent in order and any engine `Error` during a capture aborts it ("The run stopped: ...").
Grade with `check_with(&lesson, &results, &run.ctx)`; `run.ctx` = `CheckContext` built at lesson start from
`CheckContext::reference_paths(lesson)` read under `instruments::overlay::locate_repo_root()` (a missing file is
skipped; the condition then fails with the lessonfmt message "reference data not loaded" and the panel shows it).
`StepReport.sweep` carries the curve.

**R6 Live marks and done rules.** `n_live` = body conditions + `extra_conditions` (graded run steps), observe +
`extra_observe` (predictions), curve conditions (graded sweep steps), 0 for prediction sweeps. Body conditions keep
their live marks during the run; extended and curve conditions get their marks from the report. A prediction needs a
run when it is locked and has `observe`, `extra_observe` or a `sweep` (prediction sweeps are an ungraded
observation, done after the run). Other done rules are unchanged (learn §12.5).

**R7 Learner controls, answers, hints.** `controls.proj_visible` rows and `controls.proj_changeable` sliders in the
Lesson tab (name: synapse parameter via `friendly_param`, `weight` = "Synapse strength (weight)"), `expect_proj` marks
like `expect_params`. New `LessonEvent::SetProjControl(proj, name, v)` -> `set_lesson_proj_control` (clamp + snap,
undo, staleness toast/stop like pop controls). "Show me the answer" and "Show finished network" use
`Lesson::learner_solution(step)` (pops: solution else expect_params; projs: proj_solution else expect_proj). Hints,
predictions and reflections are unchanged. `enter_step` resets dt, seed and every projection weight/param to the
lesson network before applying `step.dt_ms`, `setup`, `proj_setup` and clamping both control lists.

**R8 Practice engine.** bionet-ref accepts neither SetParam on projection ids nor projection probes. A lesson that has
`record.proj_probes` or a protocol event on a projection "needs the full engine": `avail::full_engine_needs(lesson)`
lists the reasons; the gate marks such lessons like `engine: julia` (NeedsJulia on the practice engine),
`engine_allows` refuses them on bionet-ref/mock, and `start_experiment` refuses with a toast
"This experiment needs the full engine: the practice engine cannot <reason>. BioNet could not start Julia." Projection
*setup*, sweeps and learner knobs on projections are build-time values and run on bionet-ref.

**R9 Gate (tutorial/avail.rs).** `APP_FEATURES = Feature::ALL`. `step_unsupported` keeps its shape but reports only
features outside `APP_FEATURES` (none today), so no step is hidden for runner reasons; meta `requires` tokens still
hide steps (T-D5). `gate_with(files, env, supported)` is the testable core; a test prints, per unit, how many steps
were hidden with the old feature set and are visible now.

**R10 Sweep curve display.** The Lesson tab draws the step's curve (x vs graded y, undefined points left out) in a
small painted plot under the progress bar, with the curve conditions and their marks. When the step declares a
`sweep_curve` or `bifurcation` instrument (`instruments_for(step)`), the finished sweep is converted to
`instruments::SweepData {param: "<target>.<name>", points: (x, InstrumentData from SimResults)}` and installed with
`set_sweep` into that bottom-panel instrument (opened if not open; spec converted through serde). The instrument
measures its own `measure` of the y population (only that population's spikes are added, so its default pick is
right); a non-spike y (trace_max vs dt) is shown correctly only in the Lesson tab plot (NEEDS RP2).

**R11 Game and tutorial hooks.** `LessonRun`, `StepState`, `Capture.{step, armed, frames, live, from_demo}`,
`fast_forward_lesson`, `lesson_goto`, `show_answer`, `more_hint`, `lock_guess` keep their names and meaning; a sweep
keeps `capture` Some for its whole duration, so `LessonWatcher` reports one `ExperimentFinished` per sweep. Report
conditions are now `integrity, expect, body, extra` (lessonfmt order): the game's `seam` "measured" slice (last n =
body count) is offset for steps with extra conditions (NEEDS RP3, game lane).

**R12 Lesson ids at the engine boundary (found while testing).** BNSS-1 engines key every random stream by the
population/projection id (`stream_key(seed, "pop:<id>")`). The app builds with its own ids (`p<N>`, `j<N>`), so a
stochastic lesson gave different spikes in the app than in `bionet-tutorial-check`/`bionet-book-check`, which build
with the lesson ids, and tolerances calibrated by the checkers failed in the app (t01_03 `crowd_reads_fast`: 30 Hz
instead of the checker's value, test `every_practice_tutorial_lesson_plays_on_ref`). While a lesson is open the
engine therefore sees the lesson ids: `plan::IdMap` renames commands on their way out (`Build` pop/proj ids and
pre/post, `SetParam`, `Probe`; hook in `BioNetApp::flush`) and events on their way in (`Frame` spike and probe keys;
hook in `pump_engine`). The app, its history and the Scope keep `p<N>`; outside lessons nothing changes.

## 2. Files
| File | Content |
|---|---|
| `lesson/plan.rs` (new) | pure helpers: `Player` (segment slicing, pacing, in-flight limit), `ProbeRoute` + `probe_routes`, `remap_frame`, `apply_network`, proj value get/set, `overrides_from_model`, `load_check_context`, `sim_to_instrument_data`, unit tests |
| `lesson/run.rs` | `LessonRun.{proj_map, ctx}`, `Capture` (plan, player, routes, sweep state, paused), start/drive/finalize, sweeps, refusals, proj controls, answer values, transport intercept |
| `lesson/panel.rs` | proj controls/visible/expect rows, generic goal list (body + extra + curve), sweep progress and curve plot |
| `lesson/hud.rs` | challenge goals include extra/curve conditions |
| `lesson/text.rs` | friendly wording of `XQuery`, `XCondition`, `CurveCondition` |
| `lesson/playthrough.rs` | reference playthroughs of tutorial lessons through the real runner (ref and Julia) |
| `tutorial/avail.rs` | R8, R9 |
| `app.rs` | `run_transport` first line: `if self.lesson_transport_intercept(cmd) { return; }`; arm `SetProjControl`; R12 hooks in `flush` and `pump_engine` (one line each) |
| `refclient.rs` | probes keyed by (pop, state) |

## 3. Tests (nextest `-p bionet-app`)
- plan.rs unit: slicing 1000 steps at dt 0.1 with a change at 100 ms (sent after exactly 1000 cumulative steps, never
  inside a chunk), k = 0 changes before the first Step, equal-k grouping, chunk pacing and in-flight limit, max speed;
  probe routes (app union vs extra probes, projection keys, unions of duplicates) and remap; apply_network (dt, seed,
  weight, params upsert); grading: stamped run passes integrity, unstamped protocol run fails, `reference` condition
  fails without context and passes with `load_check_context` of a temp CSV; sweep report assembled.
- playthroughs through the real runner on RefClient: t03_07 (protocol, timed i_e changes on pops), t02_07 (f-I sweep),
  t01_02 (projection weight knob), every `engine: any` tutorial lesson with the reference learner; refusal of
  projection probes on bionet-ref (t03_10 gate NeedsJulia + start_experiment toast).
- Julia (skip with a message if `BIONET_JULIA`/codegen are unavailable): t05_06 (per-step dt + dt sweep), t03_10
  (projection probes, protocol, proj knob), t04_07 (rheobase/f-I sweep on HH).
- gate: all features supported, per-unit "now visible" counts printed; existing tests updated where they asserted the
  old filter (`feature:sweep` token).
- Existing app tests stay green: lesson, tutorial, game playthroughs P1-P3, scenes, `panel_sizes_stable`,
  `idle_requests_no_repaint`.

## 4. Verification (rust-builds.md, dn1 only)
`dn1-build check` after the batch; targeted `cargo nextest run -p bionet-app lesson` in
`~/code/targets/BioNet-runplan-test`; Julia tests with `BIONET_JULIA=~/.juliaup/bin/julia` and
`BIONET_CODEGEN_JULIA` from `cargo build -p bionet-codegen-julia`; at the end clippy
(`~/code/targets/BioNet-runplan-clippy`) and the full `bionet-app` suite in parallel.

## 5. NEEDS (appended)
RP1 TU1 done (runner supports all features; gate list empty). RP2 sweep_curve instrument cannot show a non-spike lesson
y (needs a precomputed-y field in `SweepData`). RP3 game seam measured slice offset by extra conditions. RP4 reference
CSVs are read from the repository at run time (`BIONET_ROOT`); the installer must ship `book/reference/out/` or the app
must embed it. RP5 LessonWatcher treats predictions with only `extra_observe`/`sweep` as graded at lock.

## 6. Implementation record (2026-11-14)
- Delivered as planned: `lesson/plan.rs` (new), `lesson/{run, panel, hud, text, playthrough}.rs`, `tutorial/avail.rs`,
  4 lines in `app.rs`, probe keys in `refclient.rs`, R12 (found while testing), one fallback line in
  `tutorial/shots.rs` (scene `tut_coming_soon` relied on runner-hidden steps).
- Deviation: lesson-control live `SetParam` is sent only when `built_hash` is set (the network belongs to this lesson);
  before, a control change right after starting a lesson could reach the previous lesson's network.
- Result: 163 tutorial steps that were hidden are visible (u01 5, u02 18, u03 38 + t03_10 now available, u04 7,
  u05 47, u06 20, u07 28); game boss steps using the features (26) are no longer filtered.
- Tests: plan.rs unit tests (slicing, ties, k = 0, pacing, in-flight limit, probe routes, id map, apply_network,
  stamped/unstamped grading, reference context, sweep grading); playthroughs on bionet-ref (t03_07 protocol,
  t02_07 sweep, t01_02 projection knob, projection controls, transport pause and sweep Stop, refusal on the practice
  engine, all 20 practice-engine tutorial lessons) and on Julia (t05_06, t03_10, t04_07; opt-in
  `BIONET_RUNPLAN_ALL=1`: all 56 Julia tutorial lessons pass with the reference learner). bionet-app 452/452,
  clippy clean.
