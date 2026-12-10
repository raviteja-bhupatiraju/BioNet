# Chapter 3: Idealized Synapses

Book pages 75-117. In BioNet: tutorial unit 3 (17 lessons, 155 steps), game world *Synapse Straits*, labs *Book chapter 3: conductance synapses*, *Book chapter 3: synapses that learn*, *Book chapters 2 and 3: noise you can control*.

[Back to the companion overview](README.md)

## At a glance

| | count |
|---|---|
| Sections mapped to lesson steps | 28 |
| Figures | 11 (7 re-created by simulation, 1 as interactive widgets, 3 as original drawings or reading cards) |
| Figures with a book reference curve (CSV) for a live fit | 0 |
| Tables / equation groups | 0 / 12 |
| Audit items ([gaps.json](../../crates/bionet-audit-check/data/gaps.json)) | 34: 33 playable, 1 partial |
| Book examples (`examples/book_ch03_*`) with numeric book checks | 26 examples, 161 checks |

## Key simulations

![Lesson 3.12, "Watch the whole window": 41 runs of 400 ms, each pairing one pre- with one postsynaptic spike, trace out the STDP window of Fig 3.8; the largest gap to the expected values is 4.8e-7.](img/ch3-stdp-window.png)

*Lesson 3.12, "Watch the whole window": 41 runs of 400 ms, each pairing one pre- with one postsynaptic spike, trace out the STDP window of Fig 3.8; the largest gap to the expected values is 4.8e-7.*

![Lesson 3.6, "Compare the three": the direct sum, the exact trace and the forward-Euler trace of the same synaptic conductance (book section 3.4); the sum and the exact trace agree, forward Euler decays too fast (ratio 0.79).](img/ch3-conductance-traces.png)

*Lesson 3.6, "Compare the three": the direct sum, the exact trace and the forward-Euler trace of the same synaptic conductance (book section 3.4); the sum and the exact trace agree, forward Euler decays too fast (ratio 0.79).*

![Lesson 3.5, "Summation of a random train": alpha and exponential conductances driven by the same train; mean alpha conductance 0.13 nS, ratio of the two exactly 2.00 as derived.](img/ch3-temporal-summation.png)

*Lesson 3.5, "Summation of a random train": alpha and exponential conductances driven by the same train; mean alpha conductance 0.13 nS, ratio of the two exactly 2.00 as derived.*

![Beyond the text, lesson 3.15, "The AND gate in action": an NMDA synapse with magnesium block (book pp. 109-111). The same glutamate gives about 6 times more NMDA conductance in a cell held at -30 mV than at rest (measured ratio 5.98).](img/ch3-nmda-coincidence.png)

*Beyond the text, lesson 3.15, "The AND gate in action": an NMDA synapse with magnesium block (book pp. 109-111). The same glutamate gives about 6 times more NMDA conductance in a cell held at -30 mV than at rest (measured ratio 5.98).*

![Beyond the text, lesson 3.15, "Early LTP fades, late LTP stays": a weak burst raises the weight by about 0.4 nS and decays back; a long burst crosses the threshold for a late change of about 1 nS that persists (book pp. 110-111).](img/ch3-early-late-ltp.png)

*Beyond the text, lesson 3.15, "Early LTP fades, late LTP stays": a weak burst raises the weight by about 0.4 nS and decays back; a long burst crosses the threshold for a late change of about 1 nS that persists (book pp. 110-111).*

## Sections

| Section | Pages | Where it is simulated or taught | Form |
|---|---|---|---|
| 3.1 Introduction | 75-78 | [03.01 Neural networks as directed graphs](../../tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md) | lesson steps |
| 3.2 Basic biology of synaptic transmission | 78-81 | [03.02 Inside a chemical synapse](../../tutorial/u03_idealized_synapses/t03_02_synaptic_biology/reader.md) | lesson steps |
| 3.3 A synaptic equivalent circuit | 81-81 | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md) | lesson steps |
| 3.3.1 Events at the postsynaptic membrane | 81-82 | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): A conductance with a battery (read); Watch: current depends on voltage (check) | lesson steps |
| 3.3.2 Basic synaptic equivalent circuit; other waveforms | 82-86 | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md) | lesson steps |
| 3.3.3 Modeling synaptic delay | 86-86 | [03.04 Synaptic delay and the step function](../../tutorial/u03_idealized_synapses/t03_04_synaptic_delay/reader.md) | lesson steps |
| 3.3.4 Temporal summation | 86-88 | [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md) | lesson steps |
| 3.3.5 Conductance traces | 89-90 | [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md) | lesson steps |
| 3.3.6 Multiple converging synapses | 90-91 | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md): Synapses side by side (read); Watch: invisible alone (check); Watch: the silent veto (check) | lesson steps |
| 3.3.7 Excitatory, inhibitory, shunting synapses | 91-92 | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md) | lesson steps |
| 3.3.8 Combining spike trains, synapses and a neuron | 92-94 | [03.08 A cortical cell listening to three synapses](../../tutorial/u03_idealized_synapses/t03_08_rs_with_synapses/reader.md) | lesson steps |
| 3.3.9 Izhikevich neuron with multiple synapses; spike-time interpolation | 94-95 | [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md) | lesson steps |
| 3.4 Synaptic modification and patterned input | 95-96 | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md) | lesson steps |
| 3.4.1 Hebb's postulate and associative learning | 96-97 | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md): Learning by association (read); 'Takes part in firing it' (read)<br>[01.07 Learning lives in synapses](../../tutorial/u01_brain_as_computer/t01_07_learning_memory/reader.md) | lesson steps |
| 3.4.2 Initial discovery of synaptic plasticity | 97-99 | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md): The 1973 experiment (read); Guess first: high versus low frequency (predict); Watch: a tetanus in the simulator (check); Watch: the weights themselves (check); A first rule (read); Try it: switch LTD off (try) | lesson steps |
| 3.4.3 Types of synaptic plasticity | 99-99 | [03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md) | lesson steps |
| 3.4.4 STDP learning | 99-102 | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md) | lesson steps |
| 3.4.5 Implementing STDP | 102-106 | [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md) | lesson steps |
| 3.4.6 STDP across synaptic inputs | 106-107 | [03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md) | lesson steps |
| 3.4.7 A broader context | 107-108 | [03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md): Beyond pairs (read)<br>[03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md): Think about it: not universal (reflect); Watch: the whole window (check); Challenge: set the ceiling (challenge); Guess first: a pairing at +5 ms (predict) | lesson steps |
| 3.5 Physiological substrates; NMDA | 108-111 | [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md) (; time-scale quotes also)<br>[03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md) | lesson steps |
| 3.6 Synaptic noise, reliability, quantal release | 111-113 | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md) | lesson steps |
| 3.6.1 A quantal model of transmitter release | 113-114 | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md) | lesson steps |
| 3.7 Towards a measure of synaptic efficacy | 114-114 | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md) | lesson steps |
| 3.8 Possible sites underlying plasticity | 115-115 | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md): Where can learning act? (read); Watch: same efficacy, different synapses (check); Try it: halve the efficacy (try) | lesson steps |
| 3.8.1 Revised equivalent circuit | 115-115 | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md): Watch: same efficacy, different synapses (check); Try it: halve the efficacy (try); An unfinished page (read) (draft stub: the graded efficacy steps play the circuit's adjustable release sites) | lesson steps<br><sub>Draft stub (p. 115): the revised circuit is announced but never drawn. It is played through t03_17's graded efficacy steps (mean_response, halve) and as the game lab lab_circuit_detective (which of N, s and K in E = N s K is the best lever).</sub> |
| 3.9 Annotated bibliography | 115-115 | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md) (reader) | reading card<br><sub>Back matter: one paragraph pointing to STDP review articles, with no model or equation to simulate; shown as a reader card in t03_17.</sub> |
| 3.10 / 3.10.1 Elementary probability distributions | 115-117 | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md): Ten coins (read) (S2 widget: binomial, Poisson, Gaussian) | lesson steps |

## Figures

Form: **simulated** = re-created by a live simulation (with the book curve overlaid and fitted when a reference CSV exists); **widget** = an interactive explorer; **drawing / card** = an original BioNet drawing or a reading card (book figures are cited, never copied).

| Fig | p. | What the book shows | Form | Lesson step(s) | Example | Book curve |
|---|---|---|---|---|---|---|
| 3.1 | 79 | A simplified chemical synapse: calcium entry makes vesicles fuse and release transmitter, which opens channels on the other side. | widget | [03.02 Inside a chemical synapse](../../tutorial/u03_idealized_synapses/t03_02_synaptic_biology/reader.md): Five steps across a gap (read) |  |  |
| 3.2 | 82 | The integrate-and-fire circuit with an added synaptic conductance that a spike from another neuron switches on briefly. | drawing / card | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): A conductance with a battery (read) |  |  |
| 3.3 | 84 | Shapes of synaptic conductance over time: the alpha function and other common waveforms for fast synapses. | simulated | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): Watch: the peak lands where predicted (check); Watch: the exponential shape (check)<br>[03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md): Watch: overlap adds (check) |  | planned |
| 3.4 | 87 | Temporal summation: a Poisson spike train, the conductance it builds up when responses overlap, and the resulting voltage. | simulated | [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md): Watch: summation of a random train (check) |  |  |
| 3.5 | 90 | Three ways to compute summed synaptic conductance compared: the direct sum, an inaccurate forward-Euler version and a trace method. | simulated | [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md): Watch: compare the three (check) |  | planned |
| 3.6 | 92 | A regular-spiking neuron receiving three alpha-function synapses plus an injected current. | drawing / card | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md): Synapses side by side (read)<br>[03.08 A cortical cell listening to three synapses](../../tutorial/u03_idealized_synapses/t03_08_rs_with_synapses/reader.md): The experiment (read) |  |  |
| 3.7 | 93 | Synaptic input changes the firing of a neuron driven by a slowly varying current: spike times shift where inputs arrive. | simulated | [03.08 A cortical cell listening to three synapses](../../tutorial/u03_idealized_synapses/t03_08_rs_with_synapses/reader.md): Watch: the sine-only cell (check); Watch: synapses shift spikes (check) |  |  |
| 3.8 | 100 | The classic STDP window: pre before post strengthens a synapse, post before pre weakens it, both fading with the time gap. | simulated | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md): Watch: the whole window (check) |  | planned |
| 3.9 | 104 | STDP at one synapse: pre and post spike trains with slightly different periods, and the weight changing as their order flips. | simulated | [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md): Watch: LTP at post spikes, LTD at pre spikes (check) |  | planned |
| 3.10 | 112 | Recorded responses of one neuron to repeated identical inputs vary a lot from trial to trial. | drawing / card | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md): Same spike, different response (read); Watch: one spike, a hundred different PSPs (check) |  |  |
| 3.11 | 113 | How many transmitter packets ten release sites deliver: binomial counts for several release probabilities, with Poisson and Gaussian approximations. | simulated (+W) | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md): Ten coins (read); Watch: ten thousand spikes (check) |  | planned |

## Equations

| Equations | Lesson (reader derives them; steps run them) |
|---|---|
| 3.1-3.7 | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md) |
| 3.8-3.10 | [03.04 Synaptic delay and the step function](../../tutorial/u03_idealized_synapses/t03_04_synaptic_delay/reader.md) |
| 3.11-3.12 | [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md) |
| 3.13-3.15 | [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md) |
| 3.16-3.17 | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md) |
| 3.18-3.24 | [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md) |
| 3.25 | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md) |
| 3.26-3.27 | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md) |
| 3.28-3.37 | [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md) |
| 3.38 | [03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md) |
| 3.39 | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md) |
| 3.40-3.45 | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md) |

## Book items and their status

One row per item of the book-gap audit (Appendix A of [book-gap.md](../plans/book-gap.md)), as recorded in [gaps.json](../../crates/bionet-audit-check/data/gaps.json) and verified by `bionet-audit-check`. **playable** = a graded interactive step (prediction, checkpoint, manipulation or challenge) runs the item; **partial** = part graded, part reading or widget; **widget** = only an interactive widget or minigame. Core = part of the book's main line (not an optional or appendix item).

| ID | Item | Pages | Core | Status | Evidence (graded steps) | Game |
|---|---|---|---|---|---|---|
| 3.1 | Convergent/divergent/recurrent connectivity; multigraph | p.75–76 | yes | playable | [03.01 Neural networks as directed graphs](../../tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md): Watch: one sender, three receivers (check); Try it: fifteen senders (try); Try it: thirty senders (try) |  |
| 3.2 | Dale's law; 80/20 E/I; balance | p.76–77 | yes | playable | [01.02 Synapses: excite or inhibit, never both](../../tutorial/u01_brain_as_computer/t01_02_synapse_dale/reader.md): Measure both (check)<br>[01.05 Columns, minicolumns and maps](../../tutorial/u01_brain_as_computer/t01_05_columns_maps/reader.md): With brakes (check)<br>Boss [Calm the Cortex](../../game/bosses/b1_calm_cortex/lesson.json): Predict: one cell, two jobs? (predict) | Boss *Calm the Cortex* |
| 3.3 | Strategic placement of inhibition near the soma (veto) | p.77–78 | no | playable | [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md): Watch: the veto of somatic inhibition (check)<br>Example [Somatic inhibition vetoes dendritic excitation](../../examples/book_ch03_dendritic_veto/example.json)<br>Boss [Build-a-Neuron](../../game/bosses/b6_build_neuron/lesson.json): Mission 3: find the hot spot (challenge)<br>[03.01 Neural networks as directed graphs](../../tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md): Inhibition in the right place (read) | Boss *Build-a-Neuron* |
| 3.4 | IF + conductance synapse with battery (3.4–3.6) | p.81–85 Fig 3.2 | yes | playable | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): Watch: current depends on voltage (check) |  |
| 3.5 | α-function conductance, τα = 0.5 ms, K = e·Gpeak/τα (3.1–3.3) | p.82–85 Fig 3.3a | yes | playable | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): Watch: the peak lands where predicted (check) |  |
| 3.6 | Exponential conductance waveform (3.7) | p.85 Fig 3.3c | yes | playable | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): Watch: the exponential shape (check) |  |
| 3.7 | Dual-exponential conductance | p.86 | yes | playable | [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md): Watch: rise and decay set separately (check)<br>Example [Exponential and dual-exponential conductances](../../examples/book_ch03_exp_waveform/example.json) |  |
| 3.8 | Synaptic delay via Heaviside shift (3.8–3.10) | p.86 | yes | playable | [03.04 Synaptic delay and the step function](../../tutorial/u03_idealized_synapses/t03_04_synaptic_delay/reader.md): Watch: the same bump, shifted (check); Challenge: beat the short delay (challenge) |  |
| 3.9 | Temporal summation of 2 APs 1 ms apart | p.84 Fig 3.3b,d | yes | playable | [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md): Watch: overlap adds (check)<br>Lab [Book chapter 3: conductance synapses](../../lessons/11_book_ch3_synapses/lesson.json): Watch: temporal summation (check) |  |
| 3.10 | Temporal summation of a Poisson train, direct method (3.11–3.12) | p.86–88 Fig 3.4 | yes | playable | [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md): Watch: summation of a random train (check); Watch: the book's input train (check) | Minigame *Add up the past* |
| 3.11 | Conductance traces: EE vs FE vs direct (3.13–3.15) | p.89–90 Fig 3.5 | yes | playable | [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md): Watch: compare the three (check); Watch: smaller steps help Euler (check) |  |
| 3.12 | Multiple converging synapses with own E_syn (3.16–3.17) | p.90–91 | yes | playable | [03.02 Inside a chemical synapse](../../tutorial/u03_idealized_synapses/t03_02_synaptic_biology/reader.md): Watch: three listeners (check)<br>[03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md): Watch: the silent veto (check) |  |
| 3.13 | Excitatory, inhibitory and shunting synapses; shunting inhibition | p.91–92 | yes | playable | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md): Watch: invisible alone (check); Watch: the silent veto (check)<br>Lab [Book chapter 3: conductance synapses](../../lessons/11_book_ch3_synapses/lesson.json): Watch: a synapse that moves nothing (check) | Boss *The Learning Synapse* |
| 3.14 | GABA_A (Cl, shunting) vs GABA_B (slow K) | p.92 | yes | playable | [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md): Watch: GABA_A and GABA_B (check)<br>Lab [Book chapter 3: conductance synapses](../../lessons/11_book_ch3_synapses/lesson.json): Move the battery (try) |  |
| 3.15 | RS + 3 α synapses + sine 25 Hz/30 pA + 115 pA DC, FE dt 1 | p.92–94 Figs 3.6–3.7 | yes | playable | [03.08 A cortical cell listening to three synapses](../../tutorial/u03_idealized_synapses/t03_08_rs_with_synapses/reader.md): Watch: the sine-only cell (check); Watch: synapses shift spikes (check) |  |
| 3.16 | Semi-implicit update of the synaptic term (3.18–3.23) | p.94–95 | yes | playable | [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md): Watch: forward Euler breaks (check); Watch: same answer when calm (check)<br>Lab [Book chapter 3: conductance synapses](../../lessons/11_book_ch3_synapses/lesson.json): Watch: forward Euler breaks, semi-implicit holds (check) | Minigame *A step that stays stable* |
| 3.17 | Spike-time linear interpolation (3.24) | p.95 | yes | playable | [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md): Watch: a spike time between steps (check) | Minigame *A missing factor* |
| 3.18 | Rate Hebb Δw ∝ r_pre·r_post (3.25) | p.98 | yes | playable | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md): Try it: switch LTD off (try)<br>Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: LTP, LTD and a runaway (check) |  |
| 3.19 | LTP by tetanus (Bliss-Lømo), LTD by low frequency | p.97–98 | yes | playable | [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md): Watch: a tetanus in the simulator (check); Watch: the weights themselves (check) |  |
| 3.20 | Short-term facilitation/depression | p.99, 108 | no | playable | [03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md): Watch: depression and facilitation (check); Challenge: make depression facilitate (challenge); Facilitation and depression (read)<br>Example [Short-term depression and facilitation](../../examples/book_ch03_short_term_plasticity/example.json) |  |
| 3.21 | Homeostatic plasticity | p.99, 109 | no | playable | [03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md): Watch: a simple brake (check)<br>Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: LTP, LTD and a runaway (check) |  |
| 3.22 | STDP pair window, multiplicative: τltp 14, τltd 34, A 103/51 % (3.26–3.27) | p.99–102 Fig 3.8 | yes | playable | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md): Watch: the whole window (check)<br>Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: the whole window (check) | Minigame *Do inhibitory synapses exist?* |
| 3.23 | STDP direct (3.28–3.29) vs trace (3.30–3.37), one α synapse, K0 = 2 | p.102–106 Fig 3.9 | yes | playable | [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md): Watch: LTP at post spikes, LTD at pre spikes (check); Watch: the same weights (check)<br>Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: one synapse, two methods (check) | Minigame *STDP, the direct way*<br>Minigame *STDP with traces* |
| 3.24 | Hard bounds K_min/K_max | p.102 | yes | playable | [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md): Challenge: set the ceiling (challenge) | Boss *The Learning Synapse* |
| 3.25 | Song et al.: 1000 excitatory STDP + 200 inhibitory at 10 Hz; balanced excitation | p.106–107 | yes | playable | [03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md): Watch: balanced excitation (check)<br>Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: Song's experiments (check)<br>Boss [The Learning Synapse](../../game/bosses/b3_learning_synapse/lesson.json): Mission 1: balance by hand (challenge) | Boss *The Learning Synapse* |
| 3.26 | Song latency reduction | p.107 | yes | **partial** | Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: Song's experiments (check) |  |
| 3.27 | Song correlation-based modification | p.107 | yes | playable | Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: Song's experiments (check)<br>Boss [The Learning Synapse](../../game/bosses/b3_learning_synapse/lesson.json): Mission 2: let LTD win a little (challenge) | Boss *The Learning Synapse* |
| 3.28 | Inverted / anti-Hebbian STDP | p.107–108 | yes | playable | Lab [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json): Check: the inverted window (check) |  |
| 3.29 | NMDA Mg block, AMPA + NMDA PSD | p.109–111 | no | playable | [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md): Watch: the AND gate in action (check); Try it: wash out the magnesium (try); Watch: one input, then many together (check); Two keys for one lock (read)<br>Example [NMDA magnesium block](../../examples/book_ch03_nmda_mg_block/example.json) |  |
| 3.30 | Back-propagating AP | p.110 | no | playable | [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md): Watch: the spike travels back (check); A message back up the dendrite (read)<br>Example [Back-propagating action potential](../../examples/book_ch03_bpap/example.json) | Boss *Build-a-Neuron* |
| 3.31 | Early vs late LTP | p.110–111 | no | playable | [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md): Watch: early LTP fades, late LTP stays (check); Early and late LTP (read)<br>Example [Early and late LTP](../../examples/book_ch03_early_late_ltp/example.json) |  |
| 3.32 | Quantal release, binomial N, p (Fig 3.11); binomial/Poisson/Gaussian (§3.10.1) | p.111–117 | yes | playable | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md): Watch: ten thousand spikes (check); Try it: a more reliable synapse (try)<br>Lab [Book chapters 2 and 3: noise you can control](../../lessons/17_book_noise/lesson.json): Check: one spike in ten fails (check) |  |
| 3.33 | Efficacy E = N·s·K (3.39) | p.114 | yes | playable | [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md): Watch: same efficacy, different synapses (check); Try it: halve the efficacy (try) |  |
| 3.34 | PSP variability with channel noise | p.111–112 Fig 3.10 | no | playable | [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md): Watch: one spike, a hundred different PSPs (check); Watch: ten thousand spikes (check)<br>Example [Quantal release: how many packets per spike](../../examples/book_ch03_quantal/example.json) |  |

## Not (yet) graded

The audit records these items as not fully graded. The reasons below are quoted from gaps.json.

- **3.26 Song latency reduction** (partial). latency reduction is graded only in lab 16; tutorial t03_14 plan step S7 (latency) was never authored and t03_14 does not link lab 16 Planned fix: author t03_14 S7 `latency` (or link lab 16 from t03_14 meta.labs).

## Book examples

Each example is a ready-to-run network in the Examples gallery. Its `book_checks` are numeric assertions against the book (spike times, peak voltages, rates, crossings, reference traces) that `bionet-book-check` evaluates on the Julia engine.

| Example | What it shows | Book items | Figures / tables | Checks |
|---|---|---|---|---|
| [Alpha conductance: one spike and two spikes](../../examples/book_ch03_alpha_waveform/) | An alpha-function synapse opens a smooth conductance pulse that peaks half a millisecond after a spike; two spikes 1 ms apart add up. | 3.4, 3.5, 3.9 | 3.2, 3.3 | 5 |
| [Hebbian and anti-Hebbian STDP side by side](../../examples/book_ch03_anti_hebbian/) | The same inputs, two rules: the book's STDP rewards inputs before the spike, the inverted window rewards inputs after it (p. 108). | 3.28 |  | 6 |
| [Back-propagating action potential](../../examples/book_ch03_bpap/) | A spike fired at the soma travels back into a dendrite that has sodium channels, but dies out in a passive one. | 3.30 |  | 9 |
| [Converging synapses with their own batteries](../../examples/book_ch03_converging_reversal/) | Excitatory and inhibitory conductances converge on one cell; it settles at the conductance-weighted mean of their batteries. | 3.12 |  | 6 |
| [Somatic inhibition vetoes dendritic excitation](../../examples/book_ch03_dendritic_veto/) | Weak inhibition at the soma vetoes a spike that strong distal excitation fires; the same inhibition on another dendrite does not. | 3.3 |  | 5 |
| [Early and late LTP](../../examples/book_ch03_early_late_ltp/) | A weak tetanus gives early LTP that fades; a strong one also triggers protein synthesis and leaves a lasting late LTP. | 3.31 |  | 9 |
| [Synaptic efficacy E = N s K](../../examples/book_ch03_efficacy/) | Four synapses with different numbers of sites, release probabilities and quantal sizes: the mean response is always N s K. | 3.33 |  | 4 |
| [Exponential and dual-exponential conductances](../../examples/book_ch03_exp_waveform/) | A decaying-exponential synapse jumps at once and fades; two spikes 1 ms apart sum; a dual exponential adds a separate rise time. | 3.6, 3.7, 3.9 | 3.3 | 5 |
| [GABA-A versus GABA-B inhibition](../../examples/book_ch03_gaba_a_b/) | Fast GABA-A inhibition near rest barely moves a resting cell; slow GABA-B inhibition hyperpolarises it for hundreds of ms. | 3.14 |  | 7 |
| [NMDA magnesium block](../../examples/book_ch03_nmda_mg_block/) | One glutamate spike barely opens NMDA channels at rest, but the same spike opens six times more in a depolarised twin. | 3.29 |  | 7 |
| [Quantal release: how many packets per spike](../../examples/book_ch03_quantal/) | Each spike releases a random number of transmitter packets: 10 sites with release probability 0.5 or 0.2, as in Fig. 3.11. | 3.32, 3.34 | 3.10, 3.11 | 5 |
| [Three synapses shift an RS neuron's spikes](../../examples/book_ch03_rs_three_synapses/) | An RS Izhikevich neuron on a 25 Hz sine current, with and without three 30 Hz Poisson alpha synapses (forward Euler, 1 ms). | 3.15 | 3.6, 3.7 | 6 |
| [Three refractory synapses shift an RS neuron's spikes](../../examples/book_ch03_rs_three_synapses_ref/) | An RS Izhikevich neuron on a 25 Hz sine current, with and without three 30 Hz Poisson inputs that have a 2 ms dead time. | 3.15, 2.19 | 3.6, 3.7 | 5 |
| [Forward Euler versus semi-implicit synapses](../../examples/book_ch03_semi_implicit_stability/) | A 2000 nS inhibitory conductance makes forward Euler fire nonsense spikes at 1 ms steps; the semi-implicit update stays put. | 3.16, 3.17 |  | 10 |
| [Short-term depression and facilitation](../../examples/book_ch03_short_term_plasticity/) | The same burst of five spikes fades at a depressing synapse and grows at a facilitating one, and both recover within a second. | 3.20 |  | 8 |
| [Shunting inhibition](../../examples/book_ch03_shunting/) | An inhibitory synapse with its battery at rest does nothing on its own, yet it cuts an excitatory PSP by more than a third. | 3.13 |  | 3 |
| [Song et al.: STDP balances a neuron](../../examples/book_ch03_song_balanced/) | A neuron with 1000 learning inputs settles just below threshold, whatever the input rate (book pp. 106-107). | 3.25, 3.24 |  | 6 |
| [Song et al.: correlated inputs win](../../examples/book_ch03_song_correlation/) | Inputs that fire together take over a neuron: STDP strengthens 100 correlated inputs out of 1000 (book p. 107). | 3.27 |  | 4 |
| [Song et al.: learning to fire early](../../examples/book_ch03_song_latency/) | Repeated input volleys teach a neuron to fire earlier: STDP favours the inputs that arrive first (book p. 107). | 3.26 |  | 4 |
| [STDP on one synapse: direct and trace methods](../../examples/book_ch03_stdp_single/) | One synapse learns from a 29 ms presynaptic train and a teacher: K rises at output spikes and falls at input spikes (Fig. 3.9). | 3.23, 3.24 | 3.9 | 17 |
| [The STDP window, one spike pair at a time](../../examples/book_ch03_stdp_window/) | One input spike and one output spike: the timing between them sets how much the synapse grows or shrinks (Fig. 3.8). | 3.22, 3.28 | 3.8 | 5 |
| [Synaptic delay shifts the conductance](../../examples/book_ch03_synaptic_delay/) | The same alpha synapse with delays of 0.01, 1 and 2 ms: the conductance pulse keeps its shape and moves later by the delay. | 3.8 | 3.3 | 5 |
| [Temporal summation of a spike train](../../examples/book_ch03_temporal_summation/) | A 30 Hz Poisson train drives alpha and exponential synapses; when spikes come close together their conductances pile up. | 3.10 | 3.4 | 3 |
| [Temporal summation of a refractory spike train](../../examples/book_ch03_temporal_summation_ref/) | A 30 Hz Poisson train with a 2 ms dead time drives alpha and exponential synapses; close spikes make their conductances pile up. | 3.10, 2.19 | 3.4 | 4 |
| [LTP by tetanus, LTD by slow stimulation](../../examples/book_ch03_tetanus_ltp_ltd/) | A short 100 Hz tetanus strengthens a synapse, minutes at 1 Hz weaken it, and a pure rate rule runs away (book pp. 97-98). | 3.18, 3.19, 1.5, 3.21 |  | 10 |
| [Three ways to compute one conductance](../../examples/book_ch03_trace_methods/) | The same 30 Hz train through an exponential synapse computed by the direct sum, by forward Euler and by exponential Euler at a 1 ms step. | 3.11 | 3.5 | 3 |

## Labs

| Lab | Steps | Graded steps |
|---|---|---|
| [Book chapter 3: conductance synapses](../../lessons/11_book_ch3_synapses/lesson.json) | 10 | 8 |
| [Book chapter 3: synapses that learn](../../lessons/16_book_ch3_plasticity/lesson.json) | 12 | 9 |
| [Book chapters 2 and 3: noise you can control](../../lessons/17_book_noise/lesson.json) | 9 | 6 |

## Tutorial lessons of this unit

| Lesson | Steps | Graded | Book reference |
|---|---|---|---|
| [03.01 Neural networks as directed graphs](../../tutorial/u03_idealized_synapses/t03_01_networks_graphs/reader.md) | 10 | 5 | 3.1 (75-78) |
| [03.02 Inside a chemical synapse](../../tutorial/u03_idealized_synapses/t03_02_synaptic_biology/reader.md) | 8 | 4 | 3.2 (78-81) |
| [03.03 The synaptic equivalent circuit and the α-function](../../tutorial/u03_idealized_synapses/t03_03_alpha_conductance/reader.md) | 10 | 7 | 3.3.1, 3.3.2 (81-86) |
| [03.04 Synaptic delay and the step function](../../tutorial/u03_idealized_synapses/t03_04_synaptic_delay/reader.md) | 5 | 3 | 3.3.3 (86) |
| [03.05 Temporal summation of spike trains](../../tutorial/u03_idealized_synapses/t03_05_temporal_summation/reader.md) | 11 | 7 | 3.3.4 (86-88) |
| [03.06 Conductance traces: memory without a list](../../tutorial/u03_idealized_synapses/t03_06_conductance_traces/reader.md) | 7 | 4 | 3.3.5 (89-90) |
| [03.07 Many synapses; excitation, inhibition, shunting](../../tutorial/u03_idealized_synapses/t03_07_shunting/reader.md) | 9 | 7 | 3.3.6, 3.3.7 (90-92) |
| [03.08 A cortical cell listening to three synapses](../../tutorial/u03_idealized_synapses/t03_08_rs_with_synapses/reader.md) | 8 | 5 | 3.3.8 (92-94) |
| [03.09 Keeping the simulation stable; spike-time interpolation](../../tutorial/u03_idealized_synapses/t03_09_stable_integration/reader.md) | 11 | 7 | 3.3.9 (94-95) |
| [03.10 Hebb's idea and the discovery of LTP](../../tutorial/u03_idealized_synapses/t03_10_hebb_ltp/reader.md) | 10 | 5 | 3.4, 3.4.1, 3.4.2 (95-99) |
| [03.11 Short-term, long-term and homeostatic plasticity](../../tutorial/u03_idealized_synapses/t03_11_plasticity_types/reader.md) | 10 | 7 | 3.4.3 (99) |
| [03.12 Spike-timing-dependent plasticity](../../tutorial/u03_idealized_synapses/t03_12_stdp_rule/reader.md) | 8 | 5 | 3.4.4 (99-102) |
| [03.13 Implementing STDP: direct and trace methods](../../tutorial/u03_idealized_synapses/t03_13_stdp_implementation/reader.md) | 7 | 4 | 3.4.5 (102-106) |
| [03.14 STDP across a thousand inputs](../../tutorial/u03_idealized_synapses/t03_14_stdp_many_inputs/reader.md) | 8 | 4 | 3.4.6, 3.4.7 (106-108) |
| [03.15 NMDA receptors: the coincidence detector](../../tutorial/u03_idealized_synapses/t03_15_nmda_plasticity/reader.md) | 15 | 10 | 3.5 (108-111) |
| [03.16 Unreliable synapses and quantal release](../../tutorial/u03_idealized_synapses/t03_16_quantal_release/reader.md) | 10 | 6 | 3.6, 3.6.1, 3.10.1 (111-117) |
| [03.17 Synaptic efficacy and where learning can happen](../../tutorial/u03_idealized_synapses/t03_17_efficacy_sites/reader.md) | 8 | 4 | 3.7, 3.8, 3.8.1, 3.9 (114-115) |

*Generated from tutorial/coverage.json, tutorial/figures.json, tutorial/tutorial.json, crates/bionet-audit-check/data/gaps.json, game/coverage_game.json and examples/*/example.json.*
