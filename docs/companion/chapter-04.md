# Chapter 4: Conductance Models of Spiking Neurons

Book pages 119-143. In BioNet: tutorial unit 4 (8 lessons, 70 steps), game world *Ion Channel Canyon*, labs *The squid axon: why firing starts at 52 Hz, never lower*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 14 |
| Figures | 12 (7 re-created by simulation, 3 as interactive widgets, 2 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 7 |
| Tables / equation groups | 2 / 3 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 14: 12 playable, 2 widget |
| Book examples (`examples/book_ch04_*`) with numeric book checks | 8 examples, 43 checks |

## Key simulations

![Fig 4.4 re-created in lesson 4.3: one 0.1 ms kick into the Hodgkin-Huxley patch, book curve dashed and simulation solid; fit RMSE 0.021 mV over 1249 points, within tolerance.](img/ch4-fig4-4-fit.png)

*Fig 4.4 re-created in lesson 4.3: one 0.1 ms kick into the Hodgkin-Huxley patch, book curve dashed and simulation solid; fit RMSE 0.021 mV over 1249 points, within tolerance.*

![Lesson 4.6, "Against the MATLAB reference": the book's staggered scheme rewritten for BioNet in the reader (Figs 4.8-4.9) and the simulated spike laid over the reference program's curve (Figs 4.11-4.12).](img/ch4-matlab-reference.png)

*Lesson 4.6, "Against the MATLAB reference": the book's staggered scheme rewritten for BioNet in the reader (Figs 4.8-4.9) and the simulated spike laid over the reference program's curve (Figs 4.11-4.12).*

![Lesson 4.7, "The jump": four HH patches between 620 and 1890 pA; firing starts abruptly near 52 Hz (type II). The reader's correction box explains why the book's "60 Hz" on p. 141 is 52 Hz.](img/ch4-type2-onset.png)

*Lesson 4.7, "The jump": four HH patches between 620 and 1890 pA; firing starts abruptly near 52 Hz (type II). The reader's correction box explains why the book's "60 Hz" on p. 141 is 52 Hz.*

![Book lab "The squid axon": at 6.3 uA/cm2 (630 pA) the axon makes 6 spikes in 100 ms and fires at 60 Hz, the book's numbers for steady firing.](img/ch4-lab-squid-axon.png)

*Book lab "The squid axon": at 6.3 uA/cm2 (630 pA) the axon makes 6 spikes in 100 ms and fires at 60 Hz, the book's numbers for steady firing.*

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 4.1 Introduction | 119-119 | [04.01 From circuits to a patch of membrane](../../tutorial/u04_conductance_models/t04_01_patch_model/reader.md) | lesson steps |
| 4.2 Equivalent neural circuits | 119-120 | [04.01 From circuits to a patch of membrane](../../tutorial/u04_conductance_models/t04_01_patch_model/reader.md) | lesson steps |
| 4.3 Hodgkin-Huxley model | 120-120 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) (intro)<br>[04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md) | lesson steps |
| 4.3.1 The resting potential | 121-123 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) | lesson steps |
| 4.3.2 The Nernst equation | 123-124 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) | lesson steps |
| 4.3.3 Generation of the AP: qualitative | 124-127 | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md) | lesson steps |
| 4.3.4 The HH equivalent circuit | 128-133 | [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md) | lesson steps |
| 4.3.5 Numerical simulation | 133-135 | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md) (steady-state forms)<br>[04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) (integration) | lesson steps |
| 4.3.6 Summing up the factors | 135-137 | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md): The feedback loop (read) | lesson steps |
| 4.4 Simulating impulse generation | 137-140 | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) | lesson steps |
| 4.5 Firing rate versus input current | 140-141 | [04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md) | lesson steps |
| 4.6 Annotated bibliography | 141-141 | [04.08 Review: IF, Izhikevich and HH side by side](../../tutorial/u04_conductance_models/t04_08_hh_review/reader.md): Further reading (read) | reading card<br><sub>Back matter: an annotated list of references for chapter 4, with no model or equation to simulate; shown as a reading card in t04_08.</sub> |
| 4.7.1 Reference implementation | 141-143 | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): Compare (check); Against the MATLAB reference (check); Why a reference implementation? (reflect) | lesson steps |
| 4.7.2 Background for the Nernst equation | 143-143 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): The Nernst equation (read); Nernst in a component (check); Rest follows E_K, partly (check) (appendix background, graded through the Nernst component steps) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 4.1 | 121 | The membrane potential measured inside a cell against the outside fluid, with a typical resting value near -70 mV. | drawing / card | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): Two forces (read) |  |  |
| 4.2 | 122 | Ions diffusing through a selective membrane build up a voltage that finally balances the concentration difference. | widget | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): Two forces (read) | [book_ch04_nernst](../../examples/book_ch04_nernst/) | `nernst.csv` |
| 4.3 | 125 | Growing current steps into a neuron: small steps give small voltage bumps, a large enough step triggers an action potential. | simulated | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): Three pushes (predict); Below and above (check) | [book_ch04_current_steps](../../examples/book_ch04_current_steps/) | planned |
| 4.4 | 127 | During an action potential the sodium conductance rises and falls first, the potassium conductance follows more slowly. | simulated | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): The order of the gates (check); One brief kick (check)<br>[04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) | [book_ch04_ap_conductances](../../examples/book_ch04_ap_conductances/) | `fig4_4.csv` |
| 4.5 | 128 | The Hodgkin-Huxley circuit of a membrane patch: capacitor, leak, and voltage-dependent sodium and potassium branches in parallel. | drawing / card | [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md): Five branches in parallel (read) |  |  |
| 4.6 | 136 | Steady-state values and time constants of the m, h and n gates as functions of membrane voltage. | widget (+S) | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md): Read the curves (read); Measure x∞ by clamping (check); The whole m∞ curve (check) |  |  |
| 4.7 | 136 | A flow chart of how voltage, gates, conductances and currents feed back on each other in the Hodgkin-Huxley model. | widget | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md): The feedback loop (read) |  |  |
| 4.8 | 138 | First half of a program that simulates the Hodgkin-Huxley model step by step. | simulated (code card) | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): The recipe (read); Compare (check); Against the MATLAB reference (check) |  | `fig4_11.csv` |
| 4.9 | 139 | Second half of the Hodgkin-Huxley simulation program. | simulated (code card) | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): The recipe (read); Compare (check); Against the MATLAB reference (check) |  | `fig4_11.csv` |
| 4.10 | 140 | Input current near the rheobase gives a few spikes; a somewhat larger current gives continuous firing that starts at a high rate. | simulated | [04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md): The jump (check)<br>[04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): The book's numbers (check) | [book_ch04_rheobase](../../examples/book_ch04_rheobase/) | `fig4_10_counts.csv`<br>`hh_fi_curve.csv` |
| 4.11 | 142 | The Hodgkin-Huxley simulation written in another programming language. | simulated (oracle) | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): Compare (check); Against the MATLAB reference (check) |  | `fig4_11.csv`<br>`fig4_11_6p3.csv` |
| 4.12 | 143 | The helper function that updates the gate rate constants in that program. | simulated (oracle) | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): Compare (check); Against the MATLAB reference (check) |  | `fig4_11.csv` |

## Tables

| Table | Title | Where |
|---|---|---|
| 4.1 | Ion concentrations and Nernst potentials | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): Potassium's battery (predict); Sodium's battery (predict); Nernst in a component (check) |
| 4.2 | Hodgkin-Huxley constants | [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md) (bound to `bionet.hh` params) |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 4.1-4.5 | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) |
| 4.6-4.16 | [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md) |
| 4.17-4.25 | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md) (forms)<br>[04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) (integration) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 4.1 | Resting potential, diffusion vs drift | p.121–123 Figs 4.1–4.2 | no | **widget** | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): Two forces (read) |  |
| 4.2 | Nernst equation; Table 4.1 E_Na 55.2, E_K −75.9 mV (4.2–4.5) | p.123–124 | yes | playable | [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md): Nernst in a component (check); Rest follows E_K, partly (check)<br>Lab [The squid axon: why firing starts at 52 Hz, never lower](../../lessons/12_book_ch4_hh/lesson.json): Check: both batteries (check)<br>Boss [Squid Axon Showdown](../../game/bosses/b4_squid_axon/lesson.json): Predict: the potassium battery (predict) | Boss *Squid Axon Showdown*<br>Minigame *The charge of one ion*<br>Minigame *Two values for one battery* |
| 4.3 | Increasing current steps; threshold (Fig 4.3) | p.124–126 | yes | playable | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): Below and above (check) |  |
| 4.4 | AP with g_Na and g_K time courses; 100 µA/cm² for 0.1 ms pulse | p.127, 140 Fig 4.4 | yes | playable | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): The order of the gates (check); One brief kick (check) | Badge *All or None* |
| 4.5 | HH circuit, specific units, Table 4.2 (4.6–4.10) | p.128–131 Fig 4.5 | yes | playable | [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md): No sodium, no spike (check); Potassium sets the pace (check) | Minigame *Parts of the squid circuit* |
| 4.6 | Gating kinetics α/β (4.11–4.15); Q10 = 3 factor 3.82 | p.131–133 | yes | playable | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): Warm the squid (try)<br>[04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md): No sodium, no spike (check); Gates that open and close (read)<br>Example [Temperature: a warm spike is a narrow spike](../../examples/book_ch04_temperature/example.json) |  |
| 4.7 | m∞, h∞, n∞ and τ vs V′ (4.23–4.25) | p.134–136 Fig 4.6 | yes | playable | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md): Measure x∞ by clamping (check); The whole m∞ curve (check) |  |
| 4.8 | Equation-flow diagram | p.136 Fig 4.7 | no | **widget** | [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md): The feedback loop (read) |  |
| 4.9 | Staggered exponential-Euler HH (σ1, σ2; Figs 4.8–4.9) | p.133–140 | yes | playable | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): Compare (check) | Minigame *Staggered gates* |
| 4.10 | MATLAB reference implementation | p.141–143 Figs 4.11–4.12 | yes | playable | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): Against the MATLAB reference (check) | Minigame *The reference program* |
| 4.11 | Rheobase 2.3 µA/cm²; 6.3 sustained ≈60 Hz; 3× ≈90 Hz | p.140–141 Fig 4.10 | yes | playable | [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md): The book's numbers (check)<br>[04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md): The jump (check); Three times the current (check)<br>Lab [The squid axon: why firing starts at 52 Hz, never lower](../../lessons/12_book_ch4_hh/lesson.json): Check: the rheobase (check)<br>Boss [Squid Axon Showdown](../../game/bosses/b4_squid_axon/lesson.json): Mission 2: a rhythm of 60 (challenge) | Boss *Squid Axon Showdown* |
| 4.12 | Type II f-I curve | p.141 | yes | playable | [04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md): The whole curve (check)<br>Boss [Squid Axon Showdown](../../game/bosses/b4_squid_axon/lesson.json): Mission 3: catch the jump (check) | Boss *Squid Axon Showdown* |
| 4.13 | Absolute and relative refractory periods | p.124, 127 | yes | playable | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): Sweep the gap between two kicks (check); How long must a kick be at rest? (check); Right after a spike, kick harder (check); Absolute and relative (read) |  |
| 4.14 | After-hyperpolarization | p.127 | yes | playable | [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md): One brief kick (check) |  |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **4.1 Resting potential, diffusion vs drift** (widget). gaps.json records no gap text for this item; its evidence is an interactive widget or reading step.
- **4.8 Equation-flow diagram** (widget). gaps.json records no gap text for this item; its evidence is an interactive widget or reading step.

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [One action potential and its conductances](../../examples/book_ch04_ap_conductances/) | A 0.1 ms pulse of 10 nA starts one action potential; sodium conductance opens first, potassium follows. | 4.4, 4.9 | 4.4 | 4 |
| [Increasing current steps: the threshold](../../examples/book_ch04_current_steps/) | Six current steps of growing size charge the membrane like a capacitor until the fifth one reaches threshold. | 4.3 | 4.3 | 3 |
| [Nernst potentials of the squid axon](../../examples/book_ch04_nernst/) | Two ions with different concentration ratios give two batteries: sodium near +55 mV and potassium near -76 mV. | 4.2 | Table 4.1 | 2 |
| [Refractory periods: two pulses in a row](../../examples/book_ch04_refractory_pairs/) | A second pulse right after a spike fails, even if it is very strong; later it works if it is big, and even later a normal pulse works. | 4.13 |  | 6 |
| [Rheobase and the lowest sustained firing rate](../../examples/book_ch04_rheobase/) | At 2.3 uA/cm2 the squid axon fires one spike; from 6.3 uA/cm2 it fires steadily, never slower than about 52 Hz. | 4.11, 4.10 | 4.10, 4.11 | 8 |
| [Temperature: a warm spike is a narrow spike](../../examples/book_ch04_temperature/) | The same pulse gives a spike about 2.3 ms wide at 6.3 C and about 0.65 ms wide at 18.5 C. | 4.6, 4.4 | 4.4 | 6 |
| [Type II excitability: the firing-rate curve](../../examples/book_ch04_typeII_fI/) | Ten constant currents show that Hodgkin-Huxley neurons start firing at about 52 Hz and cannot fire more slowly. | 4.12, 4.11 | 4.10 | 5 |
| [Voltage clamp: gating curves](../../examples/book_ch04_vclamp_gating/) | Holding the voltage at five levels shows how fast and how far the sodium and potassium gates move. | 4.7 | 4.6 | 9 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [The squid axon: why firing starts at 52 Hz, never lower](../../lessons/12_book_ch4_hh/lesson.json) | 10 | 8 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [04.01 From circuits to a patch of membrane](../../tutorial/u04_conductance_models/t04_01_patch_model/reader.md) | 6 | 2 | 4.1, 4.2 (119-120) |
| [04.02 Why there is a resting potential: the Nernst equation](../../tutorial/u04_conductance_models/t04_02_resting_nernst/reader.md) | 9 | 5 | 4.3.1, 4.3.2, 4.7.2 (120-124, 143) |
| [04.03 The action potential, qualitatively](../../tutorial/u04_conductance_models/t04_03_ap_story/reader.md) | 14 | 10 | 4.3.3 (124-127) |
| [04.04 The Hodgkin-Huxley circuit and its gates](../../tutorial/u04_conductance_models/t04_04_hh_circuit/reader.md) | 9 | 4 | 4.3.4 (128-133) |
| [04.05 Steady states and time constants of the gates](../../tutorial/u04_conductance_models/t04_05_gating_curves/reader.md) | 8 | 4 | 4.3.5 (part), 4.3.6 (133-137) |
| [04.06 Simulating HH step by step](../../tutorial/u04_conductance_models/t04_06_hh_numerics/reader.md) | 10 | 5 | 4.3.5, 4.4, 4.7.1 (133-143) |
| [04.07 Rheobase, repetitive firing and type II neurons](../../tutorial/u04_conductance_models/t04_07_fi_type2/reader.md) | 8 | 6 | 4.5 (140-141) |
| [04.08 Review: IF, Izhikevich and HH side by side](../../tutorial/u04_conductance_models/t04_08_hh_review/reader.md) | 6 | 2 | 4.6 (141), 2.4.3 (69) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
