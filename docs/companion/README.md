# BioNet: a simulation companion to *Brain Simulation*

*Anthony S. Maida, Brain Simulation: Essential Modeling Techniques for Computational Neuroscience (draft of May 3 2025).*

BioNet is a desktop neural simulator (a Rust/egui application with a Julia simulation engine) that was built to make this book
**simulatable from the first page to the last**. Every section of the seven chapters is attached to an interactive lesson step,
every figure is re-created by a live simulation, an interactive widget or an original drawing, and every numbered claim the book
makes about a model (a spike time, a rheobase, a length constant, a conduction speed, a Hopf point) is checked against the running
simulation, both inside the lessons and by an automated harness that replays the book's own numbers.

This folder is the book's view of BioNet: one page per chapter mapping each section, figure, table and equation to the exact
place in the software that simulates it, with the status recorded by the coverage audit. The user guides for students and teachers
are in [docs/guide](../guide/README.md).

![The course map and book map: each section of the book with its pages and coverage status](../guide/img/course-book-map.png)

## Contents

| Page | What it covers |
|---|---|
| [Chapter 1: The Brain as Computer](chapter-01.md) | pp. 11-40 |
| [Chapter 2: Idealized Spiking Neurons](chapter-02.md) | pp. 41-74 |
| [Chapter 3: Idealized Synapses](chapter-03.md) | pp. 75-117 |
| [Chapter 4: Conductance Models of Spiking Neurons](chapter-04.md) | pp. 119-143 |
| [Chapter 5: Modeling Dendritic and Axonal Cables](chapter-05.md) | pp. 145-202 |
| [Chapter 6: Modeling an Isolated Biological Neuron](chapter-06.md) | pp. 203-251 |
| [Chapter 7: Dynamical System Models of Neural Spiking](chapter-07.md) | pp. 253-280 |
| [Beyond the book](beyond-the-book.md) | What BioNet adds: mechanisms the book only describes, solvers, GPU backend, component language, game, teacher tools, determinism |
| [Errata found by re-creating the book](errata.md) | 37 places where the simulation and the printed text disagree, by page |

## The book in numbers

All numbers below are computed from the repository's data files (`tutorial/coverage.json`, `tutorial/figures.json`,
`tutorial/tutorial.json`, `crates/bionet-audit-check/data/gaps.json`, `examples/*/example.json`, `game/**`, `components/*.bn`),
not estimated.

| | |
|---|---|
| Tutorial | 8 units (preface + 7 chapters), **78 lessons, 663 steps**, of which **360 are graded**: 144 predictions, 165 checkpoints, 32 manipulations, 19 challenges |
| Sections | 154 rows covering every section and subsection: 143 taught in lesson steps, 11 back-matter or draft-stub sections shown as reading cards (each with a recorded reason) |
| Figures | **114 of 114** placed: 63 re-created by simulation, 24 as interactive widgets, 27 as original drawings or reading cards (book figures are cited, never copied) |
| Book curves | 43 figures carry a reference CSV (41 files in `book/reference/out/`, produced by independent Python re-implementations of the book's listings) for a live fit; 17 more are planned |
| Tables, equations | 10 of 10 tables and all 53 equation groups mapped to lessons (Table 4.2 is bound live to the `bionet.hh` parameters, Table 2.1 to the Izhikevich presets) |
| Audit items | 125 book items (claims, models, numbers, listings): **117 playable** as graded steps, 1 partial, 7 shown only as widgets; of the **103 core items, 102 are playable** and 1 is partial |
| Book examples | 70 ready-to-run book networks (of 90 examples) carrying **598 numeric `book_checks`** against the book |
| Labs | 8 book labs (96 steps) that retell a chapter as one guided experiment, plus 7 introductory labs |
| Game | 8 worlds and a summit (one world per unit), 8 boss levels, 4 game labs, 50 minigames (22 sequence puzzles, 16 spot-the-slip, 9 estimates, 3 hotspot hunts), 57 badges |
| Components | 68 neuron, synapse, plasticity, stimulus and cable components written in BioNet's component language; every one carries a derivation, a grounding note (what is established, what is abstracted) and a named misconception, and 47 cite the book's pages or equations |
| Reader | 78 reader pages that re-derive the book's equations, 176 glossary terms with book page references, 37 erratum boxes |

## How the book maps onto BioNet

| Book | BioNet | Where |
|---|---|---|
| A chapter | A tutorial unit and a game world | `tutorial/u0N_*`, `game/worlds/w0N_*.json` |
| A section | A lesson (usually one lesson per one to three sections) with a **reader page** that follows the book's argument and cites its pages | `tutorial/u*/t*/reader.md` |
| A derivation or listing | A reader block with the equations (rendered math, an *Explain* card per numbered equation) and a lesson step that runs it | reader + `lesson.json` |
| A figure | *Simulated*: a lesson step whose run re-creates it, overlaid with the book curve and fitted (RMSE) when a reference CSV exists. *Widget*: an explorer the student drives. *Drawing*: an original SVG or a reading card | `tutorial/figures.json` |
| A numeric claim | A prediction (the student commits to a number first), then a checkpoint that measures it in the simulation within a stated tolerance | lesson steps |
| A chapter's storyline | A book lab: one network, a dozen steps, from prediction to challenge | `lessons/1N_book_*` |
| A model in the book | A component (`.bn`), a book example with numeric checks, and the lesson that builds it | `components/`, `examples/book_chNN_*` |
| A chapter review | A boss level that recombines the chapter's skills, plus minigames (order the steps of a listing, spot the slip, estimate a number) | `game/bosses`, `game/minigames` |

Each lesson step is one of six kinds: *read*, *predict* (lock a numeric or multiple-choice guess before running), *check*
(run the simulation and test a measured quantity against the book), *try* (change a parameter and watch), *challenge* (reach a
target behaviour by tuning), and *reflect* (a short written answer). The chapter pages list the kind next to every step.

![Fig 4.4 re-created on the Julia engine: book curve dashed, simulation solid, fit RMSE 0.021 mV](img/ch4-fig4-4-fit.png)

![Fig 2.13 re-created: the chattering Izhikevich cell over the book curve, fit RMSE 3.70 mV](img/ch2-fig2-13-chattering-fit.png)

### Chapter summary

| Chapter | Lessons / steps | Sections | Figures (sim / widget / drawing) | Book curves | Audit items playable | Book examples (checks) | Labs |
|---|---|---|---|---|---|---|---|
| [1 The Brain as Computer](chapter-01.md) | 7 / 63 | 17 | 17 (3 / 2 / 12) | 0 | 9 of 10 | 1 (2) | none |
| [2 Idealized Spiking Neurons](chapter-02.md) | 13 / 113 | 24 | 15 (10 / 2 / 3) | 5 | 21 of 22 | 11 (42) | ch. 2, noise |
| [3 Idealized Synapses](chapter-03.md) | 17 / 155 | 28 | 11 (7 / 1 / 3) | 0 | 33 of 34 (1 partial) | 26 (161) | synapses, plasticity, noise |
| [4 Conductance Models](chapter-04.md) | 8 / 70 | 14 | 12 (7 / 3 / 2) | 7 | 12 of 14 | 8 (43) | squid axon |
| [5 Cables](chapter-05.md) | 13 / 114 | 30 | 26 (20 / 5 / 1) | 17 | 17 of 17 | 11 (170) | cables |
| [6 An Isolated Neuron](chapter-06.md) | 10 / 72 | 25 | 24 (9 / 10 / 5) | 8 | 12 of 13 | 6 (98) | compartments |
| [7 Dynamical Systems](chapter-07.md) | 9 / 69 | 14 | 9 (7 / 1 / 1) | 6 | 13 of 15 | 7 (82) | dynamics |

Chapter 1 is largely anatomical and descriptive (cortex, columns, maps), which is why most of its figures are original drawings and
interactive diagrams rather than simulations; its quantitative claims (the refractory ceiling, the 100-step argument, population
rate codes, the Adrian curve) are still run and graded.

The preface ("Relation to other books") is the welcome lesson `t00_01_welcome`; the bibliography and index live on as the
glossary (`tutorial/glossary.json`) and each reader's reference list.

## How fidelity is verified

BioNet does not ask to be trusted. Several independent layers check that what a student sees is what the book says.

1. **Numeric book checks on the Julia engine.** `crates/bionet-book-check` runs every book example and every book lab on the real
   Julia engine through the same host the application uses, evaluates the `book_checks` of each `example.json` (598 assertions:
   probe values at given times, peaks, spike counts and times, rates, ISIs, crossing times and conduction velocities, trace
   differences, reference traces) and grades every lab step with the same checker the application uses. Its JSON report is indexed by
   book item, so a failing check names the page it contradicts. Latest full run (`bionet-book-check --all`, 2026-11-14):
   **90 of 90 examples and 8 of 8 book labs pass, 0 failures**, in 923 s on the build server.
2. **Independent re-implementations of the book's listings.** `book/reference/*.py` re-implements the book's MATLAB/Python
   programs (integrate-and-fire and Izhikevich, Hodgkin-Huxley, the heat equation and cable solvers, compartments and the Hines
   solve, the chapter 7 systems) without sharing code with BioNet and writes the reference curves in `book/reference/out/`;
   `test_reference.py` pins the numbers other lanes rely on.
3. **Live figure fits.** In a lesson, *Reproduce* runs the figure's step, draws the book curve dashed under the simulated curve and
   reports RMSE and the largest deviation; the fit passes when the RMSE is within 5% of the book curve's range
   (`crates/bionet-app/src/tutorial/figure.rs`). Cable figures are fitted position by position against their own compartment.
   Three fits stay outside tolerance for documented reasons, not errors: Figs 5.16-5.17 (the book starts its spikes by setting end
   rows, the lesson by current pulses), Fig 7.7 (the onset near a subcritical Hopf bifurcation shifts with rounding, 911 vs 918 ms)
   and the update-order variant of Fig 2.13 (the book's point about updating v and u in sequence); see the chapter notes.
4. **A second engine as an oracle.** `crates/bionet-ref` is a deterministic single-threaded pure-Rust simulator that implements the
   same step semantics (BNSS-1, `docs/plans/refengine.md`) as the Julia engine, with its own `exp` so results do not depend on the
   platform's math library. Both engines pass the same golden tests, down to identical 64-bit state and spike hashes
   (`crates/bionet-ref/tests/suite/golden.rs` and `engine-julia/test/test_golden.jl` assert the same values). The introductory
   lessons also run on this engine as an offline "practice engine".
5. **Determinism.** The Julia engine gives bit-identical results for any thread count (`engine-julia/test/test_threads.jl` hashes
   the state in child processes started with different thread counts), seeks by snapshot and deterministic replay
   (`test_checkpoint.jl`), allocates nothing per step in serial mode (`test_alloc.jl`), and draws random numbers from counter-based
   streams keyed by seed and population, so a Poisson raster in a lesson is the same on every student's machine.
6. **GPU bit-exactness.** The optional CUDA backend (`engine-julia/ext/BioNetEngineCUDAExt`) is tested to produce the same bits as
   the CPU (`engine-julia/test/test_gpu.jl` compares exact `Float64` bit patterns); the recorded benchmarks on an NVIDIA P100 and an
   RTX 4090 (`engine-julia/bench/results-gpu-*.txt`) report `hash_equal=true` for all 17 cases on each card, up to 10 million neurons
   and up to 10⁹ synapses.
7. **The coverage record cannot drift.** `crates/bionet-audit-check` resolves every evidence reference in `gaps.json` against the
   lesson, lab, boss and example files and recomputes the status from the step kinds, so an item marked *playable* really is a graded
   step. `bionet-tutorial-check`, `bionet-lessons-check` and `bionet-game-check` play every lesson's reference solution, lint the
   readers and validate the game data.

In total the repository has about 1,320 Rust `#[test]` functions and 573 Julia `@test` assertions (counted with grep).

## What is not (yet) fully graded

The audit is explicit about the remaining gaps; the chapter pages quote the recorded reasons.

- **1 partial item, 3.26 Song latency reduction (p. 107):** graded in the plasticity lab (`lessons/16_book_ch3_plasticity`, step
  `song`), but the tutorial lesson `t03_14_stdp_many_inputs` has three planned steps (S4, S6, S7) that were never authored, and it
  does not link the lab.
- **7 widget-only items**, all optional: 1.8 orientation columns and maps, 2.17 the cost per millisecond of IF, Izhikevich and HH
  (estimated in minigames; measuring it needs an engine-statistics instrument), 4.1 diffusion versus drift, 4.8 the equation-flow
  diagram, 6.13 the pseudocode appendices and alternative derivations, 7.13 the Poincaré-Bendixson trapping region, 7.15 the matrix
  appendix.
- **11 reading cards**: annotated bibliographies, further-reading lists, two draft stubs (1.4.1, 5.2.6 "Unfinished") and the
  alternative derivations of 6.16; each has a recorded exception in `coverage.json`.
- **17 figures** have a reference curve marked as planned (`csv_planned`) rather than produced.

## Screenshots

The screenshots on the chapter pages were rendered headless from the real application running the real Julia engine
(`bionet-app --headless --shot comp_all`, scenes in `crates/bionet-app/src/companion_shots.rs`): each scene opens a lesson, book lab
or example, runs the step's experiment to the end and renders the window. Images from the user guide are reused where they
already show the right thing.
