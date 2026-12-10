# 01: Content audit (Teacher, round 1)

Date: 2026-11-26. Author: Teacher.
Question: can a bright 16-year-old, with no book and no neuroscience, learn from this content alone and end up designing their own networks?

## Verdict in six lines

1. **Sentence by sentence, the writing is very good.** It uses short sentences, plain words, worked numbers and honest caveats. It is better than most textbooks written for teenagers. Keep the voice.
2. **The order is the book's order, not a learner's.** A student reads 21 lessons about one neuron, plus circuits and numerical methods, before lesson 22 (`t03_01`) first treats two connected neurons as the topic. Inhibition in a network, decisions, rhythm and memory, the things a teen cares about, are not in the main course at all. They live in extra labs, a boss and the example library.
3. **The course never asks the student to build anything.** Across 78 lessons there are 6 UI tasks, and all 6 are in the Welcome lesson (pan, zoom, run, pause, probe, see a trace). There are 0 "add a neuron" or "connect" tasks. All 51 hands-on steps (32 manipulations, 19 challenges) move a slider on a network that is already built. During a lesson the Toolbox says *"Finish or leave the lesson to build your own network."* The course teaches people to watch networks, not to design them.
4. **Reading far outweighs doing.** A typical lesson carries about 820 words (467 in the Reference, 357 on the step cards) for 1 to 3 runs. Before the first action, the student reads 39 to 326 words of card text (median 147).
5. **The game layer punishes the very behaviour the course asks for.** The course says *"Wrong guesses are fine."* Yet one wrong guess in the Welcome lesson dropped the try from 3 possible stars to 1 (screenshot 12). XP, ranks, star-count badges and streaks reward clicking through, not thinking.
6. **There are three learning systems, and they teach the same things twice or three times** (course, game worlds, Extra labs, plus 85 examples). For the same topic, a student cannot tell which one to open.

Below are the evidence and the parts that must be kept.

---

## 1. What I examined

- `tutorial/tutorial.json` (8 units, 78 lessons) and every `unit.json`.
- Read in full (card text, `reader.md` and `meta.json`): `t00_01_welcome`, `t01_01_computing_element`, `t01_02_synapse_dale`, `t01_03_speed_limits`, `t02_01_charge_ohm`, `t02_05_if_neuron`, `t02_08_euler_methods`, `t03_01_networks_graphs`, `t03_03_alpha_conductance`, `t03_12_stdp_rule`, `t07_01_state_space`, `t07_04_fhn_excitability`. Skimmed the cards of all other lessons with a script that measures every lesson (word counts, step types, task kinds, first appearance of terms).
- `game/campaign.json`, `game/worlds/w00..w07, summit`, `game/badges.json`, `game/ranks.json`, bosses `b1_calm_cortex` and `b6_build_neuron`, lab `lab_circuit_detective`, and the minigame kinds (46 files: 22 sequence, 16 spot-the-slip, 13 choice, 9 estimate, 3 numeric, 3 hotspot).
- All 15 `lessons/*/lesson.json` (the Extra labs). I read `06_wta` in full.
- `tutorial/glossary.json` (203 terms), `docs/guide/teacher-guide.md`, `docs/usability/2026-11-17-intuitiveness-review.md`.
- The 17 hand-made examples (`examples/*/example.json`), the sandbox detectors (`crates/bionet-game-data/src/detect.rs`) and the lesson checker metrics (`crates/bionet-lesson/src/format.rs`, `ext.rs`).
- **I drove the real app as a new student** (display 173, fresh profile) through all of Lesson 0.1 and into Lesson 1.1. Screenshots are in `.scratch/redesign/shots/teacher/01.png` to `28.png`.

---

## 2. What a student actually experiences (from driving the app)

| # | Shot | What happened | Teacher's reading |
|---|---|---|---|
| 1 | 01 | First screen: a modal "Make your first neuron fire" asks for a nickname. Behind it the screen shows **four** "Start learning" / "Start this lesson" buttons and a Reference page that opens with *"This course follows the textbook Brain Simulation by Anthony Maida."* | The first words a student reads are about a book they don't have. |
| 2 | 02 | World map: 9 worlds, "0/54 stars", "Badges 0/72", XP bar, "Daily practice", "Crown: boss · Diamond: extra lab · Square: mini-game · Dotted ring: try an earlier level first". | A legend to learn before anything has moved. |
| 3 | 03 | Play opens the **Lesson reading** tab, not the step card. The card is one tab away ("Go to the Lesson tab"). | The default view starts with reading. |
| 4 | 04-06 | Step 1 is text about the course. Step 2 is a "prediction" about the course itself ("What will you do in almost every lesson?"). | Two steps of talk about the course before any science. |
| 5 | 07-08 | Step 3: pan and zoom. The card says *"drag the empty canvas"*. The floating goal box says *"drag the empty background with the right mouse button"*. The goal box covers the orange group. | Two sets of instructions that disagree. |
| 6 | 09-11 | Step 4: *"About how many spikes per second will one cell fire? About 4 / About 40 / About 400"* given *"a steady push of 300 pA"*. | The student has no basis for this guess. A prediction needs a mental model to predict *from*. This one is a lottery. |
| 7 | 12 | I chose 400. The run shows 40 Hz. **The card now reads "This try can still earn 1 star"**. | A guess with no information cost two thirds of the stars. That teaches students to hold back, or to peek. |
| 8 | 12 | The first spikes appear after **about 3 minutes and 9 clicks**, and they appear in the raster at the bottom. On the zoomed canvas nothing visibly fires. | This misses the brief's "first spike within 2 minutes". The spike shows up in a chart, not on the neuron. |
| 9 | 13-14 | Step 5 "Press Run" re-runs the same 200 ms ("Just watch: there is nothing to change here"). Pass conditions are shown in checker language: *"drive makes more than 0 spikes (from 0 to 200 ms) — measured 200.00 spikes"*. The goal box still shows "Press Run / Press Pause" unticked. | A repeat run with no new question. The checker leaks its internals. |
| 10 | 15-16 | Step 6: the card says *"Just watch: there is nothing to change here"*. The goal box says *"click one neuron"*. | Conflicting instructions again. |
| 11 | 18-19 | Lesson complete: star, +70 XP, rank bar, two badges ("First Spike", "Lab Graduate"), "Unlocked on the map", a 3-question quick check, and three buttons. The quick check asks *"What does a prediction mean in this course?"*. The right answer, "Your best guess before you run", is the behaviour that just cost me two stars. | Too many rewards on one screen, and the message contradicts itself. |
| 12 | 20 | "Next lesson" brings up **"Save 'Untitled' before starting the lesson? Recorded results have not been preserved."** | A file-management choice put to a learner in the middle of the flow. |
| 13 | 21 | Lesson 1.1 step 1 describes *dendrites, soma, axon, trigger zone*. The canvas shows two boxes called `patch_a` and `patch_b` with one dot each. The neuron drawing is in the other tab. | The words and the picture don't match. |
| 14 | 22-26 | A good prediction: "Stronger push, bigger spike?" (a real misconception). But the evidence is two overlapping squiggles squeezed into the left quarter of a 0–400 ms voltage plot (the run is 100 ms), and the key fact arrives as text: *"measured 39.66 mV ... measured 40.23 mV"*. Again I guessed wrong, and again "can still earn 1 star". | The "aha" sits in two numbers, not in something the student sees. |
| 15 | 27 | Reference text runs off the right edge of the panel. | Layout bug (Designer's area). |
| 16 | 28 | Sandbox during a lesson: *"Finish or leave the lesson to build your own network."* | Building is walled off from learning. |

---

## 3. Measurements

### 3.1 Whole course (78 lessons, script over every `lesson.json` and `reader.md`)

| Measure | Value |
|---|---|
| Lessons | 78 (Unit 0: 1, U1: 7, U2: 13, U3: 17, U4: 8, U5: 13, U6: 10, U7: 9) |
| Mean Reference length | 467 words (range 172–920) |
| Mean step-card text (text, prompt, goal, explanation; not counting options) | 357 words (range 181–882) |
| Steps per lesson | 5–15 (mean 8.5) |
| Predictions | 144 (about 1.8 per lesson) |
| Hands-on steps | 32 manipulations and 19 challenges, all of them slider changes on a fixed network |
| UI tasks (pan, zoom, run, probe...) | 6, all in `t00_01` |
| Build tasks (add a group, connect, wire inhibition) | **0** |
| Lessons whose Reference has 10 or more math expressions (inline or display) | 30 of 78 |
| Lessons in Units 4–6 (Hodgkin-Huxley, cables, compartments, implicit solvers) | 31 of 78 (40 %) |

### 3.2 Sample lessons

"Words before first action" is card text read before the first step that runs something or sets a task. "Doing" counts steps that run or change something.

| Lesson | Words before first action | Card + Reference words | Doing / steps | Math expressions (Ref.) | What it assumes |
|---|---|---|---|---|---|
| `t00_01_welcome` | 106 | 360 + 561 | 3 / 7 | 0 | pA, mV, Hz explained in passing; "threshold" |
| `t01_01_computing_element` | 160 | 303 + 552 | 2 / 7 | 0 | "Hodgkin-Huxley membrane, which Unit 4 explains"; mV, pA |
| `t01_02_synapse_dale` | 108 | 315 + 535 | 2 / 8 | 0 | reversal potential, EPSP/IPSP, nS, conductance, LTP/LTD, **BCM rule with sliding threshold**, all in lesson 2 of the course |
| `t01_03_speed_limits` | 105 | 329 + 398 | 3 / 8 | 0 | 1/x reasoning, refractory period |
| `t01_04_cortex_map` | 223 | 314 + 544 | 1 / 8 | 0 | an anatomy tour; little to do |
| `t02_01_charge_ohm` | 190 | 311 + 548 | 3 / 9 | 10 | Ohm's law (fine); `I = dQ/dt`, a **derivative**, with a "Math refresher"; megaohm-to-mV/pA unit conversion; "capacitance is the next lesson's topic. Here just use it as the size knob" |
| `t02_05_if_neuron` | 119 | 259 + 445 | 2 / 8 | 14 | `C dV/dt = -(V-E_rest)/R + I` on the card; exponential `1 - e^{-t/τ}`; Kirchhoff sign convention |
| `t02_08_euler_methods` | 209 | 358 + 560 | 2 / 10 | 10 | tangents, first-order error, `e^{-Δt/τ}` |
| `t03_01_networks_graphs` | 207 | 631 + 482 | 3 / 10 | 0 | "driving force", reversal potential; the first network lesson, at position 22 |
| `t03_03_alpha_conductance` | 280 | 718 + 679 | 4 / 10 | 46 | `G(t) = K t e^{-t/τ}`, solving `K = e·G/τ` |
| `t03_12_stdp_rule` | 110 | 451 + 429 | 2 / 8 | 23 | piecewise exponential, a calculator, area = height × width of an exponential tail |
| `t07_01_state_space` | 152 | 243 + 485 | 1 / 6 | 4 | `dx1/dt = x2`, vector fields |
| `t07_04_fhn_excitability` | 42 | 214 + 430 | 4 / 7 | 2 | a cubic ODE, "negative I is depolarising" (a sign trap) |

**Reading-to-doing ratio.** Roughly 820 words for each 2–3 runs. At a teen's careful reading speed (150–200 words per minute) that is 4–5 minutes of reading per minute of experimenting. A 5–10 minute lesson for this age should be the other way round.

### 3.3 Prerequisites, as a 16-year-old meets them

| Lesson index | Assumes | Does a bright 16-year-old have it? |
|---|---|---|
| 0 (`t00_01`) | pA, mV, Hz, a guess about firing rate | Units: yes, with a sentence of help. The guess: no basis. |
| 2 (`t01_02`) | reversal potential, conductance in nS, BCM | No. These are graduate-level terms in lesson 2. |
| 7 (`t01_07`) | Hodgkin-Huxley, Izhikevich named | Names only. Fine if they stay names. |
| 8 (`t02_01`) | Ohm's law, series/parallel, `dQ/dt` | Ohm: yes (school physics). Derivative: many have not met it. The refresher helps but comes too early. |
| 9–12 (`t02_02`–`t02_05`) | capacitors, RC charging, `e^{-t/τ}`, `C dV/dt` | Capacitor: some. Exponentials: maybe (Algebra 2). A differential equation: **no**. |
| 15, 20 (`t02_08`, `t02_13`) | numerical integration, linear ODEs | Coders can follow the loop. The ODE theory is out of reach. |
| 22+ (Unit 3) | alpha functions, solving for K, implicit stability | Expert. |
| 38–68 (Units 4–6) | HH gating, cable equation, Crank-Nicolson, tridiagonal solvers, Hines | First-year university and beyond. |

To its credit, the Reference always says what an equation means in words, and often gives a three-line code loop (`t02_05` *"for step in range(n_steps): v += dt * ..."*). That is the right bridge for a coding teen and must be kept. The problem is not the quality. It is that **the main line requires this material before anything interesting happens.**

### 3.4 New words before they mean anything

The writing lints catch long sentences, but not *conceptual* forward references:

- `t00_01` step `predict_firing`: *"300 pA (picoamperes, a tiny electric current) ... About how many spikes per second?"* The unit is defined, but the student has no sense of what 300 of them does.
- `t01_01` Reference: *"The model is the Hodgkin-Huxley membrane, which Unit 4 explains in detail."* That promise comes due 37 lessons later.
- `t01_02` step `ltp_ltd_preview`: *"A famous model, the BCM rule, uses a sliding threshold to keep this stable. Unit 3 returns to it."* This is noise for a beginner.
- `t02_01` step `double_area`: *"Capacitance, in picofarads (pF), is the next lesson's topic. Here just use it as the size knob."* The model asks for a parameter the student cannot understand yet.
- `t03_01` step `one_crowd`: *"Each open synapse pulls the voltage toward its own battery at 0 mV, its reversal potential ... This gap is called the driving force."* Three new ideas squeezed into the explanation of a result.
- On the canvas, labels such as `k=10 · 0.5 nS` (shot 09) and group ids such as `patch_a`, `fhn_edge` and `drive_to_cells` are code names, not words.
- `06_wta` (an otherwise excellent lab) switches the referee off with *"Set the referee's firing threshold to 20 mV. Its voltage can never get that high."* That is a hack, not a concept. Rates are given as *"0.012 per ms"*.

### 3.5 Book order against learner order

| A teen wants to see... | First appears in the course at | Where it lives now |
|---|---|---|
| A neuron fire | lesson 1 (after about 3 minutes) | fine, but a chart, not the neuron |
| Two neurons talk | lesson 22, `t03_01` (about 5–7 hours in) | also lab `02_synapses` |
| Inhibition calming a crowd | not a course lesson | boss `b1_calm_cortex`, lab `04_balance`, example `brunel_ei_balance` |
| A decision (winner takes all) | not in the course | lab `06_wta`, example `winner_take_all` |
| A rhythm (walking, breathing) | not in the course | example `half_center_oscillator` |
| A memory that stays on | not in the course | example `rate_memory` |
| A domino chain of spikes | not in the course | example `synfire_chain`, badge "Domino Effect" |
| Learning from timing | lesson 32+, `t03_12` | lab `05_stdp`, example `stdp_learning`, boss b3 |
| Building it yourself | never in the course | Sandbox only, after leaving the lesson |

Unit 1 is the book's survey chapter, so it reads like one. `t01_04_cortex_map` (223 words before its single run) and `t01_05_columns_maps` (14 steps, a 3,560-cell Traub column) are anatomy tours. They are interesting once a student cares, but they come before the student has built even one connection. Unit 2 then teaches the physics of one cell from charge upward: Ohm, capacitor, RC, IF, refractory, f-I, Euler, units, Izhikevich, step size, Poisson, linear ODEs. That is a physicist's foundation-first order. For a learner it is **"why should I care?" for 13 lessons.**

---

## 4. The game layer: what helps learning, what is noise

| Feature | Data | Effect on learning | Keep? |
|---|---|---|---|
| **Scientist star** (all predictions right on the first lock) | `Scientist: get 2 of 2 predictions right` | **Harmful.** It punishes honest predicting, which is the core habit of the course. Students learn to peek at the Reference explorer first (the card even mentions it: *"Guess before you peek at the explorer"*). | Remove. Reward *committing* to a prediction and *explaining the gap*, never being right. |
| Finished / Master stars | 3 per level, 72 badges | Neutral to mildly useful (Master = solved without "show me"). | Replace with a single "solved" tick per build challenge. |
| XP, ranks ("Membrane Tinkerer" ... ) | `ranks.json`, XP for stars, glossary opens (+1), equation opens (+2) | Noise. XP for *opening* a glossary word or equation rewards clicks. | Retire. |
| Star/count badges (Twenty-Five Stars, Quiz Whiz, Walking Glossary, Week of Spikes) | about 35 of 72 | Noise. Streaks invite shallow daily logins. | Retire. |
| **Discovery badges with detectors** (Domino Effect, Calm Crowd, Chatterbox, Speed Limit, Round and Round, Kaboom, Head-On, Leapfrog) | `detect.rs` checks real network behaviour in the Sandbox | **Excellent.** They reward building something that works, and they already verify topology and dynamics. | Promote into build challenges (see 02). |
| **Bosses** (b1 Calm the Cortex, b6 Build-a-Neuron...) | multi-mission challenges | Good content. b1 is a ready-made build challenge (tune inhibition to 5–15 Hz, then hold it when input rises 25 %). The "boss" framing is harmless. | Keep the missions and fold them into stages. |
| **Daily review / misconception deck** | spaced intervals 1-3-7-14-30 days | **Excellent.** Real retrieval practice, aimed at the student's own wrong predictions. | Keep; it becomes the 5-minute warm-up. |
| Minigames: estimate (9) | Fermi-style ("How far does voltage spread?") | Good: number sense. | Keep where relevant. |
| Minigames: sequence (22) | "Put the program in order" | Good for coders: it reads like Parsons problems. | Keep in the textbook track. |
| Minigames: spot-the-slip (16) | errata in the printed book | Only meaningful with the book in hand. | Textbook track only. |
| Medals, Time Trials, class board | | Noise; time pressure hurts thinking. | Retire (or keep behind a teacher switch, default off). |

Rule I would hold the redesign to: **reward thinking and building, never clicking or being right first time.**

---

## 5. Three overlapping systems

1. **Course** (`tutorial/`): 78 lessons in book order.
2. **Game** (`game/`): the *same* 78 lessons shown as "levels" on a world map, plus 4 game labs, 46 minigames, 8 bosses, badges, XP. It is a second skin with extras, not a second course, but the student sees two maps (course list on the left, world map) that mean the same thing.
3. **Extra labs** (`lessons/`): 15 older stand-alone lessons. `00_basics` duplicates the Welcome. `01_lif`–`06_wta` are the **best beginner material in the repository**: concrete, story-like, built around one surprising result each (the sweets analogy in `06_wta` is exactly how I would teach it). `10`–`17` are book-chapter labs that duplicate the units.
4. **Examples** (85, 17 hand-made with `one_line`, `what_to_watch` and `try_this`): the most *creative* material in the app (half-center oscillator, coincidence detector, rate memory, resonance, inhibition-stabilised network), and no lesson leads to them.

Same topic, many homes: E/I balance appears in `t03_01` text, lab `04_balance`, boss `b1`, example `brunel_ei_balance` and badge "Calm Crowd". STDP appears in `t03_10`–`t03_14`, lab `05_stdp`, lab `16_book_ch3_plasticity`, boss `b3`, example `stdp_learning`, and minigames `mg_seq_stdp_*`. A student cannot tell which one is "the" lesson.

---

## 6. Excellent, must be kept

- **The writing standard**: short sentences, one idea per sentence, a worked number after every formula (`t03_12`: *"pre 20 ms before post gives 103 × e^{-20/14} ≈ 25 percent growth"*).
- **One named misconception per lesson**, with `why_plausible`, `correct_view` and a reason for every wrong option (`option_why`). This is rare and valuable: it is a diagnostic item bank. Keep it, and keep its link to the review deck.
- **Checked, deterministic results.** Every claim in a card ("rises by 7.7 mV") is pinned by the checker on both engines. A teacher can trust it.
- **The predict-run-check loop** (minus the star penalty).
- **Code bridges**: the three-line loops in the Reference (`t02_05`, `t02_08`, `t07_01`).
- **Honest science**: notes such as *"Dale's law is a strong rule of thumb, not an absolute law"*, the first-spike-is-taller note in `t01_01`, and the errata boxes.
- **The beginner labs `02_synapses`, `03_noise`, `04_balance`, `05_stdp`, `06_wta`** and the 17 hand-made examples. They are the raw material for the new main path.
- **The sandbox detectors** (`detect.rs`) and **the checker's metric set** (`mean_rate`, `spike_count`, `first_spike_time`, `isi_cv`, `active_fraction`, crossings, ratios, differences, sweeps). Together they are enough to verify student-built networks (see 02 §4).
- **The glossary** (203 terms with one-line `short` definitions). Good for hover-definitions.
- **The deep course itself**, for the student who wants the textbook. It is a remarkable companion to the book, but it is a *textbook track*, not an on-ramp.

---

## 7. Bottom line

The content can make a student an *expert reader* of a biophysics textbook. It cannot, as ordered, make a bright teen a *designer of networks*: it never asks them to design one, and it reaches the interesting circuits only in side systems. The fix is not to rewrite the science. It is to:

1. reorder around what a learner can see and care about,
2. make building the main activity of every stage,
3. move the book-order course to an optional textbook track,
4. remove the rewards for clicking and for being right first time.

My proposal is in `02-learning-path.md`.
