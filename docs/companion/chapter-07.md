# Chapter 7: Dynamical System Models of Neural Spiking

Book pages 253-280. In BioNet: tutorial unit 7 (9 lessons, 69 steps), game world *Phase-Plane Peaks*, labs *Dynamical systems: swings, loops and the onset of firing*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 14 |
| Figures | 9 (7 re-created by simulation, 1 as interactive widgets, 1 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 6 |
| Tables / equation groups | 0 / 9 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 15: 13 playable, 2 widget |
| Book examples (`examples/book_ch07_*`) with numeric book checks | 7 examples, 82 checks |

## Key simulations

![Lesson 7.2, "Against the book's curve": the frictionless spring; the simulated x1 lies on the reference curve of Fig 7.1 to within 3e-8.](img/ch7-spring.png)

*Lesson 7.2, "Against the book's curve": the frictionless spring; the simulated x1 lies on the reference curve of Fig 7.1 to within 3e-8.*

![Lesson 7.3, "One cycle": trajectories of the Van der Pol oscillator started inside and outside settle on the same loop, period 8.86 and peak x1 = 2.02 (Fig 7.2).](img/ch7-van-der-pol.png)

*Lesson 7.3, "One cycle": trajectories of the Van der Pol oscillator started inside and outside settle on the same loop, period 8.86 and peak x1 = 2.02 (Fig 7.2).*

![Lesson 7.4, "Fire at I = -0.4": two FitzHugh-Nagumo trajectories join the same limit cycle with period 11.23, 5 spikes in 60 time units (Fig 7.3).](img/ch7-fitzhugh-nagumo.png)

*Lesson 7.4, "Fire at I = -0.4": two FitzHugh-Nagumo trajectories join the same limit cycle with period 11.23, 5 spikes in 60 time units (Fig 7.3).*

![Lesson 7.8, "The ramp (Fig 7.7a)": I is lowered slowly and the oscillation appears suddenly with full amplitude, the subcritical Hopf bifurcation. The fit readout in this screenshot predates the ramp-cell fix (see the note below).](img/ch7-hopf-ramp.png)

*Lesson 7.8, "The ramp (Fig 7.7a)": I is lowered slowly and the oscillation appears suddenly with full amplitude, the subcritical Hopf bifurcation. The fit readout in this screenshot predates the ramp-cell fix (see the note below).*

![Book lab "Dynamical systems", "Observe: firing starts abruptly": just past the Hopf point the model already fires about 80 events per second, a type II onset at a finite rate.](img/ch7-lab-type2.png)

*Book lab "Dynamical systems", "Observe: firing starts abruptly": just past the Hopf point the model already fires about 80 events per second, a type II onset at a finite rate.*

> **Note on figure fits.** The first render's 0.78 for Fig 7.7 came from fitting the wrong cell (a resting FitzHugh-Nagumo cell). Tied to the ramp cell the curves agree to RMSE 0.00045 before the onset, but the onset itself is at 911.3 ms in BioNet vs 918 ms in the book's CSV, which gives 0.56 over the whole trace (tolerance 0.11). Re-running the book's model in Python gives 917.7 ms as written, 913.3 ms with the input held per step and 824 ms in single precision: near a subcritical Hopf bifurcation the onset time is set by rounding, so no simulator can match it exactly. That sensitivity is itself the lesson of the figure.

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 7.1 Introduction | 253-255 | [07.01 State, phase space and trajectories](../../tutorial/u07_dynamical_systems/t07_01_state_space/reader.md) | lesson steps |
| 7.2 Qualitative examples | 255-255 | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md) | lesson steps |
| 7.2.1 Linear oscillations | 255-258 | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md) | lesson steps |
| 7.2.2 Intrinsic nonlinear oscillations | 258-260 | [07.03 Van der Pol: an oscillator that keeps its size](../../tutorial/u07_dynamical_systems/t07_03_van_der_pol/reader.md) | lesson steps |
| 7.2.2 Neuronal excitability and bifurcations | 260-262 | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md) | lesson steps |
| 7.2.3 Other examples | 262-263 | [07.05 Predators, prey and chaos](../../tutorial/u07_dynamical_systems/t07_05_other_systems/reader.md) | lesson steps |
| 7.3 Systems of linear ODEs | 263-265 | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md) | lesson steps |
| 7.3.1 Homogeneous systems | 265-270 | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md) | lesson steps |
| 7.4 Qualitative analysis of nonlinear systems | 270-270 | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md) | lesson steps |
| 7.4.1 The van der Pol system | 270-273 | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md) | lesson steps |
| 7.4.2 The FitzHugh-Nagumo system | 273-277 | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md) | lesson steps |
| 7.5 The Izhikevich model | 277-278 | [07.09 The Izhikevich model as a hybrid dynamical system](../../tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md) | lesson steps |
| 7.6 Further reading | 278-278 | [07.09 The Izhikevich model as a hybrid dynamical system](../../tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md): Where to go next (read) | reading card<br><sub>Back matter: a reading list for chapter 7, with no model or equation to simulate; shown as a reading card in t07_09.</sub> |
| 7.7.1-7.7.2 Matrix appendix | 278-280 | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md): Write it as a matrix (read); Matrices compose (read) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 7.1 | 257 | A frictionless spring: trajectories are closed ellipses in the phase plane, and both variables oscillate forever. | simulated | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md): Two ellipses (check); Against the book's curve (check) | [book_ch07_linear_oscillator](../../examples/book_ch07_linear_oscillator/) | `fig7_1.csv` |
| 7.2 | 259 | The van der Pol oscillator: trajectories from inside and outside both settle onto the same closed loop. | simulated | [07.03 Van der Pol: an oscillator that keeps its size](../../tutorial/u07_dynamical_systems/t07_03_van_der_pol/reader.md): One cycle (check) | [book_ch07_vanderpol](../../examples/book_ch07_vanderpol/) | `fig7_2.csv` |
| 7.3 | 260 | FitzHugh-Nagumo with input that makes it oscillate: trajectories approach a limit cycle. | simulated | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md): Fire at I = -0.4 (check) | [book_ch07_fhn_cycle_or_rest](../../examples/book_ch07_fhn_cycle_or_rest/) | `fig7_3.csv` |
| 7.4 | 262 | FitzHugh-Nagumo with no input: the trajectory returns to rest after at most one excursion. | simulated | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md): Rest at I = 0 (check) | [book_ch07_fhn_cycle_or_rest](../../examples/book_ch07_fhn_cycle_or_rest/) | `fig7_4.csv` |
| 7.5 | 271 | Van der Pol nullclines, a cubic and a line, crossing at one equilibrium, with the limit cycle drawn around them. | simulated | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md): The only equilibrium (check) | [book_ch07_vanderpol](../../examples/book_ch07_vanderpol/) | `fig7_2.csv` |
| 7.6 | 274 | FitzHugh-Nagumo nullclines for two inputs: one equilibrium is stable, the other unstable. | simulated | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md): I = 0: a stable spiral (check); Unstable spiral, stable cycle (check) |  | planned |
| 7.7 | 277 | As input to FitzHugh-Nagumo is lowered, oscillations appear (a Hopf bifurcation); a trapping region guarantees a cycle. | simulated (+W) | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md): The ramp (Fig 7.7a) (check); A trap for trajectories (read) | [book_ch07_fhn_hopf_ramp](../../examples/book_ch07_fhn_hopf_ramp/) | `fig7_7a.csv` |
| 7.8 | 278 | Composing two functions drawn as a chain of boxes. | drawing / card | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md): Matrices compose (read) |  |  |
| 7.9 | 279 | A matrix maps the unit square to a parallelogram whose area equals the determinant. | widget | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md): Write it as a matrix (read) |  |  |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 7.1-7.2 | [07.01 State, phase space and trajectories](../../tutorial/u07_dynamical_systems/t07_01_state_space/reader.md) |
| 7.3-7.7 | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md) |
| 7.8-7.11 | [07.03 Van der Pol: an oscillator that keeps its size](../../tutorial/u07_dynamical_systems/t07_03_van_der_pol/reader.md) |
| 7.12-7.13 | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md) |
| 7.14-7.15 | [07.05 Predators, prey and chaos](../../tutorial/u07_dynamical_systems/t07_05_other_systems/reader.md) |
| 7.16-7.44, 7.60-7.65 | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md) |
| 7.45-7.49 | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md) |
| 7.50-7.58 | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md) |
| 7.59 | [07.09 The Izhikevich model as a hybrid dynamical system](../../tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 7.1 | 2-D system notation; phase plane, trajectories (7.1–7.2) | p.253–255 | yes | playable | [07.01 State, phase space and trajectories](../../tutorial/u07_dynamical_systems/t07_01_state_space/reader.md): Run it (check) |  |
| 7.2 | Mass-spring damped oscillator (7.3–7.5) | p.255–256 | yes | playable | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md): Add friction (try) |  |
| 7.3 | Undamped linear oscillator, cos(√2 t) (7.6–7.7) | p.256–257 Fig 7.1 | yes | playable | [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md): Two ellipses (check)<br>Lab [Dynamical systems: swings, loops and the onset of firing](../../lessons/13_book_ch7_dynamics/lesson.json): Observe: a swing that never changes (check) |  |
| 7.4 | Van der Pol c = 3, limit cycle (7.8–7.11) | p.258–259 Fig 7.2 | yes | playable | [07.03 Van der Pol: an oscillator that keeps its size](../../tutorial/u07_dynamical_systems/t07_03_van_der_pol/reader.md): One cycle (check); Kick it (try) | Badge *Round and Round* |
| 7.5 | FitzHugh-Nagumo: limit cycle at I = −0.4, fixed point at I = 0 (7.12–7.13) | p.259–262 Figs 7.3–7.4 | yes | playable | [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md): Rest at I = 0 (check); Fire at I = -0.4 (check) |  |
| 7.6 | Lotka-Volterra (7.14) | p.262 | yes | playable | [07.05 Predators, prey and chaos](../../tutorial/u07_dynamical_systems/t07_05_other_systems/reader.md): The cycle (check) |  |
| 7.7 | Lorenz chaos (7.15) | p.263 | yes | playable | [07.05 Predators, prey and chaos](../../tutorial/u07_dynamical_systems/t07_05_other_systems/reader.md): Sensitive dependence (check) | Badge *Butterfly* |
| 7.8 | Linear systems: equilibrium −M⁻¹b, eigenvalues, τ/Δ classification | p.263–270 | yes | playable | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md): Make a stable spiral (challenge); A saddle (check) |  |
| 7.9 | Nullclines and equilibria (van der Pol) | p.270–271 Fig 7.5 | yes | playable | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md): The only equilibrium (check) |  |
| 7.10 | Jacobian; van der Pol eigenvalues 2.62/0.38, unstable node | p.272–273 | yes | playable | [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md): Measure the growth (check) |  |
| 7.11 | FHN nullclines; stable spiral at I = 0, unstable at I = −0.4 | p.273–276 Fig 7.6 | yes | playable | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md): I = 0: a stable spiral (check); Unstable spiral, stable cycle (check) | Boss *Hopf Hunter* |
| 7.12 | Hopf bifurcation under a slow I ramp | p.276–277 Fig 7.7a | yes | playable | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md): The ramp (Fig 7.7a) (check); Bifurcation diagram (check)<br>Boss [Hopf Hunter](../../game/bosses/b7_hopf_hunter/lesson.json): Mission 1: find the edge (challenge) | Boss *Hopf Hunter*<br>Badge *Hopf Hunter* |
| 7.13 | Poincaré-Bendixson trapping region | p.276–277 Fig 7.7b | no | **widget** | [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md): A trap for trajectories (read) |  |
| 7.14 | Izhikevich model as a hybrid system | p.277–278 | yes | playable | [07.09 The Izhikevich model as a hybrid dynamical system](../../tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md): Slow onset (check); Change b (try) |  |
| 7.15 | Matrix appendix (composition, inverse, determinant) | p.278–280 Figs 7.8–7.9 | no | **widget** | [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md): Matrices compose (read) |  |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **7.13 Poincaré-Bendixson trapping region** (widget). gaps.json records no gap text for this item; its evidence is an interactive widget or reading step.
- **7.15 Matrix appendix (composition, inverse, determinant)** (widget). gaps.json records no gap text for this item; its evidence is an interactive widget or reading step.

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [FitzHugh-Nagumo: firing or resting](../../examples/book_ch07_fhn_cycle_or_rest/) | With input I = -0.4 the FitzHugh-Nagumo neuron oscillates for ever; with I = 0 it settles at rest near (1.2, -0.62). | 7.5 | 7.3, 7.4 | 10 |
| [A slow ramp of the input drives FitzHugh-Nagumo into oscillation](../../examples/book_ch07_fhn_hopf_ramp/) | Lowering the input I slowly from 0 makes the resting neuron suddenly start oscillating at full size: a Hopf bifurcation. | 7.12 | 7.7a | 7 |
| [The undamped linear oscillator](../../examples/book_ch07_linear_oscillator/) | Two starting points give two separate closed orbits: sinusoidal swings that never grow and never fade. | 7.3 | 7.1 | 14 |
| [The Lorenz system: chaos from three equations](../../examples/book_ch07_lorenz/) | Two starts that differ by one part in a hundred million stay together for a while and then follow completely different paths. | 7.7 |  | 20 |
| [Rabbits and foxes: predator-prey cycles](../../examples/book_ch07_lotka_volterra/) | Prey and predators rise and fall in a repeating cycle, predators lagging behind, on loops that depend on the start. | 7.6 |  | 10 |
| [A mass on a spring, with and without friction](../../examples/book_ch07_spring/) | Three identical springs start from the same stretch; friction decides whether the swings go on, fade or never start. | 7.2 |  | 15 |
| [The van der Pol limit cycle](../../examples/book_ch07_vanderpol/) | Two different starts end on the same repeating loop, the stable limit cycle of a self-sustained oscillator. | 7.4 | 7.2 | 6 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [Dynamical systems: swings, loops and the onset of firing](../../lessons/13_book_ch7_dynamics/lesson.json) | 18 | 14 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [07.01 State, phase space and trajectories](../../tutorial/u07_dynamical_systems/t07_01_state_space/reader.md) | 6 | 2 | 7.1 (253-255) |
| [07.02 A spring: the linear oscillator](../../tutorial/u07_dynamical_systems/t07_02_linear_oscillator/reader.md) | 8 | 5 | 7.2.1 (255-258) |
| [07.03 Van der Pol: an oscillator that keeps its size](../../tutorial/u07_dynamical_systems/t07_03_van_der_pol/reader.md) | 6 | 3 | 7.2.2 (258-260) |
| [07.04 FitzHugh-Nagumo: rest or fire](../../tutorial/u07_dynamical_systems/t07_04_fhn_excitability/reader.md) | 7 | 4 | 7.2.2 excitability (260-262) |
| [07.05 Predators, prey and chaos](../../tutorial/u07_dynamical_systems/t07_05_other_systems/reader.md) | 7 | 4 | 7.2.3 (262-263) |
| [07.06 Linear systems, eigenvalues and the trace-determinant map](../../tutorial/u07_dynamical_systems/t07_06_linear_systems/reader.md) | 8 | 3 | 7.3, 7.3.1, 7.7 (263-270, 278-280) |
| [07.07 Nullclines, equilibria and the Jacobian](../../tutorial/u07_dynamical_systems/t07_07_nullclines_vdp/reader.md) | 9 | 6 | 7.4, 7.4.1 (270-273) |
| [07.08 Stability of FitzHugh-Nagumo and the Hopf bifurcation](../../tutorial/u07_dynamical_systems/t07_08_fhn_hopf/reader.md) | 11 | 7 | 7.4.2 (273-277) |
| [07.09 The Izhikevich model as a hybrid dynamical system](../../tutorial/u07_dynamical_systems/t07_09_izhikevich_hybrid/reader.md) | 7 | 3 | 7.5, 7.6 (277-278) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
