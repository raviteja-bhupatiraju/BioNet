# Chapter 6: Modeling an Isolated Biological Neuron

Book pages 203-251. In BioNet: tutorial unit 6 (10 lessons, 72 steps), game world *Dendrite Forest*, labs *Compartments: myelin, branches and a whole neuron*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 25 |
| Figures | 24 (9 re-created by simulation, 10 as interactive widgets, 5 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 8 |
| Tables / equation groups | 3 / 7 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 13: 12 playable, 1 widget |
| Book examples (`examples/book_ch06_*`) with numeric book checks | 6 examples, 98 checks |

## Key simulations

![Lesson 6.6, "Three snapshots (Fig 6.10)": a myelinated axon built from Tables 6.1-6.2. The spike front is 1.3 mm along at about 2 ms and 21.6 mm at 5.8 ms: 20 mm of myelinated axon in under 4 ms.](img/ch6-myelinated-axon.png)

*Lesson 6.6, "Three snapshots (Fig 6.10)": a myelinated axon built from Tables 6.1-6.2. The spike front is 1.3 mm along at about 2 ms and 21.6 mm at 5.8 ms: 20 mm of myelinated axon in under 4 ms.*

![Lesson 6.8, "Snapshots (Fig 6.15)": the book's branched passive dendrite with sealed and with clamped (Dirichlet) tips; at 2.5 ms the clamped tree peaks at 5.74 mV, and by 9.9 ms the sealed tree still holds 2.13 mV.](img/ch6-branched-dendrite.png)

*Lesson 6.8, "Snapshots (Fig 6.15)": the book's branched passive dendrite with sealed and with clamped (Dirichlet) tips; at 2.5 ms the clamped tree peaks at 5.74 mV, and by 9.9 ms the sealed tree still holds 2.13 mV.*

![Lesson 6.10, "Near input fires the axon": the assembled neuron (soma, dendrites, active axon); one synaptic input near the soma fires the cell and the spike reaches the end of the 2 mm axon at 7.83 ms.](img/ch6-whole-neuron.png)

*Lesson 6.10, "Near input fires the axon": the assembled neuron (soma, dendrites, active axon); one synaptic input near the soma fires the cell and the spike reaches the end of the 2 mm axon at 7.83 ms.*

> **Note on figure fits.** The first render flagged Fig 6.20 (lesson 6.4) at RMSE 48.2 mV because the fit compared every position against compartment 0. Matched per compartment it is 4.20 mV, within the 6.28 mV tolerance.

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 6.1 Introduction; 6.1.1 Branching cables | 203-204 | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md) | lesson steps |
| 6.2 Motivating compartments: myelin | 204-207 | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md) | lesson steps |
| 6.2.1 Choosing compartment length | 207-208 | [06.02 How long should a compartment be?](../../tutorial/u06_isolated_neuron/t06_02_compartment_length/reader.md) | lesson steps |
| 6.3 Membrane equation for compartments | 208-211 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | lesson steps |
| 6.3.1 CN for passive compartments | 212-213 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | lesson steps |
| 6.3.2 Compartment geometry | 214-214 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): A coupling conductance (predict) | lesson steps |
| 6.4 Impulse propagation using compartments | 214-216 | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) | lesson steps |
| 6.4.1 CN for active compartments | 216-218 | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) | lesson steps |
| 6.4.2 Compartment size and accuracy | 219-220 | [06.05 One big compartment spoils the spike](../../tutorial/u06_isolated_neuron/t06_05_compartment_accuracy/reader.md) | lesson steps |
| 6.5 Example: myelinated axon | 220-223 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md) | lesson steps |
| 6.5.1 Implementation notes | 223-224 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Vectors, not type tests (read); Three snapshots (Fig 6.10) (check) | lesson steps |
| 6.5.2 Capacitance formula | 225-225 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Three snapshots (Fig 6.10) (check); Node by node (check); An unfinished calculation (read) (unfinished draft: the graded myelin steps use its c_m/200 estimate) | lesson steps<br><sub>Unfinished draft section (p. 225): the capacitance formula is left incomplete. Its c_m/200 result runs in t06_06's graded myelin steps (fig610, node_times), and the game lab lab_myelin_wrap races axons with 200, 20 and 2 wraps.</sub> |
| 6.6 Modeling branching cables | 225-228 | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md) | lesson steps |
| 6.6.1 Numerically simulating branched compartments | 228-230 | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md) | lesson steps |
| 6.6.2 Subdividing segments | 230-231 | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Number the tree (read) | lesson steps |
| 6.7 Simulation example for branching compartments | 231-233 | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md) | lesson steps |
| 6.8 / 6.8.1 Hines's algorithm, Hines matrix | 233-235 | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md) | lesson steps |
| 6.9 / 6.9.1 Numerical stability | 235-237 | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Cost (read)<br>[05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md) | lesson steps |
| 6.10 / 6.10.1 Summing up; soma | 237-237 | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md) | lesson steps |
| 6.11 Annotated bibliography | 237-237 | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md) (reader) | reading card<br><sub>Back matter: an annotated list of references for chapter 6, with no model or equation to simulate; shown as a reader card in t06_10.</sub> |
| 6.12.1 Conductance between unequal compartments | 238-238 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Not a mistake (read) (S3 widget) | lesson steps |
| 6.13 Pseudocode linear cable | 238-240 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Guess: same cable, different pieces (predict); Same as the grid (Fig 5.14 again) (check) | lesson steps |
| 6.14 Pseudocode AP propagation | 240-242 | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) | lesson steps |
| 6.15 Pseudocode branching | 243-244 | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md) | lesson steps |
| 6.16, 6.16.1, 6.16.2 Alternative derivations | 243-251 | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md): Another way to write it (read) (S5, reading card) | reading card<br><sub>Appendix of alternative algebraic derivations (pp. 243-251) of the compartment equations that t06_10's graded steps already simulate; a derivation has no new behaviour to run, so it is played as the sequencing minigames mg_seq_twin_a and mg_seq_twin_b and read as a card.</sub> |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 6.1 | 205 | A myelinated axon cut into cylindrical segments wherever its shape changes. | drawing / card | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md): Wrapped in fat (read) |  |  |
| 6.2 | 206 | A spike at one node of a myelinated axon spreads passively to its neighbours and triggers the next node. | widget | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md): Hop from node to node (read) |  |  |
| 6.3 | 207 | Equal-length compartments fit poorly on an irregular neuron shape. | drawing / card | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md): Pieces of any size (read) |  |  |
| 6.4 | 209 | Two ways to place compartments on a grid: centred on the points or shifted by half a step. | widget | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Values at centres (read) |  |  |
| 6.5 | 211 | A dendrite segment split into three passive compartments, each a small RC circuit coupled by resistors. | drawing / card | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Not a mistake (read) |  |  |
| 6.6 | 215 | The first two active compartments of an axon model, each with Hodgkin-Huxley branches, coupled by a resistor. | drawing / card | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md): The backbone (read) |  |  |
| 6.7 | 216 | The equations of five coupled compartments drawn as a graph of nodes and coupling edges. | widget | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md): The backbone (read) |  |  |
| 6.8 | 219 | Voltage along an axon where one compartment is much longer than the rest: the spike shape is distorted there. | simulated | [06.05 One big compartment spoils the spike](../../tutorial/u06_isolated_neuron/t06_05_compartment_accuracy/reader.md): One coarse piece (Fig 6.8) (check) | [book_ch06_compartment_size](../../examples/book_ch06_compartment_size/) | planned |
| 6.9 | 220 | A partly myelinated axon split into unmyelinated, myelinated and node segments. | drawing / card | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Build it from tables (read) |  |  |
| 6.10 | 224 | A spike jumping along a myelinated axon, shown at three moments. | simulated | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Three snapshots (Fig 6.10) (check) | [book_ch06_myelinated_axon](../../examples/book_ch06_myelinated_axon/) | planned |
| 6.11 | 226 | A small branching tree of compartments, its numbering and the matching adjacency pattern. | widget | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Number the tree (read) |  |  |
| 6.12 | 227 | A branching tree numbered in Hines order, with compartments coupled by resistors, and its matrix. | widget | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Number the tree (read) |  |  |
| 6.13 | 230 | Hines numbering when each branch holds several compartments. | widget | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Number the tree (read) |  |  |
| 6.14 | 231 | The matrix layout for that branched model. | widget | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Number the tree (read) |  |  |
| 6.15 | 232 | Voltage across a branched passive cable at two moments, for fixed-voltage and for sealed ends. | simulated | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check) | [book_ch06_branched_passive](../../examples/book_ch06_branched_passive/) | `fig6_15_dirichlet.csv`<br>`fig6_15_sealed.csv` |
| 6.16 | 233 | The arrays the Hines algorithm uses to store a branched system compactly. | widget | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Eliminate along parents (read) |  |  |
| 6.17 | 235 | An algorithm that solves the equations of a branching cable (Hines elimination). | widget | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Eliminate along parents (read) |  | `hines_check.csv` |
| 6.18 | 236 | The same arrays after forward elimination. | widget | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Eliminate along parents (read) |  |  |
| 6.19 | 239 | Pseudocode for the passive cable in compartment form with time-varying input. | simulated (code card) | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Guess: same cable, different pieces (predict); Same as the grid (Fig 5.14 again) (check) | [book_ch05_alpha_input](../../examples/book_ch05_alpha_input/) | `fig6_19.csv` |
| 6.20 | 241 | Program for action potential propagation using compartments. | simulated (code card) | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md): Same speed (Fig 6.20) (check) | [book_ch05_colliding_aps](../../examples/book_ch05_colliding_aps/) | `fig6_20.csv` |
| 6.21 | 242 | Setting up conductances for a branched compartment model. | simulated (code card) | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check) |  | `fig6_15_dirichlet.csv` |
| 6.22 | 242 | Building the coupling matrix for a branched model with fixed-voltage ends. | simulated (code card) | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check) |  | `fig6_15_dirichlet.csv` |
| 6.23 | 244 | Sealed-end boundary handling for branched compartments. | simulated (code card) | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check) |  | `fig6_15_sealed.csv` |
| 6.24 | 244 | Sealed-end boundary handling for a single cable. | simulated (code card) | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check) |  | `fig6_15_sealed.csv` |

## Tables

| Table | Title | Where |
|---|---|---|
| 6.1 | Myelinated axon segments | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Build it from tables (read) (editable tables) |
| 6.2 | Myelinated axon compartments | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Build it from tables (read) (editable tables) |
| 6.3 | Hines forward elimination | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Eliminate along parents (read) (widget replays it) |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 6.1-6.4 | [06.02 How long should a compartment be?](../../tutorial/u06_isolated_neuron/t06_02_compartment_length/reader.md) |
| 6.5-6.30, 6.66-6.69 | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) |
| 6.31-6.47 | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) |
| 6.48-6.54 | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md) |
| 6.55-6.63 | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md) |
| 6.64-6.65 | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md) |
| 6.70-6.104 | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 6.1 | Myelin, saltatory conduction motivation | p.204–207 Figs 6.1–6.3 | yes | playable | [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md): The race (check); Bonus: one bad internode (try) |  |
| 6.2 | Choosing compartment length; centered vs shifted compartments | p.207–209 Fig 6.4 | yes | playable | [06.02 How long should a compartment be?](../../tutorial/u06_isolated_neuron/t06_02_compartment_length/reader.md): Shrink until it stops changing (check)<br>Boss [Build-a-Neuron](../../game/bosses/b6_build_neuron/lesson.json): Mission 1: cut it right (challenge) | Boss *Build-a-Neuron* |
| 6.3 | Compartment membrane equation; conductance between unequal compartments (§6.12.1) | p.208–214, 238 Fig 6.5 | yes | playable | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Same as the grid (Fig 5.14 again) (check); Mission: the junction (check) |  |
| 6.4 | CN for passive compartments, reproducing Fig 5.14 | p.212–214, 239 Fig 6.19 | yes | playable | [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md): Same as the grid (Fig 5.14 again) (check) | Minigame *Passive compartments* |
| 6.5 | Active HH compartments with CN | p.214–219 Figs 6.6–6.7, 6.20 | yes | playable | [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md): Same speed (Fig 6.20) (check); Try: apply TTX (try) | Minigame *Active compartments* |
| 6.6 | Compartment-size accuracy (one 0.2 mm compartment) | p.219 Fig 6.8 | yes | playable | [06.05 One big compartment spoils the spike](../../tutorial/u06_isolated_neuron/t06_05_compartment_accuracy/reader.md): One coarse piece (Fig 6.8) (check); Make it normal again (try) | Boss *Build-a-Neuron* |
| 6.7 | Myelinated axon: 189 compartments, Tables 6.1–6.2, nodes with 10× g | p.220–225 Figs 6.9–6.10 | yes | playable | [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md): Three snapshots (Fig 6.10) (check); Node by node (check); Challenge: make it fail (challenge)<br>Lab [Compartments: myelin, branches and a whole neuron](../../lessons/15_book_ch6_compartments/lesson.json): Check: saltatory conduction (check) | Boss *Build-a-Neuron*<br>Badge *Leapfrog* |
| 6.8 | Branching cables, Hines numbering, adjacency matrices | p.225–231 Figs 6.11–6.14 | yes | playable | [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md): Current splits at a branch (check) |  |
| 6.9 | Branched passive example: 4 × 40 compartments, injection at 61, Dirichlet vs sealed | p.231–232 Fig 6.15 | yes | playable | [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md): Snapshots (Fig 6.15) (check); Continuous at the branch point (check) | Boss *Build-a-Neuron* |
| 6.10 | Hines algorithm, O(n) elimination | p.233–236 Figs 6.16–6.18, Table 6.3 | yes | playable | [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md): Same tree, different numbers (check) | Minigame *Hines: going up the tree*<br>Minigame *Hines: coming back down* |
| 6.11 | Numerical stability, diagonal dominance (6.65) | p.235–237 | yes | playable | [05.13 Under the hood: tridiagonal solvers](../../tutorial/u05_cables/t05_13_tridiagonal/reader.md): Mission: an absurd step (check) |  |
| 6.12 | Assembling a neuron: soma + dendrites + axon | p.237 | yes | playable | [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md): Near input fires the axon (check); Try: move it away (try)<br>Lab [Compartments: myelin, branches and a whole neuron](../../lessons/15_book_ch6_compartments/lesson.json): Check: a whole neuron (check) | Boss *Build-a-Neuron* |
| 6.13 | Pseudocode appendices and alternative derivations | p.238–251 Figs 6.21–6.24 | no | **widget** | Minigame *Branching compartments* (sequence)<br>Minigame *Twin derivations: the spike* (sequence)<br>Minigame *Twin derivations: the branches* (sequence)<br>[06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md): Another way to write it (read) | Minigame *Passive compartments*<br>Minigame *Active compartments*<br>Minigame *Branching compartments*<br>Minigame *Twin derivations: the spike*<br>Minigame *Twin derivations: the branches* |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **6.13 Pseudocode appendices and alternative derivations** (widget). gaps.json records no gap text for this item; its evidence is an interactive widget or reading step.

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [A branched passive dendrite](../../examples/book_ch06_branched_passive/) | Current injected into one branch of a Y-shaped dendrite spreads through the branch point into the other branches. | 6.8, 6.9 | 6.11, 6.12, 6.13, 6.14, 6.15, 6.21, 6.22, 6.23, 6.24 | 46 |
| [How long may a compartment be?](../../examples/book_ch06_compartment_size/) | Replacing one 40 um compartment by a 200 um one distorts the action potential there, while its mirror image stays clean. | 6.2, 6.6 | 6.4, 6.8 | 7 |
| [Hines numbering: same tree, same answer](../../examples/book_ch06_hines_numbering/) | The Hines solver handles any numbering of a branched tree in linear time; two numberings of one tree give identical voltages. | 6.10, 6.11, 6.8 | 6.11, 6.12, 6.13, 6.16, 6.17, 6.18, 6.3 | 16 |
| [Saltatory conduction in a myelinated axon](../../examples/book_ch06_myelinated_axon/) | With myelin between nodes of Ranvier the action potential jumps from node to node and crosses 20 mm in about 2 ms. | 6.1, 6.7 | 6.1, 6.2, 6.9, 6.10, 6.1, 6.2 | 12 |
| [Assembling a neuron: soma, dendrites and axon](../../examples/book_ch06_neuron/) | A current step into the soma of a small model neuron fires an action potential that runs down the axon to the terminal. | 6.12 |  | 8 |
| [Compartments of different size and radius](../../examples/book_ch06_unequal_compartments/) | A thick dendrite meets a thin one: the voltage stays continuous at the junction and each part decays with its own lambda. | 6.3, 6.11 |  | 9 |
| [A brief input current spreading along a dendrite](../../examples/book_ch05_alpha_input/) | An alpha-shaped current pulse at the centre of a 6 mm dendrite: the voltage peaks later and lower the farther you look. | 5.13, 6.4 | 5.14, 5.21, 6.19 | 22 |
| [Colliding action potentials](../../examples/book_ch05_colliding_aps/) | Action potentials started at both ends of a 4 mm axon travel inward at 0.47 mm/ms and annihilate when they meet. | 5.14, 5.15, 6.5, 5.16 | 5.15, 5.16, 5.17, 5.22, 5.23, 5.24, 6.20 | 28 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [Compartments: myelin, branches and a whole neuron](../../lessons/15_book_ch6_compartments/lesson.json) | 12 | 8 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md) | 8 | 3 | 6.1, 6.1.1, 6.2 (203-207) |
| [06.02 How long should a compartment be?](../../tutorial/u06_isolated_neuron/t06_02_compartment_length/reader.md) | 7 | 3 | 6.2.1 (207-208) |
| [06.03 The compartment equation](../../tutorial/u06_isolated_neuron/t06_03_compartment_equation/reader.md) | 9 | 5 | 6.3, 6.3.1, 6.3.2, 6.12.1, 6.13 (208-214, 238-240) |
| [06.04 Active compartments](../../tutorial/u06_isolated_neuron/t06_04_active_compartments/reader.md) | 7 | 4 | 6.4, 6.4.1, 6.14 (214-218, 240-242) |
| [06.05 One big compartment spoils the spike](../../tutorial/u06_isolated_neuron/t06_05_compartment_accuracy/reader.md) | 6 | 3 | 6.4.2 (219-220) |
| [06.06 A myelinated axon](../../tutorial/u06_isolated_neuron/t06_06_myelinated_axon/reader.md) | 8 | 4 | 6.5, 6.5.1, 6.5.2 (220-225) |
| [06.07 Branching cables and Hines numbering](../../tutorial/u06_isolated_neuron/t06_07_branching/reader.md) | 6 | 2 | 6.6, 6.6.1, 6.6.2 (225-231) |
| [06.08 A branched dendrite responds](../../tutorial/u06_isolated_neuron/t06_08_branched_example/reader.md) | 7 | 4 | 6.7, 6.15 (231-233, 243-244) |
| [06.09 Hines's algorithm](../../tutorial/u06_isolated_neuron/t06_09_hines_algorithm/reader.md) | 6 | 2 | 6.8, 6.9 (233-237) |
| [06.10 Assembling a neuron](../../tutorial/u06_isolated_neuron/t06_10_whole_neuron/reader.md) | 8 | 4 | 6.10, 6.11, 6.16 (237, 243-251) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
