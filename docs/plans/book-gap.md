# Book gap analysis: "Brain Simulation" (Maida) vs BioNet

Status: plan for review by the coordinator. Author: Opus reviewer, 2026-11-13. This file is the only output. No other file was edited.

## 0. Target and headline numbers

**The book.** Anthony S. Maida, *Brain Simulation: Essential Modeling Techniques for Computational Neuroscience*. Draft of May 3, 2025, copyright 2007–2015, Center for Advanced Computer Studies, University of Louisiana at Lafayette.
- 292 pages, 7 chapters, 144 figures plus tables, and many pseudocode, Python and MATLAB listings.
- The book has **no exercises**. Its listings are meant as "reference implementations to allow the reader to confirm that his or her own code is debugged" (Preface, p. 8). We use them as oracles in the same way.
- PDF page numbers equal printed page numbers. Every "p." below is both.
- **File location:** the brief gave `/mnt/e/Data/nnBook2015_main.pdf`. That path does not exist. The book was found at **`/mnt/e/DL/nnBook2015_main.pdf`**.
- **How it was read:** the whole text was extracted with `pdftotext` and every chapter was read. Figure captions, tables and listings were read as text; figures were not viewed as images. Chapter 1 (descriptive neuroscience) and the chapter 5–6 pseudocode appendices were skimmed.

**What the book needs, and what it does not.** The book is a numerical-methods text. It covers:
- Point neurons: RC circuits, IF, Izhikevich 2007, Hodgkin-Huxley.
- Conductance synapses, STDP and quantal release.
- Cable equations solved by forward Euler, backward Euler and Crank-Nicolson.
- Compartmental and branched neurons with the Hines solver, and a myelinated axon.
- 2-D dynamical systems: phase plane, nullclines, Jacobians, Hopf bifurcation.

It needs **no datasets, no MNIST, no backprop or gradient training, no reinforcement learning and no data or stimulus streaming**. The `Differentiable` flag and the proto v2 data commands are not needed for this book.

**Inventory:** 125 items in total: 103 core simulation targets and 22 optional or descriptive items (Appendix A). Coverage is counted over the 103 core items.

| Class | Meaning | Core items | Share |
|---|---|---|---|
| (a) | Can be simulated today with an existing component or example | 20 | **19%** |
| (b) | Needs only new content (`.bn`, examples, lessons) within current capabilities | 28 | 27% |
| (c) | Needs an engine, IR, codegen or protocol capability | 40 | 39% |
| (d) | Needs UI or analysis tooling (plots, sweeps, analysis) | 15 | 15% |

- Today (a): **19%**.
- With content-only work (a+b): **47%**.
- All 103 core items can be reached **without changing any Rust type in the frozen `bionet-core` or `bionet-proto`**. Two coordinator rulings are needed (D1 randomness/whitelist, D2 probe semantics). Contract text needs small updates.

**Lanes:** 17 lanes with stable ids in 4 waves, plus curriculum lanes owned by `docs/plans/tutorial.md` under the reserved `tutorial/**` path (section 5).

## 1. Summary table: chapter -> coverage today -> lanes

| Ch | Pages | Core items | a / b / c / d | Coverage today (a) | Main gaps | Lanes |
|---|---|---|---|---|---|---|
| 1 The Brain as Computer | 11–40 | 5 (+5 opt) | 4/0/0/1 | 80% | population-rate instrument | L-ch2 (example), L-instruments |
| 2 Idealized Spiking Neurons | 41–74 | 18 (+4) | 7/7/2/2 | 39% | Izhikevich 2007 form, RC/normalized IF, FE vs EE comparison, Poisson with refractory period, inhomogeneous Poisson, f-I sweep | L-stim, L-ch2, L-whitelist, L-stoch, L-host, L-instruments |
| 3 Idealized Synapses | 75–117 | 27 (+7) | 7/10/10/0 | 26% | α-conductance onto generated neurons, direct vs trace methods, semi-implicit Izhikevich, multiplicative STDP, weight readout, Song et al. experiments, quantal release | L-ch3syn, L-plasticity, L-stoch, L-ch3plast, L-instruments |
| 4 Conductance Models | 119–143 | 12 (+2) | 2/8/0/2 | 17% | book-faithful HH numerics, large stimulus pulses, Nernst, gating curves, type II f-I sweep | L-ch4, L-stim, L-instruments, L-host |
| 5 Dendritic and Axonal Cables | 145–202 | 16 (+1) | 0/0/16/0 | 0% | the whole cable PDE: FE, BE, CN, boundary conditions, AP propagation, space-time plots | L-cable, L-ch56, L-instruments |
| 6 Isolated Biological Neuron | 203–251 | 12 (+1) | 0/0/12/0 | 0% | compartments, myelinated axon, branching, Hines | L-cable, L-ch56, L-instruments |
| 7 Dynamical Systems | 253–280 | 13 (+2) | 0/3/0/10 | 0% | 2-D systems (content), phase plane, nullclines, Jacobian/eigen classification, bifurcation scan | L-ch7, L-instruments, L-host |
| **All** | | **103 (+22)** | **20/28/40/15** | **19%** | | |

## 2. Capability findings that shape the plan

Frozen and hard constraints, as verified in `docs/CONTRACT.md`, `crates/bionet-core/src/ir.rs`, `crates/bionet-proto/src/lib.rs`, `docs/NEEDS.md` and the plans:

1. **Builtins.** The builtin ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond` and `bionet.exp_cond_stdp` are BNSS-1 natives and are bit-exact with `bionet-ref`. Builtin synapses may only target `bionet.lif`; generated synapses may only target generated populations (julia-engine D2).
2. **Generated synapses** are limited by julia-engine D3/D11:
   - They are lumped per post neuron.
   - They have `NIN == 0`, so they cannot read the post neuron's voltage.
   - They have no `on post` rule and no per-synapse state.
   - Their single non-Spikes out port is summed into the post population's In port with the same name and type.
   - They have one weight (`w` = `ProjSpec.weight`) and one delay of at least one step.
3. **No randomness in IR.** This is a coordinator ruling: Poisson is an engine intrinsic only.
4. **The function whitelist** is `exp ln sqrt abs min max pow tanh sigmoid heaviside clamp`. It has **no `sin` or `cos`**.
5. **Solvers** are `ExactLinear | ExpEuler | Euler | Rk4`. There is one global `dt`, which must be at most every component's `max_dt`.
6. **Protocol.** It has no stimulus, data or weight commands. Probes are per population and per state (at most 4096 neurons). Parameters are uniform per population.
7. **No generated component runs on `bionet-ref`** (the practice engine), so book content is Julia-only.
8. **Lessons** use schema 1. They are checked on `bionet-ref` only, can change population parameters only, and cannot schedule anything within a run (NEEDS S2–S4).

Idioms that already work today. These are why so much is class (b) rather than (c):

- **I1 Conductance via neuron-side reversal.** A generated synapse can output `g_e : Conductance` into a generated neuron that declares `port in g_e : Conductance` and computes `g_e*(e_e - v)` itself. The engine port rule only checks name and type. Lumping per post neuron is exact for this (Σg·(E−V) = (Σg)(E−V)). This gives α, exponential and dual-exponential conductance synapses onto Izhikevich, LIF or HH.
- **I2 Electrode as synapse.** A generated *synapse* with its own `t`-driven dynamics and `w` as amplitude delivers step, pulse, ramp, α or sine current into `i_syn` of any generated neuron. The pre population is a silent `single_spike` (t_spike = 1e7 ms). This gives stimulus protocols with no engine change (lane L-stim).
- **I3 Discrete-map rules.** `When` rules run after integration and "effects apply sequentially" (codegen §11). States without an ODE are allowed. An always-true rule (`on when t >= 0 ms { ... }`) can therefore apply any explicit one-step map. This lets us reproduce the book's own numerics exactly:
  - forward Euler with Gauss-Seidel ordering (Fig. 2.13),
  - staggered exponential-Euler HH (Figs. 4.8–4.9),
  - the semi-implicit Izhikevich update (eq. 3.23),
  - spike-time interpolation (eq. 3.24),
  - a ring buffer for the direct summation method (eq. 3.11).
- **I4 Initial conditions and derived constants.** State `init` expressions can use parameters. This covers V(0) for RC circuits and Nernst potentials computed from concentrations.
- **I5 Per-synapse STDP exists in the builtin.** `bionet.lif` + `bionet.exp_cond_stdp` + `bionet.poisson` can already build Song et al. (2000). What is missing is *seeing* the weights.

## 3. Coordinator decisions needed

| # | Decision | Frozen item touched | Recommendation |
|---|---|---|---|
| **D1** | **Extend the expression whitelist.** Add `sin(x)` and `cos(x)` (argument must be dimensionless); add `rand_uniform(seed)`, `rand_normal(seed)` and `rand_shared(seed)`, which are counter-based (SplitMix64) and keyed by (seed parameter, instance index, step, call-site index), with the `shared` variant not keyed by instance; add reserved variables `idx` (0-based instance index) and `pop_size`. | No Rust type change: `Expr::Call(String, ..)` and `Expr::Var(String)` are already open strings. It **reverses the ruling "no randomness in IR"** (NEEDS dsl 2, codegen 5, library L2). It needs a CONTRACT.md text change and an update to the doc comment on `ir.rs:12`. | **Accept.** It satisfies the CONTRACT determinism rule (counter-based RNG, stream per population) as long as each population carries its own `seed` parameter, and needs no engine change. It unlocks Poisson with refractory period, inhomogeneous and correlated Poisson, quantal release, noise and SDEs, per-instance heterogeneity (`idx`), and sine stimuli. If rejected, fall back to new engine intrinsics `bionet.poisson_ref`, `bionet.poisson_inhom`, `bionet.poisson_corr` and `bionet.quantal_syn` (more engine work, less general). |
| **D2** | **Weight and projection-state probes by convention.** Allow `Command::Probe{pop: <proj id>, state: "w" or a trace name, neurons: <synapse indices>}`; frame key `"<proj>.<state>"`. | `bionet-proto` types unchanged; the semantics are extended. | **Accept** and document it in CONTRACT.md. `PROTOCOL_VERSION` stays 1; an old engine answers `unknown_pop`. The alternative is a proto v2 `ProbeProj` command. |
| **D3** | **Native non-BNSS intrinsics allowed (cable family)**, keyed by component id like Poisson. `bionet.cable` covers passive and HH segments; the geometry is a segment table in scalar `PopSpec.params` (at most 32 segments); population size = number of compartments. It is Julia-only, `bionet-ref` refuses it, and it gets no GPU support. | None. `PopSpec.params` is `Vec<(String,f64)>`. Needs a ruling that the engine may add natives outside BNSS-1 without `bionet-ref` parity. | **Accept.** Implicit solvers (BE, CN, Hines) stay inside the intrinsic, so no new `Solver` variant is needed (see D7). Fallback: a generator script that unrolls an N-compartment cable into `.bn` using the I3 idiom (works for N ≤ ~40; no myelinated axon). |
| **D4** | **Per-synapse generated plasticity.** IR `Kind::Plasticity` means "a generated synapse with per-synapse state, not lumped". It may use `on post`, may read post-neuron states through In ports bound by name (lifting julia-engine D11 `NIN == 0` and `HAS_ON_POST`), and gets per-synapse weight initialisation. | None in frozen crates. `Kind::Plasticity` and `Trigger::OnPost` already exist. It changes the loader contract between codegen and engine (lane plans, not frozen). | **Accept for wave 3.** This is the "per-synapse state for generated plasticity" item from the julia-engine proto-v2 wishlist, and it needs **no proto change**. |
| **D5** | **Scheduled protocols and sweeps are host-side.** Timed `SetParam` (document `protocol` steps, doc D16) is applied by slicing `Step`; parameter sweeps are batches of runs. | None. | **Accept.** Proto v2 is not needed for the book. |
| **D6** | **No data or stimulus streaming commands** (LoadData, spike-time lists, datasets). | proto v2 would be needed | **Defer.** The book needs none of these. Every stimulus in the book is analytic (I2) or random (D1). |
| **D7** | **No new `Solver` variants.** | `ir.rs` Solver | **Accept "no change".** Covered by D3 and I3. |
| **D8** | **Parameter-range policy.** The book needs τ = 1 s, 10 nA pulses and dt = 20 ms, which are outside the ranges in the builtin tables. | refengine BNSS tables | **Accept:** add new component ids (e.g. `book.lif_norm`) and never widen the builtin tables. |
| **D9** | **Lesson format extension and Julia-side checking.** Optional schema-1 fields for timed protocols, projection parameters, weight metrics, in-lesson sweeps, instrument and plot declarations, figure overlays and equation references; checking on Julia via `bionet-book-check`. | None (`bionet-lesson` is a lane crate). | **Accept** (lane L-lessonfmt). It is needed by the book lessons and by `docs/plans/tutorial.md`. |
| **D10** | **Spike-time precision.** Frames stay step-quantised. Sub-step spike times (eq. 3.24) are exposed only as a probed state. | None | **Accept.** |

## 4. Waves and dependencies

```
Wave 1 (no deps):   L-harness  L-host  L-stim  L-ch2  L-ch3syn  L-ch4  L-ch7
Wave 2:             L-whitelist [D1]   L-cable [D3]   L-instruments [after ui-polish + L-harness API + L-host]
                    L-lessonfmt [D9]
Wave 3:             L-plasticity [D2,D4; after L-whitelist (dsl/codegen) and L-cable (engine-julia)]
                    L-stoch [after L-whitelist]   L-ch56 [after L-cable; soft: L-instruments]
                    L-tutorial-ui [after L-instruments, L-lessonfmt]
Wave 4:             L-ch3plast [after L-plasticity, L-stoch, L-host]   L-audit [after all]
Curriculum:         L-tutorial-* lanes (defined in docs/plans/tutorial.md), own tutorial/**, start per chapter
                    once that chapter's content lane has merged.
```

**Soft dependencies inside wave 1.** L-ch2, L-ch3syn and L-ch4 reference the electrode components of L-stim through the interface fixed in section 7.2. They can write their examples in parallel; their harness checks pass only once L-stim has merged, so merge L-stim first.

**Shared-crate sequencing:**

| Path | Lanes, in order |
|---|---|
| `engine-julia/**` | L-cable (wave 2) -> L-plasticity (wave 3). Never two lanes at once. |
| `crates/bionet-dsl`, `crates/bionet-codegen-julia` | L-whitelist (wave 2) -> L-plasticity (wave 3) |
| `crates/bionet-app` | L-instruments (wave 2, `src/instruments/**` + `plots.rs`) -> L-tutorial-ui (wave 3, `src/tutorial/**`). Both start only after the ui-polish lane has merged (coordinator check). Each registers its panel in `app.rs`/`lib.rs`; L-tutorial-ui rebases on L-instruments. |
| `crates/bionet-host` | L-host only |
| `crates/bionet-lesson`, `crates/bionet-lessons-check` | L-lessonfmt only |
| `components/*.bn` | Flat directory. Each lane owns the **exact filenames** listed for it. All new files use the id prefix `book.` (`id "book.izhikevich2007"`). |
| `examples/book_chNN_*` | Owned per lane by slug prefix as listed |
| `lessons/1N_book_*` | Owned per lane as listed. **Not** checked by `bionet-lessons-check` (it hard-codes 02–06), but by L-harness. |
| `tutorial/**` | **Reserved for curriculum authoring lanes** (`docs/plans/tutorial.md`). No lane in this file writes there. |
| `book/**` | L-harness (`book/reference/**`, `book/schema/**`). Content lanes only read it. |

Root `Cargo.toml` uses `members = ["crates/*"]`, so new crates need no edit there.

## 5. Lanes

Each lane lists: goal, inventory items (Appendix A ids), capabilities, owned paths, dependencies, acceptance tests, size (S < 1 day, M 1–3 days, L 3–7 days, XL > 1 week of agent time), and whether it needs an Opus plan. Every numeric acceptance band marked "verified" was reproduced by an independent Python implementation of the book's own algorithm (Appendix B).

### Wave 1

#### L-harness — book verification harness and analysis library
- **Goal:**
  - A headless checker that runs every `examples/book_*` example and `lessons/1N_book_*` lesson on the real Julia engine through `bionet-host`, and evaluates `book_checks` (section 7.1).
  - A pure-Rust analysis library shared with the UI.
  - Python reference implementations of the book's listings that produce oracle CSVs.
- **Items:** oracles for all chapters. It provides the metrics behind 1.3, 2.7, 2.8, 2.12, 4.7, 4.12 and 7.8–7.12.
- **Capabilities:**
  - `crates/bionet-analysis` (new) provides:
    - an evaluator for IR `Expr` (pure; same semantics as codegen: `heaviside(0)=1`, integer `pow`);
    - spike metrics: rate, ISI, CV, PSTH, first-spike latency, spike-time lists, histogram;
    - threshold-crossing times and conduction velocity;
    - sweep tables and f-I curves;
    - 2-D tools: nullclines on a grid, vector field, fixed-point search (Newton from a grid seed), Jacobian (analytic from IR by symbolic differentiation, or finite difference), and classification by trace and determinant (τ, Δ; book §7.3.1 node/spiral/center/saddle/star);
    - bifurcation scan over a parameter;
    - trace-vs-CSV comparison.
  - `crates/bionet-book-check` (new) provides:
    - its own host client, with timed `SetParam` from network `protocol` steps, multiple runs per example (e.g. dt = 1 and 0.01), and sweeps;
    - a JSON report with Appendix-A ids;
    - running lessons on Julia through `bionet-lesson`'s `SimResults::from_frames`.
  - `book/reference/*.py` reproduces the book's listings (Figs. 2.10, 2.13, Table 2.2, 4.8/4.11, 5.7, 5.11, 5.20–5.22, 6.19–6.20, Hines 6.17) plus RK4 references for chapter 7. `book/reference/out/*.csv` holds the generated oracles, committed. `book/schema/book_checks.v0.json` holds the schema.
- **Owned paths:** `crates/bionet-analysis/**`, `crates/bionet-book-check/**`, `book/**`.
- **Depends on:** nothing. It uses the existing `bionet-host`, `bionet-lesson` and `bionet-dsl` APIs read-only.
- **Acceptance:**
  1. The reference scripts reproduce book numbers:
     - Table 2.2 at dt = 0.01: spike times 200.05, 347.85, 495.70, 643.55, 791.40, 939.26 ms, exact to 0.01 ms (verified).
     - Fig. 4.10: 2.3 µA/cm² gives 1 spike in 100 ms; 6.3 µA/cm² gives 6 spikes (verified).
     - Nernst: 55.2 and −75.9 mV (verified).
     - The FE heat equation is stable at Δt = 0.0012 and unstable at 0.0013 (Fig. 5.5).
  2. The analysis library:
     - Van der Pol Jacobian at the origin has eigenvalues 2.618 and 0.382 and is classified "unstable node".
     - FHN at I = 0 finds the fixed point (1.199, −0.624) ± 0.002, classified "stable spiral".
     - FHN at I = −0.4 finds (0.907, −0.258), classified "unstable spiral".
     - The IR evaluator matches codegen on the 21 existing components at 1000 random points to 1e-12 relative.
  3. The checker passes on the 19 existing examples using their `expected` blocks, runs on dn1 headless in under 10 min, and reports missing components clearly.
- **Size:** L. **Opus plan:** yes. It defines the `book_checks` schema, freezing v0 from section 7.1.

#### L-host — protocols, sweeps, export
- **Goal:** apply document `protocol` steps (timed `SetParam`) during runs, add `bionet-cli sweep`, and export spikes and probes to CSV/JSON.
- **Items:** 2.8, 3.19, 4.3, 4.12 and 7.12 (ramps can also live in components). It also covers the in-lesson sweep and stimulus protocol needs of the tutorial.
- **Capabilities:**
  - `SetParam` applied at step `round_ties_away(at_ms/dt)` by slicing `Step`, with no proto change (D5).
  - A sweep grid over population parameters, optionally in parallel engine processes.
  - A `RunResult` per point and a summary table.
- **Owned paths:** `crates/bionet-host/**`.
- **Depends on:** D5 (recommended accept).
- **Acceptance:**
  - A step change in `i_e` at 100 ms takes effect in step 1000 at dt 0.1, with nothing applied early (fake-engine test and Julia test).
  - A sweep of `lif_curr` with i_e from 150 to 1000 pA in 18 points reproduces f = 1/(t_ref − τ ln(1 − V_th'/(R·I))) within one ISI step.
  - The export round-trips.
  - The replay log stays consistent with `Seek`.
- **Size:** M. **Opus plan:** yes (short; host plan sections 2.3 and 10 are the context).

#### L-stim — electrode components (idiom I2)
- **Goal:** reusable current stimuli for every generated neuron with `in i_syn : Current`.
- **Items:** stimulus parts of 2.14–2.16, 3.15, 4.3, 4.4, 4.11, 4.13 and 7.12.
- **Owned paths:** `components/stim_step.bn`, `stim_pulse_train.bn`, `stim_ramp.bn`, `stim_alpha.bn`, `stim_sine.bn`, `stim_dc.bn`, `examples/book_stim_demo/`.
- **Interface:** section 7.2. `stim_sine` uses an RK4 rotation pair until D1 lands; L-whitelist then switches it to `sin()`, which L-whitelist owns as a one-line edit and coordinates with this lane.
- **Depends on:** nothing.
- **Acceptance:**
  - On `lif_curr` with `tau_m` 20 and `c_m` 250, `stim_step` w = 300 pA from 100 to 400 ms gives V reaching v_rest + 24 mV·(1 − e^{−t/20}) within 0.01 mV before threshold.
  - The `stim_alpha` peak occurs at t0 + τ with amplitude w ± 0.5%.
  - `stim_sine` at 25 Hz has amplitude drift below 1e-6 relative after 10 s at dt = 0.1.
  - `stim_pulse_train` puts its edges on the expected steps.
- **Size:** S. **Opus plan:** no (section 7.2 is the spec).

#### L-ch2 — Chapter 1–2 content: idealized neurons
- **Goal:** content for chapters 1 and 2 (items 1.3, 2.3, 2.4, 2.9, 2.10, 2.12, 2.14–2.16; examples for 2.5–2.8, 2.11, 2.18, 2.22).
- **Owned paths:**
  - `components/rc_circuit.bn`: params V0, E, R, C and t_switch.
  - `components/lif_norm_exact.bn` and `components/lif_norm_euler.bn`: normalized IF with τ up to 10 s, max_dt 20 ms, reset to E_r, solver exact_linear vs euler.
  - `components/lif_analytic.bn`: closed form eq. 2.27 via I3, used as the error reference.
  - `components/izhikevich2007.bn`: eq. 2.46–2.47, Table 2.1 parameters; the default is RS; solver euler; max_dt 1 ms.
  - `components/izhikevich2007_gs.bn`: the book's sequential FE via I3 (Fig. 2.13 updates V first, then U uses the new V).
  - `examples/book_ch01_*` and `examples/book_ch02_*`.
  - `lessons/10_book_ch2/`.
- **Examples:**
  - `book_ch01_population_rate`: 100 Poisson neurons; a 1-ms snapshot count estimates the rate (p. 38).
  - `book_ch02_rc_discharge` and `book_ch02_rc_charge` (Figs. 2.4–2.5).
  - `book_ch02_if_period` (Fig. 2.8a/b).
  - `book_ch02_euler_vs_expeuler` (Fig. 2.11).
  - `book_ch02_fI_refractory` (Fig. 2.7, multi-population until L-instruments exists).
  - `book_ch02_izh_types` (Fig. 2.12).
  - `book_ch02_chattering` (Fig. 2.13).
  - `book_ch02_stepsize`: two runs, dt 1 and 0.01 (Fig. 2.14, Table 2.2).
  - `book_ch02_poisson_trials` (Fig. 2.15 without refractory period; L-stoch adds the refractory version).
- **Depends on:** soft on L-stim.
- **Acceptance (verified unless marked):**
  - RC: V(τ) = 0.3679·V0 ± 0.1% with τ = 3.6 ms; V(τ) = 0.632·E; from V(0) = 2E, V → E.
  - IF: with V_th = 0.632 the ISI is τ ± 1 step; with V_th = 0.8647 the ISI is 2τ.
  - Fig. 2.11 (V_th = 0.9, dt = 20 ms, τ = 1 s): the exponential-Euler spike lies within one step of τ·ln 10 = 2302.6 ms; the forward-Euler spike is 1–3 steps earlier (book: 2.26 s); the exponential-Euler error is below 1e-9 between spikes.
  - RS at 70 pA from 100 ms:
    - dt = 0.01: Table 2.2 to ± 0.02 ms.
    - dt = 1: {203, 350, 499, 649, 796, 943} ± 1.5 ms. The book table and a Jacobi FE differ by one step; see Appendix B.
  - CH at 600 pA from 30 ms (dt = 0.1): 26–30 spikes in 300 ms, bursts every 32.6 ± 1 ms.
  - IB at 550 pA: initial doublet then single spikes, 5 ± 1 spikes.
  - RS at 85 pA: 3 spikes at about 94, 194 and 295 ms ± 2.
  - Poisson: 25 ± 2 Hz, ISI CV 1.00 ± 0.05.
- **Size:** M. **Opus plan:** no (a short checklist from this section suffices).

#### L-ch3syn — Chapter 3 content: synapses (no plasticity)
- **Goal:** items 3.5, 3.7, 3.9–3.11, 3.13–3.17, plus examples for 3.4, 3.6, 3.8, 3.12 and optional 3.29.
- **Owned paths:**
  - `components/alpha_cond.bn`: out `g_e : Conductance`; on pre feeds a two-state α kernel; K = e·Gpeak/τα.
  - `components/alpha_cond_inh.bn`: out `g_i`.
  - `components/exp_cond_gen.bn`: out `g_e`.
  - `components/dual_exp_cond.bn`.
  - `components/alpha_direct.bn`: ring buffer of the last 8 spike times with an algebraic Σ via I3 (eq. 3.11).
  - `components/exp_trace_euler.bn`: forward-Euler trace for Fig. 3.5.
  - `components/lif_cond.bn`: generated LIF with In ports `g_e`, `g_i` (Conductance) and `i_syn` (Current), params e_e and e_i.
  - `components/izh2007_cond.bn`.
  - `components/izh2007_cond_si.bn`: semi-implicit eq. 3.23 via I3, plus a state `t_spike` from eq. 3.24.
  - `components/nmda_cond.bn` (optional): neuron-side Mg block.
  - `examples/book_ch03_*`.
  - `lessons/11_book_ch3_synapses/`.
- **Port convention:** section 7.3.
- **Examples:**
  - `alpha_waveform` (Fig. 3.3a/b) and `exp_waveform` (Fig. 3.3c/d).
  - `synaptic_delay`.
  - `temporal_summation` (Fig. 3.4; plain Poisson until L-stoch).
  - `trace_methods` (Fig. 3.5).
  - `converging_reversal` (eq. 3.16).
  - `shunting` (§3.3.7).
  - `gaba_a_b`.
  - `rs_three_synapses` (Figs. 3.6–3.7: three α synapses with K = 2 and τα = 2 ms, sine 25 Hz with 30 pA amplitude plus 115 pA DC, FE dt = 1).
  - `semi_implicit_stability`.
- **Depends on:** soft on L-stim (for `stim_sine`).
- **Acceptance:**
  - The α peak occurs at τα (to within dt) and equals Gpeak ± 1%.
  - Two spikes 1 ms apart sum to the analytic value ± 1%.
  - Fig. 3.5:
    - the exponential-Euler trace equals the direct sum to 1e-9 relative (exact for exponential kernels);
    - the FE trace at dt = 1 ms and τ = 2 ms deviates by more than 5% at peaks.
  - A shunting synapse alone (e_rev = v_rest) moves V by less than 0.1 mV, and cuts a concurrent EPSP by at least 30%.
  - Semi-implicit stability:
    - with total conductance 2000 nS the Euler variant diverges (engine `nonfinite_state`) while the semi-implicit one stays in [−90, 40] mV;
    - with moderate input both give identical spike steps (book p. 95: "identical graphs").
  - Fig. 3.7: adding the three synapses shifts at least one spike by at least 1 ms, and at least 80% of spikes fall in the rising half-cycle of the sine.
- **Size:** M. **Opus plan:** yes (short), to pin the port convention and the I3 rule order.

#### L-ch4 — Chapter 4 content: Hodgkin-Huxley
- **Goal:** items 4.2–4.4, 4.6, 4.9–4.11 and 4.13; examples for 4.5 and 4.14.
- **Owned paths:**
  - `components/hh_book.bn`: the staggered exponential-Euler map of Figs. 4.8–4.9 via I3, dt 0.02; algebraic states `g_na_t` and `g_k_t` for probing; Q10 factor `phi` (3.82 at 18.5 °C); `area` documents the µA/cm² ↔ pA conversion (100 pF patch: 1 µA/cm² = 100 pA).
  - `components/hh_vclamp.bn`: voltage held at a command parameter; gating relaxes, used for Fig. 4.6 sweeps.
  - `components/nernst.bn`: states E computed from T, z, c_out and c_in via an init expression (eq. 4.2).
  - `examples/book_ch04_*`.
  - `lessons/12_book_ch4_hh/`.
- **Examples:**
  - `nernst` (Table 4.1).
  - `current_steps` (Fig. 4.3, with protocol steps or `stim_pulse_train`).
  - `ap_conductances` (Fig. 4.4: 100 µA/cm² = 10 nA pulse for 0.1 ms at 0.5 ms, via `stim_step`).
  - `rheobase` (Fig. 4.10a/b).
  - `typeII_fI` (multi-population).
  - `refractory_pairs` (absolute and relative refractory period).
  - `temperature`.
  - `vclamp_gating` (Fig. 4.6 points).
- **Depends on:** soft on L-stim.
- **Acceptance (verified):**
  - Nernst: E_Na = 55.2 ± 0.1 mV and E_K = −75.9 ± 0.1 mV at 293 K. The book's prose says "−80"; its own computation gives −75.9.
  - `hh_book` firing:

    | Stimulus | Spikes in 100 ms | Notes |
    |---|---|---|
    | 2.2 µA/cm² | 0 | |
    | 2.3 µA/cm² (230 pA) | 1 | at ≈ 7.2 ms |
    | 6.2 µA/cm² | 3 | transient |
    | 6.3 µA/cm² | 6 | first at ≈ 2.6 ms, ISI ≈ 19 ms (book: "about 60 Hz"; measured ≈ 52 Hz) |
    | 18.9 µA/cm² | ≥ 8 | ≈ 85 Hz (book "about 90 Hz") |

  - The V(t) trace matches `book/reference/out/fig4_11.csv` with max abs diff < 1e-6 mV.
  - At rest (V′ = 0): m∞ = 0.0529, h∞ = 0.596, n∞ = 0.318, each ± 0.001.
  - AP width at half amplitude is 1.5–2.5 ms at 6.3 °C and 0.5–1.2 ms with phi = 3.82.
  - Type II: the lowest sustained rate is at least 45 Hz.
- **Size:** M. **Opus plan:** no.

#### L-ch7 — Chapter 7 content: 2-D dynamical systems (time courses)
- **Goal:** items 7.2 (content), 7.6 and 7.7, plus model components for 7.3–7.5, 7.12 and 7.14. The phase-plane UI is in L-instruments.
- **Owned paths:**
  - `components/linear_osc.bn`, `damped_spring.bn`, `vanderpol.bn`, `fhn.bn`, `lotka_volterra.bn` and `lorenz.bn`. States use unit `1`; book time units map to ms; solver rk4; initial conditions are parameters.
  - `fhn.bn` has parameter `I` plus `ramp_rate` and `t_ramp` for Fig. 7.7a.
  - `examples/book_ch07_*`.
  - `lessons/13_book_ch7_dynamics/`.
- **Depends on:** nothing. Its phase-plane examples gain plots once L-instruments merges.
- **Acceptance (verified by RK4 reference):**
  - The linear oscillator follows x1 = cos(√2 t) with max error < 1e-6 over 20 time units at dt 0.01.
  - Van der Pol (c = 3, eq. 7.11): both initial conditions converge to a cycle with period 8.86 ± 0.05.
  - FHN (eq. 7.13: a 0.7, b 0.8, c 3):
    - at I = −0.4, the period is 11.23 ± 0.05;
    - at I = 0, the state converges to (1.199, −0.624) ± 0.005;
    - under a slow downward ramp, oscillation starts between I = −0.33 and −0.45 with a finite jump in amplitude (> 1.0). The linear Hopf point is I ≈ −0.346.
  - Lotka-Volterra: the invariant is conserved to 1e-4.
  - Lorenz (10, 28, 8/3): trajectories stay bounded (|x| < 30), and two initial conditions 1e-8 apart reach O(10) separation by t = 40.
  - The sign conventions of eq. 7.11 and 7.13 are checked against Figs. 7.2–7.4. The book's printed cubic "x³ + 0.25x − 0.875" drops a factor of 1/3 (Appendix B).
- **Size:** S–M. **Opus plan:** no.

### Wave 2

#### L-whitelist — whitelist, RNG and index variables (D1)
- **Goal:** implement D1 in the DSL and codegen with **no engine-julia change**: generated modules embed SplitMix64, and keys come from a component parameter `seed`.
- **Items:** enables 2.19, 2.20, 3.26, 3.27, 3.32 and 3.33 (via L-stoch), 1.7, the sine in 3.15, and optional 3.34.
- **Capabilities:**
  - Units: `sin` and `cos` take a dimensionless argument.
  - `rand_*(seed)`: `seed` must be a parameter of unit `1`; draws are keyed by (seed, idx, step = round(t/dt), call-site ordinal).
  - `idx` and `pop_size` are reserved names.
  - Render and LaTeX output for the new functions.
  - Codegen golden tests.
- **Owned paths:** `crates/bionet-dsl/**`, `crates/bionet-codegen-julia/**`, the one-line edit to `components/stim_sine.bn` (coordinate with L-stim), and the CONTRACT.md text (written by the coordinator).
- **Depends on:** D1.
- **Acceptance:**
  - Existing golden modules are byte-identical.
  - The new functions agree with Julia `sin`/`cos` to 1 ulp.
  - RNG statistics: uniform mean 0.5 ± 0.002 and normal variance 1 ± 0.01 over 1e6 draws.
  - The same seed reproduces bit-exactly across thread counts 1, 3 and 7; different seeds differ.
  - The DSL rejects `sin(v)` with v in mV, and rejects `rand_uniform(3)` (a literal, not a parameter).
- **Size:** M. **Opus plan:** yes (the keying spec).

#### L-cable — native cable, compartment and branch intrinsic (D3)
- **Goal:** chapters 5 and 6 engine support (items 5.1–5.16 and 6.1–6.12).
- **Capabilities:**
  - `bionet.cable`: population size = compartments. Each of up to 32 segments has parameters `segK_parent`, `segK_attach` (0 = proximal, 1 = distal), `segK_len_um`, `segK_ncomp`, `segK_radius_um`, `segK_cm_scale`, `segK_gna_scale`, `segK_gk_scale` and `segK_gl_scale`.
  - Global parameters: `rL`, `cm`, `gL`/`rm`, `E_*`, `active` (0 = passive, 1 = HH), `theta` (0 = FE, 0.5 = CN, 1 = BE), and `heat_mode` (dimensionless ∂V/∂t = ∂²V/∂x², used for Figs. 5.5–5.10).
  - Boundary types per end: Dirichlet value or sealed end.
  - Up to 4 injection sites (`injK_comp`, `injK_kind` const/α/step/pulse, `injK_amp`, `injK_t0`, `injK_tau`).
  - Boundary AP initiation (Fig. 5.16).
  - Conductance between compartments of unequal length (§6.12.1), Hines ordering and elimination, and exponential-Euler gating as in Fig. 5.22.
  - Probes `v`, `m`, `h`, `n` per compartment through the existing `Probe`.
  - Checkpoint, seek and hash support; an allocation-free step.
  - Interface files `components/cable_passive.bn` and `cable_hh.bn` declare the parameters, as `poisson.bn` does.
- **Owned paths:** `engine-julia/**` (new `src/cable.jl` plus hooks in `registry.jl`, `build.jl`, `step.jl`, `probes.jl`, `checkpoint.jl`, `hash.jl`; new `test/test_cable.jl` and `runtests.jl`), `components/cable_passive.bn`, `components/cable_hh.bn`.
- **Depends on:** D3. It must merge before L-plasticity.
- **Acceptance:**
  1. Steady state for a point injection: V(x)/V(0) = e^{−|x|/λ} ± 1% for |x| ≤ 3λ, with λ = √(a·rm/(2rL)) (Fig. 5.2). Two-source superposition ± 0.5% (Fig. 5.3). The uniform-segment cosh solution ± 1% (Fig. 5.4).
  2. Heat mode (Δx = 0.05, triangle initial condition, sealed left and Dirichlet right):
     - θ = 0 is stable at Δt = 0.0012 and grows a zig-zag beyond the initial-condition maximum within 40 steps at Δt = 0.0013;
     - θ = 1 and θ = 0.5 are stable at Δt = 0.0025;
     - against the Fourier-series solution, halving Δt cuts the CN error by 4× ± 0.6 and the FE/BE error by 2× ± 0.3 (Table 5.1).
  3. Figs. 5.12–5.13 (10 mm, a = 2 µm, rm = 2 Ω·m², two 100 pA sources at ±1 mm, Dirichlet at ±5 mm):
     - steady state at 150 ms within 1% of analytic;
     - FE at Δx = 0.025 mm is stable at Δt = 0.0062 ms and unstable at 0.00625 (book claim);
     - CN at Δt = 0.31 ms is within 0.5% of FE.
  4. Fig. 5.14 (α current at the center of a 6 mm cable): within 1% of the L-harness CN reference at 0, 1 and 2 mm.
  5. Fig. 5.16 (4 mm HH axon, APs from both ends): they annihilate; velocity 0.40 ± 0.04 mm/ms; amplitude constant within 2 mV over 1–3 mm.
  6. Fig. 6.10 (189 compartments, Tables 6.1/6.2): mean velocity in the myelinated region is at least 5× the unmyelinated velocity, and front positions at 2, 4 and 6 ms are within 0.5 mm of the reference.
  7. Fig. 6.15 (4 segments × 40 compartments, injection at compartment 61): Dirichlet and sealed snapshots at 2.5 and 10 ms are within 1% of the reference; the Hines solve equals a dense solve to 1e-10.
  8. Fig. 6.8: one 0.2 mm compartment visibly degrades the AP (peak-shape error > 3× the mirror AP).
  9. Existing golden hashes are unchanged; `@allocated == 0`.
- **Size:** L–XL. **Opus plan:** yes.

#### L-instruments — analysis instruments and plots (app side)
- **Goal:** all (d) items, and the plot capabilities a tutorial needs.
- **Items:** 1.3, 2.8, 2.12, 4.7, 4.12, 7.1, 7.3–7.5, 7.8–7.12, 7.14, optional 7.13 and 4.8, plus histogram views for 3.32 and weight views for 3.25.
- **Capabilities, in `crates/bionet-app`:**
  - an X–Y phase plot of any two probes;
  - nullclines and a vector field computed from the component IR through `bionet-analysis`;
  - equilibrium markers with a Jacobian/eigen classification readout;
  - a bifurcation-scan panel (runs `bionet-cli sweep`);
  - a space-time heatmap and a V(x) snapshot for any population whose probes cover its neurons (cable);
  - overlays and derived traces (A − B, |A − B|);
  - **figure overlays:** draw reference CSV series from `book/reference/out` on live plots;
  - histograms (ISI, release counts, weights via D2);
  - an f-I panel from sweeps;
  - a population-rate/PSTH trace;
  - optional: an equation-flow graph (Fig. 4.7) and a Hines matrix view.
  - All of these are declared as document instruments by **new instrument kinds** (doc D15 has only `spike_raster` and `state_probe`). The `bionet-doc` addition is a coordinated small edit; the doc lane must approve.
- **Owned paths:** `crates/bionet-app/src/instruments/**` (new), `crates/bionet-app/src/plots.rs`, panel registration in `app.rs`/`lib.rs`, and the instrument-kind enum in `crates/bionet-doc` (scoped grant).
- **Depends on:** ui-polish merged (coordinator), the L-harness `bionet-analysis` API, and L-host sweep. D2 for the weight view (can land later).
- **Acceptance:**
  - FHN at I = −0.4 shows the cycle, with nullclines matching x2 = x1³/3 − x1 − I to 1e-9 at sample points.
  - The readout prints "unstable spiral (τ = 0.268, Δ = 0.857)".
  - The Fig. 5.16 heatmap renders from 400 compartment probes in a headless screenshot test (`shot.rs`).
  - The f-I panel reproduces the closed-form LIF curve.
  - A CSV overlay aligns with the trace to the pixel at default zoom.
  - The UI stays responsive at 60 fps with 4 plots.
- **Size:** L. **Opus plan:** yes.

#### L-lessonfmt — lesson format extensions (D9)
- **Goal:** optional schema-1 fields so lessons and tutorials can drive the book's experiments.
- **Capabilities:**
  - timed protocols (`at_ms` `SetParam`, including stimulus electrodes);
  - projection parameters and weight (NEEDS S2);
  - weight and synapse metrics (S3a), `v_min`/`v_mean` (S3b), and ratio conditions (S3c);
  - **in-lesson parameter sweeps** (a grid plus a metric -> a curve condition, e.g. "rheobase within 5%");
  - instrument and plot declarations that refer to L-instruments kinds;
  - figure-overlay references (`book/reference/out/*.csv`);
  - equation references (component id plus ODE index, rendered with the `bionet-dsl` LaTeX renderer);
  - `engine: "julia"` to route checking to `bionet-book-check`;
  - learn-then-test (S4).
- **Owned paths:** `crates/bionet-lesson/**`, `crates/bionet-lessons-check/**` (only to keep its 02–06 tests green).
- **Depends on:** D9. L-host semantics for protocols.
- **Acceptance:**
  - All existing lessons parse and pass unchanged; the new fields round-trip.
  - A lesson with a sweep condition passes on Julia through L-harness.
  - Unknown fields are still rejected when outside the new optional set.
- **Size:** M. **Opus plan:** yes.

### Wave 3

#### L-plasticity — per-synapse generated plasticity and weight probes (D2, D4)
- **Goal:** non-lumped generated synapses (`Kind::Plasticity`) with per-synapse state, `on post`, reads of post-neuron state through In ports bound by name, weight initialisation, and projection probes (D2) for both builtin and generated projections.
- **Items:** enables 3.18, 3.19, 3.22, 3.23, 3.25–3.28 and optional 1.5, 1.10 and 3.21.
- **Owned paths:** `engine-julia/**` (`build.jl`, `step.jl`, `loader.jl`, `probes.jl`, `checkpoint.jl`, `hash.jl`, tests), `crates/bionet-codegen-julia/**` (synapse template), `crates/bionet-dsl/**` (validation of the Plasticity kind).
- **Depends on:** D2 and D4. L-whitelist and L-cable must be merged first (shared crates).
- **Acceptance:**
  - A generated Plasticity re-implementation of additive pair STDP equals the builtin `exp_cond_stdp` weights to 1e-9 on the refengine golden network for 10 s.
  - Every lumped-mode golden test is unchanged.
  - Weight probe values equal `bionet-ref` `weights(proj)` for builtin STDP.
  - Seek reproduces weights bit-exactly.
  - Allocation-free; overhead below 30 ns per synaptic event (1 thread, dn1).
- **Size:** XL. **Opus plan:** yes.

#### L-stoch — stochastic content (after D1)
- **Goal:** items 2.19, 2.20, 3.32 and 3.33; refractory-Poisson variants of 3.10 and 3.15; correlated inputs for 3.27; optional 3.34.
- **Owned paths:**
  - `components/poisson_ref.bn` (dead time), `poisson_inhom.bn` (rate r0 + r1·sin(2πft), or a step), `poisson_corr.bn` (shared mother process with copy probability c via `rand_shared`), `quantal_syn.bn` (binomial N, p, K; current and conductance outputs), and `lif_noise.bn` (optional Euler-Maruyama).
  - `examples/book_ch02_poisson_refractory`, `book_ch02_inhom_poisson`, `book_ch03_quantal`, `book_ch03_efficacy`, `book_ch03_temporal_summation_ref` and `book_ch03_rs_three_synapses_ref`. These are new slugs; L-ch3syn's examples are not edited.
  - `lessons/17_book_noise/`.
- **Depends on:** L-whitelist. Soft on L-instruments (histograms).
- **Acceptance:**
  - Poisson with refractory period, 30 Hz and 2 ms: 30 ± 1.5 Hz; no ISI below 2 ms; ISIs beyond 2 ms are exponential (KS p > 0.01).
  - The inhomogeneous PSTH matches r(t) within 10%.
  - Quantal release (N = 10) against the binomial: χ² p > 0.01 over 10⁴ events; P(k = 0 | p = 0.2) = 0.107 ± 0.01; P(5) = 0.026 ± 0.005.
  - The mean response equals N·p·K ± 2% (eq. 3.39).
  - Bit-exact with the same seeds.
- **Size:** M. **Opus plan:** short.

#### L-ch56 — Chapter 5–6 content on the cable intrinsic
- **Goal:** examples and lessons for every item 5.2–5.16 and 6.1–6.12.
- **Owned paths:** `examples/book_ch05_*` (electrotonic spread, superposition, segment injection, heat FE stability, BE, CN, boundary conditions, constant input, α input, colliding APs), `examples/book_ch06_*` (compartment size, myelinated axon, branched passive, Hines demo, neuron = soma + dendrite + axon), `lessons/14_book_ch5_cable/`, `lessons/15_book_ch6_compartments/`.
- **Depends on:** L-cable. Soft on L-instruments (space-time plots).
- **Acceptance:** the same numeric bands as L-cable, re-asserted through `book_checks` on every example; each example declares its figure overlay CSV.
- **Size:** L. **Opus plan:** yes (medium).

#### L-tutorial-ui — app-side Tutorial UI (named at the coordinator's request)
- **Goal:** the app-side reader and runner for the interactive book tutorial specified in `docs/plans/tutorial.md`:
  - a chapter and section navigator;
  - prose with rendered equations (`bionet-dsl` LaTeX -> egui);
  - embedded live simulations that open `examples/book_*`;
  - in-lesson sweeps and protocols (L-lessonfmt);
  - instruments and figure overlays (L-instruments);
  - progress tracking.
- **Owned paths:** `crates/bionet-app/src/tutorial/**` (new) and its registration in `app.rs`/`lib.rs`, after L-instruments. Curriculum text and data live in `tutorial/**`, owned by the curriculum lanes, not this one.
- **Depends on:** L-instruments and L-lessonfmt. The curriculum format is defined in tutorial.md.
- **Acceptance:** defined in tutorial.md. Minimum: opens every chapter whose content lane has merged, runs each embedded example, and passes headless screenshot tests.
- **Size:** L. **Opus plan:** yes (in tutorial.md).

### Wave 4

#### L-ch3plast — Chapter 3 plasticity content
- **Goal:** items 3.18, 3.19, 3.22, 3.23 and 3.25–3.28; optional 1.5, 1.10 and 3.21.
- **Owned paths:**
  - `components/stdp_mult_alpha.bn` (Plasticity kind: ΔK = Δw·K, eq. 3.26–3.27, α conductance, trace method), `stdp_mult_direct.bn` (direct method, eq. 3.28–3.29, with a ring buffer), `stdp_inverted.bn`, `hebb_rate.bn` (Δw ∝ r_pre·r_post with rate traces, eq. 3.25), and `bcm.bn` (optional).
  - `examples/book_ch03_stdp_window` (Fig. 3.8 pairing sweep), `book_ch03_stdp_single` (Fig. 3.9), `book_ch03_song_balanced`, `book_ch03_song_latency`, `book_ch03_song_correlation`, `book_ch03_tetanus_ltp_ltd` and `book_ch03_anti_hebbian`.
  - `lessons/16_book_ch3_plasticity/`.
- **Depends on:** L-plasticity, L-stoch and L-host (protocols and sweeps).
- **Acceptance:**
  - Fig. 3.8: for Δt from −100 to 100 ms in 5-ms steps, a single isolated pair gives Δw/w = 103·e^{−Δt/14} % (Δt > 0) and −51·e^{Δt/34} % (Δt < 0), within 2 points.
  - Fig. 3.9:
    - K0 = 2 and τα = 2 give Gpeak = 1.47 ± 0.01;
    - LTP steps align with post spikes and LTD with pre spikes (except the first);
    - the direct and trace methods agree to 1e-9.
  - Song balanced (1000 excitatory STDP inputs, 200 inhibitory at 10 Hz, 200 s):
    - weights become bimodal (≥ 70% within 10% of a bound);
    - the output rate stays in 5–20 Hz when the input rate doubles.
  - Correlation: the correlated group's mean weight is at least 2× the uncorrelated group's.
  - Latency: first-spike latency drops by at least 30% over 200 volleys.
  - Tetanus at 100 Hz for 1 s potentiates (+); 1 Hz for 5 min depresses (−).
- **Size:** L. **Opus plan:** yes.

#### L-audit — coverage audit
- **Goal:** run L-harness over everything, update Appendix A classes to their achieved status, and file regressions.
- **Owned paths:** `docs/plans/book-gap.md` (coordinator) and `book/report/**` (via L-harness tooling).
- **Size:** S. **Opus plan:** no.

### Curriculum lanes (reserved)
`L-tutorial-*` lanes are defined in `docs/plans/tutorial.md`. They own `tutorial/**` only. They consume the `examples/book_*` slugs, the components and the `book_checks` defined here, and must not edit content lanes' files. Each chapter's curriculum lane can start once the content lane for that chapter has merged:

| Chapter | Content lane(s) to wait for |
|---|---|
| 1–2 | L-ch2 |
| 3 | L-ch3syn / L-ch3plast |
| 4 | L-ch4 |
| 5–6 | L-ch56 |
| 7 | L-ch7 |

## 6. Capabilities a full interactive tutorial needs (mapping for tutorial.md)

| Tutorial capability | Lane |
|---|---|
| Stimulus protocols (steps, pulses, ramps, sine, α) | L-stim (components), L-host (timed `SetParam`), L-lessonfmt (in-lesson protocols) |
| In-lesson parameter sweeps and curve checks (f-I, rheobase, STDP window, bifurcation) | L-host (sweep engine), L-lessonfmt (format), L-instruments (panel) |
| Analysis instruments (ISI/CV, PSTH, histograms, f-I, phase plane, nullclines, Jacobian readout, bifurcation scan, space-time heatmap, V(x), weight histograms) | L-harness (`bionet-analysis`), L-instruments (UI), L-plasticity (weight data) |
| Figure overlays (book curve vs live run) | L-harness (reference CSVs), L-instruments (overlay), L-lessonfmt (reference) |
| Equation rendering in prose | `bionet-dsl` LaTeX renderer (exists, dsl plan) consumed by L-tutorial-ui; equation references in L-lessonfmt |
| Automatic checking of learner results on Julia-only content | L-harness, L-lessonfmt (`engine: "julia"`) |
| Reader, navigator, embedded simulations | L-tutorial-ui (`crates/bionet-app/src/tutorial/**`) |
| Curriculum text | `tutorial/**`, curriculum lanes |

## 7. Shared conventions (fixed now so wave-1 lanes can run in parallel)

### 7.1 `book` fields in `example.json` (schema v0; L-harness owns the final semantics)
`ExampleMeta` ignores extra fields, so these are safe to add:

```json
"book": {"items": ["2.14"], "figures": ["2.12"], "pages": [65, 66], "engine": "julia",
         "overlay": "book/reference/out/fig2_12_rs.csv"},
"book_runs": [{"dt_ms": 1.0}, {"dt_ms": 0.01}],
"book_checks": [
  {"run": 1, "metric": "spike_times", "pop": "rs", "neuron": 0, "window_ms": [0, 1000],
   "expect": [200.05, 347.85, 495.70, 643.55, 791.40, 939.26], "tol_ms": 0.02},
  {"metric": "spike_count", "pop": "ch", "window_ms": [0, 300], "between": [26, 30]},
  {"metric": "probe_at", "probe": "cell.v", "t_ms": 3.6, "approx": -61.32, "tol": 0.01},
  {"metric": "probe_max", "probe": "cell.v", "window_ms": [0, 10], "between": [30, 50]},
  {"metric": "isi_mean" | "isi_cv" | "rate_hz" | "first_spike_ms", "...": "..."},
  {"metric": "crossing_velocity", "probes": ["ax.v[25]", "ax.v[50]"], "level_mv": 0, "approx": 0.4, "tol": 0.04},
  {"metric": "reference_trace", "probe": "cell.v", "csv": "book/reference/out/fig4_11.csv", "max_abs": 1e-6}
]
```

Probe syntax is `"<pop>.<state>"` or `"<pop>.<state>[i]"`. Every `example.json` also carries `tags` that include `"book"` and `"ch<N>"`.

### 7.2 Electrode interface (L-stim)
Every electrode has:
- `kind synapse`, `port out i_syn : Current`;
- `param w : pA` (live; amplitude = `ProjSpec.weight`);
- `on pre { n_pre += 1; }` (a placeholder, so the doc D11 synapse shape is satisfied);
- solver rk4 or exact_linear, max_dt 1 ms.

To use one, add a projection from a `single_spike` population (t_spike = 1e7) to the target population with OneToOne or AllToAll connectivity. The targets are generated neurons only; for `bionet.lif`, use `lif_curr`.

| Component | Parameters | Waveform |
|---|---|---|
| `stim_dc` | — | constant w |
| `stim_step` | `t_on`, `t_off` | w on [t_on, t_off) |
| `stim_pulse_train` | `t_on`, `period`, `width`, `n_pulses` | |
| `stim_ramp` | `t_on`, `t_off`, `slope` (pA/ms) | w + slope·(t − t_on) |
| `stim_alpha` | `t0`, `tau` | w·((t − t0)/τ)·e^{1 − (t − t0)/τ} for t ≥ t0 |
| `stim_sine` | `dc`, `freq` (Hz), `t_on` | dc + w·sin(2πf(t − t_on)) |

### 7.3 Conductance-port neurons (L-ch3syn and later)
Generated neurons that take conductance input declare In ports `g_e`, `g_i : Conductance` and `i_syn : Current`, with parameters `e_e` (default 0 mV) and `e_i` (default −80 mV). Conductance synapses output `g_e` or `g_i`. With ports named this way, current synapses, conductance synapses and electrodes can all target the same neuron.

### 7.4 Naming
- Component ids: `book.<name>`; files: `components/<name>.bn`.
- Example slugs: `book_ch<NN>_<topic>`.
- Lesson directories: `lessons/1N_book_<topic>`.
- Every new component carries its full didactic half (the palette refuses unfinished components) and cites book pages in `ref`.

## Appendix A. Full inventory

Classes:
- **a** = today (the component or example is named), **b** = content, **c** = engine/IR/proto, **d** = UI/analysis.
- **opt** = optional or descriptive; not counted in coverage.
- **"needs"** names the capability; **lane** is where it is delivered.

### Chapter 1: The Brain as Computer (pp. 11–40)
| id | Item | p./fig | Class | Today / needs | Lane |
|---|---|---|---|---|---|
| 1.1 | Stereotyped all-or-none AP shape | p.12 Fig 1.1, p.38 | a | `hh_action_potential` | — |
| 1.2 | Refractory period caps the rate (≈500 Hz); sustainable 50–100 Hz | p.17 | a | `refractory_ceiling` | — |
| 1.3 | Rate code needs ≥10 ms; population coding from 1-ms snapshots of 100 neurons | p.17–18, 38 | d | population-rate/PSTH instrument plus example | L-instruments, L-ch2 |
| 1.4 | Adrian's monotonic saturating rate vs intensity | p.38–39 Fig 1.17 | a | `rate_unit`, `lif_fi_curve` | — |
| 1.5 | BCM sliding threshold (quote) | p.16 | opt (c) | per-synapse rate plasticity | L-plasticity, L-ch3plast |
| 1.6 | Recurrent excitation saturates; tonic inhibition stabilizes (15–20% inhibitory) | p.31–33 | a | `inhibition_stabilized`, `brunel_ei_balance` | — |
| 1.7 | Center-surround receptive fields | p.34–36 Fig 1.15 | opt (b/c) | spatial input toy; needs `idx` (D1) | L-stoch (optional) |
| 1.8 | Orientation columns, topographic maps | p.30–36 Figs 1.11–1.13 | opt | descriptive | — |
| 1.9 | Traub thalamocortical column (3500 neurons) | p.33 | opt | reference only; out of scope | — |
| 1.10 | Hebb; Anderson/Kohonen outer-product associative memory | p.40 | opt (c) | rate Hebbian | L-ch3plast |

### Chapter 2: Idealized Spiking Neurons (pp. 41–74)
| id | Item | p./fig | Class | Today / needs | Lane |
|---|---|---|---|---|---|
| 2.1 | Ohm's law, series/parallel R and G (eqs 2.1–2.6) | p.43–46 Fig 2.2 | opt | formulas | — |
| 2.2 | Membrane as capacitor; Q = CV, I = C dV/dt (2.7–2.11) | p.46–48 Fig 2.3 | opt | covered by 2.3 | — |
| 2.3 | RC discharge V0·e^{−t/τ}, τ = 3.6 ms cat motoneuron (2.12–2.16) | p.49–51 Fig 2.4 | b | `rc_circuit` (V0 initial condition) | L-ch2 |
| 2.4 | RC charging with battery E(1 − e^{−t/τ}); V(0) = 2E case (2.17–2.21) | p.51–53 Fig 2.5 | b | `rc_circuit` | L-ch2 |
| 2.5 | IF circuit; constant-injection closed form (2.22–2.26) | p.53–56 Fig 2.6 | a | `lif_curr` with `i_e` | — |
| 2.6 | Repeated spiking with reset; refractory period (2.27, §2.3.3) | p.56 | a | `lif` `t_ref` (clamp as in the standard approach) | — |
| 2.7 | ISI formula T = τ·ln(RI/(RI − V_th)), with t_ref; rheobase V_th/R (2.28–2.32) | p.57–58 | a | `lif_fi_curve` (187.5 pA rheobase) | — |
| 2.8 | f-I curves with and without refractory period: linear vs saturating | p.57 Fig 2.7 | d | sweep plus f-I panel (multi-population workaround today) | L-host, L-instruments, L-ch2 |
| 2.9 | Normalized IF: V_th = 1 − 1/e gives ISI = τ; 1 − 1/e² gives 2τ | p.58–59 Fig 2.8 | b | `lif_norm_*` (τ = 1 s, out of `lif` range, D8) | L-ch2 |
| 2.10 | Forward-Euler method (2.34–2.36) | p.59–60 Fig 2.9 | b | `lif_norm_euler` | L-ch2 |
| 2.11 | Exponential Euler; Python program (2.37–2.44) | p.60–63 Fig 2.10 | a | `lif` exact_linear (book-faithful map in `lif_norm_exact`) | L-ch2 |
| 2.12 | FE vs EE error vs exact; spike times 2.26 vs 2.30 s | p.63–64 Fig 2.11 | d | difference trace (+ b components) | L-ch2, L-instruments |
| 2.13 | Units realism (τ = 56 ms example) | p.64 | a | `lif` parameters | — |
| 2.14 | Izhikevich 2007 simple model (2.46–2.47), Table 2.1 RS/IB/CH | p.64–67 Fig 2.12 | b | `izhikevich2007` (existing `izhikevich` is the 2003 form) | L-ch2 |
| 2.15 | Chattering program: FE, dt 0.1, 600 pA from 30 ms, spike padding | p.67–68 Fig 2.13 | b | `izhikevich2007_gs` plus `stim_step` | L-ch2, L-stim |
| 2.16 | Step-size robustness dt 1 vs 0.01; Table 2.2 spike times; flop costs | p.69–70 Fig 2.14 | b | two runs (max_dt 1) | L-ch2 |
| 2.17 | Cost per ms: IF 5, simple model 13, HH 1200 flops | p.69 | opt | engine `Stats` ns/neuron-step | — |
| 2.18 | Homogeneous Poisson by Bernoulli per step (25 Hz, dt 1) | p.71–73 | a | `bionet.poisson` (p = 1 − e^{−rΔt} vs the book's rΔt) | — |
| 2.19 | Poisson with 2 ms refractory period, 30 Hz, repeated trials | p.71–73 Fig 2.15 | c | randomness in IR (D1) | L-whitelist, L-stoch |
| 2.20 | Inhomogeneous Poisson r(t) | p.73 | c | D1 | L-whitelist, L-stoch |
| 2.21 | Linear first-order ODE solution (2.50–2.56) | p.74 | opt | math | — |
| 2.22 | Irregular spiking arises from network inputs | p.57–58, 71–72 | a | `poisson_drive` | — |

### Chapter 3: Idealized Synapses (pp. 75–117)
| id | Item | p./fig | Class | Today / needs | Lane |
|---|---|---|---|---|---|
| 3.1 | Convergent/divergent/recurrent connectivity; multigraph | p.75–76 | a | projections | — |
| 3.2 | Dale's law; 80/20 E/I; balance | p.76–77 | a | `brunel_ei_balance` | — |
| 3.3 | Strategic placement of inhibition near the soma (veto) | p.77–78 | opt | needs compartments | (L-ch56 optional) |
| 3.4 | IF + conductance synapse with battery (3.4–3.6) | p.81–85 Fig 3.2 | a | `bionet.lif` + `bionet.exp_cond` | — |
| 3.5 | α-function conductance, τα = 0.5 ms, K = e·Gpeak/τα (3.1–3.3) | p.82–85 Fig 3.3a | b | `alpha_cond` + `lif_cond` (I1) | L-ch3syn |
| 3.6 | Exponential conductance waveform (3.7) | p.85 Fig 3.3c | a | `exp_cond` | — |
| 3.7 | Dual-exponential conductance | p.86 | b | `dual_exp_cond` | L-ch3syn |
| 3.8 | Synaptic delay via Heaviside shift (3.8–3.10) | p.86 | a | `delay_ms` (≥ 1 step) | — |
| 3.9 | Temporal summation of 2 APs 1 ms apart | p.84 Fig 3.3b,d | b | `single_spike` + `alpha_cond` | L-ch3syn |
| 3.10 | Temporal summation of a Poisson train, direct method (3.11–3.12) | p.86–88 Fig 3.4 | b | `alpha_direct` (I3); refractory input later | L-ch3syn, L-stoch |
| 3.11 | Conductance traces: EE vs FE vs direct (3.13–3.15) | p.89–90 Fig 3.5 | b | `exp_trace_euler` vs `exp_cond_gen` | L-ch3syn |
| 3.12 | Multiple converging synapses with own E_syn (3.16–3.17) | p.90–91 | a | several `exp_cond` projections | — |
| 3.13 | Excitatory, inhibitory and shunting synapses; shunting inhibition | p.91–92 | b | new example | L-ch3syn |
| 3.14 | GABA_A (Cl, shunting) vs GABA_B (slow K) | p.92 | b | example | L-ch3syn |
| 3.15 | RS + 3 α synapses + sine 25 Hz/30 pA + 115 pA DC, FE dt 1 | p.92–94 Figs 3.6–3.7 | b | `izh2007_cond` + `stim_sine` (refractory Poisson later) | L-ch3syn, L-stim, L-stoch |
| 3.16 | Semi-implicit update of the synaptic term (3.18–3.23) | p.94–95 | b | `izh2007_cond_si` (I3) | L-ch3syn |
| 3.17 | Spike-time linear interpolation (3.24) | p.95 | b | probe state `t_spike` (D10) | L-ch3syn |
| 3.18 | Rate Hebb Δw ∝ r_pre·r_post (3.25) | p.98 | c | D4 | L-plasticity, L-ch3plast |
| 3.19 | LTP by tetanus (Bliss-Lømo), LTD by low frequency | p.97–98 | c | weights (D2), protocol (D5) | L-plasticity, L-host, L-ch3plast |
| 3.20 | Short-term facilitation/depression | p.99, 108 | opt (b) | single-synapse STP | L-ch3plast (optional) |
| 3.21 | Homeostatic plasticity | p.99, 109 | opt (c) | D4 | L-ch3plast (optional) |
| 3.22 | STDP pair window, multiplicative: τltp 14, τltd 34, A 103/51 % (3.26–3.27) | p.99–102 Fig 3.8 | c | D4 + D2 + sweep | L-plasticity, L-ch3plast |
| 3.23 | STDP direct (3.28–3.29) vs trace (3.30–3.37), one α synapse, K0 = 2 | p.102–106 Fig 3.9 | c | D4 | L-plasticity, L-ch3plast |
| 3.24 | Hard bounds K_min/K_max | p.102 | a | `exp_cond_stdp` `w_min`/`w_max` | — |
| 3.25 | Song et al.: 1000 excitatory STDP + 200 inhibitory at 10 Hz; balanced excitation | p.106–107 | c | runnable today; weight readout (D2) | L-plasticity, L-ch3plast |
| 3.26 | Song latency reduction | p.107 | c | per-input latency (D1 `idx`) + D2 | L-ch3plast |
| 3.27 | Song correlation-based modification | p.107 | c | correlated Poisson (D1) + D2 (`stdp_learning` related) | L-stoch, L-ch3plast |
| 3.28 | Inverted / anti-Hebbian STDP | p.107–108 | c | D4 (builtin a_plus ≥ 0) | L-ch3plast |
| 3.29 | NMDA Mg block, AMPA + NMDA PSD | p.109–111 | opt (b) | `nmda_cond` (I1) | L-ch3syn |
| 3.30 | Back-propagating AP | p.110 | opt | compartments | — |
| 3.31 | Early vs late LTP | p.110–111 | opt | descriptive | — |
| 3.32 | Quantal release, binomial N, p (Fig 3.11); binomial/Poisson/Gaussian (§3.10.1) | p.111–117 | c | D1 + histogram | L-stoch, L-instruments |
| 3.33 | Efficacy E = N·s·K (3.39) | p.114 | c | D1 | L-stoch |
| 3.34 | PSP variability with channel noise | p.111–112 Fig 3.10 | opt (c) | SDE noise (D1) | L-stoch |

### Chapter 4: Conductance Models of Spiking Neurons (pp. 119–143)
| id | Item | p./fig | Class | Today / needs | Lane |
|---|---|---|---|---|---|
| 4.1 | Resting potential, diffusion vs drift | p.121–123 Figs 4.1–4.2 | opt | descriptive | — |
| 4.2 | Nernst equation; Table 4.1 E_Na 55.2, E_K −75.9 mV (4.2–4.5) | p.123–124 | b | `nernst` | L-ch4 |
| 4.3 | Increasing current steps; threshold (Fig 4.3) | p.124–126 | b | protocol / `stim_pulse_train` | L-ch4, L-stim |
| 4.4 | AP with g_Na and g_K time courses; 100 µA/cm² for 0.1 ms pulse | p.127, 140 Fig 4.4 | b | `hh_book` (algebraic conductance states) + 10 nA `stim_step` | L-ch4 |
| 4.5 | HH circuit, specific units, Table 4.2 (4.6–4.10) | p.128–131 Fig 4.5 | a | `hh` (same constants, 100 pF patch) | — |
| 4.6 | Gating kinetics α/β (4.11–4.15); Q10 = 3 factor 3.82 | p.131–133 | b | `hh_book` `phi` | L-ch4 |
| 4.7 | m∞, h∞, n∞ and τ vs V′ (4.23–4.25) | p.134–136 Fig 4.6 | d | IR function plot (or `hh_vclamp` sweep) | L-instruments, L-ch4 |
| 4.8 | Equation-flow diagram | p.136 Fig 4.7 | opt (d) | dependency graph view | L-instruments (optional) |
| 4.9 | Staggered exponential-Euler HH (σ1, σ2; Figs 4.8–4.9) | p.133–140 | b | `hh_book` (I3) | L-ch4 |
| 4.10 | MATLAB reference implementation | p.141–143 Figs 4.11–4.12 | b | oracle CSV + check | L-harness, L-ch4 |
| 4.11 | Rheobase 2.3 µA/cm²; 6.3 sustained ≈60 Hz; 3× ≈90 Hz | p.140–141 Fig 4.10 | b | example (verified bands) | L-ch4 |
| 4.12 | Type II f-I curve | p.141 | d | sweep plus panel | L-host, L-instruments |
| 4.13 | Absolute and relative refractory periods | p.124, 127 | b | paired-pulse example | L-ch4 |
| 4.14 | After-hyperpolarization | p.127 | a | `hh_action_potential` | — |

### Chapter 5: Modeling Dendritic and Axonal Cables (pp. 145–202)
All class c items need D3 (`bionet.cable`) plus space-time plots.

| id | Item | p./fig | Class | Lane |
|---|---|---|---|---|
| 5.1 | Linear cable equation, derivation, physiological/mathematical forms, λ, τ (5.1–5.30) | p.146–153 Fig 5.1 | c | L-cable, L-ch56 |
| 5.2 | Electrotonic length; point injection steady state e^{−\|x\|/λ}, λ = 1 mm | p.153–155 Fig 5.2 | c | L-cable, L-ch56 |
| 5.3 | Superposition of 2 point sources at ±1 mm (5.37) | p.155–156 Fig 5.3 | c | L-cable, L-ch56 |
| 5.4 | Uniform injection over −1..1 mm (cosh + exponential tails) | p.156–157 Fig 5.4 | c | L-cable, L-ch56 |
| 5.5 | FE on the heat equation; triangle initial condition; Δt 0.0012 stable vs 0.0013 unstable | p.158–161 Fig 5.5 | c | L-cable, L-ch56 |
| 5.6 | Spatiotemporal grid; matrix form V^{n+1} = D·V^n | p.161–164 Figs 5.6–5.7 | c | L-cable, L-ch56 |
| 5.7 | Conditional stability η ≤ 1/2; refining Δx forces Δt/4 | p.165–166 Fig 5.8 | c | L-cable, L-ch56 |
| 5.8 | Backward Euler, unconditionally stable | p.166–168 Figs 5.9, 5.26 | c | L-cable, L-ch56 |
| 5.9 | Sealed-end (Neumann) vs Dirichlet boundary conditions | p.168–170 | c | L-cable, L-ch56 |
| 5.10 | Crank-Nicolson; Table 5.1 accuracy | p.170–172 Figs 5.10–5.11 | c | L-cable, L-ch56 |
| 5.11 | Full linear cable FE/BE/CN with injection (Table 5.2) | p.172–176 | c | L-cable, L-ch56 |
| 5.12 | Two-point constant input to steady state; FE 0.0062 ms vs CN 0.31 ms; τ = 20 ms | p.176–178 Figs 5.12–5.13, 5.20 | c | L-cable, L-ch56 |
| 5.13 | α-current injection at center of a 6 mm cable; 0/1/2 mm traces; 2.5/10 ms snapshots | p.178–179 Figs 5.14, 5.21 | c | L-cable, L-ch56 |
| 5.14 | AP propagation equation (5.95) with FE/BE/CN; vectorized HH + CN | p.179–185, 193–194 Figs 5.22–5.24 | c | L-cable, L-ch56 |
| 5.15 | Colliding APs on a 4 mm axon; annihilation; velocity ≈ 0.4 mm/ms; constant shape | p.184–186 Figs 5.15–5.17 | c | L-cable, L-ch56, L-instruments |
| 5.16 | Thomas tridiagonal solver; O-notation; diagonal dominance | p.195–202 Fig 5.25 | c | L-cable (inside the intrinsic), L-ch56 (lesson) |
| 5.17 | §5.2.6 "Unfinished" | p.157 | opt | — | — |

### Chapter 6: Modeling an Isolated Biological Neuron (pp. 203–251)
| id | Item | p./fig | Class | Lane |
|---|---|---|---|---|
| 6.1 | Myelin, saltatory conduction motivation | p.204–207 Figs 6.1–6.3 | c | L-cable, L-ch56 |
| 6.2 | Choosing compartment length; centered vs shifted compartments | p.207–209 Fig 6.4 | c | L-cable, L-ch56 |
| 6.3 | Compartment membrane equation; conductance between unequal compartments (§6.12.1) | p.208–214, 238 Fig 6.5 | c | L-cable, L-ch56 |
| 6.4 | CN for passive compartments, reproducing Fig 5.14 | p.212–214, 239 Fig 6.19 | c | L-cable, L-ch56 |
| 6.5 | Active HH compartments with CN | p.214–219 Figs 6.6–6.7, 6.20 | c | L-cable, L-ch56 |
| 6.6 | Compartment-size accuracy (one 0.2 mm compartment) | p.219 Fig 6.8 | c | L-cable, L-ch56 |
| 6.7 | Myelinated axon: 189 compartments, Tables 6.1–6.2, nodes with 10× g | p.220–225 Figs 6.9–6.10 | c | L-cable, L-ch56 |
| 6.8 | Branching cables, Hines numbering, adjacency matrices | p.225–231 Figs 6.11–6.14 | c | L-cable, L-ch56 (L-instruments matrix view optional) |
| 6.9 | Branched passive example: 4 × 40 compartments, injection at 61, Dirichlet vs sealed | p.231–232 Fig 6.15 | c | L-cable, L-ch56 |
| 6.10 | Hines algorithm, O(n) elimination | p.233–236 Figs 6.16–6.18, Table 6.3 | c | L-cable, L-ch56 |
| 6.11 | Numerical stability, diagonal dominance (6.65) | p.235–237 | c | L-cable, L-ch56 |
| 6.12 | Assembling a neuron: soma + dendrites + axon | p.237 | c | L-cable, L-ch56 |
| 6.13 | Pseudocode appendices and alternative derivations | p.238–251 Figs 6.21–6.24 | opt | oracles in L-harness | — |

### Chapter 7: Dynamical System Models of Neural Spiking (pp. 253–280)
| id | Item | p./fig | Class | Today / needs | Lane |
|---|---|---|---|---|---|
| 7.1 | 2-D system notation; phase plane, trajectories (7.1–7.2) | p.253–255 | d | X–Y phase plot | L-instruments |
| 7.2 | Mass-spring damped oscillator (7.3–7.5) | p.255–256 | b | `damped_spring` | L-ch7 |
| 7.3 | Undamped linear oscillator, cos(√2 t) (7.6–7.7) | p.256–257 Fig 7.1 | d | `linear_osc` + phase plot | L-ch7, L-instruments |
| 7.4 | Van der Pol c = 3, limit cycle (7.8–7.11) | p.258–259 Fig 7.2 | d | `vanderpol` + phase plot | L-ch7, L-instruments |
| 7.5 | FitzHugh-Nagumo: limit cycle at I = −0.4, fixed point at I = 0 (7.12–7.13) | p.259–262 Figs 7.3–7.4 | d | `fhn` + phase plot | L-ch7, L-instruments |
| 7.6 | Lotka-Volterra (7.14) | p.262 | b | `lotka_volterra` | L-ch7 |
| 7.7 | Lorenz chaos (7.15) | p.263 | b | `lorenz` | L-ch7 |
| 7.8 | Linear systems: equilibrium −M⁻¹b, eigenvalues, τ/Δ classification | p.263–270 | d | `bionet-analysis` classification | L-harness, L-instruments |
| 7.9 | Nullclines and equilibria (van der Pol) | p.270–271 Fig 7.5 | d | nullcline overlay | L-instruments |
| 7.10 | Jacobian; van der Pol eigenvalues 2.62/0.38, unstable node | p.272–273 | d | Jacobian readout | L-instruments |
| 7.11 | FHN nullclines; stable spiral at I = 0, unstable at I = −0.4 | p.273–276 Fig 7.6 | d | as above | L-instruments |
| 7.12 | Hopf bifurcation under a slow I ramp | p.276–277 Fig 7.7a | d | `fhn` ramp + bifurcation scan | L-ch7, L-host, L-instruments |
| 7.13 | Poincaré-Bendixson trapping region | p.276–277 Fig 7.7b | opt (d) | region overlay | L-instruments |
| 7.14 | Izhikevich model as a hybrid system | p.277–278 | d | `izhikevich2007` phase plane with reset | L-ch2, L-instruments |
| 7.15 | Matrix appendix (composition, inverse, determinant) | p.278–280 Figs 7.8–7.9 | opt | math | — |

**Counts (core):** a 20, b 28, c 40, d 15 = 103. Optional: 22. Total: 125.

## Appendix B. Reference numbers verified while writing this plan
These come from independent Python re-implementations of the book's algorithms (scratch scripts, not committed). L-harness re-creates them as `book/reference`.

- **Izhikevich 2007 RS** (C 100, vr −60, vt −40, k 0.7, a 0.03, b −2, c −50, d 100, vpeak 35), 70 pA for t > 100 ms:
  - dt 0.01 (Jacobi FE): 200.05, 347.85, 495.70, 643.55, 791.40, 939.26. Identical to Table 2.2.
  - dt 1: 204, 351, 500, 650, 797, 944, against the book's 203, 350, 499, 649, 796, 943 (a one-step indexing offset; band ± 1.5 ms).
- **Other Izhikevich types:**
  - CH at 600 pA from 30 ms, dt 0.1: 28 spikes in 300 ms; first burst at 33.8–45.2 ms, then 3-spike bursts every ≈32.6 ms.
  - IB at 550 pA: 48.5, 62.2, 90.3, 178.6, 252.0 ms.
  - RS at 85 pA: 94.2, 194.1, 294.7 ms.
- **HH, book scheme** (staggered exponential Euler, dt 0.02, 100 ms):

  | µA/cm² | Spikes | Times |
  |---|---|---|
  | 2.2 | 0 | |
  | 2.3 | 1 | 7.24 ms |
  | 6.2 | 3 | |
  | 6.3 | 6 | 2.56, 21.14, 40.06, 59.12, 78.2, 97.3 |
  | 18.9 | 9 | ISI ≈ 11.8 ms |

- **Nernst** (8.31·293/9.6e4): E_Na = 55.16 mV, E_K = −75.98 mV.
- **FitzHugh-Nagumo**, with ẋ1 = 3(x1 − x1³/3 + x2 + I) and ẋ2 = −(x1 + 0.8x2 − 0.7)/3:
  - I = 0: equilibrium (1.1994, −0.6243), J trace −1.58, det 1.35, stable spiral.
  - I = −0.4: equilibrium (0.9066, −0.2582), trace 0.268, det 0.857, unstable spiral; limit-cycle period 11.23.
  - Linear Hopf point: I ≈ −0.3465.
  - The book's printed numbers (τ ≈ −1.34, Δ ≈ 1.04; τ ≈ 0.51, Δ ≈ 0.99) differ from this Jacobian. The book's printed cubic "x³ + 0.25x − 0.875" omits a 1/3 factor, but its equilibria match. Acceptance therefore uses the equilibria and stability types, not the book's τ and Δ values.
- **Van der Pol**, c = 3: Jacobian at the origin [[3, 3], [−1/3, 0]] gives eigenvalues 2.618 and 0.382 (matching the book's eq. 7.49); period 8.86.
- **Unit conversion:** on the 100 pF `hh` patch, 1 µA/cm² = 100 pA. So 2.3 µA/cm² = 230 pA, and the Fig 4.4 pulse of 100 µA/cm² = 10 nA, beyond the `hh.bn` `i_e` range of ±5000 pA (hence D8 and L-stim).

## Coordinator rulings (2026-11-13)
D1–D10 are ACCEPTED exactly as recommended in §3 (D6 deferred as recommended). Recorded in docs/CONTRACT.md "Amendments" A1–A5. Book file path: /mnt/e/DL/nnBook2015_main.pdf.
