# Chapter 2: Idealized Spiking Neurons

Book pages 41-74. In BioNet: tutorial unit 2 (13 lessons, 113 steps), game world *Spike Springs*, labs *Book chapter 2: RC circuit, integrate-and-fire and the Izhikevich neuron*, *Book chapters 2 and 3: noise you can control*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 24 |
| Figures | 15 (10 re-created by simulation, 2 as interactive widgets, 3 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 5 |
| Tables / equation groups | 2 / 11 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 22: 21 playable, 1 widget |
| Book examples (`examples/book_ch02_*`) with numeric book checks | 11 examples, 42 checks |

## Key simulations

![Fig 2.12/2.13 re-created in lesson 2.10: the chattering Izhikevich cell (600 pA from 30 ms). Book curve dashed, simulation solid; the fit readout reports RMSE 3.70 mV over 3000 points, within tolerance.](img/ch2-fig2-13-chattering-fit.png)

*Fig 2.12/2.13 re-created in lesson 2.10: the chattering Izhikevich cell (600 pA from 30 ms). Book curve dashed, simulation solid; the fit readout reports RMSE 3.70 mV over 3000 points, within tolerance.*

![Lesson 2.7, "A whole f-I curve": a 10-run sweep of the integrate-and-fire neuron with t_ref = 2 ms; the first point above zero is at 200 pA and the rate reaches 322.5 Hz at 5000 pA, bending toward the 500 Hz ceiling (Fig 2.7).](img/ch2-fi-curve.png)

*Lesson 2.7, "A whole f-I curve": a 10-run sweep of the integrate-and-fire neuron with t_ref = 2 ms; the first point above zero is at 200 pA and the rate reaches 322.5 Hz at 5000 pA, bending toward the 500 Hz ceiling (Fig 2.7).*

![Lesson 2.12, "Rate and irregularity": Poisson spike trains over 10 s; rate measured 25.18 Hz and ISI coefficient of variation 0.99, as in Fig 2.15.](img/ch2-poisson.png)

*Lesson 2.12, "Rate and irregularity": Poisson spike trains over 10 s; rate measured 25.18 Hz and ISI coefficient of variation 0.99, as in Fig 2.15.*

![Book lab for chapter 2, "Check: regular spiking at 85 pA": the Izhikevich RS cell fires 3 spikes, the first at 64.2 ms after onset, reproducing the book's 94.2, 194.1 and 294.7 ms.](img/ch2-lab-regular-spiking.png)

*Book lab for chapter 2, "Check: regular spiking at 85 pA": the Izhikevich RS cell fires 3 spikes, the first at 64.2 ms after onset, reproducing the book's 94.2, 194.1 and 294.7 ms.*

![The Reference reader of lesson 2.8 next to the running simulation: the book's forward-Euler versus exponential-Euler comparison (Fig 2.11, p. 63), with the figure card and its Reproduce button.](img/ch2-euler-reader.png)

*The Reference reader of lesson 2.8 next to the running simulation: the book's forward-Euler versus exponential-Euler comparison (Fig 2.11, p. 63), with the figure card and its Reproduce button.*

> **Note on figure fits.** The first headless render flagged Fig 2.14 (lesson 2.11, coarse step) at RMSE 8.28 mV. The cause was in the fit, not the model: it read the default `v` probe instead of the lesson's padded voltage `v_pad`, and the digitised CSV is stamped one step later than the engine and the book's Table 2.2. With both fixed (`tutorial/figures.json` `states`, `t_offset_ms`) the fit is RMSE ~1e-6 mV. Fig 2.13 in the reference-update variant still differs (12.1 mV, tolerance 4.25): the book's listing updates v and u one after the other, while the lesson's component updates both at once; the difference is the book's own point about update order.

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 2.1 Introduction | 41-42 | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md): Charge and current (read)<br>[02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md) | lesson steps |
| 2.2 Resistor-capacitor circuits | 42-42 | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md) | lesson steps |
| 2.2.1 RC circuits: charge, current, voltage, resistance, conductance | 42-46 | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md) | lesson steps |
| 2.2.1 capacitance, membrane as biocapacitor | 46-48 | [02.02 The membrane is a capacitor](../../tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/reader.md) | lesson steps |
| 2.2.1 Kirchhoff's laws, RC discharge | 49-51 | [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md) | lesson steps |
| 2.2.1 voltage source | 52-52 | [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md): An ideal battery (read); The charging curve (check) | lesson steps |
| 2.2.2 RC circuit with a voltage source | 52-53 | [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md) | lesson steps |
| 2.3 The integrate-and-fire neuron | 53-55 | [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md) | lesson steps |
| 2.3.1 Constant injection current | 55-56 | [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md) | lesson steps |
| 2.3.2 Repeated spiking | 56-56 | [02.06 Reset and the refractory period](../../tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md): Fire, reset, repeat (read); Watch the clamp (check); Change the rest (try) | lesson steps |
| 2.3.3 Refractory period | 56-56 | [02.06 Reset and the refractory period](../../tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md) | lesson steps |
| 2.3.4 Interspike interval | 57-59 | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md) | lesson steps |
| 2.3.5 Numerical simulation | 59-63 | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md) | lesson steps |
| 2.3.6 Numerical accuracy | 63-64 | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Who fires early? (predict); Compare the spikes (check); Shrink the step (predict); Ten times smaller steps (check) | lesson steps |
| 2.3.7 Units of measurement | 64-64 | [02.09 Real units, and what the IF neuron cannot do](../../tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md): Units that fit together (read); A real time constant (predict); A real steady voltage (predict); Check both (check) | lesson steps |
| 2.4 The 'Simple Model' of Izhikevich | 64-65 | [02.09 Real units, and what the IF neuron cannot do](../../tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md): Limits of the integrate-and-fire neuron (read); Three cells, one input (predict); A preview (check); Cheap or realistic? (read)<br>[02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md) | lesson steps |
| 2.4.1 Defining the model | 65-67 | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md) | lesson steps |
| 2.4.2 A simulation of the chattering neuron | 67-69 | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): The program in one loop (read); Why spikes are 'padded' (read)<br>[02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md): Chattering (CH) (check) | lesson steps |
| 2.4.3 Simulation step size | 69-70 | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): A huge step (predict); Table 2.2, fine step (check); Table 2.2, coarse step (check); Hybrid models (read); Push too hard (read)<br>[04.08 Review: IF, Izhikevich and HH side by side](../../tutorial/u04_conductance_models/t04_08_hh_review/reader.md) (costs) | lesson steps |
| 2.5 Generating irregular spike trains | 70-70 | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md) | lesson steps |
| 2.5.1 Constant average rate | 71-73 | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): Spikes as points in time (read); One coin per step (read); How regular? (predict); Rate and irregularity (check); Noisier in life (read); Add a dead time (check) | lesson steps |
| 2.5.2 Time-varying rate | 73-73 | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): A changing rate (check) | lesson steps |
| 2.6 Annotated bibliography | 73-73 | [02.13 The one equation behind it all](../../tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md): Where to read more (read) | reading card<br><sub>Back matter: an annotated list of references for chapter 2, with no model, equation or figure to simulate; shown as a reading card in t02_13.</sub> |
| 2.7 / 2.7.1 Solution to first-order linear ODE | 74-74 | [02.13 The one equation behind it all](../../tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 2.1 | 43 | Symbols for the ideal circuit parts used in neuron models: resistor, capacitor, battery, current source, switch. | drawing / card | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md): Ohm's law (read); Play with Ohm's law (read) |  |  |
| 2.2 | 45 | Two resistors in series and in parallel: resistances add in series, conductances add in parallel. | widget | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md): Ohm's law (read); Play with Ohm's law (read) |  |  |
| 2.3 | 47 | A membrane seen as a capacitor: two conducting fluids separated by a thin insulating layer, drawn as a small RC circuit. | drawing / card | [02.02 The membrane is a capacitor](../../tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/reader.md): Two plates and an insulator (read) |  |  |
| 2.4 | 50 | A charged capacitor draining through a resistor: the voltage falls exponentially and reaches about 37% after one time constant. | simulated | [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md): The curve (check) | [book_ch02_rc_discharge](../../examples/book_ch02_rc_discharge/) | planned |
| 2.5 | 51 | The same RC circuit with a battery switched in: the voltage now relaxes toward the battery value with the same time constant. | simulated | [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md): The charging curve (check) | [book_ch02_rc_charge](../../examples/book_ch02_rc_charge/) | planned |
| 2.6 | 54 | The integrate-and-fire neuron as a circuit: a capacitor charges until a threshold switch shorts it, making a spike and a reset. | drawing / card | [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md): Add a threshold (read) |  |  |
| 2.7 | 57 | Firing rate against injected current for integrate-and-fire neurons, with and without a refractory period; the curve starts at the rheobase. | simulated | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): Two f-I curves (predict); Six points on two curves (check); A whole f-I curve (check); Reading Fig. 2.7 (read) | [book_ch02_fI_refractory](../../examples/book_ch02_fI_refractory/) | planned |
| 2.8 | 59 | Voltage of an integrate-and-fire neuron under constant current: a saw-tooth that climbs, resets and repeats at a fixed interval. | simulated | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): Make the interval equal tau (try); Make the interval 2 tau (challenge) | [book_ch02_if_period](../../examples/book_ch02_if_period/) | planned |
| 2.9 | 60 | Forward Euler drawn as geometry: follow the slope at the current point for one step to estimate the next value. | widget | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Follow the slope (read); Step by hand (read) |  |  |
| 2.10 | 61 | A short program that simulates an integrate-and-fire neuron with the exponential-Euler update and prints time and voltage. | simulated (code card) | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Use the known shape (read); Compare the spikes (check) |  | `fig2_10.csv` |
| 2.11 | 63 | Forward Euler drifts away from the exact solution while exponential Euler stays on it, for the same step size. | simulated | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Compare the spikes (check) | [book_ch02_euler_vs_expeuler](../../examples/book_ch02_euler_vs_expeuler/) | `fig2_11.csv`<br>`fig2_11_spikes.csv` |
| 2.12 | 65 | Three cortical cell types from the Izhikevich model: regular spiking, intrinsic bursting and chattering, after current switches on. | simulated | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md): Regular spiking (RS) (check); Intrinsic burster (predict); Intrinsic burster (IB) (check); Chattering (CH) (check) | [book_ch02_izh_types](../../examples/book_ch02_izh_types/) | `fig2_12_rs.csv`<br>`fig2_12_ib.csv`<br>`fig2_12_ch.csv`<br>`fig2_12_spikes.csv` |
| 2.13 | 68 | A short program that runs the chattering Izhikevich neuron with forward Euler and plots its voltage. | simulated (code card) | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): The program in one loop (read)<br>[02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md): Chattering (CH) (check) | [book_ch02_chattering](../../examples/book_ch02_chattering/) | `fig2_12_ch.csv` |
| 2.14 | 69 | A regular-spiking Izhikevich neuron simulated with a large and a small time step gives almost the same spikes. | simulated | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): Table 2.2, fine step (check); Table 2.2, coarse step (check) | [book_ch02_stepsize](../../examples/book_ch02_stepsize/) | `table2_2_rs_dt1.csv`<br>`table2_2_rs_dt0p01.csv`<br>`table2_2_spikes.csv` |
| 2.15 | 71 | Several spike trains from one Poisson process with a refractory period: irregular, yet with the same average rate. | simulated | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): Rate and irregularity (check); Add a dead time (check) | [book_ch02_poisson_trials](../../examples/book_ch02_poisson_trials/) |  |

## Tables

| Table | Title | Where |
|---|---|---|
| 2.1 | Izhikevich neuron types | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md) (component presets) |
| 2.2 | RS spike times at two step sizes | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): Table 2.2, fine step (check); Table 2.2, coarse step (check) (checked exactly) |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 2.1-2.6 | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md) |
| 2.7-2.11 | [02.02 The membrane is a capacitor](../../tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/reader.md) |
| 2.12-2.16 | [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md) |
| 2.17-2.21 | [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md) |
| 2.22-2.26 | [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md) |
| 2.27 | [02.06 Reset and the refractory period](../../tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md) |
| 2.28-2.33 | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md) |
| 2.34-2.45 | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md) |
| 2.46-2.47 | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md) |
| 2.48-2.49 | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md) |
| 2.50-2.56 | [02.13 The one equation behind it all](../../tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 2.1 | Ohm's law, series/parallel R and G (eqs 2.1–2.6) | p.43–46 Fig 2.2 | no | playable | [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md): Check Ohm (check); Build the bigger cell (try); A smaller cell (challenge) |  |
| 2.2 | Membrane as capacitor; Q = CV, I = C dV/dt (2.7–2.11) | p.46–48 Fig 2.3 | no | playable | [02.02 The membrane is a capacitor](../../tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/reader.md): Measured (check); Double the capacitance (try) |  |
| 2.3 | RC discharge V0·e^{−t/τ}, τ = 3.6 ms cat motoneuron (2.12–2.16) | p.49–51 Fig 2.4 | yes | playable | [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md): The curve (check); Fit a cell (challenge)<br>Lab [Book chapter 2: RC circuit, integrate-and-fire and the Izhikevich neuron](../../lessons/10_book_ch2/lesson.json): Check: the exponential decay (check) | Minigame *Time constant of a motor neuron*<br>Minigame *A tiny capacitor* |
| 2.4 | RC charging with battery E(1 − e^{−t/τ}); V(0) = 2E case (2.17–2.21) | p.51–53 Fig 2.5 | yes | playable | [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md): The charging curve (check); Falling toward the battery (check)<br>Lab [Book chapter 2: RC circuit, integrate-and-fire and the Izhikevich neuron](../../lessons/10_book_ch2/lesson.json): Add a battery (try) |  |
| 2.5 | IF circuit; constant-injection closed form (2.22–2.26) | p.53–56 Fig 2.6 | yes | playable | [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md): The saturation voltage (check); Just below and just above (try) |  |
| 2.6 | Repeated spiking with reset; refractory period (2.27, §2.3.3) | p.56 | yes | playable | [02.06 Reset and the refractory period](../../tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md): Watch the clamp (check); Change the rest (try) |  |
| 2.7 | ISI formula T = τ·ln(RI/(RI − V_th)), with t_ref; rheobase V_th/R (2.28–2.32) | p.57–58 | yes | playable | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): Make the interval equal tau (try); Add a refractory period (try)<br>Boss [Spike Sculptor](../../game/bosses/b2_spike_sculptor/lesson.json): Mission 1: exactly 40 (challenge) | Boss *Spike Sculptor* |
| 2.8 | f-I curves with and without refractory period: linear vs saturating | p.57 Fig 2.7 | yes | playable | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): Six points on two curves (check); A whole f-I curve (check) |  |
| 2.9 | Normalized IF: V_th = 1 − 1/e gives ISI = τ; 1 − 1/e² gives 2τ | p.58–59 Fig 2.8 | yes | playable | [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): Make the interval equal tau (try); Make the interval 2 tau (challenge)<br>Lab [Book chapter 2: RC circuit, integrate-and-fire and the Izhikevich neuron](../../lessons/10_book_ch2/lesson.json): Double the interval (try) |  |
| 2.10 | Forward-Euler method (2.34–2.36) | p.59–60 Fig 2.9 | yes | playable | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Compare the spikes (check) | Minigame *Put the program in order* |
| 2.11 | Exponential Euler; Python program (2.37–2.44) | p.60–63 Fig 2.10 | yes | playable | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Compare the spikes (check); Ten times smaller steps (check) |  |
| 2.12 | FE vs EE error vs exact; spike times 2.26 vs 2.30 s | p.63–64 Fig 2.11 | yes | playable | [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md): Compare the spikes (check); Ten times smaller steps (check) |  |
| 2.13 | Units realism (τ = 56 ms example) | p.64 | yes | playable | [02.09 Real units, and what the IF neuron cannot do](../../tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md): Check both (check) |  |
| 2.14 | Izhikevich 2007 simple model (2.46–2.47), Table 2.1 RS/IB/CH | p.64–67 Fig 2.12 | yes | playable | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md): Regular spiking (RS) (check); Intrinsic burster (IB) (check); Chattering (CH) (check); From regular to bursting (challenge) | Badge *Chatterbox* |
| 2.15 | Chattering program: FE, dt 0.1, 600 pA from 30 ms, spike padding | p.67–68 Fig 2.13 | yes | playable | [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md): Chattering (CH) (check)<br>[02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): Table 2.2, fine step (check) | Minigame *The chattering program* |
| 2.16 | Step-size robustness dt 1 vs 0.01; Table 2.2 spike times; flop costs | p.69–70 Fig 2.14 | yes | playable | [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md): Table 2.2, fine step (check); Table 2.2, coarse step (check)<br>Boss [Spike Sculptor](../../game/bosses/b2_spike_sculptor/lesson.json): Mission 2: trust the big step (check) | Boss *Spike Sculptor* |
| 2.17 | Cost per ms: IF 5, simple model 13, HH 1200 flops | p.69 | no | **widget** | Minigame *Cost of an integrate-and-fire cell* (estimate)<br>Minigame *Cost of an Izhikevich cell* (estimate)<br>Minigame *Cost of a Hodgkin-Huxley cell* (estimate)<br>[04.08 Review: IF, Izhikevich and HH side by side](../../tutorial/u04_conductance_models/t04_08_hh_review/reader.md): What each costs (read) | Minigame *Cost of an integrate-and-fire cell*<br>Minigame *Cost of an Izhikevich cell*<br>Minigame *Cost of a Hodgkin-Huxley cell* |
| 2.18 | Homogeneous Poisson by Bernoulli per step (25 Hz, dt 1) | p.71–73 | yes | playable | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): Rate and irregularity (check) |  |
| 2.19 | Poisson with 2 ms refractory period, 30 Hz, repeated trials | p.71–73 Fig 2.15 | yes | playable | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): Add a dead time (check)<br>Lab [Book chapters 2 and 3: noise you can control](../../lessons/17_book_noise/lesson.json): Check: 30 Hz with a 2 ms dead time (check)<br>Lab [Book chapters 2 and 3: noise you can control](../../lessons/17_book_noise/lesson.json): Make the dead time longer (try)<br>[03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md): Watch: the book's input train (check) |  |
| 2.20 | Inhomogeneous Poisson r(t) | p.73 | yes | playable | [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md): A changing rate (check)<br>Example [Poisson spike trains with a changing rate](../../examples/book_ch02_inhom_poisson/example.json) |  |
| 2.21 | Linear first-order ODE solution (2.50–2.56) | p.74 | no | playable | [02.13 The one equation behind it all](../../tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md): Does the formula match? (check) |  |
| 2.22 | Irregular spiking arises from network inputs | p.57–58, 71–72 | yes | playable | Boss [Spike Sculptor](../../game/bosses/b2_spike_sculptor/lesson.json): Mission 3: random or clock? (challenge)<br>[03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md): Watch: balanced excitation (check) | Boss *Spike Sculptor* |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **2.17 Cost per ms: IF 5, simple model 13, HH 1200 flops** (widget). cost per ms is only estimated in minigames; lessons cannot measure compute cost: SimResults and the lesson format expose spikes and traces but no engine stats (time or operations per neuron-step), so a graded step comparing the three models' cost is not expressible Planned fix: expose engine Stats (ns per neuron-step) as an instrument or an XMetric, then turn t04_08#costs into a graded 'race' step (IF < Izhikevich << HH). Recorded exception: Gap-A (2026-11-14): no content-only fix; t04_08#three_models already runs IF, Izhikevich and HH side by side on the same drive, but the cost itself needs an engine-stats instrument or metric (lane instrument / lesson format).

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [Chattering neuron stepped like the book's program](../../examples/book_ch02_chattering/) | A chattering Izhikevich neuron driven with 600 pA, stepped once as in the book's Python program and once with a simultaneous update. | 2.15 | 2.13 | 3 |
| [Forward Euler against exponential Euler](../../examples/book_ch02_euler_vs_expeuler/) | Three copies of the same integrate-and-fire neuron are stepped by exponential Euler, forward Euler and the exact formula. | 2.10, 2.11, 2.12 | 2.9, 2.10, 2.11 | 5 |
| [f-I curve with and without a refractory period](../../examples/book_ch02_fI_refractory/) | Twelve normalized neurons show a rate that grows with the current and saturates once a refractory period is added. | 2.7, 2.8 | 2.7 | 2 |
| [Integrate-and-fire: the interval is tau at threshold 0.632](../../examples/book_ch02_if_period/) | A normalized integrate-and-fire neuron fires once per time constant when its threshold is 1 - 1/e and once per two when it is 1 - 1/e^2. | 2.9, 2.5, 2.6 | 2.8 | 3 |
| [Poisson spike trains with a changing rate](../../examples/book_ch02_inhom_poisson/) | 1000 neurons whose rate follows a 2 Hz sine and 500 whose rate jumps from 10 to 40 Hz: the population rate traces r(t). | 2.20 |  | 7 |
| [Izhikevich simple model: three cortical neuron types](../../examples/book_ch02_izh_types/) | The same two equations with different parameters fire as a regular spiker, an intrinsic burster and a chatterer. | 2.14 | 2.12 | 3 |
| [Poisson spike trains with a refractory period](../../examples/book_ch02_poisson_refractory/) | Six irregular 30 Hz spike trains that are never closer than 2 ms, like Fig. 2.15, plus 100 neurons that check the statistics. | 2.19 | 2.15 | 6 |
| [Poisson spike trains: same rate, different trials](../../examples/book_ch02_poisson_trials/) | Six Poisson neurons with the same 30 Hz rate give six different irregular spike trains, and 100 neurons at 25 Hz check the statistics. | 2.18 | 2.15 | 3 |
| [RC circuit: charging from a battery](../../examples/book_ch02_rc_charge/) | A battery charges the capacitor towards its own voltage, whether the capacitor starts empty or twice as full. | 2.4 | 2.5 | 5 |
| [RC circuit: discharge through a resistor](../../examples/book_ch02_rc_discharge/) | A charged capacitor drains through a resistor and its voltage falls to 37 percent of its start after one time constant. | 2.3 | 2.4 | 3 |
| [Izhikevich spike times at 1 ms and 0.01 ms steps](../../examples/book_ch02_stepsize/) | A regular-spiking neuron fires almost at the same times whether it is stepped at 1 ms or at 0.01 ms. | 2.16 | 2.14 | 2 |
| [Three refractory synapses shift an RS neuron's spikes](../../examples/book_ch03_rs_three_synapses_ref/) | An RS Izhikevich neuron on a 25 Hz sine current, with and without three 30 Hz Poisson inputs that have a 2 ms dead time. | 3.15, 2.19 | 3.6, 3.7 | 5 |
| [Temporal summation of a refractory spike train](../../examples/book_ch03_temporal_summation_ref/) | A 30 Hz Poisson train with a 2 ms dead time drives alpha and exponential synapses; close spikes make their conductances pile up. | 3.10, 2.19 | 3.4 | 4 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [Book chapter 2: RC circuit, integrate-and-fire and the Izhikevich neuron](../../lessons/10_book_ch2/lesson.json) | 12 | 8 |
| [Book chapters 2 and 3: noise you can control](../../lessons/17_book_noise/lesson.json) | 9 | 6 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [02.01 Charge, current, voltage and Ohm's law](../../tutorial/u02_idealized_neurons/t02_01_charge_ohm/reader.md) | 9 | 5 | 2.1, 2.2.1 (41-46) |
| [02.02 The membrane is a capacitor](../../tutorial/u02_idealized_neurons/t02_02_membrane_capacitor/reader.md) | 7 | 3 | 2.2.1 capacitance (46-48) |
| [02.03 Letting go: the RC discharge](../../tutorial/u02_idealized_neurons/t02_03_rc_discharge/reader.md) | 8 | 5 | 2.2.1 Kirchhoff (49-51) |
| [02.04 Charging toward a battery](../../tutorial/u02_idealized_neurons/t02_04_rc_battery/reader.md) | 8 | 5 | 2.2.2 (52-53) |
| [02.05 The integrate-and-fire neuron](../../tutorial/u02_idealized_neurons/t02_05_if_neuron/reader.md) | 8 | 4 | 2.3, 2.3.1 (53-56) |
| [02.06 Reset and the refractory period](../../tutorial/u02_idealized_neurons/t02_06_reset_refractory/reader.md) | 8 | 4 | 2.3.2, 2.3.3 (56) |
| [02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md) | 11 | 7 | 2.3.4 (57-59) |
| [02.08 Teaching a computer to integrate: two Euler methods](../../tutorial/u02_idealized_neurons/t02_08_euler_methods/reader.md) | 10 | 4 | 2.3.5, 2.3.6 (59-64) |
| [02.09 Real units, and what the IF neuron cannot do](../../tutorial/u02_idealized_neurons/t02_09_units_limits/reader.md) | 9 | 5 | 2.3.7, 2.4 intro (64-65) |
| [02.10 Izhikevich's simple model: three cortical cells](../../tutorial/u02_idealized_neurons/t02_10_izhikevich_model/reader.md) | 10 | 6 | 2.4.1 (65-67) |
| [02.11 Running the chattering program; big steps](../../tutorial/u02_idealized_neurons/t02_11_izh_program_stepsize/reader.md) | 9 | 3 | 2.4.2, 2.4.3 (67-70) |
| [02.12 Irregular spikes from a Poisson process](../../tutorial/u02_idealized_neurons/t02_12_poisson_trains/reader.md) | 9 | 4 | 2.5 (70-73) |
| [02.13 The one equation behind it all](../../tutorial/u02_idealized_neurons/t02_13_linear_ode/reader.md) | 7 | 2 | 2.6, 2.7.1 (73-74) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
