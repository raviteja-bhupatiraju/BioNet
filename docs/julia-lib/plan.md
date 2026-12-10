# BioNet.jl — one Julia library for every simulation and algorithm

Owner's choices (2026-11-30): **both** a single engine for everything and a student-facing Julia API; **precompiled system image** for startup; **every exercise** (path, challenges, project, Textbook track, Lab tools) runs on it. Audits: `audit-engine.md`, `audit-algorithms.md`, `audit-exercises.md`.

## Where we start

- Julia (`engine-julia/`, BioNetEngine) runs only the simulation core, natively for 6 components; 57 more come from Rust-generated code. No analysis code, no public API; reachable only over the socket protocol.
- Rust holds everything else: the built-in engine (9 parts), metrics/sweeps/phase plane/bifurcation (`bionet-analysis`), protocols and sweeps (`bionet-host`), lesson metrics and behaviour checks (`bionet-lesson`).
- Generated Julia parts differ numerically from bionet-ref (exp, update formula, input summing, RNG keys, plasticity order). The 4 BNSS-1 parts are bit-exact across engines.
- No sysimage; installed app compiles the engine on first launch; Julia runs single-threaded.

## Guiding rules

1. **Julia is the reference engine.** bionet-ref becomes a fallback (Julia missing or crashed) and a test oracle. Every one of its 9 parts gets a native Julia implementation that is **bit-exact** with it, so existing lesson calibrations survive unchanged.
2. **One definition per measure.** The three rate and three CV definitions get distinct names (`rate_window`, `rate_isi`, `cv_pooled`, `cv_mean`), used identically in Julia and Rust.
3. **Grading code = library code.** Lesson metrics and behaviour checks live in `BioNet.Checks`; exercises and student scripts call the same functions. The Rust checkers stay as the fallback mirror, held equal by parity tests.
4. Julia style per the owner's rules: functional, small pure functions, explicit `@inbounds` kernels where speed needs them.

## Library layout

```
BioNet.jl (umbrella, exports the student API)
├── BioNetEngine   core: build, step, plasticity, cable, probes, checkpoints, server (existing)
├── Models         native parts: the 9 ref parts + cable + pre-generated catalogue of the other components
├── Networks       populations, links, connection rules, topology queries
├── Inputs         Random spikes, Steady beat, One spike, Push, protocols (timed parameter changes)
├── Simulate       run!, live stepping, recording
├── Measure        spike/trace metrics: count, rate_window, rate_isi, ISI, cv_pooled, cv_mean, first spike, PSTH, crossings
├── Analysis       Sweeps (grid/zip, parallel), FI curves, PhasePlane, Bifurcation, figure fits
├── Checks         lesson Metric/XMetric/XCondition, curve conditions, the 7 behaviour checks
└── Student        friendly names: Neuron, TiringNeuron, RandomSpikes(per_s), SteadyBeat, OneSpike, Push, excite!, inhibit!, learn!, run, rate, check
```

## Phases (lanes on dn1, Opus agents, as in the redesign)

| # | Phase | Main work | Size |
|---|---|---|---|
| 1 | **Engine parity** | BNSS-2 spec (9 parts + mixing rules); native Julia adaptive_lif, single_spike, regular_input, exp_curr(_inh) bit-exact with bionet-ref; built-in synapses may drive generated neurons (fixes Tiring + Excite and lesson 3.4); dual-engine harness that runs every path/Textbook/game network on both and compares hashes | ~2 weeks |
| 2 | **Algorithms to Julia** | Measure, Analysis, Experiments, Checks ported with Rust↔Julia parity tests on shared fixtures; socket protocol v2 (request ids; Schedule, Sweep, Measure, Check) | ~1.5 weeks, parallel with 1 |
| 3 | **Student API** | `BioNet.Student`, docstrings, example scripts, a short "BioNet in Julia" guide | ~1 week, after 2 starts |
| 4 | **System image** | PackageCompiler build env; workload replays ~220 real networks; Linux image on dn1, Windows image in `make-installer.ps1`; app passes `-J` and `-t auto` when the stamp matches; trial folder and installer ship bundled Julia + image; latency test (target: Julia ready ≤ 2 s) | ~1 week, after 1 |
| 5 | **Switch the app** | Julia default for all content; remove fix6 routing and the 8 s auto-fallback; grading through `Check`; bionet-ref only when Julia is absent/failed; all lesson suites run on Julia (Julia tests must fail, not skip, in CI) | ~1 week, after 1 + 4 |
| 6 | **Code tasks in exercises** | New lesson step `Code { prompt, starter, tests, solution }`; runs in a separate short-lived Julia worker from the same image; Complete fills in the solution (D15); first code tasks in stage 5 and the Textbook track | ~1.5 weeks, after 3 + 5 |
| 7 | Later | Port the code generator to Julia so the engine no longer needs the Rust tool | ~2 weeks, optional |

Total: roughly 5–6 weeks of agent time for phases 1–6, with reviews (Critic, Teacher, Designer) after phases 5 and 6.

## Risks

- PackageCompiler support for Julia 1.13.3 is unverified; checked first in phase 4 (fallback: precompiled package caches shipped in the installer, slower but no compile on first launch).
- Windows sysimages cannot be cross-built from dn1; the Windows image is built on the host by the shipping script.
- Moving grading to Julia means the fallback engine grades with the Rust mirror; parity tests must cover every check.
