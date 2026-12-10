# Chapter 1: The Brain as Computer

Book pages 11-40. In BioNet: tutorial unit 1 (7 lessons, 63 steps), game world *Cortex City*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 17 |
| Figures | 17 (3 re-created by simulation, 2 as interactive widgets, 12 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 0 |
| Tables / equation groups | 1 / 0 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 10: 9 playable, 1 widget |
| Book examples (`examples/book_ch01_*`) with numeric book checks | 1 examples, 2 checks |

## Key simulations

![Lesson 1.1, step "The same spike, again and again": two Hodgkin-Huxley patches pushed with 700 and 1000 pA fire spikes of the same height (first peaks measured at 39.66 and 40.23 mV). The spike is all-or-none (Fig 1.1).](img/ch1-all-or-none.png)

*Lesson 1.1, step "The same spike, again and again": two Hodgkin-Huxley patches pushed with 700 and 1000 pA fire spikes of the same height (first peaks measured at 39.66 and 40.23 mV). The spike is all-or-none (Fig 1.1).*

![Lesson 1.6, "A saturating curve": five neurons driven harder and harder fire 0, 28.75, 57.5, 135 and 322.5 Hz, the S-shaped rate curve the book takes as the model neuron's activation function (Fig 1.17, p. 38).](img/ch1-adrian-curve.png)

*Lesson 1.6, "A saturating curve": five neurons driven harder and harder fire 0, 28.75, 57.5, 135 and 322.5 Hz, the S-shaped rate curve the book takes as the model neuron's activation function (Fig 1.17, p. 38).*

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 1 intro | 11-12 | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): Three parts of a neuron (read); How many? (read) | lesson steps |
| 1.1 The basic computing element | 12-14 | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md) | lesson steps |
| 1.1.1 The Synapse | 14-17 | [01.02 Synapses: excite or inhibit, never both](../../tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md) (; BCM/LTP part also)<br>[01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md)<br>[03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md) | lesson steps |
| 1.1.2 Computing Speed | 17-18 | [01.03 A slow computer: refractory ceiling and rate reading](../../tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md) | lesson steps |
| 1.2 The neocortex | 18-20 | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Two crumpled sheets (read); Activity flows up the hierarchy (check)<br>[01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A column of 3,560 cells (check) | lesson steps |
| 1.2.1 Cortical areas | 20-23 | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Areas, not lobes (read); Where does input go? (predict); Activity flows up the hierarchy (check) | lesson steps |
| 1.2.2 The pyramidal neuron | 23-25 | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): The pyramidal neuron (read)<br>[01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): Three parts of a neuron (read); The same spike, again and again (check) | lesson steps |
| 1.2.3 Corticocortical connectivity | 25-28 | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Six layers (read); Where does input go? (predict); Activity flows up the hierarchy (check) | lesson steps |
| 1.2.4 Cortical networks | 28-29 | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Cortical networks (read); The binding problem (reflect); Activity flows up the hierarchy (check) | lesson steps |
| 1.3 The minicolumn hypothesis | 29-30 | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Minicolumns (read); A column of 3,560 cells (check); Why repeat a unit? (reflect); With brakes (check); Without brakes (check) | lesson steps |
| 1.3.1 Columns, hypercolumns, minicolumns | 30-32 | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A vertical unit (read); Minicolumns (read); A column of 3,560 cells (check) | lesson steps |
| 1.3.2 Translaminar minicolumns | 33-34 | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Minicolumns (read); A column of 3,560 cells (check); Remove inhibition (predict); With brakes (check); Without brakes (check) (S2-S5; inhibition 15-20%) | lesson steps |
| 1.3.3 Topographic maps | 34-37 | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Maps of the world (read); Centre and surround (read); Guess first: spot, ring or flood? (predict); A spot on the centre (check); A ring around the centre (check); Light everywhere (check) | lesson steps |
| 1.4 Neuronal Networks: size, number, nature of computation, neural code, learning and memory, model neurons | 37-40 | [01.06 Fast answers from slow neurons: population coding](../../tutorial/u01_brain_as_computer/t01_06_population_code/reader.md) (size, number, 100-step, population code, Adrian)<br>[01.03 A slow computer: refractory ceiling and rate reading](../../tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md) (100-step reflection)<br>[01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md) (learning and memory, model neurons) | lesson steps |
| 1.4.1 Synaptic transmission | 39-39 | [01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md) (reader note (§8.2)) | reading card<br><sub>Draft stub of two sentences (p. 39): it only cites von der Malsburg's proposal that fast synaptic dynamics compute. BioNet has no short-term plasticity synapse yet (book-gap item 3.20, engine lane), so there is nothing to simulate here; the t03_11 short-term widget and the t01_07 Hebbian labs carry the topic.</sub> |
| 1.5 Further Reading | 40-40 | [01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md) (reader "Further reading" (§8.2)) | reading card<br><sub>Back matter: a reading list of books and reviews with no model, equation or figure to simulate; it is shown as the t01_07 reader's further-reading card.</sub> |
| 1.5.1 Historical landmarks | 40-40 | [01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md): Hebb's idea (read); LTP in the lab (read); Memories as outer products (read); Store two pairs, recall from a cue (check); Timing decided (check) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 1.1 | 12 | A historical recording of one action potential with a timing wave underneath: the spike is a brief, stereotyped voltage pulse. | simulated (shape) | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): Stronger push, bigger spike? (predict); The same spike, again and again (check) |  |  |
| 1.2 | 13 | Drawings of several neuron shapes and a classic stained-tissue drawing showing how varied real neurons look. | drawing / card | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): Three parts of a neuron (read) |  |  |
| 1.3 | 16 | How a chemical synapse passes a signal: spike arrives, calcium enters, vesicles release transmitter across a narrow cleft. | drawing / card | [01.02 Synapses: excite or inhibit, never both](../../tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md): A gap, not a wire (read) |  |  |
| 1.4 | 17 | A cartoon neuron (dendrites, soma, axon) and a brain slice where myelinated white matter looks dark beside grey matter. | drawing / card | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): Three parts of a neuron (read)<br>[06.01 Myelin and the need for compartments](../../tutorial/u06_isolated_neuron/t06_01_myelin/reader.md): Why so much white matter? (reflect) |  |  |
| 1.5 | 21 | Side view of a human brain hemisphere with its lobes, and a map that divides the cortex into numbered areas. | drawing / card | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Two crumpled sheets (read) |  |  |
| 1.6 | 22 | The cortex inflated and flattened by software so that the folded sheet and its sensory areas can be seen at once. | drawing / card | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Two crumpled sheets (read) |  |  |
| 1.7 | 22 | Cortical layers compared between six-layer neocortex and simpler allocortex, plus a pyramidal cell and its layer targets. | drawing / card | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Six layers (read); The pyramidal neuron (read) |  |  |
| 1.8 | 25 | A diagram of the cortical sheet: neocortex in the middle, allocortex at the edge, split into many linked areas. | drawing / card | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Two crumpled sheets (read) |  |  |
| 1.9 | 27 | Two six-layered cortical areas wired together: feedforward links leave upper layers, feedback links return to other layers. | simulated (toy) | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Where does input go? (predict); Activity flows up the hierarchy (check) |  |  |
| 1.10 | 28 | A wiring chart of visual areas in which most connections run both ways, with input arriving from the eye via the thalamus. | drawing / card | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Activity flows up the hierarchy (check); Cortical networks (read) |  |  |
| 1.11 | 32 | Orientation columns: neighbouring cells prefer slowly rotating line angles, so one full cycle spans a fraction of a millimetre. | widget | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A vertical unit (read) |  |  |
| 1.12 | 32 | A few typical excitatory and inhibitory connections inside one vertical minicolumn of cortex. | drawing / card | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Minicolumns (read); A column of 3,560 cells (check) |  |  |
| 1.13 | 34 | A minicolumn sketched as a bundle of pyramidal cells with short-range excitation and wider inhibition around it. | drawing / card | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Minicolumns (read); A column of 3,560 cells (check) |  |  |
| 1.14 | 35 | A classic drawing of the retina: light passes through layers of cells before reaching the photoreceptors at the back. | drawing / card | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Maps of the world (read) |  |  |
| 1.15 | 36 | Centre-surround receptive fields: a spot in the centre excites (or inhibits) a cell, a ring around it does the opposite. | widget | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): Centre and surround (read); Guess first: spot, ring or flood? (predict); A spot on the centre (check); A ring around the centre (check); Light everywhere (check) |  |  |
| 1.16 | 37 | Neurons touching through chemical synapses, with vesicles of transmitter waiting inside the sending terminals. | drawing / card | [01.02 Synapses: excite or inhibit, never both](../../tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md): A gap, not a wire (read)<br>[03.01 Neural networks as directed graphs](../../tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md): Dots and arrows (read) |  |  |
| 1.17 | 39 | A sensory neuron fires faster as the stimulus grows stronger: firing rate rises steadily with intensity. | simulated | [01.06 Fast answers from slow neurons: population coding](../../tutorial/u01_brain_as_computer/t01_06_population_code/reader.md): A saturating curve (check) | [book_ch01_population_rate](../../examples/book_ch01_population_rate/) | planned |

## Tables

| Table | Title | Where |
|---|---|---|
| 1.1 | Layer and projection target | [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md): Six layers (read) (interactive table)<br>[01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A column of 3,560 cells (check) (layered column: thalamus to layer IV, IV to II/III, II/III to V) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 1.1 | Stereotyped all-or-none AP shape | p.12 Fig 1.1, p.38 | yes | playable | [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md): The same spike, again and again (check); Too weak to fire (try) | Badge *All or None* |
| 1.2 | Refractory period caps the rate (≈500 Hz); sustainable 50–100 Hz | p.17 | yes | playable | [01.03 A slow computer: refractory ceiling and rate reading](../../tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md): Close to, never above (check); Move the ceiling (challenge) | Minigame *Top speed of a cell*<br>Badge *Speed Limit* |
| 1.3 | Rate code needs ≥10 ms; population coding from 1-ms snapshots of 100 neurons | p.17–18, 38 | yes | playable | [01.06 Fast answers from slow neurons: population coding](../../tutorial/u01_brain_as_computer/t01_06_population_code/reader.md): Population rate (check)<br>[01.03 A slow computer: refractory ceiling and rate reading](../../tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md): A crowd answers quickly (check)<br>Boss [Calm the Cortex](../../game/bosses/b1_calm_cortex/lesson.json): Mission 3: one cell or many? (predict) | Boss *Calm the Cortex*<br>Minigame *The 100-step puzzle* |
| 1.4 | Adrian's monotonic saturating rate vs intensity | p.38–39 Fig 1.17 | yes | playable | [01.06 Fast answers from slow neurons: population coding](../../tutorial/u01_brain_as_computer/t01_06_population_code/reader.md): A saturating curve (check)<br>[02.07 Interspike interval, rheobase and the f-I curve](../../tutorial/u02_idealized_neurons/t02_07_isi_fi/reader.md): A whole f-I curve (check) |  |
| 1.5 | BCM sliding threshold (quote) | p.16 | no | playable | Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: LTP, LTD and a runaway (check) |  |
| 1.6 | Recurrent excitation saturates; tonic inhibition stabilizes (15–20% inhibitory) | p.31–33 | yes | playable | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): With brakes (check); Without brakes (check)<br>Boss [Calm the Cortex](../../game/bosses/b1_calm_cortex/lesson.json): Mission 1: tame the crowd (challenge) | Boss *Calm the Cortex*<br>Badge *Calm Crowd* |
| 1.7 | Center-surround receptive fields | p.34–36 Fig 1.15 | no | playable | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A spot on the centre (check); A ring around the centre (check); Light everywhere (check); Explore a receptive field (read) |  |
| 1.8 | Orientation columns, topographic maps | p.30–36 Figs 1.11–1.13 | no | **widget** | Minigame *Cortex Explorer* (hotspot hunt)<br>[01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A vertical unit (read) | Minigame *Cortex Explorer* |
| 1.9 | Traub thalamocortical column (3500 neurons) | p.33 | no | playable | [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): A column of 3,560 cells (check) | Badge *Crowd Control* |
| 1.10 | Hebb; Anderson/Kohonen outer-product associative memory | p.40 | no | playable | [01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md): Store two pairs, recall from a cue (check); Timing decided (check); Store and recall (read) |  |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **1.8 Orientation columns, topographic maps** (widget). descriptive item: orientation columns and maps are explored with the w_cortex_layers diagram (t01_05 columns/minicolumns steps, Cortex Explorer hunt) and narrative; no graded step (the big_column and rf_* steps grade the column and receptive-field parts) Planned fix: optional: an orientation-map simulation, or record an exception for this descriptive item.

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [A population reads out a rate in one millisecond](../../examples/book_ch01_population_rate/) | One hundred Poisson neurons give a good rate estimate from a single 1 ms snapshot, while one neuron cannot. | 1.3 |  | 2 |
| [LTP by tetanus, LTD by slow stimulation](../../examples/book_ch03_tetanus_ltp_ltd/) | A short 100 Hz tetanus strengthens a synapse, minutes at 1 Hz weaken it, and a pure rate rule runs away (book pp. 97-98). | 3.18, 3.19, 1.5, 3.21 |  | 10 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [01.01 The neuron and its all-or-none spike](../../tutorial/u01_brain_as_computer/t01_01_computing_element/reader.md) | 7 | 3 | 1, 1.1 (11-14) |
| [01.02 Synapses: excite or inhibit, never both](../../tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md) | 8 | 4 | 1.1.1 (14-17) |
| [01.03 A slow computer: refractory ceiling and rate reading](../../tutorial/u01_brain_as_computer/t01_03_speed_limits/reader.md) | 8 | 5 | 1.1.2 (17-18) |
| [01.04 A tour of the cortex: sheets, areas, layers](../../tutorial/u01_brain_as_computer/t01_04_cortex_map/reader.md) | 8 | 2 | 1.2-1.2.4 (18-29) |
| [01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md) | 14 | 8 | 1.3-1.3.3 (29-37) |
| [01.06 Fast answers from slow neurons: population coding](../../tutorial/u01_brain_as_computer/t01_06_population_code/reader.md) | 8 | 4 | 1.4 (37-39) |
| [01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md) | 10 | 4 | 1.4 learning, 1.4.1, 1.5, 1.5.1 (39-40) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
