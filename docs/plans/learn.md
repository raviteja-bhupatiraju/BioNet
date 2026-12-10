# Plan: lane `learn` (beginner-friendly BioNet: lessons, problems, docs, onboarding, files, accessibility)

Audience: a Sonnet executor with no other context. Follow this file top to bottom. Every design decision is made here. Where the plan gives code, copy it. Where it gives a rule, implement exactly that rule. If something truly cannot work as written (an API does not exist, a type differs), make the smallest change that keeps the described behaviour and record it under "Deviations (lane learn)" at the end of `crates/bionet-app/README-lane.md`. Do not redesign.

Reference project for tone and patterns: PiSim (`/mnt/c/code/PSM`). You do not need to read it; everything you need from it is restated here.

---

## 0. Ground rules

### 0.1 When and where
- This lane runs **after** the current round (app, doc, host, library, dsl, refengine, julia-engine, codegen) has been merged into `/mnt/c/code/BioNet` (main). Start only when the coordinator says main is merged.
- Lane copy: `rsync -a --exclude target --exclude dist --exclude target-win /mnt/c/code/BioNet/ /mnt/c/code/BioNet-learn/`. If `/mnt/c/code/BioNet-learn` already exists, ask the coordinator before overwriting it. All work happens in `/mnt/c/code/BioNet-learn`. `dn1-build` maps it to `dn1:~/code/BioNet-learn`.
- The merged `bionet-app` follows `docs/plans/app.md` (module layout of its §3, types of §5-§28). This plan names exact extension points in those modules. If a merged function signature differs slightly from app.md (see `crates/bionet-app/README-lane.md` "Deviations" of lane app, e.g. `SelScene`, `CanvasOutput.outcome`, `ParamOutcome::SendLive(Box<Command>)`, `Id::unique`), follow the merged code and keep this plan's behaviour.

### 0.2 Ownership (touch nothing else)
| Path | What you do |
|---|---|
| `crates/bionet-app/**` | almost everything in this plan |
| `crates/bionet-lesson/**` | backward-compatible format additions, validation rules, tests (§5) |
| `lessons/00_basics/lesson.json` | new lesson 0 (§6) |
| `crates/bionet-doc/src/view.rs` and `crates/bionet-doc/tests/suite/view.rs` | **only** the one `flipped` field of §9.1 (scoped grant APPROVED by the coordinator; do not use the §9.1 fallback) |
| `docs/NEEDS.md` | append the entries of §21 |
Never edit: `crates/bionet-core`, `crates/bionet-proto` (frozen), `components/`, `lessons/01_lif/`, `examples/`, the root `Cargo.toml`, any other crate.

### 0.3 Dependencies
`crates/bionet-app/Cargo.toml` gets these and only these new dependencies (all in-workspace paths or workspace deps; no new crates.io crates):
```toml
[features]
default = ["gui", "mock"]
gui = ["dep:eframe"]
mock = ["dep:bionet-ref"]          # "in-process engines": MockEngine and RefClient

[dependencies]
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }
bionet-doc = { path = "../bionet-doc" }
bionet-dsl = { path = "../bionet-dsl" }
bionet-lesson = { path = "../bionet-lesson" }
bionet-ref = { path = "../bionet-ref", optional = true }
serde = { workspace = true }
serde_json = { workspace = true }
egui = { version = "=0.37.0", default-features = false, features = ["default_fonts"] }
egui_plot = { version = "=0.38.0", default-features = false }
eframe = { version = "=0.37.0", optional = true }

[build-dependencies]
# none: build.rs uses std only
```
Add `build = "build.rs"` under `[package]`. No `rfd`, no `image`, no `dirs`: file dialogs are in-app windows (§10.4), PNG output is written by hand (§17), config paths come from env vars (§10.1).

### 0.4 Builds and verification (per `~/.claude/rules/rust-builds.md`)
Never compile locally. Never start a GUI on dn1. Batch edits, then verify once; fix all errors from one run.

```bash
# V1: compile check of the whole workspace (syncs the source to dn1)
cd /mnt/c/code/BioNet-learn && dn1-build check

# V2: targeted tests (after V1 synced). Replace <crate> and <filter>.
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-learn
export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-learn-test cargo nextest run -p <crate> <filter> 2>&1 | tail -40
EOF

# V3: feature combinations of bionet-app (after V1)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-learn
cargo check -p bionet-app --all-targets --no-default-features --features mock --message-format=short 2>&1 | tail -20
cargo check -p bionet-app --all-targets --no-default-features --message-format=short 2>&1 | tail -20
EOF

# V4: end of lane only: clippy and the full workspace suite at the same time
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-learn
export PATH=$HOME/tools/nextest:$PATH
(CARGO_TARGET_DIR=~/code/targets/BioNet-learn-clippy cargo clippy -p bionet-app -p bionet-lesson -p bionet-doc --all-targets --no-deps --message-format=short -- -D warnings > /tmp/learn-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/learn-clippy.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-learn-test cargo nextest run --workspace > /tmp/learn-test.log 2>&1; echo "test exit $?" >> /tmp/learn-test.log) &
wait
tail -25 /tmp/learn-clippy.log; tail -30 /tmp/learn-test.log
EOF

# V5: headless smoke and screenshots (after V1)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-learn
cargo run -q -p bionet-app --no-default-features --features mock -- --headless --frames 600; echo "exit $?"
rm -rf /tmp/learn-shots && cargo run -q -p bionet-app --no-default-features --features mock -- --headless --shot all --out-dir /tmp/learn-shots; echo "exit $?"
ls -la /tmp/learn-shots
EOF
# then copy them back for the coordinator to look at:
mkdir -p /mnt/c/code/BioNet-learn/dist/shots && scp 'dn1:/tmp/learn-shots/*.png' /mnt/c/code/BioNet-learn/dist/shots/
```
Target dirs (never shared): check `~/code/BioNet-learn/target` (dn1-build), tests `~/code/targets/BioNet-learn-test`, clippy `~/code/targets/BioNet-learn-clippy`. Never `cargo clean` outside these. Do not start a second heavy cargo command while one runs.

The native Windows shipping build (`scripts/build-release.ps1 -Fast`) is run by the coordinator locally after the lane; the executor does not run it.

---

## 1. What this lane delivers (scope, in priority order)

| # | Item | Where (§) | Scope note |
|---|---|---|---|
| 1 | Lesson panel with self-checking steps | §12 | full |
| 2 | Always-on Problems section | §13 | full (9 checks) |
| 3 | Onboarding: empty-canvas buttons, nothing-selected tips, lesson 0 | §15, §6 | full |
| 4 | In-canvas goal HUD (challenge and task steps) | §12.7 | full |
| 5 | "Watch demo" scripted replay | §12.8 | full |
| 6 | Docs panel (component didactics + 6 concept pages) | §14 | full |
| 7 | Recap, quick check, celebration | §12.9 | full |
| 8 | Save/open/autosave/recent/unsaved prompt (bionet-doc model, atomic writes) | §10 | full, in-app file windows |
| 9 | Accessibility: text size, reduce motion, high contrast | §10.3 | full |
| 10 | Hover readout on projections | §15.4 | minimal (tooltip text) |
| 11 | Progress tracking | §10.2 | minimal (completed map) |
| 12 | Engineering: lesson playthrough tests on bionet-ref, headless screenshots, Windows crash box | §16, §17, §18 | full |
| A | Flip populations | §8 | full |
| B | Tidy layout | §8 | full |
| C | Palette from the library `.bn` files | §7 | full |
| D | Examples gallery | §11 | UI + loader; content.md owns the files |

Out of scope: a docking framework (the side dock is a fixed right panel with tabs), native file dialogs, XP/stars/streaks, editing lessons in the app, groups in documents (files with groups are refused with a message).

---

## 2. Key decisions (made; do not revisit)

D1. **Engines (coordinator ruling).** The default engine of the binary stays the real Julia engine through bionet-host (`ProcessClient` via the app's host adapter). The Julia builtins are bit-exact with BNSS-1, so lesson checkpoints (e.g. v_max -59.94 mV) hold there too, and only Julia runs generated components (docs/plans/content.md adds many). **In-process BNSS-1 engine `RefClient`** (§4) wraps `bionet_ref::RefEngine` behind the app's `EngineClient` trait and is used (a) by all tests and headless screenshot scenes, (b) automatically as fallback when the Julia engine cannot be started (Julia not found, startup failure, or `EngineLost` after the host gives up restarting), with a toast `Using the built-in practice engine (Julia not found). Some components are unavailable.`, and (c) on request with `--engine ref`. `--engine mock` keeps the old mock. Lesson experiments run on Julia and RefClient, and are disabled only while the engine reports `Ready{engine: "mock"}`. Components not in `REF_SUPPORTED` are greyed out in the palette while RefClient is active.

D2. **Lessons run on the app's normal model.** On lesson start the app builds a `NetworkModel` from the lesson's `NetworkSpec` (`NetworkModel::from_spec`, §9.3), keeps a `pop_map: lesson pop id -> PopId`, and lays it out with the lesson's `layout` or Tidy. The engine sees ids `p1, p2, ...`; frames captured during an experiment are remapped to lesson ids and graded with `bionet_lesson::SimResults::from_frames` and `bionet_lesson::check` (no reimplementation of metrics).

D3. **Structure is locked during a lesson** (no add/delete/connect, no size/conn/weight/delay edits, palette disabled, File > Save disabled). Learners change only the step's `changeable` parameters, through sliders in the lesson card. Pan, zoom, select, probe, move, flip and tidy stay allowed.

D4. **Undo is app-local snapshot undo** (`undo.rs`, §8.4) over `NetworkModel`. One entry per user action (move gesture, flip, tidy, fix, add, delete, connect, coalesced param drag). bionet-doc's `Editor` is not used for undo in this lane (its ids are slugs; the app keys by PopId).

D5. **Files are bionet-doc documents.** Save converts `NetworkModel` -> (`bionet_doc::Document`, `bionet_doc::ViewState`) and writes `<name>.bionet.json` + `<name>.bionet-view.json` atomically (§10). Open converts back. Positions and flips live only in the view file (layout, never hashed).

D6. **Side dock = one right panel with three tabs** `Lesson | Inspector | Docs`, plus an always-visible **Problems** section pinned to the bottom of the same panel (§13.5). Bottom panel (plots) and left panel (palette) stay as in app.md.

D7. **Shortcut for Flip is `H`**, not `F`: `F` is already "Fit" in app.md §25 (and in PiSim). Reported to the coordinator (§22).

D8. **Tidy is a deterministic layered layout** (§8.3): Input-kind populations in column 0, columns by longest path, DFS back edges broken by PopId order, 4 barycenter sweeps, fixed spacing, auto-flip by majority of incoming links from the right. No time budgets (fully deterministic).

D9. **Headless screenshots use a CPU rasterizer** of egui's tessellated meshes (`shot.rs`, §17), not a window or GPU. PNG is written by hand (stored deflate). Tests assert texts found in the frame's shapes plus a non-blank image; PNGs are for humans.

D10. **Embedded assets**: `build.rs` embeds `components/*.bn`, `lessons/*/lesson.json` and `examples/*/{network.json,example.json,network.bionet-view.json}` with `include_str!`, sorted by name, so the shipped exe runs standalone. Env overrides for authors: `BIONET_COMPONENTS_DIR`, `BIONET_LESSONS_DIR`.

D11. **Text size uses `ctx.set_zoom_factor(text_scale)`** (as PiSim does): everything scales, which is what low-vision users want.

D12. Beginner copy is written in this plan at about a 12-year-old reading level. Use the strings verbatim (curly quotes as written; `→` is U+2192, `✓` U+2713, `✦` U+2726, `⇄` U+21C4, `↶` U+21B6, `↷` U+21B7, `⚙` U+2699, `★` U+2605, `⏳` U+23F3, `✖` U+2716, `⚠` U+26A0, `ℹ` U+2139, `●` U+25CF, `○` U+25CB, `▶` U+25B6, `⏸` U+23F8, `⏩` U+23E9, `🎬` is NOT used (egui default fonts lack it); use `▶` instead).

---

## 3. File layout

New files (all under `crates/bionet-app/`):
```
build.rs                 embeds components, lessons, examples (§7.1)
src/embedded.rs          include!(OUT_DIR/embedded.rs) + typed accessors + env overrides (§7.1)
src/library.rs           catalog from .bn via bionet-dsl, ComponentLoadError (§7.2)
src/refclient.rs         [mock] RefClient: EngineClient over bionet_ref::RefEngine (§4)
src/undo.rs              UndoStack, UndoKey (§8.4)
src/layout.rs            tidy(), TidyResult, TidyAnim, auto-flip (§8.3)
src/storage.rs           Paths, write_atomic, read_json, Settings/Progress/Recent files (§10.1-10.2)
src/settings.rs          Settings, Look, apply_to_ctx, settings window UI (§10.3)
src/docio.rs             NetworkModel <-> bionet_doc Document/ViewState, save/open (§10.4)
src/filemenu.rs          menu bar, open/save-as windows, unsaved prompt, autosave restore (§10.5)
src/examples.rs          ExampleEntry, loader, gallery window, "What to watch" note (§11)
src/problems.rs          Problem, checks, fixes, Problems section UI (§13)
src/concepts.rs          6 concept pages (static text) (§14.2)
src/docs_panel.rs        Docs tab UI, DocsTarget, friendly param names (§14)
src/sidedock.rs          right panel: tabs + pinned Problems section (§13.5)
src/onboarding.rs        empty-canvas overlay, nothing-selected tips (§15)
src/lesson/mod.rs        pub mod run; tasks; panel; hud; demo; celebrate; text; + re-exports
src/lesson/run.rs        LessonEntry, LessonRun, StepState, Capture, start/advance/experiment/grade (§12.2-12.5)
src/lesson/tasks.rs      TaskObs, UiCounters, task evaluation (§12.6)
src/lesson/text.rs       friendly_condition(), friendly_test(), paragraphs() (§12.10)
src/lesson/panel.rs      Lesson tab UI (picker + active lesson) (§12.4)
src/lesson/hud.rs        goal HUD Area (§12.7)
src/lesson/demo.rs       DemoRun (§12.8)
src/lesson/celebrate.rs  celebration overlay + quick check (§12.9)
src/lesson/playthrough.rs [cfg(all(test, feature="mock"))] reference-solution playthrough tests (§16)
src/shot.rs              [mock] CPU rasterizer, PNG writer, named shots (§17)
src/crash.rs             panic hook, crash.log, Windows MessageBoxW (§18)
```
Changed files: `Cargo.toml`, `README-lane.md` (deviations), `src/lib.rs`, `src/app.rs`, `src/model.rs`, `src/ids.rs`, `src/geom.rs`, `src/links.rs`, `src/hit.rs`, `src/snap.rs`, `src/canvas.rs`, `src/inspector.rs`, `src/palette.rs`, `src/selection.rs`, `src/shortcuts.rs`, `src/transport.rs`, `src/headless.rs`, `src/main.rs`, `src/catalog.rs`.

Other lanes' paths changed: `crates/bionet-lesson/src/{format.rs,validate.rs,lib.rs}`, `crates/bionet-lesson/tests/suite/{main.rs,lesson0.rs}`, `lessons/00_basics/lesson.json`, `crates/bionet-doc/src/view.rs`, `crates/bionet-doc/tests/suite/view.rs`, `docs/NEEDS.md`.

`src/lib.rs` after this lane (add to the merged module list; keep existing lines):
```rust
pub mod embedded; pub mod library; pub mod undo; pub mod layout; pub mod storage; pub mod settings;
pub mod docio; pub mod filemenu; pub mod examples; pub mod problems; pub mod concepts; pub mod docs_panel;
pub mod sidedock; pub mod onboarding; pub mod lesson; pub mod crash;
#[cfg(feature = "mock")] pub mod refclient;
#[cfg(feature = "mock")] pub mod shot;
```

Unit tests live in `#[cfg(test)] mod tests` inside each module (app.md rule: no `tests/` directory in bionet-app). The playthrough tests are the module `lesson::playthrough`.

---

## 4. RefClient: BNSS-1 engine in-process (`src/refclient.rs`, feature `mock`)

```rust
use crate::engine::EngineClient;
use crate::mock::MockClock;
use bionet_core::ir::ComponentIr;
use bionet_proto::{Command, Event, NetworkSpec, PROTOCOL_VERSION};
use bionet_ref::RefEngine;
use std::collections::{BTreeMap, VecDeque};

pub const REF_ENGINE_NAME: &str = "bionet-ref";
pub const REF_MAX_STEPS_PER_PUMP: u64 = 500;
pub const REF_SEEK_LIMIT: u64 = 50_000_000;          // neuron-steps, same rule as MockEngine
pub const REF_SUPPORTED: [&str; 4] = ["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp"];

pub struct RefClient {
    clock: Box<dyn MockClock>,
    outbox: VecDeque<Event>,
    comps: BTreeMap<String, ComponentIr>,
    spec: Option<NetworkSpec>,          // with live SetParam values written back into PopSpec.params
    eng: Option<RefEngine>,
    probes: BTreeMap<String /*pop id*/, (String /*state*/, Vec<u32>)>,
    running: bool, speed: f64, last_ms: f64, due: f64,
    shutdown: bool,
}
impl RefClient { pub fn new(clock: Box<dyn MockClock>) -> Self }
impl EngineClient for RefClient { fn send(&mut self, cmd: Command); fn try_recv(&mut self) -> Option<Event>; /* wants_hello: default true */ }
```
Command handling (`send`):
- `Hello{..}` -> push `Ready{protocol: PROTOCOL_VERSION, engine: REF_ENGINE_NAME.into(), engine_version: env!("CARGO_PKG_VERSION").into()}`.
- `LoadComponent(ir)` -> store; push `ComponentLoaded{id, hash: "ref".into(), compile_ms: 0.0}`.
- `Build(spec)` -> `running = false`; collect `comps` used by `spec` (every pop component and proj synapse; missing -> push `Error{code: "unknown_component", message: id}` and return); `RefEngine::build(&spec, &irs)`: `Err(e)` -> push `Error{code: "build_failed", message: e.to_string()}`, keep the previous engine; `Ok(mut eng)` -> `eng.set_record_spikes(true)`; store `eng`, `spec`; `probes.clear()`; push `Built{neurons: eng.neurons(), synapses: eng.synapses(), bytes: eng.bytes()}`.
- `Run{speed}` -> not built: `Error{code: "not_built", message: "build first"}`; else `running = true; self.speed = speed; last_ms = clock.now_ms(); due = 0.0`.
- `Pause` -> `running = false`.
- `Step{steps}` -> if built: simulate `steps` steps now (one Frame each).
- `SetParam{pop, name, value}` -> if built: `eng.set_param(&pop, &name, value)`; `Err(e)` -> `Error{code: "param_rejected", message: e.to_string()}`; `Ok` -> write the value into `spec` (`PopSpec.params` entry with that name, replace or append).
- `Probe{pop, state, neurons}` -> if built: empty `neurons` removes the entry; else validate with `eng.state(&pop, &state)` (Err -> `Error{code: "probe_failed", message: e.to_string()}`) and every index `< len` (else same error); store.
- `Seek{step: t}` -> not built: `Error{code: "not_built", ..}`. If `eng.neurons() * t > REF_SEEK_LIMIT` -> `Error{code: "seek_failed", message: "seek too far"}`. Else `running = false`; rebuild `RefEngine::build(spec, irs)` (cannot fail: same spec), `set_record_spikes(true)`, `run(t)` silently, `take_spikes()` discarded; push `Frame{step: t, t_ms: t as f64 * dt, spikes: vec![], probes: current_probes()}`.
- `Checkpoint` -> ignored. `Shutdown` -> `shutdown = true`.

One simulated step (`fn step_once(&mut self)`): `eng.step()`; `k = eng.step_index()` (equals the BNSS step n + 1); `spikes = eng.take_spikes()`; group by pop index into a `Vec<(String, Vec<u32>)>` with **every** pop of `spec.pops` listed in spec order (empty lists included; coordinator ruling "every population in each Frame"), indices ascending; `probes = current_probes()` = for each `(pop, (state, neurons))` in `probes` (BTreeMap order): `eng.state(pop, state)` -> `(format!("{pop}.{state}"), neurons.iter().map(|&i| vals[i as usize] as f32).collect())`; push `Frame{step: k, t_ms: k as f64 * dt, spikes, probes}`; if `k % 100 == 0` push `Stats{ns_per_neuron_step: 0.0, ns_per_syn_event: 0.0, realtime_factor: speed}`.

`try_recv`: if `shutdown` return None. If `outbox` empty and `running`: `now = clock.now_ms(); due += if speed == 0.0 { REF_MAX_STEPS_PER_PUMP as f64 } else { (now - last_ms) * speed / dt }; last_ms = now; n = min(floor(due), REF_MAX_STEPS_PER_PUMP); due -= n;` simulate `n` steps. Return `outbox.pop_front()`.

Frame convention (matches bionet-lesson `from_frames`, library plan §4.4): `Frame{step: k}` carries the spikes of BNSS step `k-1`, `t_ms = k*dt`, probes sampled after the step.

Tests (`refclient::tests`, ManualClock):
- `handshake`: Hello -> `Ready{engine: "bionet-ref", ..}`.
- `lesson1_rc_curve_exact`: load `bionet_ref::builtin::all()`, Build a one-pop spec `cell` = lesson 1's cell_a with `i_e = 100` (params in lif order `[20, 250, -65, -70, -50, 2, 100]`), Probe `cell.v [0]`, `Step{steps: 2000}` -> 2000 Frames, steps 1..=2000; the max of probe values over frames with `t_ms` in `[100, 200)` is within 0.1 of -57.0; the value at frame 200 (t = 20 ms) is within 0.1 of -59.94 (lesson 1 `observe_rc` numbers); no spikes.
- `every_pop_listed`: two-pop spec, one Frame has 2 spike entries in spec order.
- `set_param_live`: after Build, `SetParam{pop "cell", name "i_e", value 300}` then 300 Steps -> at least one spike.
- `seek_ack`: Step 50, Seek{20} -> exactly one event `Frame{step: 20, spikes: [], ..}`.
- `unsupported_component`: LoadComponent of a `bionet.surrogate_lif` IR (from the library catalog, §7) and Build a spec using it -> `Error{code: "build_failed"}`.
- `run_paced`: Build, `Run{speed: 1.0}`, clock += 10 ms, drain -> 100 Frames.

---
## 5. Lesson format additions (`crates/bionet-lesson`), schema stays 1

All additions are optional fields with `#[serde(default)]`, so every existing lesson file (lessons/01_lif) still parses unchanged. `LESSON_SCHEMA_VERSION` stays 1. `deny_unknown_fields` stays on every struct. The checker (`check`) ignores all new fields: tasks, demos and quizzes are evaluated by the app only; `solution` is used by the app ("Show me the answer") and by tests.

### 5.1 New fields
In `format.rs`, `Lesson` gains (after `steps`):
```rust
    /// Short bullet points shown in the end-of-lesson recap. Empty = the app shows `learning_goals`.
    #[serde(default)]
    pub recap: Vec<String>,
    /// Multiple-choice quick check shown after the lesson. Ungraded.
    #[serde(default)]
    pub quiz: Vec<QuizQuestion>,
    /// Canvas positions (world units, body centre) by population id. Missing pops: the app runs Tidy.
    #[serde(default)]
    pub layout: std::collections::BTreeMap<String, [f64; 2]>,
```
`Step` gains (after `body`):
```rust
    /// UI tasks the app checks live (pan, zoom, run, probe, ...). Ungraded by `check`.
    #[serde(default)]
    pub tasks: Vec<UiTask>,
    /// Reference solution: values for this step's changeable params that pass it. Manipulation and
    /// challenge steps only. Used by "Show me the answer" and by playthrough tests.
    #[serde(default)]
    pub solution: Vec<ParamSet>,
    /// Scripted demo for "Watch demo", cues in non-decreasing wall-clock time.
    #[serde(default)]
    pub demo: Vec<DemoCue>,
```
New types (same derives as the neighbours: `Clone, Debug, PartialEq, Serialize, Deserialize`):
```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizQuestion { pub question: String, pub options: Vec<String>, pub correct: usize, pub why: String }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UiTask {
    /// Pan the canvas at least once.
    Pan,
    /// Zoom until view zoom >= min_zoom (2.0 = single neurons drawn as circles).
    ZoomIn { min_zoom: f64 },
    /// The population is selected.
    SelectPop { pop: String },
    /// Simulated time advanced by at least min_ms while running (any number of runs).
    Run { min_ms: f64 },
    /// Pause pressed after running.
    Pause,
    /// Step pressed.
    Step,
    /// Speed slider changed.
    ChangeSpeed,
    /// A neuron of the population is probed (clicked).
    Probe { pop: String },
    /// A probed neuron of the population has at least min_samples voltage samples.
    SeeTrace { pop: String, min_samples: u32 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemoCue { pub at_ms: f64, pub action: DemoAction }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum DemoAction {
    Say { text: String },                          // caption bubble
    Pan { dx: f64, dy: f64 },                      // screen points
    Zoom { factor: f64 },                          // about the canvas centre
    Fit,                                           // fit selection (or all)
    Select { pop: String },
    Probe { pop: String, neuron: u32 },            // focus + probe that neuron
    Run, Pause, Step,
    Speed { slider: f64 },                         // 0..=1, the transport speed slider
    SetParam { pop: String, name: String, value: f64 },
    RunExperiment,                                 // the step's "Run the experiment" button
    Highlight { pop: String },                     // 2.5 s pulse around the population
}
```
`impl UiTask { pub fn describe(&self) -> String }` returns exactly:
| Variant | Text |
|---|---|
| Pan | `Move around: drag the empty background with the right mouse button` |
| ZoomIn | `Zoom in close: scroll the mouse wheel until you see little circles` |
| SelectPop | `Click the group “{pop}” to select it` |
| Run | `Press ▶ Run (or Space) and let time run for {min_ms} ms` (min_ms with `{}` formatting, e.g. `100`) |
| Pause | `Press ⏸ Pause (or Space again)` |
| Step | `Press Step (or the . key) to move one tiny time step` |
| ChangeSpeed | `Drag the speed slider to make time faster or slower` |
| Probe | `Zoom in on “{pop}” and click one neuron to listen to it` |
| SeeTrace | `Run until that neuron’s voltage line shows up in the plot` |

Re-export the new types from `lib.rs` (already `pub use format::*`).

### 5.2 New validation rules (`validate.rs`; stable codes; tests match codes only)
Add to `validate` (structural):
| Code | at | Rule |
|---|---|---|
| L010 | lesson | a `recap` entry is empty after trim |
| L011 | lesson | a quiz question with empty `question` or `why`, fewer than 2 options, an empty option, or `correct >= options.len()` (one error per question) |
| L012 | lesson | a `layout` key that is not a population id, or a non-finite coordinate |
| L340 | step | a task names an unknown population (`SelectPop`, `Probe`, `SeeTrace`) |
| L341 | step | `ZoomIn.min_zoom` not finite or `<= 0`; `Run.min_ms` not finite or `< 0`; `SeeTrace.min_samples == 0` |
| L342 | step | non-empty `solution` on a step whose body is not manipulation or challenge |
| L343 | step | a solution entry that is not a changeable param of this step, or a (pop, name) twice |
| L344 | step | a solution value not finite or outside its control's `[min - 1e-9, max + 1e-9]` |
| L345 | step | a demo cue with `at_ms` not finite, negative, or smaller than the previous cue's `at_ms` |
| L346 | step | a demo action naming an unknown population (`Select`, `Probe`, `SetParam`, `Highlight`); `Probe.neuron >= size`; `SetParam` on a (pop, name) not in this step's `visible`; `Say.text` empty; `Zoom.factor` not finite or `<= 0`; `Speed.slider` outside `[0, 1]` |
Add to `validate_with_components`:
| L408 | step | a solution or demo `SetParam` names a parameter that does not exist in the component |

Literal constructions of `Lesson` and `Step` in `validate.rs` tests (`mini_lesson`, around its line 465-540) must get the new fields: `recap: vec![], quiz: vec![], layout: Default::default()` and `tasks: vec![], solution: vec![], demo: vec![]`. Grep the whole crate for `Step {` and `Lesson {` literals and fix each.

### 5.3 Tests (bionet-lesson)
In `format.rs` tests add:
- `new_fields_default`: lessons/01_lif parses (`include_str!("../../../lessons/01_lif/lesson.json")`), every step has empty `tasks`, `solution`, `demo`; `recap`, `quiz`, `layout` empty.
- `task_and_demo_shapes`: `{"kind":"pan"}` -> `UiTask::Pan`; `{"kind":"zoom_in","min_zoom":2.0}`; `{"kind":"see_trace","pop":"cells","min_samples":500}`; `{"at_ms":0.0,"action":{"do":"say","text":"hi"}}`; `{"do":"run_experiment"}` -> `DemoAction::RunExperiment`; `{"kind":"pan","x":1}` is an error (unknown field); `{"do":"dance"}` is an error.
- `describe_texts`: `UiTask::Run{min_ms: 100.0}.describe() == "Press ▶ Run (or Space) and let time run for 100 ms"`; `SelectPop{pop:"cells"}` -> `"Click the group “cells” to select it"`.
In `validate.rs` tests add one test per new code (L010, L011, L012, L340-L346, L408), each mutating `mini_lesson()` minimally and asserting the code appears, plus `new_fields_valid_lesson_has_no_errors` (mini_lesson with one valid task, a valid solution on its manipulation step and two ordered demo cues -> no errors).
New integration test module `tests/suite/lesson0.rs` (add `mod lesson0;` to `tests/suite/main.rs`):
- `lesson0_parses_and_validates`: `Lesson::from_json(include_str!("../../../../lessons/00_basics/lesson.json"))` is Ok; `validate_with_components(&l, &bionet_ref::builtin::all())` is empty.
- `lesson0_passes_on_ref`: same helper shape as `dsl.rs::run_on_ref` (copy it into `lesson0.rs` as a private fn; do not make dsl.rs items pub) with `bionet_ref::builtin::all()`; `simulate_lesson`-style loop: for every step that needs a run, run it with `step.solution` as overrides (empty for lesson 0); answers: correct choice for predictions, `Text("a spike is a short pulse")` for reflections; `check(&l, &res).passed == true`; and for step `first_run` print the measured value of every condition (`eprintln!`) so the executor can paste them into the deviations file.
- `lesson1_solution_fallback`: documents the NEEDS item: if `lessons/01_lif` step `hit_40hz` has a non-empty `solution`, it passes on ref; else the test uses `[ParamSet{pop: "cell_a", name: "i_e", value: 303.5}]` (the library's `learner_overrides`) and passes.

---

## 6. Lesson 0 (`lessons/00_basics/lesson.json`)

Write exactly this file (UTF-8, LF, one trailing newline). It teaches the canvas, the transport and probing. The network: 100 Poisson inputs (`drive`, 10 Hz) feed 100 LIF cells (`cells`) that also get a steady 300 pA push, so each cell fires about 40 times per second whatever the random input does (rheobase 187.5 pA; at 300 pA alone the rate is 39.4 Hz and the first spike comes at 19.6 ms; excitatory input only makes both faster). The checkpoint conditions therefore have wide margins and do not depend on the random realisation (the app's engine ids `p1/p2` give different Poisson streams than `drive/cells`).

```json
{
  "schema": 1,
  "id": "bionet.lesson.00_basics",
  "title": "Meet BioNet: look, play, listen",
  "version": "0.1.0",
  "summary": "Your first visit to BioNet. You will move around the canvas, zoom in until you see single neurons, run and pause time, and listen to one neuron's voltage. Along the way you will see what a spike really is.",
  "misconception": {
    "statement": "A spike is a long, smooth signal, like a volume knob that turns up and down.",
    "why_plausible": "Computers and many pictures of 'neural networks' pass smooth numbers from one neuron to the next, so it is natural to think real neurons do the same.",
    "correct_view": "A spike is a short, all-or-none pulse, about 1 ms long. Every spike of a neuron looks the same. A neuron tells others how strongly it is pushed by how often it spikes, not by how big its spikes are.",
    "how_attacked": "In first_run every blue cell reaches the same top voltage, close to the threshold, before each spike. In probe the voltage line climbs, hits the threshold and drops back again and again, always to the same height."
  },
  "learning_goals": [
    "Move around the canvas and zoom in until you see single neurons.",
    "Run, pause and step the simulation and change its speed.",
    "Spot spikes in the raster plot and in a voltage line.",
    "Listen to one neuron by clicking it."
  ],
  "components": ["bionet.lif", "bionet.poisson", "bionet.exp_cond"],
  "references": [
    "Adrian ED (1926) The impulses produced by sensory nerve-endings. Part 1. J Physiol 61:49-72.",
    "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.",
    "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 1."
  ],
  "network": {
    "dt_ms": 0.1,
    "seed": 1,
    "pops": [
      {"id": "drive", "size": 100, "component": "bionet.poisson", "params": [["rate", 0.01]]},
      {"id": "cells", "size": 100, "component": "bionet.lif", "params": [["tau_m", 20.0], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", -50.0], ["t_ref", 2.0], ["i_e", 300.0]]}
    ],
    "projs": [
      {"id": "drive_to_cells", "pre": "drive", "post": "cells", "synapse": "bionet.exp_cond", "conn": {"FixedProb": 0.1}, "weight": 1.0, "delay_ms": 1.5, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]}
    ]
  },
  "record": {"duration_ms": 1000.0, "probes": [{"pop": "cells", "state": "v", "neurons": [0]}]},
  "layout": {"drive": [40.0, 0.0], "cells": [280.0, 0.0]},
  "steps": [
    {
      "id": "welcome",
      "title": "Welcome to BioNet",
      "body": {"type": "narrative", "text": "Welcome! In BioNet you build little brains out of neurons and watch them work.\n\nIn the middle you see two groups of neurons. The orange group on the left is called drive. Its neurons fire at random. Their spikes travel along the arrow to the blue group, called cells.\n\nPress Next when you are ready."}
    },
    {
      "id": "look_around",
      "title": "Look around",
      "body": {"type": "narrative", "text": "The canvas is like a map. You can move it and zoom in.\n\nDrag the empty background with the right mouse button to move. Scroll the mouse wheel over the blue group to zoom in. When you are close enough, every little circle is one neuron!"},
      "tasks": [{"kind": "pan"}, {"kind": "zoom_in", "min_zoom": 2.0}, {"kind": "select_pop", "pop": "cells"}],
      "demo": [
        {"at_ms": 0.0, "action": {"do": "say", "text": "Watch: I drag the background to move around."}},
        {"at_ms": 800.0, "action": {"do": "pan", "dx": 120.0, "dy": 0.0}},
        {"at_ms": 1600.0, "action": {"do": "pan", "dx": -120.0, "dy": 0.0}},
        {"at_ms": 2400.0, "action": {"do": "say", "text": "Now I click the blue group and zoom in on it."}},
        {"at_ms": 3000.0, "action": {"do": "select", "pop": "cells"}},
        {"at_ms": 3400.0, "action": {"do": "fit"}},
        {"at_ms": 4200.0, "action": {"do": "say", "text": "Close up, every little circle is one neuron."}}
      ]
    },
    {
      "id": "predict_run",
      "title": "Guess first: what happens when time runs?",
      "controls": {"visible": [{"pop": "cells", "name": "i_e"}, {"pop": "cells", "name": "v_th"}]},
      "body": {
        "type": "prediction",
        "prompt": "The blue neurons get a steady push (i_e = 300 pA). When you run the simulation, what will they do?",
        "answer": {"kind": "choice", "options": ["Nothing: they stay quiet", "They fire spikes again and again", "They light up once and stay lit"], "correct": 1},
        "explanation": "A steady push charges each neuron up until its voltage reaches the threshold. Then it fires a spike, drops back down and charges up again. So it fires again and again, like a clock."
      }
    },
    {
      "id": "first_run",
      "title": "Watch the neurons fire",
      "controls": {"visible": [{"pop": "cells", "name": "i_e"}, {"pop": "cells", "name": "v_th"}]},
      "run_ms": 1000.0,
      "body": {
        "type": "checkpoint",
        "conditions": [
          {"query": {"metric": "mean_rate", "pop": "cells", "window": {"t_start_ms": 200.0, "t_end_ms": 1000.0}}, "test": {"op": "ge", "value": 30.0}},
          {"query": {"metric": "first_spike_time", "pop": "cells", "window": {"t_start_ms": 0.0, "t_end_ms": 1000.0}}, "test": {"op": "lt", "value": 25.0}},
          {"query": {"metric": "spike_count", "pop": "drive", "window": {"t_start_ms": 0.0, "t_end_ms": 1000.0}}, "test": {"op": "gt", "value": 0.0}},
          {"query": {"metric": "v_max", "pop": "cells", "neurons": [0], "window": {"t_start_ms": 200.0, "t_end_ms": 1000.0}}, "test": {"op": "between", "lo": -51.0, "hi": -49.5}}
        ],
        "on_fail": "Something went wrong with this run. Press Start over and try again.",
        "explanation": "All 100 blue neurons fire again and again, about 40 times a second. Before every spike the voltage reaches the same top value, close to the threshold of -50 mV, and then drops back. The orange dots in the raster fire at random: they are the input."
      }
    },
    {
      "id": "transport",
      "title": "Run, pause, step",
      "body": {"type": "narrative", "text": "The bar at the top controls time.\n\n▶ Run starts time. ⏸ Pause stops it. Step moves time forward by one tiny step of 0.1 ms, so you can watch in slow motion. The speed slider makes time go faster or slower. The Space key also runs and pauses."},
      "tasks": [{"kind": "run", "min_ms": 100.0}, {"kind": "pause"}, {"kind": "step"}, {"kind": "change_speed"}],
      "demo": [
        {"at_ms": 0.0, "action": {"do": "say", "text": "I press Run. Time starts moving."}},
        {"at_ms": 500.0, "action": {"do": "run"}},
        {"at_ms": 2500.0, "action": {"do": "say", "text": "Now I press Pause. Time stops."}},
        {"at_ms": 2700.0, "action": {"do": "pause"}},
        {"at_ms": 3500.0, "action": {"do": "say", "text": "Step moves time forward by one tiny step of 0.1 ms."}},
        {"at_ms": 4000.0, "action": {"do": "step"}},
        {"at_ms": 4600.0, "action": {"do": "step"}},
        {"at_ms": 5200.0, "action": {"do": "say", "text": "The speed slider makes time go slower or faster."}},
        {"at_ms": 5600.0, "action": {"do": "speed", "slider": 0.5}},
        {"at_ms": 6000.0, "action": {"do": "run"}},
        {"at_ms": 8000.0, "action": {"do": "pause"}}
      ]
    },
    {
      "id": "probe",
      "title": "Listen to one neuron",
      "body": {"type": "narrative", "text": "In the raster plot at the bottom left, every dot is one spike. Each row is one neuron, and time goes to the right.\n\nYou can also listen to a single neuron. Zoom in on the blue group and click one neuron. Then run: the plot at the bottom right shows its voltage going up and down."},
      "tasks": [{"kind": "probe", "pop": "cells"}, {"kind": "see_trace", "pop": "cells", "min_samples": 500}],
      "demo": [
        {"at_ms": 0.0, "action": {"do": "say", "text": "I zoom in on the blue group."}},
        {"at_ms": 300.0, "action": {"do": "select", "pop": "cells"}},
        {"at_ms": 600.0, "action": {"do": "fit"}},
        {"at_ms": 1500.0, "action": {"do": "say", "text": "I click one neuron. Its voltage will show up in the plot below."}},
        {"at_ms": 2000.0, "action": {"do": "probe", "pop": "cells", "neuron": 0}},
        {"at_ms": 2500.0, "action": {"do": "run"}},
        {"at_ms": 6000.0, "action": {"do": "pause"}},
        {"at_ms": 6200.0, "action": {"do": "say", "text": "See the saw teeth? The voltage climbs, hits the threshold, spikes and drops back."}}
      ]
    },
    {
      "id": "reflect",
      "title": "Think about it",
      "body": {"type": "reflection", "prompt": "In your own words: what is a spike, and how does a neuron show that it is pushed harder?", "model_answer": "A spike is a short, all-or-none electrical pulse. Every spike looks the same. A neuron that is pushed harder does not make bigger spikes; it makes them more often."}
    }
  ],
  "recap": [
    "The canvas shows groups of neurons. Zoom in and each little circle is one neuron.",
    "Run, Pause and Step move time forward. The speed slider sets how fast.",
    "A spike is a short, all-or-none pulse. In the raster plot each dot is one spike.",
    "Click one neuron to see its voltage climb, spike and drop back."
  ],
  "quiz": [
    {"question": "What does one little circle inside a group stand for?", "options": ["One neuron", "One spike", "One connection"], "correct": 0, "why": "Each circle is one neuron. A group (a population) holds many neurons of the same kind."},
    {"question": "You press Step once. What happens?", "options": ["The simulation jumps to the end", "Time moves forward by one tiny step (0.1 ms)", "Every neuron fires once"], "correct": 1, "why": "Step moves time forward by exactly one time step, dt = 0.1 ms, so you can watch in slow motion."},
    {"question": "A neuron gets a stronger push. What changes?", "options": ["Its spikes get taller", "It fires more often", "Nothing at all"], "correct": 1, "why": "Spikes are all-or-none: they always look the same. A stronger push makes them come more often."}
  ]
}
```
Validation notes (already satisfied above): L005 prediction `predict_run`, L006 checkpoint `first_run`, L007 reflection `reflect`; L322 `predict_run` is followed by `first_run` (needs a run); checkpoint has no changeable params; the v_max query names neuron 0, which is probed.

---
## 7. Palette from the library (item C)

### 7.1 Embedding (`build.rs`, `src/embedded.rs`)
`crates/bionet-app/build.rs` (std only):
```rust
use std::{env, fs, path::{Path, PathBuf}};

fn sorted_entries(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) { Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(), Err(_) => vec![] };
    v.sort();
    v
}
fn lit(p: &Path) -> String { format!("{:?}", p.to_string_lossy()) }   // Debug of str = escaped literal

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../..");
    let (comp_dir, lesson_dir, ex_dir) = (root.join("components"), root.join("lessons"), root.join("examples"));
    for d in [&comp_dir, &lesson_dir, &ex_dir] { println!("cargo:rerun-if-changed={}", d.display()); }
    let mut out = String::from("// generated by build.rs\n");
    out.push_str("pub static COMPONENT_SOURCES: &[(&str, &str)] = &[\n");
    for p in sorted_entries(&comp_dir).into_iter().filter(|p| p.extension().is_some_and(|e| e == "bn")) {
        println!("cargo:rerun-if-changed={}", p.display());
        out.push_str(&format!("    ({:?}, include_str!({})),\n", p.file_name().unwrap().to_string_lossy(), lit(&p)));
    }
    out.push_str("];\npub static LESSON_SOURCES: &[(&str, &str)] = &[\n");
    for d in sorted_entries(&lesson_dir).into_iter().filter(|p| p.join("lesson.json").is_file()) {
        let f = d.join("lesson.json");
        println!("cargo:rerun-if-changed={}", f.display());
        out.push_str(&format!("    ({:?}, include_str!({})),\n", d.file_name().unwrap().to_string_lossy(), lit(&f)));
    }
    out.push_str("];\npub static EXAMPLE_SOURCES: &[EmbeddedExample] = &[\n");
    for d in sorted_entries(&ex_dir).into_iter().filter(|p| p.join("network.json").is_file()) {
        let opt = |name: &str| { let f = d.join(name); if f.is_file() { println!("cargo:rerun-if-changed={}", f.display()); format!("Some(include_str!({}))", lit(&f)) } else { "None".into() } };
        let net = d.join("network.json");
        println!("cargo:rerun-if-changed={}", net.display());
        out.push_str(&format!("    EmbeddedExample {{ slug: {:?}, network: include_str!({}), meta: {}, view: {} }},\n",
            d.file_name().unwrap().to_string_lossy(), lit(&net), opt("example.json"), opt("network.bionet-view.json")));
    }
    out.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("embedded.rs"), out).unwrap();
}
```
`src/embedded.rs`:
```rust
pub struct EmbeddedExample { pub slug: &'static str, pub network: &'static str, pub meta: Option<&'static str>, pub view: Option<&'static str> }
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

/// (file name, source). Embedded files, then files from $BIONET_COMPONENTS_DIR (*.bn) replacing same-named
/// embedded ones and adding new ones; result sorted by file name.
pub fn component_sources() -> Vec<(String, String)>
/// (dir name, lesson.json text). Embedded, then $BIONET_LESSONS_DIR/<dir>/lesson.json overrides by dir name; sorted.
pub fn lesson_sources() -> Vec<(String, String)>
pub fn example_sources() -> &'static [EmbeddedExample] { EXAMPLE_SOURCES }
```
Unreadable override files are skipped silently (an author tool, not a learner path). Test `embedded::tests::has_library`: `component_sources()` (with the env vars unset) contains `lif.bn`, `poisson.bn`, `exp_cond.bn`, `exp_cond_stdp.bn`, `surrogate_lif.bn` in this sorted order: `exp_cond.bn, exp_cond_stdp.bn, lif.bn, poisson.bn, surrogate_lif.bn`; `lesson_sources()` starts with `00_basics`, then `01_lif`.

### 7.2 Catalog from `.bn` (`src/library.rs`)
```rust
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentLoadError { pub file: String, pub message: String }
/// Compile every source with bionet_dsl::compile. Errors -> ComponentLoadError{file, message: first
/// diagnostic's Display}; warnings are ignored (the component loads). Duplicate ids: the later file is an
/// error "duplicate component id {id}". If zero components compile, returns Catalog::builtin().
pub fn catalog_from_sources(sources: &[(String, String)]) -> (Catalog, Vec<ComponentLoadError>)
pub fn load_catalog() -> (Catalog, Vec<ComponentLoadError>) { catalog_from_sources(&crate::embedded::component_sources()) }
```
Catalog order = file-name order. `builtin.rs` stays (fallback and existing tests). Every place that creates the real app (`main.rs`, `Headless::new`, shots) uses `load_catalog()`; unit tests of other modules keep `Catalog::builtin()`.

Tests (`library::tests`):
- `embedded_all_compile`: `load_catalog()` -> errors empty; ids in order `["bionet.exp_cond","bionet.exp_cond_stdp","bionet.lif","bionet.poisson","bionet.surrogate_lif"]`; for lif, poisson and exp_cond every ParamDecl (name, default, min, max, live) equals `Catalog::builtin()`'s.
- `bad_component_reported`: sources `[("bad.bn","component x {"), ("lif.bn", <embedded lif>)]` -> catalog ids `["bionet.lif"]`, one error with `file == "bad.bn"`.
- `fallback_when_empty`: sources `[("bad.bn","nope")]` -> catalog ids equal `Catalog::builtin()` ids; one error.

### 7.3 Palette grouping (`src/palette.rs`)
`palette_ui(ui, catalog, preferred_synapse, locked: bool) -> Vec<PaletteEvent>` (new `locked` argument; the app passes `self.lesson.is_some()`).
- If `locked`: show only the weak label `Finish or leave the lesson to build your own network.` and return no events.
- Heading `Neurons`: every `Kind::Neuron` component with `is_finished`: drag source as in app.md §22 (glyph `●`), label `"● {name}"`, hover text = `one_sentence`, plus a small `?` button right of it -> `PaletteEvent::ShowDocs(id)`.
- Heading `Inputs`: every `Kind::Input` (glyph `◆`), same behaviour.
- Heading `Synapses`: every `Kind::Synapse`: not draggable; a radio button per synapse labelled with its name, checked when it is the preferred synapse, hover = one_sentence, text under the group (weak): `New links use the checked synapse.`; selecting -> `PreferredSynapse(id)`; `?` button -> `ShowDocs(id)`.
- Heading `Other` only if some component has another kind (greyed, not draggable).
- Unfinished components as in app.md (greyed with the missing fields).
- Bottom: `[Load demo network]` (as before) and `[Browse examples]` -> `PaletteEvent::OpenGallery`.
`PaletteEvent` gains `ShowDocs(String)` and `OpenGallery`.

---

## 8. Flip, Tidy, Undo (items A and B)

### 8.1 Model field and geometry
`model.rs` `Population` gains two fields (layout/bookkeeping only):
```rust
pub flipped: bool,            // In ports on the right, Out ports on the left. Default false.
pub doc_id: Option<String>,   // document id this population had when it was loaded or last saved
```
`Projection` gains `pub doc_id: Option<String>`. `add_pop`/`add_proj` set `flipped: false, doc_id: None`. Fix every struct literal (grep `Population {` and `Projection {`). `structure_hash` does **not** hash `flipped` or `doc_id` (add an explicit comment). Test `hash_ignores_flip_and_doc_id`: demo, toggle `flipped` of p2 and set `doc_id` -> same hash.

`geom.rs`:
```rust
/// Like port_pos, but a flipped body has In ports on the right and Out ports on the left.
pub fn port_pos_flipped(body: Rect, dir: PortDir, k: usize, count: usize, flipped: bool) -> Pos2
// x = if (dir == PortDir::In) != flipped { body.left() } else { body.right() }; y as port_pos
```
`port_pos` stays (= `port_pos_flipped(.., false)`). Use `port_pos_flipped` with the population's `flipped` in: `NetworkModel::port_world_pos`, `hit.rs` port loop, `snap.rs::nearest_in_port`, `canvas.rs` port painting (every `port_pos(` call that refers to a population).

`links.rs`:
```rust
/// s0 = +1 when the out port faces right (pre not flipped), -1 when flipped; s3 = +1 when the in port faces
/// left (post not flipped), -1 when flipped.
pub fn link_geom_dirs(p0: Pos2, s0: f32, p3: Pos2, s3: f32, self_loop: bool, fan_index: usize, fan_count: usize) -> LinkGeom
//  not self loop: d = max(40, |p3.x - p0.x| * 0.5); p1 = p0 + (d*s0, 0); p2 = p3 - (d*s3, 0)
//  self loop:     p1 = p0 + (60*s0, -80); p2 = p3 + (-60*s3, -80)
//  fan offsets exactly as link_geom
pub fn link_geom(..) -> LinkGeom   // unchanged signature = link_geom_dirs(p0, 1.0, p3, 1.0, ..)
```
`hit::link_geoms` passes `s0 = if pre.flipped {-1.0} else {1.0}`, `s3 = if post.flipped {-1.0} else {1.0}`. The arrowhead keeps using `p3 - p2`, so it points the right way automatically.

Tests:
- `geom::tests::ports_flipped`: body (-40,-40)-(40,40): `port_pos_flipped(body, In, 0, 1, true) == (40,0)`; `(Out, 0, 1, true) == (-40,0)`; `(In, 0, 1, false) == (-40,0)`.
- `links::tests::flipped_dirs`: `link_geom_dirs((0,0), -1, (100,0), 1, false, 0, 1).pts == [(0,0),(-50,0),(50,0),(100,0)]`; `link_geom_dirs((0,0), 1, (100,0), -1, ..)` -> `[(0,0),(50,0),(150,0),(100,0)]`; flipped self loop `link_geom_dirs((-40,0), -1, (40,0), -1, true, 0, 1).pts == [(-40,0),(-100,-80),(100,-80),(40,0)]`.
- `hit::tests::flipped_ports`: pop p1 n=100 at (0,0) with `flipped = true`, zoom 1: screen (44,0) -> `Port(p1,"i_syn",In)`; (-47,0) -> `Port(p1,"spikes",Out)`.
- `snap::tests::flipped_in_port`: demo with p2 flipped: cursor at p2's In port (now on the right edge of p2's body) + (5,0) -> `nearest_in_port` returns p2/i_syn with distance 5.

### 8.2 Flip action
- `AppCommand::Flip` bound to `(Modifiers::NONE, Key::H, Flip, "Flip selected groups (inputs ↔ outputs)")`.
- Menu bar button `⇄ Flip` (tooltip `Turn the selected groups around: inputs on the right, outputs on the left. Handy for loops.`), Edit menu item `Flip  (H)`, and inspector button `⇄ Flip` for a single population. All disabled when no population is selected.
- `BioNetApp::flip_selection(&mut self)`: if no selected pops, return; `undo.record("Flip", None, &self.model)`; toggle `flipped` of every selected pop. Not structural (no rebuild). One undo step per press, whatever the number of pops.
- Test `app::tests::flip_one_undo_step`: demo, select p2 and p3, `flip_selection()` -> both flipped, `undo.undo_len() == 1`; undo -> both not flipped.

### 8.3 Tidy (`src/layout.rs`)
Constants:
```rust
pub const TIDY_COL_GAP: f32 = 160.0;   // world units between the right edge of one column and the left edge of the next
pub const TIDY_ROW_GAP: f32 = 60.0;    // world units between bodies in one column
pub const TIDY_SWEEPS: usize = 4;      // barycenter sweeps: down, up, down, up
pub const TIDY_ANIM_S: f64 = 0.3;
```
```rust
#[derive(Clone, Debug, PartialEq)]
pub struct TidyResult { pub pos: BTreeMap<PopId, Pos2>, pub flipped: BTreeMap<PopId, bool>, pub layer: BTreeMap<PopId, usize> }
pub fn tidy(model: &NetworkModel, catalog: &Catalog) -> TidyResult
pub fn apply_tidy(model: &mut NetworkModel, r: &TidyResult)      // sets pos and flipped of every pop
#[derive(Clone, Debug)]
pub struct TidyAnim { pub from: BTreeMap<PopId, Pos2>, pub to: BTreeMap<PopId, Pos2>, pub start_s: f64 }
impl TidyAnim { pub fn at(&self, now_s: f64) -> (BTreeMap<PopId, Pos2>, bool /*finished*/) }
// t = clamp((now - start)/TIDY_ANIM_S, 0, 1); e = 1 - (1 - t)^3; pos = from + (to - from) * e; finished = t >= 1
```
Algorithm of `tidy` (deterministic; no clocks, no hashing):
1. Nodes = `model.pops` keys (PopId ascending). Edges = projections `(pre, post)` with `pre != post` (self loops ignored), in ProjId order. `succ[v]` = posts of edges from v, sorted ascending, deduplicated.
2. Back edges: iterative DFS over roots in PopId order (each unvisited node is a root); visit successors in ascending PopId order; an edge to a node currently on the DFS stack is a back edge. `dag` = all edges minus back edges.
3. Layers: `has_input = any pop whose component kind is Kind::Input`. Process nodes in a topological order of `dag` (Kahn's algorithm, always taking the smallest ready PopId). `layer(v) = 0` if v's kind is Input; else `max(layer(u) + 1)` over dag predecessors u; with no dag predecessors: `1` if `has_input` else `0`.
4. Order inside layers: initial order = PopId ascending. Neighbours of v in layer L±1 = every edge (including back edges, excluding self loops) whose other end is in that layer, in either direction. Sweep s in 0..TIDY_SWEEPS: s even = down (layers 1..=max, compare with L-1), s odd = up (layers max-1 down to 0, compare with L+1). For each layer in sweep order: key(v) = mean index of v's neighbours in the reference layer, or v's own current index (as f64) if it has none there; stable sort by key (`f64::total_cmp`).
5. Positions: `w_col(L)` = max body width (`body_rect(pos, size).width()`) in layer L. `left(0) = 0`, `left(L+1) = left(L) + w_col(L) + TIDY_COL_GAP`; `x = left(L) + w_col(L)/2`. In each layer, `total = Σ h + TIDY_ROW_GAP * (n-1)`; `top = -total/2`; going down the order, `y = top + h/2`, then `top += h + TIDY_ROW_GAP`. Positions are body centres (what `Population::pos` stores).
6. Flip: for each pop v, among incoming edges (all edges incl. back edges, excluding self loops) count `right` = pre layer > layer(v) and `left` = pre layer < layer(v); `flipped(v) = right > left` and `right * 2 > incoming_count`. (Strict majority of all incoming links from the right.)

UI:
- Menu bar button `✦ Tidy` (tooltip `Arrange the populations neatly`) and Edit menu item `Tidy up the network`. Disabled with no populations.
- `BioNetApp::tidy_now(&mut self, animate: bool)`: `undo.record("Tidy", None, &self.model)`; `r = tidy(..)`; set every `flipped` from r at once; if `animate && !settings.reduce_motion`: `tidy_anim = Some(TidyAnim{from: current positions, to: r.pos, start_s: now_s})`; else set positions at once. When the animation finishes (or immediately without animation), `pending_fit = true`. While `tidy_anim` is Some, each frame (before panels) writes `at(now_s)` positions into the model and requests a repaint; any primary press on the canvas, any undo/redo, save, or structural edit first finishes the animation (positions = `to`).
- Lessons and examples without positions call `tidy_now(false)`.

Tests (`layout::tests`, catalog = `Catalog::builtin()`):
- `demo_positions`: `NetworkModel::demo` -> layers p1 0, p2 1, p3 2 (j3 p3->p2 is the back edge); positions p1 (55,0), p2 (376,0), p3 (700,0); no flips. (Widths: p1 n=200 -> 110, p2 n=1000 -> 212, p3 n=250 -> 116.)
- `lesson_networks`: lesson 1's network via `from_spec` -> cell_a (40,-60), cell_b (40,60) (no Input, both layer 0, bodies 80x60); lesson 0's -> drive (40,0), cells (280,0).
- `barycenter_uncrosses`: pops I1 (p1, poisson), I2 (p2, poisson), A (p3, lif), B (p4, lif); projections I1->B, I2->A -> I1 (40,-61), I2 (40,61), B (280,-70), A (280,70). (Poisson n=50 body 80x62, lif n=100 body 80x80.)
- `flips_feedback_target`: X (p1 poisson), Y (p2), Z (p3), W (p4) lif; projections X->Y, Y->Z, Z->W, W->Y, Z->Y -> layers 0,1,2,3; `flipped` == {p2: true, p1/p3/p4: false}.
- `idempotent`: for demo and for a 12-pop network (built deterministically: pops p1..p3 poisson, p4..p12 lif; projections `(p(i), p(i+3))` for i in 1..=9 and `(p12, p4)`), `tidy` of the tidied model gives the same `TidyResult`.
- `no_overlap`: for all of the above, all pairs of body rects at the tidied positions are disjoint (`!a.intersects(b)`).
- `undo_restores_exact` (in `app::tests`): demo, move p1 to (-123.5, 7.25), `tidy_now(false)`, undo -> every pop's `pos` and `flipped` equal the pre-tidy values exactly.
- `anim_eases`: TidyAnim from (0,0) to (100,0), start 0: `at(0.15)` x == 87.5 (e = 1 - 0.5^3), `at(0.3)` finished.

### 8.4 Undo (`src/undo.rs`)
```rust
pub const UNDO_MAX: usize = 200;
#[derive(Clone, Debug, PartialEq)]
pub enum UndoKey { Param(PopId, String), ProjParam(ProjId, String), Weight(ProjId), Delay(ProjId), Size(PopId), Rename(PopId), Dt, LessonControl(String, String) }
#[derive(Clone, Debug)]
pub struct UndoEntry { pub label: String, pub model: NetworkModel }
#[derive(Clone, Debug, Default)]
pub struct UndoStack { past: Vec<UndoEntry>, future: Vec<UndoEntry>, last_key: Option<UndoKey>, sealed: bool, pub rev: u64 }
impl UndoStack {
    /// Call BEFORE mutating, with the model as it is now. If !sealed and key.is_some() and key == last_key,
    /// nothing is pushed (coalesced); else push UndoEntry{label, model: before.clone()}, clear future,
    /// drop the oldest past entry beyond UNDO_MAX. Then last_key = key, sealed = false, rev += 1.
    pub fn record(&mut self, label: &str, key: Option<UndoKey>, before: &NetworkModel);
    pub fn seal(&mut self);                                   // sealed = true
    /// Swap: push UndoEntry{label, model: current.clone()} to future, replace *current with the popped
    /// model, keep the larger id counters (current.alloc.max_with(&old_alloc) before replacing), seal, rev += 1.
    pub fn undo(&mut self, current: &mut NetworkModel) -> Option<String>;
    pub fn redo(&mut self, current: &mut NetworkModel) -> Option<String>;
    pub fn clear(&mut self);
    pub fn can_undo(&self) -> bool; pub fn can_redo(&self) -> bool;
    pub fn undo_len(&self) -> usize; pub fn undo_label(&self) -> Option<&str>; pub fn redo_label(&self) -> Option<&str>;
}
```
`ids.rs`: `impl IdAllocator { pub fn max_with(&mut self, other: &IdAllocator) }` (each counter becomes the max), so PopIds are never reused after an undo.

Where `record` is called (labels verbatim):
| Event (in `app.rs`) | Label | Key |
|---|---|---|
| palette create / drop create | `Add {component name}` | None |
| `Action::CreateProjection` in the canvas output | `Connect` | None (snapshot = the frame-start clone, see below) |
| drag gesture ends (`Action::CommitMove`) | `Move` | None (snapshot = `drag_start_model`) |
| delete selection | `Delete` | None |
| inspector Rename / Size / Param / Proj edits | `Rename` / `Resize` / `Change {name}` / `Change link` | Rename(p) / Size(p) / Param(p,name) / ProjParam(j,name), Weight(j), Delay(j) |
| lesson slider | `Change {name}` | LessonControl(pop, name) |
| flip, tidy, problem fix, load demo, "Show me the answer", sim dt change | `Flip`, `Tidy`, fix label, `Load demo`, `Show the answer`, `Change time step` | None (dt: Dt) |
Frame-start clone: in `frame()`, before the central panel, `let before_canvas = self.model.clone();`. After the canvas: if the actions contain `CreateProjection`, `undo.record("Connect", None, &before_canvas)`. For moves: if the actions contain a `MovePops` and `drag_start_model` is None, set `drag_start_model = Some(before_canvas.clone())`; on `CommitMove`, `undo.record("Move", None, &drag_start_model.take().unwrap())`; when the interaction state is `Idle` and no CommitMove happened this frame (Escape revert), set `drag_start_model = None`.
Seal: at the end of every frame, if `ctx.input(|i| i.pointer.any_released())`, `undo.seal()`; any non-coalescing record also seals implicitly (different key).
Undo/redo (`AppCommand::Undo` = Ctrl+Z, `Redo` = Ctrl+Shift+Z and Ctrl+Y; menu buttons `↶ Undo` / `↷ Redo` with tooltip `Undo: {label}` / `Redo: {label}`, disabled when empty): finish any tidy animation, then `undo.undo(&mut model)`, then `selection.prune`, `probes.prune`, `interaction = Idle`, toast `Undid: {label}` / `Redid: {label}`. In lesson mode the stack is cleared on every step change and on lesson start/leave.
Tests (`undo::tests`): `record_and_undo` (record, mutate, undo restores, redo re-applies, labels); `coalesce_same_key` (3 records with the same Param key -> undo_len 1; after `seal()` a 4th -> 2); `different_key_pushes`; `cap_200` (205 records with None -> undo_len 200); `ids_never_reused` (demo, record, add_pop -> p4, undo, add_pop -> p5).

---

## 9. Model and document changes

### 9.1 `NodeView.flipped` in bionet-doc (scoped grant)
In `crates/bionet-doc/src/view.rs`:
```rust
pub struct NodeView {
    pub pos: [f64; 2],
    pub collapsed: bool,
    /// Layout only (never hashed, never in the document): ports mirrored left-right.
    #[serde(default, skip_serializing_if = "is_false")]
    pub flipped: bool,
}
fn is_false(b: &bool) -> bool { !*b }
```
Update the two `NodeView { .. }` literals in `set_pos`/`set_collapsed` with `flipped: false`, and add `pub fn set_flipped(&mut self, id: &str, flipped: bool)` (inserts with pos [0,0], collapsed false if absent). `skip_serializing_if` keeps every existing golden view JSON byte-identical. Add to `tests/suite/view.rs`: `flipped_roundtrip` (a view with one flipped node round-trips; a view JSON without `flipped` parses with `false`; a non-flipped node serializes without a `flipped` key). The document hash is unaffected (views are never hashed, doc plan D13).
(Grant approved; the following fallback is NOT used.) Fallback if the coordinator withdraws the grant: do not touch bionet-doc; write flips into an app-owned sidecar `<name>.bionet-layout.json` = `{"flipped": ["exc", ...]}` (sorted ids) next to the view file, and record this under Deviations.

### 9.2 Selection: pinned probes (`selection.rs`)
`ProbeSet` gains `pub pinned: BTreeMap<PopId, Vec<u32>>`. `desired()` returns, per pop with a probe state, the sorted, deduplicated union of the MRU neurons and `pinned[pop]`. `prune` also drops pinned entries of removed pops and indices `>= size`. Test `pinned_union`: demo, pinned {p2: [0]}, touch p2#5 -> desired {p2: [0, 5]}.

### 9.3 `NetworkModel::from_spec` (`model.rs`)
```rust
/// Build a model from a NetworkSpec (lessons). Pops are added in spec order (PopIds 1..), named by their
/// spec id; sizes and params copied (by name); projections added in spec order with pre_port = the pre
/// component's first Out port of type Spikes, post_port = the post component's first In port whose type
/// equals the synapse's single non-Spikes Out port type; conn, weight, delay, params copied.
/// Positions: layout[id] if present, else (0,0). Returns the model and spec id -> PopId.
pub fn from_spec(spec: &NetworkSpec, catalog: &Catalog, layout: &BTreeMap<String, [f64; 2]>)
    -> Result<(NetworkModel, BTreeMap<String, PopId>), String>
```
Errors (exact text): unknown or unfinished component `"population {id}: component {c} is not available"`; projection with unknown pop `"projection {id}: unknown population {p}"`; no matching ports `"projection {id}: no matching ports"`. `dt_ms`, `seed` copied. Test `from_spec_lesson1`: lesson 1's network -> PopIds 1, 2, names "cell_a", "cell_b", `to_spec()` pops have the lesson's params (same names and values; ids p1/p2). `from_spec_lesson0`: lesson 0 -> one projection `j1` p1 -> p2, pre_port "spikes", post_port "i_syn", conn FixedProb(0.1), params tau_syn 5, e_rev 0.

---
## 10. Files, settings, progress (items 8, 9, 11)

### 10.1 Paths and atomic writes (`src/storage.rs`)
```rust
#[derive(Clone, Debug, Default)]
pub struct Paths { pub config: Option<PathBuf>, pub docs: Option<PathBuf> }   // None = no disk I/O (tests)
impl Paths {
    /// config: $BIONET_HOME, else (Windows) %APPDATA%\BioNet, else $XDG_CONFIG_HOME/bionet, else $HOME/.config/bionet.
    /// docs ("My networks"): $BIONET_DOCS_DIR, else (Windows) %USERPROFILE%\Documents\BioNet, else $HOME/BioNet.
    pub fn from_env() -> Paths;
    pub fn settings(&self) -> Option<PathBuf>   // config/settings.json
    pub fn progress(&self) -> Option<PathBuf>   // config/progress.json
    pub fn recent(&self) -> Option<PathBuf>     // config/recent.json
    pub fn autosave(&self) -> Option<PathBuf>   // config/autosave.bionet.json (view: autosave.bionet-view.json)
    pub fn crash_log(&self) -> Option<PathBuf>  // config/crash.log
}
/// Create parent dirs; write `.{file_name}.{pid}.tmp` in the same folder; sync_all; rename over `path`;
/// on any error remove the temp file and return the error.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()>;
pub fn read_json<T: serde::de::DeserializeOwned + Default>(path: Option<&Path>) -> T  // missing/invalid -> Default
pub fn write_json<T: serde::Serialize>(path: Option<&Path>, v: &T)                    // pretty; errors -> eprintln, ignored
pub fn view_path_for(doc_path: &Path) -> PathBuf   // "x.bionet.json" -> "x.bionet-view.json"; otherwise append ".view.json"
```
Tests (`storage::tests`, in a fresh dir under `std::env::temp_dir()/bionet-learn-test-<pid>-<name>`): `atomic_write_replaces` (write "a", then "b" -> reads "b", no `.tmp` file left in the folder); `read_json_default_on_missing_and_garbage`; `view_path`.

### 10.2 Progress and recent files (minimal item 11)
```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Progress { pub lessons: BTreeMap<String /*lesson id*/, LessonProgress> }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct LessonProgress { pub completed: bool, pub steps_done: u32, pub steps_total: u32 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Recent { pub files: Vec<String> }      // newest first, max 10, deduplicated
impl Recent { pub fn push(&mut self, path: &str) }
impl Progress { pub fn record(&mut self, id: &str, done: u32, total: u32, completed: bool) } // never downgrades: completed stays true; steps_done = max
```
Progress is written whenever a step becomes done and on lesson completion. Tests: `recent_dedup_cap` (push 12 paths and a repeat -> 10, repeat first); `progress_never_downgrades`.

### 10.3 Settings and accessibility (`src/settings.rs`, item 9)
```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)] #[serde(default)]
pub struct Settings { pub text_scale: f32, pub reduce_motion: bool, pub high_contrast: bool, pub autosave: bool }
impl Default for Settings { /* 1.0, false, false, true */ }
impl Settings { pub fn sanitized(self) -> Self }   // text_scale clamped to [0.8, 1.6]; NaN -> 1.0
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look { pub reduce_motion: bool, pub high_contrast: bool }
pub fn apply_to_ctx(ctx: &egui::Context, s: &Settings)
// ctx.set_zoom_factor(s.text_scale); ctx.all_styles_mut(|st| st.visuals.override_text_color =
//   if s.high_contrast { Some(Color32::WHITE) } else { None };
//   and when high_contrast: st.visuals.widgets.noninteractive.bg_stroke.width = 1.5, widgets.inactive.bg_stroke =
//   Stroke::new(1.5, Color32::from_gray(200)))
pub fn settings_window(ctx: &egui::Context, open: &mut bool, s: &mut Settings) -> SettingsOut
pub struct SettingsOut { pub changed: bool, pub reset_progress: bool }
```
Call `apply_to_ctx` once at startup and whenever `changed`; write settings on change.
Effects of `Look` (passed into the canvas state and plots):
- `reduce_motion`: neurons are never drawn in the spike-flash colour (`history.flashing` ignored), the problem/HUD highlight is a steady outline instead of a pulse, Tidy jumps instead of animating, the celebration has no confetti and no slide.
- `high_contrast`: canvas background `Color32::BLACK` instead of `colors::CANVAS_BG`, selection outline 3.0 px (instead of 2), hover outline 2.5 px, link width +1.5 px, population label text white, port circles get a 1 px white rim.
Settings window (`egui::Window::new("Settings")`, resizable false, collapsible false):
- `Text size` slider over `text_scale` 0.8..=1.6, step 0.1, shown as percent (`{:.0}%`).
- checkbox `Reduce motion (no spike flashes, no confetti, no sliding)`.
- checkbox `High contrast (brighter text and outlines)`.
- checkbox `Save my network automatically every 10 seconds`.
- button `Reset lesson progress…` -> inline confirm `Forget which lessons you finished?` with `[Yes, reset]` `[Cancel]`.
Tests: `sanitize_clamps` (3.0 -> 1.6, 0.1 -> 0.8, NaN -> 1.0); `settings_json_defaults` (`{}` parses to defaults; unknown keys ignored, i.e. no deny_unknown_fields here).

### 10.4 Document conversion and file I/O (`src/docio.rs`, item 8)
```rust
#[derive(Clone, Debug, PartialEq)]
pub struct DocExtras { pub meta: bionet_doc::Meta, pub instruments: BTreeMap<String, bionet_doc::Instrument>, pub protocol: bionet_doc::Protocol }
impl Default for DocExtras { /* meta {title "Untitled", description ""}, no instruments, protocol {1000.0, []} */ }
/// Model -> document + view. Ids: pop.doc_id if Some, valid (`is_valid_id`) and unused, else
/// make_id(&doc, &pop.name, "pop"); projections: doc_id or make_id(&doc, &format!("{pre_id}_to_{post_id}"), "link").
/// Population { label: name, component, size, params: only values that differ (bitwise) from the decl default }.
/// Projection { label: "{pre name} → {post name}", pre: Endpoint{pre_id, pre_port}, post: Endpoint{post_id, post_port},
/// synapse, conn (AllToAll|FixedProb{p}|OneToOne|FixedInDegree{k}), weight, delay_ms, params: non-default only }.
/// sim {dt_ms, seed}; groups empty; meta/instruments/protocol from extras (meta.title = title).
/// View: zoom = view.zoom, pan = [offset.x, offset.y], nodes[id] = NodeView{pos, collapsed: false, flipped}.
/// Returns the chosen ids so the caller can store them back into doc_id.
pub fn model_to_document(model: &NetworkModel, catalog: &Catalog, view: &ViewTransform, title: &str, extras: &DocExtras)
    -> (bionet_doc::Document, bionet_doc::ViewState, BTreeMap<PopId, String>, BTreeMap<ProjId, String>)
pub struct Loaded { pub model: NetworkModel, pub view: Option<ViewTransform>, pub extras: DocExtras, pub needs_tidy: bool }
/// Document (+ optional view) -> model. Refuses documents with groups:
///   Err("This file uses groups. This version of BioNet cannot open groups yet.")
/// Populations in key order (PopIds 1..): add_pop(catalog, component, pos) else
///   Err(format!("“{id}” uses the component {c}, which BioNet does not have."))
/// then name = label, size, every param override, doc_id = Some(id), flipped from the view.
/// Projections in key order: both endpoint nodes must be populations, else Err(format!("Link “{id}” connects
///   to “{node}”, which is not a population.")); add_proj with the endpoint ports and the synapse, then conn,
///   weight, delay, params, doc_id. dt and seed copied. needs_tidy = view is None or any population has no NodeView.
pub fn document_to_model(doc: &bionet_doc::Document, view: Option<&bionet_doc::ViewState>, catalog: &Catalog) -> Result<Loaded, String>
pub fn save_files(path: &Path, doc: &bionet_doc::Document, view: &bionet_doc::ViewState) -> std::io::Result<()>
// write_atomic(path, doc.to_json()), then write_atomic(view_path_for(path), view.to_json())
pub fn open_files(path: &Path, catalog: &Catalog) -> Result<Loaded, String>
// read doc (Document::from_json, LoadError Display -> Err), read view if the view file exists (errors -> ignored, None)
pub fn slug_file_name(title: &str) -> String   // bionet_doc::slugify(title, "network") + ".bionet.json"
```
Tests (`docio::tests`):
- `roundtrip_demo`: demo with p2 flipped and moved -> `model_to_document` -> `document_to_model` -> same pops (names, components, sizes, params, positions, flipped), same projections (pre/post by name, ports, synapse, conn by match, weight, delay, params), dt, seed; `needs_tidy == false`.
- `ids_stable`: save twice (storing returned ids into doc_id between) -> identical JSON bytes; renaming a pop keeps its id.
- `doc_json_is_canonical`: `doc.to_json()` ends with `\n` and parses with `Document::from_json`; `doc.compile(&doc_catalog)` is Ok, where `doc_catalog` is a `bionet_doc::Catalog` filled with `Catalog::builtin().all()`.
- `groups_refused`, `unknown_component_refused` (exact messages above).
- `files_roundtrip`: `save_files` + `open_files` in a temp dir.

### 10.5 Menu bar, file windows, autosave, unsaved prompt (`src/filemenu.rs`)
State in `BioNetApp`:
```rust
pub struct DocState { pub path: Option<PathBuf>, pub title: String /* "Untitled" */, pub saved_rev: u64, pub extras: DocExtras }
pub enum PendingAction { New, Open(PathBuf), OpenExample(usize), LoadDemo, StartLesson(usize), Quit }
pub enum FileWindow { Open { path_text: String }, SaveAs { name: String, overwrite_confirm: bool } }
// BioNetApp fields: doc: DocState, recent: Recent, pending: Option<PendingAction>, file_window: Option<FileWindow>,
//                   restore_offer: bool, allow_close: bool, autosave_due_s: f64
```
`dirty()` = `undo.rev != doc.saved_rev && !model.pops.is_empty()`.
`request(action)`: if `dirty()` and the lesson is not active -> `pending = Some(action)` (shows the prompt); else perform it now. Every action that replaces the model goes through `request`: New, Open, Open recent, Open example, Load demo (palette button and empty-canvas button), Start lesson, Quit.

Menu bar: `Panel::top("menu")` shown **before** `Panel::top("transport")`, using `egui::MenuBar::new().ui(ui, |ui| ..)`:
- `File`: `New` (Ctrl+N), `Open…` (Ctrl+O), `Open recent ▸` (submenu: each recent path's file name, hover = full path; `Clear recent files`; `(nothing yet)` greyed when empty), separator, `Save` (Ctrl+S), `Save as…`, separator, `Examples…`, separator, `Settings…`, `Quit`.
- `Edit`: `Undo` / `Redo` (with labels), `Flip  (H)`, `Tidy up the network`, `Delete selection`.
- `View`: `Fit everything  (F)`, `Reset view  (0)`, checkbox `Frame-time overlay  (F12)`.
- `Lessons`: one item per lesson `Lesson {n}: {title}` (with `✓ ` prefix when completed) -> `request(StartLesson(i))`.
- `Help`: `Keyboard and mouse…` (the existing help window), `Show the crash log` (window with the log's last 200 lines or `No crash log. Good news!`), `About BioNet` (window: `BioNet {version}` and `A simulator for learning how real neurons work.`).
- Right-aligned in the same row (right-to-left layout): `⚙` (tooltip `Settings`), `↷ Redo`, `↶ Undo`, `⇄ Flip`, `✦ Tidy`.
- During a lesson: Save, Save as, New, Open, Open recent, Examples are disabled with hover `Leave the lesson first.`
- Window title (via `ctx.send_viewport_cmd(ViewportCommand::Title(..))` only when it changes): `BioNet — {title}` plus ` •` when dirty; `BioNet — Lesson {n}` in a lesson.

Shortcuts added to `SHORTCUTS` (put the Ctrl+Shift+Z entry BEFORE Ctrl+Z; `consume_key` matching may ignore extra Shift):
```rust
(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z, Redo, "Redo"),
(Modifiers::COMMAND, Key::Z, Undo, "Undo"),
(Modifiers::COMMAND, Key::Y, Redo, "Redo"),
(Modifiers::NONE, Key::H, Flip, "Flip selected groups (inputs ↔ outputs)"),
(Modifiers::COMMAND, Key::S, Save, "Save"),
(Modifiers::COMMAND, Key::O, Open, "Open"),
(Modifiers::COMMAND, Key::N, New, "New network"),
```
(If `Modifiers::plus` does not exist, write the struct literal `Modifiers { shift: true, ..Modifiers::COMMAND }`.) `AppCommand` gains `Undo, Redo, Flip, Save, Open, New`; the existing `table_unique` and `every_command_bound` tests must still pass.

Save: no path -> open SaveAs. With a path: finish tidy animation; `model_to_document` (title = doc.title); `save_files`; store returned ids into `doc_id`; `doc.saved_rev = undo.rev`; `recent.push`; write recent; toast `Saved {file name}`. On error toast `Could not save: {error}`.
Save-as window (`egui::Window::new("Save as")`): text `Your networks are saved in:` + docs folder path (weak); `Name` single-line field (default = doc.title); live preview `File: {slug_file_name(name)}`; if the file exists: `There is already a network called this. Replace it?` with `[Replace]` `[Cancel]`; else `[Save]` `[Cancel]`. Enter = Save. Saving sets `doc.path` and `doc.title = name`.
Open window (`egui::Window::new("Open a network")`): list of `*.bionet.json` in the docs folder sorted by modified time, newest first (button per file showing the title part and the date `YYYY-MM-DD HH:MM` computed from the UNIX time without extra crates: write a small `civil_from_days` helper), then `Or type a full path:` text field + `[Open]`, `[Cancel]`. Errors -> toast `Could not open: {message}`. After open: model replaced, `undo.clear()`, `doc.saved_rev = undo.rev`, view from the file or `pending_fit`, `tidy_now(false)` if `needs_tidy`, recent pushed.
New: empty model, `DocState::default()`, undo cleared, history reset, `pending_fit = true`.
Unsaved prompt (`egui::Modal::new(Id::new("unsaved")).show(ctx, ..)`): heading `Save your changes?`, text `“{title}” has changes that are not saved yet.`, buttons `[Save]` (save, then perform the pending action; if save opens the Save-as window, perform after it saves; cancelling it drops the action) `[Don't save]` (perform now) `[Cancel]` (drop it).
Quit: in `frame()`, `if ctx.input(|i| i.viewport().close_requested())` and `dirty()` and `!allow_close` -> `ctx.send_viewport_cmd(ViewportCommand::CancelClose)` and `pending = Some(Quit)`. Performing Quit: `allow_close = true`, delete the autosave files, `ctx.send_viewport_cmd(ViewportCommand::Close)`. File > Quit with a clean doc sends Close directly. A clean close (not dirty) also deletes the autosave.
Autosave: if `settings.autosave` and not in a lesson and `dirty()` and `now_s >= autosave_due_s`: write the document + view to `paths.autosave()` (the same converter; title = doc.title), `autosave_due_s = now_s + 10.0`. Errors -> eprintln only.
Restore offer: at startup (`BioNetApp::startup`, §19.1), if the autosave file exists, `restore_offer = true`; show `egui::Modal`: heading `Pick up where you left off?`, text `BioNet saved your last network automatically.`, buttons `[Restore it]` (open it; `doc.path = None`, title from the file's meta, it stays dirty: `saved_rev = u64::MAX`) and `[Start fresh]` (delete the autosave).
Tests (`filemenu::tests`, pure logic on `BioNetApp` with `Paths` in a temp dir and a ScriptedClient as in app.md §27): `dirty_after_edit_clean_after_save`; `request_prompts_when_dirty` (dirty -> `request(New)` sets `pending`, model unchanged; `resolve_pending(DontSave)` -> model empty); `autosave_written_and_offered` (edit, advance `now_s` by 11 s, call `autosave_tick()` -> file exists; a new app via `startup` with the same Paths has `restore_offer == true`); `save_as_then_open_roundtrip`.

---

## 11. Examples gallery (item D; `src/examples.rs`)

`docs/plans/content.md` owns the example files and their schema. It did not exist when this plan was written; this loader follows the shape the coordinator announced. If content.md exists when you execute and its schema differs, follow content.md for the struct fields and record the change under Deviations.
- Files: `examples/<slug>/network.json` (a bionet-doc `Document`, canonical JSON), `examples/<slug>/example.json` (metadata), optional `examples/<slug>/network.bionet-view.json` (a `ViewState`).
```rust
#[derive(Clone, Debug, Default, Deserialize)] #[serde(default)]   // tolerant: no deny_unknown_fields
pub struct ExampleMeta { pub title: String, pub one_line: String, pub difficulty: u8, pub tags: Vec<String>, pub what_to_watch: String, pub try_this: Vec<String> }
#[derive(Clone, Debug)]
pub struct ExampleEntry { pub slug: String, pub meta: ExampleMeta, pub doc: Result<bionet_doc::Document, String>, pub view: Option<bionet_doc::ViewState> }
pub fn load_examples() -> Vec<ExampleEntry>     // from embedded::example_sources(); meta missing or invalid -> title = slug
pub fn gallery_window(ctx: &egui::Context, open: &mut bool, examples: &[ExampleEntry]) -> Option<usize>  // Some(i) = Open clicked
pub fn what_to_watch_note(ctx: &egui::Context, canvas: Rect, ex: &ExampleEntry, open: &mut bool)
```
Gallery (`egui::Window::new("Examples")`, default size 640x520, scroll area): intro `Pick a network to open. You can change anything you like.`; if empty: `No examples yet.`; else a 2-column `egui::Grid` of cards (`egui::Frame::group`), each: title (strong), one-liner (wrapped), difficulty dots `●○○`/`●●○`/`●●●` followed by ` Easy`/` Medium`/` Hard` (difficulty clamped to 1..=3; text, not colour only), tags as small framed labels, `[Open]` button (disabled with hover `This example has a mistake: {err}` when `doc` is Err). Open -> `request(OpenExample(i))`: document_to_model with the example view; title = meta.title; `doc.path = None`; clean (`saved_rev = rev`); `current_example = Some(i)`; `show_watch_note = true`; tidy if needed; fit.
"What to watch" note: `egui::Area` anchored at the canvas's right-top (`canvas.right_top() + vec2(-12, 12)`, pivot RIGHT_TOP), max width 300, framed: heading `What to watch`, the text, then `Try this:` and one bullet per `try_this` entry, and a `✕` button (hover `Hide this note`). Cleared (`current_example = None`) by New, Open, lesson start, Load demo.
Entry points: empty-canvas button `Browse {n} examples` (§15.1), palette `[Browse examples]`, File > `Examples…`.
Tests (`examples::tests`): `every_example_loads_and_builds`: for every embedded example: meta parses, `doc` is Ok, `doc.compile(&doc_catalog)` is Ok (doc_catalog from `load_catalog()`), `document_to_model` is Ok, and a `MockEngine` (ManualClock) given Hello, the LoadComponent of every used component and `Build(model.to_spec())` answers `Built` with no `Error`. If every component used is in `REF_SUPPORTED`, the same with `RefClient`. With zero embedded examples the test passes trivially and prints `no examples embedded`.

---
## 12. Lessons in the app (items 1, 4, 5, 7)

### 12.1 Overview of the flow
1. Lessons are parsed at startup from `embedded::lesson_sources()` with `Lesson::from_json`, then `validate_with_components(&l, catalog.all())`. Broken lessons stay in the list, greyed, with their first error.
2. Start lesson i -> `LessonRun::start` builds the model from the lesson network (`from_spec` + layout or Tidy), pins the lesson's record probes, opens the Lesson tab, clears undo, enters step 0.
3. Each step: the lesson card shows the step; tasks and conditions tick live; experiments run through the normal engine path and are graded by `bionet_lesson::check`.
4. When every step is done: celebration overlay, recap, "Remember:", quick check, progress saved.

### 12.2 Types (`src/lesson/run.rs`)
```rust
pub struct LessonEntry { pub dir: String, pub number: usize /* 1-based, list order */, pub lesson: Result<Lesson, String> }
pub fn load_lessons(catalog: &Catalog) -> Vec<LessonEntry>
// error text: LessonLoadError Display (first line) or the first LessonError of validate_with_components ("[L104] network: ...")

#[derive(Clone, Debug, Default)]
pub struct StepState {
    pub tasks_done: Vec<bool>,            // latched, len = step.tasks.len()
    pub answer: Option<LearnerAnswer>,    // prediction (locked) or reflection text
    pub draft_numeric: f64, pub draft_choice: Option<usize>, pub draft_text: String,
    pub report: Option<StepReport>,       // from bionet_lesson::check after the last finished run of this step
    pub hints_shown: usize,
    pub answer_shown: bool,               // "Show me the answer" used
    pub done: bool,
}
pub struct Capture {
    pub step: usize, pub run_steps: u64, pub armed: bool /* true after the Built event of this run */,
    pub frames: Vec<bionet_proto::Event>,  // remapped Frame events, steps 1..=run_steps
    pub layout: ProbeLayout,               // app probe layout right after the build
    pub overrides: Vec<ParamSet>,          // learner values of the changeable params
    pub live: Vec<Option<bool>>,           // per condition (prediction: per observe query): None = waiting
    pub from_demo: bool,
}
pub struct LessonRun {
    pub entry: usize, pub lesson: Lesson, pub current: usize, pub steps: Vec<StepState>,
    pub pop_map: BTreeMap<String, PopId>, pub results: LessonResults, pub capture: Option<Capture>,
    pub obs_base: UiCounters, pub hud_collapsed: bool, pub demo: Option<DemoRun>,
    pub celebrate: Option<Celebration>, pub completed: bool,
}
```
`BioNetApp` gains `pub lessons: Vec<LessonEntry>, pub lesson: Option<LessonRun>, pub engine_name: Option<String>, pub counters: UiCounters`. `pump_engine` stores `engine_name = Some(engine)` on `Event::Ready`.

### 12.3 Runner rules (`impl BioNetApp` in `src/lesson/run.rs`; the methods are on BioNetApp because they touch model, engine and transport)
```rust
pub fn start_lesson(&mut self, entry: usize) -> Result<(), String>
pub fn leave_lesson(&mut self)
pub fn enter_step(&mut self, i: usize)
pub fn lesson_experiments_allowed(&self) -> bool          // engine_name.as_deref() != Some("mock") && status can_command
pub fn start_experiment(&mut self, from_demo: bool)
pub fn stop_experiment(&mut self)
pub fn lesson_tick(&mut self)                             // once per frame after pump_engine
pub fn set_lesson_control(&mut self, pop: &str, name: &str, value: f64)
pub fn show_answer(&mut self)
pub fn show_finished(&mut self)
pub fn restart_lesson(&mut self)
pub fn lesson_next(&mut self) / lesson_back(&mut self) / lesson_goto(&mut self, i: usize)
```
- **start_lesson(entry)**: lesson must be Ok. Stop any capture/demo; `transport.running` -> Pause. `(model, pop_map) = NetworkModel::from_spec(&lesson.network, &catalog, &lesson.layout)?`; replace model; selection, probes, history reset; `probes.pinned` = record probes mapped through pop_map; if any population is missing from `layout` -> `tidy_now(false)`; `pending_fit = true`; `built_hash = None`; `undo.clear()`; `dock_tab = DockTab::Lesson`; `current_example = None`; `self.lesson = Some(LessonRun{.., current: 0, steps: default per step with tasks_done sized})`; `enter_step(0)`.
- **enter_step(i)**: stop capture (not demo-safe: a running demo is stopped first); Pause if running; reset every population's params to the base network values (`lesson.network` PopSpec params by name), then apply `step.setup` (by lesson pop id through pop_map); for every changeable control, clamp the current value into `[min, max]`; `built_hash = None` (next run rebuilds with these values); `current = i`; `obs_base = counters.clone()`; `undo.clear()`; `hud_collapsed = false`.
- **set_lesson_control**: only for a changeable control of the current step; value clamped to the control range and snapped to `min + round((v-min)/step)*step`; `undo.record(&format!("Change {name}"), Some(UndoKey::LessonControl(pop, name)), &model)`; `model.set_param`; if built and the param is live, send `SetParam` (via `param_outcome`); if a capture of this step is running, mark it stale: `stop_experiment()` + toast `You changed a setting. Run the experiment again to check.`
- **start_experiment(from_demo)**: requires `lesson_experiments_allowed()` and that the step needs a run (`body.needs_run()` or a prediction with non-empty `observe` that is locked). `overrides` = current model values of the step's changeable params as `ParamSet{pop: lesson id, ..}`. Force a fresh build: `built_hash = None`; `run_transport(TransportCmd::Run)` (this sends LoadComponent/Build/probes/Run, app.md §20); then `capture = Some(Capture{step: current, run_steps: lesson.run_steps(step), armed: false, frames: vec![], layout: probe_layout.clone(), overrides, live: vec![None; n_conditions], from_demo})`. While a capture exists, `sync_probes` is skipped (probe changes wait until the capture ends) so the frames keep the captured layout.
- **pump_engine hook** (inside the event loop, before `history.ingest_frame`): if a capture exists: on `Event::Built` set `armed = true`; on `Event::Error` while not armed -> drop the capture and toast `The run did not start: {code}: {message}`; on `Event::Frame{step, ..}` with `armed && step <= run_steps` push `remap_frame(&ev, &capture.layout, &pop_names, &lesson.record.probes)`.
- **remap_frame**: spikes: `(engine id, idx)` -> `PopId::from_engine` -> lesson pop id (inverse of pop_map); unknown ids dropped. Probes: for each lesson `ProbeSpec{pop, state, neurons}`, find the layout entry `probe_key(pop_id, state)` -> `(PopId, union_neurons)` and the frame's probe vector with that key; values = for each spec neuron, `vec[union.position(neuron)]`; emit key `"{lesson pop}.{state}"`. If anything is missing, emit no probe entry for that spec (from_frames then reports UnknownProbeKey; the capture shows `The voltage recording failed. Run again.`).
- **lesson_tick**: (a) if a capture exists and `history.latest_step >= Some(run_steps)` and frames contain step `run_steps`: `run_transport(Pause)`, finalize; (b) while the capture runs, update `live`: for each condition whose `window.t_end_ms <= t_captured` (t of the newest captured frame) and still None, evaluate on a partial `SimResults::from_frames(&frames, &record.probes, params, t_captured)` with `bionet_lesson::evaluate(&cond.query, &sim, pop_size)` and `cond.test.eval(..)` (an Err from evaluate = false); build the partial results at most once per frame and only when some condition just became evaluable; (c) task observation (§12.6) unless a demo runs; (d) step done rules (§12.5); (e) demo tick (§12.8); (f) celebration trigger.
- **finalize**: `params = Lesson::flatten_params(&lesson.network_for_step(step, &overrides))`; `sim = SimResults::from_frames(&frames, &lesson.record.probes, params, lesson.run_ms(step))`; Err -> toast `The recording failed: {err:?}. Run again.` and stop. If `from_demo`: discard. Else `results.runs.insert(step.id, sim)`; `report = bionet_lesson::check(&lesson, &results)`; store the matching `StepReport` in `steps[current].report`; set every `live[k] = Some(report.conditions[k].passed)` (prediction: `observed`). `capture = None`; then run `sync_probes` once.
- **show_answer** (manipulation/challenge only): values = `step.solution` if non-empty, else (manipulation) `expect_params` values; `undo.record("Show the answer", None, ..)`; set each through `set_lesson_control`'s clamp path (without staleness toasts); `answer_shown = true`; toast `Here is one answer. Press ▶ Run the experiment to see it work.`
- **show_finished**: target = the last step whose body needs a run; `enter_step(target)`; apply its `solution` (or expect_params) as in show_answer but without marking `answer_shown`; `start_experiment(false)`. Steps already done stay done; nothing is marked done by this.
- **restart_lesson**: `start_lesson(entry)` again (all StepState and results reset).
- **leave_lesson**: stop capture/demo, `probes.pinned.clear()`, `lesson = None`, model replaced by an empty `NetworkModel::new()` (the lesson network is not the learner's own), `DocState::default()`, undo cleared, `dock_tab = Inspector`.
- On the last step, `lesson_next` (`Finish ★`) does not navigate: if every step is done it only reopens the celebration when it was closed; completion itself is detected by `lesson_tick`.
- Navigation: `lesson_next` only when `steps[current].done` (narrative steps: pressing Next is what marks them done once their tasks are done); `lesson_back` always (i > 0); `lesson_goto(i)` allowed for any step `<= first not-done step`.

### 12.4 Lesson tab (`src/lesson/panel.rs`)
`pub fn lesson_tab_ui(ui: &mut Ui, cx: &LessonUiCtx) -> Vec<LessonEvent>` where `LessonUiCtx` borrows lessons, progress, the active run, model (for current values), catalog (for units and friendly names), experiments_allowed, capture progress `(t_captured_ms, run_ms)`, and `LessonEvent` is:
```rust
pub enum LessonEvent { Start(usize), Leave, Restart, ShowFinished, WatchDemo, StopDemo, Next, Back, Goto(usize),
    RunExperiment, StopExperiment, FinishNow, SetControl(String, String, f64), Choose(usize), SetNumeric(f64), LockGuess,
    SetText(String), SubmitReflection, ShowAnswer, MoreHint, OpenDocs(DocsTarget), NextLesson }
```
The app applies events after the panel returns (same pattern as `InspectorEdit`).

**No lesson active (the picker):** heading `Lessons`; text `Short guided tours. Each one takes about 10 minutes.`; for each entry an `egui::Frame::group` card: `Lesson {number}: {title}` (strong), summary (wrapped, at most ~3 lines is fine), a chip `✓ Done` when `progress.lessons[id].completed`, else `{steps_done}/{steps_total} steps` when started; button `Start` / `Play again` (completed). Broken: greyed card `This lesson file has a mistake: {err}` and no button.

**Lesson active**, top to bottom:
1. Title (`RichText::new(title).size(18.0).strong()`), then a collapsing header `About this lesson` (closed by default) containing the summary and `You will learn:` + learning goals bullets.
2. Progress bar painted by hand: 8 px tall track (`Color32::from_gray(60)`) with rounded ends, fill `colors::BLUISH_GREEN` proportional to done/total, then monospace text `{done}/{total}`.
3. A wrapped row of buttons: `▶ Watch demo` (enabled when the current step has a demo; hover `BioNet shows you how this step is done`; while a demo runs the button reads `■ Stop demo`), `Show finished network` (hover `Jump to the end and see the network working`), `Start over` (hover `Begin this lesson again from step 1`), `Leave lesson` (hover `Go back to building your own networks`).
4. Engine banner when `!experiments_allowed` and the engine is mock: framed text `Lessons need a real engine. Start BioNet without --engine mock.` (ORANGE text with a `⚠ ` prefix).
5. Step list in a `ScrollArea::vertical()`: one row per step: a status mark (done: filled BLUISH_GREEN circle with `✓`; current: ring in YELLOW with the number; others: grey ring with the number; numbers are 1-based) and the step title. Done or reachable rows are clickable (`Goto`). The current step is drawn inside a card (`Frame::group` with fill `Color32::from_gray(32)` and a 1.5 px YELLOW stroke) and expanded with its body (below). Only the current step is expanded.
6. Footer row: `← Back` (disabled on step 1) and `Next →` (disabled until the step is done; hover when disabled `Finish this step first`). On the last step, when done, `Next →` reads `Finish ★`.
7. When the lesson is completed: a card `★ Lesson complete!`, `You can replay any step, or start the next lesson.`, `[Next lesson →]` (if any).

**Step bodies** (inside the current-step card):
- Common: paragraphs of the step text (`text::paragraphs` splits on blank lines); "visible" params (controls.visible that are not changeable) as weak lines `{friendly name} = {value} {unit}` under a small heading `In this step`.
- `narrative`: text; if tasks exist: heading `Try these:` and one row per task: a painted check circle (done: BLUISH_GREEN filled with `✓`; not done: grey ring) + `UiTask::describe()`. If all tasks are done: `✓ Great! Press Next →` (BLUISH_GREEN).
- `prediction`: prompt; choice -> one radio button per option (sets the draft); numeric -> `DragValue` with the answer's unit as suffix; button `Lock in my guess` (enabled when a draft exists). After locking: `Your guess: {answer}`; if `observe` is non-empty: the experiment block (below) with the button label `▶ Run to see`; after the run (or immediately when `observe` is empty): `You got it!` (BLUISH_GREEN) or `Not quite, and that is how we learn.` (ORANGE), then the explanation, then for each observed query: `{friendly_condition text without test}: {measured}`.
- `manipulation`: instruction; heading `Your controls`; one row per changeable control: label `{friendly name} ({unit})`, `egui::Slider::new(&mut v, min..=max).step_by(step)` showing the value with the display unit; plus a live tick row per `expect_params`: `Set {friendly name} to {value} {unit}` with a check circle that is filled while the current model value is within tol. Then the experiment block. Then the result: Passed -> `✓ Nice work!` + explanation; Failed -> `Not yet. Look at the empty circles, change something, and run again.`
- `challenge`: goal (strong); `Your controls` sliders; text `Your goal card is on the canvas. It has hints if you get stuck.` (weak); experiment block; result as manipulation; Passed + `answer_shown` -> `✓ Done (with help). Try again on your own later!`
- `checkpoint`: `Just watch: there is nothing to change here.`; experiment block; Failed -> `on_fail` text (ORANGE); Passed -> explanation.
- `reflection`: prompt; multi-line `TextEdit` (desired rows 4) bound to the draft; `[Done]` (enabled when the text is not blank) -> `SubmitReflection`; after: `One possible answer:` + model_answer (italic).
- **Experiment block**: button `▶ Run the experiment ({run_ms} ms)` (disabled when `!experiments_allowed`, hover `Lessons need the built-in engine.`); while capturing: a progress bar `t_captured/run_ms` with text `Running… {t:.0} / {run_ms:.0} ms`, buttons `⏩ Finish now` (sets the speed slider to 1.0 = max and sends SpeedChanged) and `■ Stop`; then the condition list: one row per condition: mark (`⏳` while None during a run, BLUISH_GREEN `✓` when passed, VERMILLION `✖` when failed, grey ring before any run) + `friendly_condition(cond)` + (after evaluation) ` — measured {value:.2} {unit}` or ` — no value` for undefined. Marks always combine a glyph and a colour (never colour alone).

Friendly parameter names come from `docs_panel::friendly_param(component_id, name) -> &'static str` (§14.3); units shown with `inspector::display_scale` (rate in Hz).

### 12.5 Step done rules
| Body | done when |
|---|---|
| narrative | every task done (latched) and the learner pressed `Next →` (Next is enabled once tasks are done; with no tasks it is enabled at once) |
| prediction | answer locked, and (observe empty or a non-demo run of this step finished) |
| manipulation, challenge, checkpoint | the stored `StepReport.outcome == Outcome::Passed` |
| reflection | `answer == Some(Text(non-blank))` after Done |
When a step becomes done: `progress.record(lesson.id, done_count, total, false)` and write progress. When every step is done and `completed` is false: `completed = true`, `progress.record(.., true)`, write, start the celebration (§12.9).

### 12.6 Task observation (`src/lesson/tasks.rs`)
```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiCounters { pub pans: u64, pub pauses: u64, pub steps: u64, pub speed_changes: u64, pub sim_ms_run: f64 }
pub struct TaskObs<'a> { pub base: &'a UiCounters, pub now: &'a UiCounters, pub zoom: f32, pub selection: &'a Selection,
    pub probes: &'a ProbeSet, pub history: &'a SimHistory, pub pop_map: &'a BTreeMap<String, PopId> }
pub fn task_done(t: &UiTask, o: &TaskObs) -> bool
```
Counters are incremented in `app.rs`: `pans` for every `Action::Pan` applied (canvas) and every demo Pan; `pauses` when a Pause command is pushed by `run_transport` after the transport was running; `steps` per `TransportCmd::Step`; `speed_changes` per `TransportCmd::SpeedChanged`; `sim_ms_run += max(0, history.t_ms() - t_prev)` each frame while `transport.running` (t_prev = t at the previous frame).
Rules: Pan `now.pans > base.pans`; ZoomIn `zoom >= min_zoom`; SelectPop `selection.contains(Pop(map[pop]))`; Run `now.sim_ms_run - base.sim_ms_run >= min_ms`; Pause `now.pauses > base.pauses`; Step `now.steps > base.steps`; ChangeSpeed `now.speed_changes > base.speed_changes`; Probe `probes.mru` contains a neuron of `map[pop]`; SeeTrace some `history.traces` entry of that pop has `>= min_samples` samples. Tasks latch: once `task_done` is true, `tasks_done[k] = true` forever for this run of the lesson. Not evaluated while a demo runs.
Tests (`lesson::tasks::tests`): one test per variant with hand-built observations (true and false case).

### 12.7 Goal HUD (`src/lesson/hud.rs`, item 4)
Shown when a lesson is active and the current step is a challenge or has tasks (and no celebration is up).
`pub fn goal_hud(ctx: &egui::Context, canvas: Rect, cx: &HudCtx) -> Vec<LessonEvent>`: an `egui::Area::new(..)` at `canvas.min + vec2(14, 14)`, `Order::Foreground`, inside `Frame::popup`, width 330:
- Collapsed: one row `{step title} · Goals {done}/{total}` + `[Show]` (`LessonEvent::ToggleHud`; add this variant).
- Expanded: small caps weak line `LESSON {n} · STEP {k} OF {m}` and right-aligned `[Hide]` (hover `Shrink this card so it does not cover your network`); the step title (strong, 16); the goal (challenge) or the first paragraph of the narrative text; heading `GOALS`; one row per condition (challenge: same marks as the experiment block, text from `friendly_condition`) or per task (task steps: describe + latched mark). Then for challenges:
  - hints: already shown hints listed as `Hint {i}: {text}`; button `Need a hint?` while `hints_shown < hints.len()` (`MoreHint`);
  - after the last hint (or when there are no hints): `Still stuck? That is okay. Everyone gets stuck sometimes.` and, if the step has a solution (or expect_params), button `Show me the answer` (hover `Sets the answer for you so you can see how it works. You can still finish the step.`).
  - when Passed: `✓ Goal reached!` (BLUISH_GREEN).

### 12.8 Watch demo (`src/lesson/demo.rs`, item 5)
```rust
pub struct DemoRun { pub step: usize, pub start_s: f64, pub next: usize, pub caption: Option<String>, pub end_ms: f64,
                     pub saved_model: NetworkModel, pub saved_selection: Selection }
```
- Start (`WatchDemo`): only when the current step has cues and no capture runs. `end_ms = last cue at_ms + 1500`. Save model and selection.
- Each frame (`lesson_tick`): `elapsed_ms = (now_s - start_s) * 1000`; fire every cue with `at_ms <= elapsed_ms` in order (advance `next`); request a repaint every frame while the demo runs. Action mapping: `Say` -> caption; `Pan{dx,dy}` -> `view.pan(vec2(dx, dy))` + counters untouched; `Zoom{factor}` -> `view.zoom_at(canvas.min, canvas.center(), factor)`; `Fit` -> `apply_command(FitView)`; `Select{pop}` -> `selection.select_only(Pop(id))`; `Probe{pop, neuron}` -> `focus_neuron(NeuronRef{pop: id, index: neuron})`; `Run`/`Pause`/`Step` -> `run_transport(..)` (Run uses the normal transport path); `Speed{slider}` -> `transport.speed_slider = slider` + `run_transport(SpeedChanged)`; `SetParam` -> model.set_param + live SetParam if built; `RunExperiment` -> `start_experiment(true)`; `Highlight{pop}` -> highlight for 2.5 s.
- End (time over, `StopDemo`, or `Leave`/`Restart`/step change): Pause if running; stop a demo capture; restore `saved_model` and `saved_selection`; `probes.prune`; `built_hash = None`; caption None; `demo = None`. Tasks observed during the demo do not count (observation is suppressed while it runs, and `obs_base` is reset to the current counters when it ends).
- Caption overlay: `egui::Area` at the canvas's top centre (`canvas.center_top() + vec2(0, 12)`, pivot CENTER_TOP), framed: `▶ Demo: {caption}` and a `[Stop demo]` button.

### 12.9 Celebration, recap, quick check (`src/lesson/celebrate.rs`, item 7)
```rust
pub struct Celebration { pub start_s: f64, pub quiz_index: usize, pub quiz_feedback: Option<(bool, String)>, pub quiz_correct: Vec<bool> }
pub fn celebration_ui(ctx: &egui::Context, screen: Rect, lesson: &Lesson, number: usize, has_next: bool, c: &mut Celebration, look: Look) -> Option<CelebrateEvent>
pub enum CelebrateEvent { NextLesson, Replay, BackToLessons, Close }
```
- Full-screen `egui::Area` on `Order::Tooltip`: a black rect at alpha 140 over the whole screen; a centred card 440 px wide.
- Card content: `LESSON COMPLETE!` (24, strong, YELLOW), `Lesson {number}: {title}`; `You learned:` + bullets from `lesson.recap` (or `learning_goals` when recap is empty); `Remember: {misconception.correct_view}` (strong prefix `Remember:`); if the quiz is non-empty: heading `Quick check`, question `{i+1}/{n}: {question}`, one button per option (order exactly as in the file), feedback after a click: correct -> `Yes! {why}` (BLUISH_GREEN) and `[Next question →]` (or nothing after the last), wrong -> `Not quite. That is a very common mix-up. Try again!` (ORANGE); `No pressure: you can try as many times as you like.` (weak) under the options. Buttons at the bottom: `[Next lesson →]` (if has_next), `[Replay]`, `[Back to lessons]`, and `✕` top right (Close).
- Motion (skipped entirely when `look.reduce_motion`): the card slides up 40 px with ease-out over 0.4 s; 60 confetti rectangles (6x3 px, colours from `colors::SERIES`) fall from the top for 2.5 s; positions from `mock::splitmix64(i)` (x = (h % width), speed 200 + (h >> 20) % 200 px/s). Request repaints only while the animation runs.
- Events: NextLesson -> `request(StartLesson(entry + 1))`; Replay -> `restart_lesson()`; BackToLessons -> `leave_lesson()` and show the picker; Close -> hide the overlay (the lesson stays open and completed).

### 12.10 Friendly condition text (`src/lesson/text.rs`)
```rust
pub fn paragraphs(text: &str) -> Vec<&str>                         // split on "\n\n", trimmed, empty dropped
pub fn friendly_test(t: &Test, unit: &str) -> String
pub fn friendly_condition(c: &Condition) -> String
```
`friendly_test`: Approx `about {value} {unit} (give or take {tol})`; Lt `less than {v} {unit}`; Le `at most {v} {unit}`; Gt `more than {v} {unit}`; Ge `at least {v} {unit}`; Between `between {lo} and {hi} {unit}`; Undefined `never`. Numbers with `{}` formatting; a trailing space before an empty unit is removed (trim).
`friendly_condition` (who = `{pop}` or `{pop} neuron {i}` for one neuron or `{pop} neurons {list}`; window = ` (from {t_start} to {t_end} ms)`):
| Metric | Text |
|---|---|
| mean_rate | `{who} fires {test} times per second{window}` with unit "" |
| spike_count | `{who} makes {test} spikes{window}` with unit "" |
| first_spike_time | Undefined -> `{who} never fires{window}`; else `{who} fires its first spike at {test}{window}` with unit "ms" |
| isi_cv | `{who}'s rhythm unevenness (ISI CV) is {test}{window}` with unit "" |
| v_max | `{who}'s highest voltage is {test}{window}` with unit "mV" |
Tests (`lesson::text::tests`): `between_rate` (lesson 1 `hit_40hz` condition -> `cell_a fires between 38 and 42 times per second (from 200 to 2000 ms)`); `approx_vmax` (`observe_rc` first condition -> `cell_a's highest voltage is about -59.94 mV (give or take 0.1) (from 0 to 20.05 ms)`); `never` (first_spike_time + Undefined -> `cell_a never fires (from 0 to 1000 ms)`); `paragraphs_split`.

---

## 13. Problems (item 2; `src/problems.rs`)

### 13.1 Types
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)] pub enum Severity { Error, Warning, Info }
#[derive(Clone, Debug, PartialEq)] pub enum Target { Pop(PopId), Proj(ProjId), Network, Component(String) }
#[derive(Clone, Debug, PartialEq)]
pub enum Fix { SetParam { pop: PopId, name: String, value: f64 }, SetDt(f64), SetDelay { proj: ProjId, delay_ms: f64 },
               ScaleExcitatoryWeightsInto { pop: PopId, factor: f64 }, MakeInhibitory { proj: ProjId } }
#[derive(Clone, Debug, PartialEq)]
pub struct Problem { pub code: &'static str, pub severity: Severity, pub target: Target, pub title: String, pub why: String,
                     pub fix: Option<(String /*button label*/, Fix)>, pub concept: Option<&'static str> }
pub struct ProblemCtx<'a> { pub model: &'a NetworkModel, pub catalog: &'a Catalog, pub history: &'a SimHistory,
    pub running_or_ran: bool, pub built: bool, pub engine_name: Option<&'a str>, pub load_errors: &'a [ComponentLoadError] }
pub fn check_network(cx: &ProblemCtx) -> Vec<Problem>          // sorted by (severity, code, target order)
pub fn apply_fix(fix: &Fix, model: &mut NetworkModel, catalog: &Catalog)
pub const RUNAWAY_HZ: f64 = 200.0; pub const RUNAWAY_WINDOW_MS: f64 = 200.0; pub const SILENT_AFTER_MS: f64 = 2000.0;
pub const DT_CHOICES: [f64; 7] = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0];
pub const PUSH_PA: f64 = 300.0;
```
`check_network` runs every frame (cheap: O(pops + projs + recent spikes)); the result is stored in `BioNetApp::problems`.

### 13.2 Checks (exact conditions and copy; `{name}` = population display name, `{pre}`/`{post}` = names)
| Code | Severity | Condition | Title | Why | Fix (label → Fix) | Concept |
|---|---|---|---|---|---|---|
| P001 unconnected input | Warning | Kind::Neuron pop that has ≥1 In port, no projection has it as `post`, and (no param `i_e` or `i_e == 0`) | `“{name}” gets no input` | `Nothing is connected to its input dot, and its steady push (i_e) is 0. So its voltage just sits at rest. Neurons only fire when something pushes them.` | if it has `i_e`: `Give it a push: set i_e to 300 pA` → SetParam i_e 300 | `synapse` |
| P002 runaway excitation | Warning | `running_or_ran`, `history.t_ms() >= 300`, Kind::Neuron pop with rate over the last 200 ms `> 200 Hz` (spikes in window / (size × 0.2 s)) | `“{name}” is firing out of control` | `Its neurons fire more than 200 times per second. Usually excitatory links feed each other in a loop and the activity explodes. Real brains keep this in check with inhibition.` | if ≥1 incoming non-inhibitory projection: `Halve the excitatory links into it` → ScaleExcitatoryWeightsInto{factor 0.5} | `rate_vs_spikes` |
| P003 dt above max_dt | Error | one per component used (pops and synapses, sorted by id) with `dt_ms > max_dt_ms + 1e-12`; `{component name}` = `ComponentIr.name` | `The time step is too big for {component name}` | `BioNet moves time forward in small jumps of dt = {dt} ms. {component name} needs jumps of at most {max} ms, or its math goes wrong.` | `Set dt to {max} ms` → SetDt(max) | `time_step` |
| P004 dt above tau/10 | Warning | skip if any P003; over every pop and projection param whose name starts with `tau` and value > 0, take the smallest `tau` (ties: first in PopId, then ProjId order; `{owner}` = pop name, or `{pre} → {post}` for a projection); if `dt_ms > tau/10` | `The time step is big compared with {param} of “{owner}”` | `{param} is {tau} ms and the time step is {dt} ms. When a time step is more than a tenth of a time constant, the simulation gets bumpy and less accurate.` | `Set dt to {s} ms` → SetDt(s), s = the largest DT_CHOICES value `<= tau/10` (0.01 if none) | `time_step` |
| P005 silent population | Info | `built`, `history.t_ms() >= 2000`, Kind::Neuron pop with no spike since the build (every `last_spike` entry is `u64::MAX`) | `“{name}” has not fired yet` | `After {t:.1} s of simulated time, not one of its neurons has spiked. Its voltage never reaches the firing threshold (v_th).` | if it has `i_e` and `i_e < 300`: `Give it a push: set i_e to 300 pA` → SetParam | `membrane_potential` |
| P006 delay below one step | Error | projection with `round_ties_away(delay_ms / dt_ms) < 1` (`(x).round()` in Rust rounds half away from zero) | `Link {pre} → {post} is faster than one time step` | `Its delay is {d} ms, but one time step is {dt} ms. A spike cannot arrive before the next step, so the engine refuses this.` | `Set the delay to {dt} ms` → SetDelay{dt} | `time_step` |
| P007 negative weight | Error | synapse id in `bionet_doc::compile::NONNEG_WEIGHT_SYNAPSES` and `weight < 0` | `Link {pre} → {post} has a negative weight` | `Here a weight is how many channels open (a conductance), so it cannot be below zero. To make a link inhibitory, keep the weight positive and set e_rev to -80 mV.` | `Make it inhibitory the right way` → MakeInhibitory (weight = |w|, e_rev = -80 if the synapse has e_rev) | `synapse` |
| P008 component failed to load | Error | one per `load_errors` entry | `The component file {file} has a mistake` | the error message | none | none |
| P009 engine cannot run it | Error | `engine_name == Some("bionet-ref")` and a used component is not in `REF_SUPPORTED` (constant duplicated in `problems.rs` so it compiles without `mock`) | `The built-in engine cannot run “{component name}”` | `The built-in engine knows lif, poisson, exp_cond and exp_cond_stdp. Swap in one of those, or start BioNet with the Julia engine.` | none | none |
Numbers in texts: `{}` formatting for dt, max, tau, d (e.g. `0.1`, `0.5`).

`apply_fix`: SetParam -> `model.set_param` (clamped to the decl range); SetDt -> `model.dt_ms = v`; SetDelay -> projection delay; ScaleExcitatoryWeightsInto -> for every projection into the pop with `!links::is_inhibitory` multiply weight by factor; MakeInhibitory -> weight abs, `set_proj_param(e_rev, -80.0)` if present. The app wraps it: `undo.record(label, None, &model)`, `apply_fix`, toast `Fixed: {label}`. Fixes are disabled during a lesson (structure lock) except SetParam on a changeable control (then it goes through `set_lesson_control`).

### 13.3 Highlight ("Show me")
`BioNetApp::highlight: Option<(Target, f64 /*until now_s*/)>`. "Show me" sets `(target, now_s + 2.5)`, selects the target (pop or proj), and if the target's body (or the link's bezier bbox) is not fully inside the canvas, pans so its centre is at the canvas centre (zoom unchanged). The canvas draws: for a pop, a rounded rect around the body expanded by 6 px, ORANGE stroke whose width pulses `2 + 2*sin(2π·t)` (t in seconds; steady 3 px with reduce motion); for a projection, the bezier redrawn ORANGE 4 px under the link; Network/Component targets: no canvas mark (the Problems card itself is enough).

### 13.4 Tests (`problems::tests`, Catalog::builtin())
- `clean_demo_has_none`: demo, history empty -> exactly `[]` (E and I both have incoming projections; Input is not a Neuron; min tau 5 ms >= 10 dt).
- `p001_isolated_lif`: model with one lif (i_e 0) -> one P001 with fix SetParam i_e 300; after `apply_fix` -> none.
- `p003_dt`: demo with dt 1.0 -> exactly two P003, titles `The time step is too big for exp_cond` and `The time step is too big for lif` (poisson's max_dt 1.0 is not exceeded), each with fix SetDt(0.5); no P004.
- `p004_tau`: demo with tau_syn of j1 = 0.5 and dt 0.1 -> one P004 with title `The time step is big compared with tau_syn of “Input → E”`, fix SetDt(0.05).
- `p006_delay`: demo with j1 delay 0.04 -> P006, fix SetDelay(0.1); delay 0.05 at dt 0.1 -> round(0.5) = 1 -> none.
- `p007_negative`: j1 weight -2 -> P007; apply -> weight 2, e_rev -80.
- `p002_runaway` and `p005_silent`: build a SimHistory by hand (`reset` + `ingest_frame` of synthetic frames): 300 ms where every neuron of p2 spikes each 1 ms -> P002; 2000 ms without spikes for p3 with `built: true` -> P005.
- `p008_p009`: a load error -> P008; engine "bionet-ref" with a pop whose component is `test.other` (add a finished test component to the catalog) -> P009.
- `sorted`: errors before warnings before infos.

### 13.5 Side dock and Problems section (`src/sidedock.rs`)
`Panel::right("sidedock").resizable(true).default_size(360.0).min_size(280.0)` replaces app.md's `Panel::right("inspector")`. Inside, top to bottom:
1. Tab row (selectable labels): `Lesson`, `Inspector`, `Docs`. `pub enum DockTab { Lesson, Inspector, Docs }` stored in `BioNetApp::dock_tab` (default Inspector; Lesson when a lesson starts; Docs when a `?`/`Learn why` link is used). Tab hovers: `Lesson: guided steps`, `Inspector: settings of what you selected`, `Docs: what every part means`.
2. The tab content in a `ScrollArea::vertical().max_height(available_height - problems_height)`, where `problems_height` = 34 px when the Problems section is collapsed, else `min(220, 34 + 70 * n)`.
3. Problems section pinned at the bottom (`ui.with_layout(Layout::bottom_up(..))` or by reserving the height): a header row `Problems` + counts `✖ {e}  ⚠ {w}  ℹ {i}` (zero counts omitted; text and glyph, coloured VERMILLION / ORANGE / SKY_BLUE) + a collapse toggle (`▾`/`▸`). Expanded body (ScrollArea): empty -> `No problems found` (strong) and `BioNet checks your network all the time. Try setting a link's delay to 0!` (weak); else one card per problem: glyph + bold title, the why (weak, wrapped), then buttons `✦ {fix label}` (only with a fix), `Show me` (only for Pop/Proj targets), `Learn why` (only with a concept; opens Docs on that concept).
`pub fn sidedock_ui(ui: &mut Ui, cx: &mut SidedockCtx) -> SidedockOut` returns the inspector edits, lesson events, docs navigation and `ProblemEvent { ApplyFix(usize), ShowMe(usize), LearnWhy(&'static str) }`.

---

## 14. Docs panel (item 6)

### 14.1 Docs tab (`src/docs_panel.rs`)
```rust
#[derive(Clone, Debug, PartialEq)]
pub enum DocsTarget { Home, Component(String), Param { component: String, param: String }, Concept(&'static str) }
pub fn docs_tab_ui(ui: &mut Ui, target: &DocsTarget, catalog: &Catalog) -> Option<DocsTarget>   // navigation request
pub fn friendly_param(component: &str, name: &str) -> &'static str
pub fn split_misconception(m: &str) -> (&str, &str)   // first sentence (through the first ". ") and the rest
```
- `Home`: heading `Docs`; `Ideas` with one link per concept page (titles from §14.2); `Parts` with one link per catalog component grouped Neurons / Inputs / Synapses (name + one_sentence).
- `Component(id)`: `← Docs` back link; `{name}` (18, strong) + weak `{id} · {status}`; the one_sentence (italic); `What it does` + paragraph; `Settings` = a grid of params: friendly name, `{name} ({unit})`, decl.doc; `The math` (collapsing, closed) + derivation (monospace); `How real is it?` + grounding; `Common mix-ups`: for each misconception, `split_misconception` -> `Myth: {first}` (ORANGE `Myth:`) and `Actually: {rest}` (BLUISH_GREEN `Actually:`); `Try this` + experiments bullets; `References` (collapsing, closed) + references bullets.
- `Param{component, param}`: the component page with a framed box at the top: `{friendly name} ({param}, {unit})`, decl.doc, range `from {min} to {max} {unit}`, `live` -> `You can change this while the simulation runs.`, otherwise `Changing this rebuilds the network.`
- `Concept(id)`: `← Docs`, the concept title (18, strong), body paragraphs, and `Related parts:` links.
Links into Docs: palette `?` buttons, inspector: a small `?` button at the end of each parameter row (-> Param) and next to the component id (-> Component); Problems `Learn why` (-> Concept); lesson controls: the friendly label is a link (-> Param).
Test (`docs_panel::tests`): `split_lif_misconception` (lif's first misconception -> ("A stronger input makes a bigger spike.", "In the LIF the spike has no amplitude at all, and in real neurons it is close to all-or-none; input strength shows up as firing rate.")); `friendly_names_cover_builtins` (every param of the four builtins plus surrogate_lif has a non-generic friendly name, i.e. not the fallback).

### 14.2 Concept pages (`src/concepts.rs`)
```rust
pub struct Concept { pub id: &'static str, pub title: &'static str, pub body: &'static [&'static str], pub related: &'static [&'static str] }
pub const CONCEPTS: &[Concept] = &[ .. ];   // this order
pub fn concept(id: &str) -> Option<&'static Concept>
```
Use exactly this text (each string is one paragraph):
1. `spike`, title `What is a spike?`, related `["bionet.lif"]`:
   - `A spike is a tiny electrical pulse that a neuron sends to other neurons. It is very short: about one thousandth of a second.`
   - `Spikes are all-or-none. A neuron either fires a whole spike or nothing at all. Every spike of a neuron looks the same, so a spike cannot be "big" or "small".`
   - `So how does a neuron say "I am pushed a lot"? It fires more often. Many spikes per second means a strong push; few spikes means a weak one.`
   - `In BioNet a spike shows up as a white flash on the canvas and as a dot in the raster plot.`
2. `membrane_potential`, title `Membrane potential (the voltage)`, related `["bionet.lif"]`:
   - `Every neuron has a voltage across its skin, the membrane. At rest it is about -65 millivolts (mV): the inside is a bit negative.`
   - `Input pushes the voltage up. A leak slowly pulls it back to rest, like water leaking out of a bucket with a hole.`
   - `When the voltage climbs to the threshold (about -50 mV), the neuron fires a spike. Then the voltage drops back down and the climb starts again.`
   - `Click one neuron on the canvas to see its voltage in the plot at the bottom right.`
3. `synapse`, title `Synapses: how neurons talk`, related `["bionet.exp_cond", "bionet.exp_cond_stdp"]`:
   - `A synapse is the contact point where one neuron passes a spike on to another. In BioNet the arrows between groups are synapses.`
   - `When a spike arrives, the synapse opens little channels for a short time. The weight says how many channels open.`
   - `Excitatory synapses push the next neuron's voltage up. Inhibitory synapses hold it down. What decides this is e_rev, the voltage the channels pull towards: 0 mV pulls up (excitatory), -80 mV pulls down (inhibitory).`
   - `A weight can never be negative. To make a link inhibitory, set its e_rev to -80 mV.`
4. `refractory_period`, title `Refractory period: a short rest`, related `["bionet.lif"]`:
   - `Right after a spike, a neuron cannot fire again for a moment. This rest is called the refractory period.`
   - `In BioNet it is the setting t_ref, 2 ms by default. During that time the voltage is held at the reset value.`
   - `Because of this rest, a neuron can never fire more than about 1 / t_ref times per second, however hard you push it.`
5. `rate_vs_spikes`, title `Firing rate: counting spikes`, related `["bionet.lif", "bionet.poisson"]`:
   - `The firing rate is how many spikes a neuron fires per second. It is measured in hertz (Hz): 40 Hz means 40 spikes every second.`
   - `A stronger push gives a higher rate, not bigger spikes.`
   - `Healthy groups of neurons in the brain often fire a few to a few tens of spikes per second. Hundreds of spikes per second in a whole group usually means the network is out of control.`
6. `time_step`, title `The time step (dt)`, related `[]`:
   - `A computer cannot follow time smoothly. BioNet moves time forward in tiny jumps called time steps. The size of one jump is dt, usually 0.1 ms.`
   - `Smaller steps are more accurate but slower. A step should be much shorter than the fastest thing in the network, for example a tenth of the shortest time constant (the settings whose names start with tau).`
   - `A spike sent along a link needs at least one time step to arrive, so a link's delay must be at least dt.`
Test: `concepts_complete` (6 pages, ids unique, every body non-empty, every related id is in `Catalog::builtin()` or `library::load_catalog()`).

### 14.3 Friendly parameter names (in `docs_panel.rs`)
`friendly_param(component, name)` by name (component used only to disambiguate future clashes): `tau_m` `Leak time`; `c_m` `Membrane size (capacitance)`; `v_rest` `Resting voltage`; `v_reset` `Voltage after a spike`; `v_th` `Firing threshold`; `t_ref` `Rest time after a spike`; `i_e` `Steady push (input current)`; `rate` `Random firing rate`; `tau_syn` `Synapse fade time`; `e_rev` `Synapse target voltage`; `tau_plus` `Learning window before`; `tau_minus` `Learning window after`; `a_plus` `Strengthen step`; `a_minus` `Weaken step`; `w_min` `Lowest weight`; `w_max` `Highest weight`; `sg_width` `Surrogate width (learning only)`; `weight` `Link strength`; `delay` `Travel time`; anything else: the fallback `Setting` (tests require that no builtin/library param hits the fallback).

---

## 15. Onboarding and small helpers (items 3 and 10; `src/onboarding.rs`)

### 15.1 Empty canvas
Replace the canvas's empty-model text (app.md §24 step 6) with an overlay drawn by `onboarding::empty_canvas_ui(ui, canvas_rect, n_examples, has_lessons) -> Option<EmptyEvent>` when `model.pops.is_empty()` and no lesson is active: centred `egui::Area` (pivot CENTER_CENTER at the canvas centre), no frame:
- `Your canvas is empty` (22, strong)
- `Build a network by dragging neuron types from the left, or start with a lesson.` (weak)
- buttons in one row: `Start lesson 1  →` (primary: `Button::new(..).fill(colors::BLUE)`; only if lessons exist; -> start lesson entry 0), `Load demo network`, `Browse {n} examples` (only if n > 0).
`EmptyEvent { StartLesson1, LoadDemo, BrowseExamples }` -> `request(StartLesson(0))`, `request(LoadDemo)`, `show_gallery = true`.

### 15.2 Nothing selected (Inspector)
Replace app.md §21's "Nothing" hint with:
- `Nothing selected` (strong)
- `Click a group of neurons on the canvas to see its settings here.`
- bullets (one `ui.label("• ...")` each):
  - `• Drag a neuron type from the left onto the canvas to add a group.`
  - `• Drag from a group's right-hand dot to another group's left-hand dot to connect them.`
  - `• Scroll to zoom. Right-drag to move around. F fits everything.`
  - `• Press Space to run or pause the simulation.`
  - `• Zoom in close and click one neuron to see its voltage below.`
  - `• Stuck? Open the Lesson tab and start lesson 1.`

### 15.3 Inspector during a lesson
Population view: parameters that are changeable in the current step are shown with an orange `lesson` badge and edited through `LessonEvent::SetControl` (same clamp); all other parameter widgets, size, delete, and all projection widgets are disabled (`ui.add_enabled(false, ..)`) with hover `Locked during the lesson.` Name editing stays allowed. Flip stays allowed.

### 15.4 Hover readout on projections (item 10, minimal)
In `canvas.rs` step 5 (hover tooltip), when Idle and the hit is `Link(j)`: `response.on_hover_text(links::link_readout(proj, model, history))`:
```rust
pub fn link_readout(p: &Projection, model: &NetworkModel, history: &SimHistory) -> String
```
Lines joined with `\n`: `{pre} → {post}`; `Strength (weight): {w:.2} nS`; if the projection has `e_rev`: `Target voltage (e_rev): {e:.0} mV, {kind}` with kind `excitatory` / `inhibitory` (`is_inhibitory`); `Travel time (delay): {d:.1} ms`; rate line: if `history.latest_step` is None -> `{pre} has not run yet`; else `{pre} fires {r:.1} times per second right now` with r = spikes of pre in the last 500 ms (or since start if shorter, at least one step) / (pre size × window s). Test `links::tests::readout_demo`: demo j3 with empty history -> exactly `"I → E\nStrength (weight): 2.00 nS\nTarget voltage (e_rev): -80 mV, inhibitory\nTravel time (delay): 1.5 ms\nI has not run yet"`.

---
## 16. Lesson playthrough tests (item 12; `src/lesson/playthrough.rs`, `#[cfg(all(test, feature = "mock"))]`)

They play every embedded lesson's reference solution through the **real app path**: `BioNetApp` + lesson runner + `RefClient` (BNSS-1) + `SimResults::from_frames` + `bionet_lesson::check`. No egui frame is needed.
```rust
fn app_with_ref() -> (BioNetApp, ManualClock)
// clock = ManualClock::new(); engine = RefClient::new(Box::new(clock.clone())); catalog = library::load_catalog().0 (errors must be empty);
// app = BioNetApp::new(engine, catalog); app.canvas_rect = Rect::from_min_size((0,0), (900,600)); app.flush(); pump until status Ready.
fn drive(app: &mut BioNetApp, clock: &ManualClock, until: impl Fn(&BioNetApp) -> bool, max_iters: usize)
// loop { clock.advance(16.6667); app.pump_engine(); app.lesson_tick(); app.flush(); if until(app) { return } } ; panic after max_iters (100_000)
fn play(entry: usize, fallback: &[(&str /*step id*/, Vec<ParamSet>)])
```
`play` (one learner who does everything right):
1. `app.transport.speed_slider = 1.0` (max speed); `start_lesson(entry)` must be Ok.
2. For each step index i (in order; `current` must equal i):
   - narrative: set every `tasks_done[k] = true` (test-only helper `debug_complete_tasks()`), then `lesson_next()`.
   - prediction: choice -> apply `LessonEvent::Choose(correct)`; numeric -> `SetNumeric(value)`; `LockGuess`; if `observe` non-empty: `start_experiment(false)` and `drive(|a| a.lesson.capture.is_none())`. Assert done; `lesson_next()`.
   - manipulation / challenge: `show_answer()` if the step has a solution (or is a manipulation); else use `fallback[step id]` through `set_lesson_control` (lesson 1 `hit_40hz`: `[("cell_a","i_e",303.5)]`, see NEEDS); then assert that `model.to_spec()` pop params equal `lesson.network_for_step(step, &overrides)` params for every pop (mapped through pop_map, compared by name, exact f64 equality); `start_experiment(false)`; `drive(capture is none)`; assert `report.outcome == Passed`, else panic with every `ConditionReport` (description, measured, passed); `lesson_next()`.
   - checkpoint: same without setting values.
   - reflection: `SetText("a spike is a short pulse")`, `SubmitReflection`; then `lesson_next()` (on the last step this is `Finish ★`).
3. After the loop: `lesson.completed == true`; `progress.lessons[id].completed == true`; `celebrate.is_some()`.
Tests: `lesson0_playthrough` (`play(0, &[])`), `lesson1_playthrough` (`play(1, &[("hit_40hz", vec![ParamSet{pop: "cell_a".into(), name: "i_e".into(), value: 303.5}])])`), and `every_embedded_lesson_has_a_playthrough` (asserts `app.lessons.len() == 2` and every entry is Ok; when a new lesson is added, this test reminds you to add a `play` call).
Also in `lesson::run::tests` (ScriptedClient or RefClient as needed):
- `remap_union_probe`: layout `{"p2.v": (p2, [0,3,5])}`, lesson probe `cells.v [3]`, pop_map {drive: p1, cells: p2}; frame spikes `[("p1",[4]),("p2",[])]`, probes `[("p2.v",[1.0,2.0,3.0])]` -> remapped spikes `[("drive",[4]),("cells",[])]`, probes `[("cells.v",[2.0])]`.
- `enter_step_resets_params`: lesson 1, `goto` bigger_cell (index 3, via `debug_mark_done_until(3)`), set c_m 500, `enter_step(6)` (rheobase_test) -> cell_a c_m 250 and i_e 0.
- `control_change_stops_capture`: start an experiment on bigger_cell, set c_m during the run -> capture None, toast text `You changed a setting. Run the experiment again to check.`
- `mock_engine_blocks_experiments`: app with `MockEngine` -> after Ready, `lesson_experiments_allowed() == false`; `start_experiment` leaves capture None.
- `live_ticks_fill_in_order`: lesson 1 `observe_rc` with RefClient at normal speed (slider 0.75): after driving until the captured t passes 20.05 ms, `live[0]` is `Some(true)` and `live[1]` is still None; at the end all three are Some(true).

---

## 17. Headless screenshots (item 12; `src/shot.rs`, feature `mock`)

### 17.1 Headless changes (`src/headless.rs`)
- `Headless::new()` uses `library::load_catalog().0` (instead of `Catalog::builtin()`) and keeps the MockEngine; add `pub fn with_ref() -> Self` (RefClient on the same ManualClock).
- New fields: `pub textures: std::collections::HashMap<egui::TextureId, egui::ColorImage>`, `pub last_shapes: Vec<egui::epaint::ClippedShape>`, `pub last_ppp: f32`.
- `frame()`: after `run_ui`, apply `out.textures_delta.set` (for each `(id, deltas)`, each `ImageDelta{image: ImageData::Color(img), pos, ..}`: `pos == None` -> replace the whole texture; `Some([x, y])` -> copy the patch rows into the existing image), then remove `out.textures_delta.free` ids, then store `out.shapes` and `out.pixels_per_point`, then `out.textures_delta.clear()` as before.
- Existing headless tests and `run_cli` stay green (they use MockEngine; the library catalog has the same builtin ids).

### 17.2 Rasterizer and PNG (`src/shot.rs`)
```rust
pub struct Image { pub w: usize, pub h: usize, pub px: Vec<[u8; 4]> }   // premultiplied RGBA
pub fn render(h: &Headless) -> Image
pub fn collect_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String>
pub fn encode_png(img: &Image) -> Vec<u8>
pub fn crc32(data: &[u8]) -> u32
pub fn adler32(data: &[u8]) -> u32
pub const SHOTS: [&str; 13] = ["empty", "lesson", "hud", "experiment", "problems", "docs", "concept", "celebration", "settings", "gallery", "save_prompt", "tidy", "high_contrast"];
pub fn build_scene(name: &str) -> Result<Headless, String>
pub fn expected_texts(name: &str) -> &'static [&'static str]
pub fn run_shots(names: &[String], out_dir: &Path) -> i32       // writes <name>.png, prints one line per shot, exit 0/1
```
`render`: `prims = h.ctx.tessellate(h.last_shapes.clone(), h.last_ppp)`; image size = `(screen.width() * ppp).round()` x `(screen.height() * ppp).round()`, filled opaque black. For each `ClippedPrimitive{clip_rect, primitive: Primitive::Mesh(mesh)}` (ignore callbacks): texture = `h.textures.get(&mesh.texture_id)` (missing -> a 1x1 white texel); for each index triple: pixel-space vertices `v.pos * ppp`; skip zero-area triangles; bounding box ∩ (clip_rect × ppp) ∩ image; for each pixel centre `(x + 0.5, y + 0.5)` compute barycentric weights with edge functions (accept when all three have the sign of the area, zero included); interpolate vertex colour (premultiplied, as f32) and uv; texel = nearest (`tx = floor(u * tw).clamp(0, tw-1)`, same for v), premultiplied; src = colour ⊙ texel / 255 per channel; blend `dst = src + dst * (1 - src.a/255)`; store rounded u8. No gamma handling (images are for review only).
`collect_texts`: walk each `ClippedShape.shape` recursively: `Shape::Vec(v)` -> recurse; `Shape::Text(t)` -> `t.galley.text().to_string()` (if `text()` is missing in epaint 0.37, use `t.galley.job.text.clone()`).
`encode_png`: signature `89 50 4E 47 0D 0A 1A 0A`; chunks `len(BE u32) type data crc32(type+data)`; IHDR = `w BE, h BE, 8, 6, 0, 0, 0`; IDAT = zlib stream: bytes `0x78 0x01`, then the raw data (per row: filter byte 0 + the row's RGBA bytes, un-premultiplied: `c = if a == 0 {0} else {min(255, c*255/a)}`) in stored deflate blocks of at most 65535 bytes (`[final as u8, len LE u16, !len LE u16, data]`), then `adler32(raw)` BE; IEND (empty).
`crc32`: table-driven, polynomial 0xEDB88320, init 0xFFFFFFFF, final xor.

### 17.3 Scenes and expected texts
Every scene: `Headless::new()` (or `with_ref()` where it says ref), `frames(5)` (handshake), the setup, then `frames(4)` (windows need a sizing frame before they draw). Test-only helpers used here are `pub` but `#[doc(hidden)]`: `debug_complete_tasks()`, `debug_mark_done_until(i)`, `debug_mark_all_done()`.
| Name | Engine | Setup | Expected texts (each must be a substring of some collected text) |
|---|---|---|---|
| empty | mock | nothing | `Your canvas is empty`, `Start lesson 1`, `Load demo network`, `Nothing selected`, `No problems found` |
| lesson | ref | `start_lesson(0)`, `lesson_next()` | `Meet BioNet: look, play, listen`, `Watch demo`, `Show finished network`, `Start over`, `Try these:`, `1/7`, `GOALS` |
| hud | ref | `start_lesson(1)`, `debug_mark_done_until(11)`, `lesson_goto(11)` (hit_40hz) | `GOALS`, `Need a hint?`, `cell_a fires between 38 and 42 times per second (from 200 to 2000 ms)`, `Your controls` |
| experiment | ref | `start_lesson(1)`, `debug_mark_done_until(2)`, `lesson_goto(2)` (observe_rc), slider 1.0, `start_experiment(false)`, then frames until the capture is None (max 600 frames) and assert the step report is Passed | `highest voltage is about -59.94 mV`, `measured` |
| problems | mock | `load_demo()`, set j1 `delay_ms = 0.04` | `Problems`, `faster than one time step`, `Set the delay to 0.1 ms`, `Show me`, `Learn why` |
| docs | mock | `dock_tab = Docs`, `docs_target = Component("bionet.lif")` | `What it does`, `Myth:`, `Actually:`, `How real is it?` |
| concept | mock | `dock_tab = Docs`, `docs_target = Concept("spike")` | `What is a spike?`, `all-or-none` |
| celebration | ref | `start_lesson(0)`, `debug_mark_all_done()`, one `lesson_tick()` | `LESSON COMPLETE!`, `Remember:`, `Quick check`, `1/3` |
| settings | mock | `show_settings = true` | `Settings`, `Text size`, `Reduce motion`, `High contrast` |
| gallery | mock | `show_gallery = true` | `Examples` (and `No examples yet.` when none are embedded) |
| save_prompt | mock | `load_demo()`, `undo.record("x", None, &model)` (dirty), `request(PendingAction::New)` | `Save your changes?`, `Don't save` |
| tidy | mock | `load_demo()`, `tidy_now(false)` | `Problems` |
| high_contrast | mock | `settings.high_contrast = true; settings.text_scale = 1.4;` re-apply, `load_demo()` | `Problems` |
Test `shot::tests::all_scenes`: for every name in SHOTS: `build_scene` Ok; every expected text present (on failure print the collected texts); `render` -> at least 5% of pixels differ from pixel (0, 0); `encode_png` and write to `std::env::temp_dir()/bionet-learn-shots/{name}.png`. Plus `crc_vectors` (`crc32(b"IEND") == 0xAE42_6082`, `adler32(b"Wikipedia") == 0x11E6_0398`), `png_layout` (2x1 image: starts with the signature; bytes 16..24 encode width 2 and height 1; ends with the IEND chunk `00 00 00 00 49 45 4E 44 AE 42 60 82`), `raster_triangle` (a hand-built `ClippedPrimitive` with one opaque red triangle (0,0)-(10,0)-(0,10) on a 16x16 image: pixel (2,2) red, (12,12) untouched).

### 17.4 CLI (`main.rs`)
Arguments (hand-parsed, as now): `--headless`, `--frames N`, `--engine ref|mock` (default `ref`), `--shot NAME|all`, `--out FILE` (with a single shot), `--out-dir DIR` (default `.`), `--help`.
- `--headless --shot all --out-dir D` -> `run_shots(SHOTS, D)`; `--shot NAME --out F` writes that one file. Exit 0 when every shot built, had its expected texts and was written; otherwise 1 with a one-line reason per failed shot.
- `--headless` without `--shot` -> the existing `run_cli(frames)` (unchanged, mock engine).
- Usage text gains the new flags.

---

## 18. Crash message box (item 12; `src/crash.rs`)
```rust
pub fn install(log: Option<PathBuf>)
pub fn crash_message(log: Option<&Path>) -> String
pub fn show_error_box(text: &str)        // Windows: MessageBoxW; elsewhere: eprintln
```
- `install`: `let prev = std::panic::take_hook(); std::panic::set_hook(Box::new(move |info| { .. }))`: append to `log` (create dirs; `OpenOptions::new().create(true).append(true)`) the text `=== panic at unix time {secs} ===\n{info}\n{std::backtrace::Backtrace::force_capture()}\n`; call `prev(info)`; then if `cfg!(windows)` and `std::thread::current().name() == Some("main")`: `show_error_box(&crash_message(log.as_deref()))`.
- `crash_message`: `BioNet ran into a problem and has to close.\n\nBioNet saves your network every 10 seconds, so your last copy will be offered when you start it again.\n\nDetails were written to:\n{path}` (`(no log file)` when None).
- Windows FFI (the only `unsafe` in the crate; add `#![allow(unsafe_code)]` locally only if the crate forbids it):
```rust
#[cfg(windows)]
#[link(name = "user32")]
extern "system" { fn MessageBoxW(hwnd: *mut core::ffi::c_void, text: *const u16, caption: *const u16, utype: u32) -> i32; }
#[cfg(windows)]
pub fn show_error_box(text: &str) {
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (t, c) = (w(text), w("BioNet"));
    unsafe { MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10 /* MB_ICONERROR | MB_OK */); }
}
#[cfg(not(windows))]
pub fn show_error_box(text: &str) { eprintln!("{text}"); }
```
- `main.rs`: call `crash::install(Paths::from_env().crash_log())` first thing in GUI mode (not in headless). If `eframe::run_native` returns Err: `show_error_box("BioNet could not open its window.\n\nPlease update your graphics driver and try again.\n\nDetails: {e}")` and exit 1.
Tests (`crash::tests`): `message_mentions_path`; `log_written_on_panic` (temp file; `install(Some(path))`; `std::thread::Builder::new().name("worker".into()).spawn(|| panic!("boom-test")).unwrap().join().is_err()`; the file contains `boom-test`; then `let _ = std::panic::take_hook();` to restore the default).

---

## 19. App integration (`src/app.rs`, `src/main.rs`, `src/eframe_app.rs`)

### 19.1 New `BioNetApp` fields and constructors
Add (in addition to the fields named in earlier sections): `pub catalog_errors: Vec<ComponentLoadError>`, `pub paths: Paths`, `pub settings: Settings`, `apply_settings_pending: bool` (true initially), `pub show_settings: bool`, `pub progress: Progress`, `pub undo: UndoStack`, `drag_start_model: Option<NetworkModel>`, `pub tidy_anim: Option<TidyAnim>`, `pub problems: Vec<Problem>`, `pub problems_open: bool` (true), `pub highlight: Option<(Target, f64)>`, `pub dock_tab: DockTab`, `pub docs_target: DocsTarget`, `pub examples: Vec<ExampleEntry>`, `pub current_example: Option<usize>`, `pub show_watch_note: bool`, `pub show_gallery: bool`, plus `doc`, `recent`, `pending`, `file_window`, `restore_offer`, `allow_close`, `autosave_due_s` (§10.5) and `lessons`, `lesson`, `engine_name`, `counters` (§12.2).
- `BioNetApp::new(engine, catalog)` keeps its signature (all existing tests compile): defaults for everything, `paths = Paths::default()` (no disk I/O), `lessons = load_lessons(&catalog)`, `examples = load_examples()`.
- `pub fn startup(engine: Box<dyn EngineClient>, paths: Paths) -> Self`: `(catalog, errs) = library::load_catalog()`; `new(engine, catalog)`; `catalog_errors = errs`; `paths`; `settings = read_json(paths.settings()).sanitized()`; `progress`, `recent` read; `restore_offer = paths.autosave().is_some_and(|p| p.is_file())`.

### 19.2 `frame()` order (replaces app.md §27 order; keep the existing pieces)
1. `t0`; `now_s`. If `apply_settings_pending`: `settings::apply_to_ctx`, clear the flag.
2. `pump_engine()` (with the capture hook and `engine_name`).
3. `lesson_tick()`; tidy animation step (§8.3); update `counters.sim_ms_run`.
4. Shortcuts (`collect_shortcuts`, before any widget).
5. Close request check (§10.5).
6. `problems = check_network(..)`.
7. Panels in this order: `Panel::top("menu")`, `Panel::top("transport")`, `Panel::left("palette")` (locked in lessons), `Panel::right("sidedock")`, `Panel::bottom("plots")`, then `let before_canvas = self.model.clone();` and `CentralPanel` with `canvas_ui` (CanvasFrameState gains `look: Look`, `highlight: Option<(Target, f32 /*phase seconds*/)>`, `locked: bool` (lesson: CreateProjection actions are dropped with toast `Connecting is locked during the lesson.`, palette drops ignored, DeleteSelection ignored)). After the canvas: undo records for Connect/Move (§8.4), `counters.pans += number of Pan actions`.
8. Overlays (each only when relevant): empty-canvas onboarding, goal HUD, demo caption, "What to watch" note, gallery window, settings window, file windows, unsaved modal, restore modal, celebration, help window, toasts.
9. `if capture.is_none() { sync_probes() }`; `autosave_tick()`; if `ctx.input(|i| i.pointer.any_released())` `undo.seal()`; window title update; `flush()`.
10. Repaint: as app.md, plus while a demo runs, a tidy animation runs, a highlight is active, a capture runs, or the celebration animates.
11. `perf.record(..)`.

### 19.3 `main.rs` GUI path
```rust
crash::install(storage::Paths::from_env().crash_log());
// --engine ref (default) -> Box::new(refclient::RefClient::new(Box::new(mock::SystemClock::new())))
// --engine mock          -> Box::new(mock::MockEngine::new(Box::new(mock::SystemClock::new())))
// app = BioNetApp::startup(engine, Paths::from_env()); EframeApp { inner: app }
```
`EframeApp::on_exit`: if `!inner.dirty()`, remove the autosave files; then send Shutdown as before. If the merged `main.rs` already has other engine choices (e.g. a host/Julia engine), keep them and add `ref` to the list; `ref` stays the default only if no Julia choice exists (then record it under Deviations).

---

## 20. Ordered steps (each ends with its verification)

Batch the edits of a step, run its checks once, fix everything from that run, rerun only what failed.

1. **Lane copy and reading.** Create `/mnt/c/code/BioNet-learn` (§0.1). Read `docs/CONTRACT.md`, `docs/plans/app.md` §3-§28, `crates/bionet-app/README-lane.md`, `crates/bionet-app/src/{app,canvas,inspector,palette,headless,model,hit,snap,links,geom,selection,shortcuts,transport}.rs`, `crates/bionet-lesson/src/{format,validate,check,results}.rs`, `crates/bionet-doc/src/{view,model,compile,id}.rs`, `crates/bionet-ref/src/{engine,builtin,lib}.rs`, `crates/bionet-dsl/src/lib.rs`, `lessons/01_lif/lesson.json`. Check: V1 on the untouched copy (must pass; if not, stop and tell the coordinator).
2. **bionet-lesson additions** (§5.1, §5.2, §5.3 except lesson0.rs). Check: V1; V2 `-p bionet-lesson`.
3. **Lesson 0** (§6) + `tests/suite/lesson0.rs`. Check: V2 `-p bionet-lesson lesson0`. Paste the printed `first_run` measurements into Deviations (informational). If `lesson0_passes_on_ref` fails, do not change the network; report the failing condition and its measured value to the coordinator and stop.
4. **bionet-doc `NodeView.flipped`** (§9.1). Check: V1; V2 `-p bionet-doc`.
5. **App dependencies, build.rs, embedded, library catalog, palette grouping** (§0.3, §7). Check: V1; V2 `-p bionet-app embedded:: library::`; V3.
6. **Model/geometry: flip, from_spec, pinned probes, undo, tidy** (§8, §9.2, §9.3) incl. `flip_selection`, `tidy_now`, undo wiring in app.rs, shortcuts. Check: V1; V2 `-p bionet-app geom:: links:: hit:: snap:: model:: selection:: undo:: layout:: shortcuts:: app::`.
7. **RefClient** (§4). Check: V1; V2 `-p bionet-app refclient::`.
8. **Storage, settings, docio, file menu, autosave, examples** (§10, §11). Check: V1; V2 `-p bionet-app storage:: settings:: docio:: filemenu:: examples::`.
9. **Problems, concepts, docs panel, side dock, onboarding, link readout** (§13, §14, §15). Check: V1; V2 `-p bionet-app problems:: concepts:: docs_panel:: links:: onboarding::`.
10. **Lesson runtime and UI** (§12) + `lesson::run::tests`, `lesson::tasks::tests`, `lesson::text::tests`, then `lesson::playthrough`. Check: V1; V2 `-p bionet-app lesson::`.
11. **Headless shots, crash, main** (§17, §18, §19.3). Check: V1; V2 `-p bionet-app shot:: crash:: headless::`; V3; V5 (expect exit 0 twice and 13 PNGs; copy them to `dist/shots/`).
12. **Finish.** V4. Fix, rerun only what failed. Append NEEDS (§21). Write Deviations. Walk the Definition of Done.

---

## 21. `docs/NEEDS.md` entries (append in the lane copy)

```
## Lane learn
LN1 (library): lessons/01_lif step `hit_40hz` has no `solution`. Please add `"solution": [{"pop": "cell_a", "name": "i_e", "value": 303.5}]` (schema-1 compatible field from bionet-lesson). Until then the app hides "Show me the answer" for that step and the playthrough test uses a fallback. Optional: add `demo`, `recap` and `quiz` to lesson 1 (formats in docs/plans/learn.md §5).
LN2 (doc): lane learn added `NodeView.flipped: bool` (`#[serde(default, skip_serializing_if = "is_false")]`) and `ViewState::set_flipped` under a scoped coordinator grant. Layout only: never in the Document, never hashed; existing view JSON is byte-identical.
LN3 (content): the examples loader assumes examples/<slug>/{network.json (bionet-doc Document), example.json {title, one_line, difficulty 1-3, tags, what_to_watch, try_this}, optional network.bionet-view.json}. Examples without a view are laid out with Tidy. Tell lane learn if the schema differs.
LN4 (host/app integration): the binary's default engine is the in-process RefClient (bionet-ref, BNSS-1), engine name "bionet-ref". Lesson experiments are allowed on any engine whose Ready.engine is not "mock". When the Julia host adapter lands, lessons work unchanged; problem P009 only fires for "bionet-ref".
LN5 (refengine): RefEngine has no API to remove or replace a probe; RefClient reads `state()` each step instead of `add_probe`. A `remove_probe` or `replace_probe` would let it use the native probe path.
LN6 (coordinator): Flip is bound to H, not F, because F is "Fit" (app plan §25, PiSim convention).
LN7 (refengine/lesson authors): the app's engine ids are p1, p2, ... (not the lesson's pop ids), so Poisson and connectivity streams differ from a run of the lesson spec as written. Lesson conditions must not depend on one random realisation (lesson 0's do not).
```

---

## 22. Conflicts with existing plans (for the coordinator)

1. **app.md §25 binds F to FitView**; the coordinator asked for F = Flip. This plan keeps F = Fit and uses H for Flip (D7, LN6).
2. **app.md §17/§28: the binary uses MockEngine; "this crate must not depend on bionet-host".** This plan adds a bionet-ref dependency (feature `mock`) and makes RefClient the default (D1). It still does not depend on bionet-host.
3. **app.md §3 "Do not add other dependencies".** This plan adds bionet-doc, bionet-dsl, bionet-lesson, bionet-ref, serde, serde_json (all in-workspace or workspace deps; no crates.io additions).
4. **app.md §21 inspector panel** becomes a tab of the new side dock; **§24 empty text** becomes the onboarding overlay; **§22 palette** becomes grouped and lockable.
5. **doc.md ownership**: §9.1 edits `crates/bionet-doc/src/view.rs` (one field). Needs the coordinator's scoped grant (fallback in §9.1).
6. **library.md lesson format**: additions are backward compatible but are made by this lane in `crates/bionet-lesson` (owned here per the coordinator); Coordinator grant: this lane ALSO adds the `solution` field (and optionally `demo`, `recap`, `quiz`) to `lessons/01_lif/lesson.json` itself, so LN1 is done here; the playthrough test then uses that solution, no fallback.
7. **doc.md D13** says view edits are not in the command log; this plan's undo is app-local snapshots, so nothing conflicts, but bionet-doc's `Editor` stays unused by the app.

---

## 23. Definition of done

- [ ] Only owned paths changed (§0.2); `git diff --stat` (or a file listing compared with main) shows nothing else.
- [ ] No crates.io dependency added; bionet-app depends on bionet-doc, bionet-dsl, bionet-lesson, bionet-ref (optional, `mock`).
- [ ] V1 passes; V3 passes (both feature combos).
- [ ] Every test named in this plan exists and passes (V2 per step, V4 at the end), including `lesson0_passes_on_ref`, `lesson0_playthrough`, `lesson1_playthrough`, `every_example_loads_and_builds`, `all_scenes`.
- [ ] V4 clippy `-D warnings` clean for bionet-app, bionet-lesson, bionet-doc; workspace suite green.
- [ ] V5: `run_cli` exits 0; `--shot all` exits 0 and writes 13 PNGs, copied to `dist/shots/`.
- [ ] lessons/01_lif still parses and validates unchanged (`new_fields_default`).
- [ ] Every user-facing string in §6, §10-§18 appears verbatim (spot-check with grep for 10 of them, e.g. `Start lesson 1`, `Save your changes?`, `No problems found`, `Need a hint?`, `LESSON COMPLETE!`, `Arrange the populations neatly`).
- [ ] Every colour-coded state also has a glyph or text (✓/✖/⏳/○, Myth:/Actually:, Easy/Medium/Hard, severity glyphs).
- [ ] `docs/NEEDS.md` has LN1-LN7; Deviations written in `crates/bionet-app/README-lane.md`.
- [ ] Final report to the coordinator: test counts per crate, the `first_run` measurements, the shot list, the headless p95, deviations, and the reminder that the Windows build (`scripts/build-release.ps1 -Fast`) is theirs to run.

---

## 24. Pitfalls

- **egui 0.37 APIs** (verified on dn1's registry): `egui::Modal::new(id).show(ctx, |ui| ..)`, `egui::MenuBar::new().ui(ui, |ui| ..)`, `ctx.set_zoom_factor(f32)`, `ctx.all_styles_mut(|s| ..)`, `ctx.tessellate(Vec<ClippedShape>, f32) -> Vec<ClippedPrimitive>`, `ViewportCommand::CancelClose`, `i.viewport().close_requested()`, `ImageData::Color(Arc<ColorImage>)` is the only image variant, `TexturesDelta { set: HashMap<TextureId, SmallVec<[ImageDelta; 1]>>, free }`, `ImageDelta { image, options, pos: Option<[usize; 2]> }`. `egui::Id::new` is deprecated in this version (lane app used `Id::unique(..)` for root ids): build every new root id the same way the merged code does. When unsure, grep `~/.cargo/registry/src/*/egui-0.37.0/src` on dn1.
- **Windows draw nothing on their first frame** (sizing pass). Scenes and tests must run a few frames after opening a window before collecting texts.
- **`consume_key` and Shift**: register Ctrl+Shift+Z before Ctrl+Z in `SHORTCUTS`.
- **Captures and probes**: never call `sync_probes` while a capture runs, or the frames' probe vectors stop matching the captured layout.
- **Frames from before a rebuild** can still arrive after `start_experiment`; only frames after the `Built` event are captured (`armed`).
- **Live params vs rebuild**: lesson steps force `built_hash = None` on entry and on every experiment, so the engine always starts from step 0 with exactly the graded parameters.
- **`deny_unknown_fields` on the lesson structs**: every new field needs `#[serde(default)]`; fix all struct literals in bionet-lesson tests.
- **Determinism**: Tidy uses no clocks or hash maps (BTreeMap/Vec only). Do not iterate a `HashMap` anywhere in layout, problems, docio or shots ordering (the texture map in headless is keyed lookup only).
- **The demo network in RefClient** (1450 neurons, FixedProb) runs slower than real time in debug builds; tests use small lesson networks or MockEngine for the demo.
- **Atomic writes on Windows**: `std::fs::rename` replaces an existing file on Windows (MoveFileExW with REPLACE_EXISTING); keep the temp file in the same folder.
- **Never run the GUI on dn1**; shots use the CPU rasterizer only.
- **dn1 is shared**: one heavy cargo command at a time per lane; never `cargo clean` outside `~/code/BioNet-learn` and `~/code/targets/BioNet-learn-*`.

## 25. Uncertainties (decided here; revisit when named)

| Topic | Decision | Revisit when |
|---|---|---|
| examples schema | §11 shape; content.md owns it | content.md lands (LN3) |
| flip storage | `NodeView.flipped` in bionet-doc (scoped grant), sidecar fallback | coordinator answer |
| default engine | RefClient; lessons blocked on "mock" | Julia host adapter merges (LN4) |
| Problems thresholds | 200 Hz over 200 ms; silent after 2 s; dt <= tau/10 | user feedback |
| Text size | zoom factor scales the whole UI | if users want text-only scaling |
| Screenshot fidelity | CPU rasterizer without gamma; for review only | a GPU-backed harness is wanted |
| Tidy long edges | no dummy nodes for edges spanning several columns | crossings look bad on big networks |

## Deviations (lane learn)

(Executor: list here and in `crates/bionet-app/README-lane.md` every change from this plan, with the reason.)
