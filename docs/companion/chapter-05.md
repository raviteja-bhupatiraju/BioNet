# Chapter 5: Modeling Dendritic and Axonal Cables

Book pages 145-202. In BioNet: tutorial unit 5 (13 lessons, 114 steps), game world *Cable Coast*, labs *Cables: how voltage spreads and how action potentials travel*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 30 |
| Figures | 26 (20 re-created by simulation, 5 as interactive widgets, 1 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 17 |
| Tables / equation groups | 2 / 11 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 17: 17 playable |
| Book examples (`examples/book_ch05_*`) with numeric book checks | 11 examples, 170 checks |

## Key simulations

![Lesson 5.3, "Exponential decay": steady voltage along a passive dendrite falls to 37%, 14% and 5% at 1, 2 and 3 mm, one length constant apart (Fig 5.2).](img/ch5-length-constant.png)

*Lesson 5.3, "Exponential decay": steady voltage along a passive dendrite falls to 37%, 14% and 5% at 1, 2 and 3 mm, one length constant apart (Fig 5.2).*

![Lesson 5.5, "Run forward Euler": the book's heat-equation example on a 21-point rod; the peak drops to 0.35 after 15 steps and 0.25 after 40, left and right staying mirror images (Fig 5.5a).](img/ch5-heat-forward-euler.png)

*Lesson 5.5, "Run forward Euler": the book's heat-equation example on a 21-point rod; the peak drops to 0.35 after 15 steps and 0.25 after 40, left and right staying mirror images (Fig 5.5a).*

![Lesson 5.6, "The zig-zag": one step past the stability limit (eta > 1/2) the middle point climbs to 0.55 and its neighbours dip below zero: forward Euler is producing numbers that are simply wrong.](img/ch5-unstable.png)

*Lesson 5.6, "The zig-zag": one step past the stability limit (eta > 1/2) the middle point climbs to 0.55 and its neighbours dip below zero: forward Euler is producing numbers that are simply wrong.*

![Lesson 5.8, "Twice the forward-Euler limit": at a step that breaks forward Euler, Crank-Nicolson with a sealed end stays calm and matches the exact answer to 4 digits (Fig 5.10b).](img/ch5-crank-nicolson.png)

*Lesson 5.8, "Twice the forward-Euler limit": at a step that breaks forward Euler, Crank-Nicolson with a sealed end stays calm and matches the exact answer to 4 digits (Fig 5.10b).*

![Lesson 5.10, "Time courses (Fig 5.13)": two steady inputs on a real dendrite. At x = 1 mm the local input gives 7.96 mV; 20 ms in, the local response is past 80% of its final value, the remote one only 37%.](img/ch5-time-courses.png)

*Lesson 5.10, "Time courses (Fig 5.13)": two steady inputs on a real dendrite. At x = 1 mm the local input gives 7.96 mV; 20 ms in, the local response is past 80% of its final value, the remote one only 37%.*

![Lesson 5.12, "They vanish": two action potentials launched from both ends of a 4 mm active cable meet and annihilate (Figs 5.16-5.17). The fit readout in this screenshot predates the per-position fit (see the note below).](img/ch5-colliding-aps.png)

*Lesson 5.12, "They vanish": two action potentials launched from both ends of a 4 mm active cable meet and annihilate (Figs 5.16-5.17). The fit readout in this screenshot predates the per-position fit (see the note below).*

![Book lab "Cables", "Check: speed and annihilation": the conduction speed between two points of the axon is checked against 0.4726 mm per ms, and both spikes vanish where they meet.](img/ch5-lab-speed.png)

*Book lab "Cables", "Check: speed and annihilation": the conduction speed between two points of the axon is checked against 0.4726 mm per ms, and both spikes vanish where they meet.*

> **Note on figure fits.** The first render flagged Figs 5.16-5.17 (lesson 5.12, colliding spikes) at RMSE 48.8 mV because the fit compared every cable position against compartment 0. Matched per position it is 9.27 mV against a 6.28 mV tolerance. The remainder is a genuine modelling difference: the lesson starts the spikes with current pulses at the ends, the book's program by setting its end rows, so the threshold crossing at x = 0 is 0.43 vs 0.14 ms (0.06 ms at the centre), the end peaks are 38 vs 50.6 mV, and the speeds are 0.473 vs 0.458 mm/ms (3%). The annihilation itself, which is what the figure shows, is reproduced.

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 5.1 Introduction | 145-146 | [05.01 Why a neuron is not a point](../../tutorial/u05_cables/t05_01_why_cables/reader.md) | lesson steps |
| 5.2 The linear cable equation | 146-147 | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md) | lesson steps |
| 5.2.1 Deriving the cable equation | 148-150 | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md) | lesson steps |
| 5.2.2 Physiologically convenient terms | 150-152 | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md): Per length and per area (read); Quick conversion (predict) | lesson steps |
| 5.2.3 Mathematically convenient terms | 152-153 | [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md) | lesson steps |
| 5.2.4 Electrotonic length | 153-155 | [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md) | lesson steps |
| 5.2.5 Steady state for arbitrary input | 155-157 | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md) | lesson steps |
| 5.2.6 Unfinished | 157-158 | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): Measure in lambda and tau (read) (S6, reading card) | reading card<br><sub>Draft stub (pp. 157-158, titled 'Unfinished') with no stated model or result, so the tutorial keeps it as a reading card in t05_04; it is played as the game lab lab_shrink_cable (scaled, fit_curve: rescale x/lambda and t/tau and every dendrite draws one curve).</sub> |
| 5.3 Numerically solving the cable equation | 158-159 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md) | lesson steps |
| 5.3.1 Forward Euler | 160-161 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md) | lesson steps |
| 5.3.2 Spatiotemporal grid | 161-164 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): Curvature from three points (read); One matrix multiply per step (read) | lesson steps |
| 5.3.3 Forward-Euler pseudocode | 164-164 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): One matrix multiply per step (read) | lesson steps |
| 5.3.4 Conditional stability | 165-165 | [05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md) | lesson steps |
| 5.3.5 Backward Euler; Crank-Nicolson | 166-168 | [05.07 Backward Euler: stable at any step](../../tutorial/u05_cables/t05_07_backward_euler/reader.md)<br>[05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Mix the two (read) | lesson steps |
| 5.3.6 Sealed-end boundary conditions | 168-170 | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) | lesson steps |
| 5.3.7 Quality of solvers | 170-172 | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Guess: halve the step (predict); Table 5.1 at dt = 0.0012 (check); Table 5.1 at dt = 0.0006 (check); Stiff problems (read); A caveat: Crank-Nicolson wiggles (check); Which solver? (reflect) | lesson steps |
| 5.4 A solver for the full cable | 172-172 | [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md) | lesson steps |
| 5.4.1-5.4.3 FE, BE, CN revisited | 172-176 | [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md) | lesson steps |
| 5.4.4 Constant input | 176-178 | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) | lesson steps |
| 5.4.5 Time-varying input | 178-179 | [05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md) | lesson steps |
| 5.5 AP propagation equation | 179-180 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) | lesson steps |
| 5.5.1-5.5.3 FE, BE, CN for AP propagation | 180-183 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read); Speed and shape (check); A bigger step: dt = 0.1 ms (check) | lesson steps |
| 5.5.4 Algorithm | 183-184 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read); Guess: cut the core (predict); A sanity check: 101 separate patches (check) | lesson steps |
| 5.5.5 Example simulation and results | 185-186 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Guess: head-on (predict); Speed and shape (check); They vanish (check); A bigger step: dt = 0.1 ms (check); Challenge: thicker is faster (challenge) | lesson steps |
| 5.6 Summary | 186-187 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): What to parallelise (reflect); Why it is safe (read); Mission: an absurd step (check); Measured cost (check) | lesson steps |
| 5.7 Annotated bibliography | 187-187 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md) (reader) | reading card<br><sub>Back matter: an annotated list of references for chapter 5, with no model or equation to simulate; shown as a reader card in t05_13.</sub> |
| 5.8.1-5.8.4 Source code and pseudocode | 187-195 | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md)<br>[05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md)<br>[05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md)<br>[05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) (code cards)<br>[05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Reading the book's code (read) | lesson steps |
| 5.8.5 Tridiagonal systems | 195-200 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Only three diagonals (read); Eliminate, then substitute (read) | lesson steps |
| 5.8.6 Asymptotic upper bound | 200-201 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Guess: how does the cost grow? (predict) | lesson steps |
| 5.8.7 Numerical stability of matrix algorithms | 201-201 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Why it is safe (read); Mission: an absurd step (check) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 5.1 | 148 | A short slice of passive cable: current flows along the inside and leaks out through the membrane. | widget | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md): Cut it into slices (read) |  |  |
| 5.2 | 153 | Steady voltage along a cable around a point input: it falls off exponentially on both sides, set by the length constant. | simulated | [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md): Exponential decay (check) | [book_ch05_electrotonic_spread](../../examples/book_ch05_electrotonic_spread/) | planned |
| 5.3 | 156 | Two point inputs on a passive cable: the total voltage is simply the sum of the two single-input profiles. | simulated | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): Check the sum (check) | [book_ch05_two_sources](../../examples/book_ch05_two_sources/) | planned |
| 5.4 | 157 | A steady input spread over a stretch of cable gives a flat-topped voltage profile with exponential tails. | simulated | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): Guess: a spread-out input (predict); A spread-out input (check) | [book_ch05_segment_injection](../../examples/book_ch05_segment_injection/) | planned |
| 5.5 | 160 | Forward Euler on the heat equation: a slightly smaller time step stays smooth, a slightly larger one blows up. | simulated | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): Run forward Euler (check)<br>[05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md): The zig-zag (check) | [book_ch05_heat_forward_euler](../../examples/book_ch05_heat_forward_euler/) | `fig5_5_dt0p0012.csv`<br>`fig5_5_dt0p0013.csv` |
| 5.6 | 161 | A space-time grid for a cable simulation, showing which neighbouring points one forward-Euler update uses. | widget | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): Curvature from three points (read) |  |  |
| 5.7 | 163 | Pseudocode for the forward-Euler cable simulation behind the stable run. | simulated (code card) | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): One matrix multiply per step (read) |  | `fig5_5_dt0p0012.csv` |
| 5.8 | 165 | Grids with different space and time steps, showing when forward Euler stays stable and when it does not. | widget | [05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md): Overshooting (read); Guess: a finer grid (predict); The fine grid at the old step (check); The fine grid at a quarter step (check) |  |  |
| 5.9 | 167 | Pseudocode for backward Euler, which stays stable even with large time steps. | simulated (code card) | [05.07 Backward Euler: stable at any step](../../tutorial/u05_cables/t05_07_backward_euler/reader.md) | [book_ch05_backward_euler](../../examples/book_ch05_backward_euler/) | `fig5_10_be_dt0p0012.csv` |
| 5.10 | 170 | Crank-Nicolson on the same problem with a sealed end, at two time steps: accurate, though the larger step shows ripples. | simulated | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Crank-Nicolson with a sealed end (check); Twice the forward-Euler limit (check) | [book_ch05_crank_nicolson](../../examples/book_ch05_crank_nicolson/) | `fig5_10_cn_dt0p0012.csv`<br>`fig5_10_cn_dt0p0025.csv`<br>`fig5_10_be_dt0p0012.csv`<br>`fig5_10_be_dt0p0025.csv` |
| 5.11 | 171 | Pseudocode for the Crank-Nicolson cable simulation with a sealed-end boundary. | simulated (code card) | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) |  | `fig5_10_cn_dt0p0012.csv` |
| 5.12 | 176 | Two steady inputs on a finite cable simulated to convergence, compared with the analytic steady state. | simulated | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md): Steady state (Fig 5.12) (check); Time courses (Fig 5.13) (check) | [book_ch05_constant_input](../../examples/book_ch05_constant_input/) | `fig5_12.csv` |
| 5.13 | 177 | How the voltage at the cable middle builds up over time with one or both inputs on. | simulated | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md): Time courses (Fig 5.13) (check) | [book_ch05_constant_input](../../examples/book_ch05_constant_input/) | `fig5_12.csv` |
| 5.14 | 179 | A brief, time-varying input current and the voltage it produces along a passive cable over ten milliseconds. | simulated | [05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md): Later and smaller (Fig 5.14a) (check); Spreading out (Fig 5.14b) (check)<br>[06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Guess: same cable, different pieces (predict); Same as the grid (Fig 5.14 again) (check) | [book_ch05_alpha_input](../../examples/book_ch05_alpha_input/) | `fig5_14.csv`<br>`fig5_14_snapshots.csv` |
| 5.15 | 184 | An axon segment with an action potential started at each end, heading toward each other. | drawing / card | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read) |  |  |
| 5.16 | 185 | Two action potentials travel inward along a 4 mm axon and cancel each other where they meet. | simulated | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Speed and shape (check); They vanish (check) | [book_ch05_colliding_aps](../../examples/book_ch05_colliding_aps/) | `fig5_16.csv` |
| 5.17 | 186 | Voltage along the axon at two moments: the two spikes approaching, then colliding in the middle. | simulated | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): They vanish (check) | [book_ch05_colliding_aps](../../examples/book_ch05_colliding_aps/) | `fig5_16.csv` |
| 5.18 | 188 | The Crank-Nicolson cable program in one programming language. | simulated (code card) | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Reading the book's code (read)<br>[05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) |  | `fig5_10_cn_dt0p0012.csv` |
| 5.19 | 189 | The same Crank-Nicolson cable program in a second language. | simulated (code card) | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Reading the book's code (read)<br>[05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) |  | `fig5_10_cn_dt0p0012.csv` |
| 5.20 | 190 | Pseudocode for the full-cable Crank-Nicolson solver with constant input. | simulated (code card) | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) |  | `fig5_12.csv` |
| 5.21 | 191 | Pseudocode for the full-cable Crank-Nicolson solver with time-varying input. | simulated (code card) | [05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md) |  | `fig5_14.csv` |
| 5.22 | 193 | Pseudocode for simulating action potential propagation along an active cable. | simulated (code card) | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read); Speed and shape (check) |  | `fig5_16.csv` |
| 5.23 | 194 | A vectorised helper that updates the gating variables along the cable. | simulated (code card) | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read); Speed and shape (check) |  | `fig5_16.csv` |
| 5.24 | 194 | A vectorised helper that updates gates and conductances along the cable. | simulated (code card) | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Add the channels (read); Speed and shape (check) |  | `fig5_16.csv` |
| 5.25 | 199 | An algorithm that solves a tridiagonal linear system by forward elimination and back substitution. | widget | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Eliminate, then substitute (read) |  |  |
| 5.26 | 200 | Backward-Euler pseudocode that calls the tridiagonal solver. | widget | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Eliminate, then substitute (read) |  |  |

## Tables

| Table | Title | Where |
|---|---|---|
| 5.1 | Solver accuracy and stability | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Guess: halve the step (predict); Table 5.1 at dt = 0.0012 (check); Table 5.1 at dt = 0.0006 (check) (measured orders) |
| 5.2 | Summary of cable constants | [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md): Add leak and input (read) (widget) |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 5.1-5.24 | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md) |
| 5.25-5.34 | [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md) |
| 5.35-5.48 | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md) |
| 5.49-5.61 | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md) |
| 5.62 | [05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md) |
| 5.63-5.68 | [05.07 Backward Euler: stable at any step](../../tutorial/u05_cables/t05_07_backward_euler/reader.md) |
| 5.69-5.75 | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) |
| 5.76-5.90 | [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md) |
| 5.91-5.94 | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) |
| 5.95-5.115 | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) |
| 5.116-5.131 | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 5.1 | Linear cable equation, derivation, physiological/mathematical forms, λ, τ (5.1–5.30) | p.146–153 Fig 5.1 | yes | playable | [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md): Back to Chapter 2 (check); Joined slices share (check) |  |
| 5.2 | Electrotonic length; point injection steady state e^{−\ | x\ | yes | playable | [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md): Exponential decay (check); Challenge: a thicker dendrite (challenge)<br>Lab [Cables: how voltage spreads and how action potentials travel](../../lessons/14_book_ch5_cable/lesson.json): Check: one length constant (check)<br>Boss [Cable Crossing](../../game/bosses/b5_cable_crossing/lesson.json): Predict: one length constant away (predict) | Boss *Cable Crossing* |
| 5.3 | Superposition of 2 point sources at ±1 mm (5.37) | p.155–156 Fig 5.3 | yes | playable | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): Check the sum (check) |  |
| 5.4 | Uniform injection over −1..1 mm (cosh + exponential tails) | p.156–157 Fig 5.4 | yes | playable | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): A spread-out input (check) |  |
| 5.5 | FE on the heat equation; triangle initial condition; Δt 0.0012 stable vs 0.0013 unstable | p.158–161 Fig 5.5 | yes | playable | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): Run forward Euler (check)<br>[05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md): The zig-zag (check)<br>Lab [Cables: how voltage spreads and how action potentials travel](../../lessons/14_book_ch5_cable/lesson.json): Check: just below and just above the cliff (check) | Minigame *Grid spacing* |
| 5.6 | Spatiotemporal grid; matrix form V^{n+1} = D·V^n | p.161–164 Figs 5.6–5.7 | yes | playable | [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md): Mission: wait for the end (check); One matrix multiply per step (read) | Minigame *Forward Euler on a rod* |
| 5.7 | Conditional stability η ≤ 1/2; refining Δx forces Δt/4 | p.165–166 Fig 5.8 | yes | playable | [05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md): Scan for the edge (check); The fine grid at the old step (check); The fine grid at a quarter step (check) | Badge *Kaboom* |
| 5.8 | Backward Euler, unconditionally stable | p.166–168 Figs 5.9, 5.26 | yes | playable | [05.07 Backward Euler: stable at any step](../../tutorial/u05_cables/t05_07_backward_euler/reader.md): Always stable (check); Accuracy at dt = 0.012 (check) | Minigame *Backward Euler* |
| 5.9 | Sealed-end (Neumann) vs Dirichlet boundary conditions | p.168–170 | yes | playable | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Crank-Nicolson with a sealed end (check) |  |
| 5.10 | Crank-Nicolson; Table 5.1 accuracy | p.170–172 Figs 5.10–5.11 | yes | playable | [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md): Table 5.1 at dt = 0.0012 (check); Table 5.1 at dt = 0.0006 (check); A caveat: Crank-Nicolson wiggles (check) | Minigame *Crank-Nicolson*<br>Badge *Steady Hands* |
| 5.11 | Full linear cable FE/BE/CN with injection (Table 5.2) | p.172–176 | yes | playable | [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md): Forward Euler just inside the limit (check); Forward Euler just outside the limit (check); Crank-Nicolson's big step (check) |  |
| 5.12 | Two-point constant input to steady state; FE 0.0062 ms vs CN 0.31 ms; τ = 20 ms | p.176–178 Figs 5.12–5.13, 5.20 | yes | playable | [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md): Steady state (Fig 5.12) (check); Time courses (Fig 5.13) (check)<br>Boss [Cable Crossing](../../game/bosses/b5_cable_crossing/lesson.json): Mission 1: a calm solver (challenge) | Boss *Cable Crossing* |
| 5.13 | α-current injection at center of a 6 mm cable; 0/1/2 mm traces; 2.5/10 ms snapshots | p.178–179 Figs 5.14, 5.21 | yes | playable | [05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md): Later and smaller (Fig 5.14a) (check); Spreading out (Fig 5.14b) (check); Too big a step for a fast input (check) |  |
| 5.14 | AP propagation equation (5.95) with FE/BE/CN; vectorized HH + CN | p.179–185, 193–194 Figs 5.22–5.24 | yes | playable | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): Speed and shape (check); A bigger step: dt = 0.1 ms (check) | Minigame *A travelling spike* |
| 5.15 | Colliding APs on a 4 mm axon; annihilation; velocity ≈ 0.4 mm/ms; constant shape | p.184–186 Figs 5.15–5.17 | yes | playable | [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md): They vanish (check)<br>Lab [Cables: how voltage spreads and how action potentials travel](../../lessons/14_book_ch5_cable/lesson.json): Check: speed and annihilation (check)<br>Boss [Cable Crossing](../../game/bosses/b5_cable_crossing/lesson.json): Mission 2: crash two spikes (challenge) | Boss *Cable Crossing*<br>Badge *Head-On* |
| 5.16 | Thomas tridiagonal solver; O-notation; diagonal dominance | p.195–202 Fig 5.25 | yes | playable | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Mission: an absurd step (check); Measured cost (check) | Minigame *The Thomas algorithm* |
| 5.17 | §5.2.6 "Unfinished" | p.157 | no | playable | [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md): Measure in lambda and tau (read)<br>Game lab [Shrink the Cable](../../game/labs/lab_shrink_cable/lesson.json): Check: one curve (check)<br>Game lab [Shrink the Cable](../../game/labs/lab_shrink_cable/lesson.json): Challenge: join the curve (challenge) |  |

## Not (yet) graded

Every one of the 17 audit items of this chapter is playable as a graded step.

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [Accuracy order of FE, BE and Crank-Nicolson](../../examples/book_ch05_accuracy_order/) | Halving the step halves the error of forward and backward Euler but quarters the error of Crank-Nicolson (book Table 5.1). | 5.10 | 5.1 | 9 |
| [A brief input current spreading along a dendrite](../../examples/book_ch05_alpha_input/) | An alpha-shaped current pulse at the centre of a 6 mm dendrite: the voltage peaks later and lower the farther you look. | 5.13, 6.4 | 5.14, 5.21, 6.19 | 22 |
| [Backward Euler: stable at any step size](../../examples/book_ch05_backward_euler/) | Backward Euler solves a linear system each step and in return stays stable at any step size, where forward Euler blows up. | 5.8, 5.16 | 5.9, 5.26 | 12 |
| [Killed ends and sealed ends](../../examples/book_ch05_boundary_conditions/) | A clamped end lets voltage leak out; a sealed end lets no current through, so the voltage there levels off instead. | 5.9 |  | 15 |
| [Colliding action potentials](../../examples/book_ch05_colliding_aps/) | Action potentials started at both ends of a 4 mm axon travel inward at 0.47 mm/ms and annihilate when they meet. | 5.14, 5.15, 6.5, 5.16 | 5.15, 5.16, 5.17, 5.22, 5.23, 5.24, 6.20 | 28 |
| [Two constant inputs, solved three ways](../../examples/book_ch05_constant_input/) | Crank-Nicolson reaches the same steady state in 484 steps that forward Euler needs 24,194 for, and forward Euler breaks at 0.00625 ms. | 5.11, 5.12 | 5.12, 5.13, 5.20, 5.2 | 19 |
| [Crank-Nicolson with a sealed end](../../examples/book_ch05_crank_nicolson/) | Crank-Nicolson averages forward and backward Euler; with a sealed left end the triangle drains only through the right end. | 5.10, 5.9 | 5.10, 5.11, 5.18, 5.19 | 14 |
| [Electrotonic spread from a point source](../../examples/book_ch05_electrotonic_spread/) | A steady current injected into a long dendrite gives 20 mV at the site, falling by a factor e every millimetre. | 5.1, 5.2 | 5.2 | 11 |
| [Forward Euler on the heat equation: a stability cliff](../../examples/book_ch05_heat_forward_euler/) | Forward Euler is fine at dt = 0.0012 and falls apart at 0.0013: the mesh ratio dt/dx2 must stay at or below one half. | 5.5, 5.6, 5.7 | 5.5, 5.6, 5.7, 5.8 | 15 |
| [Uniform input over a stretch of cable](../../examples/book_ch05_segment_injection/) | Current spread evenly over 2 mm of dendrite gives a flat-topped bump: an inverted cosh inside, exponential tails outside. | 5.4 | 5.4 | 11 |
| [Superposition of two point sources](../../examples/book_ch05_two_sources/) | Two 100 pA inputs 2 mm apart add up exactly: the passive cable is linear, so voltages superpose. | 5.3 | 5.3 | 14 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [Cables: how voltage spreads and how action potentials travel](../../lessons/14_book_ch5_cable/lesson.json) | 13 | 9 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [05.01 Why a neuron is not a point](../../tutorial/u05_cables/t05_01_why_cables/reader.md) | 7 | 3 | 5.1 (145-146) |
| [05.02 Building the cable equation from slices](../../tutorial/u05_cables/t05_02_cable_equation/reader.md) | 9 | 5 | 5.2, 5.2.1, 5.2.2 (146-152) |
| [05.03 τ and λ: the two constants of a cable](../../tutorial/u05_cables/t05_03_length_constant/reader.md) | 9 | 6 | 5.2.3, 5.2.4 (152-155) |
| [05.04 Adding inputs: superposition on a passive cable](../../tutorial/u05_cables/t05_04_superposition/reader.md) | 10 | 5 | 5.2.5, 5.2.6 (155-158) |
| [05.05 Forward Euler on a grid](../../tutorial/u05_cables/t05_05_fe_heat/reader.md) | 8 | 3 | 5.3, 5.3.1-5.3.3 (158-164) |
| [05.06 When simulations explode: conditional stability](../../tutorial/u05_cables/t05_06_stability/reader.md) | 10 | 7 | 5.3.4 (165) |
| [05.07 Backward Euler: stable at any step](../../tutorial/u05_cables/t05_07_backward_euler/reader.md) | 9 | 6 | 5.3.5 (166-168) |
| [05.08 Crank-Nicolson and sealed ends](../../tutorial/u05_cables/t05_08_cn_boundaries/reader.md) | 12 | 8 | 5.3.5 CN, 5.3.6, 5.3.7 (168-172) |
| [05.09 A solver for the full cable](../../tutorial/u05_cables/t05_09_full_cable_solver/reader.md) | 7 | 4 | 5.4, 5.4.1-5.4.3 (172-176) |
| [05.10 Two steady inputs on a real dendrite](../../tutorial/u05_cables/t05_10_constant_input/reader.md) | 7 | 3 | 5.4.4 (176-178) |
| [05.11 A brief input spreading along a cable](../../tutorial/u05_cables/t05_11_alpha_input/reader.md) | 9 | 6 | 5.4.5 (178-179) |
| [05.12 The action potential travels](../../tutorial/u05_cables/t05_12_ap_propagation/reader.md) | 9 | 7 | 5.5, 5.5.1-5.5.5 (179-186) |
| [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md) | 8 | 3 | 5.6, 5.7, 5.8 (186-202) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
