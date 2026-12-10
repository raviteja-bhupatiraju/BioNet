# Beyond the book

[Back to the companion overview](README.md)

BioNet's first goal is to make every page of *Brain Simulation* runnable. Getting there meant building things the book does not
ask for: mechanisms it names but does not model, more numerical methods than it derives, a second engine to check the first, a
component language, a GPU backend and a game around it all. This page lists those additions, each with the files and tests that back it up.

## 1. Mechanisms the book describes in words, made runnable

The book discusses several synaptic mechanisms qualitatively (chapter 3, pp. 99-111) without giving a simulation. BioNet implements
each one as a component with a derivation and a book example with numeric checks.

| Mechanism | Book | Component | Example / lesson | What you can do |
|---|---|---|---|---|
| NMDA receptor with voltage-dependent Mg²⁺ block | pp. 109-111 | `components/nmda_cond.bn` | `examples/book_ch03_nmda_mg_block`, lesson `t03_15_nmda_plasticity` | Glutamate alone at rest opens almost nothing; depolarise the cell and the block lifts (coincidence detection) |
| Short-term facilitation and depression (Tsodyks-Markram) | pp. 99, 108-109 | `components/stp_tm.bn` | `examples/book_ch03_short_term_plasticity` | The same 10-spike burst grows on a facilitating synapse and shrinks on a depressing one |
| Early and late LTP (two-timescale weight with tagging) | pp. 110-111 | `components/ltp_early_late.bn` | `examples/book_ch03_early_late_ltp` | A strong tetanus is consolidated into late LTP; a weak one decays back |
| BCM rule | pp. 16, 108 | `components/bcm.bn` | `examples/book_ch03_tetanus_ltp_ltd` | A sliding threshold separates potentiation from depression |
| Quantal (binomial) release | section 3.6, eqs 3.39-3.42 | `components/quantal_syn.bn` | `examples/book_ch03_quantal`, `t03_16_quantal_release` | Count failures and compare with 0.8¹⁰ |
| Dual-exponential conductance | p. 86 | `components/dual_exp_cond.bn` | `examples/book_ch03_exp_waveform`, `t03_03_alpha_conductance` | Separate rise and decay times |
| Correlated Poisson inputs (shared mother process) | p. 107 (input for Song et al. 2000) | `components/poisson_corr.bn` | `examples/book_ch03_song_correlation` | Correlated inputs win under STDP |
| Membrane noise (Euler-Maruyama) | optional item 3.34 | `components/lif_noise.bn` | `examples/book_ch03_quantal` | Irregular firing from a noisy membrane |
| Voltage clamp | ch. 4, Fig 4.6 | `components/hh_vclamp.bn` | `examples/book_ch04_vclamp_gating`, `t04_05_gating_curves` | Measure m∞ and τ point by point, as Hodgkin and Huxley did |

![NMDA coincidence detection: the same glutamate opens about 6 times more NMDA conductance in a depolarised cell](img/ch3-nmda-coincidence.png)

![Early and late LTP: a weak burst fades, a long burst leaves a lasting change](img/ch3-early-late-ltp.png)

Beyond the book's own models, the library adds the adaptive exponential IF (`adex.bn`, Brette and Gerstner 2005), the quadratic IF
(`qif.bn`), resonate-and-fire (`resonate_fire.bn`, Izhikevich 2001), the Izhikevich 2007 conductance form (`izh2007_cond.bn`), rate
units, a rate-based Hebbian rule (`hebb_rate.bn`, eq 3.25) and a surrogate-gradient LIF layer for gradient-based training
(`surrogate_lif.bn`). Twenty examples outside the book (Brunel's E-I balance, a synfire chain, a half-centre oscillator,
winner-take-all, an inhibition-stabilised network, an Izhikevich zoo and others) and seven introductory labs (`lessons/00`-`06`)
give students a way in before chapter 2.

## 2. More numerical methods than the book derives

The book derives forward Euler, exponential Euler, backward Euler and Crank-Nicolson for the cable, and the Hines algorithm for
trees. BioNet implements all of them as selectable solvers and lets the student switch between them live.

- **Theta method for cables and trees** (`engine-julia/src/cable.jl`, used by `components/cable_passive.bn` and
  `components/cable_hh.bn`): one live parameter `theta` selects forward Euler (0), Crank-Nicolson (0.5) or backward Euler (1)
  (book eq 5.69); the ends can be sealed, clamped (Dirichlet) or driven; up to 32 segments of different length and radius form a
  cable, a branched tree or several cables; a *heat mode* reproduces the dimensionless examples of section 5.3.
- **Hines elimination in O(n)** (`hines_order`, `hines_solve!` in `cable.jl`, book Fig 6.17) with the back substitution corrected
  for trees (see [errata](errata.md), p. 235), verified against dense Gaussian elimination (`engine-julia/test/test_cable.jl`,
  "CN vs dense oracle").
- **Both active-cable schemes of the book**: scheme 0 (gates advanced with Vⁿ) and scheme 1 (book Fig 5.22, with the σ indexing
  fixed), selectable per population.
- **Per-component solvers from the component language**: exact linear integration, exponential Euler, Euler and RK4
  (`bionet_core::ir::Solver`; code in `crates/bionet-codegen-julia/src/solver.rs`). Lessons use this to put the book's integrator
  side by side with RK4 (`t04_06_hh_numerics`, "Compare") or to show forward Euler blowing up past η = 1/2 (`t05_06_stability`).
- **Analysis instruments** the book draws by hand: phase planes with nullclines and vector fields, bifurcation diagrams, space-time
  plots of a cable, voltage profiles, f-I sweep curves, gating curves, ISI histograms, PSTHs and difference traces
  (`crates/bionet-app/src/instruments/spec.rs`).

![Phase plane of the FitzHugh-Nagumo model with nullclines and a trajectory](../guide/img/instrument-phase-plane-fhn.png)

![Space-time plot of an action potential travelling along a cable](../guide/img/instrument-space-time.png)

## 3. A GPU backend that gives the same bits as the CPU

The Julia engine has an optional CUDA backend (`engine-julia/ext/BioNetEngineCUDAExt`, plan `docs/plans/gpu.md`). It is a package
extension, so CUDA is loaded only for networks large enough to benefit (`BIONET_BACKEND=auto|cpu|gpu`, `engine-julia/src/backend.jl`).
Kernels follow the same step semantics as the CPU, and the tests assert identical bit patterns, not tolerances
(`engine-julia/test/test_gpu.jl`, e.g. `bits(sim.pops[1].p_m) == 0x3FEFD7246927D28B`).

Recorded benchmarks (`engine-julia/bench/results-gpu-2026-11-13-p100.txt`, `...-rtx4090.txt`): all 17 cases on each card report
`hash_equal=true` against the CPU run. On the P100, 10 million LIF neurons step 8.4 times faster than on 8 CPU threads, and a
network of 2 million neurons with 10⁹ synapses 5.1 times faster.

## 4. Determinism and a second engine as an oracle

- `crates/bionet-ref` is an independent pure-Rust reference simulator with its own `exp`, implementing the shared step semantics
  BNSS-1 (`docs/plans/refengine.md`, section 3). The Rust and Julia golden tests assert the same 64-bit state and spike hashes
  (`crates/bionet-ref/tests/suite/golden.rs`, `engine-julia/test/test_golden.jl`).
- Results are bit-identical for any number of threads (`engine-julia/test/test_threads.jl`), seek works by snapshot plus
  deterministic replay (`test_checkpoint.jl`), serial stepping allocates nothing (`test_alloc.jl`), and random numbers come from
  counter-based streams keyed by the seed and the population or projection name.
- In the application this means that, on a given machine, a student's Poisson raster, a teacher's demo and the automated check show the same spikes (generated component code is bit-exact per machine; the built-in components also across machines, see `docs/plans/julia-engine.md`).

## 5. A component language and code generation

Models are written as text components (`components/*.bn`) in a small language with units:

- `crates/bionet-dsl` parses, unit-checks (dimensional analysis on mV, ms, nS, pA, ...), whitelist-checks and lowers a component
  to an intermediate representation; it also renders the equations for the inspector.
- `crates/bionet-codegen-julia` turns that representation into one specialised Julia module per component (golden-tested in
  `crates/bionet-codegen-julia/tests/golden`), which the engine loads at run time with no per-step allocation.
- Every component documents itself: a one-line summary, a paragraph, a **derivation** (with the book's equation numbers where they
  apply), a **grounding** note (what is established, what is abstracted, what is an engineering choice) and a named
  **misconception** that the inspector and docs panel show next to the parameters.
- Live parameters change without recompiling; recompile-only parameters are baked in as constants and re-hashed.

## 6. A game layer around the book

The same lessons are also playable as a campaign (`game/`, plan `docs/plans/game.md`):

- **8 worlds and a summit**, one world per unit (Cortex City, Spike Springs, Synapse Straits, Ion Channel Canyon, Cable Coast,
  Dendrite Forest, Phase-Plane Peaks), with the lessons as levels and stars for predictions and challenges.
- **8 boss levels** that recombine a chapter's skills (for example *Squid Axon Showdown*: find the rheobase by a sweep, hold 60 Hz,
  then catch the type II jump), ending in *The Model Chooser* (pick the simplest model that answers a question).
- **4 game labs** (Circuit Detective, Fast Synapses, Myelin Wrap, Shrink the Cable).
- **50 minigames**: 22 *sequence* puzzles that rebuild the book's listings and algorithms line by line (Thomas, Hines, the HH loop,
  STDP traces), 16 *spot the slip* puzzles built from the [errata](errata.md), 9 Fermi *estimates* (neurons in the brain, the
  100-step argument, the length constant, the cost per ms of each model) and 3 hotspot hunts on original anatomical diagrams.
- **57 badges**, spaced-repetition review with distractors drawn from real misconceptions (`game/review/distractors.json`), and a
  coverage map from every book item to the game nodes and badges that exercise it (`game/coverage_game.json`, checked by
  `crates/bionet-game-check`).

![The campaign map: Cortex City, the levels of unit 1 with their stars and minigames, and the boss](img/game-map.png)

![Boss level *Calm the Cortex*: missions that recombine the chapter 1 skills](img/game-boss.png)

![A sequence puzzle: put the lines of a book listing in order](../guide/img/minigame-put-in-order.png)

## 7. Tools for teachers

- A teacher view with a Class tab (progress per student and lesson), class settings, an opt-in class board, imports of student
  progress files and exports for grading, and a **Misconceptions** tab that lists, per lesson, how many students still hold the misconception
  the lesson names, with the correct view and the book pages ([teacher guide](../guide/teacher-guide.md)).
- Profiles for shared classroom machines, a notes export per lesson, a glossary of 176 terms with book page references, and an
  *Explain* card for every numbered equation in the readers.
- Accessibility: text size, reduced motion, high-contrast theme, light and dark themes, keyboard help.

![The teacher view: progress of a class per lesson](../guide/img/teacher-class-tab.png)

## 8. Verification tooling

| Tool | What it checks |
|---|---|
| `crates/bionet-book-check` | Runs every book example and book lab on the Julia engine, evaluates the 598 `book_checks`, grades every lab step, reports by book item |
| `crates/bionet-book-stim-check` | Each stimulus electrode (`components/stim_*.bn`) delivers its closed-form waveform on the Julia engine |
| `crates/bionet-audit-check` | Every evidence reference of the coverage audit resolves, and each recorded status matches the real step kinds |
| `crates/bionet-tutorial-check` | Tutorial data, reader lints (including a writing-level lint), widget expressions and the reference playthrough of every lesson |
| `crates/bionet-lessons-check` | Every lab plays to completion with its reference solution |
| `crates/bionet-game-check` | Worlds, bosses, minigames, badges and the game coverage map |
| `book/reference/test_reference.py` | The independent Python re-implementations reproduce the book's numbers |

In total the repository has about 1,320 Rust `#[test]` functions and 573 Julia `@test` assertions (counted with grep).
