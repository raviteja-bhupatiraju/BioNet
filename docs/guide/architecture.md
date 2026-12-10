# BioNet architecture overview

A short map of the code for developers. The frozen cross-crate contract is [`docs/CONTRACT.md`](../CONTRACT.md); the detailed design of every part is in [`docs/plans/`](../plans/) (pointers at the end).

## The big picture

```
                 ┌──────────────────────────── bionet-app (Rust, egui/eframe + wgpu) ───────────────────────────┐
  components/    │ canvas · palette · inspector · Scope/instruments · lesson runner · course/Reference · game   │
  *.bn ──DSL──►  │                                                                                              │
  bionet-dsl     │   EngineClient trait ──┬── FallbackClient ── HostAdapter ── bionet-host ──TCP/JSON lines──┐ │
  (ComponentIr)  │                        │                                                                  │ │
                 │                        └── RefClient (bionet-ref, in process: the "built-in engine")      │ │
                 └───────────────────────────────────────────────────────────────────────────────────────────┼─┘
                                                                                                             ▼
                                         engine-julia (Julia 1.13 process) ◄── bionet-codegen-julia (ComponentIr → Julia)
                                         CPU backend · optional CUDA extension (BioNetEngineCUDAExt)
```

- **Rust owns** the document model, the DSL, validation, the GUI, lessons, the course, the game and all learner data.
- **Julia is a backend process.** It receives validated `ComponentIr` and a `NetworkSpec` over the `bionet-proto` protocol and returns spikes and probe frames. Julia never evaluates user text: Julia code is generated only from `ComponentIr`, using a whitelist of operations.
- **`bionet-ref`** is a pure-Rust reference simulator. It is the test oracle and, inside the app, the built-in engine.

## Crates

| Crate | Role |
|---|---|
| `bionet-core` | Frozen shared vocabulary: units (ms, mV, pA, nS, pF), port types, ids, `ComponentIr`. |
| `bionet-proto` | Versioned engine protocol: JSON-lines `Command`/`Event` over loopback TCP. |
| `bionet-dsl` | The `.bn` component language: parse, unit-check, whitelist-check, lower to `ComponentIr`; LaTeX/text rendering; diagnostics. |
| `bionet-codegen-julia` | `ComponentIr` → one Julia module per component. Library plus the `bionet-codegen-julia` CLI the engine calls (`LOADER_CONTRACT.md`). |
| `bionet-host` | Spawns and supervises the engine process; typed client, watchdog with restart and replay; the headless runner `bionet-cli`. |
| `bionet-ref` | Deterministic single-threaded reference simulator for the four built-in components (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`), all in `f64`, with its own `bn_exp`. |
| `bionet-doc` | The document model (populations, projections, groups, instruments), canonical JSON, SHA-256 content hash, command log and undo. |
| `bionet-content` | The component library (`components/*.bn`) and example networks (`examples/<slug>/`); content bundles. |
| `bionet-lesson` | Lesson file format, structural validation, and the checker that grades recorded results and learner answers. |
| `bionet-analysis` | Shared analysis: expression evaluator and symbolic derivative with codegen semantics, used by the book checker and the app's instruments (nullclines, Jacobians, fits). |
| `bionet-game-data` | Game layer without GUI: serde types of `game/**`, campaign resolution, stars, XP, ranks, badges, review deck, streaks, discovery detectors, profiles, teacher exports. |
| `bionet-app` | The application (feature flags `gui`, `mock`, `julia`; all default). Also the headless harness and screenshot scenes. |
| `bionet-book-check` | Headless verification of book content: runs every book example and lesson on the Julia engine and checks the results against reference values. |
| `bionet-tutorial-check` | Test-only: typed tutorial data, `reader.md` parser and lints, writing-level lint, and lesson runners on `bionet-ref` and on Julia; its suite checks everything under `tutorial/`. |
| `bionet-game-check` | Test-only: JSON-schema and structural checks of `game/**`, a reference model of the game rules, and scripted persona playthroughs. |
| `bionet-lessons-check` | Test-only: the stand-alone lessons in `lessons/` parse, validate and pass with a correct playthrough. |
| `bionet-book-stim-check` | Test-only: the stimulus electrode components `components/stim_*.bn`. |

The app's main modules (`crates/bionet-app/src/`): `app.rs` (state and frame), `canvas.rs`, `palette.rs`, `inspector.rs`, `plots.rs` and `instruments/` (Scope and instruments), `problems.rs`, `docs_panel.rs`, `filemenu.rs`, `settings.rs`, `theme.rs`/`widgets.rs`/`icons.rs` (design tokens and painted icons), `lesson/` (runner, panel, goal HUD, celebration), `tutorial/` (course map, Reference reader, explain cards, figures, glossary, notes, practice versions), `game/` (map, level cards, badges, profile, review, mini-games, teacher view), `hostclient.rs`/`refclient.rs`/`mock.rs` (engines), `headless.rs`/`shot.rs` (headless harness).

## The Julia engine

`engine-julia/` is a Julia 1.13 package (`BioNetEngine`), started by `bionet-host` as `julia --startup-file=no --project=engine-julia engine-julia/src/main.jl`. It prints `LISTENING <port>`, the host connects and sends `Hello`, the engine answers `Ready`.

- `server.jl`/`proto.jl`: protocol; `build.jl`/`connect.jl`: network construction; `step.jl`/`bnss.jl`: the step loop and the shared step semantics; `loader.jl`: loads generated component modules; `cable.jl`: native cable and compartment intrinsics (`bionet.cable` family); `plasticity.jl`, `probes.jl`, `proj_probes.jl`, `checkpoint.jl`, `precompile.jl`.
- Kernels are allocation-free (tested with `@allocated == 0`).
- **GPU extension.** `ext/BioNetEngineCUDAExt` adds a GPU backend when CUDA.jl is loaded from the stacked environment `engine-julia/gpu`. `backend.jl` chooses the backend from `BIONET_BACKEND` (`auto`/`cpu`/`gpu`) and `BIONET_GPU_MIN_NEURONS` (default 180 000). The CPU install stays offline and stdlib-only. See [`docs/plans/gpu.md`](../plans/gpu.md).

## Components and code generation

Components are written in the `.bn` DSL (`components/*.bn`, 63 files): parameters with units and ranges (`live` or `recompile`), states, ports, solver, `dynamics { d(v)/dt = … }`, events (`on when v >= v_th { … }`), and a mandatory didactic `doc { … }` block that feeds the Component help tab. `bionet-dsl` checks units and the expression whitelist and lowers to `ComponentIr`. The app sends `LoadComponent(ir)`; the engine calls `bionet-codegen-julia` (found via `BIONET_CODEGEN_JULIA`, which the host sets, or `PATH`) and loads the returned module. Recompile-only parameter overrides go to codegen; live parameters go into the runtime parameter vector.

## Determinism: BNSS-1

The **BioNet Shared Step Semantics, version 1** (BNSS-1, [`docs/plans/refengine.md` §3](../plans/refengine.md)) define exactly how a step works for the built-in components: update order, delays, the conductance scheme, Poisson sources, STDP, a platform-independent `bn_exp`, and `round_ties_away`. Randomness is counter-based (SplitMix64/Philox keyed by seed, stream and index; one stream per population and projection), so results do not depend on thread scheduling.

`bionet-ref` and the Julia engine both implement BNSS-1 and must agree **bit for bit** on the same platform and thread count. Golden values (hashes of whole runs, f-I steps, connectivity) were produced by an independent Python prototype and are asserted in both test suites. This is what makes the built-in engine a faithful fallback and lets lesson checks have exact expected values.

## Data trees

| Tree | Content | Format docs |
|---|---|---|
| `tutorial/` | The course: `tutorial.json` (8 units), `u00_welcome/` … `u07_dynamical_systems/` with one folder per lesson (`lesson.json`, `reader.md`, optional `practice.json`, widgets), `glossary.json`, `figures.json`, `coverage.json`, `schema/`. | [`tutorial.md`](../plans/tutorial.md) §10, [`l-lessonfmt.md`](../plans/l-lessonfmt.md), [`l-tutorial-core.md`](../plans/l-tutorial-core.md) |
| `game/` | `campaign.json`, `worlds/*.json`, `bosses/`, `labs/`, `minigames/*.json`, `badges.json`, `ranks.json`, `review/distractors.json`, `coverage_game.json`, `schema/`. | [`game.md`](../plans/game.md) §13 |
| `lessons/` | The original stand-alone lessons (the app's **Extra labs** menu). | [`lessons.md`](../plans/lessons.md), [`learn.md`](../plans/learn.md) |
| `examples/` | 85 example networks (`network.json`, `example.json`, `view.json`). | [`content.md`](../plans/content.md), [`library.md`](../plans/library.md) |
| `components/` | The `.bn` component library. | [`dsl.md`](../plans/dsl.md), [`library.md`](../plans/library.md) |
| `book/reference/` | Independent reference implementations (Python) of book programs, used to produce expected curves and values. | [`l-harness.md`](../plans/l-harness.md) |

All of `tutorial/`, `game/`, `lessons/`, `examples/` and `components/` are embedded in `bionet-app` at build time. Authors can override them at run time with `BIONET_TUTORIAL_DIR`, `BIONET_GAME_DIR`, `BIONET_LESSONS_DIR` and `BIONET_COMPONENTS_DIR`.

The companion book `tutorial/nnBook2015_main.pdf` is the source for the curriculum but is never shipped. Reader text is original writing with short, page-referenced quotes only.

## Checkers

| Checker | What it guarantees | How to run (on dn1) |
|---|---|---|
| `bionet-book-check` | Every book example and book lesson runs on the Julia engine and matches its reference values or bands. | `cargo build -p bionet-book-check -p bionet-codegen-julia && target/debug/bionet-book-check --all --report r.json` from the repo root (`BIONET_JULIA` set) |
| `bionet-tutorial-check` | Every tutorial file parses and validates; coverage is complete; reader lints and writing level pass; every lesson passes with its reference playthrough on `bionet-ref` or Julia. | `cargo nextest run -p bionet-tutorial-check` |
| `bionet-game-check` | Every `game/**` file matches its schema; the campaign resolves; every book item is playable; the top rank is reachable; persona playthroughs behave. | `cargo nextest run -p bionet-game-check` |
| `bionet-lessons-check`, `bionet-book-stim-check` | Stand-alone lessons and stimulus components. | `cargo nextest run -p <crate>` |
| App tests | Unit tests, scripted playthroughs (`game::playthrough`, `lesson::playthrough`), and headless screenshot scenes with expected texts. | `cargo nextest run -p bionet-app` |

## Building and testing

Rust builds and tests run on the build server **dn1**, never on the developer laptop (see `~/.claude/rules/rust-builds.md`). The only local build is the native Windows shipping build.

```bash
dn1-build check                      # rsync to dn1:~/code/<dir> and cargo check --workspace --all-targets
dn1-build dev                        # debug Linux build -> dist/dn1/linux-dev/
dn1-build release                    # quick Windows cross-build (cargo-xwin) -> dist/dn1/windows-release/
scripts/test-all.sh                  # one batch: check, then clippy + full nextest suite + Julia Pkg.test() concurrently
```

Targeted tests over ssh (after `dn1-build check` has synced):

```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet
export PATH=$HOME/tools/nextest:$PATH CARGO_TARGET_DIR=~/code/targets/BioNet-test
cargo nextest run -p bionet-app game::
EOF
```

Use one `CARGO_TARGET_DIR` per lane (check, clippy, test, release). Julia engine tests: `julia --project=engine-julia -e 'using Pkg; Pkg.test()'`; GPU tests via `engine-julia/tools/dn1-gpu.sh`.

**Windows shipping build** (native, MSVC, on the Windows host; long and single-threaded, run only when shipping):

```powershell
scripts\build-release.ps1                 # fat LTO, codegen-units=1 -> target-win\x86_64-pc-windows-msvc\release\
scripts\build-release.ps1 -Fast           # thin LTO for quick local runs (used by run.ps1 -Build)
scripts\make-installer.ps1                # Inno Setup: bundled installer (needs a Julia 1.13 runtime: -JuliaDir or julia on PATH)
scripts\make-installer.ps1 -Flavor both   # bundled + slim; -SkipBuild repackages an existing build
scripts\make-installer.ps1 -WithGpu       # bundled installer with the GPU environment (CUDA.jl) pre-instantiated
scripts\run.ps1                           # launch a local build (Julia optional: without it the built-in engine runs)
```

Installers go to `dist\installer\`; the definition is `installer/bionet.iss` (stable AppId, version from `Cargo.toml`).

## Screenshots and the headless harness

The `mock` feature adds a headless mode that renders frames without a window, through egui's tessellator and a software rasterizer:

```bash
bionet-app --headless --shot NAME|all --out-dir DIR [--theme dark|light|both] [--contact-sheet]
bionet-app --headless --shot game_all --theme both --out-dir DIR      # every game_ scene
```

Further scenes are written by tests: `tutorial::shots::tests::tutorial_scenes` and `instruments::shots::tests::instrument_scenes` (output dir `BIONET_SHOTS_DIR`), and `polish_shots::tests::polish_scenes` (`BIONET_POLISH_SHOTS`). Those scenes assert their expected texts, so screenshots double as UI tests.

Refresh the editor walkthrough screenshots and regenerate the offline guides with:

```bash
CARGO_BUILD_JOBS=2 cargo run -p bionet-app --example guide_screenshots --offline -- docs/guide/img
bash scripts/build-docs.sh
```

The screenshot example renders the application itself and clicks the Toolbox and Connect controls. It writes PNGs to [`docs/guide/img/`](img/). The HTML guides embed the images so they remain available offline.

## Plans (`docs/plans/`)

| Area | Plans |
|---|---|
| Core | [`app.md`](../plans/app.md), [`doc.md`](../plans/doc.md), [`dsl.md`](../plans/dsl.md), [`codegen.md`](../plans/codegen.md), [`host.md`](../plans/host.md), [`julia-engine.md`](../plans/julia-engine.md), [`refengine.md`](../plans/refengine.md), [`gpu.md`](../plans/gpu.md) |
| Content and book | [`library.md`](../plans/library.md), [`content.md`](../plans/content.md), [`book-gap.md`](../plans/book-gap.md), [`l-harness.md`](../plans/l-harness.md), [`l-cable.md`](../plans/l-cable.md), [`l-ch3syn.md`](../plans/l-ch3syn.md), [`l-ch3plast.md`](../plans/l-ch3plast.md), [`l-ch56.md`](../plans/l-ch56.md), [`l-plasticity.md`](../plans/l-plasticity.md), [`l-stoch.md`](../plans/l-stoch.md), [`l-whitelist.md`](../plans/l-whitelist.md), [`l-runplan.md`](../plans/l-runplan.md), [`l-host.md`](../plans/l-host.md) |
| Learning | [`lessons.md`](../plans/lessons.md), [`learn.md`](../plans/learn.md), [`l-lessonfmt.md`](../plans/l-lessonfmt.md), [`tutorial.md`](../plans/tutorial.md), [`l-tutorial-core.md`](../plans/l-tutorial-core.md), [`l-tutorial-ui.md`](../plans/l-tutorial-ui.md), [`l-instruments.md`](../plans/l-instruments.md) |
| Game and polish | [`game.md`](../plans/game.md), [`ui-polish.md`](../plans/ui-polish.md) |

Cross-lane requests are tracked in [`docs/NEEDS.md`](../NEEDS.md).
