# Plan: lane `library` (components, lesson format and checker, lesson 1), revision 2

Audience: a Sonnet executor with no other context. Follow this plan exactly. Every design decision is
made here. Every file is given in full. Copy it byte for byte and do not "improve" it. If something
does not work as described, follow the failure rules in section 11 and stop there. Do not improvise.

This revision supersedes the first library plan. That plan was already executed in the working copy
`/mnt/c/code/BioNet-library`, so the copy contains outdated files. Section 2.3 lists what to delete and
what to overwrite. The main changes: the four builtin components now reproduce the engine lanes' builtin
IR exactly (ids, parameter names, defaults, ranges), the DSL grammar is followed strictly (no
`rand_uniform`), lesson 1 uses the new LIF defaults, checker diagnostics have stable codes, and a
second test phase compiles the `.bn` files with `bionet-dsl` and runs lesson 1 on `bionet-ref`.

Read first (frozen, never edit): `docs/CONTRACT.md`, `crates/bionet-core/src/{ir,ports,units,lib}.rs`,
`crates/bionet-proto/src/lib.rs`.

Contents
- 0 Context
- 1 Decisions
- 2 Working copy, ownership, file layout
- 3 Component files (full text) and the IR each must produce
- 4 Lesson file format
- 5 Crate API (exact signatures)
- 6 Checker rules, diagnostics, metrics, grading
- 7 Crate source files (full text)
- 8 Lesson 1 (full JSON) and its numbers
- 9 Tests (list, expectations, full text)
- 10 `docs/NEEDS.md` (full text)
- 11 Ordered steps (each with its verification) and failure rules
- 12 Verify commands
- 13 Definition of done
- 14 Pitfalls
- 15 Uncertainties and cross-lane conflicts

---

## 0. Context

- BioNet is a teaching simulator: a Rust egui front end, a Julia engine and a Rust reference engine
  (`bionet-ref`, the test oracle). Components are written in a DSL (`.bn`) that lane `dsl` compiles
  to `bionet_core::ir::ComponentIr`. The engines see only the IR.
- Internal units (coherent): ms, mV, pA, nS, pF, rate 1/ms (the UI shows Hz). pA/pF = mV/ms,
  nS*mV = pA, pF/nS = ms.
- `bionet-core` (frozen) defines `ComponentIr { id, name, kind, version, rung, params, states, ports,
  odes, solver, max_dt_ms, events, differentiable, didactic }`. `bionet-proto` (frozen) defines
  `NetworkSpec { dt_ms, seed, pops: Vec<PopSpec>, projs: Vec<ProjSpec> }`,
  `PopSpec { id, size, component, params: Vec<(String, f64)> }`,
  `ProjSpec { id, pre, post, synapse, conn, weight, delay_ms, params }`, `Command::Probe { pop, state,
  neurons }` and `Event::Frame { step, t_ms, spikes, probes }`. There is no stimulus concept, so a
  constant input current is the LIF parameter `i_e`.
- **Builtin ids.** The engine lanes reserve four ids and run hand-written kernels for them that follow
  the shared step semantics BNSS-1 (`docs/plans/refengine.md` section 3): `bionet.lif`,
  `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`. The engines never interpret the `odes`
  or `events` of these ids. They read only `id`, `kind`, `params` (name, default, min, max, live),
  the `v` state's `init` (LIF) and `max_dt_ms`, and they match parameters by name against the
  canonical tables of refengine section 3.5. A parameter name outside the canonical list is ignored
  with a warning when it appears in the IR, and it is a build error (`UnknownParamOverride`) when it
  appears in `PopSpec.params`/`ProjSpec.params`. The julia engine replaces its builtin metadata with
  whatever a `LoadComponent` of a builtin id carries (julia-engine plan section 6.2). Therefore the
  library's IR for these four ids must equal the refengine tables exactly, or both engines silently
  change behaviour.
- Any other id (here: `bionet.surrogate_lif`) goes through lane `codegen` (IR -> Julia source) and is
  hot-loaded by the julia engine.
- Lane `library` owns exactly: `components/*.bn`, `lessons/`, and `crates/bionet-lesson`. It also
  writes `docs/NEEDS.md` in its own working copy (CONTRACT: cross-lane needs go there). Touch nothing
  else. Do not edit the root `Cargo.toml`: its `members = ["crates/*"]` already includes the crate.
- Dependencies of `bionet-lesson`: `serde`, `serde_json` (workspace), `bionet-core`, `bionet-proto`.
  Phase B adds two in-workspace dev-dependencies, `bionet-dsl` and `bionet-ref` (decision D11;
  approved by the coordinator, NEEDS L11).
- Rust builds and tests run only on dn1, never locally (`~/.claude/rules/rust-builds.md`; section 12).

## 1. Decisions (made; reasons given so you can explain them, not revisit them)

D1. **Four builtin components reproduce refengine section 5.2 exactly** in every field the engines
read: `id`, `kind`, `version`, `rung`, `solver`, `max_dt_ms`, `differentiable`, the parameter list
(order, name, dim, unit label, default, min, max, live) and the LIF `v` init. They also reproduce the
documented `odes` and `events` exactly. Parameter `doc` strings and the didactic half are the
library's own (much richer than the fixtures). Section 3.6 lists every field and the two deliberate
differences (D3, D4). Reason: julia-engine D1 and section 6.2, refengine section 5.3.

D2. **File names equal component names**: `components/lif.bn`, `poisson.bn`, `exp_cond.bn`,
`exp_cond_stdp.bn`, `surrogate_lif.bn`; the component identifier is the file stem and the id is
`bionet.<stem>`. `ComponentIr.name` (the identifier after `component`) then equals the last id segment,
as the refengine fixtures require.

D3. **The synaptic weight `w` is a state, not a parameter**, in both synapses: `state w : nS = 0 nS`.
Reasons: (a) the refengine fixture's `OnPre` effect reads `Var w`, and the DSL rejects undeclared
names (E0201), so `w` must be declared; (b) as a parameter it would be a non-canonical name: bionet-doc
(doc plan D18) writes the fully resolved parameter list into `ProjSpec.params`, and both engines reject
an unknown override name, so every document-built network would fail; (c) STDP must assign `w`, and
only states can be assigned; the refengine STDP fixture already declares `w` as a state. Semantics
(coordinator decision, NEEDS L4, resolved): builtin synapses take `ProjSpec.weight` into their own
per-synapse weight at build; the declared state `w` and its init `0 nS` document that weight and are
ignored by the engines. Generated (non-builtin) synapses receive `ProjSpec.weight` through a live
*parameter* named `w` (julia-engine D4); builtins are not generated, so the two conventions do not
collide. A `w` entry in `ProjSpec.params` is ignored by the engines; lessons never set one.

D4. **`exp_cond_stdp` has no `In post : Spikes` port**, unlike the refengine fixture's port list.
Reasons: the doc lane (D11, as revised) needs a synapse to receive pre spikes through an `OnPre` rule
or an `In Spikes` port and to have exactly one non-Spikes `Out` port; a second Spikes input adds
nothing, and postsynaptic spikes reach `on post` from the
projection's post population without any port. Engines do not read ports of builtin ids, so BNSS-1
behaviour is unaffected. The refengine plan is aligning its section 5.2 fixtures to the library's
builtin declarations (`state w` in both synapses, no `post` port in `exp_cond_stdp`); the Phase B
fixture tests accept both the old and the aligned fixture form. Recorded in NEEDS L4, L5 and section 15.

D5. **Poisson is an engine intrinsic** (coordinator ruling: no random function in the v0 whitelist).
`poisson.bn` declares the interface (kind, parameter `rate`, out-port) and the didactic half; it has no
states, odes or events. The DSL therefore warns W0701 (`rate` never used); that warning is expected and
asserted.

D6. **The synaptic current is engine semantics.** Contract v0 cannot bind a value to a continuous
out-port, so `i_syn = g*(e_rev - v_post)` is not expressible. The ports exist (refengine fixture
shape), and the DSL warns W0703 (`i_syn`), W0701 (`e_rev`) and W0702 (`pre`, `v_post`); all asserted.
The dsl plan lets a non-Spikes out-port bind to a state of the same name and dimension (no W0703 for a
bound port). `i_syn` is an algebraic value, not a state, and neither synapse has a state named
`i_syn`, so it stays unbound and W0703 stays. Unbound out-ports are acceptable here only because
builtin ids are intercepted by the engines and never sent to codegen (which rejects them with
`OutPortWithoutState`).

D7. **Bridge component = surrogate-gradient LIF layer `bionet.surrogate_lif`, not a rate unit.**
Its forward pass is exactly the LIF without refractoriness, so the only new idea is the backward pass,
and the learner sees where the non-differentiability is (the step function). It declares
`differentiable surrogate` with a documented surrogate h(v) = 1/(1 + |v - v_th|/sg_width)^2 (SuperSpike
fast sigmoid; `sg_width` in mV keeps it dimensionally clean). A rate unit would be exactly
differentiable, and it would reinforce the conflation "a spike is an activation". Status label
"engineering trick". Its parameters reuse the LIF names, defaults and ranges (minus `t_ref`, plus
`sg_width`), `solver exact_linear`, `max_dt 0.5 ms`, `rung 5`. `sg_width` is unused by the forward
pass, so the DSL warns W0701 (asserted). It is not a builtin id: it is generated by codegen. Because
it goes through codegen, its only out-port is `spikes : Spikes` (codegen rejects any non-Spikes out-port
without a same-named state, `OutPortWithoutState`), and its single ODE satisfies codegen's strict
exact_linear rule (section 3.6).

D8. **Lesson 1 misconception: "A stronger input makes a neuron fire bigger spikes."** It is directly
measurable with the metric vocabulary (v_max stays at threshold while mean_rate doubles, two cells in
one run), and it is historically grounded (all-or-none principle; rate coding, Adrian and Zotterman
1926). "A spike is the same as an activation" needs an ANN comparison that lesson 1 does not build; it
is listed in `lif.bn` and is the primary misconception of `surrogate_lif.bn`.

D9. **Lesson 1 uses the component defaults** (tau_m 20 ms, c_m 250 pF, v_rest -65 mV, v_reset -70 mV,
v_th -50 mV, t_ref 2 ms), written out explicitly in every `PopSpec.params` so the lesson's numbers do
not depend on defaults elsewhere. R = tau_m/c_m = 0.08 mV/pA (80 megaohm), rheobase 187.5 pA.

D10. **Lesson format**: JSON, serde, `deny_unknown_fields` on every struct (typos fail loudly),
internally tagged enums (`type`, `kind`, `op`). Schema version 1. Steps carry `controls` (visible and
changeable params), a non-cumulative `setup`, an optional `run_ms`, and a tagged `body`
(`narrative | prediction | manipulation | challenge | checkpoint | reflection`). Pass rule: every
manipulation, challenge and checkpoint step must be `Passed`; predictions are graded but never block
(being wrong first is the point); reflections are ungraded. The network is a frozen `NetworkSpec`
(not a bionet-doc document; doc plan D16 marks lesson integration as later work).

D11. **Two test phases.** Phase A is self-contained (no other lane's crate): unit tests, lesson tests
against a stand-in engine that reproduces BNSS-1 for single LIF populations bit-exactly, and a
textual lint that pins every interface line of the `.bn` files. Phase B adds the in-workspace
dev-dependencies `bionet-dsl` and `bionet-ref` (path dependencies inside this repo, no external crate):
every `.bn` compiles with exactly the expected warnings, the four builtin IRs match
`bionet_ref::builtin` field by field, the library IRs drive `bionet-ref` exactly like its fixtures, and
lesson 1 passes on `bionet-ref` with results identical to the stand-in. Phase B runs only when the two
crates can be copied from their lanes' working copies and compile (gate in section 11). The
dev-dependencies themselves are approved by the coordinator (NEEDS L11); the gate exists only for the
case that the crates are missing or do not compile.

D12. **Checker diagnostics have stable codes** (`L001`..`L407`, section 6.1). Tests match codes, never
message text.

D13. **Doc strings in `.bn` files** are one line each, ASCII only, with no `"` and no `\` inside.
Math is plain text (`tau_m ln(...)`), never LaTeX. Comments in `.bn` files contain no `"` either.

## 2. Working copy, ownership, file layout

### 2.1 Working copy
- Path: `/mnt/c/code/BioNet-library` (exists). dn1 mirror: `~/code/BioNet-library` (created by
  `dn1-build`). If the directory does not exist, create it with
  `rsync -a --exclude target --exclude dist /mnt/c/code/BioNet/ /mnt/c/code/BioNet-library/`.
- Target dirs on dn1 (one per lane, never shared): check `~/code/BioNet-library/target` (used by
  `dn1-build check`), tests `~/code/targets/BioNet-library-test`, clippy
  `~/code/targets/BioNet-library-clippy`.

### 2.2 Final layout of the owned paths
```
components/
  lif.bn                 bionet.lif            (builtin, BNSS-1 kernel)
  poisson.bn             bionet.poisson        (builtin, engine intrinsic)
  exp_cond.bn            bionet.exp_cond       (builtin)
  exp_cond_stdp.bn       bionet.exp_cond_stdp  (builtin)
  surrogate_lif.bn       bionet.surrogate_lif  (generated by codegen)
lessons/
  01_lif/lesson.json
crates/bionet-lesson/
  Cargo.toml
  src/lib.rs             crate docs, module list, re-exports
  src/format.rs          lesson types (serde), Lesson helpers
  src/results.rs         SimResults, ProbeTrace, LearnerAnswer, LessonResults, from_frames
  src/metrics.rs         the five metrics
  src/validate.rs        structural rules + IR rules, LessonError with codes
  src/check.rs           grading, Report
  tests/suite/main.rs    one integration test binary ("suite")
  tests/suite/common.rs  helpers, BNSS-1 stand-in engine, hand-built LIF IR
  tests/suite/lesson1.rs lesson 1 tests
  tests/suite/lint.rs    component file lint
  tests/suite/dsl.rs     Phase B tests (compiled into the binary only in Phase B)
docs/NEEDS.md            cross-lane needs (this copy only)
```
Nothing else exists under `components/` (a test enforces it).

### 2.3 Delete these outdated files from the working copy first

The coordinator has approved deleting these leftovers of the earlier run in
`/mnt/c/code/BioNet-library`; delete them without asking.
```
components/cond_exp_synapse.bn
components/stdp_pair.bn
components/poisson_input.bn
components/VALIDATION.md
crates/bionet-lesson/tests/suite.rs
```
`components/lif.bn`, `components/surrogate_lif.bn`, every file in `crates/bionet-lesson/src/`,
`crates/bionet-lesson/Cargo.toml`, `lessons/01_lif/lesson.json` and `docs/NEEDS.md` are overwritten
with the contents below. `tests/suite.rs` must go: `tests/suite.rs` and `tests/suite/main.rs` would
both define a test target named `suite`.

---

## 3. Component files

Write each file exactly as shown (Unix newlines, one trailing newline). Alignment spaces inside
`param`/`state`/`port` lines are cosmetic; the lint normalises whitespace. Doc strings are single
lines; never re-wrap them.

### 3.1 `components/lif.bn`

````text
// Leaky integrate-and-fire point neuron with a constant bias current i_e.
// Builtin id: the engines run their native BNSS-1 kernel for bionet.lif and read only the parameter
// metadata, the init of v and max_dt from this file (docs/plans/refengine.md sections 3.5 and 5.2).
// Units: ms, mV, pA, pF (pA/pF = mV/ms). Doc strings: one line, ASCII, no double quotes, no backslashes.
component lif : neuron {
  id "bionet.lif"; version "0.1.0"; rung 4; differentiable none;

  param tau_m   : ms = 20  [1 .. 200]      live "Membrane time constant tau_m = R*c_m.";
  param c_m     : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_rest  : mV = -65 [-100 .. 0]     live "Resting potential (reversal potential of the leak).";
  param v_reset : mV = -70 [-100 .. 0]     live "Membrane potential right after a spike; must stay below v_th.";
  param v_th    : mV = -50 [-100 .. 20]    live "Spike threshold.";
  param t_ref   : ms = 2   [0 .. 50]       live "Absolute refractory period: v is held at v_reset.";
  param i_e     : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";

  state v : mV = v_rest "Membrane potential.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m;
  }

  on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }

  doc {
    one "A point neuron whose membrane charges like a leaky capacitor and that emits a spike event and resets whenever the voltage reaches a fixed threshold.";
    paragraph "The membrane is modelled as a capacitor c_m in parallel with a leak resistor R = tau_m/c_m whose battery is v_rest. Input current charges the capacitor; the leak pulls the voltage back to rest with time constant tau_m. Below threshold the model is exactly linear, so a constant current drives v exponentially towards v_inf = v_rest + I*R. When v reaches v_th the model emits a spike, sets v to v_reset and clamps it there for t_ref. The default v_reset of -70 mV lies below v_rest, a crude stand-in for the after-hyperpolarisation that follows a real spike. The action potential itself is not modelled: the spike is an event, so the LIF keeps spike timing and discards spike shape. Its firing rate grows with input current along a closed-form f-I curve that starts at the rheobase (v_th - v_rest)/R.";
    derivation "Charge balance on the membrane: c_m dv/dt = -(v - v_rest)/R + I with I = i_syn + i_e. Divide by c_m and set tau_m = R*c_m: dv/dt = (v_rest - v)/tau_m + I/c_m, in mV/ms on both sides because pA/pF = mV/ms. For constant I the exact solution is v(t) = v_inf + (v0 - v_inf) exp(-t/tau_m) with v_inf = v_rest + I*R, and exact_linear integration applies it step by step while the input is held constant over each step. Firing needs v_inf > v_th. From rest the first spike comes after t1 = tau_m ln((v_inf - v_rest)/(v_inf - v_th)). Every later interval starts at v_reset, so the steady interspike interval is T = t_ref + tau_m ln((v_inf - v_reset)/(v_inf - v_th)) and the rate is f = 1/T in 1/ms (multiply by 1000 for Hz). Rheobase: the neuron fires only if I > (v_th - v_rest)/R. For large I the climb time approaches tau_m (v_th - v_reset)/(I*R) and f approaches 1/t_ref. Defaults: R = 20 ms / 250 pF = 0.08 mV/pA (80 megaohm), leak conductance c_m/tau_m = 12.5 nS, rheobase 187.5 pA; at 300 pA, t1 = 19.6 ms, T = 25.4 ms and f = 39.4 Hz. On a time grid the threshold is tested at the end of each step and t_ref is rounded to whole steps, so measured intervals are rounded up to the grid.";
    grounding "Established: the passive membrane behaves as an RC circuit with time constants of roughly 10 to 30 ms in many cortical neurons, and spikes are close to all-or-none events whose rate grows with input. Abstraction: the whole cell is one compartment (no dendritic filtering), the leak is voltage independent, the threshold is a fixed voltage, and spike generation, after-hyperpolarisation, adaptation and the recovery of sodium channels are replaced by a reset plus a dead time. Consequences: no spike shape, no adaptation (the rate stays constant under constant input), no distinction between type I and type II onset, perfectly regular firing under constant input, and an f-I curve that is exact only for constant current. Despite this, integrate-and-fire models with adaptation predict the spike timing of real cortical neurons surprisingly well under fluctuating input (Jolivet et al. 2008).";
    ref "Lapicque L (1907) Recherches quantitatives sur l'excitation electrique des nerfs traitee comme une polarisation. J Physiol Pathol Gen 9:620-635.";
    ref "Abbott LF (1999) Lapicque's introduction of the integrate-and-fire model neuron (1907). Brain Res Bull 50:303-304.";
    ref "Brunel N, van Rossum MCW (2007) Lapicque's 1907 paper: from frogs to integrate-and-fire. Biol Cybern 97:337-339.";
    ref "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.";
    ref "Burkitt AN (2006) A review of the integrate-and-fire neuron model: I. Homogeneous synaptic input. Biol Cybern 95:1-19.";
    ref "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544.";
    ref "Jolivet R, Kobayashi R, Rauch A, Naud R, Shinomoto S, Gerstner W (2008) A benchmark test for a quantitative assessment of simple neuron models. J Neurosci Methods 169:417-424. (verify)";
    simplifies "bionet.adex";
    simplifies "bionet.hh";
    elaborates "bionet.perfect_if";
    misconception "A stronger input makes a bigger spike. In the LIF the spike has no amplitude at all, and in real neurons it is close to all-or-none; input strength shows up as firing rate.";
    misconception "A spike is the same as an activation. An ANN activation is a graded number computed instantly from the input; a LIF output is a sequence of all-or-none events in time, produced by a state that integrates input with memory tau_m.";
    misconception "The membrane follows the input instantly. It is a low-pass filter: after a current step it needs about tau_m to cover 63 percent of the way to its new steady state.";
    misconception "Any positive input eventually makes the neuron fire. Below the rheobase (v_th - v_rest)/R the voltage settles under threshold and the neuron stays silent forever.";
    experiment "Inject constant currents from 0 to 1000 pA in steps of 50 pA and plot the f-I curve against the closed form; find the rheobase and the 1/t_ref ceiling.";
    experiment "Double c_m while keeping tau_m fixed: the steady-state depolarisation halves but the time course is unchanged.";
    experiment "Set t_ref to 0 and drive with 5000 pA: what limits the rate now, and what does the time step have to do with it?";
    experiment "Drive the neuron with Poisson input through bionet.exp_cond and compare the ISI CV with the CV of 0 under constant current.";
    status "useful abstraction";
  }
}
````

### 3.2 `components/poisson.bn`

````text
// Homogeneous Poisson spike source: one Bernoulli trial per neuron per time step.
// Builtin id and engine intrinsic: contract v0 IR has no random function, so this file declares only
// the interface, the parameter and the didactic half. Engines draw u from the counter-based SplitMix64
// stream of the population (keyed by the seed and pop:<id>) and spike when u < 1 - exp(-rate*dt).
// The dsl warns W0701 because rate is never used in an expression; that is expected.
component poisson : input {
  id "bionet.poisson"; version "0.1.0"; rung 1; differentiable none;

  param rate : 1/ms = 0.01 [0 .. 1] live "Mean firing rate in spikes per ms (0.01 per ms = 10 Hz).";

  port out spikes : Spikes;

  solver exact_linear; max_dt 1 ms;

  doc {
    one "Each neuron of this source fires at random with a fixed mean rate, independently of its own past and of every other neuron.";
    paragraph "A Poisson process is the simplest model of an irregular spike train: in every short interval the chance of a spike is proportional to the interval length and independent of everything else. In each time step dt every neuron of the source draws one uniform random number and fires if it is below p = 1 - exp(-rate*dt), the probability that a Poisson process of that rate produces at least one event in dt. Spike counts in a window then have a variance close to their mean (Fano factor about 1) and interspike intervals are approximately exponential with a coefficient of variation about 1. Each population draws from its own counter-based random stream keyed by the network seed and the population id, so the same seed reproduces exactly the same spikes and adding another population does not change this one. Use it as background input that stands in for thousands of unmodelled presynaptic neurons, or as a controlled random drive.";
    derivation "Poisson process with rate r (1/ms): P(k events in T) = (rT)^k exp(-rT)/k!, mean and variance rT, ISI density r exp(-r t), ISI CV = 1. Discretisation: one Bernoulli trial per neuron per step with p = 1 - exp(-r dt), a pure number because rate (1/ms) times dt (ms) is dimensionless. The trial reports whether at least one event happened, so a step never holds more than one spike and the realised rate p/dt is slightly below r: at 10 Hz (r = 0.01 per ms) and dt = 0.1 ms, p = 0.0009995 and the realised rate is 9.995 Hz; at 1000 Hz it is 951.6 Hz. Counts over N steps have mean N p and variance N p (1 - p), so the Fano factor is 1 - p; ISIs are geometric with mean dt/p and CV sqrt(1 - p). Keep r dt well below 1 for Poisson-like statistics. Units: rate is stored in 1/ms; the interface shows Hz (multiply by 1000).";
    grounding "Established: cortical neurons in vivo often fire irregularly, with ISI CVs near 1 and spike-count Fano factors near 1 over short windows (Softky and Koch 1993; Shadlen and Newsome 1998). Abstraction: real spike trains have refractoriness (no ISIs shorter than about 1 to 2 ms), bursting, rate changes over time, correlations between neurons and, depending on the area, CVs below or above 1 (Maimon and Assad 2009). A homogeneous Poisson source has none of these. Engineering: the Bernoulli-per-step scheme caps the rate at one spike per step and slightly reduces variability; the random numbers come from a counter-based SplitMix64 generator keyed by seed, stream and index, so runs are reproducible and independent of thread count.";
    ref "Softky WR, Koch C (1993) The highly irregular firing of cortical cells is inconsistent with temporal integration of random EPSPs. J Neurosci 13:334-350.";
    ref "Shadlen MN, Newsome WT (1998) The variable discharge of cortical neurons: implications for connectivity, computation, and information coding. J Neurosci 18:3870-3896.";
    ref "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 1.";
    ref "Brunel N (2000) Dynamics of sparsely connected networks of excitatory and inhibitory spiking neurons. J Comput Neurosci 8:183-208.";
    ref "Maimon G, Assad JA (2009) Beyond Poisson: increased spike-time regularity across primate parietal cortex. Neuron 62:426-440.";
    ref "Steele GL, Lea D, Flood CH (2014) Fast splittable pseudorandom number generators. Proc ACM OOPSLA 2014, 453-472. (verify pages)";
    simplifies "bionet.gamma_input";
    simplifies "bionet.inhomogeneous_poisson";
    elaborates "bionet.regular_input";
    misconception "Random means evenly spread. Poisson spikes cluster: short intervals are the most likely ones, and the same mean rate can look bursty.";
    misconception "Real neurons fire like Poisson processes. They are often irregular, but refractoriness, bursting and correlations make them deviate, and some areas are far more regular.";
    misconception "A random simulation cannot be reproduced. With a counter-based generator and a fixed seed every run yields bit-identical spikes.";
    experiment "Record 100 neurons at 10 Hz for 10 s: compare the ISI histogram with r exp(-r t), and measure the CV and the Fano factor of 100 ms counts.";
    experiment "Raise the rate to 1000 Hz at dt = 0.1 ms and measure the realised rate and the Fano factor: where do 951.6 Hz and 1 - p come from?";
    experiment "Run twice with the same seed and once with another seed; compare the rasters.";
    status "useful abstraction";
  }
}
````

### 3.3 `components/exp_cond.bn`

````text
// Conductance-based synapse: each presynaptic spike adds w to g, g decays exponentially, and the
// current into the postsynaptic neuron is i_syn = g*(e_rev - v_post).
// Builtin id: the engines run the native BNSS-1 kernel. The current is engine semantics because
// contract v0 IR cannot bind a value to a continuous out-port; the dsl therefore warns W0703 for i_syn,
// W0701 for e_rev and W0702 for pre and v_post. w is per-synapse state that the engine sets to
// ProjSpec.weight at build (docs/NEEDS.md, item L4). Excitatory by default; e_rev = -80 mV is GABA-A-like.
component exp_cond : synapse {
  id "bionet.exp_cond"; version "0.1.0"; rung 3; differentiable none;

  param tau_syn : ms = 5 [0.1 .. 100] live "Decay time constant of the synaptic conductance.";
  param e_rev   : mV = 0 [-100 .. 50] live "Reversal potential of the synaptic channels.";

  state g : nS = 0 nS "Summed synaptic conductance onto one postsynaptic neuron.";
  state w : nS = 0 nS "Per-synapse weight (conductance jump per spike); the engine sets it to ProjSpec.weight at build.";

  port in  pre    : Spikes;
  port in  v_post : Voltage;
  port out i_syn  : Current;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(g)/dt = -g/tau_syn;
  }

  on pre { g += w; }

  doc {
    one "Each presynaptic spike opens channels that add w nanosiemens of conductance, which then decays exponentially and drives current towards the synapse's reversal potential.";
    paragraph "A presynaptic spike, arriving after the projection's delay, increments the conductance g by the weight w; g then decays with time constant tau_syn. The current into the postsynaptic cell is i_syn = g*(e_rev - v_post), so it depends on the postsynaptic voltage. Excitation versus inhibition is set by e_rev, not by the sign of w, which is always a non-negative conductance. As the postsynaptic voltage approaches e_rev the current shrinks, and it reverses beyond it; while g is open it also lowers the cell's effective input resistance and time constant. An inhibitory synapse whose e_rev equals the resting potential produces no voltage change at rest yet divides the effect of other inputs (shunting inhibition). Because the dynamics are linear in g, all synapses of a projection onto one neuron share one conductance, while every synapse keeps its own weight.";
    derivation "Channel current: i = g*(e_rev - v), units nS*mV = pA. Kinetics: dg/dt = -g/tau_syn between spikes and g -> g + w at each arrival, so after one spike at t0, g(t) = w exp(-(t - t0)/tau_syn) and the conductance integral is w*tau_syn (nS*ms). Exact decay over a step: g(t+dt) = g(t) exp(-dt/tau_syn). Effect on a LIF with leak conductance g_L = c_m/tau_m: c_m dv/dt = -g_L (v - v_rest) + g (e_rev - v), so the effective time constant is c_m/(g_L + g), shorter while the synapse is open. Small-conductance limit (driving force about constant, e_rev - v_rest): I0 = w (e_rev - v_rest) and the PSP is u(t) = R I0 tau_syn/(tau_m - tau_syn) (exp(-t/tau_m) - exp(-t/tau_syn)), peaking at t* = tau_m tau_syn ln(tau_m/tau_syn)/(tau_m - tau_syn). With the default bionet.lif (R = 0.08 mV/pA, tau_m = 20 ms) and w = 1 nS: I0 = 65 pA and the current-based peak is 0.819 mV at 9.24 ms; the conductance-based peak is slightly smaller, 0.813 mV at 9.22 ms, because the driving force falls and the leak rises while g is open. The engines compute the current once per step from g and v at the start of the step and hold it for the step, which is first-order accurate (0.821 mV peak at dt = 0.1 ms).";
    grounding "Established: synaptic currents are carried by ligand-gated channels with a reversal potential set by their ion selectivity, roughly 0 mV for AMPA receptors and about -70 to -80 mV for GABA-A receptors (chloride; it depends on the chloride gradient); the reversal of synaptic potentials was shown at the neuromuscular junction by Fatt and Katz (1951). Abstraction: instantaneous rise (real AMPA conductances rise in a fraction of a millisecond, GABA-A and NMDA more slowly), a single exponential decay, no NMDA voltage dependence or magnesium block, no receptor saturation, no short-term depression or facilitation, no stochastic release, and the synapse sits at the soma. A tau_syn of 5 ms is a compromise: AMPA decays in about 2 to 5 ms, GABA-A in about 5 to 10 ms (verify per preparation). Engineering choice: the conductance jump is instantaneous so the decay is exact between spikes.";
    ref "Fatt P, Katz B (1951) An analysis of the end-plate potential recorded with an intracellular electrode. J Physiol 115:320-370.";
    ref "Destexhe A, Mainen ZF, Sejnowski TJ (1994) Synthesis of models for excitable membranes, synaptic transmission and neuromodulation using a common kinetic formalism. J Comput Neurosci 1:195-230.";
    ref "Koch C, Poggio T, Torre V (1983) Nonlinear interactions in a dendritic tree: localization, timing, and role in information processing. Proc Natl Acad Sci USA 80:2799-2802.";
    ref "Destexhe A, Rudolph M, Pare D (2003) The high-conductance state of neocortical neurons in vivo. Nat Rev Neurosci 4:739-751.";
    ref "Kuhn A, Aertsen A, Rotter S (2004) Neuronal integration of synaptic input in the fluctuation-driven regime. J Neurosci 24:2345-2356.";
    ref "Rotter S, Diesmann M (1999) Exact digital simulation of time-invariant linear systems with applications to neuronal modeling. Biol Cybern 81:381-402.";
    ref "Roth A, van Rossum MCW (2009) Modeling synapses. In: De Schutter E (ed) Computational Modeling Methods for Neuroscientists. MIT Press.";
    simplifies "bionet.kinetic_synapse";
    simplifies "bionet.cond_alpha";
    elaborates "bionet.exp_curr";
    misconception "Inhibitory synapses have negative weights. Here w is a conductance and always non-negative; whether a synapse excites or inhibits depends on e_rev relative to the membrane potential.";
    misconception "Inhibition always hyperpolarises. With e_rev at the resting potential an inhibitory synapse causes no voltage change at rest but still divides the effect of excitation (shunting).";
    misconception "A synapse injects a fixed current. The current depends on the postsynaptic voltage through the driving force and vanishes at the reversal potential.";
    experiment "Set e_rev to -65 mV (the LIF resting potential) and deliver one spike: no PSP at rest. Now depolarise the cell with i_e = 100 pA and repeat: the same synapse now hyperpolarises.";
    experiment "Compare the PSP peak for w = 1, 5 and 20 nS: it grows less than linearly (0.81, 3.94 and 14.1 mV) because the driving force shrinks and the effective time constant shortens.";
    experiment "Swap in a current-based synapse with the same peak current and compare the responses when 100 inputs arrive together.";
    status "useful abstraction";
  }
}
````

### 3.4 `components/exp_cond_stdp.bn`

````text
// Conductance synapse with additive pair-based STDP: all-to-all pairing through exponential traces,
// hard weight bounds. One component because ProjSpec has a single synapse field.
// Builtin id: the engines run the native BNSS-1 kernel (each step: traces decay, a pre spike depresses,
// a post spike potentiates, then the traces of this step's spikes are incremented; a pre and a post
// spike in the same step do not pair). Ports as bionet.exp_cond: postsynaptic spikes reach on post from
// the projection's post population, so there is no second Spikes in-port (docs/NEEDS.md, item L5).
component exp_cond_stdp : synapse {
  id "bionet.exp_cond_stdp"; version "0.1.0"; rung 4; differentiable none;

  param tau_syn   : ms = 5     [0.1 .. 100] live "Decay time constant of the synaptic conductance.";
  param e_rev     : mV = 0     [-100 .. 50] live "Reversal potential of the synaptic channels.";
  param tau_plus  : ms = 20    [1 .. 200]   live "Decay time constant of the presynaptic trace (potentiation window).";
  param tau_minus : ms = 20    [1 .. 200]   live "Decay time constant of the postsynaptic trace (depression window).";
  param a_plus    : nS = 0.01  [0 .. 1]     live "Weight increase per unit of presynaptic trace at a postsynaptic spike.";
  param a_minus   : nS = 0.012 [0 .. 1]     live "Weight decrease per unit of postsynaptic trace at a presynaptic spike.";
  param w_min     : nS = 0     [0 .. 100]   live "Lower weight bound.";
  param w_max     : nS = 5     [0 .. 100]   live "Upper weight bound.";

  state g      : nS = 0 nS "Summed synaptic conductance onto one postsynaptic neuron.";
  state w      : nS = 0 nS "Plastic per-synapse weight; the engine sets it to ProjSpec.weight at build, which must lie in [w_min, w_max].";
  state x_pre  : 1  = 0    "Presynaptic trace: +1 per presynaptic spike, decays with tau_plus.";
  state y_post : 1  = 0    "Postsynaptic trace: +1 per postsynaptic spike, decays with tau_minus.";

  port in  pre    : Spikes;
  port in  v_post : Voltage;
  port out i_syn  : Current;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(g)/dt = -g/tau_syn;
    d(x_pre)/dt = -x_pre/tau_plus;
    d(y_post)/dt = -y_post/tau_minus;
  }

  on pre { g += w; w = clamp(w - a_minus * y_post, w_min, w_max); x_pre += 1; }
  on post { w = clamp(w + a_plus * x_pre, w_min, w_max); y_post += 1; }

  doc {
    one "A conductance synapse whose weight grows when the presynaptic spike comes shortly before the postsynaptic one and shrinks when it comes shortly after, by amounts that fall off exponentially with the time difference.";
    paragraph "The synaptic part is bionet.exp_cond: a presynaptic spike adds the weight w to the conductance g, which decays with tau_syn. On top of that every synapse keeps two decaying memories of recent spikes: x_pre jumps by 1 at every presynaptic spike and decays with tau_plus, y_post jumps by 1 at every postsynaptic spike and decays with tau_minus. When the postsynaptic neuron fires, w increases by a_plus*x_pre (recent presynaptic spikes may have helped to cause this one); when a presynaptic spike occurs, w decreases by a_minus*y_post (it came too late to help). Every pre-post pair within a few time constants contributes and the contributions add (all-to-all pairing). Weights are clipped to [w_min, w_max]. With a_minus*tau_minus larger than a_plus*tau_plus, as in the defaults, uncorrelated firing depresses on average, so only inputs whose spikes reliably precede the output's spikes grow, and inputs compete.";
    derivation "For one isolated pair with lag d = t_post - t_pre: if d > 0, x_pre = exp(-d/tau_plus) at the post spike, so dw = +a_plus exp(-d/tau_plus); if d < 0, y_post = exp(d/tau_minus) at the pre spike, so dw = -a_minus exp(d/tau_minus). This is the STDP window W(d). Because the traces add, the total change is the sum of W over all pre-post pairs, until a bound is hit. Defaults: d = +10 ms gives +0.00607 nS and d = -10 ms gives -0.00728 nS. Window integral: a_plus*tau_plus - a_minus*tau_minus = 0.2 - 0.24 = -0.04 nS*ms. For independent Poisson trains at rates r_pre and r_post the expected drift is r_pre*r_post*(a_plus*tau_plus - a_minus*tau_minus), which is -0.004 nS per second at 10 Hz each. Units: traces dimensionless, a_plus and a_minus in nS, w in nS. Engine schedule (BNSS-1): in every step the traces decay first, then a presynaptic spike depresses using y_post and a postsynaptic spike potentiates using x_pre, then the traces of this step's spikes are incremented. Lags are measured between spike emission times (the projection delay affects the conductance, not the traces), the conductance uses the weight from before this step's update, and a pre and a post spike in the same step do not pair.";
    grounding "Established: in hippocampal and cortical slices, pairing a presynaptic spike a few ms to tens of ms before a postsynaptic spike potentiates the synapse and the reverse order depresses it, with windows of tens of ms (Markram et al. 1997; Bi and Poo 1998). Abstraction: the window shape, its asymmetry and even its sign vary across synapse types, cell types, dendritic location and neuromodulatory state; plasticity also depends on firing rate, postsynaptic depolarisation and spike triplets, which pair-based rules cannot reproduce (Sjostrom et al. 2001; Pfister and Gerstner 2006). The mechanism is calcium dependent and the weight changes are expressed over minutes, while here they are instantaneous. Additive updates with hard bounds give bimodal weight distributions (Song et al. 2000); weight-dependent updates give unimodal ones (van Rossum et al. 2000).";
    ref "Markram H, Lubke J, Frotscher M, Sakmann B (1997) Regulation of synaptic efficacy by coincidence of postsynaptic APs and EPSPs. Science 275:213-215.";
    ref "Bi GQ, Poo MM (1998) Synaptic modifications in cultured hippocampal neurons: dependence on spike timing, synaptic strength, and postsynaptic cell type. J Neurosci 18:10464-10472.";
    ref "Gerstner W, Kempter R, van Hemmen JL, Wagner H (1996) A neuronal learning rule for sub-millisecond temporal coding. Nature 383:76-78.";
    ref "Song S, Miller KD, Abbott LF (2000) Competitive Hebbian learning through spike-timing-dependent synaptic plasticity. Nat Neurosci 3:919-926.";
    ref "van Rossum MCW, Bi GQ, Turrigiano GG (2000) Stable Hebbian learning from spike timing-dependent plasticity. J Neurosci 20:8812-8821.";
    ref "Morrison A, Diesmann M, Gerstner W (2008) Phenomenological models of synaptic plasticity based on spike timing. Biol Cybern 98:459-478.";
    ref "Sjostrom PJ, Turrigiano GG, Nelson SB (2001) Rate, timing, and cooperativity jointly determine cortical synaptic plasticity. Neuron 32:1149-1164.";
    ref "Pfister JP, Gerstner W (2006) Triplets of spikes in a model of spike timing-dependent plasticity. J Neurosci 26:9673-9682.";
    ref "Caporale N, Dan Y (2008) Spike timing-dependent plasticity: a Hebbian learning rule. Annu Rev Neurosci 31:25-46.";
    simplifies "bionet.stdp_triplet";
    simplifies "bionet.calcium_plasticity";
    elaborates "bionet.exp_cond";
    misconception "Neurons that fire together wire together, regardless of order. STDP is causal: pre-before-post strengthens, post-before-pre weakens, and perfectly simultaneous firing is not what drives potentiation.";
    misconception "STDP is the learning rule of the brain. It is one phenomenological summary of pairing experiments; real plasticity also depends on rate, voltage, calcium, neuromodulators and synapse type, and some synapses show reversed or symmetric windows.";
    misconception "Hebbian learning makes all weights grow without limit. With slightly stronger depression than potentiation and weight bounds, uncorrelated inputs weaken and inputs compete.";
    misconception "STDP alone implements supervised learning. It only reacts to spike timing; without a teacher signal or a neuromodulator it cannot tell a useful output from a useless one.";
    experiment "Pair one presynaptic and one postsynaptic spike at lags from -50 to +50 ms (pairs 1 s apart) and plot the weight change against the closed-form window.";
    experiment "Drive one LIF with 1000 Poisson inputs through plastic synapses, 10 percent of them correlated, and watch the weight histogram split into two peaks (Song et al. 2000).";
    experiment "Set a_minus equal to a_plus and repeat: what happens to the weights of uncorrelated inputs?";
    status "useful abstraction";
  }
}
````

### 3.5 `components/surrogate_lif.bn`

````text
// LIF layer for gradient-based training: exact LIF forward pass without refractoriness, plus a
// documented surrogate derivative for the backward pass. Not a builtin id: the julia engine runs code
// that the codegen lane generates from this IR. sg_width is read only by future gradient backends; the
// forward pass ignores it, so the dsl warns W0701 for sg_width.
component surrogate_lif : neuron {
  id "bionet.surrogate_lif"; version "0.1.0"; rung 5; differentiable surrogate;

  param tau_m    : ms = 20  [1 .. 200]      live "Membrane time constant tau_m = R*c_m.";
  param c_m      : pF = 250 [1 .. 10000]    live "Membrane capacitance.";
  param v_rest   : mV = -65 [-100 .. 0]     live "Resting potential (reversal potential of the leak).";
  param v_reset  : mV = -70 [-100 .. 0]     live "Membrane potential right after a spike (there is no refractory period).";
  param v_th     : mV = -50 [-100 .. 20]    live "Spike threshold.";
  param i_e      : pA = 0   [-5000 .. 5000] live "Constant injected (bias) current.";
  param sg_width : mV = 1   [0.01 .. 20]    live "Width of the surrogate derivative h(v) = 1/(1 + abs(v - v_th)/sg_width)^2; backward pass only.";

  state v : mV = v_rest "Membrane potential.";

  port in  i_syn  : Current;
  port out spikes : Spikes;

  solver exact_linear; max_dt 0.5 ms;

  dynamics {
    d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m;
  }

  on when v >= v_th { v = v_reset; emit spikes; }

  doc {
    one "A layer of LIF neurons that spikes exactly like a LIF going forward but, for learning, pretends that its all-or-none spike has a smooth derivative.";
    paragraph "Training spiking networks with gradient descent hits a wall: the spike is a step function of the voltage, S = H(v - v_th), whose derivative is zero everywhere except at threshold, where it is infinite, so no useful error signal flows through it. Surrogate-gradient learning keeps the exact spiking forward pass and replaces dS/dv in the backward pass only with a smooth bump centred on threshold. Here the bump is the fast-sigmoid derivative used by SuperSpike, h(v) = 1/(1 + abs(v - v_th)/sg_width)^2, which is 1 at threshold and 0.25 one sg_width away. Unrolled over time steps, the membrane update is a recurrent network with a fixed leak, so backpropagation through time applies. Refractoriness is omitted, as in most deep-learning spiking layers. This is a training device, not a claim about how brains compute gradients.";
    derivation "Forward pass: the same membrane equation as bionet.lif, dv/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m. One exact step with constant input is v[t+1] = beta*v[t] + (1 - beta)*v_inf[t] with beta = exp(-dt/tau_m) and v_inf = v_rest + (i_syn + i_e)*tau_m/c_m; at dt = 0.1 ms and tau_m = 20 ms, beta = 0.99501. This is the leaky neuron of deep-learning SNN libraries. Spike: S[t] = H(v[t] - v_th), then v = v_reset where S = 1. Backward pass: dS/dv is replaced by h(v) = 1/(1 + abs(v - v_th)/sg_width)^2 (Zenke and Ganguli 2018 write it with a steepness 1/sg_width). Properties: h(v_th) = 1; h at v_th plus or minus sg_width is 0.25; at plus or minus 3 sg_width it is 0.0625; the integral of h over v is 2*sg_width (in mV), so the scale of h, and with it the gradient magnitude, changes with sg_width. Many implementations also stop the gradient through the reset (they treat the reset term as a constant); this component recommends that choice for gradient backends. Without t_ref the f-I curve is the LIF curve with t_ref = 0: at 300 pA the interval is 23.4 ms (42.7 Hz), capped only by one spike per time step.";
    grounding "Engineering trick: nothing in the forward dynamics is new; the surrogate derivative is a mathematical substitute that makes gradient descent work and has no biological counterpart. Backpropagation through time needs symmetric weight transport, storage of the whole past and a separate backward phase, none of which neurons are known to have; whether the brain approximates gradient descent by other means is an open research question (Lillicrap et al. 2020). The forward model inherits every LIF abstraction and additionally drops the refractory period. Empirically, learning is robust to the exact surrogate shape but sensitive to its scale (Zenke and Vogels 2021). Compared with a rate unit, this layer keeps discrete spikes, so timing, sparsity and the step nonlinearity remain visible.";
    ref "Neftci EO, Mostafa H, Zenke F (2019) Surrogate gradient learning in spiking neural networks: bringing the power of gradient-based optimization to spiking neural networks. IEEE Signal Process Mag 36(6):51-63.";
    ref "Zenke F, Ganguli S (2018) SuperSpike: supervised learning in multilayer spiking neural networks. Neural Comput 30:1514-1541.";
    ref "Zenke F, Vogels TP (2021) The remarkable robustness of surrogate gradient learning for instilling complex function in spiking neural networks. Neural Comput 33:899-925.";
    ref "Bellec G, Salaj D, Subramoney A, Legenstein R, Maass W (2018) Long short-term memory and learning-to-learn in networks of spiking neurons. Advances in Neural Information Processing Systems 31.";
    ref "Bengio Y, Leonard N, Courville A (2013) Estimating or propagating gradients through stochastic neurons for conditional computation. arXiv:1308.3432.";
    ref "Eshraghian JK, Ward M, Neftci EO, Wang X, Lenz G, Dwivedi G, Bennamoun M, Jeong DS, Lu WD (2023) Training spiking neural networks using lessons from deep learning. Proc IEEE 111:1016-1054. (verify author list)";
    ref "Lillicrap TP, Santoro A, Marris L, Akerman CJ, Hinton G (2020) Backpropagation and the brain. Nat Rev Neurosci 21:335-346.";
    simplifies "bionet.lif";
    elaborates "bionet.rate_unit";
    misconception "A spike is the same as an activation. The forward output here is still a train of 0/1 events in time; only the backward pass pretends that the step is smooth.";
    misconception "Surrogate gradients make the neuron smooth. The forward pass is unchanged and exactly as discontinuous as before; the surrogate exists only inside the gradient computation.";
    misconception "If a spiking network can be trained with backprop, the brain must learn with backprop. Trainability is an engineering result; biological learning mechanisms are a separate empirical question.";
    experiment "Plot h(v) for sg_width = 0.5, 1 and 5 mV next to the true derivative of the step; check h(v_th) = 1 and the area 2*sg_width.";
    experiment "Compare the f-I curve of this layer with bionet.lif at t_ref = 2 ms; where do they differ, and why does the difference grow with the current?";
    experiment "When a gradient backend exists: train a two-layer network to fire a target spike count and vary sg_width over two orders of magnitude.";
    status "engineering trick";
  }
}
````

### 3.6 The IR each file must produce (checked by `lint.rs` in Phase A and `dsl.rs` in Phase B, sections 9.5 and 9.6)

The DSL (`docs/plans/dsl.md` sections 2.2-2.7) lowers these files as follows. The "Fixture" column
names the value in `bionet_ref::builtin::{lif, poisson, exp_cond, exp_cond_stdp}()`
(refengine plan section 5.2). "==" means must be equal; "excluded" means not compared.

Common to all five: `version "0.1.0"`, `name` = file stem, `solver ExactLinear`, every param
`live: true` with `Some(min)`/`Some(max)`, `unit_label` = the unit as written (`ms`, `pF`, `mV`, `pA`,
`1/ms`, `nS`). Param `doc` and the whole `didactic` are the library's own (excluded from fixture
comparison; complete per the dsl completeness rule).

| Field | lif | poisson | exp_cond | exp_cond_stdp |
|---|---|---|---|---|
| kind / rung / max_dt_ms | Neuron / 4 / 0.5 == | Input / 1 / 1.0 == | Synapse / 3 / 0.5 == | Synapse / 4 / 0.5 == |
| differentiable | None == | None == | None == | None == |
| params (order, name, dim, unit_label, default, min, max, live) | tau_m, c_m, v_rest, v_reset, v_th, t_ref, i_e == | rate == | tau_syn, e_rev == | tau_syn, e_rev, tau_plus, tau_minus, a_plus, a_minus, w_min, w_max == |
| states | `v` (VOLTAGE, "mV", init `Var("v_rest")`) == | none == | `g` == fixture `g`; plus `w` (CONDUCTANCE, "nS", `Num(0.0)`), not in the old fixture; the aligned fixture has it (D3) | `g`, `w`, `x_pre`, `y_post`: names, dims, inits ==; unit_label of `x_pre`, `y_post` is `"1"` (fixture `""`, excluded) |
| ports | `In i_syn Current`, `Out spikes Spikes` == | `Out spikes Spikes` == | `In pre Spikes`, `In v_post Voltage`, `Out i_syn Current` == | as exp_cond; the old fixture additionally has `In post Spikes`, the aligned one does not (D4) |
| odes | `v`: `(v_rest - v)/tau_m + (i_syn + i_e)/c_m` == | none == | `g`: `Bin(Div, Neg(Var g), Var tau_syn)` == | `g`, `x_pre`: `Bin(Div, Neg(Var x_pre), Var tau_plus)`, `y_post`: `Bin(Div, Neg(Var y_post), Var tau_minus)` == |
| events | `When(Ge(v, v_th))` -> `[Assign v = v_reset, Emit spikes, Refractory t_ref]` == | none == | `OnPre` -> `[AddTo g += w]` == | `OnPre` -> `[AddTo g += w, Assign w = clamp(w - a_minus*y_post, w_min, w_max), AddTo x_pre += 1]`; `OnPost` -> `[Assign w = clamp(w + a_plus*x_pre, w_min, w_max), AddTo y_post += 1]` == |
| dsl warnings (exact, in this order) | none | W0701 `rate` | W0701 `e_rev`, W0702 `pre`, W0702 `v_post`, W0703 `i_syn` | same as exp_cond |

Parameter values (refengine section 3.5 and the section 5.2 dim/range table):

| Component | Param | Dim | Unit | Default | Min | Max |
|---|---|---|---|---|---|---|
| lif | tau_m | TIME | ms | 20 | 1 | 200 |
| | c_m | CAPACITANCE | pF | 250 | 1 | 10000 |
| | v_rest | VOLTAGE | mV | -65 | -100 | 0 |
| | v_reset | VOLTAGE | mV | -70 | -100 | 0 |
| | v_th | VOLTAGE | mV | -50 | -100 | 20 |
| | t_ref | TIME | ms | 2 | 0 | 50 |
| | i_e | CURRENT | pA | 0 | -5000 | 5000 |
| poisson | rate | RATE | 1/ms | 0.01 | 0 | 1 |
| exp_cond | tau_syn | TIME | ms | 5 | 0.1 | 100 |
| | e_rev | VOLTAGE | mV | 0 | -100 | 50 |
| exp_cond_stdp | tau_syn, e_rev | as exp_cond | | | | |
| | tau_plus, tau_minus | TIME | ms | 20 | 1 | 200 |
| | a_plus | CONDUCTANCE | nS | 0.01 | 0 | 1 |
| | a_minus | CONDUCTANCE | nS | 0.012 | 0 | 1 |
| | w_min | CONDUCTANCE | nS | 0 | 0 | 100 |
| | w_max | CONDUCTANCE | nS | 5 | 0 | 100 |

`surrogate_lif` (not a builtin; no fixture): kind Neuron, rung 5, `differentiable Surrogate`,
max_dt 0.5, params `tau_m, c_m, v_rest, v_reset, v_th, i_e` identical to lif's (name, dim, unit,
default, min, max, live), then `sg_width` (VOLTAGE, "mV", 1, 0.01, 20, live); state `v` as lif; ports
and odes identical to lif; one event `When(Ge(v, v_th))` -> `[Assign v = v_reset, Emit spikes]` (no
Refractory); warnings: W0701 `sg_width`. It satisfies the codegen and julia-engine restrictions for a
generated population (no non-Spikes out-port, so nothing can trigger `OutPortWithoutState`; no spike
in-port, no on_pre/on_post, kind Neuron).

Out-port binding (dsl plan: a non-Spikes out-port binds to a state of the same name and dimension and
then gets no W0703). No library file has such a bound pair: lif, poisson and surrogate_lif have only
the Spikes out-port `spikes`; exp_cond and exp_cond_stdp have `out i_syn : Current` and no state named
`i_syn`, so W0703 `i_syn` stays expected for both (builtins only; never sent to codegen).

exact_linear admissibility (codegen section 5.3, adopted by the dsl plan: each ODE affine in its own
state, with coefficients `a` and `b` free of every state and of `t`; params and in-ports allowed). All
five files declare `solver exact_linear` and all pass, so no solver changes:
- lif and surrogate_lif, `v`: a = -1/tau_m, b = v_rest/tau_m + (i_syn + i_e)/c_m (params and the
  in-port `i_syn` only).
- exp_cond, `g`: a = -1/tau_syn, b = 0. exp_cond_stdp: `g` as exp_cond; `x_pre`: a = -1/tau_plus;
  `y_post`: a = -1/tau_minus; b = 0 for all three.
- poisson: no ODEs (trivially admissible).

---

## 4. Lesson file format (schema 1)

A lesson is one UTF-8 JSON file, `lessons/<NN>_<name>/lesson.json`. All values are in internal units
(ms, mV, pA, nS, pF, 1/ms); `Answer::Numeric.unit` and `Metric::unit()` are display labels only.
Every struct rejects unknown fields. Enums are internally tagged. Optional fields may be omitted.

### 4.1 Top level (`Lesson`)
| Field | Type | Meaning |
|---|---|---|
| `schema` | u32 | must be 1 (`LESSON_SCHEMA_VERSION`) |
| `id` | string | e.g. `"bionet.lesson.01_lif"` |
| `title`, `version`, `summary` | string | non-empty |
| `misconception` | object | `{statement, why_plausible, correct_view, how_attacked}`, all non-empty strings |
| `learning_goals` | [string] | non-empty, no empty entries |
| `components` | [string] | component ids the runner must load (`ComponentIr.id`), non-empty, unique |
| `references` | [string] | real primary sources, non-empty; unverified details marked `(verify)` |
| `network` | `bionet_proto::NetworkSpec` | base network: `{dt_ms, seed, pops: [{id, size, component, params: [[name, value], ...]}], projs: [...]}` |
| `record` | object | `{duration_ms, probes: [{pop, state, neurons: [u32]}]}`; default run length and the probes recorded in every run |
| `steps` | [Step] | in order |

### 4.2 `Step`
| Field | Type | Default | Meaning |
|---|---|---|---|
| `id`, `title` | string | | unique, non-empty |
| `controls` | `{visible: [{pop, name}], changeable: [{pop, name, min, max, step}]}` | both empty | what the learner sees / may change; changeable must be visible |
| `setup` | [`{pop, name, value}`] | `[]` | applied on entering the step; NOT cumulative across steps |
| `run_ms` | number or null | `record.duration_ms` | run length of this step |
| `body` | StepBody | | see 4.3 |

The network for a run of a step = base `network`, then `setup`, then the learner's changes (a
parameter already present in a `PopSpec` is replaced in place, otherwise appended). The number of
engine steps is `round(run_ms / dt_ms)`.

### 4.3 `StepBody` (tag `"type"`)
| `type` | Fields | Graded how |
|---|---|---|
| `narrative` | `text` | ungraded |
| `prediction` | `prompt`, `answer` (Answer), `observe` ([MetricQuery], default `[]`), `explanation` | answer correct -> Passed, wrong -> Failed, absent -> Missing; never blocks |
| `manipulation` | `instruction`, `expect_params` ([`{pop, name, value, tol}`], non-empty), `conditions` ([Condition], default `[]`), `explanation` | blocks: integrity + expected params + conditions |
| `challenge` | `goal`, `conditions` (non-empty), `hints` ([string], default `[]`), `explanation` | blocks: integrity + conditions |
| `checkpoint` | `conditions` (non-empty), `on_fail`, `explanation` | blocks: integrity + conditions; no changeable params allowed |
| `reflection` | `prompt`, `model_answer` | ungraded (empty answer -> Missing, non-blocking) |

`Answer` (tag `"kind"`): `{"kind":"numeric","value":f64,"tol":f64,"unit":"mV"}` (correct iff
|given - value| <= tol) or `{"kind":"choice","options":[...],"correct":usize}` (0-based).

`MetricQuery`: `{"metric": M, "pop": "cell_a", "neurons": [u32] (optional, default all), "window":
{"t_start_ms": a, "t_end_ms": b}, "state": "v" (optional; v_max only, default "v")}` with
M in `"mean_rate" | "spike_count" | "isi_cv" | "first_spike_time" | "v_max"`.

`Condition`: `{"query": MetricQuery, "test": T}` with T (tag `"op"`) one of
`{"op":"approx","value":x,"tol":t}`, `{"op":"lt","value":x}`, `{"op":"le",...}`, `{"op":"gt",...}`,
`{"op":"ge",...}`, `{"op":"between","lo":a,"hi":b}` (inclusive), `{"op":"undefined"}`.

### 4.4 Results the runner hands to the checker
- `SimResults { duration_ms, params: [{pop,name,value}], spikes: {pop: [(neuron, t_ms)]}, probes:
  [{pop, state, neuron, samples: [(t_ms, f32)]}] }`, one per run step (and per prediction with a
  non-empty `observe`). `params` must hold at least every `setup` entry and every changeable
  parameter (use `Lesson::flatten_params` on the network that was built).
- `SimResults::from_frames(events, probes, params, duration_ms)` builds it from engine frames. Frame
  convention (host plan, julia-engine D6/D9, refengine 3.4): `Frame{step:k}` carries the spikes of BNSS
  step `n = k-1`, `t_ms = k*dt`; `spikes` lists `(pop id, neuron indices)` and may omit silent pops;
  `probes` lists `("<pop>.<state>", values)` with one f32 per neuron in `Command::Probe.neurons` order,
  sampled at the end of the step (after reset).
- `LearnerAnswer` (tag `kind`, content `value`): `{"kind":"numeric","value":-57.2}`,
  `{"kind":"choice","value":1}`, `{"kind":"text","value":"..."}`.
- `LessonResults { runs: {step_id: SimResults}, answers: {step_id: LearnerAnswer} }`.

---

## 5. Crate API (exact public signatures)

```rust
// lib.rs
pub mod check; pub mod format; pub mod metrics; pub mod results; pub mod validate;
pub use check::{check, grade_answer, ConditionReport, Outcome, Report, StepReport, SETUP_TOL};
pub use format::*;
pub use metrics::{evaluate, MetricError};
pub use results::{LearnerAnswer, LessonResults, ProbeTrace, ResultsError, SimResults};
pub use validate::{validate, validate_with_components, LessonError};

// format.rs
pub const LESSON_SCHEMA_VERSION: u32 = 1;
pub struct Lesson { pub schema: u32, pub id: String, pub title: String, pub version: String,
    pub summary: String, pub misconception: Misconception, pub learning_goals: Vec<String>,
    pub components: Vec<String>, pub references: Vec<String>, pub network: NetworkSpec,
    pub record: RecordSpec, pub steps: Vec<Step> }
pub struct Misconception { pub statement: String, pub why_plausible: String, pub correct_view: String, pub how_attacked: String }
pub struct RecordSpec { pub duration_ms: f64, pub probes: Vec<ProbeSpec> }
pub struct ProbeSpec { pub pop: String, pub state: String, pub neurons: Vec<u32> }
pub struct ParamRef { pub pop: String, pub name: String }
pub struct ParamControl { pub pop: String, pub name: String, pub min: f64, pub max: f64, pub step: f64 }
pub struct ParamSet { pub pop: String, pub name: String, pub value: f64 }
pub struct ParamExpect { pub pop: String, pub name: String, pub value: f64, pub tol: f64 }
pub struct Controls { pub visible: Vec<ParamRef>, pub changeable: Vec<ParamControl> }
pub struct Step { pub id: String, pub title: String, pub controls: Controls, pub setup: Vec<ParamSet>, pub run_ms: Option<f64>, pub body: StepBody }
pub enum StepBody { Narrative { text }, Prediction { prompt, answer, observe, explanation },
    Manipulation { instruction, expect_params, conditions, explanation },
    Challenge { goal, conditions, hints, explanation }, Checkpoint { conditions, on_fail, explanation },
    Reflection { prompt, model_answer } }
impl StepBody { pub fn kind(&self) -> &'static str; pub fn needs_run(&self) -> bool }
pub enum Answer { Numeric { value: f64, tol: f64, unit: String }, Choice { options: Vec<String>, correct: usize } }
pub enum Metric { MeanRate, SpikeCount, IsiCv, FirstSpikeTime, VMax }
impl Metric { pub fn name(self) -> &'static str; pub fn unit(self) -> &'static str }
pub struct Window { pub t_start_ms: f64, pub t_end_ms: f64 }
impl Window { pub fn contains(&self, t: f64) -> bool; pub fn duration_ms(&self) -> f64 }
pub struct MetricQuery { pub metric: Metric, pub pop: String, pub neurons: Option<Vec<u32>>, pub window: Window, pub state: Option<String> }
impl MetricQuery { pub fn describe(&self) -> String }
pub enum Test { Approx { value: f64, tol: f64 }, Lt { value: f64 }, Le { value: f64 }, Gt { value: f64 }, Ge { value: f64 }, Between { lo: f64, hi: f64 }, Undefined }
impl Test { pub fn eval(&self, x: Option<f64>) -> bool; pub fn describe(&self) -> String }
pub struct Condition { pub query: MetricQuery, pub test: Test }
pub enum LessonLoadError { Json(serde_json::Error), Invalid(Vec<LessonError>) }   // Display + Error
impl Lesson {
    pub fn from_json(text: &str) -> Result<Lesson, LessonLoadError>;   // parse + validate()
    pub fn step(&self, id: &str) -> Option<&Step>;
    pub fn run_ms(&self, step: &Step) -> f64;
    pub fn run_steps(&self, step: &Step) -> u64;                       // round(run_ms / dt_ms)
    pub fn probe_commands(&self) -> Vec<bionet_proto::Command>;         // Command::Probe per record.probes entry
    pub fn network_for_step(&self, step: &Step, overrides: &[ParamSet]) -> NetworkSpec;
    pub fn flatten_params(net: &NetworkSpec) -> Vec<ParamSet>;
}

// results.rs
pub struct ProbeTrace { pub pop: String, pub state: String, pub neuron: u32, pub samples: Vec<(f64, f32)> }
pub struct SimResults { pub duration_ms: f64, pub params: Vec<ParamSet>, pub spikes: BTreeMap<String, Vec<(u32, f64)>>, pub probes: Vec<ProbeTrace> }
impl SimResults {
    pub fn param(&self, pop: &str, name: &str) -> Option<f64>;
    pub fn from_frames(events: &[Event], probes: &[ProbeSpec], params: Vec<ParamSet>, duration_ms: f64) -> Result<SimResults, ResultsError>;
}
pub enum ResultsError { UnknownProbeKey(String), ProbeLength { key: String, expected: usize, got: usize } }
pub enum LearnerAnswer { Numeric(f64), Choice(usize), Text(String) }
pub struct LessonResults { pub runs: BTreeMap<String, SimResults>, pub answers: BTreeMap<String, LearnerAnswer> }

// metrics.rs
pub enum MetricError { BadWindow, NeuronOutOfRange { pop: String, neuron: u32, size: u32 }, NoProbe { pop: String, state: String } }
pub fn evaluate(q: &MetricQuery, r: &SimResults, pop_size: u32) -> Result<Option<f64>, MetricError>;

// validate.rs
pub struct LessonError { pub code: &'static str, pub at: String, pub message: String }   // Display "[code] at: message"
pub fn validate(lesson: &Lesson) -> Vec<LessonError>;
pub fn validate_with_components(lesson: &Lesson, comps: &[ComponentIr]) -> Vec<LessonError>;

// check.rs
pub enum Outcome { Passed, Failed, Missing, Ungraded }
pub struct ConditionReport { pub description: String, pub measured: Option<f64>, pub passed: bool, pub error: Option<String> }
pub struct StepReport { pub step_id: String, pub kind: String, pub outcome: Outcome, pub conditions: Vec<ConditionReport>, pub observed: Vec<ConditionReport> }
pub struct Report { pub lesson_id: String, pub steps: Vec<StepReport>, pub passed: bool }
pub const SETUP_TOL: f64 = 1e-9;
pub fn grade_answer(answer: &Answer, given: &LearnerAnswer) -> bool;
pub fn check(lesson: &Lesson, results: &LessonResults) -> Report;
```

Runner flow (for the host/app lanes): `Lesson::from_json`, then `validate_with_components` with the
IRs compiled from `components/*.bn`; per step: `network_for_step` -> `LoadComponent` each id in
`components`, `Build`, the `probe_commands()`, `Step { steps: run_steps(step) }`, collect frames ->
`SimResults::from_frames`; store answers; finally `check`.

---

## 6. Checker rules, diagnostics, metrics, grading

### 6.1 Validation rules (`validate`, `validate_with_components`)
`at` is `lesson`, `network`, `record`, or `step <id>` (`step #<index>` if the id is empty). Messages
are produced exactly by the code in section 7.6; tests match only the code.

| Code | at | Rule (violation reported) |
|---|---|---|
| L001 | lesson | `schema != 1` |
| L002 | lesson | empty (after trim) `id`, `title`, `version`, `summary` or any `misconception.*` field (one error per field) |
| L003 | lesson | `learning_goals` empty or containing an empty entry |
| L004 | lesson | `references` empty or containing an empty entry |
| L005 | lesson | no prediction step |
| L006 | lesson | no checkpoint step |
| L007 | lesson | no reflection step |
| L008 | lesson | `components` empty |
| L009 | lesson | duplicate id in `components` |
| L101 | network | `dt_ms` not finite or `<= 0` |
| L102 | network | duplicate population id |
| L103 | network | population size 0 |
| L104 | network | population component not in `components` |
| L105 | network | projection pre/post names an unknown population |
| L106 | network | projection synapse not in `components` |
| L107 | network | duplicate projection id |
| L108 | network | a population or projection sets the same parameter twice (engines reject it) |
| L109 | network | a parameter value is not finite |
| L110 | network | projection weight not finite or `< 0` (inhibition comes from `e_rev`) |
| L111 | network | projection `delay_ms` not finite or `<= 0` |
| L201 | record | `duration_ms` not finite or `<= 0` |
| L202 | record | probe on an unknown population |
| L203 | record | probe with an empty neuron list |
| L204 | record | probe neuron index `>=` population size |
| L205 | record | the same (pop, state) probed twice (engines keep one probe per pop and state) |
| L301 | step | empty step id |
| L302 | step | duplicate step id |
| L303 | step | empty `title` or empty text field of the body (`text`, `prompt`, `explanation`, `instruction`, `goal`, `on_fail`, `model_answer`, `answer.unit`) |
| L304 | step | `run_ms` present and not `> 0` |
| L305 | step | visible param on an unknown population |
| L306 | step | changeable param on an unknown population |
| L307 | step | changeable `min`/`max` not finite or `min > max` |
| L308 | step | changeable `step` not `> 0` |
| L309 | step | changeable param not listed in `visible` |
| L310 | step | setup on an unknown population |
| L311 | step | setup sets the same (pop, name) twice |
| L312 | step | metric query on an unknown population |
| L313 | step | metric query with an explicit empty neuron list |
| L314 | step | metric query neuron index out of range |
| L315 | step | window not `0 <= start < end <= run length (+1e-9)` |
| L316 | step | `v_max` query without a probe on (pop, state) |
| L317 | step | `v_max` query naming a neuron that is not probed |
| L318 | step | malformed test (non-finite value, negative tol, `lo > hi`) |
| L319 | step | numeric answer with non-finite value or tol `< 0` |
| L320 | step | choice answer with fewer than 2 options |
| L321 | step | choice answer index out of range |
| L322 | step | prediction not followed (later in the list) by a step that runs the simulation |
| L323 | step | manipulation without `expect_params` |
| L324 | step | expected param with tol `< 0` |
| L325 | step | expected param not changeable in this step |
| L326 | step | expected value outside its control range |
| L327 | step | challenge without conditions |
| L328 | step | challenge without changeable params |
| L329 | step | checkpoint without conditions |
| L330 | step | checkpoint with changeable params |
| L331 | step | setup value not finite |
| L401 | network | a population's or projection's component is not among the provided IRs |
| L402 | network/record/step | a named parameter does not exist in the component (network params, setup, visible, changeable) |
| L403 | network/step | a value (network param, setup value, control min or max) lies outside the declared `[min, max]` (+-1e-9) |
| L404 | step | a changeable parameter is not `live` |
| L405 | record | probed state does not exist in the component |
| L406 | network | a population's component kind is not Neuron or Input |
| L407 | network | a projection's component kind is not Synapse |

`Lesson::from_json` = serde parse (`LessonLoadError::Json` on failure, including unknown fields and
unknown tags) followed by `validate` (`LessonLoadError::Invalid(errors)` if any). `validate_with_components`
is separate because it needs the compiled IRs.

### 6.2 Metrics (`evaluate`), all over the half-open window `[t_start, t_end)` in absolute ms
- `spike_count`: number of spikes of the selected neurons.
- `mean_rate`: `spike_count / (n_selected * window_ms / 1000)` in Hz.
- `first_spike_time`: earliest spike time of any selected neuron (absolute ms); undefined if none.
- `isi_cv`: for each selected neuron with at least 3 spikes, population std / mean of its ISIs (std
  divides by n); averaged over those neurons; undefined if there are none.
- `v_max`: maximum sample of the probed state (default `v`) over the selected probed neurons;
  `MetricError::NoProbe` if nothing is probed for that pop/state; undefined if no sample is in the window.
- Selection: `neurons: None` = every neuron `0..pop_size` (for `v_max`: every probed neuron).
  Errors: `BadWindow` (`!(end > start)`), `NeuronOutOfRange`.
- A test on an undefined metric fails, except `undefined`, which passes only then.

### 6.3 Grading (`check`)
- Integrity (manipulation, challenge, checkpoint): every `setup` value that is not changeable in the
  step must equal the recorded value within `SETUP_TOL = 1e-9`; every changeable value must lie in
  `[min - 1e-9, max + 1e-9]`. A parameter missing from `SimResults.params` fails with error
  "parameter not recorded in results".
- Manipulation: integrity, then each `expect_params` entry (`|recorded - value| <= tol`), then the
  conditions. Challenge and checkpoint: integrity, then the conditions. Outcome Passed iff all pass;
  Missing if no run was recorded.
- Prediction: Passed / Failed by `grade_answer`, Missing without an answer. If a run exists, each
  `observe` query is reported in `observed` (informational).
- Reflection: Ungraded with a non-empty text answer, otherwise Missing. Narrative: Ungraded.
- `Report.passed` = every manipulation, challenge and checkpoint step is Passed.

---

## 7. Crate source files (write exactly)

### 7.1 `crates/bionet-lesson/Cargo.toml` (Phase A form)

````toml
[package]
name = "bionet-lesson"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "BioNet lesson file format (JSON) and checker"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }
````

Phase B (section 11, step 8 (B2); dev-dependencies approved by the coordinator, NEEDS L11) appends
exactly these lines at the end of the file:

````toml

[dev-dependencies]
bionet-dsl = { path = "../bionet-dsl" }
bionet-ref = { path = "../bionet-ref" }
````

### 7.2 `crates/bionet-lesson/src/lib.rs`

````rust
//! BioNet lessons: JSON file format, structural validation, and a checker that grades recorded
//! simulation results and learner answers against a lesson.
//!
//! Flow for a lesson runner (host/app lane):
//! 1. `Lesson::from_json` (parse + structural validation), then `validate_with_components` with the
//!    `ComponentIr`s compiled from `components/*.bn`.
//! 2. For each step: `lesson.network_for_step(step, &learner_overrides)` -> `NetworkSpec`; load the
//!    components, `Build`, send `lesson.probe_commands()`, run `lesson.run_steps(step)` steps and
//!    collect the frames.
//! 3. `SimResults::from_frames(...)` per run; store the answers of prediction and reflection steps.
//! 4. `check(&lesson, &LessonResults)` -> `Report`.
//!
//! Specification: docs/plans/library.md sections 4 to 6.

#![forbid(unsafe_code)]
// Validation writes `!(x > 0.0)` on purpose: unlike `x <= 0.0` it also rejects NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod check;
pub mod format;
pub mod metrics;
pub mod results;
pub mod validate;

pub use check::{check, grade_answer, ConditionReport, Outcome, Report, StepReport, SETUP_TOL};
pub use format::*;
pub use metrics::{evaluate, MetricError};
pub use results::{LearnerAnswer, LessonResults, ProbeTrace, ResultsError, SimResults};
pub use validate::{validate, validate_with_components, LessonError};
````

### 7.3 `crates/bionet-lesson/src/format.rs`

````rust
//! Lesson file format. JSON, serde. Unknown fields are rejected so typos fail loudly.
use bionet_proto::{Command, NetworkSpec};
use serde::{Deserialize, Serialize};

/// Bump on any breaking change to the types in this module.
pub const LESSON_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    pub schema: u32,
    pub id: String,
    pub title: String,
    pub version: String,
    pub summary: String,
    /// The misconception this lesson exists to attack (teaching principle: every lesson names one).
    pub misconception: Misconception,
    pub learning_goals: Vec<String>,
    /// Component ids (ComponentIr.id) the lesson needs loaded.
    pub components: Vec<String>,
    /// Real primary sources. Unverified details are marked "(verify)".
    pub references: Vec<String>,
    /// Base network. Every run starts from this, then applies the step's `setup`, then learner changes.
    pub network: NetworkSpec,
    pub record: RecordSpec,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Misconception {
    /// The wrong belief, phrased the way a learner would hold it.
    pub statement: String,
    /// Why a reasonable person believes it.
    pub why_plausible: String,
    /// What is actually true, with the model's honesty caveats.
    pub correct_view: String,
    /// Which steps produce the evidence that contradicts it (step ids in prose).
    pub how_attacked: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordSpec {
    /// Default run length for every run step, in ms.
    pub duration_ms: f64,
    /// State probes the runner must record for every run (sent as `Command::Probe`).
    pub probes: Vec<ProbeSpec>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbeSpec {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
}

/// A parameter of a population, by population id and parameter name (ParamDecl.name).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamRef {
    pub pop: String,
    pub name: String,
}

/// A parameter the learner may change in this step, with the allowed range (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamControl {
    pub pop: String,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// A parameter value (internal units).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamSet {
    pub pop: String,
    pub name: String,
    pub value: f64,
}

/// A parameter value the learner is guided to set, with tolerance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamExpect {
    pub pop: String,
    pub name: String,
    pub value: f64,
    pub tol: f64,
}

/// What the learner sees and may change during a step. Params not listed are hidden and frozen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Controls {
    #[serde(default)]
    pub visible: Vec<ParamRef>,
    /// Must be a subset of `visible`.
    #[serde(default)]
    pub changeable: Vec<ParamControl>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub controls: Controls,
    /// Parameter values applied on entering the step (not cumulative across steps).
    #[serde(default)]
    pub setup: Vec<ParamSet>,
    /// Run length for this step; `None` = `record.duration_ms`.
    #[serde(default)]
    pub run_ms: Option<f64>,
    pub body: StepBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum StepBody {
    /// Explanation text. Plain text; blank line = paragraph break.
    Narrative { text: String },
    /// Predict before observing. `observe` lists metrics the UI shows after the run; `explanation`
    /// is shown after the learner has seen the observation. Never blocks lesson completion.
    Prediction {
        prompt: String,
        answer: Answer,
        #[serde(default)]
        observe: Vec<MetricQuery>,
        explanation: String,
    },
    /// Guided manipulation: the learner sets the given parameters, runs, and the conditions must hold.
    Manipulation {
        instruction: String,
        expect_params: Vec<ParamExpect>,
        #[serde(default)]
        conditions: Vec<Condition>,
        explanation: String,
    },
    /// Open challenge with a measurable goal; the learner chooses parameter values.
    Challenge {
        goal: String,
        conditions: Vec<Condition>,
        #[serde(default)]
        hints: Vec<String>,
        explanation: String,
    },
    /// Fixed-parameter run whose recorded results must satisfy every condition.
    Checkpoint {
        conditions: Vec<Condition>,
        on_fail: String,
        explanation: String,
    },
    /// Free-text reflection; ungraded, model answer shown after submission.
    Reflection { prompt: String, model_answer: String },
}

impl StepBody {
    pub fn kind(&self) -> &'static str {
        match self {
            StepBody::Narrative { .. } => "narrative",
            StepBody::Prediction { .. } => "prediction",
            StepBody::Manipulation { .. } => "manipulation",
            StepBody::Challenge { .. } => "challenge",
            StepBody::Checkpoint { .. } => "checkpoint",
            StepBody::Reflection { .. } => "reflection",
        }
    }
    /// True for steps whose grading needs a simulation run.
    pub fn needs_run(&self) -> bool {
        matches!(self, StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Answer {
    /// Correct if |given - value| <= tol. `unit` is the display unit of `value` (e.g. "mV", "pA").
    Numeric { value: f64, tol: f64, unit: String },
    /// Correct if given index == correct (0-based).
    Choice { options: Vec<String>, correct: usize },
}

/// The minimal metrics vocabulary. Units: mean_rate Hz, spike_count spikes, isi_cv dimensionless,
/// first_spike_time ms (absolute simulation time), v_max mV (or the probed state's unit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Metric {
    MeanRate,
    SpikeCount,
    IsiCv,
    FirstSpikeTime,
    VMax,
}

impl Metric {
    pub fn name(self) -> &'static str {
        match self {
            Metric::MeanRate => "mean_rate",
            Metric::SpikeCount => "spike_count",
            Metric::IsiCv => "isi_cv",
            Metric::FirstSpikeTime => "first_spike_time",
            Metric::VMax => "v_max",
        }
    }
    pub fn unit(self) -> &'static str {
        match self {
            Metric::MeanRate => "Hz",
            Metric::SpikeCount => "spikes",
            Metric::IsiCv => "",
            Metric::FirstSpikeTime => "ms",
            Metric::VMax => "mV",
        }
    }
}

/// Half-open time window [t_start_ms, t_end_ms) in absolute simulation time.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub t_start_ms: f64,
    pub t_end_ms: f64,
}

impl Window {
    pub fn contains(&self, t: f64) -> bool {
        t >= self.t_start_ms && t < self.t_end_ms
    }
    pub fn duration_ms(&self) -> f64 {
        self.t_end_ms - self.t_start_ms
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricQuery {
    pub metric: Metric,
    pub pop: String,
    /// `None` = every neuron of the population (v_max: every probed neuron of the population).
    #[serde(default)]
    pub neurons: Option<Vec<u32>>,
    pub window: Window,
    /// Probed state for v_max; `None` = "v". Ignored by spike metrics.
    #[serde(default)]
    pub state: Option<String>,
}

impl MetricQuery {
    pub fn describe(&self) -> String {
        let who = match &self.neurons {
            None => self.pop.clone(),
            Some(n) => format!("{}{:?}", self.pop, n),
        };
        format!("{} of {} in [{}, {}) ms", self.metric.name(), who, self.window.t_start_ms, self.window.t_end_ms)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Test {
    Approx { value: f64, tol: f64 },
    Lt { value: f64 },
    Le { value: f64 },
    Gt { value: f64 },
    Ge { value: f64 },
    /// lo <= x <= hi
    Between { lo: f64, hi: f64 },
    /// Passes only if the metric is undefined (e.g. first_spike_time when no spike occurred).
    Undefined,
}

impl Test {
    /// Every test except `Undefined` fails on an undefined metric.
    pub fn eval(&self, x: Option<f64>) -> bool {
        match (self, x) {
            (Test::Undefined, x) => x.is_none(),
            (_, None) => false,
            (Test::Approx { value, tol }, Some(x)) => (x - value).abs() <= *tol,
            (Test::Lt { value }, Some(x)) => x < *value,
            (Test::Le { value }, Some(x)) => x <= *value,
            (Test::Gt { value }, Some(x)) => x > *value,
            (Test::Ge { value }, Some(x)) => x >= *value,
            (Test::Between { lo, hi }, Some(x)) => x >= *lo && x <= *hi,
        }
    }
    pub fn describe(&self) -> String {
        match self {
            Test::Approx { value, tol } => format!("= {value} +/- {tol}"),
            Test::Lt { value } => format!("< {value}"),
            Test::Le { value } => format!("<= {value}"),
            Test::Gt { value } => format!("> {value}"),
            Test::Ge { value } => format!(">= {value}"),
            Test::Between { lo, hi } => format!("in [{lo}, {hi}]"),
            Test::Undefined => "undefined".to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub query: MetricQuery,
    pub test: Test,
}

/// Errors from `Lesson::from_json`.
#[derive(Debug)]
pub enum LessonLoadError {
    Json(serde_json::Error),
    Invalid(Vec<crate::validate::LessonError>),
}

impl std::fmt::Display for LessonLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LessonLoadError::Json(e) => write!(f, "lesson JSON: {e}"),
            LessonLoadError::Invalid(errs) => {
                writeln!(f, "lesson invalid ({} errors):", errs.len())?;
                for e in errs {
                    writeln!(f, "  {e}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for LessonLoadError {}

impl Lesson {
    /// Parse and validate (structural rules only; see `validate_with_components` for IR checks).
    pub fn from_json(text: &str) -> Result<Lesson, LessonLoadError> {
        let lesson: Lesson = serde_json::from_str(text).map_err(LessonLoadError::Json)?;
        let errs = crate::validate::validate(&lesson);
        if errs.is_empty() {
            Ok(lesson)
        } else {
            Err(LessonLoadError::Invalid(errs))
        }
    }

    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|s| s.id == id)
    }

    /// Run length of a step in ms.
    pub fn run_ms(&self, step: &Step) -> f64 {
        step.run_ms.unwrap_or(self.record.duration_ms)
    }

    /// Number of engine steps for a run of `step`: round(run_ms / dt_ms); 0 if that is not a
    /// positive finite number.
    pub fn run_steps(&self, step: &Step) -> u64 {
        let n = (self.run_ms(step) / self.network.dt_ms).round();
        if n.is_finite() && n > 0.0 {
            n as u64
        } else {
            0
        }
    }

    /// The `Command::Probe` messages a runner sends after `Build`, in `record.probes` order.
    pub fn probe_commands(&self) -> Vec<Command> {
        self.record
            .probes
            .iter()
            .map(|p| Command::Probe { pop: p.pop.clone(), state: p.state.clone(), neurons: p.neurons.clone() })
            .collect()
    }

    /// The network to build for a run of `step`: base network, then `step.setup`, then `overrides`
    /// (the learner's changes; the runner must already have clamped them to the step's controls).
    /// A parameter already present in a PopSpec is replaced in place, otherwise appended.
    pub fn network_for_step(&self, step: &Step, overrides: &[ParamSet]) -> NetworkSpec {
        let mut net = self.network.clone();
        for p in step.setup.iter().chain(overrides.iter()) {
            if let Some(pop) = net.pops.iter_mut().find(|q| q.id == p.pop) {
                match pop.params.iter_mut().find(|(n, _)| *n == p.name) {
                    Some(slot) => slot.1 = p.value,
                    None => pop.params.push((p.name.clone(), p.value)),
                }
            }
        }
        net
    }

    /// Every (pop, name, value) of a network, flattened; what a runner records in `SimResults.params`.
    pub fn flatten_params(net: &NetworkSpec) -> Vec<ParamSet> {
        net.pops
            .iter()
            .flat_map(|p| p.params.iter().map(move |(n, v)| ParamSet { pop: p.id.clone(), name: n.clone(), value: *v }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ops() {
        assert!(Test::Approx { value: -55.0, tol: 0.1 }.eval(Some(-55.05)));
        assert!(!Test::Approx { value: -55.0, tol: 0.1 }.eval(Some(-55.2)));
        assert!(Test::Lt { value: 1.0 }.eval(Some(0.5)));
        assert!(!Test::Lt { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Le { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Gt { value: 1.0 }.eval(Some(1.5)));
        assert!(Test::Ge { value: 1.0 }.eval(Some(1.0)));
        assert!(Test::Between { lo: -51.0, hi: -49.5 }.eval(Some(-50.0)));
        assert!(!Test::Between { lo: -51.0, hi: -49.5 }.eval(Some(-49.4)));
        assert!(Test::Undefined.eval(None));
        assert!(!Test::Undefined.eval(Some(0.0)));
        assert!(!Test::Ge { value: 0.0 }.eval(None));
    }

    #[test]
    fn json_shapes() {
        let t: Test = serde_json::from_str(r#"{"op":"approx","value":-55.0,"tol":0.1}"#).unwrap();
        assert_eq!(t, Test::Approx { value: -55.0, tol: 0.1 });
        let t: Test = serde_json::from_str(r#"{"op":"undefined"}"#).unwrap();
        assert_eq!(t, Test::Undefined);
        let m: Metric = serde_json::from_str(r#""v_max""#).unwrap();
        assert_eq!(m, Metric::VMax);
        let m: Metric = serde_json::from_str(r#""first_spike_time""#).unwrap();
        assert_eq!(m, Metric::FirstSpikeTime);
        let b: StepBody = serde_json::from_str(r#"{"type":"narrative","text":"hi"}"#).unwrap();
        assert_eq!(b, StepBody::Narrative { text: "hi".into() });
        let a: Answer = serde_json::from_str(r#"{"kind":"choice","options":["a","b"],"correct":1}"#).unwrap();
        assert_eq!(a, Answer::Choice { options: vec!["a".into(), "b".into()], correct: 1 });
    }

    #[test]
    fn unknown_fields_rejected() {
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"narrative","text":"hi","txet":"x"}"#).is_err());
        assert!(serde_json::from_str::<Test>(r#"{"op":"approx","value":1.0,"tol":0.1,"extra":2}"#).is_err());
        assert!(serde_json::from_str::<ParamSet>(r#"{"pop":"a","name":"i_e","value":1.0,"unit":"pA"}"#).is_err());
        assert!(serde_json::from_str::<StepBody>(r#"{"type":"lecture","text":"hi"}"#).is_err());
    }

    #[test]
    fn run_plan_helpers() {
        let mut l = crate::validate::tests::mini_lesson();
        assert_eq!(l.run_steps(&l.steps[1]), 1000); // 100 ms at dt 0.1 ms
        l.steps[1].run_ms = Some(2000.0);
        assert_eq!(l.run_steps(&l.steps[1]), 20000);
        let cmds = l.probe_commands();
        assert_eq!(cmds.len(), 1);
        assert!(matches!(&cmds[0], Command::Probe { pop, state, neurons } if pop == "a" && state == "v" && neurons.as_slice() == [0]));
    }
}
````

### 7.4 `crates/bionet-lesson/src/results.rs`

````rust
//! Recorded simulation results and learner answers, the input of `check`.
use crate::format::{ParamSet, ProbeSpec};
use bionet_proto::Event;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One probed state of one neuron: (t_ms, value) samples in recording order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeTrace {
    pub pop: String,
    pub state: String,
    pub neuron: u32,
    pub samples: Vec<(f64, f32)>,
}

/// Results of one run of one step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimResults {
    pub duration_ms: f64,
    /// Effective parameter values used for the run. Must contain at least every `setup` entry and
    /// every changeable parameter of the step (use `Lesson::flatten_params` on the built network).
    pub params: Vec<ParamSet>,
    /// pop id -> (neuron index, spike time ms). Order not required.
    pub spikes: BTreeMap<String, Vec<(u32, f64)>>,
    pub probes: Vec<ProbeTrace>,
}

impl SimResults {
    pub fn param(&self, pop: &str, name: &str) -> Option<f64> {
        self.params.iter().find(|p| p.pop == pop && p.name == name).map(|p| p.value)
    }

    /// Build results from engine frames (non-Frame events are ignored).
    ///
    /// Frame convention (host plan, julia-engine D6/D9, refengine 3.4): one `Event::Frame` per
    /// step; `Frame{step: k}` has `t_ms = k*dt` and lists (pop id, neuron indices) that spiked in
    /// that step (silent pops may be omitted); `probes` lists ("<pop>.<state>", values) with one value
    /// per neuron in the order of `ProbeSpec.neurons`, sampled at the end of the step.
    pub fn from_frames(
        events: &[Event],
        probes: &[ProbeSpec],
        params: Vec<ParamSet>,
        duration_ms: f64,
    ) -> Result<SimResults, ResultsError> {
        let mut out = SimResults { duration_ms, params, ..Default::default() };
        let mut index: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // key -> (first trace idx, n)
        for p in probes {
            let key = format!("{}.{}", p.pop, p.state);
            index.insert(key, (out.probes.len(), p.neurons.len()));
            for &n in &p.neurons {
                out.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron: n, samples: Vec::new() });
            }
        }
        for ev in events {
            if let Event::Frame { t_ms, spikes, probes: frame_probes, .. } = ev {
                for (pop, idx) in spikes {
                    let v = out.spikes.entry(pop.clone()).or_default();
                    v.extend(idx.iter().map(|&i| (i, *t_ms)));
                }
                for (key, values) in frame_probes {
                    let &(first, n) = index.get(key).ok_or_else(|| ResultsError::UnknownProbeKey(key.clone()))?;
                    if values.len() != n {
                        return Err(ResultsError::ProbeLength { key: key.clone(), expected: n, got: values.len() });
                    }
                    for (k, &x) in values.iter().enumerate() {
                        out.probes[first + k].samples.push((*t_ms, x));
                    }
                }
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResultsError {
    UnknownProbeKey(String),
    ProbeLength { key: String, expected: usize, got: usize },
}

impl std::fmt::Display for ResultsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResultsError::UnknownProbeKey(k) => write!(f, "frame has probe '{k}' that the lesson did not request"),
            ResultsError::ProbeLength { key, expected, got } => {
                write!(f, "probe '{key}': expected {expected} values per frame, got {got}")
            }
        }
    }
}

impl std::error::Error for ResultsError {}

/// A learner's response to a prediction (numeric/choice) or reflection (text) step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum LearnerAnswer {
    Numeric(f64),
    Choice(usize),
    Text(String),
}

/// Everything `check` grades: one run per run step, one answer per prediction/reflection step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LessonResults {
    pub runs: BTreeMap<String, SimResults>,
    pub answers: BTreeMap<String, LearnerAnswer>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(step: u64, t: f64, spikes: Vec<(&str, Vec<u32>)>, probes: Vec<(&str, Vec<f32>)>) -> Event {
        Event::Frame {
            step,
            t_ms: t,
            spikes: spikes.into_iter().map(|(p, v)| (p.to_string(), v)).collect(),
            probes: probes.into_iter().map(|(p, v)| (p.to_string(), v)).collect(),
        }
    }

    #[test]
    fn frames_to_results() {
        let probes = vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0, 2] }];
        let events = vec![
            Event::Ready { protocol: 1, engine: "x".into(), engine_version: "0".into() },
            frame(1, 0.1, vec![("a", vec![2])], vec![("a.v", vec![-65.0, -50.0])]),
            frame(2, 0.2, vec![("a", vec![0, 2])], vec![("a.v", vec![-64.0, -65.0])]),
        ];
        let r = SimResults::from_frames(&events, &probes, vec![], 0.2).unwrap();
        assert_eq!(r.spikes["a"], vec![(2, 0.1), (0, 0.2), (2, 0.2)]);
        assert_eq!(r.probes.len(), 2);
        assert_eq!(r.probes[0].neuron, 0);
        assert_eq!(r.probes[0].samples, vec![(0.1, -65.0), (0.2, -64.0)]);
        assert_eq!(r.probes[1].neuron, 2);
        assert_eq!(r.probes[1].samples, vec![(0.1, -50.0), (0.2, -65.0)]);
    }

    #[test]
    fn frames_errors() {
        let probes = vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0] }];
        let bad_key = vec![frame(1, 0.1, vec![], vec![("b.v", vec![1.0])])];
        assert_eq!(
            SimResults::from_frames(&bad_key, &probes, vec![], 1.0),
            Err(ResultsError::UnknownProbeKey("b.v".into()))
        );
        let bad_len = vec![frame(1, 0.1, vec![], vec![("a.v", vec![1.0, 2.0])])];
        assert_eq!(
            SimResults::from_frames(&bad_len, &probes, vec![], 1.0),
            Err(ResultsError::ProbeLength { key: "a.v".into(), expected: 1, got: 2 })
        );
    }

    #[test]
    fn answer_json() {
        let a: LearnerAnswer = serde_json::from_str(r#"{"kind":"numeric","value":-55.5}"#).unwrap();
        assert_eq!(a, LearnerAnswer::Numeric(-55.5));
        let a: LearnerAnswer = serde_json::from_str(r#"{"kind":"choice","value":1}"#).unwrap();
        assert_eq!(a, LearnerAnswer::Choice(1));
    }
}
````

### 7.5 `crates/bionet-lesson/src/metrics.rs`

````rust
//! The minimal metrics vocabulary, computed from `SimResults`.
//!
//! Definitions (all over the half-open window [t_start, t_end), absolute ms):
//! - spike_count: total spikes of the selected neurons.
//! - mean_rate: spike_count / (n_selected * window_s), in Hz (window_s = window ms / 1000).
//! - first_spike_time: earliest spike time of any selected neuron (ms, absolute); undefined if none.
//! - isi_cv: per neuron with >= 2 ISIs (>= 3 spikes): population std / mean of its ISIs
//!   (std divides by n, not n-1); averaged over those neurons; undefined if no such neuron.
//! - v_max: maximum sample of the probed state (default "v") over the selected probed neurons;
//!   error if nothing is probed for that pop/state, undefined if no sample falls in the window.
use crate::format::{Metric, MetricQuery};
use crate::results::SimResults;

#[derive(Clone, Debug, PartialEq)]
pub enum MetricError {
    BadWindow,
    NeuronOutOfRange { pop: String, neuron: u32, size: u32 },
    NoProbe { pop: String, state: String },
}

impl std::fmt::Display for MetricError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MetricError::BadWindow => write!(f, "window end must be after window start"),
            MetricError::NeuronOutOfRange { pop, neuron, size } => {
                write!(f, "neuron {neuron} out of range for population {pop} of size {size}")
            }
            MetricError::NoProbe { pop, state } => write!(f, "no probe recorded for {pop}.{state}"),
        }
    }
}

impl std::error::Error for MetricError {}

/// Evaluate one metric. `pop_size` is the population's size from the lesson network.
/// `Ok(None)` = metric undefined for this data (see module docs).
pub fn evaluate(q: &MetricQuery, r: &SimResults, pop_size: u32) -> Result<Option<f64>, MetricError> {
    if !(q.window.t_end_ms > q.window.t_start_ms) {
        return Err(MetricError::BadWindow);
    }
    let selected: Vec<u32> = match &q.neurons {
        Some(list) => {
            if let Some(&bad) = list.iter().find(|&&n| n >= pop_size) {
                return Err(MetricError::NeuronOutOfRange { pop: q.pop.clone(), neuron: bad, size: pop_size });
            }
            list.clone()
        }
        None => (0..pop_size).collect(),
    };
    if q.metric == Metric::VMax {
        let state = q.state.as_deref().unwrap_or("v");
        let mut any_trace = false;
        let mut best: Option<f64> = None;
        for tr in r.probes.iter().filter(|p| p.pop == q.pop && p.state == state) {
            if q.neurons.is_some() && !selected.contains(&tr.neuron) {
                continue;
            }
            any_trace = true;
            for &(t, x) in &tr.samples {
                if q.window.contains(t) {
                    let x = x as f64;
                    best = Some(best.map_or(x, |b: f64| b.max(x)));
                }
            }
        }
        if !any_trace {
            return Err(MetricError::NoProbe { pop: q.pop.clone(), state: state.to_string() });
        }
        return Ok(best);
    }
    let trains = spike_trains(r, &q.pop, &selected, q);
    let total: usize = trains.iter().map(|t| t.len()).sum();
    Ok(match q.metric {
        Metric::SpikeCount => Some(total as f64),
        Metric::MeanRate => {
            if selected.is_empty() {
                None
            } else {
                Some(total as f64 / (selected.len() as f64 * q.window.duration_ms() / 1000.0))
            }
        }
        Metric::FirstSpikeTime => trains.iter().filter_map(|t| t.first().copied()).min_by(|a, b| a.total_cmp(b)),
        Metric::IsiCv => {
            let cvs: Vec<f64> = trains.iter().filter_map(|t| cv_of_train(t)).collect();
            if cvs.is_empty() {
                None
            } else {
                Some(cvs.iter().sum::<f64>() / cvs.len() as f64)
            }
        }
        Metric::VMax => unreachable!(),
    })
}

/// Sorted spike times in the window, one Vec per selected neuron (same order as `selected`).
fn spike_trains(r: &SimResults, pop: &str, selected: &[u32], q: &MetricQuery) -> Vec<Vec<f64>> {
    let mut trains = vec![Vec::new(); selected.len()];
    if let Some(sp) = r.spikes.get(pop) {
        for &(n, t) in sp {
            if !q.window.contains(t) {
                continue;
            }
            if let Some(k) = selected.iter().position(|&s| s == n) {
                trains[k].push(t);
            }
        }
    }
    for t in &mut trains {
        t.sort_by(|a, b| a.total_cmp(b));
    }
    trains
}

/// CV of the inter-spike intervals of a sorted train; None if fewer than 2 ISIs.
fn cv_of_train(t: &[f64]) -> Option<f64> {
    if t.len() < 3 {
        return None;
    }
    let isi: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).collect();
    let n = isi.len() as f64;
    let mean = isi.iter().sum::<f64>() / n;
    if mean <= 0.0 {
        return None;
    }
    let var = isi.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
    Some(var.sqrt() / mean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::Window;
    use crate::results::ProbeTrace;

    fn q(metric: Metric, neurons: Option<Vec<u32>>, a: f64, b: f64) -> MetricQuery {
        MetricQuery { metric, pop: "p".into(), neurons, window: Window { t_start_ms: a, t_end_ms: b }, state: None }
    }

    fn results() -> SimResults {
        let mut r = SimResults::default();
        // neuron 0: 10, 20, 30, 45 ms; neuron 1: 5 ms. Deliberately unsorted.
        r.spikes.insert("p".into(), vec![(0, 20.0), (1, 5.0), (0, 10.0), (0, 45.0), (0, 30.0)]);
        r.probes.push(ProbeTrace {
            pop: "p".into(),
            state: "v".into(),
            neuron: 0,
            samples: vec![(0.0, -65.0), (0.1, -60.0), (0.2, -49.5), (0.3, -65.0)],
        });
        r
    }

    fn approx(x: Option<f64>, want: f64) {
        let x = x.expect("metric undefined");
        assert!((x - want).abs() < 1e-4, "got {x}, want {want}");
    }

    #[test]
    fn single_neuron_metrics() {
        let r = results();
        let one = Some(vec![0]);
        approx(evaluate(&q(Metric::SpikeCount, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 4.0);
        approx(evaluate(&q(Metric::MeanRate, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 80.0);
        approx(evaluate(&q(Metric::FirstSpikeTime, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 10.0);
        // ISIs 10, 10, 15: mean 11.6667, population std 2.3570, cv 0.20203
        approx(evaluate(&q(Metric::IsiCv, one.clone(), 0.0, 50.0), &r, 2).unwrap(), 0.20203);
        // window [15, 50): spikes 20, 30, 45
        approx(evaluate(&q(Metric::SpikeCount, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 3.0);
        approx(evaluate(&q(Metric::MeanRate, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 85.714_285);
        approx(evaluate(&q(Metric::FirstSpikeTime, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 20.0);
        approx(evaluate(&q(Metric::IsiCv, one.clone(), 15.0, 50.0), &r, 2).unwrap(), 0.2);
        // half-open: spike at exactly 45.0 excluded from [0, 45)
        approx(evaluate(&q(Metric::SpikeCount, one, 0.0, 45.0), &r, 2).unwrap(), 3.0);
    }

    #[test]
    fn population_metrics() {
        let r = results();
        approx(evaluate(&q(Metric::SpikeCount, None, 0.0, 50.0), &r, 2).unwrap(), 5.0);
        approx(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &r, 2).unwrap(), 50.0);
        approx(evaluate(&q(Metric::FirstSpikeTime, None, 0.0, 50.0), &r, 2).unwrap(), 5.0);
        // neuron 1 has no ISIs, so the cv is neuron 0's
        approx(evaluate(&q(Metric::IsiCv, None, 0.0, 50.0), &r, 2).unwrap(), 0.20203);
        // a silent third neuron lowers the mean rate: 5 / (3 * 0.05 s)
        approx(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &r, 3).unwrap(), 33.333_333);
    }

    #[test]
    fn undefined_cases() {
        let r = results();
        let two = Some(vec![1]);
        assert_eq!(evaluate(&q(Metric::IsiCv, two.clone(), 0.0, 50.0), &r, 2).unwrap(), None);
        assert_eq!(evaluate(&q(Metric::FirstSpikeTime, two, 6.0, 50.0), &r, 2).unwrap(), None);
        let empty = SimResults::default();
        assert_eq!(evaluate(&q(Metric::SpikeCount, None, 0.0, 50.0), &empty, 2).unwrap(), Some(0.0));
        assert_eq!(evaluate(&q(Metric::MeanRate, None, 0.0, 50.0), &empty, 2).unwrap(), Some(0.0));
    }

    #[test]
    fn v_max() {
        let r = results();
        approx(evaluate(&q(Metric::VMax, None, 0.0, 0.25), &r, 2).unwrap(), -49.5);
        approx(evaluate(&q(Metric::VMax, None, 0.25, 1.0), &r, 2).unwrap(), -65.0);
        assert_eq!(evaluate(&q(Metric::VMax, None, 5.0, 6.0), &r, 2).unwrap(), None);
        assert_eq!(
            evaluate(&q(Metric::VMax, Some(vec![1]), 0.0, 1.0), &r, 2),
            Err(MetricError::NoProbe { pop: "p".into(), state: "v".into() })
        );
        let mut other = q(Metric::VMax, None, 0.0, 1.0);
        other.state = Some("g".into());
        assert!(matches!(evaluate(&other, &r, 2), Err(MetricError::NoProbe { .. })));
    }

    #[test]
    fn errors() {
        let r = results();
        assert_eq!(evaluate(&q(Metric::SpikeCount, None, 5.0, 5.0), &r, 2), Err(MetricError::BadWindow));
        assert_eq!(
            evaluate(&q(Metric::SpikeCount, Some(vec![2]), 0.0, 5.0), &r, 2),
            Err(MetricError::NeuronOutOfRange { pop: "p".into(), neuron: 2, size: 2 })
        );
    }
}
````

### 7.6 `crates/bionet-lesson/src/validate.rs`

````rust
//! Structural validation of a lesson (no simulation), plus checks against `ComponentIr`.
//! Every rule has a stable code; the table is in docs/plans/library.md section 6.1.
use crate::format::*;
use bionet_core::ir::{ComponentIr, Kind};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct LessonError {
    /// Stable rule code, e.g. "L302".
    pub code: &'static str,
    /// Where: "lesson", "network", "record", or "step <id>" ("step #<index>" when the id is empty).
    pub at: String,
    pub message: String,
}

impl std::fmt::Display for LessonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.at, self.message)
    }
}

impl std::error::Error for LessonError {}

struct Errs(Vec<LessonError>);

impl Errs {
    fn push(&mut self, code: &'static str, at: &str, message: impl Into<String>) {
        self.0.push(LessonError { code, at: at.to_string(), message: message.into() });
    }
    fn nonempty(&mut self, code: &'static str, at: &str, field: &str, s: &str) {
        if s.trim().is_empty() {
            self.push(code, at, format!("{field} must not be empty"));
        }
    }
}

const EPS: f64 = 1e-9;

fn check_params(e: &mut Errs, owner: &str, params: &[(String, f64)]) {
    let mut names = BTreeSet::new();
    for (k, v) in params {
        if !names.insert(k.as_str()) {
            e.push("L108", "network", format!("{owner} sets parameter '{k}' twice"));
        }
        if !v.is_finite() {
            e.push("L109", "network", format!("{owner}: parameter '{k}' is not finite"));
        }
    }
}

/// Structural rules (codes L0xx to L3xx). Returns every violation found (empty = valid).
pub fn validate(lesson: &Lesson) -> Vec<LessonError> {
    let mut e = Errs(Vec::new());
    let l = "lesson";
    if lesson.schema != LESSON_SCHEMA_VERSION {
        e.push("L001", l, format!("schema {} unsupported (expected {})", lesson.schema, LESSON_SCHEMA_VERSION));
    }
    e.nonempty("L002", l, "id", &lesson.id);
    e.nonempty("L002", l, "title", &lesson.title);
    e.nonempty("L002", l, "version", &lesson.version);
    e.nonempty("L002", l, "summary", &lesson.summary);
    e.nonempty("L002", l, "misconception.statement", &lesson.misconception.statement);
    e.nonempty("L002", l, "misconception.why_plausible", &lesson.misconception.why_plausible);
    e.nonempty("L002", l, "misconception.correct_view", &lesson.misconception.correct_view);
    e.nonempty("L002", l, "misconception.how_attacked", &lesson.misconception.how_attacked);
    if lesson.learning_goals.is_empty() || lesson.learning_goals.iter().any(|g| g.trim().is_empty()) {
        e.push("L003", l, "learning_goals must be non-empty and must not contain empty entries");
    }
    if lesson.references.is_empty() || lesson.references.iter().any(|r| r.trim().is_empty()) {
        e.push("L004", l, "references must be non-empty and must not contain empty entries");
    }
    if lesson.components.is_empty() {
        e.push("L008", l, "components must not be empty");
    }
    let mut comp_ids = BTreeSet::new();
    for c in &lesson.components {
        if !comp_ids.insert(c.as_str()) {
            e.push("L009", l, format!("duplicate component id '{c}'"));
        }
    }

    // network
    let n = "network";
    let dt = lesson.network.dt_ms;
    if !(dt > 0.0 && dt.is_finite()) {
        e.push("L101", n, "dt_ms must be finite and > 0");
    }
    let mut pop_ids = BTreeSet::new();
    for p in &lesson.network.pops {
        if !pop_ids.insert(p.id.as_str()) {
            e.push("L102", n, format!("duplicate population id '{}'", p.id));
        }
        if p.size == 0 {
            e.push("L103", n, format!("population '{}' has size 0", p.id));
        }
        if !lesson.components.contains(&p.component) {
            e.push("L104", n, format!("population '{}' uses component '{}' not listed in lesson.components", p.id, p.component));
        }
        check_params(&mut e, &format!("population '{}'", p.id), &p.params);
    }
    let pop_size = |id: &str| lesson.network.pops.iter().find(|p| p.id == id).map(|p| p.size);
    let mut proj_ids = BTreeSet::new();
    for q in &lesson.network.projs {
        if !proj_ids.insert(q.id.as_str()) {
            e.push("L107", n, format!("duplicate projection id '{}'", q.id));
        }
        for end in [q.pre.as_str(), q.post.as_str()] {
            if pop_size(end).is_none() {
                e.push("L105", n, format!("projection '{}' refers to unknown population '{}'", q.id, end));
            }
        }
        if !lesson.components.contains(&q.synapse) {
            e.push("L106", n, format!("projection '{}' uses synapse '{}' not listed in lesson.components", q.id, q.synapse));
        }
        if !(q.weight.is_finite() && q.weight >= 0.0) {
            e.push(
                "L110",
                n,
                format!("projection '{}': weight must be finite and >= 0 (inhibition comes from the synapse's e_rev)", q.id),
            );
        }
        if !(q.delay_ms.is_finite() && q.delay_ms > 0.0) {
            e.push("L111", n, format!("projection '{}': delay_ms must be finite and > 0", q.id));
        }
        check_params(&mut e, &format!("projection '{}'", q.id), &q.params);
    }

    // record
    let r = "record";
    if !(lesson.record.duration_ms > 0.0 && lesson.record.duration_ms.is_finite()) {
        e.push("L201", r, "duration_ms must be finite and > 0");
    }
    let mut probe_keys = BTreeSet::new();
    for p in &lesson.record.probes {
        if !probe_keys.insert((p.pop.as_str(), p.state.as_str())) {
            e.push("L205", r, format!("probe {}.{} is listed twice (engines keep one probe per population and state)", p.pop, p.state));
        }
        match pop_size(&p.pop) {
            None => e.push("L202", r, format!("probe on unknown population '{}'", p.pop)),
            Some(size) => {
                if p.neurons.is_empty() {
                    e.push("L203", r, format!("probe {}.{} lists no neurons", p.pop, p.state));
                }
                if let Some(bad) = p.neurons.iter().find(|&&k| k >= size) {
                    e.push("L204", r, format!("probe {}.{}: neuron {} out of range (size {})", p.pop, p.state, bad, size));
                }
            }
        }
    }

    // steps
    let mut step_ids = BTreeSet::new();
    let (mut n_pred, mut n_check, mut n_refl) = (0, 0, 0);
    for (i, s) in lesson.steps.iter().enumerate() {
        let at = format!("step {}", if s.id.trim().is_empty() { format!("#{i}") } else { s.id.clone() });
        let at = at.as_str();
        if s.id.trim().is_empty() {
            e.push("L301", at, "id must not be empty");
        } else if !step_ids.insert(s.id.as_str()) {
            e.push("L302", at, "duplicate step id");
        }
        e.nonempty("L303", at, "title", &s.title);
        if let Some(ms) = s.run_ms {
            if !(ms > 0.0 && ms.is_finite()) {
                e.push("L304", at, "run_ms must be finite and > 0");
            }
        }
        let run = lesson.run_ms(s);

        // controls and setup
        for v in &s.controls.visible {
            if pop_size(&v.pop).is_none() {
                e.push("L305", at, format!("visible param on unknown population '{}'", v.pop));
            }
        }
        for c in &s.controls.changeable {
            if pop_size(&c.pop).is_none() {
                e.push("L306", at, format!("changeable param on unknown population '{}'", c.pop));
            }
            if !(c.min.is_finite() && c.max.is_finite() && c.min <= c.max) {
                e.push("L307", at, format!("changeable {}.{}: min and max must be finite with min <= max", c.pop, c.name));
            }
            if !(c.step > 0.0) {
                e.push("L308", at, format!("changeable {}.{}: step must be > 0", c.pop, c.name));
            }
            if !s.controls.visible.iter().any(|v| v.pop == c.pop && v.name == c.name) {
                e.push("L309", at, format!("changeable {}.{} is not visible", c.pop, c.name));
            }
        }
        let mut seen = BTreeSet::new();
        for p in &s.setup {
            if pop_size(&p.pop).is_none() {
                e.push("L310", at, format!("setup on unknown population '{}'", p.pop));
            }
            if !seen.insert((p.pop.as_str(), p.name.as_str())) {
                e.push("L311", at, format!("setup sets {}.{} twice", p.pop, p.name));
            }
            if !p.value.is_finite() {
                e.push("L331", at, format!("setup {}.{} is not finite", p.pop, p.name));
            }
        }

        let check_query = |e: &mut Errs, q: &MetricQuery| {
            let Some(size) = pop_size(&q.pop) else {
                e.push("L312", at, format!("{}: unknown population", q.describe()));
                return;
            };
            if let Some(list) = &q.neurons {
                if list.is_empty() {
                    e.push("L313", at, format!("{}: empty neuron list (omit it for all neurons)", q.describe()));
                }
                if let Some(bad) = list.iter().find(|&&k| k >= size) {
                    e.push("L314", at, format!("{}: neuron {} out of range", q.describe(), bad));
                }
            }
            let w = q.window;
            if !(w.t_start_ms >= 0.0 && w.t_end_ms > w.t_start_ms && w.t_end_ms <= run + EPS) {
                e.push("L315", at, format!("{}: window must satisfy 0 <= start < end <= run length {} ms", q.describe(), run));
            }
            if q.metric == Metric::VMax {
                let state = q.state.as_deref().unwrap_or("v");
                let probed: Vec<u32> = lesson
                    .record
                    .probes
                    .iter()
                    .filter(|p| p.pop == q.pop && p.state == state)
                    .flat_map(|p| p.neurons.iter().copied())
                    .collect();
                if probed.is_empty() {
                    e.push("L316", at, format!("{}: needs a probe on {}.{}", q.describe(), q.pop, state));
                } else if let Some(list) = &q.neurons {
                    if let Some(bad) = list.iter().find(|k| !probed.contains(k)) {
                        e.push("L317", at, format!("{}: neuron {} is not probed", q.describe(), bad));
                    }
                }
            }
        };
        let check_cond = |e: &mut Errs, c: &Condition| {
            check_query(e, &c.query);
            let ok = match c.test {
                Test::Approx { value, tol } => value.is_finite() && tol.is_finite() && tol >= 0.0,
                Test::Lt { value } | Test::Le { value } | Test::Gt { value } | Test::Ge { value } => value.is_finite(),
                Test::Between { lo, hi } => lo.is_finite() && hi.is_finite() && lo <= hi,
                Test::Undefined => true,
            };
            if !ok {
                e.push("L318", at, format!("{}: malformed test {}", c.query.describe(), c.test.describe()));
            }
        };

        match &s.body {
            StepBody::Narrative { text } => e.nonempty("L303", at, "text", text),
            StepBody::Prediction { prompt, answer, observe, explanation } => {
                n_pred += 1;
                e.nonempty("L303", at, "prompt", prompt);
                e.nonempty("L303", at, "explanation", explanation);
                match answer {
                    Answer::Numeric { value, tol, unit } => {
                        if !(value.is_finite() && tol.is_finite() && *tol >= 0.0) {
                            e.push("L319", at, "numeric answer needs a finite value and tol >= 0");
                        }
                        e.nonempty("L303", at, "answer.unit", unit);
                    }
                    Answer::Choice { options, correct } => {
                        if options.len() < 2 {
                            e.push("L320", at, "choice answer needs at least 2 options");
                        }
                        if *correct >= options.len() {
                            e.push("L321", at, "choice answer: correct index out of range");
                        }
                    }
                }
                for q in observe {
                    check_query(&mut e, q);
                }
                if !lesson.steps[i + 1..].iter().any(|t| t.body.needs_run()) {
                    e.push("L322", at, "prediction must be followed by a step that runs the simulation (predict, then observe)");
                }
            }
            StepBody::Manipulation { instruction, expect_params, conditions, explanation } => {
                e.nonempty("L303", at, "instruction", instruction);
                e.nonempty("L303", at, "explanation", explanation);
                if expect_params.is_empty() {
                    e.push("L323", at, "manipulation needs at least one expect_params entry");
                }
                for p in expect_params {
                    if !(p.tol >= 0.0) {
                        e.push("L324", at, format!("expect {}.{}: tol must be >= 0", p.pop, p.name));
                    }
                    match s.controls.changeable.iter().find(|c| c.pop == p.pop && c.name == p.name) {
                        None => e.push("L325", at, format!("expect {}.{} is not changeable in this step", p.pop, p.name)),
                        Some(c) => {
                            if p.value < c.min || p.value > c.max {
                                e.push("L326", at, format!("expect {}.{} = {} is outside its control range", p.pop, p.name, p.value));
                            }
                        }
                    }
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Challenge { goal, conditions, explanation, .. } => {
                e.nonempty("L303", at, "goal", goal);
                e.nonempty("L303", at, "explanation", explanation);
                if conditions.is_empty() {
                    e.push("L327", at, "challenge needs at least one condition");
                }
                if s.controls.changeable.is_empty() {
                    e.push("L328", at, "challenge needs at least one changeable parameter");
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Checkpoint { conditions, on_fail, explanation } => {
                n_check += 1;
                e.nonempty("L303", at, "on_fail", on_fail);
                e.nonempty("L303", at, "explanation", explanation);
                if conditions.is_empty() {
                    e.push("L329", at, "checkpoint needs at least one condition");
                }
                if !s.controls.changeable.is_empty() {
                    e.push("L330", at, "checkpoint must not have changeable parameters");
                }
                for c in conditions {
                    check_cond(&mut e, c);
                }
            }
            StepBody::Reflection { prompt, model_answer } => {
                n_refl += 1;
                e.nonempty("L303", at, "prompt", prompt);
                e.nonempty("L303", at, "model_answer", model_answer);
            }
        }
    }
    if n_pred == 0 {
        e.push("L005", l, "a lesson needs at least one prediction step");
    }
    if n_check == 0 {
        e.push("L006", l, "a lesson needs at least one checkpoint step");
    }
    if n_refl == 0 {
        e.push("L007", l, "a lesson needs at least one reflection step");
    }
    e.0
}

/// Checks that need the components' IR (codes L4xx): every population's and projection's component
/// is provided and of the right kind, every parameter the lesson names exists, network values, setup
/// values and control ranges lie within the declared [min, max], changeable parameters are `live`,
/// and probed states exist.
pub fn validate_with_components(lesson: &Lesson, comps: &[ComponentIr]) -> Vec<LessonError> {
    let mut e = Errs(Vec::new());
    let comp_of = |pop: &str| -> Option<&ComponentIr> {
        let p = lesson.network.pops.iter().find(|p| p.id == pop)?;
        comps.iter().find(|c| c.id == p.component)
    };
    let in_range = |c: &ComponentIr, name: &str, v: f64| -> Result<(), (&'static str, String)> {
        let Some(d) = c.params.iter().find(|d| d.name == name) else {
            return Err(("L402", format!("component '{}' has no parameter '{}'", c.id, name)));
        };
        if d.min.is_some_and(|m| v < m - EPS) || d.max.is_some_and(|m| v > m + EPS) {
            return Err(("L403", format!("{} = {} outside declared range [{:?}, {:?}]", name, v, d.min, d.max)));
        }
        Ok(())
    };
    for p in &lesson.network.pops {
        match comps.iter().find(|c| c.id == p.component) {
            None => e.push("L401", "network", format!("component '{}' (population '{}') not provided", p.component, p.id)),
            Some(c) => {
                if !matches!(c.kind, Kind::Neuron | Kind::Input) {
                    e.push(
                        "L406",
                        "network",
                        format!("population '{}' uses component '{}' of kind {:?}; populations need a Neuron or Input component", p.id, c.id, c.kind),
                    );
                }
                for (name, v) in &p.params {
                    if let Err((code, m)) = in_range(c, name, *v) {
                        e.push(code, "network", format!("population '{}': {}", p.id, m));
                    }
                }
            }
        }
    }
    for q in &lesson.network.projs {
        match comps.iter().find(|c| c.id == q.synapse) {
            None => e.push("L401", "network", format!("component '{}' (projection '{}') not provided", q.synapse, q.id)),
            Some(c) => {
                if c.kind != Kind::Synapse {
                    e.push(
                        "L407",
                        "network",
                        format!("projection '{}' uses component '{}' of kind {:?}; projections need a Synapse component", q.id, c.id, c.kind),
                    );
                }
                for (name, v) in &q.params {
                    if let Err((code, m)) = in_range(c, name, *v) {
                        e.push(code, "network", format!("projection '{}': {}", q.id, m));
                    }
                }
            }
        }
    }
    for pr in &lesson.record.probes {
        if let Some(c) = comp_of(&pr.pop) {
            if !c.states.iter().any(|s| s.name == pr.state) {
                e.push("L405", "record", format!("component '{}' has no state '{}'", c.id, pr.state));
            }
        }
    }
    for s in &lesson.steps {
        let at = format!("step {}", s.id);
        for p in &s.setup {
            if let Some(c) = comp_of(&p.pop) {
                if let Err((code, m)) = in_range(c, &p.name, p.value) {
                    e.push(code, &at, format!("setup {}: {}", p.pop, m));
                }
            }
        }
        for v in &s.controls.visible {
            if let Some(c) = comp_of(&v.pop) {
                if !c.params.iter().any(|d| d.name == v.name) {
                    e.push("L402", &at, format!("visible: component '{}' has no parameter '{}'", c.id, v.name));
                }
            }
        }
        for ch in &s.controls.changeable {
            if let Some(c) = comp_of(&ch.pop) {
                match c.params.iter().find(|d| d.name == ch.name) {
                    None => e.push("L402", &at, format!("changeable: component '{}' has no parameter '{}'", c.id, ch.name)),
                    Some(d) => {
                        if !d.live {
                            e.push("L404", &at, format!("changeable {}.{} is not a live parameter", ch.pop, ch.name));
                        }
                        for v in [ch.min, ch.max] {
                            if let Err((code, m)) = in_range(c, &ch.name, v) {
                                e.push(code, &at, format!("control range of {}.{}: {}", ch.pop, ch.name, m));
                            }
                        }
                    }
                }
            }
        }
    }
    e.0
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bionet_core::ir::{Didactic, Differentiable, Expr, ParamDecl, Solver, StateDecl};
    use bionet_core::units::Dim;
    use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};

    pub(crate) fn mini_lesson() -> Lesson {
        let q = |m: Metric| MetricQuery {
            metric: m,
            pop: "a".into(),
            neurons: None,
            window: Window { t_start_ms: 0.0, t_end_ms: 100.0 },
            state: None,
        };
        Lesson {
            schema: LESSON_SCHEMA_VERSION,
            id: "t".into(),
            title: "T".into(),
            version: "0.1.0".into(),
            summary: "s".into(),
            misconception: Misconception {
                statement: "m".into(),
                why_plausible: "w".into(),
                correct_view: "c".into(),
                how_attacked: "h".into(),
            },
            learning_goals: vec!["g".into()],
            components: vec!["bionet.lif".into()],
            references: vec!["r".into()],
            network: NetworkSpec {
                dt_ms: 0.1,
                seed: 1,
                pops: vec![PopSpec { id: "a".into(), size: 1, component: "bionet.lif".into(), params: vec![("i_e".into(), 0.0)] }],
                projs: vec![],
            },
            record: RecordSpec {
                duration_ms: 100.0,
                probes: vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0] }],
            },
            steps: vec![
                Step {
                    id: "p".into(),
                    title: "P".into(),
                    controls: Controls::default(),
                    setup: vec![],
                    run_ms: None,
                    body: StepBody::Prediction {
                        prompt: "?".into(),
                        answer: Answer::Numeric { value: -55.0, tol: 1.0, unit: "mV".into() },
                        observe: vec![q(Metric::VMax)],
                        explanation: "e".into(),
                    },
                },
                Step {
                    id: "c".into(),
                    title: "C".into(),
                    controls: Controls::default(),
                    setup: vec![ParamSet { pop: "a".into(), name: "i_e".into(), value: 100.0 }],
                    run_ms: None,
                    body: StepBody::Checkpoint {
                        conditions: vec![
                            Condition { query: q(Metric::VMax), test: Test::Approx { value: -55.0, tol: 0.1 } },
                            Condition { query: q(Metric::SpikeCount), test: Test::Le { value: 0.0 } },
                        ],
                        on_fail: "f".into(),
                        explanation: "e".into(),
                    },
                },
                Step {
                    id: "m".into(),
                    title: "M".into(),
                    controls: Controls {
                        visible: vec![ParamRef { pop: "a".into(), name: "i_e".into() }],
                        changeable: vec![ParamControl { pop: "a".into(), name: "i_e".into(), min: 0.0, max: 500.0, step: 10.0 }],
                    },
                    setup: vec![],
                    run_ms: None,
                    body: StepBody::Manipulation {
                        instruction: "set i_e to 300".into(),
                        expect_params: vec![ParamExpect { pop: "a".into(), name: "i_e".into(), value: 300.0, tol: 0.5 }],
                        conditions: vec![Condition { query: q(Metric::SpikeCount), test: Test::Ge { value: 1.0 } }],
                        explanation: "e".into(),
                    },
                },
                Step {
                    id: "r".into(),
                    title: "R".into(),
                    controls: Controls::default(),
                    setup: vec![],
                    run_ms: None,
                    body: StepBody::Reflection { prompt: "?".into(), model_answer: "a".into() },
                },
            ],
        }
    }

    fn codes(errs: &[LessonError]) -> Vec<&'static str> {
        errs.iter().map(|e| e.code).collect()
    }

    fn has(errs: &[LessonError], code: &str) -> bool {
        errs.iter().any(|e| e.code == code)
    }

    fn lif_like(kind: Kind, live: bool, max: f64) -> ComponentIr {
        ComponentIr {
            id: "bionet.lif".into(),
            name: "lif".into(),
            kind,
            version: "0.1.0".into(),
            rung: 4,
            params: vec![ParamDecl {
                name: "i_e".into(),
                dim: Dim::CURRENT,
                unit_label: "pA".into(),
                default: 0.0,
                min: Some(-1000.0),
                max: Some(max),
                live,
                doc: String::new(),
            }],
            states: vec![StateDecl { name: "v".into(), dim: Dim::VOLTAGE, unit_label: "mV".into(), init: Expr::Num(-65.0), doc: String::new() }],
            ports: vec![],
            odes: vec![],
            solver: Solver::ExactLinear,
            max_dt_ms: 0.5,
            events: vec![],
            differentiable: Differentiable::None,
            didactic: Didactic::default(),
        }
    }

    #[test]
    fn mini_is_valid() {
        assert_eq!(validate(&mini_lesson()), vec![]);
    }

    #[test]
    fn duplicate_step_id() {
        let mut l = mini_lesson();
        l.steps[1].id = "p".into();
        assert!(has(&validate(&l), "L302"));
    }

    #[test]
    fn changeable_must_be_visible() {
        let mut l = mini_lesson();
        l.steps[2].controls.visible.clear();
        assert!(has(&validate(&l), "L309"));
    }

    #[test]
    fn checkpoint_must_be_frozen() {
        let mut l = mini_lesson();
        l.steps[1].controls = l.steps[2].controls.clone();
        assert!(has(&validate(&l), "L330"));
    }

    #[test]
    fn window_within_run() {
        let mut l = mini_lesson();
        if let StepBody::Checkpoint { conditions, .. } = &mut l.steps[1].body {
            conditions[0].query.window.t_end_ms = 150.0;
        }
        assert!(has(&validate(&l), "L315"));
        l.steps[1].run_ms = Some(200.0);
        assert!(!has(&validate(&l), "L315"));
    }

    #[test]
    fn v_max_needs_probe() {
        let mut l = mini_lesson();
        l.record.probes.clear();
        assert!(has(&validate(&l), "L316"));
    }

    #[test]
    fn teaching_rules() {
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "r");
        assert!(has(&validate(&l), "L007"));
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "p");
        assert!(has(&validate(&l), "L005"));
        let mut l = mini_lesson();
        l.steps.retain(|s| s.id != "c");
        assert!(has(&validate(&l), "L006"));
        let mut l = mini_lesson();
        let p = l.steps.remove(0);
        l.steps.push(p); // prediction last: nothing observes it
        assert!(has(&validate(&l), "L322"));
    }

    #[test]
    fn expect_must_be_changeable_and_in_range() {
        let mut l = mini_lesson();
        if let StepBody::Manipulation { expect_params, .. } = &mut l.steps[2].body {
            expect_params[0].value = 900.0;
        }
        assert!(has(&validate(&l), "L326"));
        let mut l = mini_lesson();
        l.steps[2].controls.changeable.clear();
        assert!(has(&validate(&l), "L325"));
    }

    #[test]
    fn choice_index() {
        let mut l = mini_lesson();
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into(), "y".into()], correct: 2 };
        }
        assert!(has(&validate(&l), "L321"));
        if let StepBody::Prediction { answer, .. } = &mut l.steps[0].body {
            *answer = Answer::Choice { options: vec!["x".into()], correct: 0 };
        }
        assert!(has(&validate(&l), "L320"));
    }

    #[test]
    fn unknown_component_listing() {
        let mut l = mini_lesson();
        l.components = vec!["other".into()];
        assert!(has(&validate(&l), "L104"));
    }

    #[test]
    fn lesson_level_rules() {
        let mut l = mini_lesson();
        l.schema = 2;
        l.title = " ".into();
        l.learning_goals = vec![String::new()];
        l.references.clear();
        let c = codes(&validate(&l));
        for want in ["L001", "L002", "L003", "L004"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
        let mut l = mini_lesson();
        l.components = vec!["bionet.lif".into(), "bionet.lif".into()];
        assert!(has(&validate(&l), "L009"));
        l.components.clear();
        let c = codes(&validate(&l));
        assert!(c.contains(&"L008") && c.contains(&"L104"), "{c:?}");
    }

    #[test]
    fn network_rules() {
        let mut l = mini_lesson();
        l.network.dt_ms = 0.0;
        let a = l.network.pops[0].clone();
        l.network.pops.push(a);
        l.network.pops.push(PopSpec {
            id: "z".into(),
            size: 0,
            component: "bionet.lif".into(),
            params: vec![("i_e".into(), 1.0), ("i_e".into(), 2.0)],
        });
        let c = codes(&validate(&l));
        for want in ["L101", "L102", "L103", "L108"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
    }

    #[test]
    fn projection_rules() {
        let mut l = mini_lesson();
        let proj = |id: &str, post: &str, synapse: &str, weight: f64, delay_ms: f64| ProjSpec {
            id: id.into(),
            pre: "a".into(),
            post: post.into(),
            synapse: synapse.into(),
            conn: Connectivity::AllToAll,
            weight,
            delay_ms,
            params: vec![],
        };
        l.network.projs = vec![proj("q", "nowhere", "bionet.lif", 1.0, 1.0), proj("q", "a", "bionet.exp_cond", -1.0, 0.0)];
        let c = codes(&validate(&l));
        for want in ["L105", "L106", "L107", "L110", "L111"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
        // Structurally fine; the wrong component kind is caught by validate_with_components (L407).
        l.network.projs = vec![proj("q", "a", "bionet.lif", 1.0, 1.0)];
        assert_eq!(validate(&l), vec![]);
    }

    #[test]
    fn record_rules() {
        let mut l = mini_lesson();
        l.record.duration_ms = 0.0;
        l.record.probes = vec![
            ProbeSpec { pop: "zz".into(), state: "v".into(), neurons: vec![0] },
            ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![] },
            ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![5] },
        ];
        let c = codes(&validate(&l));
        for want in ["L201", "L202", "L203", "L204", "L205"] {
            assert!(c.contains(&want), "{want} missing from {c:?}");
        }
    }

    #[test]
    fn ir_rules() {
        let l = mini_lesson();
        assert_eq!(validate_with_components(&l, &[lif_like(Kind::Neuron, true, 1000.0)]), vec![]);
        assert!(has(&validate_with_components(&l, &[]), "L401"));
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Neuron, false, 1000.0)]), "L404"));
        // control max 500 exceeds the declared max 200
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Neuron, true, 200.0)]), "L403"));
        assert!(has(&validate_with_components(&l, &[lif_like(Kind::Synapse, true, 1000.0)]), "L406"));
        let mut c = lif_like(Kind::Neuron, true, 1000.0);
        c.params.clear();
        assert!(has(&validate_with_components(&l, &[c]), "L402"));
        let mut c = lif_like(Kind::Neuron, true, 1000.0);
        c.states.clear();
        assert!(has(&validate_with_components(&l, &[c]), "L405"));
        let mut l2 = mini_lesson();
        l2.network.projs.push(ProjSpec {
            id: "q".into(),
            pre: "a".into(),
            post: "a".into(),
            synapse: "bionet.lif".into(),
            conn: Connectivity::OneToOne,
            weight: 1.0,
            delay_ms: 1.0,
            params: vec![],
        });
        assert!(has(&validate_with_components(&l2, &[lif_like(Kind::Neuron, true, 1000.0)]), "L407"));
    }

    #[test]
    fn error_display() {
        let mut l = mini_lesson();
        l.steps[1].id = "p".into();
        let errs = validate(&l);
        let e = errs.iter().find(|e| e.code == "L302").expect("L302");
        assert_eq!(e.to_string(), "[L302] step p: duplicate step id");
        let text = serde_json::to_string(&l).unwrap();
        let msg = Lesson::from_json(&text).unwrap_err().to_string();
        assert!(msg.contains("[L302] step p: duplicate step id"), "{msg}");
    }
}
````

### 7.7 `crates/bionet-lesson/src/check.rs`

````rust
//! Grade a lesson: run steps against recorded `SimResults`, predictions against learner answers.
//!
//! Lesson pass rule: every manipulation, challenge and checkpoint step is `Passed`. Predictions are
//! graded (correct -> Passed, wrong -> Failed) but never block completion: being wrong before
//! observing is the point of predict-then-observe. Narratives and reflections are `Ungraded`
//! (a reflection with no or empty text is `Missing`, still non-blocking).
use crate::format::*;
use crate::metrics::evaluate;
use crate::results::{LearnerAnswer, LessonResults, SimResults};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
    Missing,
    Ungraded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConditionReport {
    pub description: String,
    pub measured: Option<f64>,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepReport {
    pub step_id: String,
    pub kind: String,
    pub outcome: Outcome,
    /// Parameter-integrity checks, expected parameters, then conditions, in that order.
    pub conditions: Vec<ConditionReport>,
    /// Observed metrics of a prediction step (informational, never graded).
    pub observed: Vec<ConditionReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub lesson_id: String,
    pub steps: Vec<StepReport>,
    pub passed: bool,
}

/// Absolute tolerance for "the run used the step's setup value".
pub const SETUP_TOL: f64 = 1e-9;

pub fn grade_answer(answer: &Answer, given: &LearnerAnswer) -> bool {
    match (answer, given) {
        (Answer::Numeric { value, tol, .. }, LearnerAnswer::Numeric(x)) => (x - value).abs() <= *tol,
        (Answer::Choice { correct, .. }, LearnerAnswer::Choice(k)) => k == correct,
        _ => false,
    }
}

fn pop_size(lesson: &Lesson, pop: &str) -> Option<u32> {
    lesson.network.pops.iter().find(|p| p.id == pop).map(|p| p.size)
}

fn measure(lesson: &Lesson, q: &MetricQuery, run: &SimResults) -> Result<Option<f64>, String> {
    let size = pop_size(lesson, &q.pop).ok_or_else(|| format!("unknown population '{}'", q.pop))?;
    evaluate(q, run, size).map_err(|e| e.to_string())
}

fn eval_condition(lesson: &Lesson, c: &Condition, run: &SimResults) -> ConditionReport {
    let description = format!("{} {}", c.query.describe(), c.test.describe());
    match measure(lesson, &c.query, run) {
        Ok(x) => ConditionReport { description, measured: x, passed: c.test.eval(x), error: None },
        Err(err) => ConditionReport { description, measured: None, passed: false, error: Some(err) },
    }
}

fn param_report(description: String, measured: Option<f64>, ok: bool) -> ConditionReport {
    let error = if measured.is_none() { Some("parameter not recorded in results".to_string()) } else { None };
    ConditionReport { description, measured, passed: ok && measured.is_some(), error }
}

/// Setup values not under learner control must be exactly those of the step; changeable values
/// must lie within their control range.
fn integrity(step: &Step, run: &SimResults) -> Vec<ConditionReport> {
    let mut out = Vec::new();
    for p in &step.setup {
        if step.controls.changeable.iter().any(|c| c.pop == p.pop && c.name == p.name) {
            continue;
        }
        let got = run.param(&p.pop, &p.name);
        let ok = got.is_some_and(|g| (g - p.value).abs() <= SETUP_TOL);
        out.push(param_report(format!("setup {}.{} = {}", p.pop, p.name, p.value), got, ok));
    }
    for c in &step.controls.changeable {
        let got = run.param(&c.pop, &c.name);
        let ok = got.is_some_and(|g| g >= c.min - SETUP_TOL && g <= c.max + SETUP_TOL);
        out.push(param_report(format!("control {}.{} in [{}, {}]", c.pop, c.name, c.min, c.max), got, ok));
    }
    out
}

fn all_passed(v: &[ConditionReport]) -> Outcome {
    if v.iter().all(|c| c.passed) {
        Outcome::Passed
    } else {
        Outcome::Failed
    }
}

pub fn check(lesson: &Lesson, results: &LessonResults) -> Report {
    let mut steps = Vec::with_capacity(lesson.steps.len());
    for s in &lesson.steps {
        let run = results.runs.get(&s.id);
        let answer = results.answers.get(&s.id);
        let mut rep = StepReport {
            step_id: s.id.clone(),
            kind: s.body.kind().to_string(),
            outcome: Outcome::Ungraded,
            conditions: Vec::new(),
            observed: Vec::new(),
        };
        match &s.body {
            StepBody::Narrative { .. } => {}
            StepBody::Reflection { .. } => {
                rep.outcome = match answer {
                    Some(LearnerAnswer::Text(t)) if !t.trim().is_empty() => Outcome::Ungraded,
                    _ => Outcome::Missing,
                };
            }
            StepBody::Prediction { answer: key, observe, .. } => {
                rep.outcome = match answer {
                    None => Outcome::Missing,
                    Some(a) if grade_answer(key, a) => Outcome::Passed,
                    Some(_) => Outcome::Failed,
                };
                if let Some(run) = run {
                    rep.observed = observe
                        .iter()
                        .map(|q| match measure(lesson, q, run) {
                            Ok(x) => ConditionReport { description: q.describe(), measured: x, passed: true, error: None },
                            Err(err) => ConditionReport { description: q.describe(), measured: None, passed: false, error: Some(err) },
                        })
                        .collect();
                }
            }
            StepBody::Manipulation { expect_params, conditions, .. } => match run {
                None => rep.outcome = Outcome::Missing,
                Some(run) => {
                    rep.conditions = integrity(s, run);
                    for p in expect_params {
                        let got = run.param(&p.pop, &p.name);
                        let ok = got.is_some_and(|g| (g - p.value).abs() <= p.tol);
                        rep.conditions.push(param_report(format!("set {}.{} = {} +/- {}", p.pop, p.name, p.value, p.tol), got, ok));
                    }
                    rep.conditions.extend(conditions.iter().map(|c| eval_condition(lesson, c, run)));
                    rep.outcome = all_passed(&rep.conditions);
                }
            },
            StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => match run {
                None => rep.outcome = Outcome::Missing,
                Some(run) => {
                    rep.conditions = integrity(s, run);
                    rep.conditions.extend(conditions.iter().map(|c| eval_condition(lesson, c, run)));
                    rep.outcome = all_passed(&rep.conditions);
                }
            },
        }
        steps.push(rep);
    }
    let passed = lesson
        .steps
        .iter()
        .zip(&steps)
        .filter(|(s, _)| s.body.needs_run())
        .all(|(_, r)| r.outcome == Outcome::Passed);
    Report { lesson_id: lesson.id.clone(), steps, passed }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::results::ProbeTrace;
    use crate::validate::tests::mini_lesson;

    /// A run of neuron "a": v rises to -55.0 mV and never spikes, with i_e recorded as `i_e`.
    fn quiet_run(i_e: f64) -> SimResults {
        SimResults {
            duration_ms: 100.0,
            params: vec![ParamSet { pop: "a".into(), name: "i_e".into(), value: i_e }],
            spikes: Default::default(),
            probes: vec![ProbeTrace {
                pop: "a".into(),
                state: "v".into(),
                neuron: 0,
                samples: vec![(0.0, -65.0), (50.0, -55.1), (99.9, -55.0)],
            }],
        }
    }

    fn spiking_run(i_e: f64) -> SimResults {
        let mut r = quiet_run(i_e);
        r.spikes.insert("a".into(), vec![(0, 13.9), (0, 29.8)]);
        r
    }

    fn full_results() -> LessonResults {
        let mut res = LessonResults::default();
        res.answers.insert("p".into(), LearnerAnswer::Numeric(-55.8));
        res.runs.insert("p".into(), quiet_run(100.0));
        res.runs.insert("c".into(), quiet_run(100.0));
        res.runs.insert("m".into(), spiking_run(300.0));
        res.answers.insert("r".into(), LearnerAnswer::Text("because".into()));
        res
    }

    #[test]
    fn numeric_and_choice_grading() {
        let n = Answer::Numeric { value: -55.0, tol: 1.0, unit: "mV".into() };
        assert!(grade_answer(&n, &LearnerAnswer::Numeric(-55.8)));
        assert!(grade_answer(&n, &LearnerAnswer::Numeric(-54.0)));
        assert!(!grade_answer(&n, &LearnerAnswer::Numeric(-53.9)));
        assert!(!grade_answer(&n, &LearnerAnswer::Choice(0)));
        let c = Answer::Choice { options: vec!["taller".into(), "more often".into()], correct: 1 };
        assert!(grade_answer(&c, &LearnerAnswer::Choice(1)));
        assert!(!grade_answer(&c, &LearnerAnswer::Choice(0)));
    }

    #[test]
    fn all_good_passes() {
        let rep = check(&mini_lesson(), &full_results());
        assert!(rep.passed, "{rep:#?}");
        let out: Vec<Outcome> = rep.steps.iter().map(|s| s.outcome).collect();
        assert_eq!(out, vec![Outcome::Passed, Outcome::Passed, Outcome::Passed, Outcome::Ungraded]);
        let obs = &rep.steps[0].observed;
        assert_eq!(obs.len(), 1);
        assert_eq!(obs[0].measured, Some(-55.0));
    }

    #[test]
    fn wrong_prediction_does_not_block() {
        let mut res = full_results();
        res.answers.insert("p".into(), LearnerAnswer::Numeric(-40.0));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[0].outcome, Outcome::Failed);
        assert!(rep.passed);
    }

    #[test]
    fn missing_run_blocks() {
        let mut res = full_results();
        res.runs.remove("c");
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Missing);
        assert!(!rep.passed);
    }

    #[test]
    fn tampered_setup_fails_checkpoint() {
        let mut res = full_results();
        res.runs.insert("c".into(), quiet_run(120.0));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Failed);
        assert!(!rep.steps[1].conditions[0].passed);
        assert_eq!(rep.steps[1].conditions[0].measured, Some(120.0));
    }

    #[test]
    fn manipulation_checks_param_and_condition() {
        let mut res = full_results();
        res.runs.insert("m".into(), spiking_run(250.0)); // wrong value, in range
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
        let mut res = full_results();
        res.runs.insert("m".into(), quiet_run(300.0)); // right value, but no spikes
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
        let last = rep.steps[2].conditions.last().unwrap();
        assert_eq!(last.measured, Some(0.0));
        assert!(!last.passed);
    }

    #[test]
    fn out_of_range_control_fails() {
        let mut res = full_results();
        res.runs.insert("m".into(), spiking_run(600.0)); // control max is 500
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
    }

    #[test]
    fn checkpoint_failure_on_physics() {
        let mut res = full_results();
        let mut r = quiet_run(100.0);
        r.probes[0].samples = vec![(0.0, -65.0), (99.9, -60.0)]; // wrong steady state
        res.runs.insert("c".into(), r);
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Failed);
        assert!(!rep.passed);
    }

    #[test]
    fn empty_reflection_is_missing_but_not_blocking() {
        let mut res = full_results();
        res.answers.insert("r".into(), LearnerAnswer::Text("  ".into()));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[3].outcome, Outcome::Missing);
        assert!(rep.passed);
    }
}
````

---

## 8. Lesson 1

### 8.1 `lessons/01_lif/lesson.json`

````json
{
  "schema": 1,
  "id": "bionet.lesson.01_lif",
  "title": "The membrane as an RC circuit, then threshold: the LIF",
  "version": "0.2.0",
  "summary": "Build the leaky integrate-and-fire neuron in two moves: first the passive membrane as a resistor and capacitor in parallel (it charges slowly towards a steady state), then a threshold-and-reset rule. Predict each result before you run it. You will find that input strength changes how often the neuron fires, never how big a spike is.",
  "misconception": {
    "statement": "A stronger input makes a neuron fire bigger spikes.",
    "why_plausible": "Most everyday systems respond in proportion: push harder, get more. Artificial neural networks also output a graded activation that grows with the input, so it is natural to expect the spike itself to grow with the stimulus.",
    "correct_view": "Above threshold, input strength is encoded in spike frequency (and timing), not spike size. In the LIF a spike is a pure event with no amplitude at all; in real neurons the action potential is close to all-or-none with a nearly constant amplitude, while its rate rises with the stimulus (Adrian 1914; Adrian and Zotterman 1926). Honest caveat: real spike amplitude is not perfectly constant (it shrinks in fast bursts, and analog somatic voltage can modulate transmission, Shu et al. 2006), but these effects are small compared with the change in rate.",
    "how_attacked": "In predict_double the learner commits to an answer about 400 pA versus 800 pA; amplitude_vs_rate then shows both cells peaking at the same threshold voltage while the rate doubles. rheobase_test adds the converse surprise: a non-zero input of 175 pA produces no spikes at all."
  },
  "learning_goals": [
    "Write the passive membrane equation dv/dt = (v_rest - v)/tau_m + I/c_m and compute its steady state v_rest + I*R with R = tau_m/c_m.",
    "Explain why the voltage covers 63 percent of the way to its target after one time constant, and why tau_m does not depend on cell size.",
    "Compute the rheobase (v_th - v_rest)/R and explain why input below it produces no spikes.",
    "Use the closed-form LIF f-I curve to predict first-spike times and firing rates, including the effect of a reset below rest.",
    "State that input strength is encoded in firing rate, not spike amplitude, and where the LIF abstraction departs from real neurons."
  ],
  "components": ["bionet.lif"],
  "references": [
    "Lapicque L (1907) Recherches quantitatives sur l'excitation electrique des nerfs traitee comme une polarisation. J Physiol Pathol Gen 9:620-635.",
    "Abbott LF (1999) Lapicque's introduction of the integrate-and-fire model neuron (1907). Brain Res Bull 50:303-304.",
    "Adrian ED (1914) The all-or-none principle in nerve. J Physiol 47:460-474. (verify pages)",
    "Adrian ED, Zotterman Y (1926) The impulses produced by sensory nerve-endings. Part 2. The response of a single end-organ. J Physiol 61:151-171.",
    "Hodgkin AL, Huxley AF (1952) A quantitative description of membrane current and its application to conduction and excitation in nerve. J Physiol 117:500-544.",
    "Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics. Cambridge University Press, chapter 1.",
    "Dayan P, Abbott LF (2001) Theoretical Neuroscience. MIT Press, chapter 5.",
    "Softky WR, Koch C (1993) The highly irregular firing of cortical cells is inconsistent with temporal integration of random EPSPs. J Neurosci 13:334-350.",
    "Shu Y, Hasenstaub A, Duque A, Yu Y, McCormick DA (2006) Modulation of intracortical synaptic potentials by presynaptic somatic membrane potential. Nature 441:761-765."
  ],
  "network": {
    "dt_ms": 0.1,
    "seed": 1,
    "pops": [
      {
        "id": "cell_a",
        "size": 1,
        "component": "bionet.lif",
        "params": [["tau_m", 20.0], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", -50.0], ["t_ref", 2.0], ["i_e", 0.0]]
      },
      {
        "id": "cell_b",
        "size": 1,
        "component": "bionet.lif",
        "params": [["tau_m", 20.0], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", -50.0], ["t_ref", 2.0], ["i_e", 0.0]]
      }
    ],
    "projs": []
  },
  "record": {
    "duration_ms": 1000.0,
    "probes": [
      { "pop": "cell_a", "state": "v", "neurons": [0] },
      { "pop": "cell_b", "state": "v", "neurons": [0] }
    ]
  },
  "steps": [
    {
      "id": "intro",
      "title": "The membrane is a leaky capacitor",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" },
          { "pop": "cell_a", "name": "v_rest" }
        ]
      },
      "body": {
        "type": "narrative",
        "text": "A neuron's membrane is a thin lipid sheet separating two salty solutions. Electrically it does two things. It stores charge, like a capacitor (about 1 microfarad per square centimetre). And a few ion channels are always open, letting charge leak through, like a resistor in parallel. The resting potential v_rest (here -65 mV) acts like a battery in series with that leak.\n\nPut together, the charge balance is c_m dv/dt = -(v - v_rest)/R + I, or, dividing by c_m:\n\ndv/dt = (v_rest - v)/tau_m + I/c_m, with tau_m = R*c_m.\n\nUnits used throughout BioNet: time in ms, voltage in mV, current in pA, capacitance in pF. They are coherent: pA/pF = mV/ms. Cell A has tau_m = 20 ms and c_m = 250 pF, so R = tau_m/c_m = 0.08 mV/pA = 80 megaohm.\n\nHonesty check: this treats the whole cell as one electrical point (no dendrites) and the leak as a fixed resistor. Real membranes also have voltage-dependent channels that act even below threshold. The model is a useful abstraction, not the biology itself."
      }
    },
    {
      "id": "predict_steady",
      "title": "Predict: where does the voltage settle?",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" },
          { "pop": "cell_a", "name": "v_rest" }
        ]
      },
      "setup": [{ "pop": "cell_a", "name": "i_e", "value": 100.0 }],
      "run_ms": 200.0,
      "body": {
        "type": "prediction",
        "prompt": "Cell A starts at rest (-65 mV). We switch on a constant 100 pA current and leave it on for 200 ms (100 pA is too weak to reach the threshold, which comes later). Where will the membrane potential settle, in mV?",
        "answer": { "kind": "numeric", "value": -57.0, "tol": 1.0, "unit": "mV" },
        "observe": [
          { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 100.0, "t_end_ms": 200.0 } }
        ],
        "explanation": "At steady state dv/dt = 0, so all injected current leaves through the leak: v_inf = v_rest + I*R = -65 mV + 100 pA * 0.08 mV/pA = -57 mV. This is just Ohm's law. The capacitor only decides how fast the voltage gets there."
      }
    },
    {
      "id": "observe_rc",
      "title": "Observe: the RC charging curve",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" }
        ]
      },
      "setup": [{ "pop": "cell_a", "name": "i_e", "value": 100.0 }],
      "run_ms": 200.0,
      "body": {
        "type": "checkpoint",
        "conditions": [
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 0.0, "t_end_ms": 20.05 } },
            "test": { "op": "approx", "value": -59.94, "tol": 0.1 }
          },
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 100.0, "t_end_ms": 200.0 } },
            "test": { "op": "approx", "value": -57.0, "tol": 0.1 }
          },
          {
            "query": { "metric": "spike_count", "pop": "cell_a", "window": { "t_start_ms": 0.0, "t_end_ms": 200.0 } },
            "test": { "op": "le", "value": 0.0 }
          }
        ],
        "on_fail": "The recorded voltage does not follow the RC charging curve. Check that cell A has tau_m = 20 ms, c_m = 250 pF and i_e = 100 pA. If it does, the engine's integrator disagrees with the closed form: please report it.",
        "explanation": "The solution is v(t) = v_inf + (v_rest - v_inf) exp(-t/tau_m). After one time constant (20 ms) the voltage has covered 1 - 1/e = 63 percent of the way: -65 + 8 * 0.632 = -59.94 mV. After five time constants it is within 1 percent of -57 mV. The membrane is a low-pass filter: it smooths fast changes in input current."
      }
    },
    {
      "id": "bigger_cell",
      "title": "Guided: a cell twice as big",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" }
        ],
        "changeable": [{ "pop": "cell_a", "name": "c_m", "min": 100.0, "max": 1000.0, "step": 50.0 }]
      },
      "setup": [
        { "pop": "cell_a", "name": "i_e", "value": 100.0 },
        { "pop": "cell_a", "name": "c_m", "value": 250.0 }
      ],
      "run_ms": 200.0,
      "body": {
        "type": "manipulation",
        "instruction": "Imagine a cell with twice the membrane area. Set cell A's capacitance c_m to 500 pF (tau_m stays 20 ms) and run with the same 100 pA.",
        "expect_params": [{ "pop": "cell_a", "name": "c_m", "value": 500.0, "tol": 1.0 }],
        "conditions": [
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 100.0, "t_end_ms": 200.0 } },
            "test": { "op": "approx", "value": -61.0, "tol": 0.1 }
          },
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 0.0, "t_end_ms": 20.05 } },
            "test": { "op": "approx", "value": -62.47, "tol": 0.1 }
          }
        ],
        "explanation": "Twice the area means twice the capacitance and twice as many leak channels, so half the resistance: R = 20 ms / 500 pF = 0.04 mV/pA. The same 100 pA now moves the voltage only 4 mV (to -61 mV), but the time course is unchanged: still 63 percent of the way after 20 ms (-62.47 mV). The time constant is a property of the membrane material (specific resistance times specific capacitance), not of cell size. That is why this component takes tau_m and c_m as its parameters and derives R."
      }
    },
    {
      "id": "threshold",
      "title": "Add a threshold: integrate-and-fire",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "v_th" },
          { "pop": "cell_a", "name": "v_reset" },
          { "pop": "cell_a", "name": "t_ref" }
        ]
      },
      "body": {
        "type": "narrative",
        "text": "Now add one rule: when v reaches the threshold v_th = -50 mV, the model records a spike, resets v to v_reset = -70 mV and holds it there for a refractory time t_ref = 2 ms. Then integration resumes. The reset lies 5 mV below rest, a crude stand-in for the after-hyperpolarisation that follows a real spike. That is the whole leaky integrate-and-fire (LIF) neuron, proposed in essence by Lapicque in 1907.\n\nNotice what is missing: the spike itself. A real action potential is a roughly 100 mV, 1 ms excursion produced by sodium and potassium channels (Hodgkin and Huxley 1952). The LIF replaces all of that with an event and a reset. This is a deliberate abstraction: it keeps spike timing and throws away spike shape. The voltage trace you see will never rise above threshold; the spike is drawn as a mark on the raster, not as a voltage."
      }
    },
    {
      "id": "predict_rheobase",
      "title": "Predict: the weakest current that fires",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" },
          { "pop": "cell_a", "name": "v_rest" },
          { "pop": "cell_a", "name": "v_th" }
        ]
      },
      "body": {
        "type": "prediction",
        "prompt": "What is the smallest constant current, in pA, that will eventually make cell A fire (c_m = 250 pF, tau_m = 20 ms, v_rest = -65 mV, v_th = -50 mV)?",
        "answer": { "kind": "numeric", "value": 187.5, "tol": 10.0, "unit": "pA" },
        "explanation": "The voltage can only reach threshold if its steady state does: v_rest + I*R >= v_th, so I >= (v_th - v_rest)/R = 15 mV / (0.08 mV/pA) = 187.5 pA. This is the rheobase. Below it the neuron settles under threshold and never fires, however long you wait."
      }
    },
    {
      "id": "rheobase_test",
      "title": "Guided: just below and just above rheobase",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_b", "name": "i_e" },
          { "pop": "cell_a", "name": "v_th" }
        ],
        "changeable": [
          { "pop": "cell_a", "name": "i_e", "min": 0.0, "max": 500.0, "step": 5.0 },
          { "pop": "cell_b", "name": "i_e", "min": 0.0, "max": 500.0, "step": 5.0 }
        ]
      },
      "body": {
        "type": "manipulation",
        "instruction": "Set cell A to 175 pA and cell B to 200 pA, then run for one second.",
        "expect_params": [
          { "pop": "cell_a", "name": "i_e", "value": 175.0, "tol": 0.5 },
          { "pop": "cell_b", "name": "i_e", "value": 200.0, "tol": 0.5 }
        ],
        "conditions": [
          {
            "query": { "metric": "spike_count", "pop": "cell_a", "window": { "t_start_ms": 0.0, "t_end_ms": 1000.0 } },
            "test": { "op": "le", "value": 0.0 }
          },
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 500.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": -51.0, "tol": 0.1 }
          },
          {
            "query": { "metric": "spike_count", "pop": "cell_b", "window": { "t_start_ms": 0.0, "t_end_ms": 1000.0 } },
            "test": { "op": "ge", "value": 1.0 }
          },
          {
            "query": { "metric": "first_spike_time", "pop": "cell_b", "window": { "t_start_ms": 0.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 55.45, "tol": 1.0 }
          }
        ],
        "explanation": "Cell A settles at -65 + 175 * 0.08 = -51 mV, one millivolt below threshold, forever: a non-zero input and no output at all. Cell B, only 25 pA stronger, aims for -49 mV, but it gets there exponentially, so the last millivolt is slow: its first spike comes at tau_m * ln((v_inf - v_rest)/(v_inf - v_th)) = 20 * ln(16/1) = 55.5 ms. After that every climb starts at v_reset = -70 mV, so the next intervals are longer: 2 + 20 * ln(21/1) = 62.9 ms, 16 spikes in the second. Near rheobase, spike timing is extremely sensitive to the input."
      }
    },
    {
      "id": "predict_double",
      "title": "Predict: what does twice the current do?",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_b", "name": "i_e" }
        ]
      },
      "setup": [
        { "pop": "cell_a", "name": "i_e", "value": 400.0 },
        { "pop": "cell_b", "name": "i_e", "value": 800.0 }
      ],
      "body": {
        "type": "prediction",
        "prompt": "Cell A receives 400 pA and cell B receives 800 pA, both well above rheobase. Compared with cell A, what will cell B's spikes look like?",
        "answer": {
          "kind": "choice",
          "options": [
            "Taller: each spike reaches a higher peak voltage",
            "More frequent: the same spikes, but more of them per second",
            "Wider: each spike lasts longer",
            "Identical: once above threshold, more current changes nothing"
          ],
          "correct": 1
        },
        "observe": [
          { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
          { "metric": "v_max", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
          { "metric": "mean_rate", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
          { "metric": "mean_rate", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } }
        ],
        "explanation": "Input strength is carried by how often the neuron fires, not by how big each spike is. Both cells peak at the threshold, -50 mV. Doubling the current from 400 to 800 pA about doubles the rate here (57 Hz to 113 Hz), but the f-I curve is not a straight line: from 200 to 400 pA the rate more than triples (16 Hz to 57 Hz)."
      }
    },
    {
      "id": "amplitude_vs_rate",
      "title": "Observe: same peak, different rate",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_b", "name": "i_e" }
        ]
      },
      "setup": [
        { "pop": "cell_a", "name": "i_e", "value": 400.0 },
        { "pop": "cell_b", "name": "i_e", "value": 800.0 }
      ],
      "body": {
        "type": "checkpoint",
        "conditions": [
          {
            "query": { "metric": "v_max", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "between", "lo": -51.0, "hi": -49.5 }
          },
          {
            "query": { "metric": "v_max", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "between", "lo": -51.0, "hi": -49.5 }
          },
          {
            "query": { "metric": "mean_rate", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 57.0, "tol": 2.5 }
          },
          {
            "query": { "metric": "mean_rate", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 113.0, "tol": 3.0 }
          },
          {
            "query": { "metric": "isi_cv", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 0.0, "tol": 0.05 }
          }
        ],
        "on_fail": "The recorded spikes do not match the closed-form LIF. Check that both cells use tau_m = 20 ms, c_m = 250 pF, v_th = -50 mV, v_reset = -70 mV, t_ref = 2 ms. If they do, the engine's threshold or refractory handling disagrees with the model: please report it.",
        "explanation": "The interspike interval is T = t_ref + tau_m * ln((v_inf - v_reset)/(v_inf - v_th)). At 400 pA, v_inf = -33 mV: T = 2 + 20 ln(37/17) = 17.55 ms, f = 57.0 Hz. At 800 pA, v_inf = -1 mV: T = 2 + 20 ln(69/49) = 8.85 ms, f = 113.0 Hz. The highest recorded voltage is the threshold in both cells: the spike is an event and its size carries no information. Real neurons agree in the essentials: action potentials are close to all-or-none and stimulus intensity is encoded in frequency (Adrian and Zotterman 1926). The ISI CV of 0 shows another abstraction: with constant input a LIF is a perfect clock, while cortical neurons in vivo fire irregularly (CV near 1; Softky and Koch 1993). A later lesson adds noisy Poisson input."
      }
    },
    {
      "id": "predict_first_spike",
      "title": "Predict: the first spike at 250 pA",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" },
          { "pop": "cell_a", "name": "v_th" }
        ]
      },
      "body": {
        "type": "prediction",
        "prompt": "Starting from rest, at what time (ms) does cell A fire its first spike when driven with 250 pA? Use v(t) = v_inf + (v_rest - v_inf) exp(-t/tau_m) and solve v(t) = v_th.",
        "answer": { "kind": "numeric", "value": 27.7, "tol": 3.0, "unit": "ms" },
        "explanation": "v_inf = -65 + 250 * 0.08 = -45 mV. Solving gives t1 = tau_m * ln((v_inf - v_rest)/(v_inf - v_th)) = 20 * ln(20/5) = 20 * 1.386 = 27.7 ms."
      }
    },
    {
      "id": "fi_points",
      "title": "Observe: two points on the f-I curve",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_b", "name": "i_e" }
        ]
      },
      "setup": [
        { "pop": "cell_a", "name": "i_e", "value": 250.0 },
        { "pop": "cell_b", "name": "i_e", "value": 600.0 }
      ],
      "body": {
        "type": "checkpoint",
        "conditions": [
          {
            "query": { "metric": "first_spike_time", "pop": "cell_a", "window": { "t_start_ms": 0.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 27.73, "tol": 0.5 }
          },
          {
            "query": { "metric": "first_spike_time", "pop": "cell_b", "window": { "t_start_ms": 0.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 7.49, "tol": 0.5 }
          },
          {
            "query": { "metric": "mean_rate", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 29.2, "tol": 2.5 }
          },
          {
            "query": { "metric": "mean_rate", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 87.1, "tol": 2.5 }
          },
          {
            "query": { "metric": "isi_cv", "pop": "cell_b", "window": { "t_start_ms": 200.0, "t_end_ms": 1000.0 } },
            "test": { "op": "approx", "value": 0.0, "tol": 0.05 }
          }
        ],
        "on_fail": "First-spike times or rates differ from the closed form. Check the cell parameters; if they match the lesson, report the discrepancy.",
        "explanation": "At 250 pA: t1 = 20 ln(20/5) = 27.7 ms, but the steady interval is T = 2 + 20 ln(25/5) = 34.2 ms (29.2 Hz): after a spike the climb starts at v_reset = -70 mV, below rest, so it takes longer than the first climb from rest. At 600 pA (v_inf = -17 mV): t1 = 20 ln(48/33) = 7.5 ms, T = 2 + 20 ln(53/33) = 11.5 ms, f = 87.1 Hz. As the current grows the rate keeps rising but bends towards 1/t_ref = 500 Hz, the ceiling set by refractoriness. Measured values differ slightly from theory because the simulation notices a threshold crossing only at the end of a 0.1 ms step."
      }
    },
    {
      "id": "hit_40hz",
      "title": "Challenge: make it fire at 40 Hz",
      "controls": {
        "visible": [
          { "pop": "cell_a", "name": "i_e" },
          { "pop": "cell_a", "name": "tau_m" },
          { "pop": "cell_a", "name": "c_m" },
          { "pop": "cell_a", "name": "v_th" },
          { "pop": "cell_a", "name": "v_reset" },
          { "pop": "cell_a", "name": "t_ref" }
        ],
        "changeable": [{ "pop": "cell_a", "name": "i_e", "min": 0.0, "max": 1000.0, "step": 0.5 }]
      },
      "setup": [{ "pop": "cell_b", "name": "i_e", "value": 0.0 }],
      "run_ms": 2000.0,
      "body": {
        "type": "challenge",
        "goal": "Choose cell A's current so that it fires at 40 Hz (between 38 and 42 Hz), measured from 200 ms to 2000 ms.",
        "conditions": [
          {
            "query": { "metric": "mean_rate", "pop": "cell_a", "window": { "t_start_ms": 200.0, "t_end_ms": 2000.0 } },
            "test": { "op": "between", "lo": 38.0, "hi": 42.0 }
          }
        ],
        "hints": [
          "40 Hz means one spike every 25 ms. Subtract the 2 ms refractory time: the voltage must climb from v_reset = -70 mV to v_th = -50 mV in 23 ms.",
          "Solve 20 * ln((v_inf + 70)/(v_inf + 50)) = 23 for v_inf: the ratio must be e^1.15 = 3.158.",
          "That gives v_inf = -40.73 mV, so I = (v_inf - v_rest)/R = 24.27 mV / (0.08 mV/pA) = 303.3 pA."
        ],
        "explanation": "Anything from about 293 to 314 pA works. The f-I curve is steep just above rheobase, so a few pA move the rate by several Hz; far above rheobase the same few pA barely matter. Inverting the f-I curve is exactly what a downstream reader of this neuron's rate would have to do."
      }
    },
    {
      "id": "reflect",
      "title": "Reflect",
      "body": {
        "type": "reflection",
        "prompt": "A friend says: 'a stronger stimulus makes a neuron fire bigger spikes.' Using what you measured, explain what changes with input strength in the LIF, what does not, and name one way in which the LIF is less realistic than a real neuron here.",
        "model_answer": "Input strength changes how often the neuron fires (about 57 Hz at 400 pA and 113 Hz at 800 pA) and how soon it fires first, and below the rheobase of 187.5 pA it does not fire at all. It does not change the spike: in the LIF the spike is an event at threshold with no amplitude, and the highest recorded voltage was just below -50 mV in both cells. Real neurons agree that spikes are close to all-or-none and that intensity is coded in rate, but the LIF has no spike waveform at all, fires with perfect regularity under constant input while real cortical neurons are irregular, and ignores the small real variations in spike amplitude and the voltage-dependent channels active below threshold."
      }
    }
  ]
}
````

### 8.2 Lesson 1 numbers (BNSS-1 on the dt = 0.1 ms grid; computed by the planner with a Python port of BNSS-1 on dn1)

R = 0.08 mV/pA, rheobase 187.5 pA. Theory: v_inf = -65 + 0.08 I; first spike from rest
t1 = 20 ln((v_inf + 65)/(v_inf + 50)); steady interval T = 2 + 20 ln((v_inf + 70)/(v_inf + 50));
f = 1000/T Hz. Grid: a spike detected in BNSS step n has time (n+1)*0.1 ms; probe samples are taken at
the end of each step, after the reset, as f32.

| Step / quantity | Theory | Grid value (pinned in tests) | Lesson test |
|---|---|---|---|
| observe_rc v_max [0, 20.05) at 100 pA | -65 + 8(1 - e^-1) = -59.9430 | -59.943035 (= refengine A2 v[199]) | approx -59.94 +/- 0.1 |
| observe_rc v_max [100, 200) | -57.0004 at 199.9 ms | -57.000366 | approx -57.0 +/- 0.1 |
| observe_rc spike_count | 0 | 0 | le 0 |
| bigger_cell (c_m 500) v_max [100, 200) | -61.0002 | -61.000183 | approx -61.0 +/- 0.1 |
| bigger_cell v_max [0, 20.05) | -65 + 4(0.632) = -62.4715 | -62.471519 | approx -62.47 +/- 0.1 |
| rheobase_test cell_a (175 pA) spike_count | 0 (v_inf = -51) | 0 | le 0 |
| rheobase_test cell_a v_max [500, 1000) | -51.0 | -51.0 | approx -51.0 +/- 0.1 |
| rheobase_test cell_b (200 pA) first spike | 20 ln 16 = 55.45 ms | 55.5 | approx 55.45 +/- 1.0 |
| rheobase_test cell_b spike_count [0, 1000) | 1 + ISI 62.89 ms | 16 | ge 1 |
| amplitude_vs_rate v_max a (400 pA), b (800 pA) | = v_th (no spike shape) | -50.04604, -50.11215 | between -51 and -49.5 |
| amplitude_vs_rate mean_rate a | 56.97 Hz | 57.5 (46 spikes / 0.8 s) | approx 57.0 +/- 2.5 |
| amplitude_vs_rate mean_rate b | 113.05 Hz | 112.5 (90 / 0.8 s) | approx 113.0 +/- 3.0 |
| amplitude_vs_rate isi_cv a | 0 | about 2e-15 | approx 0 +/- 0.05 |
| fi_points first spike a (250 pA) | 27.73 ms | 27.8 (= refengine A4 step 277) | approx 27.73 +/- 0.5 |
| fi_points first spike b (600 pA) | 7.49 ms | 7.5 | approx 7.49 +/- 0.5 |
| fi_points mean_rate a [200, 1000) | 29.25 Hz | 28.75 | approx 29.2 +/- 2.5 |
| fi_points mean_rate b [200, 1000) | 87.14 Hz | 87.5 | approx 87.1 +/- 2.5 |
| hit_40hz mean_rate [200, 2000) at 303.5 pA | 40.0 Hz at 303.34 pA | 40.0 (72 / 1.8 s) | between 38 and 42 |
| hit_40hz accepted currents (0.5 pA grid) | | 293.0 to 314.0 pA; 290 gives 37.22 Hz, 315 gives 42.22 Hz | |
| wrong engine (v_th = -45) | | amplitude_vs_rate: v_max -45.01, rate a 40.0; fi_points: no spike at 250 pA | both checkpoints fail |

Tolerance reasoning: counting spikes in a 0.8 s window quantizes the rate to 1.25 Hz; detecting the
threshold at step ends lengthens each interval by up to one step (rate error about f^2*dt: 0.3 Hz at
57 Hz, 1.3 Hz at 113 Hz). An engine with another documented event convention (for example a spike
stamped at the start of its step) differs by at most one step per interval, which these tolerances
cover. v_max bounds: the last pre-spike sample lies within (dv/dt)*dt of v_th (at most 0.25 mV at
800 pA), and pre-reset sampling could exceed v_th by the same amount; [-51, -49.5] covers both.

---

## 9. Tests

### 9.1 Test list and what each proves

Unit tests (inside the modules; 37):
- `format::tests` (4): `test_ops` (every Test op, undefined handling); `json_shapes` (exact JSON
  spellings `"v_max"`, `"first_spike_time"`, `{"op":"undefined"}`, `{"type":"narrative",..}`,
  `{"kind":"choice",..}`); `unknown_fields_rejected` (typos and unknown step types fail to parse);
  `run_plan_helpers` (`run_steps` = 1000 for 100 ms and 20000 for 2000 ms at dt 0.1; one
  `Command::Probe{a, v, [0]}`).
- `results::tests` (3): `frames_to_results` (Frame -> spikes and per-neuron traces, Ready ignored);
  `frames_errors` (unknown probe key, wrong vector length); `answer_json`.
- `metrics::tests` (5): neuron 0 spikes at 10, 20, 30, 45 ms, neuron 1 at 5 ms: count 4, rate 80 Hz,
  first spike 10 ms, CV 0.20203 over [0,50); over [15,50): 3 spikes, 85.714 Hz, first 20 ms, CV 0.2;
  [0,45) excludes 45. Population: 5 spikes, 50 Hz, first 5 ms, CV 0.20203; pop size 3 gives 33.333 Hz.
  v_max -49.5 over [0,0.25), -65 over [0.25,1), undefined over [5,6), NoProbe errors; BadWindow,
  NeuronOutOfRange.
- `validate::tests` (16): `mini_is_valid`; `duplicate_step_id` (L302); `changeable_must_be_visible`
  (L309); `checkpoint_must_be_frozen` (L330); `window_within_run` (L315, cleared by `run_ms`);
  `v_max_needs_probe` (L316); `teaching_rules` (L007, L005, L006, L322); `expect_must_be_changeable_and_in_range`
  (L326, L325); `choice_index` (L321, L320); `unknown_component_listing` (L104); `lesson_level_rules`
  (L001-L004, L008, L009); `network_rules` (L101-L103, L108); `projection_rules` (L105-L107, L110,
  L111; a valid projection passes); `record_rules` (L201-L205); `ir_rules` (valid IR passes; L401-L407);
  `error_display` (`[L302] step p: duplicate step id` in both Display forms).
- `check::tests` (9): numeric grading (-55 +/- 1: -55.8 and -54.0 pass, -53.9 fails) and choice
  grading; all-good passes; a wrong prediction does not block; a missing run blocks; a tampered setup
  (120 instead of 100) fails with the measured value reported; manipulation fails on the wrong value
  (250 vs 300) and on the right value with zero spikes; an out-of-range control (600 > 500) fails;
  wrong physics (steady state -60) fails; an empty reflection is Missing but not blocking.

Integration tests, Phase A (`tests/suite`, 15):
- `lesson1.rs` (12): `bnss_primitives_match_vectors` (bn_exp bits for 0, -0.005, -1, 1, -10 and the
  round_ties_away vectors of refengine 3.2); `standin_matches_refengine_lif_goldens` (refengine A2
  probe values at samples 0, 199, 1999 as f32; A4 spike counts, first spike steps and constant ISIs
  at 190, 250, 1000 pA; no spike at 150 and 187.5 pA); `lesson1_parses_and_validates` (id, components,
  the 13 step ids and kinds in order); `lesson1_validates_against_handbuilt_lif_ir`;
  `lesson1_ir_check_catches_errors` (L402, L403, L404); `lesson1_passes_with_standin` (every condition
  and every prediction passes); `lesson1_expected_values` (the grid column of section 8.2);
  `lesson1_fails_with_wrong_threshold` (v_th -45: amplitude_vs_rate and fi_points fail);
  `lesson1_challenge_bounds` (290 fails, 303.5 passes, 315 fails); `lesson_roundtrip_json`;
  `lesson1_run_plan` (2000, 10000, 20000 steps; two probe commands); `lesson1_malformed_variants`
  (12 mutated copies of the lesson JSON: 3 parse errors and the codes L001, L007, L302, L330, L315,
  L202, L322, L326, L321).
- `lint.rs` (3): `components_directory_is_exact` (exactly the five `.bn` files);
  `components_text_lint` (ASCII, no backslash, ends with `}` and a newline, balanced quotes per line,
  no quotes in comments, every param/state line carries exactly one doc string, balanced braces, one
  component, exactly one one/paragraph/derivation/grounding/status, at least 5 refs, 3 misconceptions,
  3 experiments, a ladder neighbour, the right status label); `component_interfaces_are_exact` (the
  `component`, header, solver, param, state, port, ODE and event lines of all five files equal the
  section 3.6 tables after whitespace normalisation).

Integration tests, Phase B (`tests/suite/dsl.rs`, 10):
- `components_compile_with_expected_warnings`: every file compiles with `bionet_dsl::compile`
  (completeness required) with exactly the warnings of section 3.6 (code and message), no incomplete
  field, `validate_ir` clean, id `bionet.<stem>`.
- `lif_ir_matches_ref_fixture`, `poisson_ir_matches_ref_fixture`, `exp_cond_ir_matches_ref_fixture`,
  `exp_cond_stdp_ir_matches_ref_fixture`: section 3.6 field by field against `bionet_ref::builtin`.
  The D3/D4 differences (`state w`, `post` port) are accepted in both the old and the aligned fixture
  form, because the refengine plan is aligning its fixtures to the library (NEEDS L4, L5).
- `surrogate_lif_ir_shape`: section 3.6, the `surrogate_lif` paragraph (including: no non-Spikes
  out-port).
- `library_irs_drive_bionet_ref_like_fixtures`: the refengine golden network G2 (all four builtins)
  built from the library IRs has no build warnings and gives the same spike record, `spikes_hash` and
  `state_hash` after 2000 steps as the same network built from `bionet_ref::builtin::all()`.
- `lesson1_validates_against_compiled_lif`; `handbuilt_lif_ir_equals_compiled_lif` (the Phase A
  hand-built IR is exactly the compiled one without doc strings).
- `lesson1_passes_on_bionet_ref`: every run of lesson 1 on `bionet-ref` with the compiled IRs passes,
  and the recorded results equal the stand-in's exactly.

Totals: Phase A 52 tests (37 unit + 15 integration); Phase B 62. Verify the count of `#[test]` lines
with `grep -c '#\[test\]' crates/bionet-lesson/src/*.rs crates/bionet-lesson/tests/suite/*.rs`
(expected per file: format 4, results 3, metrics 5, validate 16, check 9, common 0, lesson1 12,
lint 3, dsl 10, main 0).

### 9.2 `crates/bionet-lesson/tests/suite/main.rs`

````rust
//! Integration suite of lane `library` (one test binary): lesson files and component files.
//! Phase B (docs/plans/library.md section 11) adds the line `mod dsl;` below.
mod common;
mod lesson1;
mod lint;
````

### 9.3 `crates/bionet-lesson/tests/suite/common.rs`

````rust
//! Shared helpers for the integration suite: file access, a BNSS-1 stand-in engine for single
//! bionet.lif populations, the simulated learner, and a hand-built copy of the bionet.lif IR.
use bionet_core::ir::{
    BinOp, ComponentIr, Cond, Didactic, Differentiable, Effect, EventRule, Expr, Kind, Ode, ParamDecl, PortDecl, Solver,
    StateDecl, Trigger,
};
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use bionet_lesson::*;
use bionet_proto::{Event, NetworkSpec};
use std::path::PathBuf;

/// Repository root (this file is crates/bionet-lesson/tests/suite/common.rs).
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

pub fn lesson1() -> Lesson {
    match Lesson::from_json(&read("lessons/01_lif/lesson.json")) {
        Ok(l) => l,
        Err(e) => panic!("{e}"),
    }
}

pub fn codes(errs: &[LessonError]) -> Vec<&'static str> {
    errs.iter().map(|e| e.code).collect()
}

pub fn q(pop: &str, metric: Metric, a: f64, b: f64) -> MetricQuery {
    MetricQuery { metric, pop: pop.into(), neurons: None, window: Window { t_start_ms: a, t_end_ms: b }, state: None }
}

/// BNSS-1 `round_ties_away` (docs/plans/refengine.md section 3.1).
pub fn round_ties_away(x: f64) -> i64 {
    let a = if x < 0.0 { -x } else { x };
    let mut t = a as i64;
    let fr = a - (t as f64);
    if fr >= 0.5 {
        t += 1;
    }
    if x < 0.0 {
        -t
    } else {
        t
    }
}

/// BNSS-1 `bn_exp` (docs/plans/refengine.md section 3.2), so the stand-in is bit-exact with the engines.
pub fn bn_exp(x: f64) -> f64 {
    assert!((-700.0..=700.0).contains(&x), "bn_exp argument {x} outside [-700, 700]");
    const C: [u64; 14] = [
        0x3FF0000000000000,
        0x3FF0000000000000,
        0x3FE0000000000000,
        0x3FC5555555555555,
        0x3FA5555555555555,
        0x3F81111111111111,
        0x3F56C16C16C16C17,
        0x3F2A01A01A01A01A,
        0x3EFA01A01A01A01A,
        0x3EC71DE3A556C734,
        0x3E927E4FB7789F5C,
        0x3E5AE64567F544E4,
        0x3E21EED8EFF8D898,
        0x3DE6124613A86D09,
    ];
    let log2e = f64::from_bits(0x3FF71547652B82FE);
    let ln2_hi = f64::from_bits(0x3FE62E42FEE00000);
    let ln2_lo = f64::from_bits(0x3DEA39EF35793C76);
    let k = round_ties_away(x * log2e);
    let kf = k as f64;
    let r = (x - kf * ln2_hi) - kf * ln2_lo;
    let mut p = f64::from_bits(C[13]);
    for c in C[..13].iter().rev() {
        p = p * r + f64::from_bits(*c);
    }
    p * f64::from_bits(((k + 1023) as u64) << 52)
}

/// Stand-in engine for Phase A: BNSS-1 step S2 (docs/plans/refengine.md section 3.8) for networks made
/// only of `bionet.lif` populations without projections, with probes on state `v`. It emits one
/// `Event::Frame` per step exactly as an engine does (step k = n + 1, t_ms = k*dt, silent populations
/// omitted, probe key "<pop>.<state>", values as f32 at the end of the step). `v_th_override`
/// simulates a broken engine.
pub fn standin_frames(net: &NetworkSpec, probes: &[ProbeSpec], steps: u64, v_th_override: Option<f64>) -> Vec<Event> {
    struct Lif {
        v: Vec<f64>,
        refr: Vec<u32>,
        p_m: f64,
        rm: f64,
        n_ref: u32,
        v_rest: f64,
        v_reset: f64,
        v_th: f64,
        i_e: f64,
    }
    assert!(net.projs.is_empty(), "the stand-in engine has no projections");
    let dt = net.dt_ms;
    let mut pops: Vec<Lif> = net
        .pops
        .iter()
        .map(|pop| {
            assert_eq!(pop.component, "bionet.lif", "the stand-in engine simulates bionet.lif only");
            let p = |name: &str, default: f64| pop.params.iter().find(|(k, _)| k == name).map_or(default, |(_, v)| *v);
            let (tau_m, c_m, t_ref, v_rest) = (p("tau_m", 20.0), p("c_m", 250.0), p("t_ref", 2.0), p("v_rest", -65.0));
            Lif {
                v: vec![v_rest; pop.size as usize],
                refr: vec![0; pop.size as usize],
                p_m: bn_exp(-(dt / tau_m)),
                rm: tau_m / c_m,
                n_ref: round_ties_away(t_ref / dt) as u32,
                v_rest,
                v_reset: p("v_reset", -70.0),
                v_th: v_th_override.unwrap_or(p("v_th", -50.0)),
                i_e: p("i_e", 0.0),
            }
        })
        .collect();
    let mut frames = Vec::with_capacity(steps as usize);
    for n in 0..steps {
        let mut spikes = Vec::new();
        for (spec, c) in net.pops.iter().zip(pops.iter_mut()) {
            let (p_m, rm, n_ref, v_rest, v_reset, v_th, i_e) = (c.p_m, c.rm, c.n_ref, c.v_rest, c.v_reset, c.v_th, c.i_e);
            let mut fired = Vec::new();
            for (j, (v, refr)) in c.v.iter_mut().zip(c.refr.iter_mut()).enumerate() {
                if *refr > 0 {
                    *refr -= 1;
                    *v = v_reset;
                } else {
                    // BNSS-1 computes i_tot = i_syn + i_e with i_syn = 0.0 here, which equals i_e exactly.
                    let v_inf = v_rest + i_e * rm;
                    *v = v_inf + (*v - v_inf) * p_m;
                    if *v >= v_th {
                        *v = v_reset;
                        *refr = n_ref;
                        fired.push(j as u32);
                    }
                }
            }
            if !fired.is_empty() {
                spikes.push((spec.id.clone(), fired));
            }
        }
        let values = probes
            .iter()
            .map(|pr| {
                assert_eq!(pr.state, "v", "the stand-in engine probes state v only");
                let k = net.pops.iter().position(|s| s.id == pr.pop).expect("probe population");
                (format!("{}.{}", pr.pop, pr.state), pr.neurons.iter().map(|&i| pops[k].v[i as usize] as f32).collect())
            })
            .collect();
        let step = n + 1;
        frames.push(Event::Frame { step, t_ms: step as f64 * dt, spikes, probes: values });
    }
    frames
}

/// One run of `step` on the stand-in engine, converted through `SimResults::from_frames`.
pub fn run_standin(lesson: &Lesson, step: &Step, overrides: &[ParamSet], v_th_override: Option<f64>) -> SimResults {
    let net = lesson.network_for_step(step, overrides);
    let frames = standin_frames(&net, &lesson.record.probes, lesson.run_steps(step), v_th_override);
    SimResults::from_frames(&frames, &lesson.record.probes, Lesson::flatten_params(&net), lesson.run_ms(step))
        .expect("frames match the probes")
}

/// The simulated learner's parameter changes: the guided values, and a correct challenge solution.
pub fn learner_overrides(step: &Step) -> Vec<ParamSet> {
    match &step.body {
        StepBody::Manipulation { expect_params, .. } => expect_params
            .iter()
            .map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value })
            .collect(),
        StepBody::Challenge { .. } if step.id == "hit_40hz" => {
            vec![ParamSet { pop: "cell_a".into(), name: "i_e".into(), value: 303.5 }]
        }
        StepBody::Challenge { .. } => panic!("no solution for challenge {}", step.id),
        _ => vec![],
    }
}

pub fn correct_answer(a: &Answer) -> LearnerAnswer {
    match a {
        Answer::Numeric { value, .. } => LearnerAnswer::Numeric(*value),
        Answer::Choice { correct, .. } => LearnerAnswer::Choice(*correct),
    }
}

/// A complete, correct learner: every run step (and every prediction with `observe`) is run with
/// `run`, every prediction gets the correct answer, every reflection a short text.
pub fn simulate_lesson(lesson: &Lesson, run: &dyn Fn(&Step, &[ParamSet]) -> SimResults) -> LessonResults {
    let mut res = LessonResults::default();
    for s in &lesson.steps {
        let has_observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty());
        if s.body.needs_run() || has_observe {
            res.runs.insert(s.id.clone(), run(s, &learner_overrides(s)));
        }
        match &s.body {
            StepBody::Prediction { answer, .. } => {
                res.answers.insert(s.id.clone(), correct_answer(answer));
            }
            StepBody::Reflection { .. } => {
                res.answers.insert(s.id.clone(), LearnerAnswer::Text("rate, not size".into()));
            }
            _ => {}
        }
    }
    res
}

/// Hand-built copy of the IR that components/lif.bn must compile to (docs/plans/library.md 3.6),
/// without doc strings and didactic text. Phase B checks it against the real compiler output.
pub fn lif_ir() -> ComponentIr {
    let p = |name: &str, dim: Dim, unit: &str, default: f64, min: f64, max: f64| ParamDecl {
        name: name.into(),
        dim,
        unit_label: unit.into(),
        default,
        min: Some(min),
        max: Some(max),
        live: true,
        doc: String::new(),
    };
    let var = |s: &str| Expr::Var(s.into());
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    ComponentIr {
        id: "bionet.lif".into(),
        name: "lif".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 4,
        params: vec![
            p("tau_m", Dim::TIME, "ms", 20.0, 1.0, 200.0),
            p("c_m", Dim::CAPACITANCE, "pF", 250.0, 1.0, 10000.0),
            p("v_rest", Dim::VOLTAGE, "mV", -65.0, -100.0, 0.0),
            p("v_reset", Dim::VOLTAGE, "mV", -70.0, -100.0, 0.0),
            p("v_th", Dim::VOLTAGE, "mV", -50.0, -100.0, 20.0),
            p("t_ref", Dim::TIME, "ms", 2.0, 0.0, 50.0),
            p("i_e", Dim::CURRENT, "pA", 0.0, -5000.0, 5000.0),
        ],
        states: vec![StateDecl { name: "v".into(), dim: Dim::VOLTAGE, unit_label: "mV".into(), init: var("v_rest"), doc: String::new() }],
        ports: vec![
            PortDecl { name: "i_syn".into(), dir: PortDir::In, ty: PortType::Current },
            PortDecl { name: "spikes".into(), dir: PortDir::Out, ty: PortType::Spikes },
        ],
        odes: vec![Ode {
            state: "v".into(),
            rhs: bin(
                BinOp::Add,
                bin(BinOp::Div, bin(BinOp::Sub, var("v_rest"), var("v")), var("tau_m")),
                bin(BinOp::Div, bin(BinOp::Add, var("i_syn"), var("i_e")), var("c_m")),
            ),
        }],
        solver: Solver::ExactLinear,
        max_dt_ms: 0.5,
        events: vec![EventRule {
            trigger: Trigger::When(Cond::Ge(var("v"), var("v_th"))),
            effects: vec![
                Effect::Assign { state: "v".into(), value: var("v_reset") },
                Effect::Emit { port: "spikes".into() },
                Effect::Refractory { duration: var("t_ref") },
            ],
        }],
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}
````

### 9.4 `crates/bionet-lesson/tests/suite/lesson1.rs`

````rust
//! Lesson 1: parsing, validation, IR checks, and grading against the BNSS-1 stand-in engine.
use crate::common::*;
use bionet_lesson::*;
use bionet_proto::{Command, Event, NetworkSpec, PopSpec};
use serde_json::{json, Value};

fn standin(lesson: &Lesson, v_th_override: Option<f64>) -> LessonResults {
    simulate_lesson(lesson, &|s: &Step, o: &[ParamSet]| run_standin(lesson, s, o, v_th_override))
}

fn one_lif(i_e: f64, v_th: f64) -> NetworkSpec {
    NetworkSpec {
        dt_ms: 0.1,
        seed: 1,
        pops: vec![PopSpec {
            id: "n".into(),
            size: 1,
            component: "bionet.lif".into(),
            params: vec![("i_e".into(), i_e), ("v_th".into(), v_th)],
        }],
        projs: vec![],
    }
}

/// 0-based BNSS step indices of the steps in which population "n" spiked.
fn spike_steps(frames: &[Event]) -> Vec<u64> {
    frames
        .iter()
        .filter_map(|f| match f {
            Event::Frame { step, spikes, .. } if !spikes.is_empty() => Some(step - 1),
            _ => None,
        })
        .collect()
}

#[test]
fn bnss_primitives_match_vectors() {
    assert_eq!(bn_exp(0.0).to_bits(), 0x3FF0000000000000);
    assert_eq!(bn_exp(-0.005).to_bits(), 0x3FEFD7246927D28B);
    assert_eq!(bn_exp(-1.0).to_bits(), 0x3FD78B56362CEF38);
    assert_eq!(bn_exp(1.0).to_bits(), 0x4005BF0A8B14576A);
    assert_eq!(bn_exp(-10.0).to_bits(), 0x3F07CD79B5647C9A);
    for (x, want) in [(0.0, 0), (0.49999999999999994, 0), (0.5, 1), (1.5, 2), (2.5, 3), (-0.5, -1), (-2.5, -3), (19.999999999999996, 20)] {
        assert_eq!(round_ties_away(x), want, "round_ties_away({x})");
    }
}

#[test]
fn standin_matches_refengine_lif_goldens() {
    let probes = vec![ProbeSpec { pop: "n".into(), state: "v".into(), neurons: vec![0] }];
    // refengine test A2: subthreshold step response at 100 pA (threshold moved out of reach).
    let frames = standin_frames(&one_lif(100.0, 0.0), &probes, 2000, None);
    let v = |k: usize| match &frames[k] {
        Event::Frame { probes, .. } => probes[0].1[0],
        _ => unreachable!(),
    };
    assert_eq!(v(0), -64.96009983354146_f64 as f32);
    assert_eq!(v(199), -59.943035529371535_f64 as f32);
    assert_eq!(v(1999), -57.00036319943809_f64 as f32);
    // refengine test A4: (current pA, spikes in 1 s, first spike step, interspike interval in steps).
    for (i_e, count, first, isi) in [(190.0, 10usize, 866u64, 944u64), (250.0, 29, 277, 342), (1000.0, 135, 41, 74)] {
        let steps = spike_steps(&standin_frames(&one_lif(i_e, -50.0), &probes, 10000, None));
        assert_eq!(steps.len(), count, "I = {i_e}");
        assert_eq!(steps[0], first, "I = {i_e}");
        assert!(steps.windows(2).all(|w| w[1] - w[0] == isi), "I = {i_e}: {steps:?}");
    }
    for i_e in [150.0, 187.5] {
        assert!(spike_steps(&standin_frames(&one_lif(i_e, -50.0), &probes, 10000, None)).is_empty(), "I = {i_e}");
    }
}

#[test]
fn lesson1_parses_and_validates() {
    let l = lesson1();
    assert_eq!(l.id, "bionet.lesson.01_lif");
    assert_eq!(l.components, ["bionet.lif"]);
    let ids: Vec<&str> = l.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "intro",
            "predict_steady",
            "observe_rc",
            "bigger_cell",
            "threshold",
            "predict_rheobase",
            "rheobase_test",
            "predict_double",
            "amplitude_vs_rate",
            "predict_first_spike",
            "fi_points",
            "hit_40hz",
            "reflect"
        ]
    );
    let kinds: Vec<&str> = l.steps.iter().map(|s| s.body.kind()).collect();
    assert_eq!(
        kinds,
        [
            "narrative",
            "prediction",
            "checkpoint",
            "manipulation",
            "narrative",
            "prediction",
            "manipulation",
            "prediction",
            "checkpoint",
            "prediction",
            "checkpoint",
            "challenge",
            "reflection"
        ]
    );
}

#[test]
fn lesson1_validates_against_handbuilt_lif_ir() {
    let errs = validate_with_components(&lesson1(), &[lif_ir()]);
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn lesson1_ir_check_catches_errors() {
    let mut l = lesson1();
    l.steps[3].controls.changeable[0].name = "capacitance".into();
    assert!(codes(&validate_with_components(&l, &[lif_ir()])).contains(&"L402"));
    let mut l = lesson1();
    for (k, v) in &mut l.network.pops[0].params {
        if k.as_str() == "c_m" {
            *v = 20000.0;
        }
    }
    assert!(codes(&validate_with_components(&l, &[lif_ir()])).contains(&"L403"));
    let mut ir = lif_ir();
    for p in &mut ir.params {
        if p.name == "i_e" {
            p.live = false;
        }
    }
    assert!(codes(&validate_with_components(&lesson1(), &[ir])).contains(&"L404"));
}

#[test]
fn lesson1_passes_with_standin() {
    let l = lesson1();
    let rep = check(&l, &standin(&l, None));
    for s in &rep.steps {
        for c in &s.conditions {
            assert!(c.passed, "step {}: {} measured {:?} error {:?}", s.step_id, c.description, c.measured, c.error);
        }
    }
    assert!(rep.passed);
    for s in rep.steps.iter().filter(|s| s.kind == "prediction") {
        assert_eq!(s.outcome, Outcome::Passed, "prediction {}", s.step_id);
    }
}

#[test]
fn lesson1_expected_values() {
    // Pins the BNSS-1 grid values of docs/plans/library.md section 8.2 (dt = 0.1 ms).
    let l = lesson1();
    let res = standin(&l, None);
    let get = |step: &str, pop: &str, m: Metric, a: f64, b: f64| evaluate(&q(pop, m, a, b), &res.runs[step], 1).unwrap();
    let near = |x: Option<f64>, want: f64, tol: f64| {
        let x = x.expect("metric undefined");
        assert!((x - want).abs() <= tol, "got {x}, want {want} +/- {tol}");
    };
    near(get("observe_rc", "cell_a", Metric::VMax, 0.0, 20.05), -59.94304, 1e-4);
    near(get("observe_rc", "cell_a", Metric::VMax, 100.0, 200.0), -57.00037, 1e-4);
    near(get("bigger_cell", "cell_a", Metric::VMax, 100.0, 200.0), -61.00018, 1e-4);
    near(get("bigger_cell", "cell_a", Metric::VMax, 0.0, 20.05), -62.47152, 1e-4);
    near(get("rheobase_test", "cell_a", Metric::VMax, 500.0, 1000.0), -51.0, 1e-4);
    near(get("rheobase_test", "cell_a", Metric::SpikeCount, 0.0, 1000.0), 0.0, 0.0);
    near(get("rheobase_test", "cell_b", Metric::FirstSpikeTime, 0.0, 1000.0), 55.5, 1e-9);
    near(get("rheobase_test", "cell_b", Metric::SpikeCount, 0.0, 1000.0), 16.0, 0.0);
    near(get("amplitude_vs_rate", "cell_a", Metric::MeanRate, 200.0, 1000.0), 57.5, 1e-9);
    near(get("amplitude_vs_rate", "cell_b", Metric::MeanRate, 200.0, 1000.0), 112.5, 1e-9);
    near(get("amplitude_vs_rate", "cell_a", Metric::VMax, 200.0, 1000.0), -50.04604, 1e-4);
    near(get("amplitude_vs_rate", "cell_b", Metric::VMax, 200.0, 1000.0), -50.11215, 1e-4);
    near(get("fi_points", "cell_a", Metric::FirstSpikeTime, 0.0, 1000.0), 27.8, 1e-9);
    near(get("fi_points", "cell_b", Metric::FirstSpikeTime, 0.0, 1000.0), 7.5, 1e-9);
    near(get("fi_points", "cell_a", Metric::MeanRate, 200.0, 1000.0), 28.75, 1e-9);
    near(get("fi_points", "cell_b", Metric::MeanRate, 200.0, 1000.0), 87.5, 1e-9);
    near(get("hit_40hz", "cell_a", Metric::MeanRate, 200.0, 2000.0), 40.0, 1e-9);
}

#[test]
fn lesson1_fails_with_wrong_threshold() {
    // An engine with the wrong threshold (-45 mV) must fail the spike checkpoints.
    let l = lesson1();
    let rep = check(&l, &standin(&l, Some(-45.0)));
    assert!(!rep.passed);
    let failed: Vec<&str> = rep.steps.iter().filter(|s| s.outcome == Outcome::Failed).map(|s| s.step_id.as_str()).collect();
    assert!(failed.contains(&"amplitude_vs_rate"), "{failed:?}");
    assert!(failed.contains(&"fi_points"), "{failed:?}");
}

#[test]
fn lesson1_challenge_bounds() {
    // 290 pA (37.2 Hz) must fail, 303.5 pA (40.0 Hz) must pass, 315 pA (42.2 Hz) must fail.
    let l = lesson1();
    let step = l.step("hit_40hz").unwrap();
    for (i_e, ok) in [(290.0, false), (303.5, true), (315.0, false)] {
        let overrides = [ParamSet { pop: "cell_a".into(), name: "i_e".into(), value: i_e }];
        let mut res = LessonResults::default();
        res.runs.insert("hit_40hz".into(), run_standin(&l, step, &overrides, None));
        let rep = check(&l, &res);
        let s = rep.steps.iter().find(|s| s.step_id == "hit_40hz").unwrap();
        assert_eq!(s.outcome == Outcome::Passed, ok, "i_e = {i_e}: {:?}", s.conditions);
    }
}

#[test]
fn lesson_roundtrip_json() {
    let l = lesson1();
    let text = serde_json::to_string_pretty(&l).unwrap();
    let back = Lesson::from_json(&text).unwrap();
    assert_eq!(back.steps, l.steps);
    assert_eq!(back.misconception, l.misconception);
    assert_eq!(back.record, l.record);
}

#[test]
fn lesson1_run_plan() {
    let l = lesson1();
    assert_eq!(l.run_steps(l.step("observe_rc").unwrap()), 2000);
    assert_eq!(l.run_steps(l.step("rheobase_test").unwrap()), 10000);
    assert_eq!(l.run_steps(l.step("hit_40hz").unwrap()), 20000);
    let cmds = l.probe_commands();
    assert_eq!(cmds.len(), 2);
    assert!(matches!(&cmds[1], Command::Probe { pop, state, neurons } if pop == "cell_b" && state == "v" && neurons.as_slice() == [0]));
}

type Mutation = fn(&mut Value);

#[test]
fn lesson1_malformed_variants() {
    let base: Value = serde_json::from_str(&read("lessons/01_lif/lesson.json")).unwrap();
    assert!(Lesson::from_json(&base.to_string()).is_ok());
    // (what, mutation, expected code; None = JSON parse error)
    let cases: [(&str, Mutation, Option<&str>); 12] = [
        ("unknown top-level field", |v: &mut Value| v["extra"] = json!(1), None),
        ("unknown step type", |v: &mut Value| v["steps"][0]["body"]["type"] = json!("lecture"), None),
        ("misspelled condition field", |v: &mut Value| v["steps"][2]["body"]["conditions"][0]["tset"] = json!({"op": "le", "value": 0.0}), None),
        ("schema 2", |v: &mut Value| v["schema"] = json!(2), Some("L001")),
        (
            "no reflection",
            |v: &mut Value| {
                v["steps"].as_array_mut().unwrap().pop();
            },
            Some("L007"),
        ),
        ("duplicate step id", |v: &mut Value| v["steps"][2]["id"] = json!("predict_steady"), Some("L302")),
        (
            "checkpoint with a changeable parameter",
            |v: &mut Value| {
                v["steps"][2]["controls"]["changeable"] = json!([{"pop": "cell_a", "name": "i_e", "min": 0.0, "max": 500.0, "step": 10.0}])
            },
            Some("L330"),
        ),
        ("window past the run end", |v: &mut Value| v["steps"][2]["body"]["conditions"][1]["query"]["window"]["t_end_ms"] = json!(300.0), Some("L315")),
        ("probe on an unknown population", |v: &mut Value| v["record"]["probes"][0]["pop"] = json!("cell_c"), Some("L202")),
        (
            "prediction as the last step",
            |v: &mut Value| {
                let steps = v["steps"].as_array_mut().unwrap();
                let p = steps.remove(9);
                steps.push(p);
            },
            Some("L322"),
        ),
        ("expected value outside the control range", |v: &mut Value| v["steps"][6]["body"]["expect_params"][0]["value"] = json!(600.0), Some("L326")),
        ("choice index out of range", |v: &mut Value| v["steps"][7]["body"]["answer"]["correct"] = json!(4), Some("L321")),
    ];
    for (what, mutate, want) in cases {
        let mut v = base.clone();
        mutate(&mut v);
        match (Lesson::from_json(&v.to_string()), want) {
            (Err(LessonLoadError::Json(_)), None) => {}
            (Err(LessonLoadError::Invalid(errs)), Some(code)) => {
                assert!(errs.iter().any(|e| e.code == code), "{what}: want {code}, got {errs:#?}");
            }
            (Ok(_), _) => panic!("{what}: accepted"),
            (Err(e), want) => panic!("{what}: want {want:?}, got {e}"),
        }
    }
}
````

### 9.5 `crates/bionet-lesson/tests/suite/lint.rs`

````rust
//! Dependency-free lint of the component files: text hygiene, didactic completeness counts, and the
//! exact interface lines of docs/plans/library.md section 3.6.
use crate::common::*;

/// Sorted file stems; components/ must contain exactly these files (plus the .bn extension).
const STEMS: [&str; 5] = ["exp_cond", "exp_cond_stdp", "lif", "poisson", "surrogate_lif"];

fn text(stem: &str) -> String {
    read(&format!("components/{stem}.bn"))
}

/// Whitespace-normalised line.
fn squash(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whitespace-normalised part of a line before its first double quote (drops the doc string).
fn head(line: &str) -> String {
    squash(line.split('"').next().unwrap_or(""))
}

/// Trimmed lines starting with `prefix`, each normalised with `f`.
fn lines_with(text: &str, prefix: &str, f: fn(&str) -> String) -> Vec<String> {
    text.lines().map(str::trim).filter(|l| l.starts_with(prefix)).map(f).collect()
}

struct Iface {
    stem: &'static str,
    kind: &'static str,
    header: &'static str,
    solver: &'static str,
    params: &'static [&'static str],
    states: &'static [&'static str],
    ports: &'static [&'static str],
    odes: &'static [&'static str],
    events: &'static [&'static str],
}

const SYN_PORTS: &[&str] = &["port in pre : Spikes;", "port in v_post : Voltage;", "port out i_syn : Current;"];
const NEURON_PORTS: &[&str] = &["port in i_syn : Current;", "port out spikes : Spikes;"];
const LIF_ODE: &[&str] = &["d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m;"];

const IFACES: [Iface; 5] = [
    Iface {
        stem: "lif",
        kind: "neuron",
        header: "id \"bionet.lif\"; version \"0.1.0\"; rung 4; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_m : ms = 20 [1 .. 200] live",
            "param c_m : pF = 250 [1 .. 10000] live",
            "param v_rest : mV = -65 [-100 .. 0] live",
            "param v_reset : mV = -70 [-100 .. 0] live",
            "param v_th : mV = -50 [-100 .. 20] live",
            "param t_ref : ms = 2 [0 .. 50] live",
            "param i_e : pA = 0 [-5000 .. 5000] live",
        ],
        states: &["state v : mV = v_rest"],
        ports: NEURON_PORTS,
        odes: LIF_ODE,
        events: &["on when v >= v_th { v = v_reset; emit spikes; refractory t_ref; }"],
    },
    Iface {
        stem: "poisson",
        kind: "input",
        header: "id \"bionet.poisson\"; version \"0.1.0\"; rung 1; differentiable none;",
        solver: "solver exact_linear; max_dt 1 ms;",
        params: &["param rate : 1/ms = 0.01 [0 .. 1] live"],
        states: &[],
        ports: &["port out spikes : Spikes;"],
        odes: &[],
        events: &[],
    },
    Iface {
        stem: "exp_cond",
        kind: "synapse",
        header: "id \"bionet.exp_cond\"; version \"0.1.0\"; rung 3; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &["param tau_syn : ms = 5 [0.1 .. 100] live", "param e_rev : mV = 0 [-100 .. 50] live"],
        states: &["state g : nS = 0 nS", "state w : nS = 0 nS"],
        ports: SYN_PORTS,
        odes: &["d(g)/dt = -g/tau_syn;"],
        events: &["on pre { g += w; }"],
    },
    Iface {
        stem: "exp_cond_stdp",
        kind: "synapse",
        header: "id \"bionet.exp_cond_stdp\"; version \"0.1.0\"; rung 4; differentiable none;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_syn : ms = 5 [0.1 .. 100] live",
            "param e_rev : mV = 0 [-100 .. 50] live",
            "param tau_plus : ms = 20 [1 .. 200] live",
            "param tau_minus : ms = 20 [1 .. 200] live",
            "param a_plus : nS = 0.01 [0 .. 1] live",
            "param a_minus : nS = 0.012 [0 .. 1] live",
            "param w_min : nS = 0 [0 .. 100] live",
            "param w_max : nS = 5 [0 .. 100] live",
        ],
        states: &["state g : nS = 0 nS", "state w : nS = 0 nS", "state x_pre : 1 = 0", "state y_post : 1 = 0"],
        ports: SYN_PORTS,
        odes: &["d(g)/dt = -g/tau_syn;", "d(x_pre)/dt = -x_pre/tau_plus;", "d(y_post)/dt = -y_post/tau_minus;"],
        events: &[
            "on pre { g += w; w = clamp(w - a_minus * y_post, w_min, w_max); x_pre += 1; }",
            "on post { w = clamp(w + a_plus * x_pre, w_min, w_max); y_post += 1; }",
        ],
    },
    Iface {
        stem: "surrogate_lif",
        kind: "neuron",
        header: "id \"bionet.surrogate_lif\"; version \"0.1.0\"; rung 5; differentiable surrogate;",
        solver: "solver exact_linear; max_dt 0.5 ms;",
        params: &[
            "param tau_m : ms = 20 [1 .. 200] live",
            "param c_m : pF = 250 [1 .. 10000] live",
            "param v_rest : mV = -65 [-100 .. 0] live",
            "param v_reset : mV = -70 [-100 .. 0] live",
            "param v_th : mV = -50 [-100 .. 20] live",
            "param i_e : pA = 0 [-5000 .. 5000] live",
            "param sg_width : mV = 1 [0.01 .. 20] live",
        ],
        states: &["state v : mV = v_rest"],
        ports: NEURON_PORTS,
        odes: LIF_ODE,
        events: &["on when v >= v_th { v = v_reset; emit spikes; }"],
    },
];

#[test]
fn components_directory_is_exact() {
    let mut names: Vec<String> = std::fs::read_dir(repo().join("components"))
        .expect("components/ directory")
        .map(|e| e.expect("directory entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    let want: Vec<String> = STEMS.iter().map(|s| format!("{s}.bn")).collect();
    assert_eq!(names, want, "components/ must contain exactly the five library files (delete stale files)");
}

#[test]
fn components_text_lint() {
    for stem in STEMS {
        let t = text(stem);
        let name = format!("{stem}.bn");
        assert!(t.is_ascii(), "{name}: non-ASCII character");
        assert!(!t.contains('\\'), "{name}: backslash");
        assert!(t.ends_with("}\n"), "{name}: must end with the closing brace and one newline");
        for (k, line) in t.lines().enumerate() {
            assert_eq!(line.matches('"').count() % 2, 0, "{name}:{}: unbalanced quotes", k + 1);
            if line.trim_start().starts_with("//") {
                assert!(!line.contains('"'), "{name}:{}: no double quotes in comments", k + 1);
            }
        }
        for line in t.lines().map(str::trim) {
            if line.starts_with("param ") || line.starts_with("state ") {
                assert!(line.ends_with("\";") && line.matches('"').count() == 2, "{name}: needs exactly one doc string: {line}");
            }
        }
        assert_eq!(t.matches('{').count(), t.matches('}').count(), "{name}: unbalanced braces");
        assert_eq!(t.lines().filter(|l| l.starts_with("component ")).count(), 1, "{name}: exactly one component");
        for key in ["one", "paragraph", "derivation", "grounding", "status"] {
            assert_eq!(t.matches(&format!("\n    {key} \"")).count(), 1, "{name}: need exactly one doc {key}");
        }
        for (key, min) in [("ref", 5), ("misconception", 3), ("experiment", 3)] {
            let n = t.matches(&format!("\n    {key} \"")).count();
            assert!(n >= min, "{name}: {n} doc {key} entries, need >= {min}");
        }
        assert!(t.contains("\n    simplifies \"") || t.contains("\n    elaborates \""), "{name}: no ladder neighbours");
        let status = if stem == "surrogate_lif" { "engineering trick" } else { "useful abstraction" };
        assert!(t.contains(&format!("\n    status \"{status}\";")), "{name}: status must be {status}");
    }
}

#[test]
fn component_interfaces_are_exact() {
    for i in &IFACES {
        let t = text(i.stem);
        let s = i.stem;
        assert_eq!(lines_with(&t, "component ", squash), [format!("component {s} : {} {{", i.kind)], "{s}: component line");
        assert_eq!(lines_with(&t, "id ", squash), [i.header], "{s}: header");
        assert_eq!(lines_with(&t, "solver ", squash), [i.solver], "{s}: solver line");
        assert_eq!(lines_with(&t, "param ", head), i.params, "{s}: params");
        assert_eq!(lines_with(&t, "state ", head), i.states, "{s}: states");
        assert_eq!(lines_with(&t, "port ", squash), i.ports, "{s}: ports");
        assert_eq!(lines_with(&t, "d(", squash), i.odes, "{s}: dynamics");
        assert_eq!(lines_with(&t, "on ", squash), i.events, "{s}: event rules");
    }
}
````

### 9.6 `crates/bionet-lesson/tests/suite/dsl.rs` (always written; compiled only in Phase B)

````rust
//! Phase B: compile components/*.bn with bionet-dsl, compare the builtin IRs with the bionet-ref
//! fixtures, and run lesson 1 on bionet-ref. Part of the suite only when main.rs has `mod dsl;`.
use crate::common::*;
use bionet_core::ir::{ComponentIr, Differentiable, Effect, Expr, Kind, Solver};
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use bionet_lesson::*;
use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};
use bionet_ref::{spikes_hash, ProbeId, RefEngine};

const FILES: [&str; 5] = ["lif.bn", "poisson.bn", "exp_cond.bn", "exp_cond_stdp.bn", "surrogate_lif.bn"];

fn compile_file(name: &str) -> bionet_dsl::Compiled {
    let src = read(&format!("components/{name}"));
    match bionet_dsl::compile(&src) {
        Ok(c) => c,
        Err(d) => panic!("{name} does not compile:\n{}", bionet_dsl::render_diagnostics(&src, name, &d)),
    }
}

/// The four builtin IRs compiled from the library, in `bionet_ref::builtin::all()` order.
fn builtin_irs() -> Vec<ComponentIr> {
    ["lif.bn", "poisson.bn", "exp_cond.bn", "exp_cond_stdp.bn"].iter().map(|f| compile_file(f).ir).collect()
}

fn strip_docs(ir: &ComponentIr) -> ComponentIr {
    let mut c = ir.clone();
    for p in &mut c.params {
        p.doc.clear();
    }
    for s in &mut c.states {
        s.doc.clear();
    }
    c.didactic = Default::default();
    c
}

fn state_core(ir: &ComponentIr) -> Vec<(String, Dim, Expr)> {
    ir.states.iter().map(|s| (s.name.clone(), s.dim, s.init.clone())).collect()
}

/// docs/plans/library.md section 3.6: every field the engines read, plus the documented odes and events.
fn assert_core_matches(lib: &ComponentIr, fix: &ComponentIr) {
    let id = &lib.id;
    assert_eq!(lib.id, fix.id);
    assert_eq!(lib.name, fix.name, "{id}: name");
    assert_eq!(lib.kind, fix.kind, "{id}: kind");
    assert_eq!(lib.version, fix.version, "{id}: version");
    assert_eq!(lib.rung, fix.rung, "{id}: rung");
    assert_eq!(lib.solver, fix.solver, "{id}: solver");
    assert_eq!(lib.max_dt_ms, fix.max_dt_ms, "{id}: max_dt_ms");
    assert_eq!(lib.differentiable, fix.differentiable, "{id}: differentiable");
    assert_eq!(lib.odes, fix.odes, "{id}: odes");
    assert_eq!(lib.events, fix.events, "{id}: events");
    assert_eq!(lib.params.len(), fix.params.len(), "{id}: number of params");
    for (a, b) in lib.params.iter().zip(&fix.params) {
        assert_eq!(
            (&a.name, a.dim, &a.unit_label, a.default, a.min, a.max, a.live),
            (&b.name, b.dim, &b.unit_label, b.default, b.min, b.max, b.live),
            "{id}: param {}",
            a.name
        );
    }
}

fn pop(id: &str, size: u32, component: &str, params: &[(&str, f64)]) -> PopSpec {
    PopSpec { id: id.into(), size, component: component.into(), params: params.iter().map(|(k, v)| (k.to_string(), *v)).collect() }
}

fn proj(id: &str, pre: &str, post: &str, synapse: &str, conn: Connectivity, weight: f64, delay_ms: f64) -> ProjSpec {
    ProjSpec { id: id.into(), pre: pre.into(), post: post.into(), synapse: synapse.into(), conn, weight, delay_ms, params: vec![] }
}

/// The refengine golden network G2 (docs/plans/refengine.md section 6, G); it uses all four builtins.
fn g2_spec() -> NetworkSpec {
    let mut inh_exc = proj("inh_exc", "inh", "exc", "bionet.exp_cond", Connectivity::FixedInDegree(3), 2.0, 0.8);
    inh_exc.params = vec![("e_rev".into(), -80.0), ("tau_syn".into(), 10.0)];
    NetworkSpec {
        dt_ms: 0.1,
        seed: 2026,
        pops: vec![
            pop("in", 20, "bionet.poisson", &[("rate", 0.05)]),
            pop("exc", 10, "bionet.lif", &[("i_e", 120.0)]),
            pop("inh", 5, "bionet.lif", &[("tau_m", 10.0), ("c_m", 100.0), ("i_e", 120.0)]),
        ],
        projs: vec![
            proj("in_exc", "in", "exc", "bionet.exp_cond_stdp", Connectivity::FixedProb(0.3), 2.0, 1.5),
            proj("exc_exc", "exc", "exc", "bionet.exp_cond", Connectivity::FixedProb(0.2), 0.5, 2.0),
            proj("exc_inh", "exc", "inh", "bionet.exp_cond", Connectivity::AllToAll, 2.0, 1.0),
            inh_exc,
        ],
    }
}

/// One run of `step` on bionet-ref, recorded the way an engine's frames would be.
fn run_on_ref(lesson: &Lesson, irs: &[ComponentIr], step: &Step, overrides: &[ParamSet]) -> SimResults {
    let net = lesson.network_for_step(step, overrides);
    let mut eng = RefEngine::build(&net, irs).unwrap_or_else(|e| panic!("step {}: build failed: {e}", step.id));
    let ids: Vec<ProbeId> = lesson
        .record
        .probes
        .iter()
        .map(|p| eng.add_probe(&p.pop, &p.state, &p.neurons).expect("probe"))
        .collect();
    eng.run(lesson.run_steps(step));
    let dt = net.dt_ms;
    let mut r = SimResults { duration_ms: lesson.run_ms(step), params: Lesson::flatten_params(&net), ..Default::default() };
    for s in eng.spikes() {
        let pop = net.pops[s.pop as usize].id.clone();
        r.spikes.entry(pop).or_default().push((s.neuron, (s.step + 1) as f64 * dt));
    }
    for (p, id) in lesson.record.probes.iter().zip(&ids) {
        let samples = eng.probe_samples(*id);
        let k = p.neurons.len();
        for (col, &neuron) in p.neurons.iter().enumerate() {
            let trace = samples.chunks(k).enumerate().map(|(m, row)| ((m as u64 + 1) as f64 * dt, row[col] as f32)).collect();
            r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron, samples: trace });
        }
    }
    r
}

#[test]
fn components_compile_with_expected_warnings() {
    let w701 = |p: &str| ("W0701", format!("parameter '{p}' is never used"));
    let w702 = |p: &str| ("W0702", format!("input port '{p}' is never used"));
    let w703 = |p: &str| ("W0703", format!("output port '{p}' of type Current is not bound to a state"));
    for name in FILES {
        let c = compile_file(name);
        let got: Vec<(&str, String)> = c.warnings.iter().map(|d| (d.code.as_str(), d.message.clone())).collect();
        let want = match name {
            "lif.bn" => vec![],
            "poisson.bn" => vec![w701("rate")],
            "exp_cond.bn" | "exp_cond_stdp.bn" => vec![w701("e_rev"), w702("pre"), w702("v_post"), w703("i_syn")],
            "surrogate_lif.bn" => vec![w701("sg_width")],
            _ => unreachable!(),
        };
        assert_eq!(got, want, "{name}: warnings");
        assert!(bionet_dsl::incomplete_fields(&c.ir).is_empty(), "{name}: {:?}", bionet_dsl::incomplete_fields(&c.ir));
        assert!(bionet_dsl::validate_ir(&c.ir).is_empty(), "{name}: {:?}", bionet_dsl::validate_ir(&c.ir));
        assert_eq!(c.ir.id, format!("bionet.{}", name.trim_end_matches(".bn")));
    }
}

#[test]
fn lif_ir_matches_ref_fixture() {
    let lib = compile_file("lif.bn").ir;
    let fix = bionet_ref::builtin::lif();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    assert_eq!(state_core(&lib), state_core(&fix));
    assert_eq!(lib.states[0].unit_label, fix.states[0].unit_label);
}

#[test]
fn poisson_ir_matches_ref_fixture() {
    let lib = compile_file("poisson.bn").ir;
    let fix = bionet_ref::builtin::poisson();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    assert!(lib.states.is_empty() && fix.states.is_empty());
}

#[test]
fn exp_cond_ir_matches_ref_fixture() {
    let lib = compile_file("exp_cond.bn").ir;
    let fix = bionet_ref::builtin::exp_cond();
    assert_core_matches(&lib, &fix);
    assert_eq!(lib.ports, fix.ports);
    // Decision D3: the library also declares the weight state w that the fixture's OnPre effect reads.
    let ls = state_core(&lib);
    let fs = state_core(&fix);
    assert_eq!(ls, vec![fs[0].clone(), ("w".to_string(), Dim::CONDUCTANCE, Expr::Num(0.0))]);
    // The refengine plan is aligning its fixture to declare w as well (NEEDS L4): accept the old form
    // (g only) or the aligned form (equal to the library).
    assert!(fs.len() == 1 || fs == ls, "fixture states: {fs:?}");
}

#[test]
fn exp_cond_stdp_ir_matches_ref_fixture() {
    let lib = compile_file("exp_cond_stdp.bn").ir;
    let fix = bionet_ref::builtin::exp_cond_stdp();
    assert_core_matches(&lib, &fix);
    // Decision D4: no second Spikes in-port named post. The refengine plan is dropping it from its
    // fixture (NEEDS L5): accept the old fixture (with post) or the aligned one (without it).
    let want_ports: Vec<_> = fix.ports.iter().filter(|p| p.name != "post").cloned().collect();
    assert_eq!(lib.ports, want_ports);
    assert!(lib.ports.iter().all(|p| p.name != "post"));
    assert_eq!(state_core(&lib), state_core(&fix));
    let labels: Vec<&str> = lib.states.iter().map(|s| s.unit_label.as_str()).collect();
    assert_eq!(labels, ["nS", "nS", "1", "1"]);
}

#[test]
fn surrogate_lif_ir_shape() {
    let s = compile_file("surrogate_lif.bn").ir;
    let lif = compile_file("lif.bn").ir;
    assert_eq!(s.id, "bionet.surrogate_lif");
    assert_eq!(s.name, "surrogate_lif");
    assert_eq!(s.kind, Kind::Neuron);
    assert_eq!(s.rung, 5);
    assert_eq!(s.differentiable, Differentiable::Surrogate);
    assert_eq!(s.solver, Solver::ExactLinear);
    assert_eq!(s.max_dt_ms, 0.5);
    let names: Vec<&str> = s.params.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["tau_m", "c_m", "v_rest", "v_reset", "v_th", "i_e", "sg_width"]);
    let s_core = strip_docs(&s);
    let lif_core = strip_docs(&lif);
    for p in &s_core.params[..6] {
        let l = lif_core.params.iter().find(|q| q.name == p.name).expect("same param in lif");
        assert_eq!(p, l, "param {}", p.name);
    }
    let sg = &s_core.params[6];
    assert_eq!(
        (sg.dim, sg.unit_label.as_str(), sg.default, sg.min, sg.max, sg.live),
        (Dim::VOLTAGE, "mV", 1.0, Some(0.01), Some(20.0), true)
    );
    assert_eq!(s_core.states, lif_core.states);
    assert_eq!(s.ports, lif.ports);
    assert_eq!(s.odes, lif.odes);
    assert_eq!(s.events.len(), 1);
    assert_eq!(s.events[0].trigger, lif.events[0].trigger);
    assert_eq!(s.events[0].effects, lif.events[0].effects[..2].to_vec());
    assert!(!s.events.iter().flat_map(|e| &e.effects).any(|f| matches!(f, Effect::Refractory { .. })));
    assert!(
        s.ports.iter().all(|p| p.dir == PortDir::In || p.ty == PortType::Spikes),
        "codegen needs a same-name state for any non-Spikes out-port"
    );
}

#[test]
fn library_irs_drive_bionet_ref_like_fixtures() {
    let spec = g2_spec();
    let mut a = RefEngine::build(&spec, &builtin_irs()).unwrap_or_else(|e| panic!("library IRs: {e}"));
    let mut b = RefEngine::build(&spec, &bionet_ref::builtin::all()).unwrap_or_else(|e| panic!("fixtures: {e}"));
    assert!(a.warnings().is_empty(), "{:?}", a.warnings());
    assert_eq!(a.state_hash(), b.state_hash());
    a.run(2000);
    b.run(2000);
    assert!(a.spikes().len() > 100, "G2 must be active, got {} spikes", a.spikes().len());
    assert_eq!(a.spikes(), b.spikes());
    assert_eq!(spikes_hash(a.spikes()), spikes_hash(b.spikes()));
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn lesson1_validates_against_compiled_lif() {
    let errs = validate_with_components(&lesson1(), &[compile_file("lif.bn").ir]);
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn handbuilt_lif_ir_equals_compiled_lif() {
    assert_eq!(strip_docs(&compile_file("lif.bn").ir), lif_ir());
}

#[test]
fn lesson1_passes_on_bionet_ref() {
    let l = lesson1();
    let irs = builtin_irs();
    let on_ref = simulate_lesson(&l, &|s: &Step, o: &[ParamSet]| run_on_ref(&l, &irs, s, o));
    let rep = check(&l, &on_ref);
    for s in &rep.steps {
        for c in &s.conditions {
            assert!(c.passed, "step {}: {} measured {:?} error {:?}", s.step_id, c.description, c.measured, c.error);
        }
    }
    assert!(rep.passed);
    // The Phase A stand-in is bit-identical to the reference engine on this lesson.
    let standin = simulate_lesson(&l, &|s: &Step, o: &[ParamSet]| run_standin(&l, s, o, None));
    assert_eq!(on_ref.runs, standin.runs);
}
````

---

## 10. `docs/NEEDS.md` (replace the whole file in the working copy with this text)

````markdown
# Cross-lane needs: lane `library`

Plan: docs/plans/library.md (revision 2). Items are numbered L1..L12. "Owner" is who decides or acts.

## L1. Builtin IR equals the engine tables (owner: refengine, julia-engine; informational)
components/lif.bn, poisson.bn, exp_cond.bn and exp_cond_stdp.bn compile to IR whose ids, kinds, rungs,
solver, max_dt, parameter lists (order, name, dim, unit label, default, min, max, live), LIF v init,
odes and events equal docs/plans/refengine.md 3.5 and 5.2 (checked against bionet_ref::builtin in the
library's Phase B tests). A LoadComponent of these IRs therefore leaves BNSS-1 behaviour and every
golden value unchanged. Differences are limited to doc strings, didactic text and items L4/L5 (which
the refengine plan is removing by aligning its fixtures).

## L2. Poisson stays an engine intrinsic (owner: coordinator; ruling applied)
poisson.bn declares only the interface and parameter; its IR has no states, odes or events. The dsl
warns W0701 (rate unused); expected.

## L3. Continuous out-port values are engine semantics (owner: coordinator, dsl, codegen)
exp_cond and exp_cond_stdp declare `port out i_syn : Current`; i_syn = g*(e_rev - v_post) is not
expressible in contract v0 (dsl W0703, plus W0701 e_rev and W0702 pre, v_post). Fine for builtins
(engines intercept the ids). If the coordinator adds algebraic outputs (dsl NEEDS item 1), the library
will bind i_syn and the warnings disappear. The dsl binding rule (a non-Spikes out-port binds to a
same-named state of the same dimension, no W0703) does not apply: neither synapse has a state named
i_syn. Codegen would reject these IRs (OutPortWithoutState); they must never be sent to codegen, which
julia-engine D1 already guarantees. The only generated component, surrogate_lif, has no non-Spikes
out-port.

## L4. Weight convention (owner: coordinator; resolved)
Coordinator decision: builtin synapses take ProjSpec.weight into a per-synapse weight at build; the
`state w : nS = 0 nS` that both builtin synapse files declare documents that weight and is ignored by
the engines. Generated synapses receive ProjSpec.weight through a live parameter named w (julia-engine
D4). A `w` entry in ProjSpec.params is ignored by the engines. The builtin files therefore keep w as a
state and never as a parameter (a parameter w would be a non-canonical name in every document-built
network, doc plan D18). The refengine plan is aligning its section 5.2 fixtures to declare `state w`
in both synapses; the library's Phase B tests accept the old and the aligned fixture.

## L5. exp_cond_stdp has no `In post : Spikes` port (owner: refengine; being resolved by the refengine plan)
The doc lane (D11, as revised) accepts a synapse that receives pre spikes via `OnPre` or an In Spikes port and has exactly one non-Spikes Out port; a `post` Spikes port is unnecessary. Postsynaptic
spikes reach `on post` from the projection's post population. The refengine plan is removing the extra
`In post: Spikes` from its exp_cond_stdp fixture to match this file; engines do not read builtin ports,
so nothing breaks in the meantime. The library's Phase B tests accept the old and the aligned fixture.

## L6. app palette fallbacks differ from the library (owner: app)
docs/plans/app.md section 4 builds its own fallback IRs: `bionet.exp_syn` (ruled: bionet.exp_cond),
Poisson `rate` with unit label "Hz" and default 0.02 and solver Euler (library: "1/ms", 0.01,
exact_linear), LIF solver ExpEuler (library: exact_linear), and negative weights for inhibition (engines
reject weight < 0; inhibition is e_rev = -80 mV with a positive weight). Please load components/*.bn
through bionet-dsl, or mirror these IRs exactly.

## L7. Frame convention used by bionet-lesson (owner: host, julia-engine; confirm)
SimResults::from_frames assumes: one Frame per step; Frame{step:k} has t_ms = k*dt and the spikes of
BNSS step k-1; silent populations may be omitted; probe keys "<pop>.<state>", one f32 per neuron in
Command::Probe order, sampled at the end of the step after the reset. This matches the host plan,
julia-engine D6/D9 and refengine 3.4.

## L8. Lesson runner integration (owner: host, app)
Run a lesson with: Lesson::from_json; validate_with_components(lesson, IRs compiled from
components/*.bn); per step: network_for_step(step, learner changes), LoadComponent every id in
lesson.components, Build, lesson.probe_commands(), Step{steps: lesson.run_steps(step)}, collect frames,
SimResults::from_frames; record answers; check(). Lessons use a frozen NetworkSpec, not a bionet-doc
Document (doc plan D16 leaves lesson protocols for later).

## L9. surrogate_lif needs a generated synapse to receive spikes (owner: julia-engine, codegen)
bionet.surrogate_lif is generated by codegen. julia-engine D2 forbids builtin synapses onto generated
populations, so in v0 it can be driven only by i_e (or by a future generated current synapse). Expected
forward behaviour for engine tests (no refractory period, reset -70 mV, dt 0.1 ms): first spike at
200 pA 55.5 ms, 300 pA 19.7 ms, 500 pA 9.5 ms; rate over [200, 1000) ms: 16.25, 42.5 and 83.75 Hz
(theory 16.42, 42.73, 85.06 Hz). Generated code may differ from BNSS-1 by one step at near-ties.

## L10. Meaning of rung (owner: coordinator)
Values follow refengine 5.2 (lif 4, poisson 1, exp_cond 3, exp_cond_stdp 4); surrogate_lif is 5, one
rung above lif on the biology-to-ML ladder. Please define the scale in CONTRACT.md.

## L11. Phase B dev-dependencies (owner: coordinator; approved)
crates/bionet-lesson has dev-dependencies on bionet-dsl and bionet-ref (path dependencies inside this
repo, no external crates) to compile the .bn files and run lesson 1 on the reference engine in tests.
Approved by the coordinator. Phase B is skipped only if the two crates are missing or do not compile.
Phase B result in this copy: <executor fills in: "passed (N tests)" or "blocked: reason">.

## L12. Clippy on frozen bionet-core (owner: coordinator; ruling applied)
Clippy runs with --no-deps because bionet-core does not pass clippy.
````

---

## 11. Ordered steps

Edit everything in a step, then verify once. Fix compiler errors in bulk from one run. Commands are in
section 12. Never run cargo locally.

**Step 1. Clean the working copy.** `cd /mnt/c/code/BioNet-library` (create it per section 2.1 if
missing). Delete the five files of section 2.3 (`rm` them; the coordinator approved this). Verify locally:
`ls components crates/bionet-lesson/tests` shows only `lif.bn surrogate_lif.bn` and `suite` (or nothing,
if `tests/suite` does not exist yet).

**Step 2. Component files.** Write `components/lif.bn`, `poisson.bn`, `exp_cond.bn`,
`exp_cond_stdp.bn`, `surrogate_lif.bn` (section 3.1-3.5) with your file-writing tool. Verify locally:
`LC_ALL=C grep -nP '[^\x00-\x7F]|\\' components/*.bn` prints nothing, and `ls components` shows exactly
the five files.

**Step 3. Crate sources.** Write `Cargo.toml` (Phase A form, 7.1), `src/lib.rs`, `src/format.rs`,
`src/results.rs`, `src/metrics.rs`, `src/validate.rs`, `src/check.rs` (7.2-7.7). Verify:
`dn1-build check`, then targeted unit tests: `cargo nextest run -p bionet-lesson --lib`. Expected:
`37 tests run: 37 passed`.

**Step 4. Lesson and Phase A suite.** Write `lessons/01_lif/lesson.json` (8.1) and
`tests/suite/main.rs`, `common.rs`, `lesson1.rs`, `lint.rs`, `dsl.rs` (9.2-9.6; `dsl.rs` is not yet
compiled because `main.rs` does not declare it). Verify: `dn1-build check`, then
`cargo nextest run -p bionet-lesson`. Expected: `52 tests run: 52 passed`.

**Step 5. NEEDS.** Replace `docs/NEEDS.md` with section 10 (leave the L11 placeholder for now).
Verify: nothing to run.

**Step 6. Phase B gate.** The dev-dependencies are approved (NEEDS L11); this gate only checks that the
two crates exist. Run locally:
```bash
test -f /mnt/c/code/BioNet-dsl/crates/bionet-dsl/src/lib.rs && test -f /mnt/c/code/BioNet-dsl/crates/bionet-dsl/Cargo.toml \
  && test -f /mnt/c/code/BioNet-ref/crates/bionet-ref/src/lib.rs && test -f /mnt/c/code/BioNet-ref/crates/bionet-ref/Cargo.toml \
  && echo GATE-OK
```
If it does not print `GATE-OK`, Phase B is blocked: skip to step 10 and write
`blocked: crates/bionet-dsl or crates/bionet-ref not available` into NEEDS L11.

**Step 7 (B1). Copy the two crates as read-only test scaffolding** (never edit them; they are not
deliverables of this lane):
```bash
rsync -a --delete --exclude target /mnt/c/code/BioNet-dsl/crates/bionet-dsl/ /mnt/c/code/BioNet-library/crates/bionet-dsl/
rsync -a --delete --exclude target /mnt/c/code/BioNet-ref/crates/bionet-ref/ /mnt/c/code/BioNet-library/crates/bionet-ref/
```

**Step 8 (B2). Enable Phase B.** Append the `[dev-dependencies]` block of 7.1 to
`crates/bionet-lesson/Cargo.toml`, and add the line `mod dsl;` after `mod common;` in
`tests/suite/main.rs`. Verify: `dn1-build check`. If the copied crates themselves fail to compile
(errors inside `crates/bionet-dsl` or `crates/bionet-ref`), Phase B is blocked: undo step 8 (remove the
appended block and the `mod dsl;` line), delete the two copied directories, run `dn1-build check` again,
write `blocked: <crate> does not compile in its lane copy (first error: ...)` into L11, and go to step 10.

**Step 9 (B3). Run Phase B.** `cargo nextest run -p bionet-lesson dsl::`. Expected `10 tests run:
10 passed`. On a failure apply the failure rules below, then rerun. When all pass, write
`passed (10 Phase B tests)` into L11.

**Step 10. Final verification.** `dn1-build check`, then clippy and the full crate suite concurrently
(section 12, "final"). Expected: clippy clean; `62 tests run: 62 passed` with Phase B, `52 tests run:
52 passed` without it. Fix only copy errors and repeat.

**Step 11. Report** (to the caller): the files written, the test summary line, the clippy result, the
Phase B outcome (NEEDS L11), the NEEDS items L3, L6, L9 and L10 as open questions (one line each), L4
as resolved and L5 as being resolved by the refengine plan, and the full-suite wall time.

### Failure rules
1. A Phase A test fails although the files were copied exactly: stop and report the failing test and
   its message. Do not change expected values, tolerances or the lesson.
2. Phase B, `components_compile_with_expected_warnings` reports an error diagnostic for a `.bn` file:
   compare the reported line with `docs/plans/dsl.md` section 2. If the `.bn` text is valid under that
   grammar, the copied dsl crate deviates from its plan: record it in NEEDS L11
   (`blocked: dsl deviation: <diagnostic>`), undo Phase B as in step 8, and finish with Phase A. If the
   `.bn` text violates the grammar, stop and report (plan bug).
3. Phase B, only the warning list differs (codes or message text): if the dsl lane's own
   `docs/NEEDS.md` (`/mnt/c/code/BioNet-dsl/docs/NEEDS.md`) documents the different behaviour as a
   deviation or coordinator ruling, change only the `want` lists in that test to the observed values
   and record the change in NEEDS L11. Otherwise apply rule 2.
4. Phase B, a `*_matches_ref_fixture` test fails: compare the mismatching field with
   `docs/plans/refengine.md` 5.2. If the library value matches the plan, the copied bionet-ref deviates:
   record it in NEEDS L11 and report; do not change the `.bn` files. If the library value contradicts
   the plan, stop and report (plan bug).
5. Phase B, `lesson1_passes_on_bionet_ref` or `library_irs_drive_bionet_ref_like_fixtures` fails while
   the fixture tests pass: run `cargo nextest run -p bionet-ref` once to see whether the copied engine
   passes its own suite; report the outcome and the failing assertion. Do not edit the copied crates.

---

## 12. Verify commands

All Rust builds and tests run on dn1. Working copy `/mnt/c/code/BioNet-library`; remote
`~/code/BioNet-library`; one target dir per lane.

Check (local command; syncs the source to dn1 and runs `cargo check --workspace --all-targets` there):
```bash
cd /mnt/c/code/BioNet-library && dn1-build check
```

Targeted tests (after a `dn1-build check` has synced; replace FILTER, e.g. `--lib`, `dsl::`, or
nothing for the whole crate):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet-library
CARGO_TARGET_DIR=$HOME/code/targets/BioNet-library-test cargo nextest run -p bionet-lesson FILTER
EOF
```

Final (after `dn1-build check` passes): clippy and the full crate suite concurrently, then wait:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet-library
CARGO_TARGET_DIR=$HOME/code/targets/BioNet-library-clippy cargo clippy -p bionet-lesson --all-targets --no-deps --message-format=short -- -D warnings > /tmp/BioNet-library-clippy.log 2>&1 & p1=$!
CARGO_TARGET_DIR=$HOME/code/targets/BioNet-library-test cargo nextest run -p bionet-lesson > /tmp/BioNet-library-test.log 2>&1 & p2=$!
wait $p1; c1=$?; wait $p2; c2=$?
echo "clippy=$c1 tests=$c2"
tail -n 30 /tmp/BioNet-library-clippy.log; tail -n 15 /tmp/BioNet-library-test.log
EOF
```
`--no-deps` is required (frozen bionet-core fails clippy; NEEDS L12). If nextest is missing, use
`cargo test -p bionet-lesson` instead. Summarise failures; never paste full logs. Never
`cargo clean` outside your own target dirs. Do not build release.

If a local hook blocks a command because it contains the word `cargo`, write the heredoc body to a
file in your scratch directory and run `ssh dn1 'bash -s' < that_file`.

---

## 13. Definition of done

- [ ] `components/` contains exactly `lif.bn`, `poisson.bn`, `exp_cond.bn`, `exp_cond_stdp.bn`,
      `surrogate_lif.bn`, byte-identical to section 3; the outdated files of 2.3 are gone.
- [ ] `crates/bionet-lesson` matches sections 7 and 9 (Cargo.toml with the dev-dependency block only
      if Phase B ran); `lessons/01_lif/lesson.json` matches 8.1; `docs/NEEDS.md` matches section 10
      with L11 filled in.
- [ ] `dn1-build check` passes. `cargo clippy -p bionet-lesson --all-targets --no-deps -- -D warnings`
      is clean.
- [ ] `cargo nextest run -p bionet-lesson`: 62 passed (Phase B) or 52 passed (Phase B blocked, reason
      in L11).
- [ ] No file outside `components/`, `lessons/`, `crates/bionet-lesson/` and `docs/NEEDS.md` was
      created or changed, except the read-only Phase B copies `crates/bionet-dsl/` and
      `crates/bionet-ref/` (not deliverables; report them) and `Cargo.lock` (updated by cargo).
      Root `Cargo.toml`, `crates/bionet-core`, `crates/bionet-proto` and `docs/CONTRACT.md` untouched.
- [ ] The report lists the open NEEDS items and the Phase B outcome.

---

## 14. Pitfalls (read before starting)

1. **Never run cargo locally**; a local hook may block it. Write files with your file-writing tool, not
   `cat <<EOF` in bash.
2. **Copy the `.bn` files exactly.** A `"` or `\` inside a doc string or comment breaks the lint (and
   the DSL lexer). Do not re-wrap the long single-line doc strings. Keep each `param`, `state`, `port`,
   `d(...)` and `on ...` statement on one line: the lint compares whole lines.
3. **Parameter order matters**: refengine's canonical order is `tau_m, c_m, v_rest, v_reset, v_th,
   t_ref, i_e` (v_reset before v_th). The previous plan had them swapped.
4. **No extra parameters in builtin files.** A parameter outside the canonical list (for example a
   `param w`) breaks every document-built network (D3).
5. **Plain numbers are dimensionless in the DSL**: dimensioned state inits need a unit (`0 nS`), while
   `state x_pre : 1 = 0` is correct because the trace is dimensionless.
6. **`tests/suite.rs` must be deleted**; otherwise two test targets are named `suite`.
7. `validate.rs` keeps `pub(crate) mod tests` (format.rs and check.rs tests import `mini_lesson`).
8. Keep `#![allow(clippy::neg_cmp_op_on_partial_ord)]` in lib.rs; the `!(x > 0.0)` forms deliberately
   reject NaN.
9. The integration tests find files via `CARGO_MANIFEST_DIR/../..`; `dn1-build` syncs the whole copy,
   so `components/` and `lessons/` exist remotely.
10. Do not "fix" lesson tolerances or pinned values: section 8.2 explains each one. The stand-in engine
    must stay bit-exact BNSS-1 (`bn_exp`, `round_ties_away`, the exact operation order).
11. `dsl.rs` must exist in Phase A but must not be declared in `main.rs` until step 8; never add the
    dev-dependencies without the copied crates present (the workspace would stop resolving).
12. Never edit the copied `crates/bionet-dsl` or `crates/bionet-ref`; never run `cargo clean` there.

---

## 15. Uncertainties and cross-lane conflicts (for the coordinator)

Conflicts found while reconciling the plans, and how this plan resolves them (consistent with BNSS-1
and the julia-engine plan; none requires another lane to change for this lane to finish):

1. **refengine fixture `exp_cond` reads an undeclared `w`.** Its `OnPre` effect `AddTo{g, Var w}` has no
   declaration, which `bionet_dsl::validate_ir` reports as an unknown variable. The library declares
   `state w` (D3). The fixture is documentation only (bionet-ref reads no events), so nothing breaks.
   Being resolved: the refengine plan is aligning its section 5.2 fixtures to declare `state w`.
2. **refengine fixture `exp_cond_stdp` has `In post: Spikes`; doc plan D11 forbids a second Spikes
   in-port on a synapse.** The library omits it (D4); NEEDS L5. Being resolved: the refengine plan is
   dropping the port from its fixture. The Phase B tests accept both fixture forms.
3. **Weight convention** (resolved by the coordinator, NEEDS L4): builtin synapses take
   `ProjSpec.weight` into a per-synapse weight (the library's `w` state documents it; engines ignore
   it); generated synapses get `ProjSpec.weight` via a live parameter `w` (julia-engine D4); a `w`
   entry in `ProjSpec.params` is ignored by the engines.
4. **app plan fallback IRs** (`bionet.exp_syn` already ruled to `bionet.exp_cond`; Poisson unit label,
   default and solver; LIF solver; negative weights) differ from the library and from the engines'
   weight rule. NEEDS L6.
5. **dsl test fixture `crates/bionet-dsl/tests/fixtures/lif.bn`** uses other defaults (c_m range
   [10, 1000], v_reset -65, exp_euler, recompile t_ref, no i_e). It is the dsl lane's own test input,
   not a library component; no action, but it must not be mistaken for the canonical LIF.
6. **The previous library plan** (already executed in the working copy) used other ids, defaults
   (c_m 200 pF, v_reset -65 mV), a separate plasticity component and `rand_uniform()`. This revision
   replaces all of it; the refengine lane's NEEDS item "default mismatch" is resolved in favour of
   refengine (c_m 250 pF, v_reset -70 mV).
7. **dsl plan changes adopted in parallel** (out-port binding to a same-named state of the same
   dimension; codegen's strict exact_linear rule). Checked in section 3.6: no library file has a bound
   pair, so the expected warnings are unchanged (W0703 `i_syn` stays for the two builtin synapses);
   surrogate_lif, the only generated component, has no non-Spikes out-port; every exact_linear ODE has
   coefficients free of states and `t`, so no solver changes.

Open uncertainties:
- The `.bn` files were checked by hand against `docs/plans/dsl.md` and against the dsl crate in its
  lane copy as of 2026-11-13 (implementation in progress), not compiled by the planner. Phase B is the
  real check; failure rule 3 covers warning-text drift.
- Rung semantics are undefined in CONTRACT.md (NEEDS L10).
- Unit label of dimensionless states: the DSL produces `"1"`, the refengine fixture `""`; display only.
- bionet-lesson does not model stimulus protocols (doc plan D16 is a stub); lesson 1 needs only
  constant currents set before a run.
- References: all cited works are real to the planner's knowledge; items marked `(verify)` have an
  uncertain detail (pages or author list). A later review should check page ranges.
- The lesson's numbers assume BNSS-1 conventions (spike time = end of step, probes after reset). The
  tolerances also cover an engine that stamps spikes at the start of the step or samples before the
  reset (section 8.2).

