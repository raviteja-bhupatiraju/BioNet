# BioNet frozen contract (v0)

Read this before touching anything. Types live in `crates/bionet-core` and `crates/bionet-proto`; they are the source of truth, this file explains them. Changing a frozen item = message the coordinator, do not edit unilaterally.

## Architecture
Rust owns the document, DSL, validation, GUI, lesson runner. Julia (1.13) is a backend process: it receives validated `ComponentIr` + `NetworkSpec` over `bionet-proto` and returns events/frames. Julia never evals raw text from users or LLMs; codegen emits Julia only from `ComponentIr` (whitelisted ops). A Rust reference engine (`bionet-ref`) is the test oracle and the future web backend.

## Units (internal, coherent)
time ms, voltage mV, current pA, conductance nS, capacitance pF, rate 1/ms (UI shows Hz). `Dim([T,V,I])` exponents. All parameters/states in IR are stored in internal units; `unit_label` is display only.

## Port types
Spikes, Voltage, Current, Conductance, Rate, Modulator, Error, Reward, Data. Links require equal types; conversions are adapter components.

## DSL (.bn) syntax, frozen shape (grammar details owned by lane `dsl`)
```
component lif : neuron {
  id "bionet.lif"; version "0.1.0"; rung 4; differentiable none;
  param tau_m : ms = 20 [1 .. 200] live;     // name : unit = default [min .. max] (live|recompile)
  param v_th  : mV = -50;
  state v : mV = v_rest;
  port in  i_syn : Current;
  port out spikes : Spikes;
  solver exp_euler; max_dt 0.5 ms;
  dynamics { d(v)/dt = (v_rest - v)/tau_m + i_syn/c_m; }
  on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }
  doc { one "..."; paragraph "..."; derivation "..."; grounding "..."; ref "Gerstner 2014 ch.1";
        simplifies "bionet.adex"; misconception "A spike is the same as an activation"; status "useful abstraction"; }
}
```
Synapse extras: `on pre { g += w; }`, `on post { ... }`. Units in expressions are checked by `bionet-dsl`.

## Protocol
`bionet-proto`: JSON-lines `Command`/`Event` over loopback TCP; engine prints `LISTENING <port>` on stdout, host connects, sends `Hello`, expects `Ready`. Bulk frames in v0 travel as `Event::Frame` (spike index lists + probe f32 vectors); mmap channel is a later spike, do not build it.

## Determinism
Counter-based RNG (Philox or SplitMix64 keyed by (seed, stream-id, index)), stream per population and per projection. Same platform + same thread count must be bit-exact.

## Repo layout / lane ownership
| Lane | Owns |
|---|---|
| dsl | `crates/bionet-dsl` (parse .bn -> ComponentIr, unit check, whitelist, LaTeX/text render, diagnostics) |
| julia-engine | `engine-julia/` (server, kernels, generated-kernel loader), consumes ComponentIr JSON |
| codegen | `crates/bionet-codegen-julia` (ComponentIr -> Julia source string) |
| host | `crates/bionet-host` (spawn/supervise engine, client, watchdog, headless `bionet-cli run`) |
| refengine | `crates/bionet-ref` (pure-Rust LIF/Poisson/exp-synapse/STDP oracle, same NetworkSpec) |
| doc | `crates/bionet-doc` (Document model, stable-ordered serialization, schema version, command log + undo, content hash) |
| app | `crates/bionet-app` (eframe+wgpu: canvas, transport bar, raster, voltage probe; talks via a `trait EngineClient`, mock impl included) |
| library | `components/*.bn` (LIF, cond synapse+STDP, Poisson, surrogate LIF layer or rate unit) + `lessons/` first lesson + `crates/bionet-lesson` format+checker |

## Rules for every lane
- Rust compiles/tests only via `dn1-build check` or ssh to dn1 (see ~/.claude/rules/rust-builds.md). Work in your own directory copy; unique dir name. Never `cargo clean` outside your own target.
- No installs. Julia 1.13.3 is at `~/.juliaup/bin/julia` on dn1.
- Every component needs its didactic half. Every module ships tests. Allocation-free kernels (Julia: `@allocated == 0` test).
- Stay inside your owned paths. Cross-lane needs go in `docs/NEEDS.md` of your copy, not as edits to others' code.

## Amendments (coordinator rulings, 2026-11-13, for the book target; see docs/plans/book-gap.md §3)
- **A1 (D1) Expression whitelist extended:** `sin(x)`, `cos(x)` (dimensionless argument); counter-based `rand_uniform(seed)`, `rand_normal(seed)`, `rand_shared(seed)` (SplitMix64 keyed by seed parameter, instance index, step and call-site index; `rand_shared` not keyed by instance); reserved variables `idx` (0-based instance index) and `pop_size`. Replaces the earlier ruling "no randomness in IR". Determinism rules above still hold.
- **A2 (D2) Projection probes:** `Command::Probe{pop: <proj id>, state: "w" | <trace>, neurons: <synapse indices>}`, frame key `"<proj>.<state>"`. PROTOCOL_VERSION stays 1.
- **A3 (D3) Native non-BNSS intrinsics** keyed by component id are allowed (first: the `bionet.cable` family); Julia-only, no bionet-ref parity required.
- **A4 (D4) `Kind::Plasticity`** = generated synapse with per-synapse state (one instance per synapse, not lumped); it must declare a state `w` (the per-synapse weight, initialised from its init expression; a live param `w0` receives `ProjSpec.weight`), has no spike ports and at most one non-Spikes Out port (summed per post neuron into the post population), may use `on post`, and reads post-neuron states through In ports bound by name. Call order per step n: `on_pre!` at arrival (t_n), `step!`, then `on_post!` (t_{n+1}). See docs/plans/l-plasticity.md and codegen.md §0.10.
- **A5 (D5–D10)** Timed protocols and sweeps are host-side; no data-streaming commands for now; no new Solver variants; new component ids instead of widening builtin parameter ranges (`book.*` prefix); lesson-format extensions with Julia-side checking; frames stay step-quantised.
