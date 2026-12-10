# Plan: BioNet Tutorial — an interactive course on "Brain Simulation" (Maida)

Status: curriculum and feature plan for the coordinator. Author: Opus curriculum designer, 2026-11-13. This file is the only output; nothing else was edited.
Companion plan: `docs/plans/book-gap.md` (capability gaps and lanes). Every capability reference below uses its lane ids (L-harness, L-host, L-stim, L-ch2, L-ch3syn, L-ch4, L-ch7, L-whitelist, L-cable, L-instruments, L-lessonfmt, L-plasticity, L-stoch, L-ch56, L-tutorial-ui, L-ch3plast, L-audit) and its decisions D1–D10 (accepted as CONTRACT amendments A1–A5).

---

## 0. Summary

**The book.** Anthony S. Maida, *Brain Simulation: Essential Modeling Techniques for Computational Neuroscience*, draft of May 3 2025 (copyright 2007–2015), Center for Advanced Computer Studies, University of Louisiana at Lafayette. File: `/mnt/e/DL/nnBook2015_main.pdf` (the brief's `/mnt/e/Data/...` path does not exist). 292 pages; PDF page = the page numbers of the table of contents, and every "p." below is that number.
- Preface (pp. 7–8) and 7 chapters: 1 The Brain as Computer (11–40), 2 Idealized Spiking Neurons (41–74), 3 Idealized Synapses (75–117), 4 Conductance Models of Spiking Neurons (119–143), 5 Modeling Dendritic and Axonal Cables (145–202), 6 Modeling an Isolated Biological Neuron (203–251), 7 Dynamical System Models of Neural Spiking (253–280); Bibliography (281–288), Index (289–292).
- 114 numbered figures (counted from captions: ch1 17, ch2 15, ch3 11, ch4 12, ch5 26, ch6 24, ch7 9; book-gap's "144" is an overcount), 10 tables (1.1, 2.1, 2.2, 4.1, 4.2, 5.1, 5.2, 6.1, 6.2, 6.3), 426 numbered equations, many pseudocode/Python/MATLAB listings.
- **The book has no exercises** (confirmed chapter by chapter). Its listings are reference implementations. The tutorial therefore *creates* the exercises: every key result becomes a predict → run → check step.

**How it was read.** Chapters 1–4 and 7 were read in full by the author of this plan from a page-tagged text extraction (`pdftotext -layout`, one marker per PDF page); key figure pages were inspected in the PDF. Chapters 5 and 6 (the long numerical chapters) were read in full by two delegated readers who returned section-by-section extractions with every equation, parameter, figure description and listing (and checked figure images); their numbers were cross-checked here (λ, superposition peaks, stability limits, d-λ rule, coupling conductance) and against book-gap Appendix B.

**The tutorial in numbers.**

| | Count |
|---|---|
| Units (= Preface + 7 chapters, book order and numbering) | 8 (U0–U7) |
| Lessons | 78 |
| Steps (all kinds) | 548 (201 narrative, 101 prediction, 29 manipulation, 14 challenge, 125 checkpoint, 78 reflection), plus 156 quiz questions |
| Lessons runnable now, checked on bionet-ref (`R0`) | 21 |
| Lessons runnable now in the app on the Julia engine with existing components (`R0j`; CI check after L-harness + L-lessonfmt) | 8 |
| Lessons that need lanes (`needs`) | 49 |
| Book sections mapped | 100% (every numbered section and subsection, appendices and bibliographies included; §8.2 lists the 9 parts covered by reading cards only, with reasons) |
| Figures mapped | 114/114 (63 re-created by simulation, 24 by an interactive widget, 27 as an original drawing or reading card because they are photos, anatomy or schematics) |
| Tables mapped | 10/10 |
| Key equations mapped | all numbered equation ranges (§8.3) |

**Capabilities.** Beyond what book-gap already plans for the content, the tutorial needs: lesson-format extensions (engine routing, timed protocols, projection parameters, more metrics, in-lesson sweeps, run variants, overlays, widgets, step `requires`) for L-lessonfmt; nine analysis instruments and four reading widgets for L-instruments / L-tutorial-ui; and the Tutorial UI itself (L-tutorial-ui). All are listed with owners in §9.

**Waves.** Wave T0 (now): 21 `R0` + 8 `R0j` lessons can be authored today (units 0–4, partly). Wave T1 after L-lessonfmt + wave-1 content lanes (L-stim, L-ch2, L-ch3syn, L-ch4, L-ch7). Wave T2 after L-instruments (phase plane, f-I, overlays) and L-whitelist/L-stoch. Wave T3 after L-cable/L-ch56 (units 5–6) and L-plasticity/L-ch3plast (plasticity half of unit 3). Authoring is split into 4 unit lanes with disjoint `tutorial/u<N>_*` ownership, a core lane (manifest, glossary, coverage, checker) and the app lane L-tutorial-ui (§11).

---

## 1. Ground rules for every curriculum author

### 1.1 Audience and voice
- The learner is a **newcomer**: curious, no neuroscience, school algebra, little calculus. The book assumes 3–4 semesters of calculus; the tutorial does not. Every equation is introduced by what it *says* in words first, then the symbols, then a number.
- Learner-facing text: warm, short sentences (lessons-lane lint: mean ≤ 12.5 words, none > 30), one idea per step, "you" voice, no jargon without a glossary link. The step texts in §3–§7 are the intended copy; authors may polish them but keep the meaning, the numbers and the length.
- Every lesson names **one misconception** (lesson model rule; `Misconception` block written for teachers, with honesty caveats) and has a **prediction before every observation**.
- When the book contains a slip (wrong number, caption or sign), the tutorial says so kindly in an "Erratum" note (§12.1 lists them). It never silently copies an error.

### 1.2 Copyright
- No book text is copied beyond **short quotes (≤ 25 words, at most 2 per lesson), always with the page**. All explanations, analogies and step texts are original.
- No book figure is reproduced as an image. Figures are *re-created by simulation* (figure-reproduction mode, §10.6), by an original drawing (SVG made for BioNet), or replaced by a reading card that describes what the figure shows and cites its page. Photos and third-party drawings in the book (Cajal, Brodmann, oscilloscope trace, Mason et al. recordings) are cited, never copied.
- Equations are facts; they are typeset in BioNet's notation with the book's equation number in parentheses so the learner can find them.
- Each reader page ends with "Read along: Maida, *Brain Simulation*, pp. X–Y" and the book's annotated bibliography entries are turned into "Further reading" lists (author, year, title only).

### 1.3 The lesson model used (and its extensions)
Base: `crates/bionet-lesson` schema 1 as merged (format.rs), plus the learn-lane fields (recap, quiz, layout, tasks, solution, demo; learn.md §5). Step kinds: `narrative`, `prediction` (numeric or choice answer, `observe` metrics, explanation), `manipulation` (instruction, `expect_params`, conditions), `challenge` (goal, conditions, hints, solution), `checkpoint` (conditions, `on_fail`), `reflection` (prompt, model answer). Metrics today: `mean_rate`, `spike_count`, `isi_cv`, `first_spike_time`, `v_max` over half-open windows. Learners can change only population parameters listed in `controls.changeable`; every run restarts from the base network plus `setup`.

Extensions the tutorial uses are specified once in §10.3 (owner L-lessonfmt, D9) and referenced in step scripts by these tags:

| Tag in scripts | Meaning (full spec §10.3) |
|---|---|
| `engine: julia` | lesson checked and run on the Julia engine (generated or native components) |
| `protocol` | timed parameter changes inside a run (`at_ms`), host-side (D5, L-host) |
| `proj` | projection parameters (`weight`, `delay_ms`, synapse params like `e_rev`, `tau_syn`) in `setup`/`controls` (NEEDS S2) |
| `runs` | the same step run more than once with different `dt_ms` or seeds, results compared |
| `sweep` | in-lesson parameter sweep producing a curve, graded with curve conditions |
| `overlay` | book-figure reference curve (CSV from L-harness `book/reference/out/`) drawn over the live plot |
| `instruments` | which instruments the step opens (raster, trace, phase plane, …; §9.2 list) |
| `widget` | a pure-UI explorer (no engine) attached to a step (§9.5) |
| `requires` | components or lanes a step needs; the app hides the step (with a "coming soon" note) when they are missing |
| new metrics | `v_min`, `v_mean`, `probe_at`, `t_of_max`, `isi_mean`, `spike_times`, `period`, `amplitude`, `cross_time`, `velocity`, `weight_*`, `trace_rmse`, `fixed_point`, `classify` (§10.3.4) |

### 1.4 Run tiers (marked on every lesson)
- **`R0` — runnable now.** Schema 1 + learn fields only; only builtins `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`; checked by `bionet-lesson::check` on bionet-ref; deterministic conditions exact, Poisson conditions as bands over seeds 1..20 (lessons.md §1 rule 6). Can be written and merged today.
- **`R0j` — runnable now in the app, on Julia.** Uses existing generated components (`bionet.hh`, `bionet.izhikevich`, `bionet.lif_curr`, `bionet.regular_input`, `bionet.single_spike`, `bionet.adaptive_lif`, …). The app already runs lessons on the Julia engine (learn D1), but CI checking needs L-harness (`bionet-book-check`) and L-lessonfmt `engine: julia`. Numbers given here come from independent re-implementations and **must be pinned on the Julia engine** by the executor.
- **`needs: <lanes>`** — the lesson (or a marked step) needs the listed lanes. Steps that need more than the lesson's tier carry `requires` so a lesson can ship early with those steps hidden.

### 1.5 Where numbers come from
- Closed-form values are derived in the step's `Check` line ("←" shows the derivation).
- Values marked **(sim)** were computed for this plan with a Python port of BNSS-1 (LIF exact-linear update, threshold at step end, refractory hold, exp_cond ring buffer; validated against lessons.md pinned values: one 1 nS EPSP peaks at −64.179 mV, a 250 pA cell fires first at 27.8 ms) or an RK4 port of `components/hh.bn` at dt 0.025 ms. Spike times use the frame convention t = (k+1)·dt.
- Values marked **(book-gap B)** are the verified reference numbers in book-gap Appendix B or its acceptance bands.
- Values marked **(pin)** need simulation on the target engine: the executor runs the step with the reference solution on seeds 1..20 (or the single deterministic seed), records min..max, and writes the band as [min − margin, max + margin] with margin = max(2% of value, one dt-quantum), then stores the measured values in the lane's pinned-values test (as `bionet-lessons-check::lessons_pinned_values` does).
- Tolerances: deterministic voltages ±0.05 mV unless stated, spike times ±0.3 ms (one to three dt quanta), rates ±2.5 Hz over ≥ 0.8 s windows.

### 1.6 Shared networks (referred to by name in the scripts)
All use dt 0.1 ms and seed 1 unless stated. LIF defaults (`bionet.lif`): tau_m 20 ms, c_m 250 pF, v_rest −65, v_reset −70, v_th −50 mV, t_ref 2 ms, i_e 0 (so R = 0.08 mV/pA = 80 MΩ, rheobase 187.5 pA).

| Name | Content | Tier |
|---|---|---|
| **N-LIF** | `cell_a`, `cell_b`: bionet.lif defaults, size 1; probes v of both | R0 |
| **N-SYN** | `sender` bionet.lif size N_s, i_e 250 pA (every sender fires once, at 27.8 ms, in a 60-ms run; next spike 62.0 ms); one or more `listener*` bionet.lif defaults size 1; projections bionet.exp_cond all-to-all, delay 1 ms, tau_syn 5 ms, e_rev and weight per projection; probes listener v | R0 |
| **N-POIS** | `drive` bionet.poisson (size and rate per lesson) | R0 |
| **N-HH** | `patch` bionet.hh (100 pF patch, so 1 µA/cm² = 100 pA), dt 0.025 ms; probes v, m, h, n | R0j |
| **N-IZH07** | `neuron` book.izhikevich2007 (L-ch2) + `electrode` (bionet.single_spike, t_spike 1e7) → `stim_step` (L-stim, book-gap §7.2) one-to-one | needs L-ch2, L-stim |
| **N-COND** | generated conductance-port neuron (`book.lif_cond` or `book.izh2007_cond`, L-ch3syn) with `alpha_cond`/`exp_cond_gen` synapses (book-gap §7.3) | needs L-ch3syn |
| **N-CABLE** | `axon` bionet.cable (L-cable, D3): segment table, θ, boundary types, injection sites; probes v (and m, h, n) per compartment | needs L-cable |
| **N-2D** | one population of size 1 of a 2-D component from L-ch7 (`book.linear_osc`, `book.vanderpol`, `book.fhn`, …); probes x1, x2 | needs L-ch7 |

### 1.7 Step-script notation
```
S<k> <kind> `<step_id>` — <title>
  Say:     learner-facing text (narrative text, prediction prompt, instruction, goal, or reflection prompt)
  Sim:     setup changes on top of the lesson network; run length; instruments shown
  Learner: what the learner may change (pop.param [min..max step])
  Watch:   what the learner looks at
  Answer:  prediction answer (numeric value ± tol unit, or choice index) — predictions only
  Check:   conditions (metric pop window → test) ← derivation
  Explain: text shown after the result
  Extras:  hints / solution / demo / requires
```
Window notation `[a,b)` is in ms of simulated time. `vmax(pop,[a,b))` etc. abbreviate metric queries.

---

## 2. Tutorial structure

### 2.1 Units (book order, book numbering)

| Unit | Book part | Pages | Lessons | Steps | Tier mix (R0 / R0j / needs) |
|---|---|---|---|---|---|
| U0 Welcome | Preface | 7–8 | 1 | 6 | 1/0/0 |
| U1 The Brain as Computer | Ch. 1 | 11–40 | 7 | 53 | 6/1/0 |
| U2 Idealized Spiking Neurons | Ch. 2 | 41–74 | 13 | 100 | 9/0/4 |
| U3 Idealized Synapses | Ch. 3 | 75–117 | 17 | 119 | 5/1/11 |
| U4 Conductance Models (Hodgkin-Huxley) | Ch. 4 | 119–143 | 8 | 59 | 0/6/2 |
| U5 Dendritic and Axonal Cables | Ch. 5 | 145–202 | 13 | 88 | 0/0/13 |
| U6 An Isolated Biological Neuron | Ch. 6 | 203–251 | 10 | 60 | 0/0/10 |
| U7 Dynamical Systems Models of Spiking | Ch. 7 | 253–280 | 9 | 63 | 0/0/9 |
| **Total** | | | **78** | **548** | **21/8/49** |

### 2.2 Lesson ids
`t<UU>_<LL>_<slug>`: UU = book chapter (00 for the Preface), LL = order inside the unit. The id is also the directory name: `tutorial/u<UU>_<unit-slug>/t<UU>_<LL>_<slug>/`. Lesson JSON `id` = `bionet.tutorial.t<UU>_<LL>_<slug>`.

### 2.3 Prerequisite graph (summary)
- Linear spine: U0 → U1 → U2 (t02_01…t02_07) → U3 (t03_01…t03_09) → U4 → U5 → U6. U7 needs U2 (t02_10) and U4 (t04_05); it can be taken right after U4 (the book itself puts it last; the course map offers "Skip ahead to Unit 7" after U4).
- Numerics thread: t02_08 (Euler) → t03_06 (traces) → t04_06 (HH numerics) → t05_05…t05_09 (PDE solvers) → t06_03 (compartments).
- Plasticity thread: t01_07 → t03_10…t03_14 (needs t03_05).
- Each lesson lists its direct prerequisites; the app greys out (but never locks) lessons whose prerequisites are not done ("We suggest finishing … first").

### 2.4 Lesson list

| Id | Title | Book § (pages) | Tier |
|---|---|---|---|
| t00_01_welcome | Welcome: how this course reads the book | Preface (7–8) | R0 |
| t01_01_computing_element | The neuron and its all-or-none spike | 1, 1.1 (11–14) | R0j |
| t01_02_synapse_dale | Synapses: excite or inhibit, never both | 1.1.1 (14–17) | R0 |
| t01_03_speed_limits | A slow computer: refractory ceiling and rate reading | 1.1.2 (17–18) | R0 |
| t01_04_cortex_map | A tour of the cortex: sheets, areas, layers | 1.2–1.2.4 (18–29) | R0 |
| t01_05_columns_maps | Columns, minicolumns and maps | 1.3–1.3.3 (29–37) | R0 |
| t01_06_population_code | Fast answers from slow neurons: population coding | 1.4 (37–39) | R0 |
| t01_07_learning_memory | Learning lives in synapses | 1.4 learning, 1.4.1, 1.5, 1.5.1 (39–40) | R0 |
| t02_01_charge_ohm | Charge, current, voltage and Ohm's law | 2.1, 2.2.1 (41–46) | R0 |
| t02_02_membrane_capacitor | The membrane is a capacitor | 2.2.1 capacitance (46–48) | R0 |
| t02_03_rc_discharge | Letting go: the RC discharge | 2.2.1 Kirchhoff (49–51) | needs L-ch2 |
| t02_04_rc_battery | Charging toward a battery | 2.2.2 (52–53) | R0 (1 step needs L-ch2) |
| t02_05_if_neuron | The integrate-and-fire neuron | 2.3, 2.3.1 (53–56) | R0 |
| t02_06_reset_refractory | Reset and the refractory period | 2.3.2, 2.3.3 (56) | R0 |
| t02_07_isi_fi | Interspike interval, rheobase and the f-I curve | 2.3.4 (57–59) | R0 |
| t02_08_euler_methods | Teaching a computer to integrate: two Euler methods | 2.3.5, 2.3.6 (59–64) | needs L-ch2, L-lessonfmt |
| t02_09_units_limits | Real units, and what the IF neuron cannot do | 2.3.7, 2.4 intro (64–65) | R0 |
| t02_10_izhikevich_model | Izhikevich's simple model: three cortical cells | 2.4.1 (65–67) | needs L-ch2, L-stim |
| t02_11_izh_program_stepsize | Running the chattering program; big steps | 2.4.2, 2.4.3 (67–70) | needs L-ch2, L-stim, L-lessonfmt |
| t02_12_poisson_trains | Irregular spikes from a Poisson process | 2.5 (70–73) | R0 (2 steps need L-stoch) |
| t02_13_linear_ode | The one equation behind it all | 2.6, 2.7.1 (73–74) | R0 |
| t03_01_networks_graphs | Neural networks as directed graphs | 3.1 (75–78) | R0 |
| t03_02_synaptic_biology | Inside a chemical synapse | 3.2 (78–81) | R0 |
| t03_03_alpha_conductance | The synaptic equivalent circuit and the α-function | 3.3.1, 3.3.2 (81–86) | needs L-ch3syn (2 steps R0) |
| t03_04_synaptic_delay | Synaptic delay and the step function | 3.3.3 (86) | R0 |
| t03_05_temporal_summation | Temporal summation of spike trains | 3.3.4 (86–88) | needs L-ch3syn |
| t03_06_conductance_traces | Conductance traces: memory without a list | 3.3.5 (89–90) | needs L-ch3syn, L-instruments |
| t03_07_shunting | Many synapses; excitation, inhibition, shunting | 3.3.6, 3.3.7 (90–92) | R0 |
| t03_08_rs_with_synapses | A cortical cell listening to three synapses | 3.3.8 (92–94) | needs L-ch3syn, L-stim |
| t03_09_stable_integration | Keeping the simulation stable; spike-time interpolation | 3.3.9 (94–95) | needs L-ch3syn |
| t03_10_hebb_ltp | Hebb's idea and the discovery of LTP | 3.4, 3.4.1, 3.4.2 (95–99) | needs L-plasticity, L-host, L-ch3plast |
| t03_11_plasticity_types | Short-term, long-term and homeostatic plasticity | 3.4.3 (99) | R0 |
| t03_12_stdp_rule | Spike-timing-dependent plasticity | 3.4.4 (99–102) | needs L-plasticity, L-ch3plast, L-lessonfmt (sweep) |
| t03_13_stdp_implementation | Implementing STDP: direct and trace methods | 3.4.5 (102–106) | needs L-plasticity, L-ch3plast |
| t03_14_stdp_many_inputs | STDP across a thousand inputs | 3.4.6, 3.4.7 (106–108) | R0j (2 steps need L-ch3plast, L-stoch) |
| t03_15_nmda_plasticity | NMDA receptors: the coincidence detector | 3.5 (108–111) | needs L-ch3syn (optional nmda_cond) |
| t03_16_quantal_release | Unreliable synapses and quantal release | 3.6, 3.6.1, 3.10.1 (111–117) | needs L-stoch, L-instruments |
| t03_17_efficacy_sites | Synaptic efficacy and where learning can happen | 3.7, 3.8, 3.8.1, 3.9 (114–115) | needs L-stoch |
| t04_01_patch_model | From circuits to a patch of membrane | 4.1, 4.2 (119–120) | R0j |
| t04_02_resting_nernst | Why there is a resting potential: the Nernst equation | 4.3.1, 4.3.2, 4.7.2 (120–124, 143) | R0j (1 step needs L-ch4) |
| t04_03_ap_story | The action potential, qualitatively | 4.3.3 (124–127) | R0j (1 step needs L-stim) |
| t04_04_hh_circuit | The Hodgkin-Huxley circuit and its gates | 4.3.4 (128–133) | R0j |
| t04_05_gating_curves | Steady states and time constants of the gates | 4.3.5 (part), 4.3.6 (133–137) | needs L-harness, L-tutorial-ui (widget) |
| t04_06_hh_numerics | Simulating HH step by step | 4.3.5, 4.4, 4.7.1 (133–143) | needs L-ch4, L-stim, L-instruments |
| t04_07_fi_type2 | Rheobase, repetitive firing and type II neurons | 4.5 (140–141) | R0j |
| t04_08_hh_review | Review: IF, Izhikevich and HH side by side | 4.6 (141), 2.4.3 (69) | R0j |
| t05_01_why_cables | Why a neuron is not a point | 5.1 (145–146) | needs L-cable |
| t05_02_cable_equation | Building the cable equation from slices | 5.2, 5.2.1, 5.2.2 (146–152) | needs L-cable |
| t05_03_length_constant | τ and λ: the two constants of a cable | 5.2.3, 5.2.4 (152–155) | needs L-cable |
| t05_04_superposition | Adding inputs: superposition on a passive cable | 5.2.5, 5.2.6 (155–158) | needs L-cable |
| t05_05_fe_heat | Forward Euler on a grid | 5.3, 5.3.1–5.3.3 (158–164) | needs L-cable |
| t05_06_stability | When simulations explode: conditional stability | 5.3.4 (165) | needs L-cable |
| t05_07_backward_euler | Backward Euler: stable at any step | 5.3.5 (166–168) | needs L-cable |
| t05_08_cn_boundaries | Crank-Nicolson and sealed ends | 5.3.5 CN, 5.3.6, 5.3.7 (168–172) | needs L-cable |
| t05_09_full_cable_solver | A solver for the full cable | 5.4, 5.4.1–5.4.3 (172–176) | needs L-cable |
| t05_10_constant_input | Two steady inputs on a real dendrite | 5.4.4 (176–178) | needs L-cable, L-instruments |
| t05_11_alpha_input | A brief input spreading along a cable | 5.4.5 (178–179) | needs L-cable, L-instruments |
| t05_12_ap_propagation | The action potential travels | 5.5, 5.5.1–5.5.5 (179–186) | needs L-cable, L-instruments |
| t05_13_tridiagonal | Under the hood: tridiagonal solvers | 5.6, 5.7, 5.8 (186–202) | needs L-tutorial-ui (widget), L-cable |
| t06_01_myelin | Myelin and the need for compartments | 6.1, 6.1.1, 6.2 (203–207) | needs L-cable |
| t06_02_compartment_length | How long should a compartment be? | 6.2.1 (207–208) | needs L-cable |
| t06_03_compartment_equation | The compartment equation | 6.3, 6.3.1, 6.3.2, 6.12.1, 6.13 (208–214, 238–240) | needs L-cable |
| t06_04_active_compartments | Active compartments | 6.4, 6.4.1, 6.14 (214–218, 240–242) | needs L-cable |
| t06_05_compartment_accuracy | One big compartment spoils the spike | 6.4.2 (219–220) | needs L-cable, L-instruments |
| t06_06_myelinated_axon | A myelinated axon | 6.5, 6.5.1, 6.5.2 (220–225) | needs L-cable, L-instruments |
| t06_07_branching | Branching cables and Hines numbering | 6.6, 6.6.1, 6.6.2 (225–231) | needs L-cable, L-tutorial-ui (widget) |
| t06_08_branched_example | A branched dendrite responds | 6.7, 6.15 (231–233, 243–244) | needs L-cable, L-instruments |
| t06_09_hines_algorithm | Hines's algorithm | 6.8, 6.9 (233–237) | needs L-tutorial-ui (widget) |
| t06_10_whole_neuron | Assembling a neuron | 6.10, 6.11, 6.16 (237, 243–251) | needs L-cable |
| t07_01_state_space | State, phase space and trajectories | 7.1 (253–255) | needs L-ch7, L-instruments |
| t07_02_linear_oscillator | A spring: the linear oscillator | 7.2.1 (255–258) | needs L-ch7, L-instruments |
| t07_03_van_der_pol | Van der Pol: an oscillator that keeps its size | 7.2.2 (258–260) | needs L-ch7, L-instruments |
| t07_04_fhn_excitability | FitzHugh-Nagumo: rest or fire | 7.2.2 excitability (260–262) | needs L-ch7, L-instruments |
| t07_05_other_systems | Predators, prey and chaos | 7.2.3 (262–263) | needs L-ch7, L-instruments |
| t07_06_linear_systems | Linear systems, eigenvalues and the trace-determinant map | 7.3, 7.3.1, 7.7 (263–270, 278–280) | needs L-harness, L-tutorial-ui (widget), L-ch7 |
| t07_07_nullclines_vdp | Nullclines, equilibria and the Jacobian | 7.4, 7.4.1 (270–273) | needs L-ch7, L-instruments |
| t07_08_fhn_hopf | Stability of FitzHugh-Nagumo and the Hopf bifurcation | 7.4.2 (273–277) | needs L-ch7, L-instruments, L-host |
| t07_09_izhikevich_hybrid | The Izhikevich model as a hybrid dynamical system | 7.5, 7.6 (277–278) | needs L-ch2, L-ch7, L-instruments |

---

## 3. Lesson scripts, Units 0–2

Each lesson: header (book anchor, objectives, misconception, prerequisites, tier, network), the step script (§1.7 notation), recap and quiz. Reader pages (`reader.md`) follow the same section order and are described in §10.4.

### Unit 0 — Welcome (Preface, pp. 7–8)

#### t00_01_welcome — Welcome: how this course reads the book
- **Book:** Preface pp. 7–8 (goals: bridge ANNs and computational neuroscience; pseudocode as reference implementations; redundancy on purpose).
- **Objectives:** (1) know the course map (8 units = book parts); (2) know the four panels (course map, reader, canvas, lesson card) and how to run, pause and probe; (3) know the promise: every result in the book is re-created and checked live.
- **Misconception:** "A brain simulation is a black box you just watch." → Correct view: every model here is a few equations you can read, change and test; the book's pseudocode is meant as a reference to check your own understanding (p. 8).
- **Prerequisites:** none. **Tier:** R0. **Network:** N-POIS (`drive`, 100 Poisson, rate 0.01/ms) → `cells` (100 bionet.lif, i_e 300 pA) FixedInDegree 10, exp_cond 0.5 nS (same idea as lessons/00_basics; the cells fire ≈ 40 Hz whatever the input does: alone at 300 pA they fire at 38.75 Hz (sim), excitation only speeds them up).

S1 narrative `hello` — What this course is
  Say: "Welcome! This course walks through the book *Brain Simulation* chapter by chapter. Each lesson pairs a short reading with a live experiment. You will predict, run, and check. No experience needed."
  Sim: none. Watch: course map with the 8 units and their page ranges.
S2 narrative `panels` — Four places to look
  Say: "On the left is the course map. The reader shows the book companion text. The canvas in the middle is your lab bench. The lesson card on the right tells you what to do next."
  Extras: tasks `pan`, `zoom_in{2.0}`; demo: highlight each panel (DemoAction Highlight/Say).
S3 manipulation `first_run` — Press Run
  Say: "Press Run and let 200 ms of brain time pass. Each dot that flashes is a neuron firing a spike."
  Sim: run 200 ms; instruments raster. Learner: none (tasks `run{200}`, `pause`).
  Check: mean_rate(cells,[100,200)) ≥ 30 ← each cell alone fires 38.75 Hz at 300 pA (sim); input only adds.
S4 manipulation `listen` — Listen to one neuron
  Say: "Zoom in and click one neuron. Its voltage appears in the plot below. Watch it climb, jump back, and climb again."
  Extras: tasks `probe{cells}`, `see_trace{cells,500}`. Check: vmax(cells,[0,200)) in [−51, −49.5] (the trace tops out at the threshold).
S5 prediction `predict_reading` — How the book is used
  Say: "The book has no exercises. What do you think we do instead?"
  Answer: choice — (a) skip the maths, (b) turn every key result into an experiment you predict and check ✓, (c) only read. 
  Explain: "Right: every figure that can be simulated is re-created here, and you check it against the book's own curve."
S6 reflection `goals` — Your goal
  Say: "Write one sentence: what would you like to understand about brains by the end?" Model answer: "For example: how a cell decides to fire, and how connections learn."
- **Recap:** the course follows the book's order; every lesson is read → predict → run → check; the bench shows spikes as flashes and voltage as traces.
- **Quiz:** (1) "Where do the book's page numbers appear?" [in the reader header ✓, nowhere, only in the glossary] — every reader page starts with its pages. (2) "What is a spike in the raster?" [one dot = one spike of one neuron ✓, a voltage level, a synapse] — a raster plots spike times.

---

### Unit 1 — The Brain as Computer (Chapter 1, pp. 11–40)
Unit goal: see the brain as a network of slow, noisy, all-or-none units that compute in parallel and learn in their synapses. Chapter 1 is descriptive; the unit keeps it short and makes four of its quantitative claims experimental (all-or-none spike, refractory ceiling, rate-code reading time, population coding; plus E/I balance and learning previews).

#### t01_01_computing_element — The neuron and its all-or-none spike
- **Book:** §1 intro, §1.1 (pp. 11–14); Figs 1.1 (oscilloscope AP), 1.2 (neuron types, Cajal), 1.4a (neuron cartoon), 1.4b (white matter).
- **Objectives:** name dendrites, soma, axon, trigger zone (axon hillock); describe the spike as a brief, stereotyped voltage pulse; state that information is carried by spike times and rates, not spike size.
- **Misconception:** "A bigger input makes a bigger spike." → In a given neuron the AP shape and height are nearly the same every time (pp. 12, 38; Adrian); input strength changes how often it fires. Caveat: amplitude does vary slightly in fast bursts.
- **Prerequisites:** t00_01. **Tier:** R0j. **Network:** N-HH (`patch`), i_e 700 pA, 100 ms. (sim, RK4 dt 0.025: 6 spikes in [0,100), first at 2.4 ms, peak 39.7 mV; 1000 pA: 7 spikes, peak 40.2 mV.)

S1 narrative `parts` — Three parts of a neuron
  Say: "A neuron has three parts. Dendrites collect input. The cell body (soma) adds it up. The axon sends the answer far away. The spot where the axon leaves the soma is the trigger zone."
  Sim: none; original drawing (SVG) of a pyramidal neuron with labels; reading card for Figs 1.2, 1.4 (Cajal drawings, cited p. 13, 17).
S2 narrative `numbers` — How many?
  Say: "Your brain has about 86 billion neurons. About 16 billion sit in the cerebral cortex. Each one talks to thousands of others."
  Extras: widget `W-scale` (powers of ten slider: neuron 10–20 µm, membrane 7 nm, axon up to 1 m; p. 37).
S3 prediction `predict_spike_size` — Stronger push, bigger spike?
  Say: "This patch of membrane gets a steady push of 700 pA. Then we try 1000 pA. Will each spike be taller?"
  Answer: choice — (a) much taller, (b) almost the same height, but more of them ✓, (c) no spikes at all.
  Sim: two pops `patch_700` (i_e 700) and `patch_1000` (i_e 1000); run 100 ms; instruments trace (both), raster.
  Observe: vmax(patch_700,[0,100)), vmax(patch_1000,[0,100)), spike_count of both.
  Explain: "Peaks differ by less than 1 mV (39.7 vs 40.2 mV) but the count goes from 6 to 7 in 100 ms, and the gap between spikes shrinks. The size stays; the timing carries the message."
S4 checkpoint `all_or_none` — The same spike, again and again
  Sim: as S3. Check: vmax(patch_700,[0,50)) in [37,42]; vmax(patch_700,[50,100)) in [37,42]; spike_count(patch_700,[0,100)) = 6 ± 1; spike_count(patch_1000,[0,100)) = 7 ± 1 ← (sim) RK4 port of hh.bn; (pin) on Julia.
  Explain: "Each spike rises to about +40 mV and falls back within a few ms. This is the all-or-none signal the book shows in Fig. 1.1."
S5 manipulation `below_threshold` — Too weak to fire
  Say: "Set the push to 200 pA. What happens now?"
  Learner: patch_700.i_e [0..1000 step 10]. Expect: 200 ± 1.
  Check: spike_count(patch_700,[0,100)) = 0; vmax(patch_700,[20,100)) in [−61,−59] ← (sim) steady −60.0 mV.
  Explain: "Below a threshold the membrane only bends a little. Above it, the full spike appears. There is no half-spike."
S6 narrative `trigger_zone` — Where the decision happens
  Say: "Inputs spread from the dendrites to the soma. If the voltage at the trigger zone crosses about −55 mV, a spike starts and runs down the axon. Copies go into every branch."
S7 reflection `why_rate` — Why does the message live in timing?
  Say: "If every spike looks the same, how can a neuron say 'a little' or 'a lot'?" Model answer: "By how often and exactly when it fires: more spikes per second for a stronger input, or earlier spikes."
- **Recap:** dendrites → soma → axon; the spike is a stereotyped ~1–2 ms pulse; strength is coded by rate or timing.
- **Quiz:** (1) "Which part sends the spike to other cells?" [dendrite, axon ✓, nucleus]. (2) "Raising the input from 700 to 1000 pA mostly changes…" [spike height, spike rate ✓, resting voltage].

#### t01_02_synapse_dale — Synapses: excite or inhibit, never both
- **Book:** §1.1.1 (pp. 14–17), Fig 1.3 (synapse), Fig 1.16 (network cartoon, p. 37); Dale's law; LTP/LTD and BCM quote (p. 16–17) previewed (full treatment t03_10).
- **Objectives:** describe chemical transmission (vesicles, cleft 20 nm, receptors); tell excitatory from inhibitory by what the synapse does to the voltage; state Dale's law and "synapses never change sign".
- **Misconception:** "A learning rule can turn an excitatory synapse into an inhibitory one, like a negative ANN weight." → Biological synapses keep their sign; Dale's law makes whole neurons excitatory or inhibitory (pp. 16, 77). Caveat: a few neurons co-release transmitters.
- **Prerequisites:** t01_01. **Tier:** R0. **Network:** N-SYN with `sender` size 10; `listener_e` gets exp_cond e_rev 0 mV, weight 1 nS per synapse (10 nS total); `listener_i` gets exp_cond e_rev −80 mV, 2 nS per synapse (20 nS); run 60 ms.

S1 narrative `cleft` — A gap, not a wire
  Say: "Neurons do not touch. A gap 20 nanometres wide separates them. A spike arriving at the end of the axon releases a chemical. It crosses the gap and opens channels in the next cell."
  Extras: original drawing of Fig 1.3 sequence (Ca²⁺ in → vesicles fuse → transmitter → receptors), cited p. 16.
S2 prediction `predict_sign` — Up or down?
  Say: "Ten senders fire at once onto two listeners. One synapse type pulls the voltage toward 0 mV, the other toward −80 mV. The listeners rest at −65 mV. What happens to each?"
  Answer: choice — (a) both go up, (b) the 0-mV one goes up, the −80-mV one goes down ✓, (c) both go down.
  Observe: vmax(listener_e,[28.75,60)); vmax(listener_i,[35,42)).
  Explain: "A synapse pulls the voltage toward its own battery. Above rest means excitatory; below rest means inhibitory."
S3 checkpoint `epsp_ipsp` — Measure both
  Check: vmax(listener_e,[0,28.75)) = −65.000 ± 0.01 (nothing before arrival at 28.8 ms); vmax(listener_e,[28.75,60)) = −57.339 ± 0.05 (sim); vmax(listener_i,[28.75,60)) < −65.0 (sim −65.120); vmax(listener_i,[35,42)) = −68.059 ± 0.05 (sim; trough −68.284).
  Explain: "An excitatory postsynaptic potential (EPSP) of 7.7 mV and an inhibitory one (IPSP) of about 3.3 mV. Ten synapses together still do not reach the −50 mV threshold."
S4 narrative `dale` — Dale's law
  Say: "A neuron sends the same chemical from all its endings. So all its synapses are excitatory, or all are inhibitory. That is why we can speak of excitatory and inhibitory neurons."
  Watch: canvas colouring: populations whose projections are excitatory are orange/sky, inhibitory ones vermilion (ui-polish D4 role colours).
S5 prediction `predict_learning_sign` — Can learning flip it?
  Say: "Learning makes synapses stronger or weaker. Can learning turn an excitatory synapse into an inhibitory one?"
  Answer: choice — (a) yes, weights can go negative, (b) no, the strength can shrink toward zero but keeps its sign ✓.
  Explain: "Right. The book stresses this (p. 16): many artificial networks allow sign flips, real synapses do not. In BioNet a conductance weight can never be negative."
S6 narrative `ltp_ltd_preview` — Strength can change
  Say: "Some synapses get stronger with use (long-term potentiation, LTP) or weaker (long-term depression, LTD). A famous idea, the BCM rule, uses a sliding threshold to keep this stable. We return to it in Unit 3."
  Extras: short quote ≤ 25 words from the Abbott and Nelson passage (p. 17) with citation.
S7 reflection `ann_vs_brain` — Compare
  Say: "Name one way a real synapse differs from a weight in an artificial network." Model answer: "It cannot change sign; it works by opening channels that pull the voltage toward a reversal potential, so its effect depends on the current voltage."
- **Recap:** chemical synapses cross a 20 nm cleft; the reversal potential sets the sign; Dale's law; strength can change, sign cannot.
- **Quiz:** (1) "A synapse whose reversal potential is −80 mV on a cell at −65 mV is…" [excitatory, inhibitory ✓, neither]. (2) "Dale's law says one neuron's outgoing synapses are…" [all the same sign ✓, random, half and half].

#### t01_03_speed_limits — A slow computer: refractory ceiling and rate reading
- **Book:** §1.1.2 (pp. 17–18), "the nature of neural computation" (p. 38): conduction 1–100 m/s, AP width 1–2 ms, refractory period caps rate near 500 Hz, sustainable 50–100 Hz, 300-ms decisions, rate vs temporal code, McCulloch–Pitts threshold unit.
- **Objectives:** explain why the refractory period sets a ceiling of 1/t_ref; measure that ceiling; explain why reading a rate from one neuron takes tens of ms.
- **Misconception:** "Give a neuron enough input and it fires as fast as you like." → The refractory period puts a hard ceiling at 1/t_ref (500 Hz for 2 ms); real cells sustain far less (p. 18).
- **Prerequisites:** t01_01. **Tier:** R0. **Network:** N-LIF with `cell_a` c_m 25 pF (so R = 0.8 mV/pA), i_e 5000 pA, t_ref 2; plus `single` (bionet.poisson size 1, 0.05/ms) and `crowd` (bionet.poisson size 100, 0.05/ms); run 1000 ms.

S1 narrative `slow_parts` — Slow parts
  Say: "A computer chip switches in a billionth of a second. A spike lasts about 1 ms. After a spike, a neuron cannot fire again for 1–2 ms. This rest time is the refractory period."
S2 prediction `predict_ceiling` — The speed limit
  Say: "Cell A gets an enormous input. After each spike it must rest 2 ms. What is the highest rate it could ever reach?"
  Answer: numeric 500 ± 50 Hz.
  Explain: "One spike per 2 ms at most is 1/0.002 s = 500 spikes per second."
S3 checkpoint `ceiling` — Close to, never above
  Sim: run 1000 ms; instruments raster, trace. Check: mean_rate(cell_a,[200,1000)) = 455.0 ± 3 (sim: ISI 2.2 ms = 2 ms rest + 2 integration steps); mean_rate(cell_a,[200,1000)) < 500.
  Explain: "455 Hz. The cell rests 2 ms and needs a tiny climb back to threshold. It gets close to 500 Hz but never passes it."
S4 challenge `move_ceiling` — Move the ceiling
  Say: "Make the cell fire between 180 and 200 Hz by changing only its refractory period."
  Learner: cell_a.t_ref [0.5..10 step 0.5]. Check: mean_rate(cell_a,[200,1000)) in [180,200].
  Extras: hints "Ceiling ≈ 1/t_ref." "Try t_ref = 5 ms." Solution t_ref 5 → 192.5 Hz (sim). 
  Explain: "A 5 ms rest allows at most 200 Hz; the cell reaches 192.5 Hz. Real cortical neurons usually stay at 50–100 Hz."
S5 prediction `predict_reading_time` — How long to read a rate?
  Say: "A neuron fires at random, 50 times per second on average. You may listen for only 20 ms. How many spikes do you expect to hear?"
  Answer: numeric 1 ± 0.5 spikes.
  Observe: spike_count(single,[0,20)), mean_rate(single,[0,20)), mean_rate(crowd,[0,20)).
  Explain: "About one spike: far too few to tell 40 Hz from 60 Hz. Listening to one cell, you need hundreds of ms."
S6 checkpoint `crowd_reads_fast` — A crowd answers quickly
  Check: mean_rate(crowd,[0,20)) in [36,64] (pin over seeds 1..20; expected 50 Hz, 100 expected spikes, sd ≈ 10%); mean_rate(single,[0,1000)) in [40,60] (pin).
  Explain: "Listening to 100 neurons for 20 ms gives about 100 spikes, enough for a good estimate. One neuron needs a whole second for the same accuracy. This is the book's argument for massive parallelism (p. 18)."
S7 narrative `threshold_unit` — The first neuron model
  Say: "In 1943 McCulloch and Pitts described a neuron as a threshold unit: add weighted inputs; if the sum passes a threshold, output 1. The rest of this course adds time, voltage and biology to that idea."
S8 reflection `100_steps` — The 100-step puzzle
  Say: "You recognise a face in about 300 ms. Neurons need about 10 ms per step. What does that say about how the brain computes?" Model answer: "There is time for only a few dozen sequential steps, so the brain must work massively in parallel and use populations or precise timing, not long serial programs."
- **Recap:** refractory period → ceiling 1/t_ref; one neuron's rate is slow to read; many neurons read fast; rate vs temporal codes.
- **Quiz:** (1) "t_ref = 2 ms gives a ceiling of…" [50, 500 ✓, 5000 Hz]. (2) "Why does the brain use many neurons for one quantity?" [to read rates quickly ✓, to save energy, because neurons are fast].

#### t01_04_cortex_map — A tour of the cortex: sheets, areas, layers
- **Book:** §1.2, 1.2.1, 1.2.2, 1.2.3, 1.2.4 (pp. 18–29); Figs 1.5 (lobes, Brodmann map), 1.6 (inflated/flattened cortex), 1.7 (layers; pyramidal neuron), 1.8 (hemispheres), 1.9 (two areas, laminar connections), 1.10 (visual areas); Table 1.1 (layer → projection target).
- **Objectives:** describe the cortex as two folded 2–3 mm sheets; name lobes vs functional areas; list the six layers and the input layer IV; describe a pyramidal neuron (apical/basal dendrites, spines, 5,000–10,000 excitatory inputs); describe feedforward (into IV) vs feedback (into I and VI) connections.
- **Misconception:** "The lobes are the brain's modules." → Lobes are anatomical landmarks; computation happens in many smaller areas joined into networks (p. 20).
- **Prerequisites:** t01_01. **Tier:** R0. **Network:** none for S1–S5 (reading + widgets); S6 uses N-POIS → LIF two-area toy: `v1` (50 bionet.lif, i_e 150) receives `lgn` (bionet.poisson 50, 0.02/ms, FixedInDegree 20, exp_cond 2 nS); `v2` (50 LIF, i_e 150) receives `v1` (FixedInDegree 20, 2 nS); run 1000 ms.

S1 narrative `sheets` — Two crumpled sheets
  Say: "The cerebral cortex is two sheets of grey matter, each about 2–3 mm thick. Together they cover about 2600 cm², like four sheets of paper. They are folded to fit in the skull."
  Extras: widget `W-fold` (an original drawing: a sheet folding into gyri and sulci; slider = folding); reading card Figs 1.5–1.6 (p. 21–22).
S2 narrative `areas` — Areas, not lobes
  Say: "Brodmann found 52 areas by looking at cells under a microscope. Later work found that different areas do different jobs. Area 17, the first visual area, is called V1."
S3 narrative `layers` — Six layers
  Say: "Neocortex has six layers, numbered from the surface (I) to the deep side (VI). Layer IV is the input layer. Pyramidal cells in other layers send outputs to different targets."
  Extras: interactive table from Table 1.1 (layer → target), original layered drawing; Fig 1.7 reading card (p. 22).
S4 narrative `pyramidal` — The pyramidal neuron
  Say: "Most cortical neurons (70–80%) are pyramidal cells. Each has one long apical dendrite and several basal ones, covered with spines. It receives 5,000–10,000 excitatory inputs. Its axon is the only way out of an area."
S5 prediction `predict_feedforward` — Where does input go?
  Say: "Area V2 receives a feedforward connection from V1. Which layer of V2 does it enter?"
  Answer: choice — (a) layer I, (b) layer IV ✓, (c) layer VI.
  Explain: "Feedforward connections enter layer IV. Feedback connections enter layers I and VI (Fig 1.9, p. 27)."
S6 checkpoint `two_areas` — Activity flows up the hierarchy
  Sim: run 1000 ms; instruments raster (lgn, v1, v2). Check: mean_rate(v1,[200,1000)) ≥ 2 and mean_rate(v2,[200,1000)) ≥ 0 and first_spike_time(v1,[0,1000)) < first_spike_time(v2,[0,1000)) — the last needs the L-lessonfmt ratio/compare condition; until then check first_spike_time(v2,[0,1000)) ≥ 5 (pin all values over seeds).
  Explain: "Spikes enter V1 first and reach V2 a few ms later. Real visual areas form a large network with many reciprocal paths (Fig 1.10)."
S7 narrative `networks` — Cortical networks
  Say: "Areas join into networks: a 'what' pathway that recognises objects and a 'where' pathway that guides action. They talk in both directions. How the brain binds colour, motion and form into one object is still an open question."
S8 reflection `binding` — The binding problem
  Say: "V4 handles colour and V5 handles motion. Why is it surprising that you see one red moving ball?" Model answer: "Because the features are computed in separate places; something must bind them into one object, and we do not fully know how."
- **Recap:** cortex = two folded sheets; areas with jobs; six layers, IV is input; pyramidal cells project; feedforward into IV, feedback into I/VI.
- **Quiz:** (1) "Which layer is the main input layer?" [I, IV ✓, VI]. (2) "The only neurons whose axons leave a cortical area are…" [pyramidal ✓, basket, chandelier].

#### t01_05_columns_maps — Columns, minicolumns and maps
- **Book:** §1.3, 1.3.1, 1.3.2, 1.3.3 (pp. 29–37); Figs 1.11 (orientation columns), 1.12 (minicolumn circuit), 1.13 (microcolumn), 1.14 (Cajal retina), 1.15 (center-surround receptive fields).
- **Objectives:** describe columns (≈1 mm²), hypercolumns and minicolumns (40–50 µm, 80–100 neurons); explain why inhibition (15–20% of neurons) is needed; describe topographic maps and center-surround receptive fields.
- **Misconception:** "More excitation always means more useful activity." → Without inhibition, recurrent excitation runs away and saturates (seizure, p. 33); inhibition keeps firing informative.
- **Prerequisites:** t01_04. **Tier:** R0. **Network:** lessons/04_balance network (content lane's `brunel_ei_balance`: external Poisson 400 at 0.02/ms; exc 400, inh 100 LIF; FixedInDegree 40 ext 1 nS, 40 E 0.5 nS, 10 I 4 nS tau 10 e_rev −80, delays 1.5 ms); run 1000 ms. Its bands are pinned in lessons.md §3.3.

S1 narrative `columns` — A vertical unit
  Say: "Push an electrode straight down through V1 and every cell prefers the same edge orientation. Move sideways and the preference turns slowly, about 10° every 50 µm. A full turn of 180° takes 0.5–1 mm."
  Extras: widget `W-orientation` (original pinwheel-free strip: slider = electrode position → preferred angle; p. 31).
S2 narrative `minicolumns` — Minicolumns
  Say: "Columns are built from minicolumns: thin cylinders 40–50 µm wide with 80–100 neurons that span layers II–VI. Mountcastle proposed they are the cortex's repeating unit."
  Extras: original drawing after Fig 1.12 (pyramidal, spiny stellate, basket, chandelier; p. 32) with hover labels.
S3 prediction `predict_no_brakes` — Remove inhibition
  Say: "This network has 400 excitatory and 100 inhibitory cells. We silence the inhibitory ones. The excitatory cells now fire…"
  Answer: choice — (a) a little more, (b) more than ten times faster ✓, (c) less.
  Sim: setup inh.v_th 20 (unreachable); observe mean_rate(exc,[200,1000)), isi_cv(exc,[200,1000)).
  Explain: "Firing explodes and becomes clock-like. Information is lost when every cell fires flat out (p. 33)."
S4 checkpoint `balanced` — With brakes
  Check (lessons.md §3.3 pinned bands): mean_rate(exc,[200,1000)) in [6,14]; mean_rate(inh,[200,1000)) in [6,14]; isi_cv(exc,[200,1000)) in [0.45,0.8].
S5 checkpoint `no_brakes` — Without brakes
  Sim: setup inh.v_th 20. Check: spike_count(inh,[0,1000)) = 0; mean_rate(exc,[200,1000)) ≥ 100; isi_cv(exc,[200,1000)) ≤ 0.15 (lessons.md §3.3).
S6 narrative `maps` — Maps of the world
  Say: "Neighbouring cells in the retina see neighbouring points. This order is kept in the thalamus and in V1: a topographic map. The centre of gaze gets more space, like a magnifying glass."
S7 narrative `center_surround` — Center and surround
  Say: "A retinal ganglion cell likes a spot of light with a dark ring around it (on-center), or the opposite (off-center)."
  Extras: widget `W-receptive-field` (pure UI: drag a light spot over a difference-of-Gaussians field, response bar; Fig 1.15). A simulated version needs L-whitelist `idx` (book-gap item 1.7, optional L-stoch) and is `requires: [L-stoch]`.
S8 reflection `why_columns` — Why repeat a unit?
  Say: "Ferrets whose eyes were rewired to auditory cortex learned to see with it (p. 30). What does this suggest about minicolumns?" Model answer: "They are general-purpose circuits that adapt to whatever input they get; the cortex can grow by adding more of the same unit."
- **Recap:** columns share response properties; minicolumns 80–100 neurons; inhibition prevents runaway excitation; maps keep neighbourhoods.
- **Quiz:** (1) "About what share of neocortical neurons are inhibitory?" [1–2%, 15–20% ✓, 50%]. (2) "An on-center cell fires most for…" [a bright spot with a dark ring ✓, uniform light, darkness].

#### t01_06_population_code — Fast answers from slow neurons: population coding
- **Book:** §1.4 (pp. 37–39): neuron size and number, 100 m/s myelinated conduction (10 cm/ms), 100-step constraint, population snapshot argument (100 neurons, 1-ms snapshot, 20% spiking ⇒ one spike per 5 ms), Adrian's frequency coding (Fig 1.17), rate vs temporal codes, Fig 1.16 (network cartoon).
- **Objectives:** compute a population rate from a 1-ms snapshot; see Adrian's monotonic, saturating rate–intensity curve in a model.
- **Misconception:** "To know a neuron's rate you must wait for many of its spikes." → A population doing the same job gives the rate within 1 ms (p. 38).
- **Prerequisites:** t01_03. **Tier:** R0. **Network:** `pop` bionet.poisson size 100 rate 0.2/ms (200 Hz, the book's example); five LIF cells `adrian_150`, `_250`, `_400`, `_1000`, `_5000` with i_e = 150, 250, 400, 1000, 5000 pA; run 1000 ms.

S1 prediction `predict_snapshot` — One millisecond
  Say: "100 neurons each fire about once every 5 ms. You take a 1-ms snapshot. How many spikes do you count?"
  Answer: numeric 20 ± 6 spikes.
  Observe: spike_count(pop,[500,501)), mean_rate(pop,[500,501)).
  Explain: "About 20 spikes: 20% of the cells. 20 spikes / (100 cells × 1 ms) is one spike per 5 ms per cell, read in a single millisecond."
S2 checkpoint `snapshot_rate` — Population rate
  Check: mean_rate(pop,[500,501)) in [80,330] (pin; expected 200 Hz, Poisson count 20 ± 4.5); mean_rate(pop,[0,1000)) in [190,210] (pin).
  Explain: "One millisecond already gives the right order of magnitude; ten snapshots average out the noise."
S3 narrative `adrian` — Adrian's discovery
  Say: "In the 1920s Adrian found that a sensory nerve fires faster when the stimulus is stronger. Spike size stayed the same. The rate rises, then levels off near a maximum."
S4 prediction `predict_curve` — Five strengths
  Say: "Five model cells get 150, 250, 400, 1000 and 5000 pA. 5000 is five times 1000. Will the 5000-pA cell fire five times faster than the 1000-pA cell?"
  Answer: choice — (a) yes, five times, (b) faster, but much less than five times ✓, (c) slower.
S5 checkpoint `adrian_curve` — A saturating curve
  Check: spike_count(adrian_150,[0,1000)) = 0; mean_rate(adrian_250,[200,1000)) = 28.75 ± 1.5; mean_rate(adrian_400,…) = 57.5 ± 1.5; mean_rate(adrian_1000,…) = 135.0 ± 2; mean_rate(adrian_5000,…) = 322.5 ± 3 ← (sim); closed form f = 1/(t_ref + τ ln((v∞ − v_reset)/(v∞ − v_th))).
  Watch: f-I instrument (L-instruments) when present; otherwise a bar row of the five rates (lesson HUD).
  Explain: "Zero below threshold, then a steep rise, then a slow bend toward the 500 Hz ceiling: the S-shape that ANN activation functions borrow (p. 38)."
S6 narrative `codes` — Rate, population, timing
  Say: "Rate codes alone are too slow for fast decisions. The brain also uses populations and precise spike timing. Networks of spiking 'pulsed' neurons try to capture this."
S7 reflection `sigmoid` — From spikes to sigmoids
  Say: "Why do artificial networks use an S-shaped activation function?" Model answer: "It summarises a neuron's average rate: zero below threshold, rising with input, saturating at a maximum, as Adrian measured."
- **Recap:** a 1-ms snapshot of 100 neurons estimates the rate; rate rises with input and saturates.
- **Quiz:** (1) "20 of 100 neurons spike in 1 ms. Each fires about once every…" [1 ms, 5 ms ✓, 20 ms]. (2) "At very high input, the rate…" [grows without limit, levels off ✓, falls to zero].

#### t01_07_learning_memory — Learning lives in synapses
- **Book:** §1.4 "learning and memory" (p. 39), §1.4.1 synaptic transmission (p. 39), "model neurons" (p. 40), §1.5 further reading, §1.5.1 historical landmarks (Hebb 1949; LTP in the 1970s; Anderson/Kohonen outer-product memories).
- **Objectives:** state Hebb's hypothesis; know LTP/LTD; see a timing-based learning rule change which input drives a cell; know what a "model neuron" is.
- **Misconception:** "A synapse gets stronger just because it is used a lot." → In Hebbian learning what matters is that the input helps fire the cell (correlation, causality), not use alone (lessons/05_stdp attacks the same idea).
- **Prerequisites:** t01_02. **Tier:** R0. **Network:** lessons/05_stdp network (teacher, early and late helpers, two students; exp_cond_stdp w0 0.3 nS, a_plus 0.05, a_minus 0.06, tau 20/20, w in [0,3]); run 3000 ms; bands pinned in lessons.md §3.4 (deterministic).

S1 narrative `hebb` — Hebb's idea
  Say: "In 1949 Donald Hebb guessed how brains learn. When cell A keeps helping to fire cell B, the link from A to B grows stronger. Memories would be stored in many such links."
  Extras: quote ≤ 25 words of Hebb via p. 96–97, cited.
S2 prediction `predict_who_learns` — Before or after?
  Say: "Student A hears a helper that fires 4 ms before the teacher makes it fire. Student B hears a helper that fires 8 ms after. Whose helper becomes strong enough to fire the student alone?"
  Answer: choice — (a) both, (b) only the early helper ✓, (c) only the late helper.
S3 checkpoint `learned` — Timing decided
  Check (lessons.md §3.4, exact): first_spike_time(student_a,[2500,2550)) = 2541.3 ± 0.3 (fires 1.6 ms before the teacher); first_spike_time(student_b,[2500,2550)) = 2545.9 ± 0.3 (after); spike_count(student_a,[2500,3000)) = 20; spike_count(student_b,[2500,3000)) = 10.
  Explain: "The early helper predicted the teacher, so its synapse grew to the maximum. Student A now fires on the helper's cue, before the teacher. That is learning by timing."
S4 manipulation `no_teacher` — Use without success
  Say: "Switch the teacher off (i_e = 0). The helpers keep firing 600 spikes. Will anything be learned?"
  Learner: teacher.i_e [0..300 step 2.5]. Expect 0.
  Check: spike_count(teacher,[0,3000)) = 0; spike_count(student_a,[0,3000)) = 0; spike_count(student_b,[0,3000)) = 0 (lessons.md).
  Explain: "Lots of use, no learning: the student never fired, so there was nothing to associate."
S5 narrative `ltp_history` — LTP in the lab
  Say: "In the 1970s scientists saw synapses in the hippocampus stay stronger for hours after strong stimulation. This long-term potentiation fits Hebb's idea. How much of real learning it explains is still studied."
S6 narrative `associative_memory` — Memories as outer products
  Say: "In 1972 Anderson and Kohonen built memories from Hebb's rule: store a pattern pair by adding the product of their activities to every weight. Recall a pattern, get its partner back."
  Extras: widget `W-outer-product` (pure UI: store two 8-bit pattern pairs, recall with a noisy cue; p. 40).
S7 narrative `model_neuron` — What is a model neuron?
  Say: "A model neuron is a mathematical description of a real one, simplified on purpose. The next chapters build three: integrate-and-fire, Izhikevich and Hodgkin-Huxley."
S8 reflection `use_vs_cause` — Use or cause?
  Say: "Explain why 'used a lot' is not enough for a synapse to grow under Hebb's rule." Model answer: "The postsynaptic cell must fire soon after the input; growth needs a correlation or causal link, not activity alone."
- **Recap:** Hebb: cells that help fire together wire together; LTP/LTD; timing matters; model neurons simplify on purpose.
- **Quiz:** (1) "Under a timing rule, an input that comes just after the output spike tends to…" [strengthen, weaken ✓, not change]. (2) "Anderson and Kohonen's memories store patterns in…" [neurons, weights (outer products) ✓, spikes].

---

### Unit 2 — Idealized Spiking Neurons (Chapter 2, pp. 41–74)
Unit goal: build the integrate-and-fire neuron from an RC circuit, compute its firing from first principles, learn to simulate it (two Euler methods), meet the Izhikevich model and Poisson spike trains. Most of this unit is `R0`: `bionet.lif` uses the exact exponential update, which *is* the book's exponential Euler (eq 2.42).

#### t02_01_charge_ohm — Charge, current, voltage and Ohm's law
- **Book:** §2.1 (pp. 41–42), §2.2 intro, §2.2.1 charge, current, voltage, resistance, conductance (pp. 42–46); Figs 2.1 (circuit symbols), 2.2 (series/parallel); eqs 2.1–2.6.
- **Objectives:** define charge, current (A = C/s), voltage, resistance, conductance; use V = IR and I = GV; add resistances in series and conductances in parallel; explain why conductance grows with membrane area.
- **Misconception:** "Adding more resistors always means more resistance." → In parallel, conductances add, so total resistance falls; a bigger membrane has more channels in parallel and a smaller resistance (p. 45–46).
- **Prerequisites:** t01_01. **Tier:** R0. **Network:** N-LIF with v_th 20 mV for both cells (no spikes; we only look at the steady voltage); run 300 ms.

S1 narrative `charge_current` — Charge and current
  Say: "Charge comes in tiny units, the charge of one proton. Current is how much charge flows past a point each second. One ampere is one coulomb per second. In neurons the charges are ions like sodium and potassium."
  Extras: widget `W-units` (unit ladder A → nA → pA; C; V → mV).
S2 narrative `ohm` — Ohm's law
  Say: "Push a current I through a resistor R and a voltage V = I·R appears across it. Conductance G = 1/R measures how easily current flows: I = G·V."
  Extras: widget `W-ohm` (equation explorer: sliders I, R → V; series/parallel builder with two resistors; Fig 2.2).
S3 prediction `predict_ohm` — Steady voltage
  Say: "Cell A has a membrane resistance of 80 MΩ (0.08 mV per pA) and rests at −65 mV. We inject a steady 100 pA. Where does the voltage settle?"
  Answer: numeric −57 ± 1 mV.
  Sim: setup cell_a.i_e 100. Observe: vmax(cell_a,[200,300)).
  Explain: "ΔV = I·R = 100 pA × 0.08 mV/pA = 8 mV, so −65 + 8 = −57 mV."
S4 checkpoint `ohm_check` — Check Ohm
  Check: vmax(cell_a,[200,300)) = −57.0 ± 0.05 ← V∞ = v_rest + I·R (lessons/01 pinned −57.0).
S5 prediction `predict_parallel` — Twice the membrane
  Say: "Cell B has twice the membrane area of A, so twice as many leak channels side by side. Same 100 pA. Will its voltage rise more or less than A's?"
  Answer: choice — (a) more, (b) less: half as much ✓, (c) the same.
  Explain: "Channels in parallel add their conductances. Twice the conductance is half the resistance: 4 mV instead of 8 mV."
S6 manipulation `double_area` — Build the bigger cell
  Say: "Give cell B twice the capacitance (500 pF; area doubles both capacitance and leak) and 100 pA."
  Learner: cell_b.c_m [100..1000 step 50], cell_b.i_e [0..500 step 10]. Expect c_m 500 ± 1, i_e 100 ± 0.5.
  Check: vmax(cell_b,[200,300)) = −61.0 ± 0.05 ← R = tau_m/c_m = 20/500 = 0.04 mV/pA.
S7 challenge `half_area` — A smaller cell
  Say: "Make cell B settle at −49 mV with 100 pA by changing only its size."
  Learner: cell_b.c_m [50..1000 step 5]. Check: vmax(cell_b,[200,300)) in [−49.1,−48.9].
  Extras: hints "You need ΔV = 16 mV, so R = 0.16 mV/pA." "R = tau_m / c_m." Solution c_m 125 (sim −49.000).
  Explain: "Half the area, half the conductance, twice the resistance."
S8 reflection `area_conductance` — Why conductance?
  Say: "Why do neuroscientists prefer conductance to resistance when they describe membranes?" Model answer: "Conductance grows in proportion to membrane area and channel number, because channels act in parallel; resistance falls as a reciprocal, which is harder to picture."
- **Recap:** I = Q/t; V = IR; G = 1/R; series resistances add, parallel conductances add; bigger cell → smaller R.
- **Quiz:** (1) "Two 10 nS conductances in parallel give…" [5 nS, 20 nS ✓, 100 nS]. (2) "100 pA through 80 MΩ gives…" [0.8 mV, 8 mV ✓, 80 mV].

#### t02_02_membrane_capacitor — The membrane is a capacitor
- **Book:** §2.2.1 capacitance, membrane as biocapacitor (pp. 46–48); Fig 2.3 (parallel plates; spherical cell as RC circuits); eqs 2.7–2.11; resting potential ≈ −65 mV (p. 48).
- **Objectives:** use Q = CV and I = C dV/dt; explain why the membrane (7 nm lipid between salty fluids) is a capacitor; predict the initial slope of the voltage under a current step.
- **Misconception:** "Current makes the voltage jump instantly." → Current changes the *rate* of voltage change (dV/dt = I/C); the capacitor must charge first.
- **Prerequisites:** t02_01. **Tier:** R0. **Network:** N-LIF, both cells tau_m 200 ms (the slowest leak available, so the start looks like a pure capacitor), v_th 20, i_e 250 pA; cell_b c_m 500; run 20 ms.

S1 narrative `plates` — Two plates and an insulator
  Say: "A capacitor is two conductors separated by a thin insulator. In a cell the salty fluids inside and outside are the plates. The membrane, only 7 nm thick, is the insulator."
  Extras: original drawing after Fig 2.3 (cited p. 47).
S2 narrative `q_cv` — Charge and voltage
  Say: "Move charge Q from one plate to the other and a voltage V = Q/C appears. If current I flows, the voltage changes at the rate dV/dt = I/C."
  Extras: widget `W-capacitor` (slider I and C → slope; area slider shows C grows with area).
S3 prediction `predict_slope` — How fast does it rise?
  Say: "We inject 250 pA into a 250 pF membrane. 1 pA/pF is 1 mV per ms. How far does the voltage rise in the first 2 ms?"
  Answer: numeric 2 ± 0.2 mV.
  Observe: vmax(cell_a,[0,2.05)).
  Explain: "dV/dt = I/C = 1 mV/ms, so about 2 mV in 2 ms. The leak has barely started to matter."
S4 checkpoint `slope_check` — Measured
  Check: vmax(cell_a,[0,2.05)) = −63.010 ± 0.02; vmax(cell_a,[0,10.05)) = −55.246 ± 0.02 ← (sim) exact v(t) = v∞ + (v0 − v∞)e^{−t/τ} with R = 0.8, v∞ = 135 mV; a perfect capacitor would give −63.0 and −55.0.
  Explain: "After 10 ms the leak has stolen a quarter of a millivolt: the start is capacitor-like, then the resistor joins in."
S5 manipulation `bigger_c` — Double the capacitance
  Say: "Give cell B 500 pF (twice the area) with the same current. Predict, then run."
  Learner: cell_b.c_m [100..1000 step 50]. Expect 500.
  Check: vmax(cell_b,[0,2.05)) = −64.005 ± 0.02 (sim).
  Explain: "Twice the capacitance, half the slope: 1 mV in 2 ms."
S6 narrative `rest` — A battery inside
  Say: "A real cell rests near −65 mV, not 0. Batteries made by ion concentration differences cause this. Chapter 4 explains them."
S7 reflection `why_slow` — Why are neurons slow?
  Say: "Use I = C dV/dt to explain why a tiny current cannot change a neuron's voltage instantly." Model answer: "A current only sets the speed of change; charging the membrane capacitance takes time, so voltage follows input with a delay."
- **Recap:** C = Q/V; dV/dt = I/C; membranes have ~1 µF/cm²; bigger area → bigger C → slower change.
- **Quiz:** (1) "250 pA into 250 pF changes V at…" [0.25, 1 ✓, 250 mV/ms]. (2) "Doubling C makes the initial slope…" [twice, half ✓, the same].

#### t02_03_rc_discharge — Letting go: the RC discharge
- **Book:** §2.2.1 Kirchhoff's laws, RC discharge (pp. 49–51); Fig 2.4 (RC circuit; decay from 10 mV, τ = 3.6 ms, cat motoneuron); eqs 2.12–2.16; τ = RC; 1/e ≈ 0.367 per time constant; 5τ rule.
- **Objectives:** apply the junction rule to get C dV/dt = −V/R; solve it as V0·e^{−t/τ}; read τ off a decay curve.
- **Misconception:** "A discharging capacitor loses the same amount of voltage every millisecond." → It loses the same *fraction* per unit time (exponential), 63% per τ.
- **Prerequisites:** t02_02. **Tier:** needs L-ch2 (`book.rc_circuit`, params V0, E, R, C, t_switch; book-gap L-ch2), L-lessonfmt (`engine: julia`, metric `probe_at`). **Network:** `rc` book.rc_circuit, R 1.2 MΩ, C 3 nF (τ = 3.6 ms), V0 10 mV, E 0, dt 0.01 ms; run 20 ms; overlay `fig2_4b`.

S1 narrative `kirchhoff` — Currents must balance
  Say: "Kirchhoff's junction rule: the currents meeting at a point add to zero. In an RC circuit, the capacitor's current must flow out through the resistor. That gives C·dV/dt = −V/R."
  Extras: widget `W-kirchhoff` (animated charge flow at the junction; Fig 2.4a drawn originally).
S2 prediction `predict_one_tau` — After one time constant
  Say: "The capacitor starts at 10 mV. Its time constant is τ = R·C = 3.6 ms. What is the voltage after 3.6 ms?"
  Answer: numeric 3.68 ± 0.2 mV.
  Explain: "V = V0·e^{−1} = 10 × 0.368 = 3.68 mV."
S3 checkpoint `decay` — The curve
  Sim: instruments trace + overlay fig2_4b. Check: probe_at(rc.v, 3.6) = 3.679 ± 0.01; probe_at(rc.v, 18.0) = 0.067 ± 0.005 ← V0 e^{−t/τ}; trace_rmse vs overlay < 0.01 mV.
  Explain: "Each 3.6 ms the voltage keeps 36.8% of what it had. After 5τ less than 1% is left."
S4 manipulation `double_r` — Twice the resistance
  Say: "Double R to 2.4 MΩ. Where is the voltage at 3.6 ms now?"
  Learner: rc.R [0.3..5 step 0.1] (MΩ). Expect 2.4.
  Check: probe_at(rc.v, 3.6) = 6.065 ± 0.01 ← τ = 7.2 ms, e^{−0.5}.
S5 challenge `match_tau` — Fit a cell
  Say: "A real neuron's voltage falls to 37% in 20 ms. Choose C (with R = 80 MΩ) to match it."
  Learner: rc.C [0.01..1 step 0.01] (nF), rc.R fixed 80. Check: probe_at(rc.v, 20) in [3.60, 3.76].
  Extras: solution C = 0.25 nF (= 250 pF). Hints "τ = R·C." 
  Explain: "That is exactly BioNet's standard LIF cell: 80 MΩ × 250 pF = 20 ms."
S6 narrative `negative_start` — Starting below zero
  Say: "Start at −10 mV and the curve flips: it rises toward 0. The circuit always relaxes to its resting value, here 0."
  Sim: setup V0 −10; run; instruments trace.
S7 narrative `erratum` — A small slip in the book
  Say: "The book lists C = 3×10⁻¹⁹ F for the cat motoneuron. It must be 3×10⁻⁹ F (3 nF); only that gives τ = 3.6 ms."
S8 reflection `fraction` — Fractions, not amounts
  Say: "Why does an exponential decay never quite reach zero?" Model answer: "Each time step removes a fixed fraction of what is left, so the remainder shrinks forever but never vanishes."
- **Recap:** junction rule → C dV/dt = −V/R; V = V0 e^{−t/τ}; τ = RC; 37% after τ, <1% after 5τ.
- **Quiz:** (1) "R = 1.2 MΩ, C = 3 nF: τ = …" [0.36 ms, 3.6 ms ✓, 36 ms]. (2) "After 2τ the voltage is…" [0 , e⁻² ≈ 13.5% ✓, 50%].

#### t02_04_rc_battery — Charging toward a battery
- **Book:** §2.2 voltage source (p. 52), §2.2.2 (pp. 52–53); Fig 2.5 (switch to battery; charging E(1−e^{−t/τ}), 63% after τ); eqs 2.17–2.21.
- **Objectives:** solve τ dV/dt = −V + E; explain that the battery shifts the resting value and τ sets the speed; handle any start value (V(0) = 0 and 2E).
- **Misconception:** "The resistor decides where the voltage ends up." → The battery (here the steady value v∞) decides where it ends; R·C decides only how fast (p. 53).
- **Prerequisites:** t02_03 (if available) or t02_02. **Tier:** R0 (S6 `requires: [book.rc_circuit]`). **Network:** N-LIF with cell_a tau_m 3.6 ms, c_m 250 pF (R = 0.0144 mV/pA), v_th 20, i_e 694.44 pA (so the "battery" v∞ = −65 + 10 = −55 mV); cell_b tau_m 20, v_th 20; run 20 ms.

S1 narrative `battery` — An ideal battery
  Say: "An ideal battery keeps a fixed voltage E whatever is connected. Put one in series with the resistor and the capacitor charges toward E."
S2 prediction `predict_63` — After one τ
  Say: "Cell A starts at −65 mV and charges toward −55 mV (a 10 mV 'battery'). τ = 3.6 ms. Where is it after 3.6 ms?"
  Answer: numeric −58.7 ± 0.3 mV.
  Explain: "It covers 1 − 1/e = 63% of the 10 mV gap: −65 + 6.32 = −58.68 mV."
S3 checkpoint `charge_curve` — The charging curve
  Sim: instruments trace + overlay `fig2_5b` (shifted by −65 mV). Check: vmax(cell_a,[0,3.65)) = −58.679 ± 0.02; vmax(cell_a,[0,18.05)) = −55.067 ± 0.02 (sim; 5τ = 99.3%).
S4 challenge `same_end_slower` — Same end, slower
  Say: "Make cell B end at the same −55 mV but slower, with τ = 20 ms. Choose its current."
  Learner: cell_b.i_e [0..300 step 0.5]. Check: vmax(cell_b,[0,20.05)) = −58.679 ± 0.05; vmax(cell_b,[0,3.65)) < −63.
  Extras: solution 125 pA (R = 0.08 → +10 mV). Hint "v∞ = v_rest + I·R."
  Explain: "Same destination, different speed: the battery (v∞) sets the end, τ sets the pace."
S5 narrative `shift_only` — The battery only shifts
  Say: "Compare with the discharge: same exponential shape, just centred on E instead of 0. A battery shifts the resting value; it does not change the curve."
S6 checkpoint `start_above` — Starting above the battery `requires: [book.rc_circuit]`
  Say: "Start the capacitor at 2E = 20 mV with a 10 mV battery. It falls toward 10 mV: V = E(1 + e^{−t/τ})."
  Sim: N with rc V0 20, E 10, R 1.2 MΩ, C 3 nF. Check: probe_at(rc.v,3.6) = 13.679 ± 0.01.
S7 reflection `two_roles` — Two jobs
  Say: "In one sentence each: what does the battery do, and what does τ do?" Model answer: "The battery sets the value the voltage settles at; τ = RC sets how fast it gets there."
- **Recap:** τ dV/dt = E − V; V = E + (V0 − E)e^{−t/τ}; 63% per τ; battery = end point, τ = speed.
- **Quiz:** (1) "From 0 toward E = 10 mV, after τ the voltage is…" [3.7, 6.3 ✓, 10 mV]. (2) "Doubling R (same C) changes…" [the end value, only the speed ✓, nothing].

#### t02_05_if_neuron — The integrate-and-fire neuron
- **Book:** §2.3 (pp. 53–55), §2.3.1 constant injection current (pp. 55–56); Fig 2.6 (IF circuit with pulse generator and switch); eqs 2.22–2.26; saturation voltage E_rest + R·I; never fires if V_th is above it; sign convention of injected current (footnote 9).
- **Objectives:** extend the RC circuit with an injected current and a threshold switch; write C dV/dt = −(V − E_rest)/R + I; predict whether a current makes the cell fire (V∞ vs V_th).
- **Misconception:** "Any steady input eventually makes a neuron fire." → If E_rest + R·I stays below threshold, the IF neuron never fires, however long you wait (p. 56).
- **Prerequisites:** t02_04. **Tier:** R0. **Network:** N-LIF (defaults); run 1000 ms.

S1 narrative `if_circuit` — Add a threshold
  Say: "Take the RC circuit, add a current source and a switch. When the voltage reaches the threshold, the switch closes for an instant: the cell 'fires' and the voltage snaps back. That is the integrate-and-fire neuron."
  Extras: original animated drawing of Fig 2.6 (switch closes at threshold).
S2 narrative `if_equation` — The equation
  Say: "Below threshold the cell is an RC circuit with an input: C·dV/dt = −(V − E_rest)/R + I. Its voltage aims at V∞ = E_rest + R·I."
  Extras: equation card with `explain` binding (C ↔ cell_a.c_m, R ↔ tau_m/c_m, I ↔ cell_a.i_e).
S3 prediction `predict_fire_150` — Will it fire?
  Say: "Threshold is −50 mV. Cell A rests at −65 mV with R = 0.08 mV/pA. We inject 150 pA. Will it ever fire?"
  Answer: choice — (a) yes, eventually, (b) never ✓.
  Sim: setup cell_a.i_e 150. Observe: spike_count(cell_a,[0,1000)), vmax(cell_a,[500,1000)).
  Explain: "V∞ = −65 + 150 × 0.08 = −53 mV, below −50 mV. The voltage stops climbing before it reaches threshold."
S4 checkpoint `saturation` — The saturation voltage
  Check: spike_count(cell_a,[0,1000)) = 0; vmax(cell_a,[500,1000)) = −53.0 ± 0.05.
S5 prediction `predict_rheobase` — The smallest current that fires
  Say: "What is the smallest steady current that will make the cell fire?"
  Answer: numeric 187.5 ± 10 pA.
  Explain: "Firing needs V∞ ≥ V_th: I ≥ (V_th − E_rest)/R = 15/0.08 = 187.5 pA. This is the rheobase (book eq 2.30)."
S6 manipulation `around_rheobase` — Just below and just above
  Say: "Set cell A to 175 pA and cell B to 200 pA."
  Learner: cell_a.i_e, cell_b.i_e [0..500 step 5]. Expect 175, 200.
  Check: spike_count(cell_a,[0,1000)) = 0; vmax(cell_a,[500,1000)) = −51.0 ± 0.05; first_spike_time(cell_b,[0,1000)) = 55.45 ± 1.0 (lessons/01 pinned).
  Explain: "25 pA decides everything. Near rheobase the last millivolt is slow, so the first spike comes late: τ·ln(16/1) = 55 ms."
S7 narrative `sign_convention` — A sign trap
  Say: "Physiologists call inward current negative, though it makes the voltage rise. The book follows that and writes −I in Kirchhoff's sum. In BioNet, positive i_e always pushes the voltage up."
S8 reflection `integrator` — Why 'integrate'?
  Say: "What does the cell 'integrate', and what does the leak do to it?" Model answer: "It adds up input current over time as charge on the membrane; the leak lets charge drain away, so only recent input counts."
- **Recap:** IF = RC + current + threshold switch; V∞ = E_rest + R·I; fires only if V∞ ≥ V_th; rheobase = (V_th − E_rest)/R.
- **Quiz:** (1) "V_th − E_rest = 15 mV, R = 0.1 mV/pA: rheobase = …" [15, 150 ✓, 1500 pA]. (2) "Below rheobase the cell…" [fires slowly, never fires ✓, fires once].

#### t02_06_reset_refractory — Reset and the refractory period
- **Book:** §2.3.2 repeated spiking (eq 2.27, last firing time t_f), §2.3.3 refractory period (p. 56): the standard implementation (membrane resistance set to zero, i.e. V clamped at reset) vs disabling the threshold; biophysical argument; footnote 7.
- **Objectives:** explain reset-and-restart (V measured from t_f); see the clamp during t_ref; measure how t_ref changes the rate; compare the two refractory implementations.
- **Misconception:** "During the refractory period the neuron ignores input because it is 'off'." → In the standard model the voltage is clamped at reset; in a real cell input still charges the membrane but sodium channels cannot reopen (p. 56). Both are modelling choices.
- **Prerequisites:** t02_05. **Tier:** R0. **Network:** N-LIF, cell_a i_e 1000 pA; run 1000 ms.

S1 narrative `reset` — Fire, reset, repeat
  Say: "After a spike the voltage jumps back and the climb starts again. The book writes this by measuring time from the last spike, t_f. With a steady input the cell fires like a clock."
S2 checkpoint `clamp` — Watch the clamp
  Sim: instruments trace (zoom 0–10 ms). Check: first_spike_time(cell_a,[0,1000)) = 4.2 ± 0.15; vmax(cell_a,[4.25,6.15)) = −70.0 ± 0.01 (sim: held at v_reset for 2 ms despite 1000 pA).
  Explain: "For 2 ms the voltage sits flat at −70 mV, even with a huge input. BioNet uses the book's 'standard approach': during t_ref the membrane is clamped."
S3 prediction `predict_tref0` — No rest at all
  Say: "At 1000 pA the cell fires 135 times per second with t_ref = 2 ms. If t_ref were 0, how fast?"
  Answer: numeric 185 ± 15 Hz.
  Explain: "Each interval loses its 2 ms rest: 7.4 ms becomes 5.4 ms, so 135 Hz becomes 185 Hz."
S4 manipulation `tref_sweep` — Three refractory periods
  Say: "Try t_ref = 0, then 5 ms. Run each and note the rate."
  Learner: cell_a.t_ref [0..10 step 0.5]. Expect 5 (final).
  Check: mean_rate(cell_a,[200,1000)) = 96.25 ± 2 (sim, t_ref 5).
  Explain: "0 ms: 185 Hz; 2 ms: 135 Hz; 5 ms: 96 Hz. Each spike interval is the climb time plus t_ref."
S5 narrative `two_ways` — Two ways to be refractory
  Say: "The book describes two methods. Clamp the voltage (simple, standard), or keep integrating but block the threshold (closer to biology: an experimenter can still push the voltage up). They give different voltage traces but similar rates."
  Extras: widget `W-refractory` (pure UI: plots both methods' V(t) for the same input, closed form).
S6 reflection `which_method` — Which would you pick?
  Say: "When would the 'block the threshold' method matter more than the clamp?" Model answer: "When input during the refractory period carries information, for example strong synaptic input right after a spike: with the threshold blocked, that charge is kept and the next spike comes sooner."
- **Recap:** reset → clock-like firing; t_ref adds to every interval; BioNet clamps V during t_ref (standard approach).
- **Quiz:** (1) "Climb takes 5.4 ms, t_ref = 2 ms: rate = …" [185, 135 ✓, 500 Hz]. (2) "During t_ref, BioNet's LIF voltage…" [keeps integrating, is held at v_reset ✓, jumps to threshold].

#### t02_07_isi_fi — Interspike interval, rheobase and the f-I curve
- **Book:** §2.3.4 (pp. 57–59); eqs 2.28–2.33 (ISI T = τ ln(RI/(RI − V_th)), rheobase I_th = V_th/R, f(I) with t_ref, worked example V_th = 1 − 1/e ⇒ T = τ); Fig 2.7 (f-I with and without t_ref, normalized and "realistic" parameters); Fig 2.8 (V(t) with ISI = τ and 2τ); irregular firing remark (p. 57–58).
- **Objectives:** derive the ISI formula; compute f(I) with and without t_ref; reproduce Fig 2.8's "ISI = τ" and "ISI = 2τ" by choosing the threshold; see linear-like vs saturating f-I growth.
- **Misconception:** "Rate is proportional to input current." → Rate is zero below rheobase, rises steeply just above it, and (with a refractory period) saturates; without t_ref it keeps growing roughly linearly at high current (Fig 2.7).
- **Prerequisites:** t02_06. **Tier:** R0. **Network:** N-LIF with v_reset = v_rest = −65 mV (the book resets to rest), t_ref 0, i_e 250 pA (so R·I = 20 mV, playing the role of the book's 1 V); run 1000 ms. Additional pops for S6: `f300`, `f1000`, `f5000` (t_ref 0) and `g300`, `g1000`, `g5000` (t_ref 2), defaults otherwise.

S1 narrative `derive` — Solve for the interval
  Say: "Starting from rest, V(t) = R·I·(1 − e^{−t/τ}) above rest. A spike happens when this equals the threshold V_th (measured from rest). Solve for t and you get the interval T = τ·ln(R·I/(R·I − V_th))."
  Extras: equation card eq 2.29 with explain sliders (τ, R·I, V_th).
S2 prediction `predict_tau` — The book's trick
  Say: "The book picks V_th = (1 − 1/e) of R·I. Here R·I = 20 mV, so the threshold is 12.64 mV above rest. What is the interval?"
  Answer: numeric 20 ± 1 ms.
  Explain: "T = τ·ln(1/(1/e)) = τ·ln e = τ = 20 ms (book eq 2.33)."
S3 manipulation `isi_tau` — Make ISI = τ
  Say: "Set cell A's threshold to −52.36 mV (12.64 mV above rest) and run."
  Learner: cell_a.v_th [−60..−40 step 0.01]. Expect −52.36 ± 0.02.
  Check: first_spike_time(cell_a,[0,1000)) = 20.1 ± 0.3; mean_rate(cell_a,[200,1000)) in [48,51] (sim: ISI 20.1 ms = τ plus one step of detection).
  Watch: overlay `fig2_8a` scaled (book: τ = 1 s, 1 V; here τ = 20 ms, 20 mV).
S4 challenge `isi_2tau` — Make ISI = 2τ
  Say: "Choose the threshold so the cell fires every 40 ms (twice τ)."
  Learner: cell_a.v_th [−60..−40 step 0.01]. Check: mean_rate(cell_a,[200,1000)) in [24,26].
  Extras: hints "Need e^{−T/τ} = e^{−2}." "V_th = R·I·(1 − 1/e²) = 17.29 mV above rest." Solution v_th −47.71 (sim: ISI 40.0 ms, 25 Hz).
  Explain: "Book Fig 2.8b: threshold 1 − 1/e² gives T = 2τ."
S5 manipulation `add_tref` — Add a refractory period
  Say: "Keep ISI = τ and set t_ref = 2 ms."
  Learner: cell_a.t_ref [0..5 step 0.5]. Expect 2 (with v_th −52.36 in setup).
  Check: mean_rate(cell_a,[200,1000)) in [44,46.3] (sim 45.0 Hz; T = t_ref + τ = 22.1 ms).
S6 checkpoint `fi_two_curves` — Two f-I curves
  Sim: pops f*/g* run 1000 ms; instruments f-I panel (L-instruments) with both series, else bar HUD.
  Check: mean_rate(f300,[200,1000)) = 42.5 ± 1.5; f1000 = 185.0 ± 2; f5000 = 908.75 ± 5; g300 = 38.75 ± 1.5; g1000 = 135.0 ± 2; g5000 = 322.5 ± 3 (all sim; v_reset −70).
  Explain: "Without t_ref the rate keeps climbing (almost linearly at high current). With t_ref it bends and can never pass 500 Hz. Both curves start at the rheobase, 187.5 pA."
S7 narrative `fig27_note` — Reading Fig 2.7
  Say: "The book's Fig 2.7 shows the same two shapes. Erratum: its caption gives t_ref = 0.2 s for the 'realistic' curve; the plotted rates (hundreds of Hz) need about 0.2 ms."
S8 narrative `irregular` — Real neurons are not clocks
  Say: "With constant input the IF cell is a perfect clock. Real neurons in the brain fire irregularly. The book suggests the irregularity comes from the inputs, not from noise inside the cell. Section 2.5 makes irregular inputs."
S9 reflection `invert` — Reading a rate backwards
  Say: "A downstream cell sees 40 spikes per second. What must it 'know' to tell the input current?" Model answer: "The f-I curve: it maps the rate back to a current; the mapping is steep near rheobase and flat near saturation, so precision varies."
- **Recap:** T = τ ln(RI/(RI − V_th)); I_th = V_th/R; f = 1/(t_ref + T); with t_ref the f-I curve saturates at 1/t_ref.
- **Quiz:** (1) "V_th = (1 − 1/e)·R·I gives T = …" [1/τ, τ ✓, eτ]. (2) "With t_ref = 2 ms the f-I curve approaches…" [infinity, 500 Hz ✓, 50 Hz].

#### t02_08_euler_methods — Teaching a computer to integrate: two Euler methods
- **Book:** §2.3.5 (pp. 59–63): forward Euler (eqs 2.34–2.36, Fig 2.9), exponential Euler (eqs 2.37–2.44, Fig 2.10 Python program, Δt = 0.02 s, 5 s); §2.3.6 numerical accuracy (eqs 2.45, Fig 2.11: errors; V_th = 0.9; exact spike 2.30 s, FE 2.26 s, EE 2.30 s; EE error ~1e-14, footnote 10 underflow).
- **Objectives:** state the forward-Euler step V(t+Δt) = V + Δt·V̇; state the exponential-Euler step V̂ = V∞ + (V − V∞)e^{−Δt/τ}; explain why EE is exact for this equation and FE is not; measure FE's early spike.
- **Misconception:** "A computer simulation is exact." → Numerical methods approximate; forward Euler's error makes the spike come 2 steps early here (p. 64). Exponential Euler is exact only because the input is constant within a step.
- **Prerequisites:** t02_07. **Tier:** needs L-ch2 (`book.lif_norm_euler`, `book.lif_norm_exact`, `book.lif_analytic`), L-lessonfmt (`engine: julia`, `runs`, `spike_times`), L-instruments (difference trace; optional). **Network:** three pops of size 1, τ = 1 s (1000 ms), R = 1, V_th 0.9, E_rest 0, I 1 (book units), dt 20 ms: `fe` (lif_norm_euler), `ee` (lif_norm_exact), `exact` (lif_analytic); run 20 s.

S1 narrative `why_numeric` — When there is no formula
  Say: "With a steady input we solved the IF equation by hand. With a changing input we usually cannot. So we let the computer take small steps in time."
S2 narrative `forward_euler` — Follow the slope
  Say: "Forward Euler: from where you are, follow the current slope for one small step Δt. V(t + Δt) ≈ V(t) + Δt·dV/dt."
  Extras: widget `W-euler-geometry` (Fig 2.9 re-drawn: drag Δt, see the tangent step miss the curve).
S3 narrative `exp_euler` — Use the known shape
  Say: "Exponential Euler uses what we know: over a short step the voltage moves exponentially toward V∞. V̂ = V∞ + (V − V∞)·e^{−Δt/τ}. With constant input this is exact."
  Extras: code card showing the update line of Fig 2.10 in Python (original rewrite, 6 lines), cited p. 61.
S4 prediction `predict_who_early` — Who fires early?
  Say: "Both methods use a big step of 20 ms on a 1-second time constant. The exact first spike is at 2.30 s. Forward Euler fires…"
  Answer: choice — (a) at the same time, (b) a little early ✓, (c) a little late.
  Explain: "Forward Euler overshoots on a curve that bends down, so it reaches threshold early."
S5 checkpoint `spike_times` — Compare spikes
  Sim: run 20 s; instruments trace (fe, ee, exact) + derived |fe − exact| (L-instruments). Check: first_spike_time(ee,[0,5000)) in [2280, 2320]; first_spike_time(fe,[0,5000)) in [2220, 2290] and ≤ ee − 20 (book-gap L-ch2: 1–3 steps earlier; book 2.26 s); max|ee − exact| between spikes < 1e-9 (metric trace_rmse).
  Explain: "Exponential Euler matches the exact solution to rounding error, while forward Euler is off by a few hundredths of a volt. Still, forward Euler is only 2 steps early: not catastrophic."
S6 manipulation `smaller_step` — Shrink the step
  Say: "Run forward Euler again with Δt = 2 ms instead of 20 ms."
  Sim: `runs` [{dt 20}, {dt 2}]. Check: |first_spike_time(fe,dt2) − first_spike_time(exact)| ≤ 4 ms (pin).
  Explain: "Ten times smaller steps, about ten times smaller error: forward Euler is first-order accurate."
S7 narrative `real_units_step` — Steps in real neurons
  Say: "In real simulations time is in milliseconds and steps are around 0.02 ms. BioNet's LIF uses the exponential update, so its sub-threshold voltage is exact."
S8 reflection `when_fe` — Is forward Euler useless?
  Say: "Why would anyone still use forward Euler?" Model answer: "It is simple, works for any equation, and with small steps is accurate enough; it is also the building block of better methods (Chapter 5)."
- **Recap:** FE follows the tangent (error ∝ Δt); EE uses the exponential solution (exact for constant input); spike timing is what matters.
- **Quiz:** (1) "Exponential Euler is exact for the IF equation when…" [Δt is tiny, the input is constant over the step ✓, never]. (2) "Halving Δt in forward Euler roughly…" [halves the error ✓, quarters it, does nothing].

#### t02_09_units_limits — Real units, and what the IF neuron cannot do
- **Book:** §2.3.7 units (p. 64: C = 8 nF, R = 7 MΩ ⇒ τ = 56 ms; I = 7 nA ⇒ V∞ = 47 mV [erratum: 49 mV]); §2.4 intro (pp. 64–65): IF is too simple, dynamic thresholds, Fig 2.12 preview, cost per ms (5 vs 13 vs 1200 flops, p. 69).
- **Objectives:** convert between SI and neuron units (pA, pF, mV, ms; pA/pF = mV/ms); compute τ and V∞ in real units; list behaviours IF cannot produce (bursting, adaptation, chattering).
- **Misconception:** "The IF neuron can mimic any firing pattern if tuned well." → With one variable and a fixed threshold it can only fire regularly; bursts and adaptation need a second variable (p. 64–65).
- **Prerequisites:** t02_07. **Tier:** R0 (S6 teaser uses `bionet.izhikevich` and is `requires: [engine julia]`). **Network:** `cell` bionet.lif tau_m 56, c_m 8000 pF (R = 7 MΩ = 0.007 mV/pA), v_th 20 (passive), i_e 5000 pA; run 400 ms.

S1 narrative `units` — Coherent units
  Say: "The book starts with volts, amps and seconds to keep maths clean. Real neurons use millivolts, picoamps and milliseconds. BioNet's units fit together: 1 pA into 1 pF changes V by 1 mV per ms."
  Extras: widget `W-units` (converter: R·C, I·R, I/C with unit cancellation shown).
S2 prediction `predict_tau56` — A real time constant
  Say: "C = 8 nF and R = 7 MΩ. What is τ = R·C?"
  Answer: numeric 56 ± 2 ms.
S3 prediction `predict_vinf` — A real steady voltage
  Say: "We inject 5 nA (5000 pA). How far above rest does the voltage settle?"
  Answer: numeric 35 ± 1 mV.
  Explain: "5000 pA × 7 MΩ = 35 mV. (The book's example uses 7 nA: 7 × 7 = 49 mV; the book prints 47 mV, a small slip.)"
S4 checkpoint `real_units` — Check both
  Check: vmax(cell,[0,56.05)) = −42.876 ± 0.02 (63% of 35 mV after one τ; sim); vmax(cell,[300,400)) = −30.03 ± 0.05 (sim, ≈ v∞ = −30).
S5 narrative `too_simple` — Limits of the IF neuron
  Say: "Real cortical neurons do more than fire regularly. Some fire bursts. Some slow down as they go on. Some 'chatter' in fast groups. The IF neuron has one variable and a fixed threshold, so it cannot do any of this."
S6 checkpoint `teaser_patterns` — A preview `requires: [bionet.izhikevich]` (engine julia)
  Say: "Here are three cells with a second, slow variable. Same input, three behaviours."
  Sim: three pops bionet.izhikevich presets RS (0.02, 0.2, −65, 8), IB (0.02, 0.2, −55, 4), CH (0.02, 0.2, −50, 2), i_e 1000 pA, c_m 100; run 300 ms; raster + traces.
  Check: spike_count(ch,[0,300)) > spike_count(rs,[0,300)) (compare condition; pin both counts).
S7 narrative `cost` — Cheap or realistic?
  Say: "Izhikevich estimated the cost of 1 ms of simulation: about 5 operations for IF, 13 for his simple model, 1200 for Hodgkin-Huxley. Good models balance realism and cost."
S8 reflection `choose_model` — Choosing a model
  Say: "You must simulate a million neurons on a laptop and you care about bursting. Which model, and why?" Model answer: "The Izhikevich simple model: it bursts and chatters at a cost close to IF, while HH would be about 100 times slower."
- **Recap:** pA, pF, mV, ms fit together; τ = R·C; V∞ = R·I; IF cannot burst or adapt; cost vs realism.
- **Quiz:** (1) "R = 7 MΩ, C = 8 nF: τ = …" [5.6, 56 ✓, 560 ms]. (2) "Which needs a second variable?" [regular firing, bursting ✓, rheobase].

#### t02_10_izhikevich_model — Izhikevich's simple model: three cortical cells
- **Book:** §2.4.1 (pp. 65–67): eqs 2.46a–b (C V̇ = k(V − V_rest)(V − V_thresh) − U + I; U̇ = a[b(V − V_rest) − U]), reset 2.47 (V ≥ V_peak ⇒ V ← c, U ← U + d), Table 2.1 (RS, IB, CH), Fig 2.12 (RS 85 pA, IB 550 pA, CH 600 pA, current from 30 ms).
- **Objectives:** read the two coupled equations; explain the roles of U (recovery) and the reset; reproduce the three firing types; say why no explicit refractory period is needed.
- **Misconception:** "All cortical neurons fire single spikes at a steady rhythm." → Regular-spiking cells adapt, intrinsic bursters start with a burst, chattering cells fire fast bursts (Table 2.1, Fig 2.12).
- **Prerequisites:** t02_09. **Tier:** needs L-ch2 (`book.izhikevich2007`), L-stim (`stim_step` t_on 30), L-lessonfmt (`engine: julia`, `spike_times`, `proj` for electrode amplitude). Fallback while L-stim is missing: L-host `protocol` setting `neuron.i_e` at 30 ms. **Network:** three N-IZH07 copies `rs`, `ib`, `ch` with Table 2.1 parameters; electrode amplitudes 85, 550, 600 pA from 30 ms; dt 0.1; run 300 ms; overlays `fig2_12_rs|ib|ch`.

S1 narrative `two_variables` — Two variables
  Say: "Izhikevich's model has two variables. V is the voltage. U is a slow 'recovery' that pushes back after spikes, like tiredness. Each needs the other: they are coupled."
  Extras: equation card eqs 2.46–2.47 with explain bindings (k, a, b, c, d, V_peak, C).
S2 narrative `reset_rule` — The reset
  Say: "V's equation makes it run away upward once it passes a point. When V reaches V_peak, the model resets V to c and adds d to U. The peak is a cut-off, not a threshold."
S3 prediction `predict_rs` — Regular spiking
  Say: "The regular-spiking cell gets 85 pA from 30 ms on. In the next 270 ms, how many spikes?"
  Answer: numeric 3 ± 1.
S4 checkpoint `rs` — RS
  Check: spike_count(rs,[0,300)) = 3; spike_times(rs) ≈ [94.2, 194.1, 294.7] ± 2 ms (book-gap B); spike_count(rs,[0,30)) = 0.
  Explain: "A slow, steady train. The most common neuron in neocortex."
S5 prediction `predict_ib` — Intrinsic burster
  Say: "The intrinsic burster gets 550 pA. Look at the first two spikes. What is special?"
  Answer: choice — (a) they come close together, then the rest are spaced out ✓, (b) nothing, (c) no spikes.
S6 checkpoint `ib` — IB
  Check: spike_count(ib,[0,300)) = 5 ± 1; spike_times(ib)[0..2] ≈ [48.5, 62.2, 90.3] ± 2 (book-gap B).
S7 checkpoint `ch` — Chattering
  Check: spike_count(ch,[0,300)) in [26,30]; burst period ≈ 32.6 ± 1 ms (metric `period` on spike times with burst grouping; book-gap L-ch2).
  Explain: "Fast groups of three spikes, about every 33 ms: chattering cells help make fast brain rhythms."
S8 challenge `make_burster` — From regular to bursting
  Say: "Start from the RS cell at 550 pA. Change only c and d to make it fire an initial burst."
  Learner: rs.c [−65..−40 step 1], rs.d [0..200 step 5]. Check: first ISI < 15 ms and later ISI > 25 ms (metric `isi_first`, `isi_mean` over [100,300)) — pin with solution c −56, d 130 (IB values).
  Extras: hints "A higher reset c brings V back near threshold." "A larger d makes the recovery hit hard after a burst."
S9 narrative `no_refractory` — Refractoriness for free
  Say: "There is no refractory timer here. After a spike, U is high and V low, so the cell cannot fire again at once. The dynamics make the pause."
S10 reflection `parameters_meaning` — What do a, b, c, d do?
  Say: "In your own words: what do c and d control?" Model answer: "c is where V restarts after a spike; d is how much the recovery variable jumps, i.e. how 'tired' a spike makes the cell."
- **Recap:** V and U coupled; reset V ← c, U ← U + d at V_peak; Table 2.1 sets cell types; refractoriness emerges.
- **Quiz:** (1) "The variable U represents…" [voltage, recovery ✓, input]. (2) "V_peak is…" [the spike threshold, a cut-off that triggers reset ✓, rest].

#### t02_11_izh_program_stepsize — Running the chattering program; big steps
- **Book:** §2.4.2 (pp. 67–69): Fig 2.13 Python program (forward Euler, dt 0.1, 600 pA from 30 ms, V updated first, U uses the new V; spike padding to V_peak for plotting), eqs 2.48–2.49 (φ = Δt/C); §2.4.3 (pp. 69–70): Fig 2.14 (RS 70 pA from 100 ms, Δt 1.0 vs 0.01), Table 2.2 spike times, hybrid-model argument, stability warning.
- **Objectives:** read the program loop; understand spike padding; see that spike times barely change from Δt = 0.01 to 1 ms; know why (reset limits error growth) and the risk (instability).
- **Misconception:** "A 100× bigger time step ruins the simulation." → For Izhikevich neurons spike times shift by under 5 ms per second (Table 2.2), because each reset restarts the error; the real danger is instability, not drift.
- **Prerequisites:** t02_10. **Tier:** needs L-ch2 (`book.izhikevich2007_gs`), L-stim, L-lessonfmt (`runs` with dt variants, `spike_times`). **Network:** `rs70` book.izhikevich2007_gs (RS) with electrode 70 pA from 100 ms; run 1000 ms; runs dt 1.0 and 0.01.

S1 narrative `program` — The program in one loop
  Say: "The book's program repeats four things: update V with forward Euler, update U, check for a spike, reset. φ = Δt/C keeps the formula short."
  Extras: code card (original Python rewrite of Fig 2.13, 12 lines, line comments); widget `W-step-through` (pure UI: step the loop by hand for 5 steps with the CH parameters, showing V and U values).
S2 narrative `padding` — Why spikes are 'padded'
  Say: "V jumps past V_peak by a different amount each time. To draw spikes of equal height, the program plots V_peak at the spike step. It is a drawing trick, not physics."
S3 prediction `predict_dt1` — A huge step
  Say: "We simulate 1 second with Δt = 0.01 ms, then with Δt = 1 ms (100 times bigger). How much will the 6th spike move?"
  Answer: choice — (a) about 100 ms, (b) under 5 ms ✓, (c) the cell stops firing.
S4 checkpoint `table22` — Table 2.2
  Sim: `runs` [{dt 0.01}, {dt 1.0}]. Check: run1 spike_times = [200.05, 347.85, 495.70, 643.55, 791.40, 939.26] ± 0.02 (book-gap B, exact); run2 spike_times = [203, 350, 499, 649, 796, 943] ± 1.5 (book; Jacobi FE gives one step later, band covers both).
  Explain: "The two runs differ by about 3–4 ms after a second. Each reset wipes the slate clean, so errors do not pile up."
S5 narrative `hybrid` — Hybrid models
  Say: "These models are hybrids: smooth equations between spikes, a jump at each spike. Errors shift all neurons a little, so learning and synchrony are not harmed much."
S6 manipulation `instability` — Push too hard
  Say: "Now give the RS cell 5000 pA with Δt = 1 ms. Watch V."
  Sim: setup electrode amplitude 5000 (`proj` weight). Check: engine reports `nonfinite_state` or vmax(rs70) > 1e3 (pin; flagged as expected failure) — `requires: [L-lessonfmt expected_error]`.
  Explain: "Forward Euler blows up when the input is too strong for the step. Lesson t03_09 fixes this with a semi-implicit step."
S7 reflection `trust` — When to trust big steps
  Say: "When is a big step safe, and when not?" Model answer: "Safe for spike timing in reset models with moderate input; unsafe when inputs are strong or fast, because forward Euler can go unstable."
- **Recap:** FE loop V → U → reset; padding is cosmetic; spike times robust across Δt 0.01–1 ms; watch for instability.
- **Quiz:** (1) "Table 2.2's 6th spike moves by…" [~40 ms, ~4 ms ✓, 0 ms]. (2) "Spike padding changes…" [the dynamics, only the plot ✓].

#### t02_12_poisson_trains — Irregular spikes from a Poisson process
- **Book:** §2.5, 2.5.1, 2.5.2 (pp. 70–73): point process, spike train as 0/1 series; Poisson properties (independent counts, P(one event in Δt) = rΔt, no two events); Bernoulli-per-step algorithm (r = 25 Hz, Δt = 1 ms); refractory Poisson (Fig 2.15: 30 Hz, 2 ms); inhomogeneous rate r(t); in vitro vs in vivo variability.
- **Objectives:** generate Poisson spikes with one random draw per step; measure rate and ISI CV ≈ 1; see trial-to-trial variability; add a dead time and a time-varying rate.
- **Misconception:** "Random spikes at 25 Hz arrive roughly every 40 ms." → Poisson intervals are exponential: many short gaps and a few long ones (CV ≈ 1); only the average is 40 ms.
- **Prerequisites:** t02_07. **Tier:** R0 (S6–S7 `requires: [book.poisson_ref, book.poisson_inhom]` = L-stoch). **Network:** `trials` bionet.poisson size 20 rate 0.025/ms (each neuron = one "trial"); run 10 000 ms.

S1 narrative `point_process` — Spikes as points in time
  Say: "Since every spike looks the same, a spike train is just a list of times. Or, in steps of Δt, a row of 0s and 1s."
S2 narrative `algorithm` — One coin per step
  Say: "Each step, draw a random number between 0 and 1. If it is smaller than r·Δt, emit a spike. At 25 Hz and Δt = 1 ms, that is a 2.5% chance per step."
  Extras: widget `W-coin` (pure UI: animate draws and a growing raster; adjust r, Δt). Note: "BioNet uses 1 − e^{−rΔt}, which equals r·Δt for small steps and stays below 1 for big ones."
S3 prediction `predict_cv` — How regular?
  Say: "Our 20 trains fire 25 times per second on average. How regular are their intervals? (CV = 0 is a clock, 1 is fully random.)"
  Answer: numeric 1.0 ± 0.15.
  Observe: mean_rate(trials,[0,10000)), isi_cv(trials,[0,10000)).
S4 checkpoint `poisson_stats` — Rate and irregularity
  Check: mean_rate(trials,[0,10000)) in [24,26]; isi_cv(trials,[0,10000)) in [0.95,1.05] (pin over seeds; expected CV = √(1 − p) ≈ 0.9988 at dt 0.1).
  Explain: "Same average rate in every trial, but each train looks different, as in the book's Fig 2.15."
S5 narrative `in_vivo` — Noisier in life
  Say: "Neurons in a dish are fairly regular. In an awake brain they are much more irregular. Poisson trains are a simple stand-in for that background input."
S6 checkpoint `refractory_poisson` — Add a dead time `requires: [book.poisson_ref]`
  Say: "Real neurons cannot fire twice within 2 ms. Switch off the coin for 2 ms after each spike."
  Sim: `ref_trials` book.poisson_ref (rate set so the output is 30 Hz, dead time 2 ms), size 20, 10 s. Check: mean_rate in [28.5,31.5]; isi_cv in [0.90,0.98] (dead-time Poisson: CV = 1 − t_ref·f = 0.94); metric isi_min ≥ 2.0 ms (book-gap L-stoch).
  Watch: ISI histogram instrument (L-instruments) showing the empty bin below 2 ms; overlay `fig2_15`.
S7 checkpoint `inhomogeneous` — A changing rate `requires: [book.poisson_inhom]`
  Say: "Let the rate swing between 5 and 45 Hz at 4 Hz, like a slow brain rhythm."
  Sim: book.poisson_inhom r(t) = 25 + 20 sin(2π·4 Hz·t), size 200, 5 s. Check: PSTH (L-instruments `psth`, 10-ms bins) correlates with r(t) (corr > 0.9) and peak-bin rate within 10% of 45 Hz (pin).
S8 reflection `why_poisson` — Why model without a mechanism?
  Say: "Why might a modeller generate random spikes instead of simulating the neurons that make them?" Model answer: "Because the source is too complex or unknown; matching the statistics (rate, irregularity) is enough to give a model neuron realistic input."
- **Recap:** Poisson = independent coin per step with p ≈ rΔt; CV ≈ 1; dead time lowers CV; r(t) gives inhomogeneous trains.
- **Quiz:** (1) "At 25 Hz and Δt = 1 ms the spike chance per step is…" [25%, 2.5% ✓, 0.025%]. (2) "A Poisson train's ISI CV is about…" [0, 1 ✓, 10].

#### t02_13_linear_ode — The one equation behind it all
- **Book:** §2.6 annotated bibliography (p. 73: Koch; Dayan & Abbott; Protopapas; Gabbiani & Cox), §2.7.1 appendix (p. 74): v̇ = av + b; v = −b/a + K e^{at}; K from initial condition; τ = −1/a (eqs 2.50–2.56).
- **Objectives:** recognise the simple linear form behind RC, IF and later gating equations; solve it with an initial condition; connect τ = −1/a.
- **Misconception:** "Each new circuit needs a new solution." → Every equation of the form v̇ = av + b has the same solution: exponential relaxation to −b/a with time constant −1/a.
- **Prerequisites:** t02_04. **Tier:** R0. **Network:** N-LIF cell_a v_th 20, i_e 250; run 20 ms.

S1 narrative `simple_form` — One form, many circuits
  Say: "Look back: the RC discharge, the battery circuit and the IF neuron all have the form dv/dt = a·v + b. Learn to solve it once and you can solve them all."
  Extras: equation card eq 2.50 with three "instances" (a, b for RC, RC+E, IF).
S2 narrative `solution` — The solution
  Say: "The solution is v(t) = −b/a + (v₀ + b/a)·e^{a·t}. If a is negative, write τ = −1/a: v relaxes to −b/a with time constant τ."
  Extras: widget `W-linear-ode` (sliders a, b, v₀ → curve; shows the fixed point −b/a and τ).
S3 prediction `predict_ab` — Find a and b
  Say: "For the LIF cell, dv/dt = −(v − v_rest)/τ + I/C. What is the fixed point −b/a for v_rest −65 mV, τ 20 ms, C 250 pF, I 250 pA?"
  Answer: numeric −45 ± 0.5 mV.
  Explain: "a = −1/τ, b = v_rest/τ + I/C, so −b/a = v_rest + I·τ/C = −65 + 20 = −45 mV."
S4 checkpoint `formula_check` — Does the formula match?
  Check: vmax(cell_a,[0,10.05)) = −57.131 ± 0.02; vmax(cell_a,[0,20.05)) = −52.358 ± 0.02 ← v(t) = −45 − 20e^{−t/20} (sim).
S5 narrative `further_reading` — Where to read more
  Say: "The book recommends Koch (1999), Dayan and Abbott (2001) and Gabbiani and Cox (2010) for more on these circuits and methods."
S6 reflection `positive_a` — What if a > 0?
  Say: "What would happen if a were positive?" Model answer: "The exponential would grow: v runs away from −b/a instead of settling; the fixed point is unstable (Unit 7 returns to this)."
- **Recap:** v̇ = av + b → v = −b/a + (v₀ + b/a)e^{at}; τ = −1/a; stable if a < 0.
- **Quiz:** (1) "v̇ = −v/5 + 2: fixed point = …" [2, 10 ✓, −10]. (2) "Its time constant is…" [2, 5 ✓, 10].

---

## 4. Lesson scripts, Unit 3 — Idealized Synapses (Chapter 3, pp. 75–117)
Unit goal: model the chemical synapse as a time-varying conductance in series with a battery; sum many synapses over time and space; simulate them efficiently and stably; then make them learn (Hebb, LTP/LTD, STDP), and finally make them unreliable (quantal release). The non-plastic half is mostly `R0` with builtin `exp_cond`; α-function synapses and the book's numerical variants need L-ch3syn; plasticity with visible weights needs L-plasticity/L-ch3plast; quantal release needs L-stoch.

#### t03_01_networks_graphs — Neural networks as directed graphs
- **Book:** §3.1 (pp. 75–78): convergent, divergent, recurrent connectivity; directed graphs and multigraphs (climbing fibre, up to 10,000 synapses on one Purkinje cell); Dale's law; 80/20 E/I and balance; synaptic efficacy and sign; privileged synapses (calyx of Held); strategic placement of inhibition (veto near the soma); plasticity and axonal remodeling.
- **Objectives:** describe a network as nodes and directed weighted edges; tell fan-in from fan-out; show that one excitatory synapse is weak and many must act together; explain why inhibition near the soma acts like a veto.
- **Misconception:** "One spike from a neighbour makes a neuron fire." → Cortical excitatory synapses are individually weak; it takes many coincident inputs (p. 77). Exception: privileged synapses such as the calyx of Held.
- **Prerequisites:** t02_05. **Tier:** R0. **Network:** N-SYN variant: `crowd_a` (15 bionet.lif, i_e 0) and `crowd_b` (15 bionet.lif, i_e 0) both → `listener` (exp_cond e_rev 0, 1 nS each, delay 1 ms); `hub` (1 LIF, i_e 250) → `fan1`, `fan2`, `fan3` (one 1-nS synapse each); run 60 ms.

S1 narrative `graph` — Dots and arrows
  Say: "Draw each neuron as a dot and each synapse as an arrow from sender to receiver. You get a directed graph. Many arrows into one dot is convergence. Many arrows out of one dot is divergence. Loops are recurrence."
  Extras: canvas tasks `select_pop{listener}`; widget `W-graph` (pure UI: click to add arrows; shows fan-in/fan-out counts and an adjacency matrix with the book's w_ji row convention, footnote p. 101).
S2 checkpoint `divergence` — One sender, three receivers
  Sim: setup crowd_a.i_e 0, crowd_b.i_e 0. Check: vmax(fan1,[28.75,60)) = −64.179 ± 0.02; same for fan2, fan3 (sim; one 1-nS EPSP each).
  Explain: "The hub's one spike is copied to every branch of its axon. Each receiver gets the same small bump: 0.8 mV."
S3 prediction `predict_crowd` — How many friends?
  Say: "One input moves the listener 0.8 mV. It needs 15 mV to fire. If 15 senders fire together, will it fire? And 30?"
  Answer: choice — (a) both fire, (b) 15 no, 30 yes ✓, (c) neither.
S4 manipulation `one_crowd` — Fifteen senders
  Say: "Switch on crowd A (i_e = 250 pA) and run."
  Learner: crowd_a.i_e, crowd_b.i_e [0..300 step 50]. Expect crowd_a 250, crowd_b 0.
  Check: spike_count(listener,[0,60)) = 0; vmax(listener,[28.75,60)) = −53.930 ± 0.05 (sim).
  Explain: "Close: 11 mV, but bumps do not add perfectly. Each bump also brings the voltage nearer the synapse's 0 mV battery, so the push shrinks."
S5 manipulation `two_crowds` — Thirty senders
  Say: "Now switch on both crowds."
  Expect crowd_a 250, crowd_b 250. Check: first_spike_time(listener,[0,60)) = 32.0 ± 0.3 (sim).
S6 narrative `privileged` — A few very strong synapses
  Say: "Some synapses are exceptions. In the brainstem, the calyx of Held makes the receiver fire for every spike. Such privileged synapses are rare in cortex."
S7 narrative `veto` — Inhibition in the right place
  Say: "Excitatory synapses sit all over the dendrites. Inhibitory ones often sit on or near the cell body. From there a little inhibition can veto a lot of excitation. (Unit 6 lets you build such shapes.)"
S8 reflection `multigraph` — More than one arrow
  Say: "A climbing fibre makes thousands of synapses on one Purkinje cell. Why does a simple graph with one arrow per pair fail here?" Model answer: "Each contact can have its own delay and learning; one arrow would merge them. You need a multigraph, or a lumped 'composite' synapse that loses those details."
- **Recap:** networks = directed graphs; convergence/divergence/recurrence; single synapses are weak; inhibition near the soma vetoes.
- **Quiz:** (1) "Fan-in of a neuron is…" [its number of inputs ✓, outputs, spikes]. (2) "Why do 15 bumps of 0.8 mV add to less than 12 mV?" [the driving force shrinks as V nears E_syn ✓, leak is turned off, spikes are lost].

#### t03_02_synaptic_biology — Inside a chemical synapse
- **Book:** §3.2 (pp. 78–81): presynaptic terminal, Ca²⁺ channels, active zones, readily releasable pool, exocytosis; vesicle 30–40 nm with ≈5,000 transmitter molecules; quantal release (at most one vesicle per active zone); ligand-gated channels; glutamate, AMPA and NMDA; reversal near 0 mV; Fig 3.1.
- **Objectives:** order the steps of transmission; explain why the same transmitter can excite or inhibit depending on the channel's reversal potential; measure synaptic delay.
- **Misconception:** "A neurotransmitter is excitatory or inhibitory by itself." → The receptor channel and its reversal potential decide; glutamate channels pass Na⁺ and K⁺ and reverse near 0 mV, so they excite a cell at rest (p. 80–81).
- **Prerequisites:** t03_01. **Tier:** R0. **Network:** N-SYN with `sender` size 1; `l_ampa` (exp_cond e_rev 0, 1 nS, delay 1 ms), `l_rest` (e_rev −65, 1 nS), `l_k` (e_rev −80, 1 nS), `l_slow` (e_rev 0, 1 nS, delay 5 ms); run 60 ms.

S1 narrative `steps` — Five steps
  Say: "A spike reaches the terminal. Calcium channels open. Calcium makes docked vesicles fuse and release transmitter. The transmitter crosses the 20 nm cleft. It opens channels in the receiver for a few milliseconds."
  Extras: widget `W-synapse-steps` (original animated sequence with durations; Fig 3.1 re-drawn).
S2 narrative `quantal` — Packets
  Say: "Each vesicle holds about 5,000 molecules and opens all at once. So transmitter comes in packets, or quanta. Section 3.6 shows why this makes synapses unreliable."
S3 prediction `predict_reversal` — Same chemical, three channels
  Say: "One sender drives three listeners. Their channels reverse at 0 mV, −65 mV (the listener's rest) and −80 mV. Predict each response."
  Answer: choice — (a) up / none / down ✓, (b) up / up / up, (c) down / none / up.
S4 checkpoint `three_reversals` — Measured
  Check: vmax(l_ampa,[28.75,60)) = −64.179 ± 0.02; vmax(l_rest,[28.75,60)) = −65.000 ± 0.005; vmax(l_k,[28.75,60)) < −65.0 (sim; trough ≈ −65.2); vmax(l_k,[0,28.75)) = −65.000 ± 0.005.
  Explain: "Current flows toward each channel's battery. At −65 mV the channel opens but moves no net charge."
S5 prediction `predict_delay` — Arrival time
  Say: "The sender fires at 27.8 ms. One synapse has a 1 ms delay, another 5 ms. When does each listener start to move?"
  Answer: numeric 32.8 ± 0.5 ms (the 5-ms one).
S6 checkpoint `delay` — Delay
  Check: vmax(l_slow,[0,32.75)) = −65.000 ± 0.005; vmax(l_slow,[32.75,60)) = −64.179 ± 0.02; vmax(l_ampa,[28.75,32.75)) > −65.0 (sim; peaks at 37.9 and 41.9 ms).
  Explain: "Most of the 1–2 ms synaptic delay comes from the slow opening of presynaptic calcium channels."
S7 narrative `ampa_nmda` — AMPA and NMDA
  Say: "Glutamate opens two main kinds of channel. AMPA channels are simple and fast. NMDA channels are slower and need two conditions to open. They control learning (lesson t03_15)."
S8 reflection `drug` — Why drugs work here
  Say: "Many psychiatric drugs act at synapses, not on spikes. Why is the synapse a good target?" Model answer: "Transmission is chemical: drugs can change release, receptor binding or reuptake, while the electrical spike itself is hard to change selectively."
- **Recap:** spike → Ca²⁺ → vesicle fusion → transmitter → ligand-gated channel; reversal potential sets sign; delay ≈ 1–2 ms.
- **Quiz:** (1) "Glutamate-gated AMPA channels reverse near…" [−80, 0 ✓, +50 mV]. (2) "Synaptic delay is mostly due to…" [diffusion, slow presynaptic Ca²⁺ channel opening ✓, axon length].

#### t03_03_alpha_conductance — The synaptic equivalent circuit and the α-function
- **Book:** §3.3 intro, 3.3.1, 3.3.2 (pp. 81–86): Fig 3.2 (IF circuit with G_syn and E_syn), α-function G = K·t·e^{−t/τ_α} (eq 3.1), peak at τ_α, calibration K = e·G_peak/τ_α (eqs 3.2–3.3), 1% at 7.64 τ_α, τ_α = 0.5 ms (AMPA); membrane equation with synapse (eq 3.4), PSC I_syn = G(E_syn − V) (eqs 3.5–3.6), EPSC/IPSC; exponential waveform (eq 3.7, Fig 3.3c), dual exponential; phenomenological vs biophysical models.
- **Objectives:** draw the synapse as a conductance in series with a battery; compute the α peak time and K for a target peak; compute a PSC; contrast α and exponential waveforms.
- **Misconception:** "A synapse injects a fixed current." → It opens a conductance; the current G·(E_syn − V) shrinks as V approaches E_syn (driving force).
- **Prerequisites:** t03_02, t02_05. **Tier:** needs L-ch3syn (`book.alpha_cond`, `book.lif_cond` with probe-able conductance state `g_e_obs` — request to L-ch3syn, §9.1), L-lessonfmt (`engine: julia`, `t_of_max`, `probe_at`); S2, S6 are R0 with builtin exp_cond. **Network:** `pre` bionet.single_spike t_spike 10 ms → `post` book.lif_cond (defaults as bionet.lif, e_e 0) via alpha_cond (τ_α 0.5 ms, weight G_peak 1 nS ⇒ K = e/0.5 nS/ms); probes post.v, post.g_e_obs; dt 0.01 ms; run 30 ms. R0 part: N-SYN `listener` with exp_cond 1 nS.

S1 narrative `circuit` — A switch with a battery
  Say: "Replace the injected current of the IF circuit with a synapse: a variable conductance in series with its own battery, E_syn. When a spike arrives, the conductance rises and falls back."
  Extras: original drawing of Fig 3.2 with hover labels.
S2 checkpoint `driving_force` — Current depends on voltage (R0)
  Sim: N-SYN, `listener_rest` (v_rest −65) and `listener_up` (v_rest −45, v_th 20), both exp_cond e_rev 0, 10×1 nS. Check: vmax(listener_rest,[28.75,60)) = −57.339 ± 0.05; vmax(listener_up,[28.75,60)) − (−45) smaller than 7.66 mV (pin; expected ≈ 5.4 mV since driving force 45 vs 65 mV).
  Explain: "Same conductance, smaller push when the cell is nearer 0 mV. A synapse is not a current source."
S3 narrative `alpha` — The α-function
  Say: "A popular shape for the conductance is the α-function, G(t) = K·t·e^{−t/τ_α}. It rises, peaks at t = τ_α, then decays. It describes the measurement without modelling the molecules."
  Extras: widget `W-alpha` (sliders K, τ_α; marks peak at τ_α, value K·τ_α/e, 1% point at 7.64 τ_α; compare exponential and dual exponential).
S4 prediction `predict_K` — Calibrate the strength
  Say: "We want a peak conductance of 1 nS with τ_α = 0.5 ms. Since G(τ_α) = K·τ_α/e, what must K be?"
  Answer: numeric 5.44 ± 0.1 nS/ms.
  Explain: "K = e·G_peak/τ_α = 2.718 × 1 / 0.5 = 5.44 nS per ms."
S5 checkpoint `alpha_peak` — Peak where predicted
  Check: t_of_max(post.g_e_obs,[10,30)) = 10 + 1 (delay) + 0.5 ± 0.02 ms; vmax(post.g_e_obs) = 1.00 ± 0.01 nS (book-gap L-ch3syn acceptance); overlay `fig3_3a`.
S6 checkpoint `exp_shape` — The simpler exponential (R0)
  Say: "The exponential shape jumps up at once and decays: G = K·e^{−t/τ}. Simpler and cheaper, a bit less realistic."
  Sim: N-SYN listener, exp_cond τ 5 ms, 1 nS. Check: vmax(listener,[28.75,60)) = −64.179 ± 0.02.
S7 prediction `predict_epsc_sign` — EPSC or IPSC?
  Say: "I_syn = G·(E_syn − V). With E_syn = 0 and V = −65 mV, is the current positive (depolarising) or negative?"
  Answer: choice — (a) positive, excitatory ✓, (b) negative.
  Explain: "E_syn − V = +65 mV, so the current pushes V up: an EPSC. Erratum: the book's two sentences on p. 85 give opposite sign rules; use this one."
S8 reflection `phenomenological` — Description or mechanism?
  Say: "The α-function is called phenomenological. What does it leave out?" Model answer: "The mechanism: transmitter release, diffusion and receptor binding; it only reproduces the measured conductance shape."
- **Recap:** synapse = G(t) in series with E_syn; α peaks at τ_α, K = e·G_peak/τ_α; I_syn = G(E_syn − V); exponential and dual-exponential alternatives.
- **Quiz:** (1) "An α-function with τ_α = 2 ms peaks at…" [0, 2 ms ✓, 7.64 ms]. (2) "Raising V toward E_syn makes the synaptic current…" [bigger, smaller ✓, unchanged].

#### t03_04_synaptic_delay — Synaptic delay and the step function
- **Book:** §3.3.3 (p. 86): Heaviside step H(x) (eq 3.8), gating the α-function (eq 3.9), shifted and gated kernel G(t − s_d)·H(t − s_d) (eq 3.10).
- **Objectives:** use H to switch a function on at a time; shift a kernel by a delay; measure that delays shift responses without changing their shape.
- **Misconception:** "A delay weakens a synapse." → A delay shifts the response in time; shape and size are unchanged.
- **Prerequisites:** t03_03 (or t03_02). **Tier:** R0. **Network:** N-SYN `sender` size 1 → `l_d1`, `l_d3`, `l_d5` (exp_cond 1 nS, delays 1, 3, 5 ms); run 60 ms.

S1 narrative `heaviside` — A mathematical switch
  Say: "The step function H(x) is 0 for negative x and 1 otherwise. Multiply any curve by H(t − s) and it is switched off before time s."
  Extras: widget `W-heaviside` (slider s_d; plots H(t − s_d) and the shifted α-function, eq 3.10).
S2 prediction `predict_shift` — Three delays
  Say: "Three listeners get the same synapse with delays of 1, 3 and 5 ms. Will the 5-ms response be smaller?"
  Answer: choice — (a) yes, (b) no: same size, just later ✓.
S3 checkpoint `shifted` — Same bump, shifted
  Check: vmax(l_d1,[28.75,60)) = vmax(l_d3,…) = vmax(l_d5,…) = −64.179 ± 0.02; vmax(l_d3,[0,30.75)) = −65.000 ± 0.005; vmax(l_d5,[0,32.75)) = −65.000 ± 0.005 (sim).
S4 challenge `align` — Line them up
  Say: "Give each listener a different moment of arrival... using only the senders! Make l_d5's bump peak before l_d1's by making its sender fire earlier." 
  Sim: two senders `s_early` → l_d5, `s_late` → l_d1. Learner: s_early.i_e [190..1000 step 5]. Check: vmax(l_d5,[0,36)) > −64.5 and vmax(l_d1,[0,36)) = −65.000 (pin).
  Extras: solution s_early.i_e 400 (first spike 12.7 ms (sim) + 5 ms delay). Hint "A stronger current fires the sender sooner (t02_05)."
S5 reflection `why_delay_matters` — Why model delays?
  Say: "Give one reason delays matter in a network." Model answer: "Spike timing rules (STDP) and synchrony depend on arrival times; long axons in big brains add delays of many ms."
- **Recap:** H(t − s) switches on at s; G(t − s_d)H(t − s_d) delays a synapse; delays shift, they do not weaken.
- **Quiz:** (1) "H(−0.1) = …" [0 ✓, 1, 0.5]. (2) "A 5-ms delay changes the PSP's…" [size, timing ✓, sign].

#### t03_05_temporal_summation — Temporal summation of spike trains
- **Book:** §3.3.4 (pp. 86–88): Fig 3.3b,d (two spikes 1 ms apart), Fig 3.4 (Poisson train, α and exponential summed conductances, K = 1, τ = 2 ms), eqs 3.11–3.12 (sum over the N_rec most recent spikes; cutoff 7.64 τ_α or 5 τ_syn), list of four modelling assumptions (proportionality, reliability, no saturation).
- **Objectives:** add conductance waveforms of successive spikes; compute N_rec; list the assumptions behind linear summation.
- **Misconception:** "Each input spike is handled separately." → Responses of closely spaced spikes overlap and add (temporal summation), so the rate of the input matters.
- **Prerequisites:** t03_03. **Tier:** needs L-ch3syn (`alpha_cond`, `exp_cond_gen`, `lif_cond`), L-lessonfmt (`engine: julia`). S6 refractory train `requires: [book.poisson_ref]` (L-stoch). **Network:** `pair` bionet.regular_input (rate 1000 Hz, t_start 10, t_stop 12 → exactly two spikes 1 ms apart) → `post_a` (alpha_cond K 1 nS/ms, τ_α 0.5) and `post_e` (exp_cond_gen K 1 nS, τ 0.5); `train` bionet.poisson 1 neuron 0.03/ms → `post_ta` (alpha τ 2, K 1) and `post_te` (exp τ 2, K 1); probes g_e_obs; dt 0.01; run 200 ms.

S1 prediction `predict_pair` — Two spikes, 1 ms apart
  Say: "Two spikes arrive 1 ms apart at an α synapse with τ_α = 0.5 ms. Will the second peak be higher than the first?"
  Answer: choice — (a) higher ✓, (b) equal, (c) lower.
S2 checkpoint `pair_sum` — Overlap adds
  Check: vmax(post_a.g_e_obs,[11.9,13)) equals the analytic sum K[(t − t1)e^{−(t−t1)/τ} + (t − t2)e^{−(t−t2)/τ}] at its maximum ± 1% (book-gap L-ch3syn); overlay `fig3_3b`.
  Explain: "The first response has not finished when the second starts, so they add."
S3 narrative `n_rec` — How far back to look
  Say: "An α-function falls to 1% of its peak after 7.64 τ_α. So only spikes from the last 7.64 τ_α matter. An exponential needs about 5 τ."
  Extras: widget `W-nrec` (input rate and τ sliders → expected number of remembered spikes).
S4 checkpoint `train_sum` — A random train
  Sim: instruments trace (g_e_obs of post_ta, post_te) + raster(train); overlay `fig3_4` (shape only; different random train). Check: mean of g over [50,200) ≈ rate × area of kernel: α area = K·τ_α² = 4 nS·ms per spike ⇒ 0.03/ms × 4 = 0.12 nS ± 30% (metric v_mean on g_e_obs; pin); exponential area K·τ = 2 nS·ms ⇒ 0.06 nS.
S5 narrative `assumptions` — Four assumptions
  Say: "Adding responses assumes: conductance ∝ open channels; open channels ∝ transmitter; every spike releases the same amount; and channels never run out. The last two are often false (sections 3.4 and 3.6)."
S6 checkpoint `refractory_train` — With a refractory input `requires: [book.poisson_ref]`
  Sim: train → book.poisson_ref 30 Hz, 2 ms (book's Fig 3.4 input). Check: as S4 with pinned band.
S7 reflection `rate_matters` — Why rate matters
  Say: "Why does a fast input train drive a synapse harder than a slow one with the same spike count?" Model answer: "Closely spaced responses overlap and pile up, keeping the conductance high, so the receiver gets a larger, sustained push."
- **Recap:** G_tot(t) = Σ G(t − t_i) over recent spikes; keep 7.64 τ_α (α) or 5 τ (exp) of history; linear summation rests on assumptions.
- **Quiz:** (1) "τ_α = 2 ms: how far back must we remember spikes?" [2, 15.3 ms ✓, 100 ms]. (2) "Which assumption fails with vesicle depletion?" [each spike releases the same amount ✓, conductance ∝ channels].

#### t03_06_conductance_traces — Conductance traces: memory without a list
- **Book:** §3.3.5 (pp. 89–90): trace ODE τ dG/dt = −G (eq 3.13), increment K at spike times, exponential-Euler decay factor computed once (eqs 3.14–3.15); Fig 3.5: direct sum vs forward Euler vs exponential Euler.
- **Objectives:** replace the spike-time list by one state variable; implement the decay-and-jump update; see that the exponential update equals the direct sum and forward Euler does not.
- **Misconception:** "To know the summed response you must remember every past spike." → For exponential kernels the current conductance value holds the whole history (p. 89).
- **Prerequisites:** t03_05, t02_08. **Tier:** needs L-ch3syn (`exp_cond_gen`, `exp_trace_euler`, `alpha_direct`), L-instruments (difference trace), L-lessonfmt (`trace_rmse`). **Network:** same Poisson train → three listeners: `direct` (alpha_direct with exponential kernel / ring buffer of 8 spikes), `trace_ee` (exp_cond_gen), `trace_fe` (exp_trace_euler); τ 2 ms, K 1; dt 1 ms (to make FE's error visible); run 200 ms.

S1 narrative `trace_idea` — A running total
  Say: "Instead of a list of spike times, keep one number G. Between spikes it decays: G ← G·e^{−Δt/τ}. At a spike it jumps by K. That single number is the trace."
  Extras: widget `W-trace` (pure UI: tap spikes in; watch list-sum and trace side by side).
S2 prediction `predict_equal` — Same answer?
  Say: "Will the trace with the exact decay factor give the same curve as summing all past responses?"
  Answer: choice — (a) yes, exactly ✓, (b) only roughly.
S3 checkpoint `three_methods` — Compare
  Check: trace_rmse(trace_ee.g, direct.g) < 1e-9 relative (exact for exponential kernels); max relative deviation of trace_fe at peaks > 5% at dt 1 ms, τ 2 ms (book-gap L-ch3syn); overlay `fig3_5`.
  Explain: "The exponential update is exact between spikes; forward Euler uses the slope and drifts, visibly, at this coarse step."
S4 manipulation `fine_step` — Smaller steps help Euler
  Sim: `runs` dt 0.1 ms. Check: max deviation of trace_fe < 3% (pin).
S5 narrative `efficiency` — Why big simulations use traces
  Say: "One multiply per synapse per step, no lists, no memory of the past. That is why large simulators, and BioNet's builtin synapses, use traces. The same trick computes learning rules (t03_13)."
S6 reflection `alpha_trace` — And the α-function?
  Say: "The α-function needs two trace variables instead of one. Why might that be?" Model answer: "It rises then falls, so it is the output of two decays in a row (one feeding the other); each decay needs its own state."
- **Recap:** trace: decay by e^{−Δt/τ}, jump by K at spikes; exact for exponential kernels; FE is not; traces save memory and time.
- **Quiz:** (1) "The decay factor e^{−Δt/τ} is computed…" [every step, once ✓]. (2) "Forward Euler on the trace is worst when Δt/τ is…" [small, large ✓].

#### t03_07_shunting — Many synapses; excitation, inhibition, shunting
- **Book:** §3.3.6 (pp. 90–91): parallel synaptic branches, eq 3.16 (Σ G_k(E_k − V)), eq 3.17 (double sum; factorised Σ E_k G_k − V Σ G_k), Fig 3.6 (RS neuron with three α synapses and injection); §3.3.7 (pp. 91–92): excitatory, inhibitory and shunting synapses; GABA_A (Cl⁻, near rest, shunting) vs GABA_B (slow, K⁺, inhibitory).
- **Objectives:** sum synapses with different reversal potentials; show that a shunting synapse is invisible alone but cuts excitation; contrast fast GABA_A and slow GABA_B.
- **Misconception:** "An inhibitory synapse must pull the voltage down." → A shunting synapse (E_syn ≈ rest) changes nothing alone, yet it can block a spike by short-circuiting excitatory current (p. 91–92).
- **Prerequisites:** t03_02. **Tier:** R0. **Network:** N-SYN with `exc` (10 LIF senders, i_e 250) and `shunt` (10 LIF senders, i_e 250 or 0); listeners: `l_epsp` (exc→ 1 nS each; shunt→ 5 nS each, e_rev −65), `l_fire` (exc→ 2.5 nS each = 25 nS total; shunt→ 5 nS each = 50 nS, e_rev −65), `l_alone` (shunt only, 50 nS); `gaba_b` sender → `l_b` (exp_cond e_rev −90, tau 50 ms, 5 nS total) and `gaba_a` → `l_a` (e_rev −70, tau 5, 20 nS total); run 200 ms. `shunt.i_e` is the learner's switch.

S1 narrative `parallel_synapses` — Synapses in parallel
  Say: "Each synapse adds a branch to the circuit with its own conductance and battery. The total current is the sum: Σ G_k·(E_k − V)."
  Extras: equation card eq 3.17 (both forms; hover shows 'Σ E_k G_k − V Σ G_k').
S2 prediction `predict_shunt_alone` — A synapse at rest
  Say: "The shunting synapse's battery is at −65 mV, exactly the listener's rest. 50 nS of it opens alone. What happens to the voltage?"
  Answer: choice — (a) it drops, (b) nothing ✓, (c) it rises.
S3 checkpoint `shunt_alone` — Invisible alone
  Sim: setup exc.i_e 0, shunt.i_e 250. Check: vmax(l_alone,[28.75,200)) = −65.000 ± 0.005; vmax(l_alone,[0,200)) ≥ −65.005 and v_min-equivalent vmax(l_alone,[30,40)) = −65.000 ± 0.005 (sim).
S4 prediction `predict_block` — Shunt plus excitation
  Say: "Now 25 nS of excitation alone makes l_fire spike at 33.3 ms. Add the 50 nS shunt at the same moment. Will it still fire?"
  Answer: choice — (a) yes, (b) no ✓.
S5 checkpoint `shunt_blocks` — The silent veto
  Sim: exc.i_e 250, shunt.i_e 250. Check: spike_count(l_fire,[0,60)) = 0; vmax(l_fire,[28.75,60)) = −52.593 ± 0.05; vmax(l_epsp,[28.75,60)) = −59.565 ± 0.05 (EPSP 5.44 mV instead of 7.66 mV) (all sim).
  Explain: "The open shunt channels leak the excitatory current away. Nothing to see on its own, but it cut the EPSP by 29% and stopped the spike."
S6 manipulation `no_shunt` — Remove the veto
  Say: "Switch the shunt senders off (i_e = 0)."
  Learner: shunt.i_e [0..300 step 50]. Expect 0.
  Check: first_spike_time(l_fire,[0,60)) = 33.3 ± 0.3; vmax(l_epsp,[28.75,60)) = −57.339 ± 0.05 (sim).
S7 checkpoint `gaba_a_b` — Fast and slow inhibition
  Say: "GABA_A opens chloride channels: fast, near rest. GABA_B opens potassium channels: slow, well below rest."
  Check: vmax(l_a,[35,42)) = −66.020 ± 0.05 and vmax(l_a,[100,200)) = −65.000 ± 0.01; vmax(l_b,[60,100)) = −68.011 ± 0.05 and vmax(l_b,[100,200)) = −65.517 ± 0.05 (sim: GABA_B still pulls down 70 ms later).
  Explain: "Here GABA_A (E = −70 mV) makes a small, short dip; GABA_B is slow and lasts tens of ms."
S8 reflection `shunting_rest_dependence` — It depends on the voltage
  Say: "If the cell were already depolarised to −55 mV, what would the −65 mV synapse do alone?" Model answer: "Pull it down toward −65 mV: it would look inhibitory. Shunting is defined relative to the current voltage."
- **Recap:** I_syn = Σ G_k(E_k − V); excitatory E ≫ rest, inhibitory E ≪ rest, shunting E ≈ rest; shunting cuts excitation divisively; GABA_A fast/near rest, GABA_B slow/K⁺.
- **Quiz:** (1) "A synapse with E_syn = rest, alone, changes V by…" [a lot, ≈ 0 ✓]. (2) "GABA_B differs from GABA_A by being…" [faster, slower and K⁺-based ✓, excitatory].

#### t03_08_rs_with_synapses — A cortical cell listening to three synapses
- **Book:** §3.3.8 (pp. 92–94): Figs 3.6–3.7; Izhikevich RS neuron; three α synapses (K 2, τ_α 2 ms, E_syn 0 mV) each driven by an independent Poisson train (30 Hz, 2 ms refractory); sinusoidal injection 25 Hz, amplitude 30 pA, DC 115 pA (gamma-band background); forward Euler, Δt 1 ms; synaptic input modulates spike times; no learning, random inputs.
- **Objectives:** combine an Izhikevich neuron, current injection and conductance synapses; see three weak synapses shift spike times riding on a rhythm.
- **Misconception:** "A few synapses among thousands cannot change anything." → On a depolarised, rhythmically driven cell, a few inputs shift spike times measurably (Fig 3.7).
- **Prerequisites:** t03_05, t02_10. **Tier:** needs L-ch3syn (`book.izh2007_cond`), L-stim (`stim_sine`), L-lessonfmt (`engine: julia`, compare-runs condition); refractory inputs `requires: [book.poisson_ref]` (fallback bionet.poisson 0.03/ms). **Network:** `rs_only` and `rs_syn`: book.izh2007_cond RS (Table 2.1); electrode stim_sine (dc 115 pA, w 30 pA, 25 Hz) into both; `in1..in3` Poisson 30 Hz → `rs_syn` via alpha_cond K 2, τ 2, E 0; dt 1 ms; run 400 ms; overlay `fig3_7` (shape only).

S1 narrative `setup` — The experiment
  Say: "One regular-spiking cell gets a 25 Hz wavy current, standing in for thousands of background inputs. A twin also gets three real synapses with random input. Do the synapses matter?"
S2 prediction `predict_shift` — Will spike times move?
  Answer: choice — (a) no change, (b) small shifts of some spikes ✓, (c) the cell stops.
S3 checkpoint `phase_locking` — Riding the wave
  Check: spike_count(rs_only,[0,400)) pinned; ≥ 80% of rs_only spikes in the rising half-cycle of the sine (metric `phase_fraction`; book-gap L-ch3syn acceptance).
S4 checkpoint `synapses_shift` — Synapses shift spikes
  Check: at least one spike of rs_syn differs from rs_only by ≥ 1 ms (metric `spike_shift_max` over paired spikes); spike_count difference ≤ 3 (pin).
  Explain: "Each synaptic current is small, but the cell sits near threshold on the wave. A small push moves the moment of crossing."
S5 narrative `limits` — What this example lacks
  Say: "There is no learning yet, and the inputs are random, so there is nothing to learn. Section 3.4 adds learning with patterned input."
S6 reflection `background` — Why a sine?
  Say: "Why does the book use a sine-wave current at 25 Hz?" Model answer: "To mimic the summed background of many synchronised inputs (a gamma-band rhythm) and keep the cell partly depolarised, so single synapses can matter."
- **Recap:** I_tot = I_inj + I_syn; depolarised cells are sensitive; synapses modulate spike timing.
- **Quiz:** (1) "The DC part of the injected current keeps the cell…" [hyperpolarised, partly depolarised ✓]. (2) "Why can't the cell learn anything here?" [inputs are random ✓, no spikes].

#### t03_09_stable_integration — Keeping the simulation stable; spike-time interpolation
- **Book:** §3.3.9 (pp. 94–95): eqs 3.18–3.23 (Izhikevich with synaptic input; f(V,U); forward Euler; replace V(t) by V(t+Δt) in the synaptic term; solve: V(t+Δt) = [V + φ(f + I_inj + Σ E_k G_k)]/(1 + φ Σ G_k)); spike-time linear interpolation (eq 3.24); U update with t_spike − t.
- **Objectives:** see forward Euler blow up with large total conductance; apply the semi-implicit fix; interpolate a spike time within a step.
- **Misconception:** "If the method was fine yesterday, it is fine with more synapses." → With large summed conductance, forward Euler on the synaptic term becomes unstable; treating that linear term implicitly makes it unconditionally stable (p. 94–95).
- **Prerequisites:** t03_08, t02_11. **Tier:** needs L-ch3syn (`book.izh2007_cond` (Euler), `book.izh2007_cond_si` (semi-implicit + `t_spike` state)), L-lessonfmt (`engine: julia`, `expected_error`, `probe_at`). **Network:** `fe` and `si` RS cells, each receiving a synaptic conductance input that the learner scales: `drive` regular_input 100 Hz → exp_cond_gen with weight W (nS) into both; dt 1 ms; run 500 ms.

S1 narrative `why_unstable` — Too much conductance
  Say: "A neuron may have 10,000 excitatory synapses. Their total conductance can be huge. Forward Euler then overshoots, back and forth, more each step, until numbers explode."
  Extras: widget `W-stability-1d` (pure UI: dV/dt = −g V, FE vs implicit update for g·Δt from 0.1 to 3; shows divergence above 2).
S2 prediction `predict_blowup` — Which survives?
  Say: "We raise the synaptic weight until the total conductance is 2000 nS, with Δt = 1 ms. Which cell survives: the forward-Euler one or the semi-implicit one?"
  Answer: choice — (a) both, (b) only semi-implicit ✓, (c) neither.
S3 checkpoint `blowup` — Instability
  Sim: setup W such that ΣG ≈ 2000 nS. Check: `fe` → engine `nonfinite_state` (expected error) or vmax(fe) > 1e3; vmax(si,[0,500)) in [−90, 40] (book-gap L-ch3syn acceptance).
  Explain: "The semi-implicit update divides by 1 + φ·ΣG. That denominator only grows with more conductance, so the voltage can never run away."
S4 checkpoint `same_when_moderate` — Same answer when calm
  Sim: W moderate (ΣG ≈ 20 nS). Check: spike_times(fe) = spike_times(si) (same steps) (book p. 95: "identical graphs").
S5 narrative `interpolate` — Between two steps
  Say: "With Δt = 1 ms we only know V before and after the peak was crossed. Draw a straight line between them and find where it crosses V_peak: t_spike = t + Δt·(V_peak − V(t))/(V(t+Δt) − V(t))."
  Extras: widget `W-interp` (drag two points; shows the crossing). Erratum: the printed eq 3.24 omits the factor Δt; with Δt = 1 ms it makes no numerical difference.
S6 checkpoint `t_spike` — Sub-step timing
  Check: probe si.t_spike at its first spike lies within the step [t, t + 1) and differs from the dt 0.01 reference spike by < 0.3 ms (pin).
S7 reflection `stiff` — The general lesson
  Say: "Why is it smart to treat only the dangerous term implicitly?" Model answer: "The synaptic term is linear in V, so the implicit equation is easy to solve; the rest stays explicit and cheap. You get stability without a full implicit solver."
- **Recap:** large ΣG makes FE unstable; semi-implicit V(t+Δt) = [V + φ(f + I + ΣE G)]/(1 + φΣG) is stable; linear interpolation refines spike times.
- **Quiz:** (1) "In the semi-implicit update, more conductance makes the denominator…" [smaller, larger ✓]. (2) "Interpolation estimates…" [the spike time inside a step ✓, the threshold].

#### t03_10_hebb_ltp — Hebb's idea and the discovery of LTP
- **Book:** §3.4 intro (pp. 95–96), §3.4.1 Hebb's postulate and associative learning (Pavlov; quote p. 96–97), §3.4.2 initial discovery (Bliss and Lømo 1973: tetanus 10–20 Hz for 10–15 s, enhancement 30 min–10 h; LTD by ~1 Hz for minutes; eq 3.25 Δw ∝ r_pre·r_post).
- **Objectives:** state Hebb's postulate and its causal reading; describe tetanic LTP and low-frequency LTD protocols; implement Δw ∝ r_pre·r_post and see its runaway problem.
- **Misconception:** "Any activity strengthens a synapse." → In LTP protocols the presynaptic input must drive strong postsynaptic firing; low-frequency activity weakens synapses (LTD) (p. 98).
- **Prerequisites:** t03_07, t01_07. **Tier:** needs L-plasticity (D2 weight probes, D4), L-ch3plast (`book.hebb_rate`), L-host (`protocol` for tetanus), L-lessonfmt (`weight_mean`, `protocol`). **Network:** `pre` bionet.poisson 50 → `post` bionet.lif via (a) bionet.exp_cond_stdp (builtin) for the tetanus experiment, (b) book.hebb_rate for the rate rule; probes weights (D2).

S1 narrative `pavlov` — Learning by association
  Say: "Pavlov's dog learned that a bell meant food. Nothing in a bell predicts food until experience links them. Hebb proposed that such links are stored in synapses."
S2 narrative `hebb_quote` — 'Takes part in firing it'
  Say: "Hebb's key phrase: cell A 'takes part in firing' cell B. The synapse should grow when A helps cause B's spike. Everything needed is available locally, at the synapse."
  Extras: quote ≤ 25 words (p. 96–97) cited.
S3 narrative `bliss_lomo` — The 1973 experiment
  Say: "Bliss and Lømo stimulated a pathway in a rabbit's hippocampus at 10–20 Hz for 10–15 seconds. Afterwards the pathway worked better, for hours. They called it long-term potentiation (LTP)."
  Extras: widget `W-protocol` (timeline: baseline test pulses → tetanus → test pulses; response bar grows).
S4 prediction `predict_tetanus` — High versus low frequency
  Say: "Protocol 1: 100 Hz for 1 s. Protocol 2: 1 Hz for 5 minutes. Which strengthens the synapse?"
  Answer: choice — (a) both, (b) high frequency strengthens, low frequency weakens ✓, (c) neither.
S5 checkpoint `tetanus` — Measure the change
  Sim: `protocol` pre.rate 0.1/ms for 1 s (tetanus) vs separate run 0.001/ms for 300 s; probe w (D2). Check: weight_mean after tetanus > before; weight_mean after low-frequency < before (book-gap L-ch3plast acceptance; pin magnitudes).
S6 narrative `rate_rule` — A first rule
  Say: "Summarise: change ∝ presynaptic rate × postsynaptic rate. Both active → stronger. It is the simplest Hebbian rule."
  Extras: equation card eq 3.25.
S7 checkpoint `runaway` — The rule runs away
  Sim: book.hebb_rate, 2000 ms. Check: weight_mean grows monotonically and hits w_max (pin).
  Explain: "Stronger synapses make the cell fire more, which makes synapses stronger. Without a brake, everything saturates. Later rules add LTD, bounds or a sliding threshold (BCM)."
S8 reflection `local_info` — Local information
  Say: "Why is it important that Hebb's rule uses only information at the synapse?" Model answer: "Each synapse can update itself without a central teacher, which is plausible for billions of synapses working in parallel."
- **Recap:** Hebb: A helps fire B → A→B grows; LTP by tetanus, LTD by low frequency; Δw ∝ r_pre r_post runs away without limits.
- **Quiz:** (1) "LTP was first shown in the…" [cortex, hippocampus ✓, spinal cord]. (2) "The pure rate rule's main problem is…" [too slow, runaway growth ✓].

#### t03_11_plasticity_types — Short-term, long-term and homeostatic plasticity
- **Book:** §3.4.3 (p. 99): short-term facilitation/depression (hundreds of ms), long-term potentiation/depression (hours to months, reconsolidation), homeostatic plasticity (regulates all synapses of a neuron; keeps rates in range); §3.5 Morrison et al. quotes on time scales (p. 108–109).
- **Objectives:** classify plasticity by induction and persistence; explain why local rules need a homeostatic partner.
- **Misconception:** "All plasticity is learning." → Short-term plasticity fades within a second; homeostatic plasticity keeps circuits stable rather than storing memories.
- **Prerequisites:** t03_10 (or t01_07). **Tier:** R0 (reading, widgets, quiz; a short-term-plasticity simulation is `requires: [book.stp_syn]` optional in L-ch3plast). **Network:** N-POIS + builtin STDP (lessons/05 style) for S4 only.

S1 narrative `three_kinds` — Three time scales
  Say: "Synapses change on three time scales. Short-term: for a fraction of a second after a burst. Long-term: hours to months. Homeostatic: slow adjustments that keep a neuron's activity in a healthy range."
  Extras: widget `W-timescales` (log time axis 10 ms–1 year with each kind placed; drag to compare).
S2 narrative `short_term` — Facilitation and depression
  Say: "Some synapses respond more to the second spike of a burst (facilitation), others less (depression, often because ready vesicles run out)."
  Extras: widget `W-stp` (pure UI: Tsodyks–Markram style curve, original, labelled as not from the book).
S3 prediction `predict_homeostasis` — Why a thermostat?
  Say: "Each synapse only sees its own two neurons. What could go wrong if every synapse kept strengthening when both sides are active?"
  Answer: choice — (a) nothing, (b) activity could run away to the maximum ✓, (c) all synapses vanish.
S4 checkpoint `bounds_as_brake` — A simple brake (R0)
  Sim: lessons/05 STDP network. Check: student_a learned weight reaches w_max but not beyond — observed via spike_count(student_a,[2500,3000)) = 20 (lessons.md exact) and narrative note: the hard bound stops growth.
S5 reflection `memory_vs_stability` — Memory or stability?
  Say: "Which kind of plasticity most likely stores your memory of today, and which keeps your neurons from seizing?" Model answer: "Long-term potentiation/depression stores memories; homeostatic plasticity keeps overall activity in range."
- **Recap:** short-term (≤ 1 s), long-term (hours+), homeostatic (stabilising); local rules need a global brake.
- **Quiz:** (1) "Short-term depression is often caused by…" [vesicle depletion ✓, new proteins]. (2) "Homeostatic plasticity acts on…" [one synapse, all synapses of a neuron ✓].

#### t03_12_stdp_rule — Spike-timing-dependent plasticity
- **Book:** §3.4.4 (pp. 99–102): causal reading (pre before post within ~20 ms), Fig 3.8 (window: τ_ltp 14 ms, τ_ltd 34 ms, A_ltp 103%, A_ltd 51%; Froemke and Dan), eq 3.26 (ΔK = Δw·K, multiplicative), eq 3.27 (pair rule), constraint Δw > −1 (never negative K), hard bounds K_min/K_max, w_ji subscript convention (footnote 8).
- **Objectives:** read the STDP window; compute Δw for a given pair timing; explain the multiplicative update and why bounds are needed.
- **Misconception:** "STDP strengthens synapses whose spikes coincide with the output." → Order matters: pre-before-post strengthens, post-before-pre weakens, with a longer, shallower LTD tail.
- **Prerequisites:** t03_10. **Tier:** needs L-plasticity (D2, D4), L-ch3plast (`book.stdp_mult_alpha`), L-lessonfmt (`sweep` with `weight_ratio`), L-host (sweep). **Network:** `pre` single_spike at t0, `post` driven to fire once at t0 + Δt (single_spike → strong exp_cond_gen synapse), plastic synapse pre→post book.stdp_mult_alpha (K0 2, book window parameters); sweep Δt from −100 to +100 ms in 5-ms steps; overlay `fig3_8`.

S1 narrative `causality` — Before or after?
  Say: "If A fires just before B, A may have helped cause B's spike. If A fires just after, it could not have. Many synapses use this: before strengthens, after weakens."
S2 prediction `predict_window` — Read the window
  Say: "Pre fires 10 ms before post. The rule is +103%·e^{−Δt/14 ms}. By what percent does the synapse grow?"
  Answer: numeric 50 ± 3 %.
  Explain: "103 × e^{−10/14} = 103 × 0.49 = 50%."
S3 checkpoint `window_sweep` — The whole curve
  Sim: `sweep` Δt ∈ {−100…100 step 5}, metric weight_ratio − 1 (percent). Check: each point within 2 percentage points of 103·e^{−Δt/14} (Δt > 0) or −51·e^{Δt/34} (Δt < 0) (book-gap L-ch3plast); overlay fig3_8.
S4 prediction `predict_ltd_area` — Which side is bigger?
  Say: "The LTP side is taller; the LTD side is wider. Which has the larger area?"
  Answer: numeric ratio LTD area / LTP area = 1.2 ± 0.1 (51 × 34 = 1734 vs 103 × 14 = 1442).
  Explain: "LTD wins slightly overall. For random timing, synapses drift down; only causal inputs grow. Song et al. needed this (t03_14)."
S5 narrative `multiplicative` — Changing K
  Say: "The book applies the change to the synapse's strength K: K ← K + Δw·K. If Δw ever went below −1, K would turn negative, impossible for a real synapse. So bounds K_min and K_max are added."
S6 challenge `bounded` — Keep it in bounds
  Say: "Pair 20 times at Δt = +5 ms. Choose K_max so the final peak conductance is exactly at the bound."
  Learner: syn K_max (`proj` param) [2..20 step 0.5]. Check: weight after pairing = K_max ± 1% (pin).
S7 reflection `anti_hebb_preview` — Not universal
  Say: "Some synapses use an inverted window. What would that learn?" Model answer: "It would weaken inputs that predict the output and strengthen those that follow, storing a 'negative image' of expected input (anti-Hebbian; p. 108)."
- **Recap:** Δw(Δt) = +A_ltp e^{−Δt/τ_ltp} (pre first), −A_ltd e^{Δt/τ_ltd} (post first); ΔK = Δw·K; bounds keep K in range.
- **Quiz:** (1) "Pre 14 ms before post gives about…" [+103%, +38% ✓, −51%]. (2) "Why must Δw stay above −1 in the multiplicative rule?" [K would become negative ✓, to save time].

#### t03_13_stdp_implementation — Implementing STDP: direct and trace methods
- **Book:** §3.4.5 (pp. 102–106): event-driven rule (LTP at post spikes, LTD at pre spikes), direct method (eqs 3.28–3.29), Fig 3.9 (one α synapse, presynaptic period 29 ms, K0 2 ⇒ G_peak 1.47, LTP steps at post spikes, LTD at pre spikes except the first, discontinuous rise when K changes mid-waveform), trace method (eqs 3.30–3.37, Dirac delta 3.31–3.32, exponential-Euler decay 3.35–3.36).
- **Objectives:** implement STDP as events; explain the trace version with a Dirac-delta increment; verify direct = trace.
- **Misconception:** "STDP needs a memory of all past spike times." → Two decaying traces per synapse carry exactly the needed history (Morrison et al.).
- **Prerequisites:** t03_12, t03_06. **Tier:** needs L-plasticity, L-ch3plast (`book.stdp_mult_direct`, `book.stdp_mult_alpha`), L-lessonfmt (`weight_*`, `trace_rmse`). **Network:** `pre` regular_input period 29 ms → `post` (driven to fire irregularly by a second input); two copies of the plastic synapse, direct and trace; probes K (D2) and post g_e_obs; run 200 ms; overlay `fig3_9`.

S1 narrative `events` — Updates happen at spikes
  Say: "Nothing changes between spikes. When the post cell fires, look back at recent pre spikes and strengthen (LTP). When the pre cell fires, look back at recent post spikes and weaken (LTD)."
S2 prediction `predict_peak` — Starting strength
  Say: "K starts at 2 with τ_α = 2 ms. What is the first conductance peak, K·τ_α/e?"
  Answer: numeric 1.47 ± 0.02.
S3 checkpoint `fig39` — LTP at post, LTD at pre
  Check: vmax(post.g_e_obs,[0,10)) = 1.47 ± 0.01; every upward step of K coincides with a post spike step and every downward step with a pre spike step except the first (metric `weight_steps_aligned`; book-gap L-ch3plast).
  Explain: "Watch K: it rises at post spikes and falls at pre spikes. It can even jump in the middle of a conductance waveform, which real synapses would not do instantly."
S4 narrative `delta` — A spike as an impulse
  Say: "The trace method writes each spike as a Dirac delta: an infinitely tall, infinitely thin pulse with area 1. Its only job is to make the trace jump by A at the spike."
  Extras: widget `W-delta` (narrower and taller rectangles with area 1).
S5 checkpoint `direct_equals_trace` — Same weights
  Check: trace_rmse(K_direct, K_trace) < 1e-9 (book-gap L-ch3plast).
S6 reflection `efficiency` — Which would you use for a million synapses?
  Say: "Why do large simulators prefer the trace method?" Model answer: "It needs two numbers per synapse and constant work per step, instead of storing and scanning recent spike lists."
- **Recap:** LTP at post spikes, LTD at pre spikes; direct (sum over recent pairs) = trace (decay + jump); Dirac delta = unit-area impulse.
- **Quiz:** (1) "In the trace method, the LTP trace jumps when…" [the pre cell fires ✓ (it is read when post fires), the post cell fires]. (2) "∫δ(t)dt = …" [0, 1 ✓, ∞].

#### t03_14_stdp_many_inputs — STDP across a thousand inputs
- **Book:** §3.4.6 (pp. 106–107): Song, Miller and Abbott (2000): 1000 excitatory STDP inputs, 200 inhibitory at 10 Hz, exponential conductances (eq 3.38); balanced excitation, latency reduction, correlation-based modification; LTD area slightly larger; dependence on additive vs multiplicative and bounds; Bayesian links; §3.4.7 broader context (anti-Hebbian STDP, multi-factor plasticity; Feldman and Markram quotes).
- **Objectives:** see a neuron with STDP inputs settle into a balanced, irregular regime; see the output rate become insensitive to input rate; (with L-ch3plast) see correlated inputs win and latency shrink.
- **Misconception:** "With learning, synapses all grow until the cell fires flat out." → With bounded STDP whose LTD area exceeds LTP, total excitation settles just below threshold and the cell fires irregularly (balanced excitation).
- **Prerequisites:** t03_12, t02_12. **Tier:** R0j for S1–S5 (builtin STDP runs on Julia and bionet-ref; the long run is slow on the practice engine, so `engine: julia` is preferred; weights invisible until D2), S6–S7 need L-ch3plast + L-stoch (`book.poisson_corr`, latency input with `idx`). **Network:** two independent columns `col_10` and `col_20`: each `post` (bionet.lif) receives `exc` (bionet.poisson 1000, rate 0.01 or 0.02/ms) via bionet.exp_cond_stdp (initial w 0.15 nS (= 0.012 of leak conductance 12.5 nS), w_max 0.1875 nS (Song: 0.015 g_leak), a_plus 0.005·w_max, a_minus 1.05·a_plus, τ 20/20 ms) and `inh` (bionet.poisson 200, 0.01/ms) via exp_cond e_rev −70 0.625 nS; run 300 s. **Parameters must be calibrated by the executor** so that S3–S4 hold (Song's values translated to BioNet's conductance units; adjust w_max first).

S1 narrative `experiment` — One cell, a thousand learning inputs
  Say: "Song and colleagues gave one model neuron 1000 excitatory inputs that learn by STDP, plus 200 fixed inhibitory ones. Then they asked: where do the weights end up?"
S2 prediction `predict_rate_double` — Double the input rate
  Say: "Column 2's inputs fire twice as fast as column 1's (20 vs 10 Hz). After learning, will column 2's neuron fire about twice as fast?"
  Answer: choice — (a) yes, twice, (b) not much faster ✓, (c) slower.
S3 checkpoint `balanced` — Balanced excitation
  Check: mean_rate(col_10.post,[250000,300000)) in [5,20]; mean_rate(col_20.post,[250000,300000)) in [5,20]; ratio col_20/col_10 < 1.6 (L-lessonfmt ratio condition; pin); isi_cv(col_10.post,[250000,300000)) ≥ 0.7 (pin).
  Explain: "STDP pulled the total excitation back to just below threshold in both. The cell fires irregularly, on the positive fluctuations of its input."
S4 checkpoint `bimodal` — Weights split `requires: [D2 weight probes]`
  Check: fraction of weights within 10% of a bound ≥ 0.7 (metric `weight_frac_near_bounds`; book-gap L-ch3plast).
  Watch: weight histogram instrument.
S5 narrative `why_balanced` — Why it works
  Say: "Two ingredients: hard bounds on each weight, and slightly more LTD than LTP. Random timing then weakens synapses on average, until only fluctuations fire the cell."
S6 checkpoint `correlation` — Correlated inputs win `requires: [book.poisson_corr, D2]`
  Sim: half of exc replaced by a correlated group (copy probability c 0.2). Check: mean weight of correlated group ≥ 2 × uncorrelated (book-gap L-ch3plast).
S7 checkpoint `latency` — Learning to be early `requires: [book.latency_volley (L-ch3plast), D2]`
  Sim: repeated volleys where input i fires at latency ∝ idx. Check: post first-spike latency drops ≥ 30% over 200 volleys (book-gap).
S8 narrative `broader` — Beyond pairs
  Say: "Real plasticity also depends on firing rates, nearby synapses and dendritic voltage. Some synapses even invert the window. STDP is one important ingredient, not the whole story."
S9 reflection `competition` — Competition
  Say: "Explain in two sentences how STDP makes inputs compete." Model answer: "Inputs that fire just before the output get stronger and make the output fire earlier, which leaves other inputs arriving after it and weakens them. Correlated groups help fire the cell together and win over independent inputs."
- **Recap:** bounded STDP with LTD > LTP self-balances; output rate nearly independent of input rate; correlation and latency competition.
- **Quiz:** (1) "Balanced excitation means the mean input sits…" [far above threshold, just below threshold ✓]. (2) "Which inputs win under STDP?" [the most active, the correlated or earliest ✓].

#### t03_15_nmda_plasticity — NMDA receptors: the coincidence detector
- **Book:** §3.5 (pp. 108–111): time scales (Morrison quotes); NMDA channel needs glutamate *and* depolarisation (Mg²⁺ block), Ca²⁺ influx triggers plasticity; Hebbian reading; back-propagating AP (BPAP) as acknowledgement; induction vs expression; early vs late LTP (protein synthesis, days); postsynaptic density with ~20 NMDA and 10–50 AMPA receptors.
- **Objectives:** explain the NMDA AND-gate; trace the chain AMPA depolarisation → Mg²⁺ unblock → Ca²⁺ → plasticity; distinguish early and late LTP.
- **Misconception:** "NMDA receptors open whenever glutamate arrives." → They also need the membrane to be depolarised to expel Mg²⁺; they detect coincidence of pre- and postsynaptic activity (p. 109–110).
- **Prerequisites:** t03_10. **Tier:** needs L-ch3syn (optional `book.nmda_cond` with neuron-side Mg²⁺ block), L-lessonfmt (`engine: julia`); S1–S3, S6 run as reading + widget without it. **Network:** `pre` single_spike → `post` book.lif_cond with AMPA (alpha_cond) + NMDA (nmda_cond, slow), `post_dep` same but held depolarised (i_e) ; run 200 ms.

S1 narrative `and_gate` — Two keys for one lock
  Say: "The NMDA channel needs glutamate to bind. But at rest a magnesium ion plugs its pore. Only if the membrane is already depolarised does the plug pop out. Two conditions: an AND gate."
  Extras: widget `W-mg-block` (pure UI: Mg²⁺ unblock curve B(V) = 1/(1 + [Mg]/3.57·e^{−0.062V}) (Jahr and Stevens, original attribution), slider V).
S2 narrative `calcium` — Calcium is the signal
  Say: "When the NMDA channel opens, calcium enters too. Calcium starts the chemical chain that changes the synapse."
S3 prediction `predict_nmda` — Will NMDA pass current?
  Say: "Glutamate arrives at a cell resting at −65 mV, and at a twin held at −30 mV. Where does the NMDA current flow?"
  Answer: choice — (a) both, (b) mostly in the depolarised twin ✓, (c) neither.
S4 checkpoint `coincidence` — The AND gate in action `requires: [book.nmda_cond]`
  Check: the slow NMDA component of the PSP (vmax over [30,100) after the AMPA peak) is ≥ 3× larger in post_dep than in post (pin).
S5 narrative `bpap` — A message back up the dendrite
  Say: "When the cell fires, the spike also travels back into the dendrites. This back-propagating action potential tells each synapse 'we fired' and helps unblock its NMDA channels."
S6 narrative `early_late` — Early and late LTP
  Say: "Early LTP happens at once but fades within an hour. Late LTP needs new proteins made in the cell body and shipped back. That can take days. Mostly it adds AMPA receptors to the synapse."
S7 reflection `hebbian_detector` — Why Hebbian?
  Say: "Explain why the NMDA receptor is called a Hebbian coincidence detector." Model answer: "Glutamate signals that the presynaptic cell fired; depolarisation signals that the postsynaptic cell is active; the channel opens and admits calcium only when both happen together."
- **Recap:** NMDA = glutamate AND depolarisation; Ca²⁺ triggers plasticity; BPAP acknowledges firing; early vs late LTP.
- **Quiz:** (1) "At rest the NMDA pore is blocked by…" [Na⁺, Mg²⁺ ✓, Ca²⁺]. (2) "Late LTP needs…" [new proteins ✓, only calcium].

#### t03_16_quantal_release — Unreliable synapses and quantal release
- **Book:** §3.6 (pp. 111–113): Fig 3.10 (four recorded PSPs, Mason et al.: variable amplitude, noisy), unreliability as resource; release probability 0.1–0.9 per vesicle; §3.6.1 (pp. 113–114): binomial model (coins), Fig 3.11 (N = 10, p = 0.5 and 0.2; P(0 | 0.2) ≈ 0.1; P(5 | 0.2) = 0.026), reliable synapses (neuromuscular junction 100–1000 active zones; calyx of Held ≈ 1000), CNS synapses ≈ 1 active zone; §3.10.1 appendix: random variables, binomial (eq 3.42–3.43; mean Np, variance Np(1 − p)), Poisson (eq 3.44), Gaussian (eq 3.45).
- **Objectives:** model release at N sites as N coin flips; compute binomial probabilities; see variability shrink with N; know the Poisson and Gaussian limits.
- **Misconception:** "Every presynaptic spike reliably releases transmitter." → Most CNS synapses have one active zone with release probability often below 0.5; many spikes release nothing (p. 114).
- **Prerequisites:** t03_05. **Tier:** needs L-stoch (`book.quantal_syn`), L-instruments (histogram), L-lessonfmt (`engine: julia`, histogram metrics). S2–S4 widget-only parts run with L-tutorial-ui. **Network:** `pre` regular_input 10 Hz → `post` book.lif_cond via book.quantal_syn (N, p, K per quantum); probes release count state; run 1000 s (10⁴ events).

S1 narrative `variable_psps` — Same spike, different response
  Say: "Recordings from one synapse show different responses to identical spikes. Sometimes big, sometimes small, sometimes nothing. Most of this comes from how much transmitter is released."
  Extras: reading card for Fig 3.10 (p. 112; recordings by Mason et al., cited, not copied).
S2 narrative `coins` — Ten coins
  Say: "Toss ten coins: how many heads? Each active zone is like a coin: it releases one vesicle (heads) or not (tails). The binomial distribution gives the chance of each count."
  Extras: widget `W-binomial` (sliders N, p; bars of P(k) = C(N,k)p^k(1−p)^{N−k}; mean Np, variance Np(1 − p); toggles to overlay the Poisson λ = Np and Gaussian approximations; reproduces Fig 3.11).
S3 prediction `predict_zero` — Silent responses
  Say: "Ten active zones, each releases with probability 0.2. How often does a spike release nothing at all?"
  Answer: numeric 0.107 ± 0.01.
  Explain: "P(0) = 0.8¹⁰ = 0.107: about one spike in ten is ignored. (The book rounds this to 0.1.)"
S4 prediction `predict_five` — Five at once
  Say: "With the same synapse, how likely is it that 5 vesicles open together?"
  Answer: numeric 0.026 ± 0.003.
S5 checkpoint `simulated_release` — Simulate 10,000 spikes `requires: [book.quantal_syn]`
  Check: release-count histogram matches Bin(10, 0.2): χ² p > 0.01; P̂(0) = 0.107 ± 0.01; P̂(5) = 0.026 ± 0.005 (book-gap L-stoch).
  Watch: histogram + overlay of the binomial bars.
S6 manipulation `reliable_synapse` — A reliable synapse
  Say: "Make the synapse like the calyx of Held: N = 1000, p = 0.2. Look at the spread."
  Learner: syn N [1..1000], p [0.05..0.95] (`proj`). Check: coefficient of variation of the count < 0.07 (theory √((1−p)/(Np)) = 0.063) (pin).
S7 narrative `why_unreliable` — Noise as a feature
  Say: "Why tolerate unreliability? Noise can act as a built-in random number generator for search and sampling. And a synapse can be weakened by releasing less often, not just less."
S8 reflection `redundancy` — Living with one active zone
  Say: "Most cortical synapses have one active zone. How can the brain work reliably with such synapses?" Model answer: "Through redundancy: many synapses and neurons carry the same signal, so the average over a population is reliable even when single synapses are not."
- **Recap:** release at N sites ~ Bin(N, p); P(0) = (1−p)^N; mean Np; variance Np(1−p); more sites → more reliable.
- **Quiz:** (1) "N = 10, p = 0.5: mean quanta released…" [2, 5 ✓, 10]. (2) "A typical CNS synapse has about…" [1 active zone ✓, 1000].

#### t03_17_efficacy_sites — Synaptic efficacy and where learning can happen
- **Book:** §3.7 (p. 114): efficacy E = N·s·K (eq 3.39); §3.8 (p. 115): possible sites (release probability, number of active zones, reuptake, inserted channels, newly synthesised channels; none changes the sign); §3.8.1 revised equivalent circuit (unfinished in the draft); §3.9 annotated bibliography (Frontiers special issues; Markram et al. 2011).
- **Objectives:** compute mean efficacy from N, s, K; list the presynaptic and postsynaptic sites where efficacy can change.
- **Misconception:** "Learning can only change how big a synapse's effect is per vesicle." → It can change release probability or the number of release sites too; all three set E = N·s·K.
- **Prerequisites:** t03_16. **Tier:** needs L-stoch (`book.quantal_syn`); S1, S4–S6 run without it. **Network:** as t03_16.

S1 narrative `efficacy` — Three numbers
  Say: "On average, a synapse's effect is E = N·s·K: number of release sites × release probability × the response to one vesicle."
  Extras: widget `W-efficacy` (three sliders, E bar, and which biological change each slider represents).
S2 prediction `predict_E` — Compute it
  Say: "N = 10, s = 0.2, one vesicle gives a 0.4 mV PSP. What is the mean PSP?"
  Answer: numeric 0.8 ± 0.05 mV.
S3 checkpoint `mean_response` — Check by simulation `requires: [book.quantal_syn]`
  Check: mean response over 10⁴ spikes = N·p·K ± 2% (book-gap L-stoch).
S4 narrative `sites` — Where can learning act?
  Say: "Change the release probability. Change the number of active zones. Change transmitter clean-up. Insert stored channels. Build new channels. None of these flips a synapse's sign."
S5 narrative `unfinished` — An unfinished page
  Say: "The book's draft stops before drawing its revised circuit (p. 115). Here is one possibility: the conductance box gains a 'quantal' generator controlled by N and s."
  Extras: original drawing labelled "BioNet's sketch, not from the book".
S6 reflection `two_ways_weaker` — Two ways to weaken
  Say: "Give two different biological ways to halve a synapse's efficacy." Model answer: "Halve the release probability (presynaptic), or halve the number of postsynaptic AMPA channels so each vesicle has half the effect (postsynaptic)."
- **Recap:** E = N·s·K; pre sites (s, N, reuptake) and post sites (channels); sign never changes.
- **Quiz:** (1) "Doubling N doubles…" [E ✓, the sign]. (2) "Which is a postsynaptic change?" [release probability, inserting AMPA channels ✓].

---

## 5. Lesson scripts, Unit 4 — Conductance Models of Spiking Neurons (Chapter 4, pp. 119–143)
Unit goal: explain the action potential from ion gradients and voltage-gated channels; read and simulate the Hodgkin-Huxley (HH) equations; measure rheobase and the type II f-I curve. The existing `bionet.hh` uses the same constants as the book's Table 4.2 (100 pF patch; 1 µA/cm² = 100 pA) with RK4 at dt ≤ 0.05 ms, so most of the unit is `R0j`. Book-faithful numerics (staggered exponential Euler, Figs 4.8–4.11) need L-ch4's `book.hh_book`.

All HH numbers marked (sim) come from the RK4 port of `components/hh.bn` at dt 0.025 ms: rest −65.0 mV; 200 pA: no spike (steady ≈ −60.0); 230 pA: 1 spike at 7.25 ms; 600 pA: 2 spikes; 620 pA: 3 spikes then rest; 630 pA: sustained, 52.5 Hz; 700 pA: 58.75 Hz; 1000 pA: 68.75 Hz; 1890 pA: 85 Hz; peaks 34.5–41.2 mV. These match the book-scheme references in book-gap B (2.3 µA/cm² → 1 spike at 7.24 ms; 6.3 → sustained ≈ 52 Hz; 18.9 → ≈ 85 Hz). All must be pinned on Julia.

#### t04_01_patch_model — From circuits to a patch of membrane
- **Book:** §4.1 (p. 119), §4.2 equivalent neural circuits (pp. 119–120): compartments, isopotential patch, conductance models are biophysically grounded, compromise between IF and detailed models.
- **Objectives:** explain "isopotential compartment"; contrast an IF neuron (threshold rule) with a conductance model (spike from channels); see that the HH patch rests stably at −65 mV.
- **Misconception:** "A model neuron needs a threshold rule to spike." → In conductance models there is no threshold rule; the spike emerges from voltage-gated channels.
- **Prerequisites:** t02_09. **Tier:** R0j. **Network:** N-HH `patch` i_e 0; run 50 ms.

S1 narrative `idealized_vs_conductance` — Two styles of model
  Say: "The IF neuron fakes the spike with a rule: threshold, then reset. A conductance model builds the spike from ion channels that open and close. Every part has a biological meaning."
S2 narrative `compartment` — A small patch
  Say: "Here we model one small patch of membrane and assume the voltage is the same everywhere inside it. That is an isopotential compartment. Chapters 5 and 6 connect many of them."
S3 prediction `predict_rest` — Left alone
  Say: "We start the patch at −65 mV with no input. What will its voltage do?"
  Answer: choice — (a) stay at −65 mV ✓, (b) drift to 0, (c) fire.
S4 checkpoint `rest` — Stable rest
  Check: vmax(patch,[0,50)) in [−65.05, −64.95]; spike_count(patch,[0,50)) = 0 (sim −64.996).
S5 narrative `no_threshold` — Where is the threshold?
  Say: "Look at the component: there is no threshold parameter that triggers a spike. BioNet only counts a spike when the voltage rises through 0 mV, for the raster."
  Watch: docs panel for `bionet.hh` (v_detect, v_rearm explained).
S6 reflection `tradeoff` — Why not always use HH?
  Say: "If HH is more realistic, why did we spend Chapter 2 on IF?" Model answer: "IF is far cheaper and easier to analyse; HH explains the mechanism but costs about 100–200 times more computation per neuron."
- **Recap:** compartment = isopotential patch; conductance models spike without a rule; HH rests at −65 mV.
- **Quiz:** (1) "Isopotential means…" [same voltage throughout ✓, no voltage]. (2) "In HH, the spike comes from…" [a threshold rule, voltage-gated channels ✓].

#### t04_02_resting_nernst — Why there is a resting potential: the Nernst equation
- **Book:** §4.3 (p. 120), §4.3.1 resting potential (pp. 121–123; Figs 4.1–4.2: diffusion and drift, selective permeability, dynamic equilibrium), §4.3.2 Nernst equation (eqs 4.2–4.5, Table 4.1: E_Na 55.2 mV, E_K −75.9 mV at 20 °C), §4.7.2 background (molarity, Avogadro, Faraday, gas constant; p. 143).
- **Objectives:** explain how diffusion and drift balance; compute a Nernst potential; explain why rest is near E_K; see the resting voltage move when E_K changes.
- **Misconception:** "The resting potential exists because the cell pumps charge out all the time." → It arises because the membrane at rest is mostly permeable to K⁺, whose concentration gradient sets E_K; pumps maintain the gradients, they do not directly set the voltage (p. 125).
- **Prerequisites:** t04_01. **Tier:** R0j (S5 `requires: [book.nernst]` L-ch4). **Network:** N-HH three pops `p_77` (e_k −77), `p_90` (e_k −90), `p_60` (e_k −60), i_e 0; run 300 ms.

S1 narrative `diffusion_drift` — Two forces
  Say: "Salt water on both sides, more on the left. The wall lets only sodium through. Sodium drifts right, down its gradient. Charge builds up and pulls it back. When the two pulls balance, a steady voltage remains."
  Extras: widget `W-diffusion` (pure UI particle animation of Fig 4.2, original; counts per side and the resulting voltage).
S2 narrative `nernst` — The Nernst equation
  Say: "The balancing voltage is E = (RT/zF)·ln(c_out/c_in). Only the ratio of concentrations matters, and its logarithm."
  Extras: widget `W-nernst` (sliders T, z, c_out, c_in; shows E; presets Na⁺ 440/50 and K⁺ 20/400 mM).
S3 prediction `predict_ek` — Potassium's battery
  Say: "Potassium is 400 mM inside and 20 mM outside the squid axon. At 20 °C (293 K), RT/F ≈ 25.4 mV. What is E_K?"
  Answer: numeric −76 ± 2 mV.
  Explain: "25.4 × ln(20/400) = 25.4 × (−3.0) = −75.9 mV. Erratum: the book's sentence says −80 mV, but its own calculation gives −75.9 mV."
S4 prediction `predict_ena` — Sodium's battery
  Say: "Sodium is 50 mM inside, 440 mM outside. What is E_Na?"
  Answer: numeric 55 ± 2 mV.
S5 checkpoint `nernst_component` — Nernst in a component `requires: [book.nernst]`
  Check: probe_at(nernst.e_na, 0) = 55.2 ± 0.1; probe_at(nernst.e_k, 0) = −75.9 ± 0.1 (book-gap L-ch4).
S6 prediction `predict_rest_shift` — Change E_K
  Say: "At rest the patch is mostly permeable to potassium. If E_K moves from −77 to −90 mV, where does the resting voltage go?"
  Answer: choice — (a) down a few mV ✓, (b) down 13 mV, (c) unchanged.
S7 checkpoint `rest_vs_ek` — Rest follows E_K, partly
  Check: vmax(p_77,[200,300)) in [−65.05,−64.95]; vmax(p_90,[200,300)) = −67.85 ± 0.1 (sim); spike_count(p_60,[0,300)) ≥ 15 (sim 21: raising E_K to −60 mV makes the patch fire on its own).
  Explain: "Rest moved by 2.9 mV, not 13: sodium and leak channels also pull. Raising E_K, as when blood potassium is too high, depolarises cells until they fire spontaneously."
S8 narrative `pump` — The pump's job
  Say: "The sodium-potassium pump uses energy to keep the concentrations different. About half a neuron's energy goes into this. Without the pump, the batteries would slowly run down."
S9 reflection `log_ratio` — Why a logarithm?
  Say: "What happens to E if the concentrations are equal on both sides?" Model answer: "ln(1) = 0, so E = 0 mV: no gradient, no battery."
- **Recap:** diffusion vs drift → equilibrium potential; E = (RT/zF) ln(c_out/c_in); E_Na ≈ +55, E_K ≈ −76 mV; rest near E_K; pumps maintain gradients.
- **Quiz:** (1) "Doubling both concentrations changes E by…" [a lot, nothing ✓]. (2) "Rest is close to E_K because at rest…" [K⁺ permeability dominates ✓, Na⁺ dominates].

#### t04_03_ap_story — The action potential, qualitatively
- **Book:** §4.3.3 (pp. 124–127): depolarisation/hyperpolarisation, inward/outward; voltage clamp; Fig 4.3 (increasing current pulses; RC behaviour below threshold); positive feedback of Na⁺ channels; Na⁺ inactivation (absolute refractory period); slow K⁺ channels, after-hyperpolarisation, relative refractory period; Fig 4.4 (G_Na and G_K time courses; AP from a 0.5-ms pulse; width ≈ 2 ms at 6.3 °C, ≈ 1 ms at 18.5 °C); Table 4.2 reversal values at 6.3 °C.
- **Objectives:** tell the AP as a story of feedback (Na⁺ up), shut-off (Na⁺ inactivation) and recovery (K⁺); see sub-threshold RC behaviour vs all-or-none firing; identify the after-hyperpolarisation.
- **Misconception:** "Sodium flows in, and then the same channels push it back out." → Na⁺ channels inactivate; separate, slower K⁺ channels carry the repolarising outward current (p. 126–127).
- **Prerequisites:** t04_02. **Tier:** R0j (S6 `requires: [stim_step]` for a 10-nA, 0.1-ms pulse; L-stim). **Network:** N-HH pops `p200`, `p230`, `p700` (i_e 200, 230, 700); probes v, m, h, n; run 100 ms.

S1 narrative `terms` — Words for directions
  Say: "Depolarise means move the voltage up, toward zero. Hyperpolarise means move it down. Current that depolarises is called inward."
S2 prediction `predict_steps` — Three pushes
  Say: "Three patches get 200, 230 and 700 pA. How many spikes does each fire in 100 ms?"
  Answer: choice — (a) 0 / 1 / several ✓, (b) 1 / 2 / 3, (c) 0 / 0 / 1.
S3 checkpoint `threshold_like` — Below and above
  Check: spike_count(p200,[0,100)) = 0; vmax(p200,[30,100)) in [−60.3,−59.7] (sim −60.0); spike_count(p230,[0,100)) = 1; first_spike_time(p230,[0,100)) = 7.25 ± 0.3; spike_count(p700,[0,100)) = 6 ± 1 (sim).
  Explain: "Below threshold the membrane charges like an RC circuit. Just above, one full spike appears. Stronger input gives a train."
S4 narrative `feedback` — Positive feedback
  Say: "Sodium channels open when the voltage rises. Sodium rushes in and raises the voltage more, opening more channels. This runaway is the upstroke."
S5 checkpoint `gate_order` — Who moves first?
  Sim: p700, instruments trace of m, h, n (zoom first spike). Check: t_of_max(p700.m,[0,6)) < t_of_max(p700.n,[0,8)); t_of_min(p700.h,[0,8)) > t_of_max(p700.m,[0,6)) (new metrics; pin).
  Explain: "m (sodium activation) jumps first. Then h shuts the sodium channels, and n slowly opens potassium channels."
S6 checkpoint `single_pulse` — One brief kick `requires: [stim_step]`
  Say: "The book starts its spike with a short, strong pulse: 100 µA/cm² for 0.1 ms, which is 10 nA on our patch."
  Sim: electrode stim_step w 10000 pA, t_on 0.5, t_off 0.6; run 25 ms; overlay `fig4_4b`. Check: spike_count(patch,[0,25)) = 1; vmax(patch,[0,25)) in [35,45]; vmin after the spike in [−78,−70] (after-hyperpolarisation; `v_min`) (pin).
S7 narrative `refractory` — Absolute and relative
  Say: "Right after a spike the sodium channels are inactivated: no new spike is possible (absolute refractory period). Then potassium channels are still open, so a new spike needs extra push (relative refractory period)."
  Extras: widget `W-paired-pulse` linked to example `book_ch04_refractory_pairs` (L-ch4; `requires`).
S8 reflection `temperature` — Hot and cold squid
  Say: "The book says the spike is about 2 ms wide at 6.3 °C and about 1 ms at 18.5 °C. Why would temperature matter?" Model answer: "Channel gating is a chemical reaction; warmer reactions are faster (about 3× per 10 °C), so gates open and close faster and the spike is shorter."
- **Recap:** upstroke = Na⁺ positive feedback; downstroke = Na⁺ inactivation + K⁺ activation; AHP from slow K⁺; refractory periods from h and n.
- **Quiz:** (1) "Which gate opens first in a spike?" [n, m ✓, h]. (2) "The after-hyperpolarisation is caused by…" [Na⁺ channels, slow-closing K⁺ channels ✓].

#### t04_04_hh_circuit — The Hodgkin-Huxley circuit and its gates
- **Book:** §4.3.4 (pp. 128–133): Fig 4.5 (five parallel branches), eqs 4.6–4.7 (absolute and specific forms), Table 4.2 constants (c_m 1 µF/cm², g_Na 120, g_K 36, g_leak 0.3 mS/cm², E_Na 50, E_K −77, E_leak −54.387 mV, r_m 3.34 kΩ·cm², r_L 100 Ω·cm), specific quantities, ≈330 Na⁺ channels/µm²; eq 4.8 (G = Ḡ·p), gating particles m³h and n⁴ (eqs 4.9–4.10), first-order kinetics (eqs 4.11–4.13), V′ = V − V_r (eq 4.12), α and β rates (eqs 4.14–4.15), Q10 ≈ 3 and φ = 3.82 at 18.5 °C (footnote 12), general m^a h^b form (eq 4.16), phenomenological status.
- **Objectives:** read the membrane equation; explain specific (per-area) units and the 100 pF patch scaling; explain m³h and n⁴ as independent gates; see what removing or changing a conductance does.
- **Misconception:** "The m, h and n gates are real protein parts that were measured." → They are fitted, hypothetical particles; real channel subunits do not map one-to-one onto them (p. 133).
- **Prerequisites:** t04_03. **Tier:** R0j. **Network:** N-HH pops `normal` (i_e 700), `no_na` (g_na 0, i_e 1000), `half_k` (g_k 1800, i_e 700), `double_k` (g_k 7200, i_e 700); run 300 ms.

S1 narrative `five_branches` — Five branches in parallel
  Say: "The HH circuit has a capacitor and three conductance branches (sodium, potassium, leak), each with its own battery, plus the input current. The sodium and potassium resistors are variable."
  Extras: original drawing of Fig 4.5 with hover labels; equation card eq 4.6 with explain bindings to `bionet.hh` params.
S2 narrative `per_area` — Per square centimetre
  Say: "The book gives values per cm² of membrane: 1 µF/cm², 120 mS/cm² for sodium. Multiply by area to get a real cell. BioNet's patch is 0.01 mm², so 1 µA/cm² becomes 100 pA."
  Extras: widget `W-units` area converter.
S3 narrative `gates` — Gates that open and close
  Say: "A sodium channel opens only if three m gates and one h gate are open: probability m³·h. A potassium channel needs four n gates: n⁴. Each gate flips with voltage-dependent rates α (open) and β (close)."
  Extras: widget `W-gate` (pure UI: one channel with 4 gates flickering stochastically; the open fraction of 1000 channels approaches m³h).
S4 prediction `predict_no_na` — No sodium channels
  Say: "We remove all sodium channels (g_Na = 0) and inject a strong 1000 pA. What happens?"
  Answer: choice — (a) bigger spikes, (b) no spikes, just a steady rise ✓, (c) spikes but slower.
S5 checkpoint `no_na` — No sodium, no spike
  Check: spike_count(no_na,[0,300)) = 0; vmax(no_na,[0,300)) in [−58,−56] (sim −56.9 overshoot, settles −61.0).
S6 prediction `predict_k_change` — Half and double potassium
  Say: "With 700 pA, the normal patch fires about 59 Hz. What if we halve the potassium conductance? Double it?"
  Answer: choice — (a) half: faster and taller spikes; double: silent ✓, (b) both faster, (c) no change.
S7 checkpoint `k_effects` — Potassium sets the pace
  Check: spike_count(normal,[0,300)) = 17 ± 2 (pin; ≈ 58.75 Hz); spike_count(half_k,[0,300)) = 24 ± 2 and vmax(half_k) in [43,46] (sim 24, 44.5 mV); spike_count(double_k,[0,300)) = 0 (sim).
  Explain: "Less potassium means weaker repolarisation: spikes come faster and peak higher. Doubling it holds the patch down so 700 pA is no longer enough."
S8 narrative `fitted` — Fitted, not seen
  Say: "Hodgkin and Huxley found these equations in 1952, long before anyone saw a channel protein. The gates are a brilliant fit to data, not a picture of the molecule."
S9 reflection `q10` — Speeding up the gates
  Say: "To simulate at 18.5 °C instead of 6.3 °C, the book multiplies every α and β by 3.82. Why that number?" Model answer: "With Q10 ≈ 3, rates triple per 10 °C; 12.2 °C warmer gives 3^{1.22} ≈ 3.82."
- **Recap:** c_m V̇ = I − g_Na m³h(V − E_Na) − g_K n⁴(V − E_K) − g_L(V − E_L); gates follow α/β kinetics; Na⁺ needed for spikes; K⁺ sets recovery.
- **Quiz:** (1) "The sodium open probability is…" [m⁴, m³h ✓, n⁴]. (2) "1 µA/cm² on BioNet's patch is…" [1 pA, 100 pA ✓, 1 nA].

#### t04_05_gating_curves — Steady states and time constants of the gates
- **Book:** §4.3.5 first part (pp. 133–135): simple linear form for each equation (eq 4.17), σ₁ and σ₂ (eqs 4.18–4.19), steady-state forms τ_v V̇ = V∞ − V (eqs 4.20–4.22), gate steady states and time constants x∞ = α/(α + β), τ_x = 1/(α + β) (eqs 4.23–4.25), Fig 4.6 (m∞, h∞, n∞ and τ_m, τ_h, τ_n vs V′); §4.3.6 (pp. 135–137): Fig 4.7 equation-flow diagram (nonlinear feedback of four coupled ODEs).
- **Objectives:** compute x∞ and τ_x from α and β; read Fig 4.6 (m fast, h and n slow); explain why fast m and slow h make a pulse; trace the feedback loop in Fig 4.7.
- **Misconception:** "All gates react equally fast." → τ_m is about 0.1–0.5 ms, while τ_h and τ_n are several ms; this speed difference is what makes the spike (p. 135).
- **Prerequisites:** t04_04. **Tier:** needs L-harness (`bionet-analysis` IR evaluator for rate functions), L-tutorial-ui (`W-rates` widget); S6 `requires: [book.hh_vclamp]` (L-ch4). **Network:** none for S1–S5; S6: book.hh_vclamp at commanded V.

S1 narrative `steady_form` — Every gate is an RC circuit
  Say: "Hold the voltage fixed and each gate obeys the same simple law as an RC circuit: it relaxes toward a steady value x∞ with time constant τ_x."
  Extras: equation cards eqs 4.23–4.25.
S2 prediction `predict_minf_rest` — At rest
  Say: "At rest (V′ = 0) the rates for m are α_m ≈ 0.22 and β_m = 4 per ms. What fraction of m gates is open, α/(α + β)?"
  Answer: numeric 0.053 ± 0.005.
  Explain: "0.22/4.22 ≈ 0.053, the value BioNet's hh starts from."
S3 narrative `fig46` — Read the curves
  Say: "Drag the voltage slider. m∞ rises steeply with depolarisation; h∞ falls; n∞ rises more gently. And τ_m is tiny: m follows the voltage almost at once."
  Extras: widget `W-rates` (from the `bionet.hh` IR via the L-harness evaluator: plots α, β, x∞, τ_x vs V; V′ axis option to match Fig 4.6; overlay `fig4_6a/b`).
S4 prediction `predict_fast_slow` — Fastest gate
  Say: "At V′ = 20 mV, which time constant is smallest?"
  Answer: choice — (a) τ_m ✓, (b) τ_h, (c) τ_n.
S5 narrative `flow` — The feedback loop
  Say: "Voltage sets the rates. Rates set the gates. Gates set the conductances. Conductances (σ₁ and σ₂) set where the voltage goes and how fast. Round and round: a nonlinear feedback system."
  Extras: widget `W-flow` (Fig 4.7 re-drawn as an interactive graph; hovering a node shows its equation; optional L-instruments equation-flow view).
S6 checkpoint `vclamp_points` — Measure x∞ by clamping `requires: [book.hh_vclamp]`
  Sim: `sweep` command voltage −80…+40 mV; metric probe_at(m, 50 ms) etc. Check: values equal α/(α + β) from the evaluator ± 0.001 (pin).
S7 reflection `why_pulse` — Why a pulse, not a step?
  Say: "Using the time constants, explain why the sodium current turns on and then off by itself." Model answer: "m opens within a fraction of a millisecond, h closes over a few ms; the product m³h first rises then falls, giving a transient sodium current."
- **Recap:** x∞ = α/(α + β), τ_x = 1/(α + β); m fast, h and n slow; Fig 4.7: four coupled equations in a feedback loop.
- **Quiz:** (1) "τ_x = …" [α + β, 1/(α + β) ✓, α/β]. (2) "h∞ at strong depolarisation is…" [near 1, near 0 ✓].

#### t04_06_hh_numerics — Simulating HH step by step
- **Book:** §4.3.5 (pp. 133–135: exponential Euler for every equation), §4.4 (pp. 137–140): pseudocode Figs 4.8–4.9 (updateRates with L'Hôpital limits at V′ = 25 and 10 mV, initParticles, updatePart, updateConduct, updateV, staggered half-step updates for O(Δt²) accuracy, Δt 0.02 ms, T 25 ms, pulse 100 µA/cm² for 0.1 ms, original HH shifted zero), §4.7.1 (pp. 141–143): MATLAB reference implementation Figs 4.11–4.12.
- **Objectives:** explain the update order and the staggered (leapfrog) scheme; handle the 0/0 points; compare the book's scheme with BioNet's RK4 on the same input.
- **Misconception:** "There is one correct way to simulate HH." → Different integrators (staggered exponential Euler, RK4) give nearly the same spikes; what matters is stability and accuracy at the chosen step.
- **Prerequisites:** t04_05, t02_08. **Tier:** needs L-ch4 (`book.hh_book`), L-stim (pulse), L-instruments (overlay, difference trace), L-lessonfmt (`trace_rmse`). **Network:** `book` book.hh_book (dt 0.02, φ = 1) and `rk4` bionet.hh, both receiving stim_step 10 nA from 0.5 to 0.6 ms; run 25 ms; dt 0.02 (≤ hh max_dt); overlay `fig4_11`.

S1 narrative `recipe` — The recipe
  Say: "Each step: compute the rates from V; move each gate toward its steady state with the exponential update; compute conductances σ₁ and σ₂; move V toward V∞ = (σ₂ + I)/σ₁ with time constant C/σ₁."
  Extras: code card (original Python rewrite of Figs 4.8–4.9, ~25 lines) with line-by-line hover.
S2 narrative `zero_over_zero` — Dividing zero by zero
  Say: "At V′ = 25 mV, α_m's formula reads 0/0. The true value there is a limit (1.0), found with L'Hôpital's rule. Code must catch this point."
  Extras: widget `W-limit` (zoom into α_m near 25 mV).
S3 narrative `stagger` — Leapfrog
  Say: "The book updates the gates at half steps and the voltage at whole steps, like two people leapfrogging. That makes the method second-order accurate."
  Extras: widget `W-leapfrog` (timeline of half and whole steps).
S4 prediction `predict_match` — Two methods
  Say: "The book's method and BioNet's RK4 get the same pulse. Will their spikes differ by more than 1 mV at the peak?"
  Answer: choice — (a) yes, a lot, (b) no, they nearly coincide ✓.
S5 checkpoint `book_vs_rk4` — Compare
  Check: trace_rmse(book.v, overlay fig4_11) < 1e-6 mV (book-gap L-ch4: reproduces the MATLAB reference); |vmax(book) − vmax(rk4)| < 1 mV and |t_of_max(book) − t_of_max(rk4)| < 0.1 ms (pin).
S6 checkpoint `rheobase_book` — The book's numbers
  Sim: book.hh_book with i_e 230 and 630 pA (2.3 and 6.3 µA/cm²), 100 ms. Check: spike_count = 1 (first at 7.24 ± 0.1 ms) and 6 (first at 2.56 ± 0.1 ms) (book-gap B).
S7 narrative `shifted_zero` — Hodgkin and Huxley's zero
  Say: "In 1952 the voltage was measured from rest, so rest was 0 mV. Add 65 mV to every voltage constant to get their version. BioNet uses the modern convention."
S8 reflection `verify` — Why a reference implementation?
  Say: "The book gives MATLAB code 'to confirm your own code'. How would you use it?" Model answer: "Run both on the same input and compare the voltage traces step by step; any difference beyond rounding points to a bug."
- **Recap:** rates → gates (exp Euler) → σ₁, σ₂ → V (exp Euler); handle 0/0 limits; stagger for 2nd order; compare against a reference.
- **Quiz:** (1) "V∞ in the book's update is…" [σ₁/σ₂, (σ₂ + I)/σ₁ ✓]. (2) "Staggering improves accuracy from O(Δt) to…" [O(Δt²) ✓, O(1)].

#### t04_07_fi_type2 — Rheobase, repetitive firing and type II neurons
- **Book:** §4.5 (pp. 140–141): Fig 4.10 (2.3 µA/cm² near rheobase: one spike; 6.3 µA/cm² lowest sustained, ≈ 60 Hz; 3× ≈ 90 Hz), f-I curve, type II (narrow frequency range, abrupt onset at non-zero rate) vs type I.
- **Objectives:** measure rheobase (single spike) and the onset of repetitive firing; see the abrupt jump to ≈ 50 Hz; compare with the LIF's f-I curve that starts at 0 Hz.
- **Misconception:** "Every neuron can fire arbitrarily slowly if the input is just above threshold." → HH (type II) jumps straight to about 50–60 Hz; LIF (type I-like) can fire arbitrarily slowly (p. 141).
- **Prerequisites:** t04_04, t02_07. **Tier:** R0j (S6 `sweep` `requires: [L-lessonfmt sweep, L-instruments f-I panel]`). **Network:** N-HH pops `h620`, `h630`, `h1890` (i_e 620, 630, 1890); `lif_190` bionet.lif i_e 190 (rate ≈ 7 Hz, slow); run 1000 ms.

S1 prediction `predict_onset` — How slowly can it fire?
  Say: "We raise the current until the patch fires repetitively. At the very first current that works, how fast does it fire?"
  Answer: choice — (a) about 1 Hz, (b) about 50 Hz ✓, (c) about 500 Hz.
S2 checkpoint `onset_jump` — The jump
  Check: spike_count(h620,[200,1000)) = 0 (sim: 3 spikes then rest); mean_rate(h630,[200,1000)) = 52.5 ± 2.5 (sim); spike_count(h620,[0,100)) = 3 ± 1.
  Explain: "Ten more picoamps take the patch from silence to 52 Hz. There is no slow firing in between. The book calls this a type II neuron."
S3 checkpoint `triple` — Three times the current
  Check: mean_rate(h1890,[200,1000)) = 85 ± 3 (sim; book: "about 90 Hz").
  Explain: "Three times the current gains only about 60% more rate: a narrow frequency range."
S4 prediction `predict_lif_slow` — And the LIF?
  Say: "A LIF cell just above its rheobase (190 pA vs 187.5 pA) fires at…"
  Answer: choice — (a) about 50 Hz, (b) very slowly, a few Hz ✓.
S5 checkpoint `lif_slow` — Type I-like
  Check: mean_rate(lif_190,[200,1000)) in [5,12] (closed form: ISI = 2 + 20 ln(20.2/0.2) = 94.3 ms (first climb from rest 86.6 ms) → 10.6 Hz; pin with v_reset −70: T = 2 + 20 ln((15.2+5)/0.2) = 94.3 ms → 10.6 Hz).
S6 checkpoint `fi_sweep` — The whole curve `requires: [sweep, f-I panel]`
  Sim: `sweep` patch.i_e 0…2000 step 50 (100 ms or 1 s runs); metric mean_rate [200,1000). Check: rate = 0 for i_e ≤ 600 (sustained), first non-zero point ≥ 45 Hz (book-gap L-ch4), monotone increasing after onset (pin).
S7 reflection `why_type2` — Why the jump?
  Say: "Unit 7 explains the jump with a 'Hopf bifurcation'. For now: what would a sudden start at 50 Hz mean for coding weak inputs?" Model answer: "Weak inputs below the onset are not coded by rate at all; the neuron either stays silent or fires fast, so it acts more like a switch near threshold."
- **Recap:** rheobase 230 pA (single spike); sustained from ≈ 630 pA at ≈ 52 Hz; narrow f-I range = type II; LIF can fire slowly (type I-like).
- **Quiz:** (1) "HH's lowest sustained rate is about…" [1 Hz, 50 Hz ✓, 500 Hz]. (2) "Type II neurons start firing…" [at a low rate, abruptly at a finite rate ✓].

#### t04_08_hh_review — Review: IF, Izhikevich and HH side by side
- **Book:** §4.6 annotated bibliography (p. 141: Sterratt, Hille, Johnston and Wu, Hobbie, Koch, Schiff, Gerstner and Kistler, Wilson; Dayan and Abbott for exponential Euler and staggering); cost comparison (p. 69); unit wrap-up.
- **Objectives:** compare the three point-neuron models on mechanism, f-I shape and cost; pick a model for a task.
- **Misconception:** "The most detailed model is always the best." → The right model depends on the question; detail costs time and adds parameters you may not know.
- **Prerequisites:** t04_07, t02_10. **Tier:** R0j. **Network:** `lif` bionet.lif i_e 300; `izh` bionet.izhikevich RS preset i_e 1000 (c_m 100); `hh` bionet.hh i_e 700; dt 0.025; run 500 ms.

S1 prediction `predict_rank` — Which looks most like a real spike?
  Answer: choice — (a) LIF, (b) Izhikevich, (c) HH ✓.
S2 checkpoint `three_models` — Side by side
  Check: vmax(lif,[100,500)) in [−51,−49.5]; vmax(izh,[100,500)) in [29,31] (cut at v_peak 30); vmax(hh,[100,500)) in [37,42]; all spike_count > 5 (pin).
  Explain: "LIF has no spike shape; Izhikevich draws a spike up to its cut-off; HH builds the full waveform from channels."
S3 narrative `costs` — What each costs
  Say: "Per neuron and millisecond: LIF about 5 operations, Izhikevich about 13, HH about 1200. BioNet's performance panel shows the real cost on your machine."
  Watch: engine Stats ns/neuron-step (existing `Stats` event) for each model in turn (narrative only; numbers vary).
S4 narrative `reading` — Further reading
  Say: "For more on channels, the book recommends Hille's classic book; for the physics, Hobbie and Koch; for the history, Schiff."
S5 reflection `choose` — Choose a model
  Say: "Pick a model for each: (1) a million-neuron network of regular cells; (2) testing a drug that blocks sodium channels; (3) bursting cells in a cortical rhythm." Model answer: "(1) LIF; (2) HH, because it has a sodium conductance to block; (3) Izhikevich, which bursts cheaply."
- **Recap:** LIF: cheap, timing only; Izhikevich: cheap, rich patterns, fitted; HH: mechanistic, expensive.
- **Quiz:** (1) "Which model can show the effect of a sodium-channel blocker directly?" [LIF, HH ✓]. (2) "Roughly how much more expensive is HH than LIF per step?" [2×, 200× ✓].

---

## 6. Lesson scripts, Units 5–6 — Cables and compartments (Chapters 5–6, pp. 145–251)

Both units run on the native cable intrinsic `bionet.cable` (L-cable, D3/A3) and its interface files `components/cable_passive.bn` / `cable_hh.bn`, with content examples from L-ch56 and space–time plots from L-instruments. Every lesson is `needs: L-cable` plus the lanes listed. Parameter names follow book-gap L-cable: global `rL` (Ω·cm), `cm` (µF/cm²), `gL` (mS/cm²) or `rm` (kΩ·cm²), `E_*`, `active` (0 passive, 1 HH), `theta` (0 FE, 0.5 CN, 1 BE), `heat_mode`; per segment `segK_len_um`, `segK_ncomp`, `segK_radius_um`, `segK_parent`, `segK_attach`, scale factors `segK_cm_scale`, `segK_gna_scale`, `segK_gk_scale`, `segK_gl_scale`; boundary type per end (Dirichlet value or sealed); up to 4 injection sites `injK_comp`, `injK_kind` (const, alpha, step, pulse), `injK_amp` (pA), `injK_t0`, `injK_tau`. Probes `v` (and `m`, `h`, `n`) per compartment. The tutorial uses one consistent unit system (µm, ms, mV, pA, µF/cm², mS/cm², Ω·cm); the book's mixed units (§12.1 errata) are converted in the reader.

Space–time instruments (L-instruments): `heatmap` (x vs t colour), `profile` (V(x) at chosen times), `traces_at` (V(t) at chosen positions). New metrics (L-lessonfmt): `probe_at(pop.v[i], t)`, `profile_at(t)` vs reference, `cross_time(pop.v[i], level)`, `velocity(i, j, level)`, `trace_rmse` vs a reference CSV from L-harness (`book/reference/out/fig5_*.csv`, `fig6_*.csv`).

### Unit 5 — Modeling Dendritic and Axonal Cables (Chapter 5, pp. 145–202)
Unit goal: understand passive spread (τ, λ, superposition), learn to solve a PDE on a grid (forward Euler, backward Euler, Crank-Nicolson, boundary conditions, stability), then propagate the action potential.

#### t05_01_why_cables — Why a neuron is not a point
- **Book:** §5.1 (pp. 145–146): AP travels like a lit fuse or falling dominoes; large simulations may replace travel by a delay; voltage now depends on x and t (PDE → system of ODEs); 1-D axon assumption; unmyelinated squid axon with HH channels.
- **Objectives:** see that voltage differs along a neuron; see a spike travel at finite speed; know the plan (passive cable → solvers → active cable).
- **Misconception:** "The whole neuron has one voltage." → Voltage varies along dendrites and axons; spikes take time to travel (here about 2.5 ms per mm).
- **Prerequisites:** t04_07. **Tier:** needs L-cable, L-instruments (heatmap). **Network:** N-CABLE `axon`: one segment 4000 µm, 100 compartments (Δx 40 µm), radius 1 µm, HH (`active` 1, Table 4.2 values), rL 100, θ 0.5, sealed ends; injection at compartment 0, pulse 0.5 ms (amplitude pinned to just start one AP); dt 0.02 ms; run 8 ms.

S1 narrative `fuse` — A burning fuse
  Say: "Until now our neurons were points. Real axons are long cables. A spike starts at one end and runs along like a burning fuse: each piece lights the next."
S2 prediction `predict_arrival` — Arrival time
  Say: "A spike starts at one end of a 4-mm axon. Will it reach the far end at the same instant?"
  Answer: choice — (a) yes, (b) no: later at each point ✓.
S3 checkpoint `travels` — It travels
  Sim: instruments heatmap + traces_at 1 mm, 3 mm. Check: cross_time(axon.v[25], 0 mV) < cross_time(axon.v[75], 0 mV); velocity(25, 75, 0 mV) in [0.35, 0.55] mm/ms (pin; book ≈ 0.4).
S4 narrative `pde` — Space and time
  Say: "Voltage now depends on two things: where (x) and when (t). That makes a partial differential equation. We will turn it into many small ODEs, one per piece of cable."
S5 narrative `delay_shortcut` — The shortcut
  Say: "Big network simulations often skip all this and use a fixed delay instead. BioNet does that in its projections. This unit shows what the delay hides."
S6 reflection `when_cable` — When does it matter?
  Say: "When would you need a cable model instead of a delay?" Model answer: "When the input location, shape of the dendrite, or the interaction of signals along the neuron matters, for example dendritic integration or spike collisions."
- **Recap:** voltage varies in space; spikes travel at finite speed; PDE → many ODEs.
- **Quiz:** (1) "Our 4-mm axon conducts at roughly…" [0.4 mm/ms ✓, 400 mm/ms]. (2) "A projection delay in BioNet replaces…" [axonal travel time ✓, synaptic weight].

#### t05_02_cable_equation — Building the cable equation from slices
- **Book:** §5.2 (pp. 146–147: eq 5.1 density form; eq 5.2 RC check; need ICs and BCs), §5.2.1 (pp. 148–150: Fig 5.1 slices, eqs 5.3–5.13, four-step summary, inward-current sign), §5.2.2 (pp. 150–152: specific quantities eqs 5.14–5.21; g_m ↔ r_m conversion eqs 5.22–5.24; r_L ≈ 100 Ω·cm).
- **Objectives:** derive the cable equation in four steps (Ohm along the core, Kirchhoff at each node, scale with Δx, take the limit); convert per-length to per-area quantities; recover the RC equation when x is dropped.
- **Misconception:** "The cable equation is a new kind of physics." → It is the RC membrane equation plus current flowing to neighbours; drop the neighbours and you get Chapter 2 back.
- **Prerequisites:** t05_01, t02_13. **Tier:** needs L-cable. **Network:** N-CABLE passive (`active` 0), one segment 4000 µm, 200 compartments, radius 2 µm, rL 200, rm 20 kΩ·cm² (so τ = 20 ms, λ = 1 mm), E 0 (V measured from rest), Dirichlet 0 at both ends; injection const 251 pA at the middle compartment; dt 0.1; run 200 ms. Variant `isolated`: rL 1e12 (cuts the core).

S1 narrative `slices` — Cut it into slices
  Say: "Imagine the cable cut into thin slices. Each slice is the RC circuit you know. Neighbouring slices are joined by the resistance of the core."
  Extras: widget `W-slices` (Fig 5.1 re-drawn; slider for the number of slices; currents shown as arrows).
S2 narrative `four_steps` — Four steps
  Say: "Ohm's law along the core gives the current between slices. Kirchhoff at each slice balances that current with the membrane's. Write everything per length. Let the slices shrink to zero."
  Extras: equation cards eqs 5.3 → 5.13 in sequence with "next step" button.
S3 prediction `predict_isolated` — Cut the core
  Say: "If the core resistance were infinite, slices could not talk. What would the injected slice do?"
  Answer: choice — (a) charge like a single RC circuit ✓, (b) stay at rest, (c) oscillate.
S4 checkpoint `isolated_rc` — Back to Chapter 2
  Sim: `isolated` variant. Check: probe_at(axon.v[100], 200) = I·r_m/area ± 1% with area = 2π·a·Δx (pin) and probe_at(axon.v[101], 200) = 0.000 ± 0.001.
  Explain: "With no coupling each slice is an RC circuit: eq 5.2 is eq 2.23 in disguise."
S5 checkpoint `coupled` — Joined slices share
  Sim: coupled cable. Check: probe_at(axon.v[100], 200) is much smaller than in S4 (ratio < 0.2, pin); probe_at(axon.v[110], 200) > 0.
  Explain: "Current now flows into neighbours. The peak is lower but the voltage spreads."
S6 narrative `units` — Per length and per area
  Say: "Membrane properties are given per area (r_m in Ω·cm², c_m in µF/cm²); the core per length (r_L in Ω·cm). A cable of radius a has 2πa of membrane per unit length and πa² of core cross-section."
  Extras: widget `W-cable-units` (converts r_m ↔ g_m: 0.3 mS/cm² ↔ 3.34 kΩ·cm², shows the 'keep cm² inside' trick of eq 5.24).
S7 reflection `sign` — The sign trap again
  Say: "In the derivation, injected current gets a minus sign. Why?" Model answer: "By convention inward current is negative; injected current depolarises like an inward current, so it enters Kirchhoff's sum with a negative sign."
- **Recap:** c_m ∂V/∂t = (a/2r_L) ∂²V/∂x² − g_m V + i_inj; slices = RC circuits coupled by core resistance; per-area vs per-length units.
- **Quiz:** (1) "Dropping the ∂²V/∂x² term gives…" [the RC equation ✓, the Nernst equation]. (2) "3.34 kΩ·cm² corresponds to g_m = …" [0.3 mS/cm² ✓, 3 S/cm²].

#### t05_03_length_constant — τ and λ: the two constants of a cable
- **Book:** §5.2.3 (pp. 152–153: τ = r_m c_m, λ² = a r_m/(2 r_L), eqs 5.25–5.30; Fig 5.2: point source, λ = 1 mm, V_peak 20 mV, 0.367 at ±λ), §5.2.4 (pp. 153–155: electrotonic length L = l/λ; axons L ≥ 10, often ≈ 100; eqs 5.31–5.34: V = V_peak e^{−|x|/λ}, V_peak = I R_λ/2, R_λ = r_m/(2πaλ); Koch's dendrite a = 2 µm, r_L = 200 Ω·cm, r_m = 20 kΩ·cm²).
- **Objectives:** compute τ and λ; reproduce the double-exponential steady state; compute V_peak from R_λ; use electrotonic length to judge whether a neurite is "short".
- **Misconception:** "A steady input spreads evenly along a dendrite." → It decays exponentially: to 37% at one λ, 14% at 2λ, under 1% at 5λ.
- **Prerequisites:** t05_02. **Tier:** needs L-cable, L-instruments (profile), L-lessonfmt (`profile_at`). **Network:** as t05_02 but 10 000 µm long (−5…5 mm), 400 compartments (Δx 25 µm), injection const at x = 0 with amplitude 251 pA (gives V_peak 20 mV on an infinite cable); run 150 ms (> 5τ); overlay `fig5_2`.

S1 narrative `two_constants` — Time and length
  Say: "τ = r_m·c_m tells how fast the membrane charges. λ = √(a·r_m/(2·r_L)) tells how far a steady voltage spreads. λ grows with a thicker or better-insulated cable."
  Extras: widget `W-lambda` (sliders a, r_m, r_L → λ; τ independent of a).
S2 prediction `predict_lambda` — Compute λ
  Say: "a = 2 µm, r_m = 20,000 Ω·cm², r_L = 200 Ω·cm. What is λ?"
  Answer: numeric 1.0 ± 0.05 mm.
  Explain: "λ² = (2×10⁻⁴ cm × 2×10⁴ Ω·cm²)/(2 × 200 Ω·cm) = 0.01 cm², so λ = 0.1 cm = 1 mm."
S3 prediction `predict_one_lambda` — One λ away
  Say: "The voltage under the electrode is 20 mV. What is it 1 mm away? 2 mm away?"
  Answer: numeric 7.4 ± 0.4 mV (1 mm).
S4 checkpoint `exp_decay` — Exponential decay
  Check: probe_at(v[x=1 mm],150)/probe_at(v[x=0],150) = 0.368 ± 1%; probe_at(v[x=2 mm])/probe_at(v[0]) = 0.135 ± 1%; probe_at(v[0],150) = 20 ± 0.4 mV (finite-cable correction ≤ 1%; book-gap L-cable acceptance 1); overlay fig5_2.
S5 prediction `predict_vpeak` — Input resistance
  Say: "R_λ = r_m/(2πaλ) is the resistance of one λ of membrane: 159 MΩ here. The peak is V = I·R_λ/2. Which current gives 20 mV?"
  Answer: numeric 0.25 ± 0.02 nA.
  Explain: "I = 2V/R_λ = 0.04 V / 1.59×10⁸ Ω = 0.25 nA. Half of R_λ because current flows both ways."
S6 challenge `thicker` — A thicker dendrite
  Say: "Make the voltage at 2 mm at least 25% of the peak by changing only the radius."
  Learner: radius [1..20 step 0.5] µm. Check: ratio v(2 mm)/v(0) ≥ 0.25 (pin).
  Extras: hints "Need e^{−2/λ} ≥ 0.25: λ ≥ 1.44 mm." "λ ∝ √a: a ≥ 2 × 1.44² ≈ 4.2 µm." Solution radius 4.5 µm.
S7 narrative `electrotonic` — Short or long?
  Say: "Divide a neurite's length by λ: its electrotonic length. Axons are 10 to 100 λ long: a steady signal dies long before the end, so axons need spikes. Dendrite branches are often under 1 λ."
S8 reflection `why_spikes` — Why axons need spikes
  Say: "Use λ to explain why passive spread cannot carry messages down a long axon." Model answer: "Steady voltage falls by e every λ; over 10–100 λ it would vanish, so the signal must be regenerated by active spikes."
- **Recap:** τ = r_m c_m; λ = √(a r_m/2r_L); V = V_peak e^{−|x|/λ}; V_peak = I R_λ/2; electrotonic length l/λ.
- **Quiz:** (1) "At 3λ the steady voltage is about…" [37%, 5% ✓, 0%]. (2) "Quadrupling the radius multiplies λ by…" [4, 2 ✓, 16].

#### t05_04_superposition — Adding inputs: superposition on a passive cable
- **Book:** §5.2.5 (pp. 155–157): superposition principle, Green's function/convolution (eqs 5.35–5.36), two point sources at ±1 mm (eq 5.37, Fig 5.3, 0.1 nA each), uniform input on [−1, 1] (eqs 5.38–5.44, Fig 5.4; inverted cosh with exponential tails), current inputs as sanity checks (real synapses are conductances); §5.2.6 "Unfinished" (pp. 157–158): dimensionless variables x̂ = x/λ, t̂ = t/τ (eqs 5.45–5.48).
- **Objectives:** predict the sum of two inputs; see why superposition holds only for linear (passive, current) inputs; scale variables to dimensionless form.
- **Misconception:** "Two equal inputs make the voltage under each one double." → Each input's voltage at the other site is small (e^{−2} here), so the sum at ±1 mm is only 13.5% above a single input.
- **Prerequisites:** t05_03. **Tier:** needs L-cable, L-instruments, L-lessonfmt. **Network:** as t05_03; `inj1` at x = −1 mm and `inj2` at x = +1 mm, 100 pA each; three runs (inj1 only, inj2 only, both) via `runs`; overlay `fig5_3`; variant `uniform`: 81 injection compartments over [−1, 1] mm... (exceeds 4 sites) → realised as `injK_kind const` over a compartment range (`injK_comp_to`, an L-cable extension request, §9.1) with total 1×10⁻¹⁰ A/mm; overlay `fig5_4`.

S1 prediction `predict_sum` — Two inputs
  Say: "Each 0.1 nA input alone makes 8.0 mV under itself. Both on together: what is the voltage at x = +1 mm?"
  Answer: numeric 9.0 ± 0.3 mV.
  Explain: "8.0 mV from its own input plus 8.0 × e^{−2} = 1.1 mV from the other: 9.0 mV. Halfway between, at x = 0, each gives 8.0 × e^{−1} = 2.9 mV: 5.9 mV total."
S2 checkpoint `superposition` — Check the sum
  Check: probe_at(v[+1 mm],150) = 9.03 ± 0.1; probe_at(v[0],150) = 5.85 ± 0.1 (infinite-cable values 9.035 and 5.855; finite ±5 mm Dirichlet cable lowers them by < 1%; pin); profile(both) − profile(inj1) − profile(inj2) = 0 ± 1e-6 mV everywhere (L-cable acceptance 1: ± 0.5%).
S3 narrative `green` — Building blocks
  Say: "Because the passive cable is linear, any input pattern is a sum of point inputs. The point response is the building block (a Green's function)."
S4 checkpoint `uniform` — A spread-out input
  Sim: `uniform` variant. Check: probe_at(v[0],150) = 10.06 ± 0.2 mV ← V(0) = I_per_length·r_m/(2πa)·(1 − 1/e) (eq 5.43); profile matches eqs 5.42–5.44 within 1% (L-cable acceptance 1, cosh solution); overlay fig5_4.
  Explain: "It looks like a bell curve but is an upside-down cosh in the middle with exponential tails outside."
S5 narrative `limits` — When superposition breaks
  Say: "Real synapses are conductances, not currents, and active channels are nonlinear. Then inputs no longer simply add. Current inputs on passive cables are mainly a test for our solvers."
S6 narrative `dimensionless` — Measure in λ and τ
  Say: "Measure distance in units of λ and time in units of τ, and every passive cable obeys the same equation: ∂V/∂t̂ = ∂²V/∂x̂² − V + r_m·i. The book's section here is marked unfinished."
S7 reflection `conductance_not_add` — Why conductances do not add simply
  Say: "Why does superposition fail for two conductance synapses at the same place?" Model answer: "Each synapse's current is G(E − V); the first one raises V and so reduces the second one's driving force, so the total is less than the sum."
- **Recap:** passive cable is linear → superposition; point response e^{−|x|/λ} is the building block; uniform input → cosh shape; nonlinear inputs break it.
- **Quiz:** (1) "Two equal inputs 2λ apart: voltage under one is ×…" [2, 1.135 ✓]. (2) "Superposition fails for…" [current inputs, conductance or active inputs ✓].

#### t05_05_fe_heat — Forward Euler on a grid
- **Book:** §5.3 (pp. 158–159: the passive-cable "PC problem" ∂V/∂t = ∂²V/∂x², L = 1, triangle IC (eq 5.50), Dirichlet ends, steady state 0, charge seeps out), §5.3.1 (pp. 160–161: eqs 5.51–5.54; centred second difference; Fig 5.5a: Δt 0.0012 stable, peak ≈ 0.3 after 15 steps, ≈ 0.2 after 40), §5.3.2 (pp. 161–164: grid Fig 5.6; eqs 5.55–5.61; mesh ratio η = Δt/Δx²; matrix D 21×21), §5.3.3 (p. 164: Fig 5.7 pseudocode, 1-based indexing).
- **Objectives:** discretise space with the centred second difference and time with forward Euler; write the update as V^{n+1} = D·V^n; run the book's triangle problem.
- **Misconception:** "Clamping the ends at 0 stops current flowing out." → Dirichlet ends hold the voltage, but charge still leaks out through them; the profile decays to 0 (p. 159).
- **Prerequisites:** t05_02, t02_08. **Tier:** needs L-cable (`heat_mode` 1), L-instruments (profile, heatmap), L-tutorial-ui (`W-stencil`). **Network:** N-CABLE `rod` heat_mode 1 (dimensionless ∂V/∂t = ∂²V/∂x²), length 1, 21 grid points (Δx 0.05), θ 0, Dirichlet 0 both ends, triangle initial condition (L-cable parameter `ic_triangle` 1, request §9.1); time step 0.0012; run 40 steps; overlay `fig5_5a`.

S1 narrative `pc_problem` — The test problem
  Say: "Strip the cable equation to its core: ∂V/∂t = ∂²V/∂x². Start with a triangle of voltage on a rod of length 1, ends held at 0. What happens?"
  Extras: original plot of the initial triangle.
S2 narrative `second_difference` — Curvature from three points
  Say: "The curvature ∂²V/∂x² at a point is approximated by (left − 2·middle + right)/Δx². Points above their neighbours' average go down; points below go up."
  Extras: widget `W-stencil` (pure UI: three-point stencil on the grid of Fig 5.6, drag values, see the update).
S3 prediction `predict_steady` — Where does it end?
  Say: "Ends are held at 0. After a long time, what shape remains?"
  Answer: choice — (a) the triangle, (b) a flat line at 0 ✓, (c) a flat line at 0.25.
S4 checkpoint `fe_run` — Run forward Euler
  Check: probe_at(rod.v[10], step 15) in [0.28, 0.32]; probe_at(rod.v[10], step 40) in [0.18, 0.22] (book Fig 5.5a; pin vs L-harness reference); profile stays symmetric (|v[k] − v[20−k]| < 1e-12).
S5 narrative `matrix` — One matrix multiply per step
  Say: "Write all the updates at once: V^{n+1} = D·V^n. D has 1 − 2η on the diagonal, η beside it, and identity rows at the clamped ends. η = Δt/Δx² is the mesh ratio."
  Extras: widget `W-matrix` (21×21 D with η highlighted; Fig 5.7 code card (original rewrite, 9 lines; 0- vs 1-based index note)).
S6 narrative `typo` — A small typo
  Say: "Erratum: the book's text says the grid spacing is 0.5; it is 0.05 (21 points on [0, 1])."
S7 reflection `charge_leaks` — Where does the charge go?
  Say: "If the ends are fixed at 0, how can the total voltage on the rod keep falling?" Model answer: "Near the ends the profile has a slope, so current flows out through the clamped ends; clamping fixes the voltage, not the current."
- **Recap:** ∂²V/∂x² ≈ (V_{j+1} − 2V_j + V_{j−1})/Δx²; FE: V^{n+1} = D V^n; η = Δt/Δx²; Dirichlet ends leak charge.
- **Quiz:** (1) "η for Δt = 0.0012, Δx = 0.05 is…" [0.024, 0.48 ✓, 2.4]. (2) "A point higher than both neighbours will…" [rise, fall ✓].

#### t05_06_stability — When simulations explode: conditional stability
- **Book:** §5.3.4 (p. 165): η ≤ 1/2 (eq 5.62); Δt 0.0012 (η 0.48) stable, 0.0013 (η 0.52) unstable with a zig-zag (Fig 5.5b); halving Δx forces Δt/4: 8× the work (Fig 5.8 grids).
- **Objectives:** find the stability limit by experiment; explain the zig-zag; compute the cost of refining the grid.
- **Misconception:** "A slightly bigger time step gives a slightly worse answer." → Past the stability limit the answer is not slightly worse but meaningless: a zig-zag grows without bound (p. 165).
- **Prerequisites:** t05_05. **Tier:** needs L-cable, L-instruments, L-tutorial-ui (`W-stability`). **Network:** as t05_05; learner controls the time step (an L-cable live parameter `dt_heat`, or L-lessonfmt `runs` with dt).

S1 prediction `predict_0013` — A tiny change
  Say: "Δt = 0.0012 worked. We try 0.0013, only 8% larger. What will happen?"
  Answer: choice — (a) almost the same picture, (b) a growing zig-zag ✓.
S2 checkpoint `unstable` — The zig-zag
  Sim: Δt 0.0013, 40 steps. Check: max|v| at step 40 > 0.5 (exceeds the initial maximum; book-gap L-cable acceptance 2) and sign of v[k] − v[k+1] alternates (zig-zag metric, pin).
S3 narrative `why` — Overshooting
  Say: "With η above 1/2, a peak is pushed down so hard it overshoots below its neighbours. Next step it overshoots back up, further. Errors double and flip each step."
  Extras: widget `W-stability` (pure UI: amplification factor 1 − 4η sin²(kΔx/2) per wavenumber; slider η; shows |factor| > 1 for the zig-zag mode when η > 1/2).
S4 challenge `find_limit` — Find the edge
  Say: "Find the largest time step (to 4 decimals) that stays stable for 200 steps."
  Learner: dt_heat [0.0005..0.002 step 0.00005]. Check: chosen dt in [0.0012, 0.00125] and run stays bounded (max|v| ≤ 0.5).
  Extras: hint "η = Δt/Δx² ≤ 1/2 means Δt ≤ Δx²/2 = 0.00125."
S5 prediction `predict_cost` — Finer grid, more work
  Say: "We halve Δx for more accuracy. To stay stable Δt must shrink by 4. How much more work in total?"
  Answer: numeric 8 ± 0.5 (times).
  Explain: "Twice as many points, four times as many steps: 8×. This is why forward Euler is expensive for fine cables."
S6 reflection `trust` — Trusting a simulator
  Say: "How can you tell a simulation went unstable rather than discovered something new?" Model answer: "Instability shows as grid-scale zig-zags that grow and depend on Δt; halving the step changes the answer completely, whereas real dynamics converge as Δt shrinks."
- **Recap:** FE stable only if η ≤ 1/2; instability = growing zig-zag; refining Δx costs 8×.
- **Quiz:** (1) "Δx = 0.025: largest stable FE Δt is…" [0.00125, 0.0003125 ✓]. (2) "An unstable run's error…" [shrinks, grows each step ✓].

#### t05_07_backward_euler — Backward Euler: stable at any step
- **Book:** §5.3.5 first part (pp. 166–168): implicit update (eqs 5.63–5.68), matrix A (1 + 2η diagonal, −η off-diagonals), solve rather than invert, Fig 5.9 pseudocode (MATLAB left division).
- **Objectives:** write the implicit update A·V^{n+1} = V^n; see it stay stable at any Δt; know that each step needs a linear solve.
- **Misconception:** "A stable method is an accurate method." → Backward Euler never explodes, but with big steps it is inaccurate (too much damping); stability and accuracy are different things.
- **Prerequisites:** t05_06. **Tier:** needs L-cable (θ 1). **Network:** as t05_05 with θ 1; runs Δt 0.0012, 0.0025, 0.01.

S1 narrative `implicit` — Use the future
  Say: "Backward Euler evaluates the curvature at the new time step. The unknown new values appear on both sides, so each step solves a set of linear equations: A·V^{n+1} = V^n."
  Extras: equation card eq 5.65; widget `W-matrix` showing A.
S2 prediction `predict_be_large` — A big step
  Say: "We run backward Euler with Δt = 0.01, eight times the forward-Euler limit. Will it explode?"
  Answer: choice — (a) yes, (b) no ✓.
S3 checkpoint `be_stable` — Always stable
  Check: for every run max|v| ≤ 0.5 and monotone decay of max v (book-gap L-cable acceptance 2: θ = 1 stable at Δt 0.0025); probe_at(v[10], t = 0.018) at Δt 0.0012 within 0.01 of the FE run (pin).
S4 checkpoint `be_accuracy` — But is it right?
  Check: at t = 0.05, |v_BE(Δt 0.01) − v_ref| > |v_BE(Δt 0.0012) − v_ref| (v_ref = Fourier-series solution from L-harness; pin).
  Explain: "Big steps stay calm but smear the answer. Stable is not the same as accurate."
S5 narrative `solve_not_invert` — Solve, do not invert
  Say: "Never compute the inverse matrix. Solve the system instead; for these tridiagonal matrices that takes time proportional to the number of points (lesson t05_13)."
S6 reflection `price` — The price of stability
  Say: "What does backward Euler cost per step that forward Euler does not?" Model answer: "A linear solve each step, instead of a simple multiply; for a tridiagonal matrix this is cheap, so the large steps usually win."
- **Recap:** BE: A V^{n+1} = V^n; unconditionally stable; first-order accurate; solve each step.
- **Quiz:** (1) "BE's A has diagonal…" [1 − 2η, 1 + 2η ✓]. (2) "Stable means…" [accurate, does not blow up ✓].

#### t05_08_cn_boundaries — Crank-Nicolson and sealed ends
- **Book:** §5.3.5 Crank-Nicolson (pp. 166–168: θ-method eqs 5.69–5.73; θ = 0 FE, 1 BE, 0.5 CN), §5.3.6 sealed-end boundary conditions (pp. 168–170: naive one-sided difference eq 5.74 vs ghost point eq 5.75; doubled off-diagonal; Fig 5.10: sealed left, Dirichlet right, Δt 0.0012 and 0.0025, profiles at 15, 100, 500 steps; Fig 5.11 pseudocode), §5.3.7 quality of solvers (pp. 170–172: consistency, order, graceful degradation, stiffness; Table 5.1).
- **Objectives:** blend FE and BE with θ; implement a sealed end with a ghost point; measure first- vs second-order error; know what stiffness means.
- **Misconception:** "Halving the step always halves the error." → For Crank-Nicolson the time error falls 4× when the step halves (second order); for FE and BE only 2× (Table 5.1).
- **Prerequisites:** t05_07. **Tier:** needs L-cable, L-instruments, L-lessonfmt (`runs`, `trace_rmse` vs Fourier reference). **Network:** as t05_05 with θ 0.5, left end sealed, right end Dirichlet 0; runs Δt 0.0012 and 0.0025, 500 steps; overlay `fig5_10a|b`.

S1 narrative `theta` — Mix the two
  Say: "Take a weighted average of the forward and backward updates. θ = 0 is forward Euler, θ = 1 is backward Euler, θ = 0.5 is Crank-Nicolson: A·V^{n+1} = D·V^n."
  Extras: widget `W-theta` (slider θ; shows A and D; stability region).
S2 narrative `sealed` — A sealed end
  Say: "Real dendrite tips are sealed: no current leaks out, so the slope there is zero. The trick: pretend there is a ghost point beyond the end equal to its neighbour."
  Extras: widget `W-ghost` (grid with a ghost node; shows the doubled off-diagonal 2ηθ in A's first row).
S3 prediction `predict_sealed_slope` — Flat at the tip
  Say: "With the left end sealed and the right end clamped at 0, what is the slope of the profile at the left end?"
  Answer: choice — (a) zero ✓, (b) steep, (c) it depends.
S4 checkpoint `cn_sealed` — Crank-Nicolson with a sealed end
  Check: |v[1] − v[0]| < 0.002 at steps 15, 100, 500; v[20] = 0; profiles match fig5_10 at 15, 100, 500 steps ± 0.005 (pin vs L-harness Fig 5.11 reference); Δt 0.0025 (η = 1, twice the FE limit) stays stable.
S5 checkpoint `orders` — Measure the order
  Sim: `runs` θ ∈ {0, 0.5, 1} at Δt and Δt/2 (Δt ≤ 0.001). Check: error ratio (Δt vs Δt/2) ≈ 2 ± 0.3 for θ = 0 and 1; ≈ 4 ± 0.6 for θ = 0.5 (book-gap L-cable acceptance 2; Table 5.1).
S6 narrative `stiffness` — Stiff problems
  Say: "A problem is stiff when things happen on very different time scales, like the fast spike upstroke and slow recovery. Stable methods let you start with a big step for a rough look, then refine."
S7 narrative `cn_wiggles` — A caveat
  Say: "Crank-Nicolson is not perfect: with very large steps it can show small decaying wiggles near sharp corners, like the triangle's tip. (This is not discussed in the book; try η = 10.)"
S8 reflection `choose_solver` — Which solver?
  Say: "For the rest of the book, Crank-Nicolson is used. Why?" Model answer: "It is unconditionally stable like backward Euler and second-order accurate in time, so it allows large steps with small error."
- **Recap:** θ-method; CN = θ 0.5, 2nd order; sealed end via ghost point; Table 5.1 orders; stiffness.
- **Quiz:** (1) "θ = 1 is…" [FE, BE ✓, CN]. (2) "Halving Δt in CN reduces the time error by…" [2, 4 ✓].

#### t05_09_full_cable_solver — A solver for the full cable
- **Book:** §5.4 (p. 172), §5.4.1 FE revisited (pp. 172–174: eqs 5.76–5.82, δ = η·a/(2r_L c_m), φ = Δt/c_m; stable for δ ≤ 1/2), §5.4.2 BE revisited (pp. 174–175: eqs 5.83–5.87), §5.4.3 CN revisited (pp. 175–176: eqs 5.88–5.90; Table 5.2 constants).
- **Objectives:** add leak and injection to the grid update; identify δ and φ; see that the coefficient of the second difference (δ), not η alone, sets FE's limit; assemble the CN update with θ-weighted inputs.
- **Misconception:** "The heat-equation stability rule carries over unchanged." → With physical units the limit is on δ = Δt·a/(2r_L c_m Δx²) (and the leak term), so thin cables with low r_L need much smaller steps.
- **Prerequisites:** t05_08. **Tier:** needs L-cable. **Network:** N-CABLE passive, the Fig 5.12 cable: 10 mm, radius 2 µm, r_L 200, r_m 20 kΩ·cm² (g_m 0.05 mS/cm²), c_m 1, Δx 25 µm (401 points), Dirichlet 0; one 100 pA source at x = −1 mm; θ selectable; run 20 ms.

S1 narrative `add_terms` — Add leak and input
  Say: "The full cable adds two terms to the heat equation: leak (−g_m·V) and injected current. With units, the update needs two numbers: δ for coupling and φ = Δt/c_m for the membrane."
  Extras: widget `W-delta-phi` (computes η, δ, φ from Δt, Δx, a, r_L, c_m; shows Table 5.2).
S2 prediction `predict_delta` — Compute δ
  Say: "Δt = 0.31 ms, Δx = 25 µm, a = 2 µm, r_L = 200 Ω·cm, c_m = 1 µF/cm². δ = Δt·a/(2·r_L·c_m·Δx²) ≈ ?"
  Answer: numeric 24.8 ± 1.
  Explain: "That is 50 times the forward-Euler limit of 1/2: only an implicit method can take this step."
S3 checkpoint `fe_limit` — Forward Euler's limit
  Sim: θ 0, `runs` Δt 0.0062 and 0.00625 ms, 2 ms each. Check: Δt 0.0062 bounded (max|v| < 20 mV); Δt 0.00625 diverges or nonfinite (book p. 177; book-gap L-cable acceptance 3).
S4 checkpoint `cn_big_step` — Crank-Nicolson's big step
  Sim: θ 0.5, Δt 0.31 ms, 20 ms. Check: profile at 20 ms within 0.5% of the FE run at Δt 0.006 (book-gap L-cable acceptance 3).
S5 narrative `inputs_both_levels` — Inputs at both time levels
  Say: "In Crank-Nicolson the input is averaged over the old and new time: (1 − θ)·i^n + θ·i^{n+1}. With steady input it makes no difference; with changing input it matters (t05_11)."
S6 reflection `units_care` — Units
  Say: "The book warns: be careful with units here. Name one quantity that must come out dimensionless." Model answer: "δ (and φ·g_m) must be dimensionless, since they multiply voltages to give voltages."
- **Recap:** V^{n+1} update with δ (coupling) and φ (membrane); FE limit 4δ + φg_m ≤ 2; CN with θ-weighted input.
- **Quiz:** (1) "φ = …" [Δt/c_m ✓, c_m/Δt]. (2) "FE needs roughly δ ≤ …" [1/2 ✓, 50].

#### t05_10_constant_input — Two steady inputs on a real dendrite
- **Book:** §5.4.4 (pp. 176–178): numerical version of Fig 5.3 on −5…5 mm, Dirichlet (eq 5.91: i_inj = I/(2πaΔx)); Fig 5.12 (steady state at 150 ms; heatmap 0–100 ms); Fig 5.13 (V(t) at x = 0 and ±1 mm; caption says "100 sec", read 100 ms); CN 484 steps of 0.31 ms vs FE 24 194 steps of 0.0062 ms; τ = 20 ms (eqs 5.92–5.94); units warning.
- **Objectives:** reproduce Figs 5.12–5.13; see the approach to steady state in ≈ 5τ; compare solver costs.
- **Misconception:** "A distant input never reaches the other site." → It does, but small (≈ 1 mV at 2 mm away vs ≈ 8 mV locally) and slower.
- **Prerequisites:** t05_09, t05_04. **Tier:** needs L-cable, L-instruments (heatmap, traces_at), L-lessonfmt. **Network:** as t05_09 with sources at ±1 mm (100 pA each), θ 0.5, Δt 0.31; `runs` (inj1, inj2, both); run 150 ms; overlays `fig5_12a`, `fig5_13a|b`.

S1 prediction `predict_time` — How long to settle?
  Say: "τ = 20 ms. Roughly when is the cable at steady state?"
  Answer: choice — (a) 20 ms, (b) about 100 ms ✓, (c) never.
S2 checkpoint `steady` — Fig 5.12
  Check: profile at 150 ms within 1% of the analytic finite-cable solution (book-gap L-cable acceptance 3); probe_at(v[+1 mm],150) ≈ 9.0 and probe_at(v[0],150) ≈ 5.9 mV (pin, ±1%).
S3 checkpoint `time_courses` — Fig 5.13
  Check: traces at x = 0 for inj1 and inj2 coincide (symmetry, ± 1e-9); at x = +1 mm: local input ≈ 8 mV, remote ≈ 1 mV, both ≈ 9 mV (pin); 95% of the final value reached by t ≤ 100 ms (pin).
  Watch: heatmap (Fig 5.12b): bands at ±1 mm widen and level off.
S4 narrative `cost` — 50× fewer steps
  Say: "Crank-Nicolson took 484 steps; forward Euler needed 24,194 for the same 150 ms. Same answer, 50 times less work."
S5 narrative `erratum` — Caption slip
  Say: "Erratum: Fig 5.13's caption says '100 sec'; it means 100 ms. And the appendix code's units for g_m and area are muddled; we use g_m = 0.05 mS/cm² and area 2πaΔx = 314 µm²."
S6 reflection `remote_slow` — Why is the remote input slower?
  Say: "Why does the voltage from the far input rise more slowly?" Model answer: "Its current must first charge the membrane along the way; the capacitance of the intervening cable delays and smooths the signal."
- **Recap:** numerical steady state matches analytic; settle in ≈ 5τ; remote inputs smaller and slower; CN saves 50×.
- **Quiz:** (1) "Steady state needs about…" [1τ, 5τ ✓]. (2) "The voltage 2 mm from a 0.1 nA input here is about…" [8 mV, 1 mV ✓].

#### t05_11_alpha_input — A brief input spreading along a cable
- **Book:** §5.4.5 (pp. 178–179): 6-mm cable (−3…3 mm), Dirichlet, α-function current at the centre peaking at 0.5 ms; 10 ms; Fig 5.14a (V(t) at 0, 1, 2 mm: ≈ 8.7 mV at ≈ 1 ms; ≈ 2.5 mV at 3.5–4 ms; ≈ 1 mV at 6–7 ms), Fig 5.14b (V(x) at 2.5 ms ≈ 6.2 mV peak, 10 ms ≈ 1.6 mV broad); appendix Fig 5.21 (Δt 0.05 ms; θ-weighted input).
- **Objectives:** see delay and attenuation grow with distance; see the voltage outlast the input; understand why time-varying input needs smaller steps.
- **Misconception:** "A synaptic input arrives everywhere at once with the same shape." → Farther away the response is later, smaller and broader (Fig 5.14).
- **Prerequisites:** t05_10, t03_03. **Tier:** needs L-cable (`injK_kind alpha`), L-instruments, L-lessonfmt. **Network:** passive cable 6 mm, 241 points (Δx 25 µm), radius 2 µm, r_L 200, g_m 0.05, Dirichlet; α current at the centre, τ 0.5 ms, peak ≈ 1.7 nA (match the L-harness reference of Fig 5.21 exactly); θ 0.5, Δt 0.05; run 10 ms; overlays `fig5_14a|b`.

S1 prediction `predict_far` — Two millimetres away
  Say: "The input peaks at 0.5 ms at the centre. When does the voltage 2 mm away peak?"
  Answer: choice — (a) 0.5 ms, (b) about 1 ms, (c) about 6–7 ms ✓.
S2 checkpoint `fig514a` — Later and smaller
  Check: t_of_max(v[0 mm]) in [0.8, 1.2] ms and vmax ≈ 8.7 mV; t_of_max(v[1 mm]) in [3.0, 4.5]; t_of_max(v[2 mm]) in [5.5, 7.5]; peaks decrease with distance; all within 1% of the L-harness CN reference at 0, 1, 2 mm (book-gap L-cable acceptance 4).
S3 checkpoint `fig514b` — Spreading out
  Check: profile at 2.5 ms peaks ≈ 6.2 mV at x = 0; at 10 ms ≈ 1.6 mV and broader (half-width larger) (pin vs reference).
S4 narrative `outlasts` — The voltage lingers
  Say: "The current is gone by 2.5 ms, but the voltage lingers to 10 ms. The membrane capacitance stores the charge and releases it slowly."
S5 manipulation `big_step` — Too big a step for a fast input
  Say: "Run again with Δt = 0.31 ms (fine for steady input). Compare the peak at x = 0."
  Sim: `runs` Δt 0.05 vs 0.31. Check: peak error at 0.31 > 5% (pin).
  Explain: "Stable, but a 0.31 ms step cannot follow an input that peaks at 0.5 ms."
S6 reflection `dendrite_distance` — Far synapses
  Say: "What does this mean for a synapse far out on a dendrite?" Model answer: "Its effect at the soma is smaller, delayed and spread out in time, so distant inputs sum over a longer window but count less."
- **Recap:** attenuation and delay grow with distance; responses broaden; voltage outlasts input; step must resolve the input.
- **Quiz:** (1) "At 2 mm the peak is about…" [8.7, 1 mV ✓]. (2) "Why does the voltage outlast the current?" [capacitance stores charge ✓, channels stay open].

#### t05_12_ap_propagation — The action potential travels
- **Book:** §5.5 (pp. 179–180: eq 5.95–5.97, nonlinear, per-point gates), §5.5.1 FE (eqs 5.98–5.107, σ₁/σ₂, γ = φσ₁, D^n changes every step, staggered updates), §5.5.2 BE (eqs 5.108–5.112), §5.5.3 CN (eqs 5.113–5.115), §5.5.4 algorithm (seven changes; δ = 0 gives independent patches), §5.5.5 example (pp. 185–186: a = 1 µm, 4 mm, Δx 40 µm, Δt 0.02 ms, 8 ms; Fig 5.15 schematic; Fig 5.16a V(t) at 1 and 2 mm, peak ≈ +40, undershoot ≈ −75 mV, ≈ 2.5 ms/mm; Fig 5.16b contour V-shape; Fig 5.17 profiles at 3 and 4.5 ms; annihilation; robust at Δt 0.1 ms); appendix Figs 5.22–5.24.
- **Objectives:** combine the cable with HH channels; see constant speed and shape; see two spikes annihilate; check robustness to Δt.
- **Misconception:** "Two spikes meeting head-on pass through each other like waves." → They annihilate: behind each spike the membrane is refractory (Na⁺ inactivated) (p. 186).
- **Prerequisites:** t05_08, t04_06. **Tier:** needs L-cable (`active` 1), L-instruments (heatmap, profile, traces_at), L-lessonfmt (`velocity`, `cross_time`). **Network:** N-CABLE HH axon 4000 µm, 100 compartments (Δx 40 µm), radius 1 µm, r_L 100, Table 4.2, θ 0.5, sealed ends; APs started at both ends by injection pulses at compartments 0 and 99 at t = 0 (tutorial uses explicit pulses instead of the book's end-row trick; §12.1); Δt 0.02; run 8 ms; overlays `fig5_16a`, `fig5_17a|b`.

S1 narrative `active_cable` — Add the channels
  Say: "Replace the passive leak with the full Hodgkin-Huxley currents at every point. Each point gets its own gates m, h and n. The equation becomes nonlinear, so the matrices change every step."
  Extras: equation card eq 5.95–5.96; code card (original rewrite of Fig 5.22's loop).
S2 narrative `decouple` — A sanity check
  Say: "Set the coupling to zero and you get 100 separate HH patches, each behaving like Chapter 4's. Useful to test code."
S3 prediction `predict_collision` — Head-on
  Say: "Spikes start at both ends and run toward the middle. When they meet, what happens?"
  Answer: choice — (a) they pass through, (b) they annihilate ✓, (c) they bounce back.
S4 checkpoint `propagation` — Speed and shape
  Check: velocity(25, 40, 0 mV) in [0.35, 0.55] mm/ms (book-gap L-cable acceptance 5: 0.40 ± 0.04; book: ≈ 2.5 ms per mm); vmax at 1, 1.5 mm within 2 mV of each other (constant shape); v_min after the spike in [−78, −72] mV.
S5 checkpoint `annihilation` — They vanish
  Check: no spike reaches compartment 0 or 99 after t = 1 ms (spike_count at the ends after 1 ms = 0); collision near x = 2 mm at t in [4, 5] ms (cross_time at 2 mm; pin).
  Watch: heatmap V-shape (Fig 5.16b); profiles at 3 and 4.5 ms (Fig 5.17).
S6 manipulation `bigger_step` — Δt = 0.1 ms
  Sim: `runs` Δt 0.02 vs 0.1. Check: velocity differs by < 10% (pin; book: "safe").
  Explain: "The spike's rise takes about 0.5 ms, so 0.1 ms steps still resolve it. Much larger steps would not."
S7 challenge `thicker_faster` — Thicker is faster
  Say: "Make the spike travel at least 0.55 mm/ms by changing only the radius."
  Learner: segment radius [0.5..5 step 0.25] µm. Check: velocity ≥ 0.55 (pin).
  Extras: hint "Speed grows roughly with √a (standard cable theory; not derived in the book)." Solution radius 2 µm.
S8 reflection `one_way` — One way only
  Say: "Spikes can travel both ways on an axon. Why do they normally go one way?" Model answer: "They start at the axon hillock, and the membrane just behind a moving spike is refractory, so it cannot re-ignite backwards."
- **Recap:** HH + cable = propagating spike; constant speed and shape; refractoriness → annihilation; speed grows with radius.
- **Quiz:** (1) "Colliding spikes…" [annihilate ✓, double]. (2) "Here the speed is about…" [0.4 mm/ms = 0.4 m/s ✓, 40 m/s].

#### t05_13_tridiagonal — Under the hood: tridiagonal solvers
- **Book:** §5.6 summary (p. 186: object-oriented design, GPU parallel channel updates, linear solve is the bottleneck), §5.7 annotated bibliography (p. 187: Gerstner and Kistler; Morton and Mayers; Mascagni and Sherman), §5.8 appendices: 5.8.1 CN code (Figs 5.18 Python, 5.19 MATLAB; erratum A[20,20]), 5.8.2–5.8.4 pseudocode (Figs 5.20–5.24), 5.8.5 Thomas algorithm (eqs 5.116–5.128, Figs 5.25–5.26), 5.8.6 big-O (eqs 5.129–5.130), 5.8.7 diagonal dominance (eq 5.131).
- **Objectives:** run the Thomas algorithm by hand on a small system; explain O(n) time and memory; check diagonal dominance; know why the solve dominates on parallel hardware.
- **Misconception:** "Solving a matrix equation always costs n³." → Tridiagonal systems need only O(n) work and memory with the Thomas algorithm.
- **Prerequisites:** t05_07. **Tier:** needs L-tutorial-ui (`W-thomas`, `W-bigO`), L-cable (S5 timing only). **Network:** none for S1–S4; S5 uses N-CABLE with 100 vs 1000 vs 10 000 compartments and reads engine Stats.

S1 narrative `three_diagonals` — Only three diagonals
  Say: "Our matrices have numbers only on the main diagonal and its two neighbours. Most entries are zero. That makes them easy to solve."
S2 manipulation `thomas_by_hand` — Eliminate, then substitute
  Say: "Step through the Thomas algorithm on a 5×5 system: sweep down to remove the lower diagonal, then sweep up to read off the answer."
  Extras: widget `W-thomas` (pure UI; 5×5 example from Fig 5.26's backward-Euler matrix; each click performs one elimination or substitution step, highlighting b′ and d′; graded: learner enters x₃).
  Check (widget): learner's x₃ equals the widget's solution ± 1e-6.
S3 prediction `predict_cost` — How does the cost grow?
  Say: "Doubling the number of points doubles the work of the Thomas algorithm. What would a general method (Gaussian elimination on a full matrix) do?"
  Answer: choice — (a) double, (b) about 8 times ✓ (n³).
  Extras: widget `W-bigO` (plots 100n + 20n² vs n³; crossing at n = 25, eqs 5.129–5.130).
S4 narrative `dominance` — Why it is safe
  Say: "Rounding errors could build up. They do not here, because each row's diagonal is at least as big as the rest of the row combined: diagonal dominance."
S5 checkpoint `scaling` — Measured cost `requires: [engine Stats per pop]`
  Check: ns per compartment-step roughly constant from 100 to 10 000 compartments (within 3×) (pin; informational).
S6 narrative `appendix_code` — Reading the book's code
  Say: "The appendices give Python and MATLAB versions. Erratum: in the Python listing (Fig 5.18), the last diagonal entry of A should be 1, not −2ηθ, to keep the right end clamped."
  Extras: code cards of the original rewrites (CN solver, constant input, α input, AP propagation) with links to L-harness reference scripts.
S7 reflection `gpu` — What to parallelise
  Say: "On a GPU, which part of the active-cable step is easy to run in parallel, and which is not?" Model answer: "Gate updates are independent per point and parallelise easily; the tridiagonal solve is sequential along the cable and becomes the bottleneck."
- **Recap:** Thomas = forward elimination + back substitution; O(n) time and memory; diagonal dominance keeps it stable.
- **Quiz:** (1) "Thomas algorithm cost for n points…" [O(n) ✓, O(n³)]. (2) "Diagonal dominance means…" [|a_ii| ≥ Σ|a_ij| ✓, all entries equal].

### Unit 6 — Modeling an Isolated Biological Neuron (Chapter 6, pp. 203–251)
Unit goal: replace the uniform grid by compartments of any length and property; model myelin and branching trees; understand Hines's algorithm; assemble a whole neuron.

#### t06_01_myelin — Myelin and the need for compartments
- **Book:** §6.1 (pp. 203–204: 1-D trees of cylinders; three advantages of compartments; Fig 6.1), §6.1.1 branching (p. 204), §6.2 (pp. 204–207: myelin lowers capacitance and conductance; nodes regenerate; saltatory conduction; ≈ 2 m/s unmyelinated cortical axons vs up to 100 m/s myelinated; √d vs d scaling; Fig 6.2 spread to the next node; Fig 6.3 Moore et al. slice circuit).
- **Objectives:** explain saltatory conduction; contrast grid points with compartments; see a myelinated axon conduct much faster.
- **Misconception:** "Myelin speeds spikes by making them travel inside the insulation." → Myelin reduces capacitance and leak so the voltage spreads electrotonically and fast to the next node, which regenerates the spike (p. 205–206).
- **Prerequisites:** t05_12. **Tier:** needs L-cable, L-instruments. **Network:** two N-CABLE axons: `bare` (23.2 mm, all unmyelinated, 2× HH density, radius 2 µm, Δx 40 µm) and `myelin` (the Table 6.1/6.2 axon of t06_06, 189 compartments); pulse at the left end; run 8 ms.

S1 narrative `wrapping` — Wrapped in fat
  Say: "Glial cells wrap many axons in myelin, like layers of tape. Gaps between wraps, the nodes of Ranvier, are packed with sodium channels."
  Extras: original drawing after Figs 6.1 and 6.9.
S2 narrative `jumping` — Hop from node to node
  Say: "Under the myelin, voltage spreads quickly and passively, like on a good cable. At the next node it is still above threshold, so a new spike fires there. The spike seems to jump."
  Extras: widget `W-saltatory` (Fig 6.2 re-drawn: exponential spread from node B reaches threshold at C; A is refractory).
S3 prediction `predict_speedup` — How much faster?
  Say: "Two axons, same width. One is myelinated over most of its length. How much faster is it there?"
  Answer: choice — (a) 10% faster, (b) several times faster ✓, (c) slower.
S4 checkpoint `compare` — Race
  Check: arrival time at the right end: myelin < bare / 3 (pin); mean velocity in the myelinated region ≥ 5 × unmyelinated velocity (book-gap L-cable acceptance 6).
S5 narrative `compartments_not_grid` — Pieces of any size
  Say: "Node and internode differ hugely: 3 µm versus 2 mm. A uniform grid would waste points. Compartments can each have their own length and properties."
S6 narrative `scaling` — Width and speed
  Say: "Bare axons speed up with the square root of diameter; myelinated ones in proportion to diameter. So a myelinated axon can be 50 times thinner at the same speed. That saves space in the brain's white matter."
S7 reflection `white_matter` — Why so much white matter?
  Say: "A third of the human brain's volume is white matter. Explain why." Model answer: "Long-distance cortical connections need fast, myelinated axons; myelin adds volume but keeps axons thin for their speed, and there are very many of them."
- **Recap:** myelin lowers c_m and g_m; nodes regenerate; saltatory conduction; compartments of different sizes and properties.
- **Quiz:** (1) "Nodes of Ranvier are rich in…" [myelin, Na⁺ channels ✓]. (2) "Myelinated speed scales with diameter as…" [√d, d ✓].

#### t06_02_compartment_length — How long should a compartment be?
- **Book:** §6.2.1 (pp. 207–208): one compartment per internode is not isopotential; static rule L ≤ 0.1λ; dynamic d-λ rule λ_f ≈ ½√(2a/(πf r_L c_m)) (eq 6.1), λ_DC (eq 6.2); worked example a = 1 µm, r_L 100, c_m 1 µF/cm², f = 100 Hz ⇒ λ_100 ≈ 0.399 mm ⇒ 0.04 mm (eqs 6.3–6.4); unanswered "what r_m?".
- **Objectives:** compute λ_100; choose compartment length 0.1·λ_100; see a simulation converge as compartments shrink.
- **Misconception:** "Fewer, bigger compartments only cost a little accuracy." → Too-long compartments distort fast signals badly; the d-λ rule ties length to the fastest frequencies of interest.
- **Prerequisites:** t06_01. **Tier:** needs L-cable, L-lessonfmt (`runs`). **Network:** HH axon 4 mm, radius 1 µm, r_L 100; `runs` with 10, 25, 50, 100, 200 compartments; pulse at left end; run 8 ms.

S1 prediction `predict_lambda100` — Compute λ_100
  Say: "a = 1 µm, r_L = 100 Ω·cm, c_m = 1 µF/cm², f = 100 Hz. λ_100 ≈ ½·√(2a/(π f r_L c_m)) = ?"
  Answer: numeric 0.40 ± 0.02 mm.
  Extras: widget `W-dlambda` (sliders a, f, r_L, c_m → λ_f and suggested compartment length; λ_DC panel lets the learner choose r_m, answering the book's open question with r_m = 3.34 kΩ·cm² ⇒ λ_DC ≈ 0.41 mm).
S2 narrative `rule` — One tenth of λ
  Say: "Rule of thumb: make each compartment at most a tenth of λ_100. Here that is 0.04 mm, exactly the grid spacing used for the axon in Chapter 5."
S3 checkpoint `convergence` — Shrink until it stops changing
  Check: velocity(N) for N = 10, 25, 50, 100, 200: |v(100) − v(200)| < 2% of v(200), |v(10) − v(200)| > 10% (pin).
S4 narrative `one_per_internode` — One compartment per internode?
  Say: "A 2-mm internode as one compartment would pretend the whole internode has one voltage. It does not: the voltage falls along it. So internodes are split into ten 0.2-mm pieces."
S5 reflection `trade` — Accuracy versus cost
  Say: "Why not always use tiny compartments?" Model answer: "Cost grows with the number of compartments (and for explicit methods the step must shrink too); beyond convergence, more compartments add cost but no accuracy."
- **Recap:** λ_f d-λ rule; compartment ≤ 0.1·λ_100; check convergence by refining.
- **Quiz:** (1) "λ_100 for a = 1 µm here is about…" [4 µm, 0.4 mm ✓]. (2) "Recommended compartment length is…" [λ, 0.1·λ_100 ✓].

#### t06_03_compartment_equation — The compartment equation
- **Book:** §6.3 (pp. 208–211: centred vs shifted compartments Fig 6.4; eqs 6.5–6.13; coupling conductance per area g_{µµ′} = a_µ a_{µ′}²/(r_L L_µ(a_{µ′}² L_µ + a_µ² L_{µ′})) (eq 6.11); asymmetry is correct; Fig 6.5), §6.3.1 CN for passive compartments (pp. 212–213: eqs 6.14–6.27), §6.3.2 geometry (p. 214: a = 1 µm, L = 40 µm, r_L 100 ⇒ g = 31.25 mS/cm²), §6.12.1 conductance between unequal compartments (p. 238: eqs 6.66–6.69; r_L squid 34.5, mammal ≈ 200 Ω·cm), §6.13 pseudocode for a linear cable (pp. 238–240: Fig 6.19 regenerates Fig 5.14).
- **Objectives:** compute a coupling conductance; explain why g_{µµ′} ≠ g_{µ′µ} while G is symmetric; show that equal compartments reproduce the grid result.
- **Misconception:** "The coupling from A to B must equal the coupling from B to A." → The conductance G between them is symmetric, but per unit area of each compartment it differs when sizes differ (p. 210).
- **Prerequisites:** t06_02, t05_11. **Tier:** needs L-cable, L-lessonfmt (`trace_rmse`). **Network:** passive cable of t05_11 realised as 241 equal compartments (L 25 µm) via the compartment path; α input at the centre; run 10 ms; overlay `fig5_14a`.

S1 narrative `centres` — Values at centres
  Say: "Each compartment has one voltage, at its centre. Shift the grid by half a step and compartments tile the cable exactly."
  Extras: widget `W-compartment-grid` (Fig 6.4a/b re-drawn).
S2 prediction `predict_g` — A coupling conductance
  Say: "a = 1 µm, L = 40 µm, r_L = 100 Ω·cm. g = a/(2·r_L·L²) in mS/cm² = ?"
  Answer: numeric 31.25 ± 0.5 mS/cm².
  Explain: "10⁻⁴ cm / (2 × 100 × (4×10⁻³ cm)²) = 0.03125 S/cm². About 100 times the HH leak conductance."
S3 narrative `asymmetry` — Not a mistake
  Say: "Between a big and a small compartment the same current flows both ways, so the conductance G is symmetric. But per square centimetre, the small compartment feels it far more. So g_{µµ′} ≠ g_{µ′µ}."
  Extras: widget `W-coupling` (two cylinders with sliders a, L each; shows R (eq 6.12), G, g_{µµ′}, g_{µ′µ}).
S4 checkpoint `equals_grid` — Same as the grid
  Check: trace_rmse(compartment run vs t05_11 grid run) < 1e-9 mV (book-gap L-cable acceptance: compartment code reproduces Fig 5.14).
S5 narrative `units_note` — Units and slips
  Say: "Erratum notes: the book calls g a 'resistance density' (it is a conductance density), and the Fig 6.19 cable is 6.0 mm, not 5 mm."
S6 reflection `soma_dendrite` — Thick meets thin
  Say: "A thick soma joins a thin dendrite. Which one's voltage changes more when current flows between them?" Model answer: "The thin dendrite's: the same current spread over its smaller membrane area means a larger change per area (larger g_{µµ′} from its side)."
- **Recap:** compartments with their own L, a; G symmetric, g per area asymmetric; equal compartments = grid.
- **Quiz:** (1) "g for a = 1 µm, L = 40 µm, r_L 100 is…" [31.25 mS/cm² ✓, 3.1 S/cm²]. (2) "Which is symmetric?" [G ✓, g per area].

#### t06_04_active_compartments — Active compartments
- **Book:** §6.4 (pp. 214–216: eqs 6.31–6.34; Fig 6.6 two HH compartments; Fig 6.7 coupling graph: only V nodes link compartments; gates local and parallelisable), §6.4.1 CN for active compartments (pp. 216–218: σ₁, σ₂, γ; eqs 6.35–6.47), §6.14 pseudocode (pp. 240–242: Fig 6.20 regenerates Figs 5.16–5.17; listing bugs noted).
- **Objectives:** extend compartments with HH currents; explain which variables couple across compartments; reproduce the Chapter 5 propagation with compartments.
- **Misconception:** "Every variable of every compartment is coupled to every other." → Only voltages couple to neighbours; gates are local, which is why they can be updated in parallel (Fig 6.7).
- **Prerequisites:** t06_03, t05_12. **Tier:** needs L-cable. **Network:** t05_12's axon built with 101 compartments of 40 µm; run 8 ms; overlays `fig5_16a`.

S1 narrative `backbone` — The backbone
  Say: "Each compartment has a voltage and three gates. Voltages talk to neighbours (the backbone). Gates only talk to their own voltage."
  Extras: widget `W-coupling-graph` (Fig 6.7 re-drawn for N = 5; hover a node to see its equation).
S2 prediction `predict_same` — Same answer?
  Say: "We rebuild Chapter 5's axon from 101 equal compartments. Will the spike travel at the same speed?"
  Answer: choice — (a) yes ✓, (b) no.
S3 checkpoint `same_speed` — Same speed
  Check: velocity equals t05_12's within 1% (pin); vmax within 0.5 mV.
S4 narrative `parallel_gates` — Parallel gates
  Say: "Because gates are local, a computer can update all of them at once, for example on a graphics card. Only the voltage solve links the compartments."
S5 reflection `code_bugs` — Reading code critically
  Say: "The book's pseudocode for this part has a few index slips (it was a draft). Why are reference outputs useful when code has bugs?" Model answer: "You can compare your program's output with trusted curves; matching numbers catch bugs that reading alone misses."
- **Recap:** i_m = σ₁V − σ₂ per compartment; voltages couple, gates are local; compartments reproduce the grid model.
- **Quiz:** (1) "Which variables couple neighbouring compartments?" [m, h, n; V ✓]. (2) "Gate updates can be done…" [in parallel ✓, only sequentially].

#### t06_05_compartment_accuracy — One big compartment spoils the spike
- **Book:** §6.4.2 (pp. 219–220): the 4-mm axon with one 0.2-mm compartment at 1.06 mm (total 4.16 mm); Fig 6.8 at t = 3 ms: centre values (two APs ≈ +37 mV; left one coarse) and interpolated boundary values (left peak clipped to ≈ +30 mV); isopotential vs linear-interpolation assumptions.
- **Objectives:** see how one oversized compartment degrades a spike; compare with its mirror image; interpolate boundary values.
- **Misconception:** "A model's error is spread evenly; one coarse piece hardly matters." → One coarse compartment visibly distorts the spike passing through it (Fig 6.8).
- **Prerequisites:** t06_04. **Tier:** needs L-cable, L-instruments (profile), L-lessonfmt. **Network:** the t06_04 axon with compartment 27 lengthened to 200 µm (segment table: 26 × 40 µm, 1 × 200 µm, 74 × 40 µm); APs from both ends; run 3 ms; overlay `fig6_8a|b`.

S1 prediction `predict_mirror` — Mirror images?
  Say: "Two spikes start at opposite ends of a symmetric axon, except one compartment on the left is 5 times longer. At 3 ms, will the two spikes look alike?"
  Answer: choice — (a) identical, (b) the left one looks coarser ✓.
S2 checkpoint `distorted` — Fig 6.8
  Check: profile at 3 ms: both peaks in [33, 40] mV; RMS difference between the left spike and the mirrored right spike > 3 × the same measure with all compartments equal (book-gap L-cable acceptance 8).
S3 manipulation `shrink_it` — Make it normal again
  Say: "Set the long compartment back to 40 µm and compare."
  Learner: seg2_len_um [40..400 step 20]. Expect 40. Check: mirror RMS < 0.5 mV (pin).
S4 narrative `interpolate` — Values between centres
  Say: "We only know voltages at centres. Between them the plot draws straight lines. Near a big compartment that hides the true shape."
S5 reflection `adaptive` — Where to be fine
  Say: "Where in a neuron would you use the smallest compartments?" Model answer: "Where voltage changes fastest in space and time: the spike initiation zone, nodes, thin branches and near inputs."
- **Recap:** one oversized compartment distorts the spike; compare with a mirror to see error; boundary values are interpolations.
- **Quiz:** (1) "The distorted spike in Fig 6.8 is on the side with…" [the big compartment ✓, the small ones]. (2) "Compartments are assumed…" [isopotential ✓, empty].

#### t06_06_myelinated_axon — A myelinated axon
- **Book:** §6.5 (pp. 220–223): Fig 6.9; Table 6.1 (unmyelinated 1.6 mm in 40 × 40 µm; myelin 2 mm in 10 × 0.2 mm; node 3 µm in 1); Table 6.2 (radius 2 µm; c_m: myelin 0.005×; g_Na, g_K: unmyelinated 2×, myelin 0, node 10×; g_leak: 2×, 0.005×, 10×); 10 internodes + 9 nodes ⇒ 189 compartments (≈ 23.2 mm); footnote 5 (2× density needed; ≈ 1.5 ms regeneration window); vectorised σ (eqs 6.48–6.51); Fig 6.10 (snapshots at 2, 4, 6 ms); §6.5.1 implementation notes (object vs vector; no type tests); §6.5.2 unfinished capacitance formula (≈ 200 wraps; eqs 6.52–6.54).
- **Objectives:** build the book's myelinated axon; reproduce Fig 6.10; find conduction failure when densities are too low; see why vectors beat type tests.
- **Misconception:** "Any myelinated axon conducts faster; the details do not matter." → Conduction can fail: the spike must be regenerated within about 1.5 ms of leaving the myelin, which needed doubled channel densities in the bare segments (p. 223).
- **Prerequisites:** t06_05, t06_01. **Tier:** needs L-cable, L-instruments, L-lessonfmt. **Network:** N-CABLE with 21 segments per Tables 6.1–6.2 (bare 1.6 mm ×2, myelin 2 mm ×10, node 3 µm ×9), HH, r_L 100, θ 0.5, Δt 0.02; pulse at the left end; run 8 ms; overlays `fig6_10_2ms|4ms|6ms`.

S1 narrative `build` — Build it from tables
  Say: "Three kinds of segment: bare axon at both ends, ten 2-mm myelinated internodes, nine 3-µm nodes. 189 compartments in all."
  Extras: interactive Tables 6.1–6.2 (editable copies bound to the segment parameters; resets to the book's values).
S2 prediction `predict_snapshot` — At 4 ms
  Say: "At 2 ms the spike is still in the left bare segment. At 6 ms it is near the right end. What does the myelinated part look like at 4 ms?"
  Answer: choice — (a) one sharp spike in the middle, (b) the whole myelinated stretch depolarised at once, rising toward the right ✓, (c) flat at rest.
S3 checkpoint `fig610` — Three snapshots
  Check: front positions at 2, 4, 6 ms within 0.5 mm of the L-harness reference (book-gap L-cable acceptance 6); at 2 ms peak ≈ +40 mV near x ≈ 1.2 mm; at 6 ms peak near x ≈ 22.8 mm (pin).
S4 checkpoint `node_times` — Node arrival times
  Check: cross_time at the 9 nodes increases monotonically; mean myelinated velocity ≥ 5× the bare-segment velocity (book-gap acceptance 6).
S5 challenge `failure` — Make it fail
  Say: "Set the bare segments' channel densities back to 1× HH. Does the spike reach the right end?"
  Learner: seg20_gna_scale, seg20_gk_scale, seg20_gl_scale [0.5..3 step 0.5]. Check: spike_count at the last compartment = 0 when scale = 1 (pin; book footnote 5).
  Explain: "Leaving the myelin, the voltage decays from about +40 to −50 mV in about 1.5 ms. With too few channels the bare axon cannot fire in time."
S6 narrative `implementation` — Vectors, not type tests
  Say: "Store each property as a vector over compartments instead of asking 'is this a node?' at every step. It is faster and runs in parallel, at the cost of some memory."
S7 narrative `unfinished` — An unfinished calculation
  Say: "The book starts to derive myelin's capacitance from about 200 wraps (capacitors in series: c_m/200) but does not finish. Table 6.2's factor 0.005 = 1/200 is that estimate."
S8 reflection `design` — Design trade-offs
  Say: "Why might evolution use many short internodes rather than a few very long ones?" Model answer: "The passive spread must still be above threshold at the next node within the regeneration window; too long an internode lets the voltage decay too far, so conduction would fail."
- **Recap:** 189-compartment myelinated axon; myelin region depolarises nearly at once; ≥ 5× faster; failure if regeneration is too weak.
- **Quiz:** (1) "Table 6.2 scales myelin capacitance by…" [10, 0.005 ✓]. (2) "Why were bare-segment densities doubled?" [to regenerate the spike in time ✓, to slow it down].

#### t06_07_branching — Branching cables and Hines numbering
- **Book:** §6.6 (pp. 225–228: trees; Hines numbering by depth-first post-order, root N, children before parents; Fig 6.11 six-compartment tree and adjacency matrix (caption/text root mismatch); Fig 6.12 four-compartment tree; Kirchhoff at branch points; eq 6.55), §6.6.1 (pp. 228–230: FE/BE/CN matrices for trees, eqs 6.56–6.63, explicit 4×4 D eq 6.59), §6.6.2 (pp. 230–231: segments subdivided, Fig 6.13 numbering, Fig 6.14 augmented adjacency with boundary placeholders).
- **Objectives:** number a tree so every compartment has one parent with a higher number; write its adjacency matrix; see the "one entry right of the diagonal per row" pattern.
- **Misconception:** "Branches need a completely different solver." → With Hines numbering, a branched tree gives a matrix almost as easy to solve as a chain (p. 228).
- **Prerequisites:** t06_03. **Tier:** needs L-tutorial-ui (`W-hines-numbering`), L-cable (S5). **Network:** none for S1–S4; S5: N-CABLE 3-segment Y (parent with two children), passive, injection in one child.

S1 narrative `tree` — A tree of cylinders
  Say: "Dendrites branch. Treat each piece as a compartment. At a branch point, the currents from all neighbours must add to zero (Kirchhoff)."
S2 manipulation `number_it` — Number the tree
  Say: "Number the six compartments so each one's parent has a higher number. Start from the leaves; finish at the root."
  Extras: widget `W-hines-numbering` (pure UI: Fig 6.11/6.13 trees; learner clicks compartments in order; validator checks post-order; shows the adjacency matrix filling in). Check (widget): numbering valid (every child < parent).
S3 prediction `predict_pattern` — The matrix pattern
  Say: "With Hines numbering, how many non-zero entries are to the right of the diagonal in each row?"
  Answer: choice — (a) at most one ✓, (b) two, (c) any number.
S4 narrative `erratum` — A root mix-up
  Say: "Erratum: Fig 6.11's caption says compartment 1 is the root; the text and matrix use compartment 6. Either is allowed if you renumber."
S5 checkpoint `kirchhoff_branch` — Current splits at a branch
  Sim: Y-shaped passive tree, injection in child 1. Check: steady voltage at the branch point is continuous (|v_parent_end − v_child_start| < 0.01 mV); v in child 2 decays from the branch point (pin).
S6 reflection `why_post_order` — Why leaves first?
  Say: "Why must children get smaller numbers than their parent?" Model answer: "Elimination then works from leaves toward the root, folding each child into its single parent without creating new non-zeros."
- **Recap:** trees of compartments; Hines (post-order) numbering; one parent → one upper entry per row; Kirchhoff at branch points.
- **Quiz:** (1) "In Hines numbering the root gets…" [1, N ✓]. (2) "Each row of a Hines matrix has at most … upper entries." [1 ✓, 3].

#### t06_08_branched_example — A branched dendrite responds
- **Book:** §6.7 (pp. 231–233): Fig 6.13 topology with 4 × 1-mm segments of 40 compartments (N = 160), passive (Fig 6.19 parameters), α input at compartment 61; Dirichlet vs sealed ends; Fig 6.15 snapshots at 2.5 and 10 ms (Dirichlet peak ≈ 5.7 mV; sealed ≈ 6.2 mV; sealed 10-ms profile ≈ 2.4 mV); §6.15 pseudocode (pp. 243–244: Figs 6.21–6.24; caption and sign errata).
- **Objectives:** run a branched passive tree; compare Dirichlet and sealed tips; read a tree's voltage plotted on a line (the jump at x = 1 is two unconnected ends).
- **Misconception:** "A plot with a jump means the voltage is discontinuous." → In Fig 6.15 the jump at x = 1 is where two different branch tips are drawn side by side; along real connections voltage is continuous.
- **Prerequisites:** t06_07, t05_11. **Tier:** needs L-cable, L-instruments (profile over a tree), L-lessonfmt. **Network:** N-CABLE 4 segments × 40 compartments (25 µm each), seg1 → seg3, seg2 → seg3, seg3 → seg4, radius 2 µm, passive (r_L 200, g_m 0.05), α input at compartment 61; `runs` Dirichlet tips (V = 0 at compartments 1, 41, 160) vs sealed; run 10 ms; overlays `fig6_15a|b`.

S1 prediction `predict_sealed_higher` — Sealed or open tips?
  Say: "Sealed tips keep charge in; open (clamped) tips let it out. Which gives the higher peak?"
  Answer: choice — (a) sealed ✓, (b) clamped, (c) the same.
S2 checkpoint `fig615` — Snapshots
  Check: Dirichlet and sealed profiles at 2.5 and 10 ms within 1% of the reference (book-gap L-cable acceptance 7); sealed peak at 2.5 ms > Dirichlet peak (≈ 6.2 vs ≈ 5.7 mV; pin).
S3 narrative `reading_plot` — Reading a tree on a line
  Say: "The plot lines up segments 1, 2, 3, 4 from left to right. At x = 1 the end of segment 1 sits next to the start of segment 2, but they are not connected. The jump there is expected."
  Extras: tree view (L-instruments optional) colouring compartments by voltage.
S4 checkpoint `continuity` — Continuous at the branch point
  Check: |v[40] − v[81]| and |v[80] − v[81]| small (< 0.3 mV at 2.5 ms; pin).
S5 reflection `tips_biology` — Real tips
  Say: "Which boundary condition fits a real dendrite tip better, and why?" Model answer: "Sealed: the membrane closes the tip, so no current flows out of the end; clamped ends are a numerical convenience."
- **Recap:** branched passive tree; sealed tips keep charge (higher, longer response); plotted jumps can be unconnected tips.
- **Quiz:** (1) "Sealed-end boundary means…" [V = 0, zero slope ✓]. (2) "Compartment 40 connects to…" [41, 81 ✓].

#### t06_09_hines_algorithm — Hines's algorithm
- **Book:** §6.8 (p. 233), §6.8.1 Hines matrix (pp. 233–235: definition (non-zero diagonal, structural symmetry, at most one upper entry per row); Fig 6.16 system for Fig 6.11 with parent array p = [3, 3, 6, 6, 6, 0]; Fig 6.17 pseudocode (forwardElim, backSubst; erratum: use x_{p[i]} not x_{i+1}); O(n) time; Table 6.3; Fig 6.18), §6.9.1 stability (pp. 235–237: diagonal dominance eq 6.65).
- **Objectives:** perform forward elimination along parents; back-substitute using parents; verify against a dense solve; know the time/space costs.
- **Misconception:** "Branching makes the solve as expensive as a full matrix." → Hines elimination is O(n), like the tridiagonal case, when numbered properly.
- **Prerequisites:** t06_07, t05_13. **Tier:** needs L-tutorial-ui (`W-hines`). **Network:** none (pure UI); optional S5 uses L-cable's built-in check.

S1 narrative `definition` — A Hines matrix
  Say: "A Hines matrix has a non-zero diagonal, mirror-image zero patterns, and at most one entry right of the diagonal in each row: the compartment's parent."
S2 manipulation `eliminate` — Eliminate along parents
  Say: "Step through elimination for the six-compartment tree. Each row folds into its parent's row; only diagonals and right-hand sides change."
  Extras: widget `W-hines` (pure UI: Fig 6.16 matrix, parent array; each click = one forwardElim step, reproducing Table 6.3; then backSubst; graded: learner predicts which entry changes next). Check (widget): learner completes elimination with ≤ 1 wrong prediction.
S3 prediction `predict_bug` — Spot the bug
  Say: "The book's back-substitution uses x_{i+1}. For a branched tree, which value should row i use?"
  Answer: choice — (a) x_{i+1}, (b) x_{p[i]}, its parent ✓.
  Explain: "x_{i+1} works only for a chain. For trees, use the parent. Erratum noted."
S4 narrative `cost` — Cost
  Say: "Work grows in proportion to the number of compartments. Storing the full matrix would waste n² memory; a parent array and three vectors are enough."
S5 checkpoint `dense_equal` — Same as a dense solve `requires: [L-cable]`
  Check: L-cable's internal check reports Hines solve = dense solve to 1e-10 on a 160-compartment tree (book-gap acceptance 7).
S6 reflection `numbering_matters` — Why numbering matters
  Say: "What goes wrong if a parent has a smaller number than its child?" Model answer: "Eliminating would add entries in new places (fill-in), losing the one-parent pattern and the O(n) cost."
- **Recap:** Hines matrix definition; eliminate child → parent; back-substitute from root via parents; O(n); diagonal dominance.
- **Quiz:** (1) "p[i] gives…" [the parent of i ✓, the child]. (2) "Back-substitution starts at…" [the root ✓, leaf 1].

#### t06_10_whole_neuron — Assembling a neuron
- **Book:** §6.10 summing up (p. 237: replace segment 4 by an active axon, enlarge the last compartment of segment 3 as a soma; synapses come next; NeuroML), §6.10.1 soma as an equal-area cylinder; §6.11 annotated bibliography (Mascagni and Sherman); §6.16 alternative derivation (pp. 243–251: ΔV formulation, eqs 6.70–6.104; staggered algorithm §6.16.1; branched version §6.16.2; leftover "old example").
- **Objectives:** build soma + dendrites + axon; send a dendritic input to the soma and out along the axon; know the ΔV formulation as an equivalent route.
- **Misconception:** "Where a synapse sits on the dendrite does not matter." → Distance and branching attenuate and delay inputs; the same input may fire the cell from near the soma but not from a distant tip.
- **Prerequisites:** t06_08, t06_06. **Tier:** needs L-cable. **Network:** N-CABLE: two passive dendrite segments (1 mm, 40 compartments each) → soma (cylinder of equal area to a 20-µm sphere: L = 20 µm, radius 10 µm, active HH) → axon (2 mm, 50 compartments, HH); α current input at a dendritic compartment chosen by the learner (`inj1_comp`); run 15 ms.

S1 narrative `assemble` — Put the pieces together
  Say: "A neuron: branched dendrites (passive here), a soma, and an axon with spiking channels. Model the soma as a short, wide cylinder with the same surface as a sphere."
S2 prediction `predict_location` — Near or far?
  Say: "The same synaptic current is injected close to the soma, then at a far tip. Which one fires the axon?"
  Answer: choice — (a) both, (b) only the near one ✓, (c) only the far one.
S3 checkpoint `near_fires` — Near input fires the axon
  Sim: inj1_comp near the soma, amplitude chosen (pin) so that it just fires. Check: spike at the axon end (cross_time(v[last], 0 mV) defined).
S4 manipulation `far_input` — Move it away
  Learner: inj1_comp [0..79]. Expect 0 (far tip). Check: no spike at the axon end; soma vmax lower by ≥ 5 mV than in S3 (pin).
S5 narrative `delta_v` — Another way to write it
  Say: "The book's last pages derive the same method by solving for the change ΔV each step (as in Dayan and Abbott). It gives the same results; use whichever is clearer to you."
  Extras: reading card summarising eqs 6.70–6.95 with a side-by-side of V^{n+1} vs ΔV forms.
S6 narrative `next` — Where to go next
  Say: "Real neuron shapes can be loaded from files (NeuroML). Synapses on dendrites (Unit 3) plus active channels in dendrites make neurons into rich computers. Chapter 7 now looks at spiking through the lens of dynamical systems."
S7 reflection `dendrites_compute` — Do dendrites compute?
  Say: "Chapter 1 suggested important computation happens in dendrites. Using this unit, give one reason why." Model answer: "Inputs at different places are attenuated and delayed differently and interact non-linearly with active channels, so the tree itself filters and combines inputs before the soma decides."
- **Recap:** soma as equal-area cylinder; dendrites → soma → axon; input location matters; ΔV formulation is equivalent.
- **Quiz:** (1) "A 20-µm sphere's equal-area cylinder of radius 10 µm has length…" [20 µm ✓, 10 µm]. (2) "A distant dendritic input arrives at the soma…" [larger and earlier, smaller and later ✓].

---

## 7. Lesson scripts, Unit 7 — Dynamical System Models of Neural Spiking (Chapter 7, pp. 253–280)
Unit goal: see spiking as the motion of a point in a phase plane; classify equilibria with eigenvalues; explain excitability and the type II onset of HH (Unit 4) as a Hopf bifurcation, and the type I onset of the Izhikevich RS cell as a saddle-node. Models come from L-ch7 (`book.linear_osc`, `book.damped_spring`, `book.vanderpol`, `book.fhn`, `book.lotka_volterra`, `book.lorenz`; dimensionless states, book time units mapped to ms, RK4, initial conditions as parameters; `fhn` has `I`, `ramp_rate`, `t_ramp`). Phase-plane instruments come from L-instruments (`phase` X–Y plot of two probes, `vector_field`, `nullclines` from the component IR via `bionet-analysis`, `equilibria` with Jacobian/eigen classification readout, `bifurcation_scan`). Reference numbers: book-gap Appendix B (verified RK4).

#### t07_01_state_space — State, phase space and trajectories
- **Book:** §7.1 (pp. 253–255): conductance models vs dynamical-system view; state variables, order, coupled and autonomous systems (eqs 7.1–7.2); HH is 4-D and reducible to 2-D (fast voltage + slow recovery); phase space, vector and direction fields, trajectories.
- **Objectives:** describe a 2-D system as two coupled rate rules; read a direction field; draw a trajectory by following arrows; know that trajectories of an autonomous system never cross.
- **Misconception:** "A trajectory in the phase plane is a path through space over time, so it can cross itself." → In an autonomous system each point has one direction, so trajectories never cross (p. 257).
- **Prerequisites:** t04_05, t02_10. **Tier:** needs L-ch7, L-instruments (`phase`, `vector_field`). **Network:** N-2D `book.linear_osc` (ẋ1 = x2, ẋ2 = −2x1), initial (1, 0); dt 0.01; run 10 (time units, mapped to ms).

S1 narrative `state` — The state of a system
  Say: "The state is the list of numbers that tells you everything about a system now. For a swinging spring: position and speed. For the reduced HH neuron: voltage and a slow recovery variable."
S2 narrative `field` — Arrows everywhere
  Say: "At every point of the plane the equations give a direction: where the state moves next. Draw small arrows and you get a direction field. A trajectory follows the arrows."
  Extras: widget `W-field` (pure UI: click a start point on the direction field of ẋ1 = x2, ẋ2 = −2x1; trajectory drawn by RK4).
S3 prediction `predict_path` — Follow the arrows
  Say: "Start at (1, 0). Which way does the state go first?"
  Answer: choice — (a) up, (b) down (x2 becomes negative) ✓, (c) right.
  Explain: "ẋ2 = −2·1 = −2 < 0, and ẋ1 = 0: straight down at first, then curving: clockwise."
S4 checkpoint `trajectory` — Run it
  Sim: instruments phase (x1, x2) + vector_field. Check: probe_at(x2, 0.1) < 0; trajectory returns within 1e-3 of (1, 0) at t = 4.443 (one period, see t07_02) (L-ch7 acceptance).
S5 narrative `no_crossing` — No crossings
  Say: "The equations do not mention time, so the system is autonomous. If two paths crossed, the crossing point would need two directions. Impossible. So paths never cross."
S6 reflection `why_2d` — Why reduce to two?
  Say: "Why do modellers like to reduce HH's four variables to two?" Model answer: "Two-dimensional systems can be drawn and understood completely in a plane; the essential spike mechanism (fast voltage, slow recovery) survives."
- **Recap:** state variables; ẋ = f(x); direction field; trajectories follow arrows and never cross (autonomous).
- **Quiz:** (1) "An nth-order system has … state variables." [1, n ✓, 2n]. (2) "Autonomous means the rules…" [do not depend explicitly on time ✓, have no input].

#### t07_02_linear_oscillator — A spring: the linear oscillator
- **Book:** §7.2 (p. 255), §7.2.1 (pp. 255–258): mass-spring mẍ + kẋ + ax = 0 (eq 7.3), first-order form (eqs 7.4–7.5), undamped a = 2, m = 1 (eq 7.6), Fig 7.1 (ellipses from (1, 0) and (1, 1); time course), solution x1 = cos(√2 t), x2 = −√2 sin(√2 t) (eq 7.7), period 2π/√2 ≈ 4.44, centre, fixed point at the origin.
- **Objectives:** convert a second-order equation into two first-order ones; reproduce Fig 7.1; measure the period; see that each start point keeps its own ellipse (a centre, neutrally stable).
- **Misconception:** "All oscillations settle into one preferred size." → A linear (undamped) oscillator keeps whatever amplitude it started with; only nonlinear systems have limit cycles (p. 259).
- **Prerequisites:** t07_01. **Tier:** needs L-ch7, L-instruments. **Network:** two pops `osc_a` (1, 0) and `osc_b` (1, 1) of `book.linear_osc`; `spring` `book.damped_spring` (k damping param) for S6; dt 0.01; run 20; overlay `fig7_1`.

S1 narrative `two_first_order` — One second-order equation, two first-order ones
  Say: "Newton's law for a spring involves acceleration, a second derivative. Name the speed as a second variable and you get two first-order equations: position changes by speed; speed changes by force."
  Extras: equation cards eqs 7.3 → 7.6.
S2 prediction `predict_period` — The period
  Say: "The solution is x1 = cos(√2·t). After what time does it repeat?"
  Answer: numeric 4.44 ± 0.05.
S3 checkpoint `fig71` — Two ellipses
  Check: `period`(osc_a.x1) = 4.443 ± 0.01; max|x1 − cos(√2 t)| < 1e-6 over 20 units (book-gap L-ch7 acceptance); amplitude of osc_b.x1 = √(1 + 1/2) = 1.225 ± 0.001 (energy conserved: x1² + x2²/2 constant); overlay fig7_1.
S4 narrative `centre` — A centre
  Say: "Every start point gives its own closed ellipse, nested inside each other. The origin, where both rates are zero, is a fixed point. This pattern is called a centre."
S5 prediction `predict_push` — A small push
  Say: "We nudge the spring from (1, 0) to (1.1, 0). Does it return to the old ellipse?"
  Answer: choice — (a) yes, (b) no, it stays on a new, slightly bigger ellipse ✓.
S6 manipulation `damping` — Add friction
  Say: "Give the spring some friction (k = 0.3). What happens to the ellipse?"
  Learner: spring.k [0..2 step 0.1]. Expect 0.3. Check: amplitude at t = 20 < 0.5 × initial (inward spiral; pin).
S7 reflection `neuron_link` — Back to neurons
  Say: "Why is a linear oscillator a poor model of a spiking neuron?" Model answer: "Its amplitude depends on the start and any perturbation changes it permanently; real spikes have a fixed, self-restoring shape."
- **Recap:** 2nd-order → 2 first-order; x1 = cos(√2 t), period 4.44; centre: nested ellipses; damping → inward spiral.
- **Quiz:** (1) "The undamped spring's fixed point is…" [stable spiral, centre ✓]. (2) "Perturbing a centre…" [returns to the old orbit, moves to a new orbit ✓].

#### t07_03_van_der_pol — Van der Pol: an oscillator that keeps its size
- **Book:** §7.2.2 first part (pp. 258–260): ẍ + c(x² − 1)ẋ + x = 0 (eq 7.8; negative damping for |x| < 1), Liénard transformation (eqs 7.9–7.10), c = 3 (eq 7.11), Fig 7.2 (trajectories from (1, 0) and (−1, 0) converge to one limit cycle; non-sinusoidal time course), stable attractor, intrinsic oscillator.
- **Objectives:** see a limit cycle attract trajectories from inside and outside; contrast with the linear centre; describe the relaxation (fast–slow) shape.
- **Misconception:** "Oscillations need an outside push to keep going." → The van der Pol system oscillates by itself (intrinsic) and returns to the same cycle after any disturbance (p. 259).
- **Prerequisites:** t07_02. **Tier:** needs L-ch7, L-instruments. **Network:** `vdp_in` (1, 0), `vdp_out` (−1, 0), `vdp_far` (3, 1) of `book.vanderpol` c 3; run 30; overlay `fig7_2a|b`.

S1 narrative `negative_damping` — Damping that changes sign
  Say: "Van der Pol replaced the spring's friction by c(x² − 1). Small swings (|x| < 1) get negative friction and grow. Big swings get positive friction and shrink. They meet at one size."
S2 prediction `predict_converge` — Inside and outside
  Say: "One trajectory starts inside, one outside. Where do they end up?"
  Answer: choice — (a) on two different loops, (b) on the same loop ✓, (c) at the origin.
S3 checkpoint `limit_cycle` — One cycle
  Check: period of x1 for all three pops = 8.86 ± 0.05 after t = 15 (book-gap L-ch7); peak |x1| of all three equal within 0.01 after t = 15 (≈ 2.0; pin).
  Watch: phase plot (Fig 7.2a) and time course (Fig 7.2b: fast jumps, slow drifts).
S4 narrative `attractor` — A stable attractor
  Say: "This loop is a limit cycle. Nearby trajectories are pulled onto it: it is a stable attractor. Limit cycles exist only in nonlinear systems."
S5 manipulation `kick` — Kick it
  Say: "Start far outside, at (3, 1)."
  Check: vdp_far joins the same cycle within 2 periods (|x1 peak − 2.0| < 0.02 at t > 20; pin).
S6 reflection `heart` — Hearts and circuits
  Say: "Van der Pol's equation has modelled heartbeats and electronic circuits. What property makes it suitable?" Model answer: "A self-sustained rhythm with a fixed amplitude that recovers after disturbances."
- **Recap:** negative damping for small, positive for large swings; one stable limit cycle (period 8.86 for c = 3); relaxation shape.
- **Quiz:** (1) "A limit cycle is…" [a family of nested loops, an isolated attracting loop ✓]. (2) "For |x| < 1 the van der Pol damping is…" [positive, negative ✓].

#### t07_04_fhn_excitability — FitzHugh-Nagumo: rest or fire
- **Book:** §7.2.2 neuronal excitability and bifurcations (pp. 260–262): FitzHugh-Nagumo (Bonhoeffer-van der Pol) general form (eq 7.12), a = 0.7, b = 0.8, c = 3 (eq 7.13); input parameter I (inward current; here negative I drives firing); Fig 7.3 (I = −0.4: limit cycle from (1, 0) and (0, 1)); Fig 7.4 (I = 0: stable equilibrium ≈ (1.2, −0.62)); definition of a bifurcation.
- **Objectives:** switch a model neuron between rest and repetitive firing with one parameter; locate the resting equilibrium; define a bifurcation.
- **Misconception:** "A neuron's resting state and its firing are separate mechanisms." → One system, two regimes: changing I changes the stability of the equilibrium and a limit cycle appears (p. 261).
- **Prerequisites:** t07_03. **Tier:** needs L-ch7, L-instruments. **Network:** `fhn_rest` (I 0) and `fhn_fire` (I −0.4), each from (1, 0); `fhn_b` from (0, 1); run 40; overlays `fig7_3`, `fig7_4`.

S1 narrative `excitable` — Excitable
  Say: "A neuron rests until input pushes it into firing. FitzHugh made van der Pol's oscillator excitable by adding an input I and a slow recovery variable. x1 plays the voltage."
  Extras: equation card eq 7.13 with explain sliders (I).
S2 prediction `predict_two_I` — Two inputs
  Say: "With I = 0 and with I = −0.4 (in this model a negative I is the depolarising input), which one oscillates?"
  Answer: choice — (a) I = 0, (b) I = −0.4 ✓, (c) both.
S3 checkpoint `rest` — Rest at I = 0
  Check: probe_at(fhn_rest.x1, 40) = 1.199 ± 0.005 and probe_at(fhn_rest.x2, 40) = −0.624 ± 0.005 (book-gap L-ch7; book "≈ (1.2, −0.62)").
S4 checkpoint `fire` — Fire at I = −0.4
  Check: period(fhn_fire.x1) = 11.23 ± 0.05 after t = 15; fhn_fire and fhn_b reach the same cycle (peak x1 equal within 0.01) (book-gap L-ch7).
S5 narrative `bifurcation` — A bifurcation
  Say: "Somewhere between I = 0 and I = −0.4 the resting point loses stability and the cycle appears. A small change of a parameter causing a qualitative change of behaviour is a bifurcation."
S6 challenge `find_edge` — Find the edge
  Say: "Find a value of I (to 0.01) where the model just starts to oscillate."
  Learner: fhn_rest.I [−1..0.5 step 0.01]. Check: oscillation amplitude > 1 for the chosen I and the next value toward 0 does not oscillate (pin; linear Hopf point ≈ −0.346, observed onset between −0.33 and −0.45 depending on start; book-gap L-ch7).
S7 reflection `rest_is_equilibrium` — What rest means
  Say: "In this picture, what is a 'resting neuron'?" Model answer: "A stable equilibrium of the dynamical system: small disturbances decay back to it."
- **Recap:** FHN = excitable van der Pol with input I; I = 0 → stable equilibrium (1.199, −0.624); I = −0.4 → limit cycle (period 11.23); bifurcation = qualitative change.
- **Quiz:** (1) "At I = 0 FHN…" [oscillates, rests ✓]. (2) "A bifurcation is…" [a fixed point, a qualitative change as a parameter varies ✓].

#### t07_05_other_systems — Predators, prey and chaos
- **Book:** §7.2.3 (pp. 262–263): Lotka-Volterra (eq 7.14: lagged oscillations of rabbits and foxes), Lorenz (eq 7.15: 3-D, chaos, impossible in 2-D, long-term unpredictability).
- **Objectives:** see oscillations in a population model; see sensitive dependence on initial conditions in a 3-D system; know why chaos needs ≥ 3 dimensions.
- **Misconception:** "A deterministic system is always predictable." → Chaotic systems are deterministic yet tiny differences grow exponentially, making long-term detail unpredictable.
- **Prerequisites:** t07_03. **Tier:** needs L-ch7, L-instruments. **Network:** `lv` book.lotka_volterra (a 1, α 0.5, c 1, γ 0.5; start (2, 1)); `lz1`, `lz2` book.lorenz (σ 10, r 28, b 8/3), starts differing by 1e-8; run 40.

S1 narrative `rabbits_foxes` — Rabbits and foxes
  Say: "Many rabbits feed many foxes. More foxes eat more rabbits. Fewer rabbits starve the foxes. Then rabbits recover. Both populations cycle, the foxes lagging behind."
S2 checkpoint `lv_cycle` — The cycle
  Check: invariant V = γx1 − c ln x1 + αx2 − a ln x2 conserved to 1e-4 (book-gap L-ch7); fox peak lags rabbit peak (t_of_max(x2) > t_of_max(x1) within one cycle; pin).
S3 prediction `predict_lorenz` — Twins
  Say: "Two Lorenz systems start 0.00000001 apart. After 40 time units, how far apart are they?"
  Answer: choice — (a) still 1e-8, (b) about as far apart as the attractor is wide ✓.
S4 checkpoint `chaos` — Sensitive dependence
  Check: |lz1.x1| < 30 throughout (bounded); |lz1.x1 − lz2.x1| at t = 40 > 1 (book-gap L-ch7).
S5 narrative `why_3d` — Why three dimensions?
  Say: "In a plane, paths cannot cross, so they can only settle, cycle, or run off. Chaos needs room to fold: at least three dimensions. Some scientists think brains may show chaotic dynamics."
S6 reflection `weather` — Forecasts
  Say: "Lorenz built his model for weather. What does it say about long-range forecasts?" Model answer: "Small measurement errors grow quickly, so detailed long-range forecasts are impossible, though the overall character (the attractor) is predictable."
- **Recap:** Lotka-Volterra: lagged population cycles (conserved quantity); Lorenz: bounded chaos, sensitive to initial conditions; chaos needs ≥ 3-D.
- **Quiz:** (1) "Chaos can occur in a 2-D autonomous system." [true, false ✓]. (2) "In Lotka-Volterra the predator peak comes…" [before, after ✓ the prey peak].

#### t07_06_linear_systems — Linear systems, eigenvalues and the trace-determinant map
- **Book:** §7.3 (pp. 263–265: matrix form ẋ = Mx + b (eqs 7.16–7.18); equilibrium x_eq = −M⁻¹b (7.19–7.20); shift to homogeneous form (7.21–7.25)), §7.3.1 (pp. 265–270: x = ξe^{λt}, eigenvalue equation (7.26–7.29), λ = (τ ± √(τ² − 4Δ))/2 (7.30), real and complex solutions (7.31–7.35), worked example for M = [[0, 1], [−2, 0]] (7.36–7.43), classification: spiral, centre, node, star/degenerate, saddle, non-isolated (p. 268–269), general solution (7.44)), §7.7 appendix (pp. 278–280: matrix product as composition, identity, inverse, determinant as area; Figs 7.8–7.9).
- **Objectives:** compute trace, determinant and eigenvalues of a 2×2 matrix; classify the equilibrium; connect each class to a phase portrait.
- **Misconception:** "You must solve a linear system to know how it behaves." → The trace and determinant of M alone tell you the type: spiral, centre, node, saddle (p. 268).
- **Prerequisites:** t07_02. **Tier:** needs L-harness (`bionet-analysis` classification), L-tutorial-ui (`W-trace-det`), L-ch7 (`book.linear2` generic linear 2-D component with params m11, m12, m21, m22, b1, b2 — request to L-ch7, §9.1). **Network:** `lin` book.linear2; run 20.

S1 narrative `matrix_form` — Write it as a matrix
  Say: "A linear 2-D system is ẋ = M·x + b. The equilibrium, where ẋ = 0, is x_eq = −M⁻¹·b, if M has an inverse (non-zero determinant)."
  Extras: widget `W-matrix2` (2×2 entries; shows determinant as the area of the transformed unit square, Fig 7.9; inverse when Δ ≠ 0).
S2 narrative `eigen` — Special directions
  Say: "Try solutions x = ξ·e^{λt}. They work when M·ξ = λ·ξ: ξ is an eigenvector, λ an eigenvalue. For 2×2: λ = (τ ± √(τ² − 4Δ))/2, with τ the trace and Δ the determinant."
S3 prediction `predict_spring_eig` — The spring's eigenvalues
  Say: "For the spring, M = [[0, 1], [−2, 0]]: τ = 0, Δ = 2. What are the eigenvalues?"
  Answer: choice — (a) ±√2 (real), (b) ±i√2 (imaginary) ✓, (c) 0 and 2.
  Explain: "√(0 − 8) is imaginary: pure oscillation at angular frequency √2, a centre. That is where cos(√2 t) came from."
S4 manipulation `trace_det_map` — The map of behaviours
  Say: "Drag the point on the trace-determinant map. Watch the phase portrait change: saddle below the axis, nodes and spirals above, centres on the vertical axis."
  Extras: widget `W-trace-det` (pure UI: τ–Δ plane with the parabola τ² = 4Δ; region labels from p. 268–269; live portrait). Check (widget): learner places the point in each of 5 named regions (task list).
S5 challenge `make_spiral` — Make a stable spiral
  Say: "Set the matrix entries so the simulated system spirals inward."
  Learner: lin.m11, m12, m21, m22 [−3..3 step 0.1]. Check: classify(lin) = "stable spiral" (τ < 0, τ² < 4Δ) and simulated amplitude decays with sign changes (pin).
  Extras: hint "Start from the spring and make the trace negative: m22 = −0.5."
S6 checkpoint `saddle` — A saddle
  Sim: setup M = [[1, 0], [0, −1]]. Check: classify = "saddle"; a trajectory from (0.01, 1) grows along x1 (|x1(5)| > 1) (pin).
S7 narrative `composition` — Matrices compose
  Say: "Multiplying matrices means doing one transformation after another. Order matters: rotate-then-stretch is not stretch-then-rotate."
S8 reflection `real_parts` — What decides stability?
  Say: "Which part of the eigenvalues decides whether the system settles or blows up?" Model answer: "The real parts: negative → exponential decay (stable), positive → growth (unstable); imaginary parts only add rotation."
- **Recap:** ẋ = Mx + b; x_eq = −M⁻¹b; eigenvalues from τ and Δ; Δ < 0 saddle; Δ > 0: τ < 0 stable, τ > 0 unstable, τ = 0 centre; τ² < 4Δ spiral, > node.
- **Quiz:** (1) "Δ < 0 means…" [spiral, saddle ✓]. (2) "τ < 0, Δ > 0, τ² < 4Δ is a…" [stable spiral ✓, unstable node].

#### t07_07_nullclines_vdp — Nullclines, equilibria and the Jacobian
- **Book:** §7.4 (p. 270: steps of a qualitative analysis: phase plane, nullclines, equilibria, stability, bifurcations), §7.4.1 (pp. 270–273: van der Pol nullclines x2 = x1³/3 − x1 (cubic, eq 7.45) and x1 = 0, Fig 7.5, flow directions, local linearisation, Hartman-Grobman, Jacobian (eq 7.47), at the origin [[3, 3], [−1/3, 0]] (eq 7.48), τ = 3, Δ = 1 ⇒ λ = 2.62, 0.38 (eq 7.49): unstable node; Liénard theorem ⇒ unique stable limit cycle).
- **Objectives:** draw nullclines and find equilibria at their crossings; compute a Jacobian; classify the van der Pol equilibrium; explain why an unstable node inside a trapped region gives a limit cycle.
- **Misconception:** "An unstable equilibrium means the system blows up." → Trajectories leave the unstable point but stay bounded and settle on a limit cycle (p. 272–273).
- **Prerequisites:** t07_06, t07_03. **Tier:** needs L-ch7, L-instruments (`nullclines`, `equilibria`), L-harness. **Network:** `vdp` book.vanderpol c 3, start (0.01, 0); run 30; overlay `fig7_5`.

S1 narrative `nullclines` — Lines of no change
  Say: "On a nullcline one variable stops changing. On the x1-nullcline the flow is purely vertical; on the x2-nullcline purely horizontal. Where they cross, nothing changes: an equilibrium."
S2 prediction `predict_nullclines` — Van der Pol's nullclines
  Say: "For ẋ1 = 3(x1 − x1³/3 + x2) and ẋ2 = −x1/3, which curve is the x1-nullcline?"
  Answer: choice — (a) x2 = x1³/3 − x1 ✓ (cubic), (b) x1 = 0, (c) x2 = 0.
S3 checkpoint `overlay_nullclines` — Draw them
  Sim: instruments phase + nullclines + equilibria. Check: nullcline samples match x2 = x1³/3 − x1 to 1e-9 (L-instruments acceptance); single equilibrium at (0, 0).
S4 prediction `predict_jacobian` — Linearise at the origin
  Say: "The Jacobian at (0, 0) is [[3, 3], [−1/3, 0]]. τ = 3, Δ = 1. What kind of point is it?"
  Answer: choice — (a) stable spiral, (b) unstable node ✓, (c) saddle.
  Explain: "λ = (3 ± √5)/2 = 2.62 and 0.38: both positive and real. Trajectories leave in all directions."
S5 checkpoint `classify` — The readout
  Check: equilibria readout prints "unstable node (τ = 3, Δ = 1)" with eigenvalues 2.618 and 0.382 ± 0.001 (book-gap L-harness acceptance); the run from (0.01, 0) leaves the origin and settles on the cycle (period 8.86 ± 0.05).
S6 narrative `bounded` — Pushed out, but caught
  Say: "Near the origin everything is pushed away; far out, the flow points back in. Caught in between, trajectories circle forever on the limit cycle. A theorem for Liénard systems guarantees exactly one stable cycle."
S7 reflection `hartman` — When does linearising work?
  Say: "When can we trust the linear picture near an equilibrium?" Model answer: "When both eigenvalues have non-zero real parts (Hartman-Grobman); then the nonlinear terms are too small to change the type near the point."
- **Recap:** nullclines (ẋ_i = 0) and their crossings; Jacobian at the equilibrium; van der Pol origin = unstable node (2.62, 0.38); bounded flow ⇒ limit cycle.
- **Quiz:** (1) "Equilibria lie…" [on one nullcline, where nullclines cross ✓]. (2) "Linearisation is valid when eigenvalues have…" [non-zero real parts ✓, zero real parts].

#### t07_08_fhn_hopf — Stability of FitzHugh-Nagumo and the Hopf bifurcation
- **Book:** §7.4.2 (pp. 273–277): FHN nullclines (eqs 7.45, 7.50, 7.55; Fig 7.6), I = 0 equilibrium ≈ (1.2, −0.62), Jacobian (eq 7.53) stable spiral; I = −0.4 equilibrium ≈ (0.91, −0.26), Jacobian (eq 7.58) unstable spiral; subcritical Hopf bifurcation under a slow downward ramp of I (Fig 7.7a; onset at finite amplitude and frequency: type II); Poincaré-Bendixson trapping region (Fig 7.7b).
- **Objectives:** compute FHN equilibria and their stability at two inputs; watch the Hopf bifurcation in a ramp and a bifurcation scan; connect it to HH's type II onset (t04_07); apply Poincaré-Bendixson.
- **Misconception:** "Firing starts gradually: first tiny oscillations, then bigger ones." → At this (subcritical) Hopf bifurcation, oscillations start suddenly at a large amplitude and a finite frequency, just like HH's jump to ≈ 50 Hz (p. 276).
- **Prerequisites:** t07_07, t07_04, t04_07. **Tier:** needs L-ch7, L-instruments (`bifurcation_scan`, `nullclines`, `equilibria`, region overlay optional), L-host (sweep), L-lessonfmt (`classify`, `sweep`). **Network:** `fhn` book.fhn; `ramp` book.fhn with ramp_rate (I from 0 down to −1 over 60 time units), start (1.2, −0.62); overlays `fig7_6a|b`, `fig7_7a`.

S1 checkpoint `stable_at_0` — I = 0: a stable spiral
  Sim: fhn I 0; instruments phase + nullclines + equilibria. Check: equilibrium (1.199, −0.624) ± 0.002, classify "stable spiral" (book-gap L-harness: τ ≈ −1.58, Δ ≈ 1.35).
  Explain: "Erratum: the book prints τ ≈ −1.34 and Δ ≈ 1.04 because it uses 0.08/3 for the lower-right entry; the correct entry is −0.8/3 ≈ −0.267. The classification (stable spiral) is the same."
S2 prediction `predict_minus04` — I = −0.4
  Say: "At I = −0.4 the equilibrium moves to about (0.91, −0.26). Its Jacobian has τ ≈ 0.27 and Δ ≈ 0.86. What type?"
  Answer: choice — (a) stable spiral, (b) unstable spiral ✓, (c) saddle.
S3 checkpoint `unstable_at_m04` — Unstable spiral, stable cycle
  Check: equilibrium (0.907, −0.258) ± 0.002, classify "unstable spiral (τ = 0.268, Δ = 0.857)" (L-instruments acceptance); a start near the equilibrium spirals out onto the cycle (period 11.23).
S4 prediction `predict_onset_shape` — How does firing begin?
  Say: "We lower I slowly from 0. When oscillations begin, will they start tiny and grow, or appear at full size?"
  Answer: choice — (a) tiny, growing, (b) suddenly at large size ✓.
S5 checkpoint `ramp` — The ramp (Fig 7.7a)
  Check: oscillation onset at I between −0.33 and −0.45 with a jump in amplitude > 1.0 (book-gap L-ch7 acceptance); linear Hopf point ≈ −0.346 marked on the plot.
S6 checkpoint `scan` — Bifurcation diagram `requires: [bifurcation_scan]`
  Sim: `sweep` I from 0.2 to −1.2 (step 0.02) from the rest state; metric amplitude of x1 after transients. Check: amplitude ≈ 0 for I > −0.33, ≥ 1.0 just past onset (pin); frequency at onset > 0.
S7 narrative `type2_link` — Back to Hodgkin-Huxley
  Say: "Remember HH: silent at 620 pA, then suddenly 52 Hz at 630 pA. FHN shows why: the resting point loses stability in a Hopf bifurcation, and a large cycle with a finite frequency takes over. That is type II excitability."
S8 narrative `trap` — A trap for trajectories
  Say: "Poincaré-Bendixson: in a plane, if a region has no equilibrium inside and every trajectory crossing its edge goes in, a limit cycle lives inside. Draw a box around the cycle and cut out a small hole around the unstable point."
  Extras: widget `W-trap` (Fig 7.7b re-drawn: draggable rectangle; arrows on the edges turn green when inward). Erratum: the book writes I = 0.4 here for I = −0.4.
S9 reflection `why_matters` — Why bifurcations matter
  Say: "How does knowing the bifurcation type help a modeller choose a neuron model?" Model answer: "It predicts how firing starts (at zero or finite frequency) and how the neuron responds to weak inputs; a model should share the real cell's bifurcation to behave like it."
- **Recap:** FHN: I = 0 stable spiral, I = −0.4 unstable spiral + limit cycle; subcritical Hopf: sudden large oscillation at finite frequency (type II); Poincaré-Bendixson.
- **Quiz:** (1) "At a Hopf bifurcation the equilibrium changes from stable spiral to…" [saddle, unstable spiral ✓]. (2) "HH's jump to ≈ 50 Hz is explained by…" [a Hopf bifurcation ✓, a saddle node].

#### t07_09_izhikevich_hybrid — The Izhikevich model as a hybrid dynamical system
- **Book:** §7.5 (pp. 277–278): dimensionless simple model ẋ1 = x1² − x2 + I, ẋ2 = a(bx1 − x2), reset at x1 ≥ 1 (eq 7.59); hybrid continuous/discrete like IF but capturing bifurcation properties; a, b set integrator vs resonator; c, d set reset; §7.6 further reading (Boyce and DiPrima, Wilson, Strogatz, Izhikevich 2007).
- **Objectives:** draw the Izhikevich phase plane (parabolic V-nullcline, linear U-nullcline) with the reset jumps; find the rheobase as the current where the two equilibria merge (saddle-node); contrast its slow onset (type I) with FHN/HH (type II).
- **Misconception:** "All spiking models start firing the same way." → The Izhikevich RS cell starts at arbitrarily low rates (saddle-node on invariant circle, type I), unlike HH/FHN (Hopf, type II).
- **Prerequisites:** t07_08, t02_10. **Tier:** needs L-ch2 (`book.izhikevich2007`), L-ch7 (`book.izh_dimensionless` for eq 7.59, optional), L-instruments (phase with reset lines, nullclines), L-lessonfmt. **Network:** `rs` book.izhikevich2007 RS (Table 2.1) with constant i_e learner-set; run 3000 ms; probes v, u.

S1 narrative `hybrid` — Smooth, then jump
  Say: "Like the IF neuron, Izhikevich's model runs smoothly, then jumps at a spike. Unlike IF, its smooth part has the right shape near threshold, so it starts firing the way real cells do."
S2 narrative `planes` — The phase plane
  Say: "In the (V, U) plane the V-nullcline is a parabola and the U-nullcline a line. Where they cross are the rest point and a 'threshold' saddle. A spike runs off to V_peak and jumps back to (c, U + d)."
  Extras: instruments phase + nullclines with dashed reset arrows.
S3 prediction `predict_rheobase` — When do the crossings vanish?
  Say: "For the RS cell the crossings exist only while 0.7·x² − 12·x + I = 0 has solutions (x = V − V_rest). Below which current does the cell rest?"
  Answer: numeric 51.4 ± 1 pA.
  Explain: "Discriminant 144 − 2.8·I ≥ 0 ⇒ I ≤ 51.4 pA. Above it the rest point and the saddle merge and vanish: a saddle-node bifurcation."
S4 checkpoint `onset` — Slow onset
  Sim: `runs` i_e 51, 52, 55. Check: spike_count(rs,[0,3000)) = 0 at 51; mean_rate(rs,[1000,3000)) in [0.5, 2] Hz at 52 and in [2, 4] at 55 (sim: 0, 1.0, 3.0 Hz; pin).
  Explain: "Just above 51.4 pA the cell fires about once a second, as slowly as you like near the edge: type I, the opposite of HH's jump."
S5 manipulation `resonator` — Change a and b
  Say: "Set b = +0.5 (positive). The U-nullcline tilts up. Does the cell still start firing slowly?"
  Learner: rs.b [−3..3 step 0.5]. Check: (pin; with b > 0 onset rate and subthreshold oscillations per Izhikevich 2007; executor documents measured onset rate).
S6 reflection `choose_by_dynamics` — Picking by dynamics
  Say: "Summarise in one sentence each how IF, Izhikevich and HH start firing as current rises." Model answer: "IF: at rheobase with arbitrarily low rate (no real bifurcation, a threshold rule); Izhikevich RS: saddle-node, arbitrarily low rate (type I); HH: Hopf, sudden finite rate (type II)."
S7 narrative `further` — Where to go next
  Say: "To go further, the book suggests Strogatz for dynamical systems, Wilson for neuroscience examples, and Izhikevich's *Dynamical Systems in Neuroscience*."
- **Recap:** hybrid: flow + reset; parabola and line nullclines; rest and saddle merge at rheobase (saddle-node, type I); a, b shape integrator vs resonator.
- **Quiz:** (1) "RS rheobase in this model is about…" [51 pA ✓, 630 pA]. (2) "A saddle-node onset allows…" [arbitrarily slow firing ✓, only fast firing].

---

## 8. Coverage matrix

### 8.1 Book sections → lessons (every numbered section and subsection)

| Book section (pages) | Lessons (steps) |
|---|---|
| Preface (7–8) incl. "Relation to other books" | t00_01 (S1, S5); "Relation to other books" → reader card (§8.2) |
| 1 intro (11–12) | t01_01 (S1–S2) |
| 1.1 The basic computing element (12–14) | t01_01 |
| 1.1.1 The Synapse (14–17) | t01_02; BCM/LTP part also t01_07, t03_11 |
| 1.1.2 Computing Speed (17–18) | t01_03 |
| 1.2 The neocortex (18–20) | t01_04 (S1) |
| 1.2.1 Cortical areas (20–23) | t01_04 (S2) |
| 1.2.2 The pyramidal neuron (23–25) | t01_04 (S4) |
| 1.2.3 Corticocortical connectivity (25–28) | t01_04 (S3, S5, S6) |
| 1.2.4 Cortical networks (28–29) | t01_04 (S7, S8) |
| 1.3 The minicolumn hypothesis (29–30) | t01_05 (S2, S8) |
| 1.3.1 Columns, hypercolumns, minicolumns (30–32) | t01_05 (S1, S2) |
| 1.3.2 Translaminar minicolumns (33–34) | t01_05 (S2–S5; inhibition 15–20%) |
| 1.3.3 Topographic maps (34–37) | t01_05 (S6, S7) |
| 1.4 Neuronal Networks (37–40): size, number, nature of computation, neural code, learning and memory, model neurons | t01_06 (size, number, 100-step, population code, Adrian), t01_03 (100-step reflection), t01_07 (learning and memory, model neurons) |
| 1.4.1 Synaptic transmission (39; one-sentence stub on fast synaptic dynamics) | t01_07 reader note (§8.2) |
| 1.5 Further Reading (40) | t01_07 reader "Further reading" (§8.2) |
| 1.5.1 Historical landmarks (40) | t01_07 (S1, S5, S6) |
| 2.1 Introduction (41–42) | t02_01 (S1), t02_05 |
| 2.2 Resistor-capacitor circuits (42) | t02_01 |
| 2.2.1 RC circuits: charge, current, voltage, resistance, conductance (42–46) | t02_01 |
| 2.2.1 capacitance, membrane as biocapacitor (46–48) | t02_02 |
| 2.2.1 Kirchhoff's laws, RC discharge (49–51) | t02_03 |
| 2.2.1 voltage source (52) | t02_04 (S1) |
| 2.2.2 RC circuit with a voltage source (52–53) | t02_04 |
| 2.3 The integrate-and-fire neuron (53–55) | t02_05 |
| 2.3.1 Constant injection current (55–56) | t02_05 |
| 2.3.2 Repeated spiking (56) | t02_06 (S1) |
| 2.3.3 Refractory period (56) | t02_06 |
| 2.3.4 Interspike interval (57–59) | t02_07 |
| 2.3.5 Numerical simulation (59–63) | t02_08 |
| 2.3.6 Numerical accuracy (63–64) | t02_08 (S4–S6) |
| 2.3.7 Units of measurement (64) | t02_09 (S1–S4) |
| 2.4 The 'Simple Model' of Izhikevich (64–65) | t02_09 (S5–S7), t02_10 |
| 2.4.1 Defining the model (65–67) | t02_10 |
| 2.4.2 A simulation of the chattering neuron (67–69) | t02_11 (S1–S2), t02_10 (S7) |
| 2.4.3 Simulation step size (69–70) | t02_11 (S3–S6), t04_08 (costs) |
| 2.5 Generating irregular spike trains (70) | t02_12 |
| 2.5.1 Constant average rate (71–73) | t02_12 (S1–S6) |
| 2.5.2 Time-varying rate (73) | t02_12 (S7) |
| 2.6 Annotated bibliography (73) | t02_13 (S5) |
| 2.7 / 2.7.1 Solution to first-order linear ODE (74) | t02_13 |
| 3.1 Introduction (75–78) | t03_01 |
| 3.2 Basic biology of synaptic transmission (78–81) | t03_02 |
| 3.3 A synaptic equivalent circuit (81) | t03_03 |
| 3.3.1 Events at the postsynaptic membrane (81–82) | t03_03 (S1) |
| 3.3.2 Basic synaptic equivalent circuit; other waveforms (82–86) | t03_03 |
| 3.3.3 Modeling synaptic delay (86) | t03_04 |
| 3.3.4 Temporal summation (86–88) | t03_05 |
| 3.3.5 Conductance traces (89–90) | t03_06 |
| 3.3.6 Multiple converging synapses (90–91) | t03_07 (S1) |
| 3.3.7 Excitatory, inhibitory, shunting synapses (91–92) | t03_07 |
| 3.3.8 Combining spike trains, synapses and a neuron (92–94) | t03_08 |
| 3.3.9 Izhikevich neuron with multiple synapses; spike-time interpolation (94–95) | t03_09 |
| 3.4 Synaptic modification and patterned input (95–96) | t03_10 |
| 3.4.1 Hebb's postulate and associative learning (96–97) | t03_10 (S1–S2), t01_07 |
| 3.4.2 Initial discovery of synaptic plasticity (97–99) | t03_10 (S3–S7) |
| 3.4.3 Types of synaptic plasticity (99) | t03_11 |
| 3.4.4 STDP learning (99–102) | t03_12 |
| 3.4.5 Implementing STDP (102–106) | t03_13 |
| 3.4.6 STDP across synaptic inputs (106–107) | t03_14 |
| 3.4.7 A broader context (107–108) | t03_14 (S8), t03_12 (S7) |
| 3.5 Physiological substrates; NMDA (108–111) | t03_15; time-scale quotes also t03_11 |
| 3.6 Synaptic noise, reliability, quantal release (111–113) | t03_16 |
| 3.6.1 A quantal model of transmitter release (113–114) | t03_16 |
| 3.7 Towards a measure of synaptic efficacy (114) | t03_17 |
| 3.8 Possible sites underlying plasticity (115) | t03_17 (S4) |
| 3.8.1 Revised equivalent circuit (115; unfinished) | t03_17 (S5, reading card) |
| 3.9 Annotated bibliography (115) | t03_17 reader |
| 3.10 / 3.10.1 Elementary probability distributions (115–117) | t03_16 (S2 widget: binomial, Poisson, Gaussian) |
| 4.1 Introduction (119) | t04_01 |
| 4.2 Equivalent neural circuits (119–120) | t04_01 |
| 4.3 Hodgkin-Huxley model (120) | t04_02 (intro), t04_04 |
| 4.3.1 The resting potential (121–123) | t04_02 |
| 4.3.2 The Nernst equation (123–124) | t04_02 |
| 4.3.3 Generation of the AP: qualitative (124–127) | t04_03 |
| 4.3.4 The HH equivalent circuit (128–133) | t04_04 |
| 4.3.5 Numerical simulation (133–135) | t04_05 (steady-state forms), t04_06 (integration) |
| 4.3.6 Summing up the factors (135–137) | t04_05 (S5) |
| 4.4 Simulating impulse generation (137–140) | t04_06 |
| 4.5 Firing rate versus input current (140–141) | t04_07 |
| 4.6 Annotated bibliography (141) | t04_08 (S4) |
| 4.7.1 Reference implementation (141–143) | t04_06 (S5, S8) |
| 4.7.2 Background for the Nernst equation (143) | t04_02 (S2 widget, reader) |
| 5.1 Introduction (145–146) | t05_01 |
| 5.2 The linear cable equation (146–147) | t05_02 |
| 5.2.1 Deriving the cable equation (148–150) | t05_02 |
| 5.2.2 Physiologically convenient terms (150–152) | t05_02 (S6) |
| 5.2.3 Mathematically convenient terms (152–153) | t05_03 |
| 5.2.4 Electrotonic length (153–155) | t05_03 |
| 5.2.5 Steady state for arbitrary input (155–157) | t05_04 |
| 5.2.6 Unfinished (157–158) | t05_04 (S6, reading card) |
| 5.3 Numerically solving the cable equation (158–159) | t05_05 |
| 5.3.1 Forward Euler (160–161) | t05_05 |
| 5.3.2 Spatiotemporal grid (161–164) | t05_05 (S2, S5) |
| 5.3.3 Forward-Euler pseudocode (164) | t05_05 (S5) |
| 5.3.4 Conditional stability (165) | t05_06 |
| 5.3.5 Backward Euler; Crank-Nicolson (166–168) | t05_07, t05_08 (S1) |
| 5.3.6 Sealed-end boundary conditions (168–170) | t05_08 |
| 5.3.7 Quality of solvers (170–172) | t05_08 (S5–S8) |
| 5.4 A solver for the full cable (172) | t05_09 |
| 5.4.1–5.4.3 FE, BE, CN revisited (172–176) | t05_09 |
| 5.4.4 Constant input (176–178) | t05_10 |
| 5.4.5 Time-varying input (178–179) | t05_11 |
| 5.5 AP propagation equation (179–180) | t05_12 |
| 5.5.1–5.5.3 FE, BE, CN for AP propagation (180–183) | t05_12 (S1) |
| 5.5.4 Algorithm (183–184) | t05_12 (S1–S2) |
| 5.5.5 Example simulation and results (185–186) | t05_12 (S3–S7) |
| 5.6 Summary (186–187) | t05_13 (S7) |
| 5.7 Annotated bibliography (187) | t05_13 reader |
| 5.8.1–5.8.4 Source code and pseudocode (187–195) | t05_08, t05_10, t05_11, t05_12 (code cards); t05_13 (S6) |
| 5.8.5 Tridiagonal systems (195–200) | t05_13 (S1–S2) |
| 5.8.6 Asymptotic upper bound (200–201) | t05_13 (S3) |
| 5.8.7 Numerical stability of matrix algorithms (201) | t05_13 (S4) |
| 6.1 Introduction; 6.1.1 Branching cables (203–204) | t06_01 |
| 6.2 Motivating compartments: myelin (204–207) | t06_01 |
| 6.2.1 Choosing compartment length (207–208) | t06_02 |
| 6.3 Membrane equation for compartments (208–211) | t06_03 |
| 6.3.1 CN for passive compartments (212–213) | t06_03 |
| 6.3.2 Compartment geometry (214) | t06_03 (S2) |
| 6.4 Impulse propagation using compartments (214–216) | t06_04 |
| 6.4.1 CN for active compartments (216–218) | t06_04 |
| 6.4.2 Compartment size and accuracy (219–220) | t06_05 |
| 6.5 Example: myelinated axon (220–223) | t06_06 |
| 6.5.1 Implementation notes (223–224) | t06_06 (S6) |
| 6.5.2 Capacitance formula (225; unfinished) | t06_06 (S7, reading card) |
| 6.6 Modeling branching cables (225–228) | t06_07 |
| 6.6.1 Numerically simulating branched compartments (228–230) | t06_07 |
| 6.6.2 Subdividing segments (230–231) | t06_07 (S2) |
| 6.7 Simulation example for branching compartments (231–233) | t06_08 |
| 6.8 / 6.8.1 Hines's algorithm, Hines matrix (233–235) | t06_09 |
| 6.9 / 6.9.1 Numerical stability (235–237) | t06_09 (S4), t05_13 |
| 6.10 / 6.10.1 Summing up; soma (237) | t06_10 |
| 6.11 Annotated bibliography (237) | t06_10 reader |
| 6.12.1 Conductance between unequal compartments (238) | t06_03 (S3 widget) |
| 6.13 Pseudocode linear cable (238–240) | t06_03 (S4) |
| 6.14 Pseudocode AP propagation (240–242) | t06_04 |
| 6.15 Pseudocode branching (243–244) | t06_08 |
| 6.16, 6.16.1, 6.16.2 Alternative derivations (243–251) | t06_10 (S5, reading card) |
| 7.1 Introduction (253–255) | t07_01 |
| 7.2 Qualitative examples (255) | t07_02 |
| 7.2.1 Linear oscillations (255–258) | t07_02 |
| 7.2.2 Intrinsic nonlinear oscillations (258–260) | t07_03 |
| 7.2.2 Neuronal excitability and bifurcations (260–262) | t07_04 |
| 7.2.3 Other examples (262–263) | t07_05 |
| 7.3 Systems of linear ODEs (263–265) | t07_06 |
| 7.3.1 Homogeneous systems (265–270) | t07_06 |
| 7.4 Qualitative analysis of nonlinear systems (270) | t07_07 |
| 7.4.1 The van der Pol system (270–273) | t07_07 |
| 7.4.2 The FitzHugh-Nagumo system (273–277) | t07_08 |
| 7.5 The Izhikevich model (277–278) | t07_09 |
| 7.6 Further reading (278) | t07_09 (S7) |
| 7.7.1–7.7.2 Matrix appendix (278–280) | t07_06 (S1, S7) |
| Bibliography (281–288), Index (289–292) | glossary and reference list (§8.2) |

### 8.2 Parts covered by reading cards only (justified)
1. Preface "Relation to other books" (p. 8): opinion text, nothing to simulate; one reader paragraph.
2. §1.4.1 Synaptic transmission (p. 39): a one-sentence stub citing von der Malsburg; one reader note in t01_07 ("some researchers think fast changes of synapses themselves compute").
3. §1.5 Further reading and all annotated bibliographies (§2.6, §3.9, §4.6, §5.7, §6.11, §7.6): turned into "Further reading" lists (author, year, title) in the reader of the named lesson.
4. §3.8.1 Revised equivalent circuit: unfinished in the draft; an original sketch, clearly labelled as BioNet's.
5. §5.2.6 "Unfinished": the dimensionless rescaling is taught (t05_04 S6); the promised formula is not in the book, so nothing to check.
6. §6.5.2 Capacitance formula for myelin: unfinished; its conclusion (factor 1/200) is used in t06_06.
7. §6.16 Alternative derivations: equivalent to §6.3–6.4; summarised side by side (t06_10 S5) instead of a second simulation, because results are identical by construction.
8. Descriptive anatomy without quantitative content (parts of §1.2–1.3: Brodmann, inflation software, Cajal drawings): narrative + original drawings; the quantitative claims of those sections are simulated (layers/feedforward toy, inhibition, maps widget).
9. Bibliography and Index: the glossary (`tutorial/glossary.json`) is seeded from the index terms; the reference list from the bibliography (title-level only).

### 8.3 Equations → lessons
| Equations | Lesson |
|---|---|
| 2.1–2.6 | t02_01 |
| 2.7–2.11 | t02_02 |
| 2.12–2.16 | t02_03 |
| 2.17–2.21 | t02_04 |
| 2.22–2.26 | t02_05 |
| 2.27 | t02_06 |
| 2.28–2.33 | t02_07 |
| 2.34–2.45 | t02_08 |
| 2.46–2.47 | t02_10 |
| 2.48–2.49 | t02_11 |
| 2.50–2.56 | t02_13 |
| 3.1–3.7 | t03_03 |
| 3.8–3.10 | t03_04 |
| 3.11–3.12 | t03_05 |
| 3.13–3.15 | t03_06 |
| 3.16–3.17 | t03_07 |
| 3.18–3.24 | t03_09 |
| 3.25 | t03_10 |
| 3.26–3.27 | t03_12 |
| 3.28–3.37 | t03_13 |
| 3.38 | t03_14 |
| 3.39 | t03_17 |
| 3.40–3.45 | t03_16 |
| 4.1–4.5 | t04_02 |
| 4.6–4.16 | t04_04 |
| 4.17–4.25 | t04_05 (forms), t04_06 (integration) |
| 5.1–5.24 | t05_02 |
| 5.25–5.34 | t05_03 |
| 5.35–5.48 | t05_04 |
| 5.49–5.61 | t05_05 |
| 5.62 | t05_06 |
| 5.63–5.68 | t05_07 |
| 5.69–5.75 | t05_08 |
| 5.76–5.90 | t05_09 |
| 5.91–5.94 | t05_10 |
| 5.95–5.115 | t05_12 |
| 5.116–5.131 | t05_13 |
| 6.1–6.4 | t06_02 |
| 6.5–6.30, 6.66–6.69 | t06_03 |
| 6.31–6.47 | t06_04 |
| 6.48–6.54 | t06_06 |
| 6.55–6.63 | t06_07 |
| 6.64–6.65 | t06_09 |
| 6.70–6.104 | t06_10 |
| 7.1–7.2 | t07_01 |
| 7.3–7.7 | t07_02 |
| 7.8–7.11 | t07_03 |
| 7.12–7.13 | t07_04 |
| 7.14–7.15 | t07_05 |
| 7.16–7.44, 7.60–7.65 | t07_06 |
| 7.45–7.49 | t07_07 |
| 7.50–7.58 | t07_08 |
| 7.59 | t07_09 |
(Chapter 1 has no numbered equations; 426 numbered equations in total.)

### 8.4 Figures → lesson steps (mode: **S** = re-created by simulation, with overlay when quantitative; **W** = interactive widget; **D** = original drawing or reading card)

| Fig | Step | Mode | | Fig | Step | Mode |
|---|---|---|---|---|---|---|
| 1.1 | t01_01 S3–S4 | S (shape) | | 4.1 | t04_02 S1 | D |
| 1.2 | t01_01 S1 | D | | 4.2 | t04_02 S1 | W |
| 1.3 | t01_02 S1 | D | | 4.3 | t04_03 S2–S3 | S |
| 1.4 | t01_01 S1; t06_01 S7 | D | | 4.4 | t04_03 S5–S6; t04_06 | S |
| 1.5 | t01_04 S1 | D | | 4.5 | t04_04 S1 | D |
| 1.6 | t01_04 S1 | D | | 4.6 | t04_05 S3, S6 | W (+S) |
| 1.7 | t01_04 S3–S4 | D | | 4.7 | t04_05 S5 | W |
| 1.8 | t01_04 S1 | D | | 4.8–4.9 | t04_06 S1, S5 | S (code card) |
| 1.9 | t01_04 S5–S6 | S (toy) | | 4.10 | t04_07 S2; t04_06 S6 | S |
| 1.10 | t01_04 S6–S7 | D | | 4.11–4.12 | t04_06 S5 | S (oracle) |
| 1.11 | t01_05 S1 | W | | 5.1 | t05_02 S1 | W |
| 1.12 | t01_05 S2 | D | | 5.2 | t05_03 S4 | S |
| 1.13 | t01_05 S2 | D | | 5.3 | t05_04 S2 | S |
| 1.14 | t01_05 S6 | D | | 5.4 | t05_04 S4 | S |
| 1.15 | t01_05 S7 | W | | 5.5 | t05_05 S4; t05_06 S2 | S |
| 1.16 | t01_02 S1; t03_01 S1 | D | | 5.6 | t05_05 S2 | W |
| 1.17 | t01_06 S5 | S | | 5.7 | t05_05 S5 | S (code card) |
| 2.1 | t02_01 S2 | D | | 5.8 | t05_06 S3, S5 | W |
| 2.2 | t02_01 S2 | W | | 5.9 | t05_07 | S (code card) |
| 2.3 | t02_02 S1 | D | | 5.10 | t05_08 S4 | S |
| 2.4 | t02_03 S3 | S | | 5.11 | t05_08 | S (code card) |
| 2.5 | t02_04 S3 | S | | 5.12 | t05_10 S2–S3 | S |
| 2.6 | t02_05 S1 | D | | 5.13 | t05_10 S3 | S |
| 2.7 | t02_07 S6–S7 | S | | 5.14 | t05_11 S2–S3; t06_03 S4 | S |
| 2.8 | t02_07 S3–S4 | S | | 5.15 | t05_12 S1 | D |
| 2.9 | t02_08 S2 | W | | 5.16 | t05_12 S4–S5 | S |
| 2.10 | t02_08 S3 | S (code card) | | 5.17 | t05_12 S5 | S |
| 2.11 | t02_08 S5 | S | | 5.18–5.19 | t05_13 S6; t05_08 | S (code card) |
| 2.12 | t02_10 S4–S7 | S | | 5.20 | t05_10 | S (code card) |
| 2.13 | t02_11 S1; t02_10 S7 | S (code card) | | 5.21 | t05_11 | S (code card) |
| 2.14 | t02_11 S4 | S | | 5.22–5.24 | t05_12 S1 | S (code card) |
| 2.15 | t02_12 S4, S6 | S | | 5.25–5.26 | t05_13 S2 | W |
| 3.1 | t03_02 S1 | W | | 6.1 | t06_01 S1 | D |
| 3.2 | t03_03 S1 | D | | 6.2 | t06_01 S2 | W |
| 3.3 | t03_03 S5–S6; t03_05 S2 | S | | 6.3 | t06_01 S5 | D |
| 3.4 | t03_05 S4 | S | | 6.4 | t06_03 S1 | W |
| 3.5 | t03_06 S3 | S | | 6.5 | t06_03 S3 | D |
| 3.6 | t03_07 S1; t03_08 S1 | D | | 6.6 | t06_04 S1 | D |
| 3.7 | t03_08 S3–S4 | S | | 6.7 | t06_04 S1 | W |
| 3.8 | t03_12 S3 | S | | 6.8 | t06_05 S2 | S |
| 3.9 | t03_13 S3 | S | | 6.9 | t06_06 S1 | D |
| 3.10 | t03_16 S1 | D | | 6.10 | t06_06 S3 | S |
| 3.11 | t03_16 S2, S5 | S (+W) | | 6.11–6.14 | t06_07 S2 | W |
| 7.1 | t07_02 S3 | S | | 6.15 | t06_08 S2 | S |
| 7.2 | t07_03 S3 | S | | 6.16–6.18 | t06_09 S2 | W |
| 7.3 | t07_04 S4 | S | | 6.19 | t06_03 S4 | S (code card) |
| 7.4 | t07_04 S3 | S | | 6.20 | t06_04 S3 | S (code card) |
| 7.5 | t07_07 S3 | S | | 6.21–6.24 | t06_08 S2 | S (code card) |
| 7.6 | t07_08 S1, S3 | S | | 7.8 | t07_06 S7 | D |
| 7.7 | t07_08 S5, S8 | S (+W) | | 7.9 | t07_06 S1 | W |

Totals: 63 S, 24 W, 27 D = 114. Every **S** figure has a reference CSV produced by L-harness (`book/reference/out/fig<N>_<M><panel>.csv`) except the qualitative toys (1.1, 1.9, 3.7, the Poisson rasters 2.15 and 3.4, which differ by randomness and are checked by statistics instead).

### 8.5 Tables → lessons
| Table | Lesson |
|---|---|
| 1.1 Layer → projection target | t01_04 S3 (interactive table) |
| 2.1 Izhikevich neuron types | t02_10 (component presets) |
| 2.2 RS spike times at two Δt | t02_11 S4 (checked exactly) |
| 4.1 Ion concentrations, Nernst | t04_02 S3–S5 |
| 4.2 HH constants | t04_04 (bound to `bionet.hh` params) |
| 5.1 Solver accuracy and stability | t05_08 S5 (measured orders) |
| 5.2 Summary of constants | t05_09 S1 (widget) |
| 6.1, 6.2 Myelinated axon segments and compartments | t06_06 S1 (editable tables) |
| 6.3 Hines forward elimination | t06_09 S2 (widget replays it) |

---

## 9. Capabilities the tutorial needs

### 9.1 Requests to content lanes beyond book-gap (small additions; each lane owner decides the exact names)
| Lane | Request | Used by |
|---|---|---|
| L-ch3syn | Conductance-port neurons (`book.lif_cond`, `book.izh2007_cond`, `_si`) expose the received conductance as probe-able algebraic states `g_e_obs`, `g_i_obs` (states updated each step from the In ports) | t03_03, t03_05, t03_06, t03_13 |
| L-ch3syn | `book.nmda_cond` (optional in book-gap) is needed for t03_15 S4 | t03_15 |
| L-cable | heat-mode initial condition `ic_triangle` (eq 5.50) and `ic_value` | t05_05–t05_08 |
| L-cable | an injection site over a compartment range (`injK_comp_to`, current per compartment) for uniform input | t05_04 S4 |
| L-cable | a reference "Fourier series" exact solution for the PC problem exported by L-harness (for order measurements) | t05_07, t05_08 |
| L-ch7 | `book.linear2` (generic ẋ = Mx + b with params m11…m22, b1, b2, x1_0, x2_0) and optional `book.izh_dimensionless` (eq 7.59) | t07_06, t07_09 |
| L-ch3plast | `book.latency_volley` input (per-index latency; needs D1 `idx`) and optional `book.stp_syn` | t03_14 S7, t03_11 |
| L-stoch | as planned (`poisson_ref`, `poisson_inhom`, `poisson_corr`, `quantal_syn` with a probe-able release-count state) | t02_12, t03_05, t03_14, t03_16, t03_17 |
| L-harness | reference CSVs with a scaling header (`# t_unit`, `# y_unit`, `# t_scale_to_bionet`, `# y_offset`) for every S figure in §8.4; `bionet-analysis` functions listed in §9.4 | all overlays, metrics, widgets |

### 9.2 Analysis instruments (L-instruments; kinds referenced in step scripts)
| Instrument | Used by (lessons) | Exists today? |
|---|---|---|
| `raster` | most | yes |
| `trace` (state probes) | most | yes |
| `fi` f-I panel from a sweep or from several pops | t01_06, t02_07, t04_07 | no |
| `isi_hist` ISI histogram | t02_12, t03_14 | no |
| `psth` / population rate | t01_06, t02_12 | no |
| `hist` generic (release counts, weights) | t03_16, t03_14 | no |
| `weights` weight view over time (D2 probes) | t03_10, t03_12, t03_13, t03_14 | no |
| `phase` X–Y of two probes, `vector_field`, `nullclines`, `equilibria` readout | t07_01–t07_09 | no |
| `bifurcation_scan` | t07_08 | no |
| `heatmap`, `profile`, `traces_at` (space–time for cable populations) | t05_*, t06_* | no |
| `derived` traces (A − B, |A − B|) | t02_08, t03_06, t04_06 | no |
| `overlay` reference CSV on any plot | all S figures | no |
| `tree_view` (optional) | t06_08 | no |
| `flow_graph` (optional, Fig 4.7) | t04_05 | no (widget fallback) |

### 9.3 Host and lesson format (L-host, L-lessonfmt)
Timed protocols, sweeps, multiple runs with different dt or seeds, projection parameters, learner-changeable dt, expected-error runs, new metrics and curve conditions, Julia routing, step `requires`, widgets, overlays, equations and reader anchors. Exact JSON in §10.3.

### 9.4 Analysis library (L-harness `bionet-analysis`) functions the tutorial calls
IR expression evaluator (rate functions for `W-rates`); `period` (from threshold crossings or spike times; burst grouping); `amplitude`; `t_of_max/min`; `cross_time`; `velocity`; `trace_rmse` against CSV with scaling; `profile_at`; `fixed_point` (Newton from the end state or a grid seed); `jacobian` and `classify` (τ, Δ; book §7.3.1 names); nullclines on a grid; `bifurcation_scan`; histogram and χ² against a binomial; Fourier-series reference for the PC problem; f-I extraction from a sweep.

### 9.5 Widget kinds (L-tutorial-ui) and the widgets authored as data
Five kinds, implemented once in the app; curriculum lanes author each widget as a JSON spec (+ SVG for diagrams) in their lesson folder:
1. **`explorer`** — named sliders bound to variables, computed outputs from expressions (evaluated by the `bionet-analysis` IR evaluator), optional line/bar plot over one variable. Covers: W-ohm, W-capacitor, W-units, W-scale, W-linear-ode, W-refractory, W-alpha, W-heaviside, W-nrec, W-binomial (bars + Poisson/Gaussian overlays), W-efficacy, W-mg-block, W-nernst, W-rates (from `bionet.hh` IR), W-limit, W-lambda, W-cable-units, W-delta-phi, W-dlambda, W-coupling, W-bigO, W-stp, W-timescales.
2. **`field2d`** — direction field and trajectories of a 2-D expression system, draggable start points, optional nullclines and a draggable region: W-field, W-trace-det (τ–Δ plane with live portrait), W-trap.
3. **`stepper`** — a scripted algorithm on small data with "next step" and graded predictions; algorithm ids implemented in the app: `euler_geometry`, `izh_step_through`, `stencil`, `matrix_fd` (FE/BE/CN matrices for η, θ), `stability_modes`, `ghost_point`, `thomas`, `hines_numbering`, `hines_eliminate`, `leapfrog`, `interp_crossing`, `trace_vs_list`, `coin_poisson`, `outer_product_memory`. Covers W-euler-geometry, W-step-through, W-stencil, W-matrix, W-matrix2, W-stability(-1d), W-theta, W-ghost, W-thomas, W-hines-numbering, W-hines, W-leapfrog, W-interp, W-trace, W-coin, W-outer-product.
4. **`diagram`** — original SVG with hover hotspots (label, glossary link), optional keyframe animation and a slider that scrubs it: W-synapse-steps, W-diffusion, W-gate, W-kirchhoff, W-saltatory, W-fold, W-slices, W-compartment-grid, W-coupling-graph, W-flow, W-orientation, W-receptive-field (with an `explorer` response bar), W-graph (editable: click to add arrows; shows adjacency matrix), W-protocol, W-delta, W-paired-pulse.
5. **`sim_mini`** — opens a referenced `examples/book_*` network in a small embedded canvas with one plot (no lesson grading), for side experiments ("Try this").

---

## 10. The Tutorial feature in the app (lane L-tutorial-ui)

Builds on: the lesson runner, lesson tab, goal HUD, demos, celebration, progress and settings of `docs/plans/learn.md` §10–§12; the theme, widgets, icons, plots and side dock of `docs/plans/ui-polish.md` §4–§13. Owned paths: `crates/bionet-app/src/tutorial/**` plus registration in `app.rs`/`lib.rs` (after L-instruments, book-gap §4). It consumes `tutorial/**` (curriculum lanes) and never edits it.

### 10.1 Layout: the Tutorial workspace
A workspace mode toggled by a top-bar button "Tutorial" (painted `Icon::Book`, tab colour `tab_lesson` per ui-polish §4.8) and by the onboarding card "Start the course". Entering it saves and restores the editor layout.

```
┌ top bar (menu + transport, unchanged; engine pill shows Julia / practice engine) ──────────────┐
├ Course map (left, 280 px, resizable) ┬ Canvas (centre, unchanged) ┬ Side dock (right, 380 px) ─┤
│ Unit 2 · Idealized Spiking Neurons   │ population cards, probes   │ [Reader] [Lesson] [Inspector] [Docs]
│ pp. 41–74 ███████░░ 7/13            │                            │ Reader: book-companion text,
│  ✓ t02_01 Charge, current, Ohm      │                            │ equations, figure cards,
│  ● t02_07 ISI, rheobase, f-I  57–59 │                            │ glossary links, "Try it" buttons
│  ○ t02_08 Euler methods  (soon)     │                            │ Lesson: unchanged learn panel
│ [Book map] [Glossary] [Notes]       ├ Plots (bottom, unchanged; + overlays, instruments) ───────┤
└──────────────────────────────────────┴────────────────────────────────────────────────────────┘
```
- The palette is hidden while a lesson runs (learn D3 locks structure anyway) and reachable as a tab in the left panel otherwise.
- Narrow windows (< 1100 px): the course map collapses to an icon rail; Reader and Lesson share the dock with tabs.

### 10.2 Course map panel (`tutorial/map.rs`)
- Tree: Unit header (overline `UNIT 2 · CHAPTER 2`, title, `pp. 41–74`, gradient progress bar as in ui-polish §11.2) → lesson rows: status mark (done ✓, current ring, not started ○), title, page chip, tier badge for unavailable lessons ("Coming in a later update" or "Needs the Julia engine"); prerequisites not done → muted row with tooltip "We suggest finishing … first" (never locked).
- **Book map** view: for the selected unit, a horizontal strip of the chapter's pages with section segments (from `coverage.json`) coloured by completion of their lessons; hover shows section number and title; click opens the lesson. A unit footer shows "Book coverage: 34 of 41 sections done".
- **Continue** button at the top resumes the last step.
- Search box filters lessons, sections and glossary terms.

### 10.3 Lesson-format extensions (spec for L-lessonfmt; all optional fields, schema stays 1, `deny_unknown_fields` kept)
Lesson level:
```json
"engine": "ref" | "julia",                       // default "ref"; julia → checked by bionet-book-check
"book": {"unit": 2, "sections": ["2.3.4"], "pages": [57, 59],
         "figures": ["2.7", "2.8"], "tables": [], "equations": ["2.28-2.33"]},
"prerequisites": ["bionet.tutorial.t02_06_reset_refractory"],
"tier": "R0" | "R0j" | "needs",                   // informational; checker verifies consistency
"requires": ["book.izhikevich2007", "stim_step"], // component ids or "instrument:<kind>"
"instruments": [{"id": "fi1", "kind": "fi", "pops": ["f300", "f1000"]}]
```
Step level:
```json
"requires": ["book.poisson_ref"],                 // step hidden with a "coming soon" note if missing
"reader_anchor": "isi-formula",
"protocol": [{"at_ms": 30.0, "pop": "neuron", "name": "i_e", "value": 85.0}],
"proj_setup": [{"proj": "exc_to_l", "name": "weight", "value": 2.5}],
"controls": {"changeable_proj": [{"proj": "syn", "name": "K_max", "min": 2, "max": 20, "step": 0.5}],
             "dt": {"min": 0.0005, "max": 0.002, "step": 0.00005}},
"runs": [{"label": "fine", "dt_ms": 0.01}, {"label": "coarse", "dt_ms": 1.0}],
"sweep": {"param": {"pop": "patch", "name": "i_e"}, "from": 0, "to": 2000, "step": 50, "run_ms": 1000,
          "metric": {"metric": "mean_rate", "pop": "patch", "window": {"t_start_ms": 200, "t_end_ms": 1000}},
          "curve_conditions": [{"kind": "zero_until", "x": 600}, {"kind": "first_nonzero_ge", "value": 45},
                               {"kind": "pointwise", "expr": "103*exp(-x/14)", "x_domain": [0, 100], "tol_abs": 2}]},
"instruments": ["raster", "trace:cell_a.v", "fi1", "phase:fhn.x1,fhn.x2", "heatmap:axon.v"],
"overlay": {"figure": "2.8a", "csv": "book/reference/out/fig2_8a.csv", "series": ["v"],
            "map": {"t_scale": 20.0, "y_scale": 20.0, "y_offset": -65.0}, "tolerance": {"rmse": 0.05}},
"widget": {"kind": "explorer", "spec": "widgets/w_ohm.json"},
"expected_error": {"code": "nonfinite_state", "run": "coarse"},
"equations": [{"tex": "T = \\tau \\ln\\frac{RI}{RI - V_{th}}", "ref": "2.29",
               "bind": {"\\tau": {"pop": "cell_a", "name": "tau_m"}}}]
```
Conditions gain optional `run` (label) and `relative_to` (a second MetricQuery; tests `ratio_between`, `diff_between`, `lt_other`, `gt_other`). New metrics (§10.3.4 list; definitions as in book-gap §7.1 `book_checks` where they overlap, so one implementation serves both): `v_min`, `v_mean`, `probe_at{t_ms}`, `t_of_max`, `t_of_min`, `isi_mean`, `isi_min`, `isi_first`, `spike_times` (test `list_approx{values, tol}`), `period`, `amplitude`, `cross_time{level}`, `velocity{from, to, level, um_per_index}`, `profile_at{t_ms}` vs CSV (rmse), `trace_rmse{csv | probe}`, `weight_mean`, `weight_ratio`, `weight_frac_near_bounds`, `weight_steps_aligned`, `phase_fraction{probe, freq}`, `spike_shift_max{other_pop}`, `fixed_point{states}`, `classify` (string test `equals`), `widget_answer` (graded by the widget). §10.3.4 = this list.

### 10.4 Reader tab (`tutorial/reader.rs`) and `reader.md`
- One `reader.md` per lesson, CommonMark subset plus directives:
  - `## Interspike interval {#isi-formula}` — anchors that steps reference (`reader_anchor`); the reader scrolls to the current step's anchor and highlights it; "Try it" chips jump to the step.
  - `$$ T = \tau \ln\frac{RI}{RI - V_{th}} $$ {eq=2.29}` — display equations with the book's number.
  - `:::book pages=57-59` … `:::` — "Read along" callout.
  - `:::quote page=96 words=21` … `:::` — short quote; the checker enforces ≤ 25 words and ≤ 2 per lesson.
  - `:::erratum page=64` … `:::` — kind correction box (§12.1).
  - `{{figure 2.8a}}` — figure card (title, page, what it shows, mode badge S/W/D, "Reproduce" button).
  - `{{widget w_ohm}}` — inline widget.
  - Terms in `glossary.json` are auto-linked on first use per section.
- Typography from ui-polish §5 (Inter 15/22 body, headings SemiBold); maximum line length 70 characters; text scale and high-contrast settings apply.

### 10.5 Math rendering and "Explain this equation" (`tutorial/math.rs`, `tutorial/explain.rs`)
- A small TeX-subset layout engine painted with egui text and shapes: `\frac`, `^`, `_`, `\sqrt`, Greek letters, `\dot{}`, `\partial`, `\sum`, `\int`, `\ln`, `\exp`, `\cdot`, `\pm`, `\le`, `\ge`, `\infty`, `\left( \right)`, `\begin{bmatrix}` (≤ 4×4), `\begin{cases}`, `\mathbf`, `\bar`, `\hat`. Unknown commands fall back to the linear text form. Component equations from `bionet-dsl::render::ode_latex` go through the same engine (the dsl's LaTeX output must stay inside this subset; add a dsl test).
- Every rendered symbol is a hit target: hover → tooltip (name, unit, meaning, glossary link) from the equation's `bind`/`glossary` metadata.
- "Explain" button → a card under the equation: one slider per bound variable (bound to lesson parameters only when the step lists them as changeable; otherwise a local sandbox copy), the computed result live, a mini-plot over a chosen variable, and "Show me in the simulation" which highlights the bound population.
- Accessibility: each equation has a spoken/linear form ("T equals tau times the log of R I over R I minus V threshold").

### 10.6 Figure-reproduction mode (`tutorial/figure.rs`)
- Figure cards in the reader and on steps with `overlay`. "Reproduce" sets up the step (or opens the `examples/book_*` network for figures without a step), runs it, and draws the book's reference curve dashed (label "book, Fig 2.8a, p. 59") under the live curve (solid), with axes matching the book (a "book units / BioNet units" toggle applies the CSV's scaling header).
- A fit readout (RMSE, max deviation, pass/fail against the step's tolerance) with the status mark style of ui-polish §9.9.
- Figures marked D show the original drawing; W figures open their widget.
- Export: "Save figure" writes PNG (CPU rasterizer of learn §17) and the CSV of the live series.

### 10.7 Glossary, notes, progress
- `tutorial/glossary.json`: `[{"term", "aliases", "short" (≤ 25 words), "long", "symbol", "unit", "lessons", "pages"}]`; seeded from the book index (terms only) and written originally. Glossary tab in the left panel with search; links from reader, step texts, quiz feedback and docs panel.
- Notes: per lesson free text (Markdown), per step "I found this hard" flag; stored in the learn progress file (`storage.rs`) under `tutorial.notes[lesson_id]`; "Export my notes" writes one Markdown file per unit.
- Progress (extends learn §10.2 `Progress`): `tutorial: {lessons: {id: {state, steps_done, predictions_right, quiz_score, last_step, seconds}}, units: {…}, last: {lesson, step}}`; book coverage computed from `coverage.json`.

### 10.8 Availability and engines
- At startup and on engine change: available component ids (catalog), engine kind (Julia or the practice RefClient), instrument kinds compiled in, and each lesson's/step's `requires` → status `available`, `needs_julia`, `coming_soon`. Lessons with `engine: julia` show a banner on the practice engine ("This lesson needs the full engine. BioNet could not start Julia.") and disable experiments; reading and widgets still work.
- Steps with unmet `requires` are skipped in the step list with a note "This part arrives in a later update", never blocking completion.

### 10.9 Flows
1. **First run:** splash → onboarding card "Start the course (Unit 0)" → t00_01.
2. **Lesson:** open → reader scrolls to the intro anchor, lesson card at S1 → each finished step scrolls the reader → recap, quiz and celebration (learn §12.9) → "Next lesson" or back to the map.
3. **Figure:** reader figure card → Reproduce → overlay + fit readout → "Explain the difference" opens the step's explanation.
4. **Explain:** equation → Explain → sliders → "Show me" highlights.
5. **Review:** unit page (click the unit header): unit recap, all quizzes as practice, book-coverage strip, notes.

### 10.10 Data files (curriculum lanes write; app reads; embedded by `build.rs` like lessons, override `BIONET_TUTORIAL_DIR`)
```
tutorial/
  tutorial.json            manifest: units in order, lesson ids, titles, pages (core lane)
  glossary.json            (core lane)
  coverage.json            book section → lesson ids and steps; figure → step; table → step (core lane; L-audit reads it)
  figures.json             figure id → {page, caption_summary (original), mode, csv, lesson/step} (core lane)
  schema/                  JSON schemas of the above, widget kinds, reader directives (core lane)
  u00_welcome/unit.json
  u00_welcome/t00_01_welcome/{lesson.json, reader.md, widgets/*.json, assets/*.svg}
  u01_brain_as_computer/…  u02_idealized_neurons/…  u03_idealized_synapses/…
  u04_conductance_models/… u05_cables/…  u06_isolated_neuron/…  u07_dynamical_systems/…
```
`unit.json`: `{"unit": 2, "title", "chapter_title", "pages": [41, 74], "summary", "lessons": ["t02_01_charge_ohm", …], "recap", "goals"}`.

### 10.11 Acceptance for L-tutorial-ui
- Opens every unit whose content lanes have merged; runs every available step of every lesson on Julia; R0 lessons also on the practice engine.
- Headless screenshot scenes (ui-polish §19, both themes): course map, book map, reader with an equation and a figure card, explain card, overlay with fit readout, glossary, notes, a "coming soon" step, a "needs Julia" banner.
- Tests: reader directive parser (all directives; quote-length rule), math layout (fractions, matrices, unknown-command fallback; every `ode_latex` output of the 21 existing components renders without fallback), coverage computation, progress round-trip, availability gating with a fake catalog, widget-spec validation for the five kinds.
- 60 fps with reader + 2 plots + overlay open (ui-polish perf rule).

---

## 11. Delivery waves and authoring lanes

### 11.1 What can be authored when

| Wave | Starts after | Lessons (complete unless a step list is given) | Count |
|---|---|---|---|
| **T0 (now)** | nothing | `R0`: t00_01; t01_02, t01_03, t01_04, t01_05, t01_06, t01_07; t02_01, t02_02, t02_04 (S1–S5, S7), t02_05, t02_06, t02_07, t02_09 (without S6), t02_12 (S1–S5, S8), t02_13; t03_01, t03_02, t03_04, t03_07, t03_11. `R0j`: t01_01; t03_14 (S1–S3, S5, S8–S9); t04_01, t04_02 (without S5), t04_03 (without S5–S6), t04_04, t04_07 (S1–S5, S7), t04_08 | 21 + 8 |
| **T1** | L-lessonfmt, L-harness, L-stim, L-ch2, L-ch3syn, L-ch4 (wave-1/2 content) | add the T0 steps that need protocols, metrics or `engine: julia`; t02_03, t02_08, t02_10, t02_11; t03_03, t03_05 (S1–S5, S7), t03_08, t03_09, t03_15; t04_02 S5, t04_03 S5–S6, t04_06 | 10 lessons + steps |
| **T2** | L-instruments, L-tutorial-ui (widgets, overlays), L-ch7, L-whitelist + L-stoch | t03_06; t04_05; t07_01 … t07_09; t02_12 S6–S7, t03_05 S6, t03_16, t03_17; every `fi`, `hist`, `psth`, `phase` and overlay step in earlier lessons | 13 lessons + steps |
| **T3** | L-cable + L-ch56 (units 5–6); L-plasticity + L-ch3plast (plasticity) | t05_01 … t05_13; t06_01 … t06_10; t03_10, t03_12, t03_13, t03_14 S4, S6, S7, t03_11 optional STP step | 26 lessons + steps |
| **T4** | everything | tutorial audit with L-audit: every coverage row green, every pinned value re-measured, copyright and writing-level lint | — |

Notes:
- T0 lessons are written **schema-1-pure** so they pass today's `bionet-lesson` checker on bionet-ref (R0) and play in today's app (`BIONET_LESSONS_DIR=tutorial/u02_idealized_neurons` works because the loader expects `<dir>/<lesson>/lesson.json`). Steps that need extensions are kept in the lesson's `extras.json` (the lessons-lane sidecar pattern, lessons.md §6) and folded in when L-lessonfmt lands.
- R0j lessons are playable now on Julia in the app; their CI check arrives with L-harness + L-lessonfmt (`engine: julia`). Their numbers in this plan come from re-implementations and are pinned at T1.
- Widgets, figure cards and the reader appear only with L-tutorial-ui (T2). Until then the narrative text stands alone (every step text above is written to work without its widget).

### 11.2 Lanes (disjoint ownership)

| Lane | Owns | Waves | Size | Opus plan? |
|---|---|---|---|---|
| **L-tutorial-core** | `tutorial/tutorial.json`, `tutorial/glossary.json`, `tutorial/coverage.json`, `tutorial/figures.json`, `tutorial/schema/**`, `tutorial/u00_welcome/**`, new test crate `crates/bionet-tutorial-check/**` | T0 first (others depend on its schema and checker), then maintenance | M | short |
| **L-tutorial-u12** | `tutorial/u01_brain_as_computer/**`, `tutorial/u02_idealized_neurons/**` | T0 → T1 → T2 | L | no (this plan) |
| **L-tutorial-u3** | `tutorial/u03_idealized_synapses/**` | T0 → T1 → T2 → T3 | L | no |
| **L-tutorial-u47** | `tutorial/u04_conductance_models/**`, `tutorial/u07_dynamical_systems/**` | T0 → T1 → T2 | L | no |
| **L-tutorial-u56** | `tutorial/u05_cables/**`, `tutorial/u06_isolated_neuron/**` | T3 | L | no |
| **L-tutorial-ui** (book-gap lane) | `crates/bionet-app/src/tutorial/**` + registration | T2 (after L-instruments, L-lessonfmt) | L | yes (§10 is its spec) |

Rules:
- Curriculum lanes edit only their `tutorial/u<N>_*` folders. Shared files (manifest, glossary, coverage, figures) belong to L-tutorial-core; unit lanes send additions as `tutorial/u<N>_*/core_requests.json` (glossary entries, coverage rows), which the core lane merges (same sidecar idea as `extras.json`).
- No curriculum lane edits components, examples, engines or app code. Needs go to `docs/NEEDS.md` of the lane copy (CONTRACT rule).
- Order inside each unit lane follows the lesson ids; each lesson lands with its pinned values and passes `bionet-tutorial-check` before the next starts.

### 11.3 `bionet-tutorial-check` (test-only crate, L-tutorial-core)
Modelled on `bionet-lessons-check` (lessons.md §4):
- `manifest_consistent`: every lesson in `tutorial.json` exists, ids match directories, units in book order, pages within the unit range.
- `lessons_parse_and_validate`: `Lesson::from_json` + `validate_with_components` (builtins for R0; the full catalog plus `engine: julia` routing once L-lessonfmt exists).
- `r0_lessons_pass_on_ref`: every R0 lesson's run steps pass with the step `solution`; predictions graded with the correct answer; Poisson-dependent conditions over seeds 1..20 (lessons.md rule 6).
- `julia_lessons_pass` (ignored until L-harness): through `bionet-book-check`.
- `tutorial_pinned_values`: measured values (seed 1) at 1e-4 (deterministic) as in `lessons_pinned_values`.
- `coverage_complete`: every row of §8.1/§8.4/§8.5 present in `coverage.json` and pointing at existing steps.
- `writing_level`: lessons-lane lint (mean ≤ 12.5 words, none > 30) over learner-facing text.
- `copyright_lint`: quote directives ≤ 25 words, ≤ 2 per lesson; no reader paragraph longer than 120 words without an original-text marker (reviewer checklist item; the book text is not shipped, so overlap cannot be computed automatically).
- `widget_specs_valid`: JSON schema per widget kind; every expression parses with the `bionet-analysis` evaluator.
- Commands follow `~/.claude/rules/rust-builds.md` (dn1-build check; nextest in `~/code/targets/<lane>-test`).

---

## 12. Errata, risks and decisions

### 12.1 Book errata the tutorial corrects (shown as kind "Erratum" boxes)
| Page | Book says | Correct | Lesson |
|---|---|---|---|
| 51 | C = 3 × 10⁻¹⁹ F (cat motoneuron) | 3 × 10⁻⁹ F (gives τ = 3.6 ms) | t02_03 |
| 57 | Fig 2.7b caption t_ref = 0.2 s | ≈ 0.2 ms (plotted rates are hundreds of Hz) | t02_07 |
| 64 | 7 nA × 7 MΩ = 47 mV | 49 mV | t02_09 |
| 85 | two opposite sign rules for EPSC/IPSC | E_syn − V > 0 ⇒ EPSC | t03_03 |
| 95 | eq 3.24 lacks Δt | t_spike = t + Δt·(V_peak − V(t))/(V(t+Δt) − V(t)) | t03_09 |
| 101 | "there are not inhibitory synapses" | synapses cannot change sign (inhibitory synapses exist) | t03_12 |
| 123 | valence ±1 ↔ 6.2 × 10⁻¹⁹ C | 1.6 × 10⁻¹⁹ C | t04_02 reader |
| 124 | E_K "−80 mV" in prose | −75.9 mV (the book's own calculation) | t04_02 |
| 157, 177, 189–195 | Fig 5.4 current units; Fig 5.13 "100 sec"; appendix units (g_m "10¹ S/m²", area "0.314×10⁻³ µm²"); δ factor 1000 in text vs 10 in code | 10⁻¹⁰ A per mm; 100 ms; g_m = 0.05 mS/cm², area = 314 µm²; factor 10 | t05_04, t05_10, t05_12 |
| 164 | grid spacing "0.5" | 0.05 | t05_05 |
| 185, 194 | AP started by modified end rows; speed "≈ 2.5 ms per mm" | tutorial starts APs with explicit end pulses; plot suggests ≈ 2 ms per mm (0.4–0.5 mm/ms) | t05_12 |
| 188 | Python listing `A[20,20] = -2*eta*theta` | 1 (Dirichlet row) | t05_13 |
| 210–244 | eq 6.24 (g_{µ,µ+1} for g_m), eq 6.42 (γⁿ for γⁿ⁺¹), "resistance density", Fig 6.11 root, "80 node compartments", "Table 4.2" for 6.2, Fig 6.23 caption, Fig 6.22 missing "1 −", cable 5 mm vs 6.025 mm, I_inj sign 6.74 vs 6.89 | as noted in t06_03 … t06_10 reader boxes | t06_03 – t06_10 |
| 234 | Hines back-substitution uses x_{i+1} | x_{p[i]} | t06_09 |
| 266 | draft note "Is this used later?" | (omitted) | — |
| 275–276 | FHN Jacobian lower-right −(1/3)(0.08); τ ≈ −1.34, Δ ≈ 1.04 and τ ≈ 0.51, Δ ≈ 0.99; cubic "x³ + 0.25x − 0.875" | −0.8/3; τ ≈ −1.58, Δ ≈ 1.35 and τ ≈ 0.268, Δ ≈ 0.857; (1/3)x³ + 0.25x − 0.875 (equilibria unchanged) | t07_08 |
| 276 | Poincaré-Bendixson "case I = 0.4" | I = −0.4 | t07_08 |

### 12.2 Risks
1. **Unpinned Julia numbers.** R0j and later values come from Python ports (BNSS-1 LIF, RK4 HH, FE Izhikevich) or book-gap B. Mitigation: pin on Julia at T1 before merging; bands, not exact values, for anything solver-dependent.
2. **Poisson streams depend on population ids** (NEEDS S5): all Poisson conditions are bands over seeds 1..20; the app's engine ids differ.
3. **Schema creep.** The tutorial needs many format additions. Mitigation: one owner (L-lessonfmt), additive optional fields only, R0 lessons stay schema-1-pure until then.
4. **Long runs.** t03_14 (300 s, 1200 inputs) and cable lessons are heavy; route them to Julia, use "max speed" runs with a progress bar (learn §12.4), and keep windows short where possible.
5. **Calibration of Song et al.** BioNet's builtin STDP is additive with per-synapse bounds and conductance units; Song's balanced regime needs parameter calibration (t03_14 network note). If calibration fails, S3 falls back to "output rate ratio < input rate ratio" only.
6. **Math rendering in egui** is new work; the fallback linear form keeps lessons usable if layout fails.
7. **Copyright review** cannot be fully automated; the core lane keeps a reviewer checklist and the quote directive.
8. **Duplicate lessons.** book-gap gives content lanes `lessons/1N_book_*`. Overlap with the tutorial wastes effort (decision T-D1).
9. **Learner overload in Units 5–6.** They are numerical-methods heavy; every lesson keeps one idea and offers "skip the maths" reading paths (reader sections marked optional), and the course map suggests Unit 7 after Unit 4 for learners who want neurons first.

### 12.3 Decisions requested from the coordinator
| # | Decision | Recommendation |
|---|---|---|
| T-D1 | Content lanes' `lessons/1N_book_*` vs tutorial lessons | Content lanes keep **examples** (`examples/book_*`) and `book_checks`; they drop their planned lessons or ship at most one "lab" lesson per chapter, which the tutorial links as optional practice. The curriculum lives in `tutorial/**`. |
| T-D2 | Where tutorial lessons load from before L-tutorial-ui | Author in `tutorial/**`; play via `BIONET_LESSONS_DIR`; L-tutorial-ui adds the `tutorial/**` embedding and loader. |
| T-D3 | Widgets as data | Accept the five widget kinds (§9.5) with JSON specs; bespoke algorithms only as `stepper` ids implemented in the app. |
| T-D4 | `reader.md` format | Accept the CommonMark subset + directives of §10.4; parser and lint live in L-tutorial-core (schema) and L-tutorial-ui (renderer). |
| T-D5 | Step `requires` semantics | Hide unmet steps with a note; never block lesson completion; the checker treats them as skipped. |
| T-D6 | Lesson ids and directory names | Accept `t<UU>_<LL>_<slug>` and `bionet.tutorial.*` ids; reserve the prefix in CONTRACT. |

---

## 13. Summary of what each lane must read
- **Curriculum lanes:** §1 (rules), their units in §3–§7, §8 rows for their units, §10.3–§10.4 (formats), §11.
- **L-lessonfmt:** §1.3, §10.3 (exact fields and metrics), §11.1 (T0 schema-1 rule).
- **L-instruments:** §9.2, §10.6 (overlay behaviour).
- **L-tutorial-ui:** §9.5, §10 (all), §11.2.
- **L-harness:** §9.1 (CSV scaling header, extra references), §9.4, §8.4 (which figures need CSVs).
- **Content lanes:** §9.1 requests.

## Coordinator rulings (2026-11-13)
T-D1 … T-D6 are ACCEPTED as recommended in §12.3. Since L-lessonfmt and L-harness have already merged into main, the T0 "schema-1-pure" rule is lifted: lessons may use the L-lessonfmt extensions now (docs/plans/l-lessonfmt.md) and Julia lessons are checked with `bionet-book-check` (docs/plans/l-harness.md). Existing `lessons/10_book_ch2`, `12_book_ch4_hh`, `13_book_ch7_dynamics` (and the planned 14/15 cable, 17 noise labs) are kept as optional per-chapter "lab" lessons that the tutorial links.

## User mandate (2026-11-13, binding for every curriculum, game and audit lane)
- The companion book is `tutorial/nnBook2015_main.pdf` (same file as /mnt/e/DL/nnBook2015_main.pdf). It becomes a *reference*; BioNet is the complete learning experience.
- **Everything in the book must be a lab or tutorial in this software** (no section left as reading only, except front/back matter). Draft/stub sections still get a playful lab or a justified exception recorded in coverage.json.
- Audience: simulation- and game-minded students who prefer gamified, hands-on learning. Gamification is specified in docs/plans/game.md.
- Ignore `tutorial/SimTut.html` (a generated test page, not a source). The book PDF is the only source.
