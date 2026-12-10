# 02: A learning path from first spike to own creative networks (Teacher, rev 2)

Date: 2026-11-26. Author: Teacher. It builds on `01-content-audit.md`.

**(rev 2)** What changed after round 2 (see `03-response.md`):
- Stage 1 is reordered so that the student adds a neuron in lesson 1.2, and an input plus a link in lesson 1.3 (Critic's acceptance test 7).
- Lesson 1.2 no longer depends on the Hodgkin-Huxley (Julia) model. Real spike shape is an optional side lesson, 1.2b.
- **§9 gives buildable specs for every Stage 1 and Stage 2 lesson.** Each spec has its network (built-in engine components only), parameters, steps and checks in the existing lesson format, and marks every value as pinned, closed-form or to calibrate.
- **§10 lists exactly what the checker cannot express today**, with the smallest extension for each.
- §7 has the revised word-for-word text for lessons 1.1–1.3.

## 0. The idea in one paragraph

The student learns brains the way they would learn electronics from a kit: **see one part work, connect two parts, build a small circuit that does a job, then invent one.** Five short stages, each about one class period, move from *a neuron* to *neurons talking* to *circuits with a job* (reflex, brakes, rhythm) to *circuits that decide and remember* to *circuits that learn*. Every lesson is 5–10 minutes, and its main text fits on one card. Every stage ends with a **build challenge on a blank or partly blank canvas**, checked by the existing lesson checker. The path ends in an **open project** with a rubric. The 78-lesson book course stays, unchanged in substance, as the optional **Textbook track**: every main-path lesson links to the textbook lessons that go deeper. The main path never needs them.

Design rules I hold every lesson to:

1. **Something moves within 20 seconds** of opening a lesson.
2. **Predict only when the student has a basis**: the previous step or everyday intuition. No lottery guesses (audit §2, row 6).
3. **Predictions never cost anything.** A student earns credit for *committing* to a guess and for *explaining the gap*, never for being right first time.
4. **Every stage asks the student to build.** (rev 2) The student adds a neuron in lesson 1.2, and adds an input and draws the link in lesson 1.3. From Stage 2 on, they draw every connection themselves. By Stage 3, they wire small circuits from parts.
5. **Intuition first, numbers second, equations optional** (concreteness fading).
6. **One new word per step at most.** Defined on first use, shown as a hover term from `glossary.json`.
7. **Units stay quiet.** The control says "push", with "pA" in small grey text. Results are given in words first: "about 40 spikes a second".

---

## 1. The stages

Effort: about 24 lessons of 5–10 minutes (roughly 3 hours), 5 build challenges of 10–15 minutes, and 1 open project of 1–2 periods.

Legend: **REUSE** = an existing network or lesson with only new wording; **ADAPT** = an existing network changed (a control, a pinned group, a shorter run); **NEW** = new content.
Engine: **B** = runs on the built-in engine (`lif`, `poisson`, `exp_cond`, `exp_cond_stdp`). **J** = needs the full (Julia) engine, which the standard installer bundles.

### Stage 1. Spark: one neuron (about 45 min)

*The student can say:* "A neuron fills up with charge, fires a spike at a threshold and resets. A stronger push makes it fire more often, not harder. It leaks, so a weak push never gets there. It has a speed limit. Random input makes it fire irregularly."

(rev 2: new order; specs in §9.)

| # | Lesson (5–10 min) | Hook / key moment | Source | Eng. |
|---|---|---|---|---|
| 1.1 | **Make it fire** | Drag the push dial: the neuron flashes and clicks | ADAPT `t00_01` network cut to one `lif` cell | B |
| 1.2 | **Louder means faster** | **You add a second neuron**, give it a bigger push, and it fires faster; both reach the same firing line | ADAPT example `lif_fi_curve`; `t02_07` | B |
| 1.2b | *(optional)* **A real spike up close** | Same height, more spikes, with the realistic model | REUSE `t01_01` steps `predict_spike_size`, `all_or_none` (pins kept) | J |
| 1.3 | **Random rain** | Twenty identical neurons fire in lockstep; **you add random spikes and draw the link**, and they scatter | ADAPT example `poisson_drive` (engine-verified); lab `03_noise` | B |
| 1.4 | **The leaky bucket** | The voltage levels off just below the firing line and never fires | ADAPT `t02_05` (pins kept) | B |
| 1.5 | **The speed limit** | A huge push still can't pass about 450 spikes a second | REUSE `t01_03` network and `move_ceiling` challenge (pins kept) | B |
| ★1 | **Build challenge: Metronome** | Make your own neuron tick at a set rate | NEW (P1–P3) | B |

Textbook track, "Go deeper": `t01_01`, `t01_03`, `t02_01`–`t02_09` (circuits, RC, Euler), `t02_12`; boss `b2`.

### Stage 2. Connect: neurons talk (about 45 min)

*The student can say:* "A spike crosses a synapse and gives the next cell a small bump, up or down. One bump is too small, so many must arrive together. Timing matters. A volley can hop from group to group."

| # | Lesson | Hook / key moment | Source | Eng. |
|---|---|---|---|---|
| 2.1 | **A message across the gap** | *You* draw the link from sender to listener; the listener's line twitches by under 1 mV | ADAPT `t03_01` (`divergence` config and pin); `t01_02` (`cleft` text) | B |
| 2.2 | **Strength in numbers** | 15 friends are not enough; *you* link the second crowd and 30 are | ADAPT `t03_01` (`one_crowd`, `two_crowds`, pins kept) | B |
| 2.3 | **Push or brake** | *You* choose Excite or Calm on each link; one bump goes up, one goes down; then brake a busy neuron | ADAPT `t01_02` (`epsp_ipsp` pins kept) | B |
| 2.4 | **Timing is everything** | Two presses together ring the detector; 4 ms apart they don't | ADAPT example `coincidence_detector` (engine-verified), using one-shot senders | B |
| 2.5 | **Dominoes** | *You* draw the missing link and the wave runs down all 5 groups | ADAPT example `synfire_chain` (engine-verified) | B |
| ★2 | **Build challenge: Domino 4 / Doorbell** | Build a chain; build a bell that needs two presses at once | NEW (P4–P6) | B |

Go deeper: `t03_01`–`t03_09` (conductances, alpha function, shunting, stable integration), `t01_02`.

### Stage 3. Circuits with a job: reflex, brakes, rhythm (about 45 min)

*The student can say:* "A reflex is a short wire from sensor to muscle, with a brake on the opposite muscle. Excitation feeding itself runs away; inhibition keeps a crowd calm. Two cells that inhibit each other and get tired take turns, and that makes a rhythm."

| # | Lesson | Hook / key moment | Source | Eng. |
|---|---|---|---|---|
| 3.1 | **The knee-jerk** | Tap the knee: the front muscle fires and the back muscle goes quiet | NEW (sensor `poisson` burst → motor `lif`; interneuron with `exp_cond`, `e_rev = -80`) | B |
| 3.2 | **Runaway!** | Switch the brakes off: the crowd explodes | ADAPT lab `04_balance`; boss `b1` (`predict_runaway`) | B |
| 3.3 | **Brakes keep it calm** | You set the inhibitory weight so the crowd fires gently and irregularly | ADAPT boss `b1` (`m1_tame`); example `brunel_ei_balance`; detector `ei_balance` | B |
| 3.4 | **A beat from a pair** | Left, right, left, right: a walking rhythm from two tiring neurons | REUSE example `half_center_oscillator` (adaptive LIF). A built-in alternative is NEW: an E→I→E loop that pulses at gamma rhythm | J (B alt.) |
| 3.5 | **Neuron personalities** (optional) | The same equations, four numbers changed: regular, bursting, chattering | REUSE examples `izhikevich_zoo`, `spike_frequency_adaptation`; `t02_10`; detector `burster` | J |
| ★3 | **Build challenge: Calm the crowd / Walker / Veto** | | ADAPT boss `b1` missions; NEW (P7–P11) | B/J |

Go deeper: `t01_04`–`t01_06` (cortex, columns, population code), `t03_07` (shunting), `t02_10`/`t02_11` (Izhikevich).

### Stage 4. Decide and remember (about 45 min)

*The student can say:* "A shared inhibitory referee turns a small difference into a clear winner. A group that excites itself can keep firing after the cue is gone. That is a memory, and inhibition can switch it off."

| # | Lesson | Hook / key moment | Source | Eng. |
|---|---|---|---|---|
| 4.1 | **The referee** | Three groups race; add one referee and only one keeps firing | ADAPT lab `06_wta`. Replace the "threshold 20 mV" hack with a referee on/off switch (connection weight 0 or not) and give rates in spikes per second | B |
| 4.2 | **Close race, clear winner** | Change one input and the decision flips | ADAPT `06_wta` (`flip_winner`, the sweets analogy kept word for word) | B |
| 4.3 | **A memory that keeps itself going** | A 50 ms cue; one group stays on for a second | ADAPT example `rate_memory` (rate units, J), or NEW LIF group with strong self-excitation (B) | J/B |
| 4.4 | **The on/off switch** | ON cue starts it, OFF cue (via an inhibitory cell) stops it | NEW | B |
| ★4 | **Build challenge: Referee / Light switch / Gate** | | NEW (P12–P15, P20) | B |

Go deeper: `t01_06` (population coding), `t01_07` (learning and memory).

### Stage 5. Learn: wiring that changes itself (about 45 min)

*The student can say:* "A synapse grows when the sender fires just before the receiver and shrinks when it fires just after. So a neuron learns which inputs predict its firing. With that I can teach a circuit a new reflex."

| # | Lesson | Hook / key moment | Source | Eng. |
|---|---|---|---|---|
| 5.1 | **Fire together, wire together** | Watch a synapse's strength bar grow while both cells fire | ADAPT `t03_10` (Hebb) | B |
| 5.2 | **Before or after?** | Early helper grows, late helper shrinks; the window shown as a picture | ADAPT lab `05_stdp`; `t03_12` (equation in "Under the hood" only) | B |
| 5.3 | **Finding the pattern** | Out of many inputs, the ones that fire together win | ADAPT example `stdp_learning`; `t03_14` | B |
| 5.4 | **Teach a reflex (Pavlov's bell)** | Before training the bell does nothing; after pairing it with food, the bell alone makes the "drool" cell fire | NEW (`exp_cond_stdp`) | B |
| ★5 | **Build challenge: Pavlov / Pattern detective** | | NEW (P16, P17) | B |

Go deeper: `t03_10`–`t03_17` (plasticity types, NMDA, quantal release); boss `b3`.

### Stage 6. Open project (1–2 periods), see §5.

### Elective for keen students: "Inside the spike"

Two bridge lessons into the textbook track: `t04_03_ap_story` (what sodium and potassium do during a spike) and `t07_04_fhn_excitability` (rest and firing as a picture in the phase plane). From there, Units 4–7 of the book course are open as they are.

### What happens to the existing systems

| Existing | New home |
|---|---|
| Course units 0–7 (78 lessons) | **Textbook track**, unchanged in substance, reached from "Go deeper" links and its own map. `t00_01`'s course tour moves there. |
| Labs `02`–`06` | Absorbed into Stages 2–5 (wording kept, networks adapted). |
| Lab `00_basics` | Retired; Lesson 1.1 replaces it. |
| Lab `01_lif`, labs `10`–`17` | Textbook track, attached to their units. |
| Game labs (`lab_*`), bosses `b2`, `b4`–`b7`, finale | Textbook track "chapter challenges". Boss `b1` becomes Challenge ★3; `b3` feeds ★5. |
| Minigames: estimate | Short "Guess the number" warm-ups in the stages where they fit (e.g. `mg_est_rate_ceiling` after 1.4, `mg_est_brain_neurons` in 1.1's "Make it yours"). |
| Minigames: sequence, spot-the-slip, hotspot | Textbook track. |
| 17 hand-made examples | The **Gallery**: each stage's "See more" and the open project's starting points. Their `try_this` lists are ready-made "Make it yours" tasks. |
| Discovery badges with detectors | Kept as **build achievements**. They are honest: they check what the student built. |
| Stars, XP, ranks, streaks, medals, count badges | Retired (see audit §4). Progress = lessons done, challenges solved, projects saved. |
| Misconception deck / daily review | Kept, as the 5-minute warm-up. It now fills from wrong predictions *without* a penalty. |

---

## 2. The lesson template (fits one card, no scrolling at 1280 × 800)

Each lesson is 4–6 steps of these kinds, in this order:

| Step | What the student sees | Max text | Checker / schema |
|---|---|---|---|
| **Hook** | One sentence plus something already moving or ready to move on the canvas (the neuron is visible, large and labelled in plain words). | 25 words | `narrative`, with an auto-run or a single big control |
| **Predict** | A question the student can reason about, 2–3 options that encode real misconceptions, or a one-tap sketch choice ("which line will it look like?" with 3 mini-plots). Wrong answers are recorded for review, never penalised. | 35 words + options of up to 8 words | `prediction` (existing), with `option_why` |
| **Do** | One action, one highlighted control or build tool. | 25 words | `manipulation` / new build task |
| **See** | The app points at the evidence: it highlights the trace, rings the neuron, or draws a marker on the plot ("same height" line). One sentence: "Look at...". | 25 words | checkpoint conditions, shown as plain sentences, not metric names |
| **Explain** | The result in plain words, then one "why". Optional: type one sentence in your own words (self-explanation); a model answer is shown after. | 60 words | `checkpoint.explanation` + optional `reflection` |
| **Make it yours** | A small remix with a clear check: change one thing to reach a target. | 30 words + a goal line | `challenge` (existing) |

Hard limits: **at most 250 words of card text per lesson**, at most one new term per step, and no equations on the card.

**How math appears.** Every lesson has a collapsed **"Under the hood"** box under the Explain step, with three layers the student opens in order:
1. *In words*: "Each millisecond, the voltage moves a bit toward where the push wants it, and a bit back toward rest."
2. *As code* (for coders): the existing three-line loops from the Reference (`v += dt * (-(v - e_rest)/r + i)/c; if v >= v_th: spike; v = v_reset`).
3. *As an equation*, with each symbol hover-labelled, and a link: "Go deeper: Textbook lesson 2.5".

The Reference reader becomes the **Go deeper** panel: closed by default, never the first thing a lesson opens.

**Progress and feedback.** A lesson is done when its steps are done. "Make it yours" is required but has unlimited tries and three graded hints. The last hint shows the answer, which costs nothing, but the lesson log notes "shown". The completion screen shows **one** thing: "You can now: ...", plus a single **Next** button. No save-file dialog inside the path: the path autosaves to the student's notebook.

---

## 3. Where the book fits

- The main path cites no page numbers and never says "the textbook". Its last screen says: "Want the full story, with the maths? The Textbook track follows *Brain Simulation* by A. S. Maida chapter by chapter."
- Each main lesson's **Go deeper** link names one or two textbook lessons (listed in §1).
- The textbook track keeps everything that is scientifically valuable: the figure re-creations, errata, equations, numerical methods, coverage map and book-mode minigames. Nothing is deleted.
- A teacher running a university-style course can set the class to "Textbook track first" in Class settings.

---

## 4. Build challenges: 20 network puzzles

### 4.1 How the checker can verify student-built networks

The checker evaluates queries on named populations (`pop`). For student-built networks I propose two mechanisms, both close to what exists:

1. **Pinned groups** (partly blank canvas). The challenge places locked groups with fixed ids, for example `sensor`, `muscle` and `input_a`, and a "build zone". The student adds and wires anything in between. Conditions query only the pinned ids, so the existing `conditions` and `XCondition` (metric, ratio, difference) work unchanged.
2. **Structure checks** (blank canvas). These reuse the detector style in `crates/bionet-game-data/src/detect.rs` (which already walks projections for `synfire_chain` and classifies inhibitory projections for `ei_balance`). New, small condition kinds: `has_path(from, to)`, `has_inhibitory_proj(into)`, `count_groups(kind) >= n`, and "any group satisfies `<metric condition>`" (a role match: "some neuron group fires 9–11 Hz").

(rev 2) Mechanism 1 is extension **E2 (free-build step)** in §10, and mechanism 2 is **E3 + E4**. With E2 alone, every puzzle with pinned groups (P4, P6–P10, P12–P20) becomes expressible in today's condition language. Timed "button" inputs on the built-in engine use a pinned `lif` with `c_m` = 25 and a `protocol` pulse on `i_e` (5000 pA for 1 ms gives exactly one spike). `protocol` on pop parameters already runs on `bionet-ref` (`t03_07` does it).

Each challenge lists the student-visible goal, the setup, the check (in existing metric names where possible) and the difficulty.

### 4.2 The puzzles

| # | Name | Goal (student wording) | Setup | Check | Level |
|---|---|---|---|---|---|
| P1 | **Metronome** | "Build a neuron that ticks 45 to 55 times a second." (rev 2: 10 Hz needs a push within 1 pA of the firing level, which is too fiddly) | blank | role match: some `lif` pop has `mean_rate` in [45, 55] over [200, 1200) (push about 355–395) | ★ |
| P2 | **Exactly five** | "Make a neuron fire exactly 5 spikes in the first 200 ms." | blank | role match: `spike_count` = 5 in [0, 200) (push about 228–245, closed-form) | ★ |
| P3 | **Late bloomer** | "Push a neuron so its first spike comes at 100 ms (±5)." | blank | role match: `first_spike_time` in [95, 105] (needs a push just above the firing level, which uses 1.3's idea) | ★★ |
| P4 | **Louder goes first** | "Two neurons hear two drums. Make the one with the louder drum fire first." | pinned `drum_loud`, `drum_soft` | `difference(first_spike_time(b), first_spike_time(a)) > 2 ms` | ★ |
| P5 | **Domino 4** | "Build a chain of 4 groups that fire one after another." | pinned `start` volley | detector `synfire_chain`; or differences of `first_spike_time` along the path, each > 0 | ★★ |
| P6 | **Doorbell** | "The bell rings only if both buttons are pressed within 2 ms." | pinned `button_a`, `button_b` (pairs at 50/50 ms and 150/160 ms), pinned `bell` | `bell.spike_count` ≥ 1 in [50, 70) and = 0 in [150, 200) | ★★ (J: timed inputs) |
| P7 | **Veto** | "The output repeats the input, until the veto switch turns on at 500 ms." | pinned `input` (steady), `veto` (`stim_step` at 500 ms), `output` | `output.mean_rate` ≥ 20 in [100, 500), ≤ 1 in [600, 1000); `has_inhibitory_proj(output)` | ★★ |
| P8 | **Calm the crowd** | "Keep the excitatory crowd between 5 and 15 spikes a second, irregular, not silent." | pinned E crowd with self-excitation (from boss `b1`); you add the inhibition | `E.mean_rate` in [5, 15]; `E.isi_cv` ≥ 0.5; detector `ei_balance` | ★★ |
| P9 | **Under pressure** | "Now the input is 25 % stronger. Keep the crowd at 20 or less without touching the input." | P8 + input rate × 1.25 | `E.mean_rate` ≤ 20 (boss `b1` `m2_boost`) | ★★★ |
| P10 | **Knee-jerk** | "Tap: the front muscle fires within 15 ms and the back muscle stays quiet." | pinned `tap`, `front`, `back` (both muscles get a little drive) | `difference(first_spike_time(front), tap time) < 15`; `back.spike_count` in tap window = 0 | ★★ |
| P11 | **Walker** | "Make left and right take turns, at least 3 times each per second." | blank (adaptive LIF available) | each group passes detector `is_bursting`; both `mean_rate` 3–30 Hz; NEW metric `alternation` (fraction of 50 ms bins in which only one group fires) ≥ 0.7 | ★★★ (J) |
| P12 | **Referee** | "Three choices, one winner: A at least 15 spikes a second, C at most 3, inputs untouched." | pinned inputs 12/10/8 Hz, pinned groups A, B, C; you add the referee | `A.mean_rate` ≥ 15, `C.mean_rate` ≤ 3, `has_inhibitory_proj` into A, B and C (from lab `06_wta`) | ★★ |
| P13 | **Underdog** | "Make C win while the inputs stay 12/10/8. Change only wiring." | as P12, inputs locked | `C.mean_rate` ≥ 15, `A.mean_rate` ≤ 3 (an expert can bias the referee or give C self-excitation) | ★★★★ |
| P14 | **Light switch** | "ON at 100 ms turns it on. It stays on. OFF at 600 ms turns it off." | pinned `on_cue`, `off_cue`, `memory` | `memory.mean_rate` ≥ 10 in [300, 600), ≤ 1 in [800, 1000) | ★★★ |
| P15 | **Count to two** | "The output fires after the second tap, never after the first." | pinned `tap` (spikes at 100 and 120 ms; then a single spike at 400) | `output.spike_count` ≥ 1 in [120, 140); = 0 in [100, 120) and [400, 450) | ★★ |
| P16 | **Pavlov's bell** | "Before training the bell does nothing. Pair it with food. After training, the bell alone makes the dog drool." | pinned `bell`, `food`, `drool`; `exp_cond_stdp` available | `drool.spike_count` = 0 in [0, 200) (bell alone, before) and ≥ 1 in [5000, 5200) (bell alone, after); weight probe increased (`ProjProbes`) | ★★★ |
| P17 | **Pattern detective** | "Of 20 inputs, 5 fire together. Make the neuron learn to listen to those 5." | pinned 20 inputs (`poisson_corr`), learner cell | `ratio(mean weight of correlated, mean weight of others)` ≥ 2 (`ProjProbes`) | ★★★★ |
| P18 | **Fast drummer only** | "The output answers a 50 Hz drum and ignores a 10 Hz drum." | pinned `drum` (10 Hz for 0–1 s, 50 Hz for 1–2 s) | `output.spike_count` = 0 in [0, 1000), ≥ 5 in [1000, 2000) | ★★★ |
| P19 | **Heartbeat with a brake** | "A pacemaker ticks at 5 Hz; when the `vagus` input turns on, it slows to 2 Hz or less, but never stops." | pinned `vagus` | rate ≈ 5 in window 1; in (0, 2] in window 2 | ★★★ |
| P20 | **Attention gate** | "Message A gets through only while the attention input B is on." | pinned `a`, `b` (on 500–1000 ms), `out` | `out.mean_rate` ≤ 1 in [0, 500); ≥ 10 in [500, 1000) (AND logic by convergence) | ★★★ |

Each puzzle ships with an **"Explain it" field**: two sentences on how the student's circuit works. The teacher reads it in the export. It is never auto-graded.

New checker work these need: build tasks in lessons, pinned groups, `has_path` / `has_inhibitory_proj` / role match, the `alternation` metric (P11 only), and using `stim_step` / timed inputs in challenges (they exist as components; on the full engine).

---

## 5. The open project

**Brief to the student:** "Design a small brain circuit that does one job you can describe in a sentence. Build it, test it, and explain it."

Starter prompts, each with a Gallery example as a possible starting point:
- a creature that turns toward light (two sensors, two motors, crossed wiring);
- a heartbeat that speeds up when "scared";
- a two-note melody generator (rhythm + chain);
- a "rock, paper, scissors" chooser (a three-way referee with noise);
- a circuit that remembers the last of two buttons pressed;
- a reflex that can be trained (Pavlov extension);
- an "only notice changes" detector (responds to a new input, then fades);
- free choice.

**The design sheet** (a notebook template inside the app, exportable):
1. *My circuit does:* one sentence.
2. *Parts:* the groups and connections (a screenshot of the canvas is attached automatically).
3. *How it works:* 3–5 sentences, using at least three course words (spike, threshold, synapse, inhibition, rhythm, learning...).
4. *Test:* "I predict that if I change **X**, then **Y** will happen, because **Z**." Then the result, with a screenshot of the Scope.
5. *What surprised me / what I would add next.*

**Rubric** (4 levels each; levels 3–4 are the target):

| Criterion | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| **Works** | Doesn't run or does nothing | Runs; the claimed behaviour is unclear | Clearly does the stated job | Does it robustly (still works when the input is ±25 % or the seed changes) |
| **Explains** | Restates what happens | Names the parts | Explains the mechanism with the right terms | Explains why each part is needed ("without the brake it runs away") |
| **Tests** | No test | Changes something; no prediction | Predicts, tests and compares | Tests two predictions, one of which failed, and explains why |
| **Design** | Copy of a Gallery example | Example with a tweak | Own combination of two learned circuits | A new idea, or an elegant minimal design |

Score: 16 points; 12 = meets expectations.

---

## 6. What a classroom teacher needs

### 6.1 Unit plan: six 45-minute periods

| Period | Warm-up (5 min) | Main (30 min, pairs: driver and navigator, swap at each lesson) | Close (10 min) |
|---|---|---|---|
| 1 Spark | Project lesson 1.1's hook; class predicts by show of fingers (1/2/3) | Lessons 1.1–1.5 | ★1 Metronome; exit ticket |
| 2 Connect | Review deck (personal) + one projected misconception from period 1 | 2.1–2.5 | ★2 Domino 4; exit ticket |
| 3 Circuits | Review deck; "What would happen if there were no inhibition in your brain?" | 3.1–3.4 (3.5 for fast pairs) | ★3 Calm the crowd; exit ticket |
| 4 Decide & remember | Review deck | 4.1–4.4 | ★4 Referee or Light switch; open project brief handed out |
| 5 Learn + plan | Review deck | 5.1–5.4 | Project design sheet, parts 1–2 (in pairs) |
| 6 Project | – | Build and test (30 min) | Gallery walk: each pair projects the canvas and explains it in 60 seconds; peers ask one "what if" |

A seventh period, if available, gives the project room and allows the rubric's "Tests" criterion at level 4.

### 6.2 What to project

- **Teacher mode** (a View toggle): huge fonts, the canvas plus one plot, no side panels. It shows the hook and the predict question with options as A/B/C for a class vote, then runs it live.
- Students' screens, for the gallery walk.
- The **Misconceptions** tab (it exists): "7 of you still think a stronger push makes a bigger spike." Re-run that lesson's key step on the projector.

### 6.3 How to check understanding

- **Exit ticket per period**: one predict-explain item from the lesson bank (each lesson already names a misconception with `correct_view`). Example: *"Neuron X gets twice the push. Draw its voltage line next to the old one."*
- **Review deck accuracy** and **open misconceptions** (in the existing class CSV columns `review_right_30d` and `open_misconceptions`).
- **Challenge log**: solved or not, attempts, hints used, and the student's two-sentence "Explain it". The class CSV gains `challenge_id, solved, attempts, hints, shown, explain_text`.
- **Never** grade on predictions right first time. Use them to *diagnose*.

### 6.4 Grading the open project

Use the rubric in §5. Collect the project file (network plus design sheet) through the existing export. Suggested weighting for a unit grade: build challenges 30 % (solved, with an explanation), exit tickets 20 %, project 50 %.

### 6.5 Teacher guide changes

The new guide opens with the six-period plan above. Setup moves to an appendix. Game features (stars, XP, class board) disappear from the guide along with the game layer. Section 8 (the book map) moves under "Textbook track".

---

## 7. The first three lessons, word for word

(rev 2) Lessons 1.1, 1.2 and 1.3 below follow the new order. The rev 1 Hodgkin-Huxley lesson is kept as optional 1.2b, and the rev 1 "leaky bucket" text is now lesson 1.4. Ghost outlines and arrows need extension E1 (§10).

The conventions below follow the template. `[Canvas]` and `[Check]` lines are for the implementer and are not shown to students. Everything else is exactly what the student reads. Numbers come from the existing `lif` defaults in `t00_01` (tau 20 ms, size 250 pF, rest −65 mV, firing line −50 mV, reset −70 mV, refractory 2 ms). For these, the firing level is a push of 187.5 pA, and the rate is about 21 Hz at 215 pA and about 39 Hz at 300 pA (checked by hand from the IF formula; the implementer pins them on the engine).

---

### Lesson 1.1: Make it fire

`[Canvas]` One `lif` neuron, drawn large in the centre, labelled **"Neuron"**. A big dial on the card: **Push** (0–400, step 5; small grey "pA"). It starts at 0. Below the canvas: the voltage line of this neuron is already showing, plus a one-row spike strip. Each spike flashes the neuron and makes a soft click (sound toggle in the corner). Run is continuous by default; no Run button is needed in this lesson.

**Step 1: Hook**
> This is a neuron: one cell from a brain. Right now it is quiet. Let's wake it up.
>
> **Turn the Push dial up slowly until something happens.**

`[Check]` `spike_count(neuron) ≥ 1`. When it passes, the card adds:
> **That flash was a spike**: a tiny electric pulse, about a thousandth of a second long. Spikes are how neurons talk. Everything you think, see and feel is carried by them.

**Step 2: Predict**
> Look at the line under the canvas. It shows the neuron's **voltage**, its electrical level. Keep the push steady.
>
> Between two spikes, what does the line do?
>
> ◯ Stays flat, then jumps up at the spike
> ◯ Climbs slowly, then drops fast at the spike
> ◯ Wiggles up and down at random

`[option_why]` 1: "Flat would mean nothing builds up. But the push adds charge all the time." 2: (correct). 3: "Nothing random is happening here: one steady push, one neuron."

**Step 3: See**
> Look at the line. It climbs, hits the dashed line, and drops back down. Then again.

`[Canvas]` The dashed firing line (threshold) is drawn on the plot and labelled "firing line". One climb is highlighted for 2 seconds.

**Step 4: Explain**
> The push fills the neuron with charge, so its voltage climbs. When it reaches the **firing line**, the neuron fires a spike and its voltage drops back to the start. Fill, fire, reset.
>
> It's like a bucket under a tap that tips over when it's full, then fills again.
>
> ▸ *Under the hood* (closed): *In words:* each millisecond, the push raises the voltage a little. If it reaches −50 mV, record a spike and set the voltage back to −70 mV. *As code:* `v += push_effect; if v >= -50: spike(); v = -70`. *Go deeper:* Textbook lesson 2.5, "The integrate-and-fire neuron".

**Step 5: Make it yours**
> Make your neuron fire **20 to 30 times a second**. The counter under the dial shows spikes per second.

`[Check]` `mean_rate(neuron)` in [20, 30] Hz over the last 1000 ms (213–253 pA). Hints: (1) "More push means faster firing. Go up or down in small steps." (2) "Somewhere between 200 and 260." (3) "Try 230."

`[Done]`
> **You can now:** make a neuron fire, and read its voltage line: fill, fire, reset.

(Card words: about 210.)

---

### Lesson 1.2: Louder means faster (rev 2)

`[Canvas]` Neuron A (push 250) on the bench. A dashed ghost outline next to it reads "Drop a Neuron here". The shelf shows only **Neuron**. The voltage plot shows A's line, with a dashed firing line.

**Step 1: Hook**
> Neuron A gets a steady push and ticks along. Let's give it a neighbour.
>
> **Drag a Neuron from Parts onto the dashed outline.**

`[Check]` UI task: the ghost pop `neuron_b` exists (extension E1). The card adds:
> Meet neuron B. It's the same kind of neuron. Its push is set to **350**; A has 250.

**Step 2: Predict**
> B gets a bigger push than A. What will B do?
>
> ◯ Fire bigger spikes, at the same pace
> ◯ Fire faster: more spikes per second
> ◯ Fire bigger **and** faster

`[option_why]` 1: "That's how a loudspeaker works: more power, bigger wave. Watch the top of B's line." 2: (correct). 3: "Faster, yes. But look how high each climb goes."

**Step 3: Do**
> Press **Run**.

`[Check]` A about 29 spikes/s, B about 48 spikes/s; both lines top out at the firing line (§9, 1.2). Shown as: "Neuron A: 29 spikes per second. Neuron B: 48 spikes per second."

**Step 4: See**
> Both lines climb to the **same** firing line. B just gets there sooner, every time.

**Step 5: Explain**
> A spike is **all or none**: the neuron either fires a full spike or nothing. So a neuron can't say "a lot" with a bigger spike. It says "a lot" by firing **more often**, like tapping faster, not harder.
>
> ▸ *Under the hood:* this simple model only records *when* each spike happens. Want to see a real spike's shape? Try the optional lesson "A real spike up close" (full engine). *Go deeper:* Textbook lessons 1.1 and 2.7.

**Step 6: Make it yours**
> Change B's push so that B fires **exactly twice as fast as A**. The card shows both rates.

`[Check]` `ratio(mean_rate B, mean_rate A)` in [1.9, 2.1]. Hints: (1) "A fires about 29 times a second. What should B do?" (2) "B needs about 58. Its push is somewhere around 400." (3) "Try 410."

`[Done]`
> **You can now:** add a neuron, and explain why a stronger push means more spikes, not bigger ones.

(Card words: about 215.)

---

### Lesson 1.2b (optional, full engine): A real spike up close

*(This is the rev 1 HH lesson text, kept unchanged for the optional side lesson.)*

`[Canvas]` The two HH patches of `t01_01`, relabelled **"Neuron A"** and **"Neuron B"** (one cell each). Push: A = 700, B = 1000. The voltage plot shows both lines, with **the x-axis zoomed to the 100 ms run** (fixes audit §2, row 14). After the run, a horizontal marker is drawn at each neuron's highest peak, and the two markers are labelled with their heights.

**Step 1: Hook**
> These two neurons use a more realistic model: it draws the whole spike, not just a reset. Neuron B gets a stronger push than neuron A.

**Step 2: Predict**
> Neuron B is pushed harder. What will its spikes look like?
>
> ◯ Taller spikes
> ◯ The same height, but more of them
> ◯ Taller **and** more of them

`[option_why]` 1: "That's how a loudspeaker works: more power, bigger wave. Neurons don't work that way." 2: (correct). 3: "More of them, yes. But look at the heights."

**Step 3: Do**
> Press **Run**.

`[Check]` existing `t01_01` pins: peaks within 1 mV of each other; spike counts A = 6, B = 7 in 100 ms. The card shows them as plain sentences: "Neuron A: 6 spikes, tallest +40 mV. Neuron B: 7 spikes, tallest +40 mV."

**Step 4: See**
> Look at the two markers: the spikes are the same height. Count the spikes: B fires more often.

**Step 5: Explain**
> A neuron's spike is **all or none**: either a full-size spike or nothing. So a neuron can't say "a lot" with a bigger spike. It says "a lot" by firing **more often**, like tapping faster, not harder.
>
> ▸ *Under the hood:* why the very first spike is a bit taller (the existing `t01_01` note, shortened). *Go deeper:* Textbook lessons 1.1 and 4.3.

**Step 6: Make it yours**
> Turn up neuron B's push until it fires **at least 3 more spikes** than neuron A in the same 100 ms. Do its spikes get taller?

`[Check]` `difference(spike_count(B), spike_count(A)) ≥ 3` and `|trace_max(B) − trace_max(A)| < 5 mV`. B's push control range is 0–5000. *Implementer: verify the reachable spike count on the engine; if needed, lower the goal to +2.* After it passes:
> Still the same height. Louder means faster, not bigger.

`[Done]`
> **You can now:** explain why a stronger input makes a neuron fire more often, not harder.

(Card words: about 200.)

---

### Lesson 1.3: Random rain (rev 2)

`[Canvas]` A group of 20 neurons labelled **"Twenty neurons"**, all with push 300. On the left, a ghost outline "Drop Random spikes here" and a dashed ghost arrow from it to the group. The shelf shows **Neuron** and **Random spikes**. The raster has one row per neuron.

**Step 1: Hook**
> Here are twenty identical neurons with the same steady push. Press **Run** and look at the spike rows.

`[Check]` All 20 fire at exactly the same moments (§9, 1.3, step `lockstep`). The card adds:
> They fire in perfect step, like a marching band. Same neuron, same push, same timing.

**Step 2: Predict**
> Real neurons don't get a steady push. They get a rain of spikes from thousands of other neurons, arriving at random moments. If we swap the push for random rain, will the twenty still fire together?
>
> ◯ Yes, still perfectly together
> ◯ No, each one fires at its own times
> ◯ None of them will fire at all

`[option_why]` 1: "They would if each one got the exact same rain. Each one gets its own drops." 2: (correct). 3: "Many small drops add up. Watch."

**Step 3: Do (build)**
> The push is now off. **Drag Random spikes onto the outline, then drag from its yellow dot to the group's green dot.** Then press **Run**.

`[Check]` The ghost pop `rain` and ghost link `rain_to_cells` exist (E1); the cells fire 9–16 spikes per second, irregularly (§9, 1.3).

**Step 4: See**
> Look at the rows: the spikes are scattered. No two neurons fire at the same times, and the gaps between spikes are uneven.

**Step 5: Explain**
> Each neuron gets its own random drops. Sometimes many arrive close together and push it over the firing line; sometimes few arrive. So real neurons fire **irregularly**, even though each one follows the same simple rule.
>
> ▸ *Under the hood:* each of the 200 rain sources fires about 10 times a second at random; each neuron listens to 100 of them. *Go deeper:* Textbook lesson 2.12, "Random spike trains".

**Step 6: Make it yours**
> Make the rain heavier so the neurons fire **20 to 30 times a second**.

`[Check]` `mean_rate(cells)` in [20, 30] (control: the rain's rate; see §9 for the calibration note). Hints: (1) "Heavier rain means more drops per second." (2) "Try about one and a half times the rain."

`[Done]`
> **You can now:** add an input, draw a link, and explain why real neurons fire irregularly.

(Card words: about 245.)

---

### Lesson 1.4: The leaky bucket (rev 1 text, unchanged; spec in §9)

`[Canvas]` Two `lif` neurons: **"Neuron A"** (push 150) and **"Neuron B"** (push 0, size 250). The voltage plot shows both, the dashed firing line, and a dotted "rest" line at −65.

**Step 1: Hook**
> Neuron A gets a small, steady push. Will it ever fire if we wait long enough?

**Step 2: Predict**
> Neuron A's push is small but never stops. What happens?
>
> ◯ It fires, just late: the charge keeps adding up
> ◯ Its voltage climbs, then levels off below the firing line, and it never fires
> ◯ It doesn't move at all

`[option_why]` 1: "That would be true for a bucket with no hole. Watch what the leak does." 2: (correct). 3: "Any push moves the voltage a little. Watch the line."

**Step 3: Do**
> Press **Run** and watch neuron A's line for a whole second.

`[Check]` `spike_count(A) = 0`; `trace_last(A.v)` in [−53.2, −52.8] mV.

**Step 4: See**
> Look at the line: it rises fast at first, then slower and slower, and stops just under the firing line.

**Step 5: Explain**
> A neuron's skin is **leaky**: charge keeps trickling out. The higher the voltage, the faster it leaks. Neuron A stops where the leak takes out exactly what the push puts in. That is like a bucket with a hole: a small tap never fills it.
>
> To fire, the push must be strong enough to beat the leak at the firing line.
>
> ▸ *Under the hood:* *In words:* the voltage settles at rest + push × 0.08 mV. Here: −65 + 150 × 0.08 = −53 mV, three short of the firing line at −50. *Go deeper:* Textbook lessons 2.1 (Ohm's law) and 2.5.

**Step 6: Predict, then do**
> What is the smallest push that makes neuron A fire? Type a guess, then try it.
>
> My guess: [____]

`[Check]` none on the guess (the guess is stored). The student changes A's push; the step passes when `spike_count(A) ≥ 1` with push ≤ 200. Then the card shows:
> The answer is 187.5: at that push the leak and the push balance exactly at the firing line. Just above it, the neuron fires, but its first spike comes late, because the last millivolt is the slowest. Your guess was [N].

**Step 7: Make it yours**
> Now make neuron B **hard to wake**: change its **size** so that a push of 300 is *not* enough to make it fire.
>
> (A bigger neuron has more skin, so more leak.)

`[Canvas]` B's push is locked at 300. A **Size** control (100–1000, grey "pF") is shown.
`[Check]` `spike_count(B) = 0` with push 300 (size > 400). Hints: (1) "Bigger size means more leak." (2) "At size 250, B fires. Try much bigger." (3) "Try 500." After it passes:
> Big neurons need a bigger push to fire. That's one reason different neurons in your brain respond to different amounts of input.

`[Done]`
> **You can now:** explain why a weak input never makes a neuron fire, and find the push that just does.

(Card words: about 245.)

---

## 8. Decisions I'd ask the coordinator to record

1. The main path is the five stages above plus an open project. The book course becomes the Textbook track.
2. Predictions never cost anything; stars, XP, ranks, streaks and count badges are retired; detector achievements are kept.
3. Lessons may contain build tasks, and Sandbox tools work inside lessons (with pinned groups locked).
4. The checker gains pinned groups, structure checks (`has_path`, `has_inhibitory_proj`, role match) and one new metric (`alternation`).
5. The card is the lesson. The Reference becomes "Go deeper", closed by default. Hard text limit: 250 card words per lesson, no equations on the card.
6. Controls use plain names ("Push", "Size", "Strength") with SI units as secondary text. Group ids on the canvas are plain words.
7. (rev 2) Stages 1–2 run entirely on the built-in engine (`lif`, `poisson`, `exp_cond`). The shelf for those stages offers only built-in parts; Push is a knob on the Neuron, not a separate part.
8. (rev 2) Checker and app extensions E1–E8 (§10). E1 (ghost slots) and E5 (no prediction scoring) are needed for Stage 1. E2 (free-build step) is needed for the build challenges.

---

## 9. Buildable specs: Stage 1 and Stage 2 (rev 2)

### 9.0 Conventions

- **Format**: `crates/bionet-lesson/src/format.rs` (Lesson, Step, StepBody, Condition, MetricQuery, Test) and `ext.rs` (XCondition `ratio` / `difference`, XQuery, ProjParamControl, ProtocolEvent). All lessons here have `"engine"` omitted (= `any`, built-in engine).
- **Components used**: only `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`. These are exactly what `bionet-ref` runs, together with `exp_cond_stdp` (`crates/bionet-ref/src/builtin.rs::all`).
- **Shorthand**:
  - `LIF(i_e=X)` means `{"component":"bionet.lif","params":[["tau_m",20.0],["c_m",250.0],["v_rest",-65.0],["v_reset",-70.0],["v_th",-50.0],["t_ref",2.0],["i_e",X]]}`. Overrides are written `LIF(i_e=X, c_m=25)`.
  - `EXC(w)` means a projection `{"synapse":"bionet.exp_cond","weight":w,"delay_ms":1.0,"params":[["tau_syn",5.0],["e_rev",0.0]]}`; `INH(w)` is the same with `e_rev` −80.
  - `W(a,b)` means `{"t_start_ms":a,"t_end_ms":b}`.
  - `rate(p,W)` means a condition with `"metric":"mean_rate"`; likewise `count(p,W)` (`spike_count`), `first(p,W)` (`first_spike_time`), `vmax(p,W)` (`v_max`), `cv(p,W)` (`isi_cv`).
- **Where each value comes from**:
  - **[P]** pinned today on the built-in engine, in an existing lesson `meta.json` or example `expected`.
  - **[C]** closed-form LIF value. The engine's LIF update is exact; crossings are reported at step end (dt = 0.1 ms), and the bands allow for that.
  - **[K]** to calibrate: a hand estimate. The implementer runs the playthrough on `bionet-ref` and writes the pin (the usual `meta.json` "pins" flow).
- **E1–E8** are the extensions listed in §10. A step marked "needs E1" has a *today fallback* that runs with no extension.
- `dt_ms` is 0.1 and `seed` is 1 unless stated.

### 9.1 Lesson 1.1 "Make it fire": full `lesson.json`

Fully expressible today. Only the "live dial" feel (continuous run while dragging) is a UI matter.

```json
{
  "schema": 1,
  "id": "bionet.path.s1_01_make_it_fire",
  "title": "Make it fire",
  "version": "0.1.0",
  "summary": "Wake up one neuron with a steady push, watch its voltage fill, fire and reset, then set how fast it fires.",
  "misconception": {
    "statement": "A neuron is either on or off, like a light switch.",
    "why_plausible": "We talk about neurons 'firing' as if it were one state, and diagrams show them lit or dark.",
    "correct_view": "A neuron fires brief, separate spikes. A steady push makes it fill up, fire, reset and fill again, so 'more on' means more spikes per second.",
    "how_attacked": "In predict_line the learner predicts the voltage shape; see_line shows the sawtooth; make_it_yours sets the spike rate."
  },
  "learning_goals": [
    "Make a neuron fire by pushing it.",
    "Read a voltage line: fill, fire, reset.",
    "Set how often a neuron fires."
  ],
  "components": ["bionet.lif"],
  "references": ["Gerstner W, Kistler WM, Naud R, Paninski L (2014) Neuronal Dynamics, ch. 1. Cambridge University Press."],
  "network": {
    "dt_ms": 0.1, "seed": 1,
    "pops": [{"id": "neuron", "size": 1, "component": "bionet.lif",
              "params": [["tau_m", 20.0], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", -50.0], ["t_ref", 2.0], ["i_e", 0.0]]}],
    "projs": []
  },
  "record": {"duration_ms": 1200.0, "probes": [{"pop": "neuron", "state": "v", "neurons": [0]}]},
  "layout": {"neuron": [0.0, 0.0]},
  "instruments": [
    {"kind": "trace", "title": "Voltage", "traces": [{"pop": "neuron", "state": "v", "neurons": [0]}]},
    {"kind": "raster", "title": "Spikes", "pops": ["neuron"]}
  ],
  "steps": [
    {
      "id": "wake",
      "title": "Wake it up",
      "controls": {"visible": [{"pop": "neuron", "name": "i_e"}],
                   "changeable": [{"pop": "neuron", "name": "i_e", "min": 0.0, "max": 400.0, "step": 5.0}]},
      "body": {"type": "challenge",
        "goal": "This is a neuron: one cell from a brain. Right now it is quiet. Turn the Push dial up slowly until something happens.",
        "conditions": [{"query": {"metric": "spike_count", "pop": "neuron", "window": {"t_start_ms": 0.0, "t_end_ms": 1200.0}}, "test": {"op": "ge", "value": 1.0}}],
        "hints": ["Push harder: drag the dial to the right.", "Somewhere above 190 it starts to fire."],
        "explanation": "That flash was a spike: a tiny electric pulse, about a thousandth of a second long. Spikes are how neurons talk."},
      "solution": [{"pop": "neuron", "name": "i_e", "value": 300.0}]
    },
    {
      "id": "predict_line",
      "title": "Predict",
      "setup": [{"pop": "neuron", "name": "i_e", "value": 300.0}],
      "body": {"type": "prediction",
        "prompt": "The line under the canvas shows the neuron's voltage, its electrical level. With a steady push, what does the line do between two spikes?",
        "answer": {"kind": "choice", "options": ["Stays flat, then jumps up at the spike", "Climbs slowly, then drops fast at the spike", "Wiggles up and down at random"], "correct": 1},
        "observe": [{"metric": "mean_rate", "pop": "neuron", "window": {"t_start_ms": 200.0, "t_end_ms": 1200.0}}],
        "explanation": "It climbs, reaches the firing line, drops back and climbs again.",
        "option_why": ["Flat would mean nothing builds up. But the push adds charge all the time.", "", "Nothing random is happening here: one steady push, one neuron."]}
    },
    {
      "id": "see_line",
      "title": "See it",
      "setup": [{"pop": "neuron", "name": "i_e", "value": 300.0}],
      "body": {"type": "checkpoint",
        "conditions": [
          {"query": {"metric": "v_max", "pop": "neuron", "window": {"t_start_ms": 0.0, "t_end_ms": 1200.0}}, "test": {"op": "between", "lo": -51.0, "hi": -49.5}},
          {"query": {"metric": "mean_rate", "pop": "neuron", "window": {"t_start_ms": 200.0, "t_end_ms": 1200.0}}, "test": {"op": "approx", "value": 39.0, "tol": 1.5}}
        ],
        "on_fail": "Press Restart step and run again.",
        "explanation": "The push fills the neuron with charge, so its voltage climbs. At the firing line it fires a spike and drops back to the start. Fill, fire, reset: about 39 times a second."}
    },
    {
      "id": "make_it_yours",
      "title": "Make it yours",
      "controls": {"visible": [{"pop": "neuron", "name": "i_e"}],
                   "changeable": [{"pop": "neuron", "name": "i_e", "min": 0.0, "max": 400.0, "step": 5.0}]},
      "body": {"type": "challenge",
        "goal": "Make your neuron fire 20 to 30 times a second.",
        "conditions": [{"query": {"metric": "mean_rate", "pop": "neuron", "window": {"t_start_ms": 200.0, "t_end_ms": 1200.0}}, "test": {"op": "between", "lo": 20.0, "hi": 30.0}}],
        "hints": ["More push means faster firing. Change it in small steps.", "Somewhere between 200 and 260.", "Try 230."],
        "explanation": "Between about 215 and 250 the neuron fires 20 to 30 times a second. A bigger push fills it faster, so it fires sooner after each reset."},
      "solution": [{"pop": "neuron", "name": "i_e", "value": 230.0}]
    }
  ]
}
```

Values: 39 Hz at 300 is [P] (`t00_01`: "on its own about 39") and [C] 39.2. The 20–30 Hz band corresponds to a push of 215–250 [C] (215 gives 20.2 Hz, 250 gives 29.2 Hz). `v_max` ≈ −50.0 is [P] (`t00_01` pin −50.019).

Template steps not in the JSON: the "Explain" text and "Under the hood" box go in the `see_line` explanation and in the E6 `under_the_hood` field. Until E6 exists, they go in a `narrative` step after `see_line`.

### 9.2 Lesson 1.2 "Louder means faster"

- **Network**: `neuron_a` = `LIF(i_e=250)`, size 1; `neuron_b` = `LIF(i_e=350)`, size 1. No projections. Record 1200 ms, probing `v` of both.
- **Today fallback** (no E1): `neuron_b` is on the canvas from the start, and step `add_b` becomes a narrative ("Here is a second neuron, B").

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `add_b` | narrative + **E1 build** `{"pop":"neuron_b"}` | – | UI: `neuron_b` placed |
| `predict_b` | prediction (3 options, §7 text) | setup b `i_e` 350 | observe `rate(a,W(200,1200))`, `rate(b,W(200,1200))` |
| `run_both` | checkpoint | setup b 350 | `rate(a,W(200,1200))` approx 29.2 ± 1.5 [C]; `rate(b,…)` approx 48.3 ± 2 [C]; `vmax(a,W(0,1200))` and `vmax(b,…)` between −51 and −49.5 [P-like] |
| `explain` | narrative | – | – |
| `twice` | challenge | b `i_e` changeable 250–600 step 5 | body: `count(b,W(200,1200)) ≥ 1`; `extra_conditions`: `{"kind":"ratio","num":{"metric":"mean_rate","pop":"neuron_b","window":W(200,1200)},"den":{"metric":"mean_rate","pop":"neuron_a","window":W(200,1200)},"test":{"op":"between","lo":1.9,"hi":2.1}}`; solution b = 410 (58.5 Hz, ratio 2.00 [C]); the passing band is about 395–425 |

### 9.3 Lesson 1.3 "Random rain"

- **Network** (from example `poisson_drive`, which is engine-verified):
  - `cells` = `LIF(i_e=300)`, size 20.
  - `rain` = poisson, size 200, `rate` 0.01 (per ms).
  - `rain_to_cells`: `EXC(0.7)`, conn `{"FixedInDegree":100}`.
  - `seed` 7. Record 2000 ms, probing `cells.v` neurons [0, 1].
- **Today fallback** (no E1): `rain` and `rain_to_cells` exist from the start. In step `lockstep`, the setup gives `rain.rate` = 0 instead of hiding them; in `build_rain` the setup gives `rain.rate` = 0.01 and `cells.i_e` = 0.

| Step | Body | Setup | Conditions |
|---|---|---|---|
| `lockstep` | checkpoint | `cells.i_e` 300; rain absent (E1) or `rain.rate` 0 | `count(cells,W(0,1000))` between 760 and 800 (20 × 39 [C]); `cv(cells,W(0,1000))` ≤ 0.05 |
| `predict_rain` | prediction | – | observe `cv(cells,W(0,2000))`, `rate(cells,W(0,2000))` |
| `build_rain` | checkpoint + **E1 build** `[{"pop":"rain"},{"proj":"rain_to_cells"}]` | `cells.i_e` 0, `rain.rate` 0.01 | `rate(cells,W(0,2000))` between 9 and 16 ([P] example: 501 spikes / 20 cells / 2 s = 12.5 Hz; re-pin because the pop order in the lesson changes the RNG streams); `cv(cells,W(0,2000))` ≥ 0.5 [K] |
| `explain` | narrative | – | – |
| `heavier` | challenge | `rain.rate` changeable 0.005–0.030 step 0.001 (display ×1000 as "spikes per second", E6) | `rate(cells,W(0,2000))` between 20 and 30 [K]; solution: the implementer finds it with a one-off `sweep` over `rain.rate` (`ext.rs` Sweep) and sets the solution and hint |

### 9.4 Lesson 1.4 "The leaky bucket"

- **Network**: `t02_05`'s, renamed: `neuron_a` = `LIF(i_e=150)`, `neuron_b` = `LIF(i_e=300)`. Record 1000 ms, probing `v` of both.

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `predict_small` | prediction | a 150 | observe `vmax(a,W(500,1000))` |
| `saturate` | checkpoint | a 150 | `count(a,W(0,1000))` ≤ 0; `vmax(a,W(500,1000))` approx −53 ± 0.05 [P `t02_05`] |
| `explain` | narrative | – | – |
| `guess_min` | prediction, numeric answer 187.5 ± 10 "push" (never scored, E5) | – | – |
| `just_fires` | challenge | a `i_e` changeable 150–250 step 2.5 | `count(a,W(0,1000))` ≥ 1 **and** `first(a,W(0,1000))` ≥ 50. That passes only just above the firing level: 190 → 86.6 ms, 200 → 55.5 ms [P], 205 → 49.2 ms fails [C]. Solution 195. |
| `hard_to_wake` | challenge | b `i_e` visible but not changeable; b `c_m` changeable 100–1000 step 50 (label "Size", E6) | `count(b,W(0,1000))` ≤ 0. This needs `c_m` > 400 [C: fires iff 300 × 20 / c_m > 15]; solution 500 |

### 9.5 Lesson 1.5 "The speed limit"

- **Network**: `t01_03`'s network as it is: `cell_a` = `LIF(i_e=5000, c_m=25)`. Here `c_m` = 25 makes the push enormous (`single` and `crowd` are dropped). Record 1000 ms.

| Step | Body | Controls | Conditions |
|---|---|---|---|
| `predict_limit` | prediction: "With an enormous push, how fast can it fire? ◯ As fast as you like ◯ About 450 times a second, never more ◯ About 45" | – | observe `rate(cell_a,W(200,1000))` |
| `ceiling` | checkpoint | – | `rate(cell_a,W(200,1000))` approx 455 ± 3 and < 500 [P `t01_03`] |
| `explain` | narrative ("After every spike the neuron needs a rest of 2 ms…") | – | – |
| `move_ceiling` | challenge (reused) | `t_ref` changeable 0.5–10 step 0.5 (label "Rest after a spike") | `rate(cell_a,W(200,1000))` between 180 and 200 [P, solution 5 → 192.5] |

### 9.6 Build challenge ★1 "Metronome"

- **Today fallback** (E1 only): a ghost `metronome` = `LIF(i_e=0)`; the student places it and sets its push.
  - P1: `rate(metronome,W(200,1200))` between 45 and 55 (push 355–395 [C]).
  - P2: `count(metronome,W(0,200))` approx 5 ± 0 (push about 228–245 [C]).
- **Full version** (E3): blank canvas; "any `bionet.lif` pop" satisfies the same conditions.

### 9.7 Lesson 2.1 "A message across the gap"

- **Network**: `sender` = `LIF(i_e=250)`, size 1 (fires once at 27.8 ms in a 60 ms run [P `t03_01`, hub]); `listener` = `LIF(i_e=0)`, size 1; `sender_to_listener` = `EXC(1.0)`, conn `"AllToAll"`. Record 60 ms, probing `listener.v`.
- **Today fallback**: the link exists from the start with weight 0, and step `connect` is a manipulation that sets the weight to 1 (`proj_changeable` weight 0–1 step 1, `expect_proj` 1 ± 0).

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `alone` | checkpoint (the sender fires, the listener stays flat) | no link (E1) or weight 0 | `first(sender,W(0,60))` approx 27.8 ± 0.05 [P]; `vmax(listener,W(0,60))` approx −65 ± 0.001 |
| `predict_connect` | prediction: "When you link them, what will the listener do? ◯ Fire a spike too ◯ Rise a tiny bit ◯ Nothing" | – | observe `vmax(listener,W(28.75,60))` |
| `connect` | checkpoint + **E1 build** `{"proj":"sender_to_listener"}` | weight 1 (the ghost's spec) | `vmax(listener,W(0,28.75))` approx −65 ± 0.001; `vmax(listener,W(28.75,60))` approx −64.179 ± 0.02 [P `t03_01` fan1, same configuration]; `count(listener,W(0,60))` ≤ 0 |
| `explain` | narrative ("0.8 of a millivolt; it needs 15") | – | – |
| `giant` | challenge "Make the link so strong that one spike fires the listener" | `proj_changeable` weight 1–40 step 1 (label "Strength", E6) | `count(listener,W(0,60))` ≥ 1 [K: threshold expected near 20–25 nS; set the solution from the playthrough]. Explanation: rare "giant" synapses like this exist in the brainstem (calyx of Held, from `t03_01` `privileged`). |

### 9.8 Lesson 2.2 "Strength in numbers"

- **Network**: `t03_01`'s `crowd_a`, `crowd_b` (each `LIF(i_e=0)`, size 15), `listener` (`LIF(i_e=0)`), `a_to_listener` = `EXC(1.0)` AllToAll, `b_to_listener` = `EXC(1.0)` AllToAll. The hub and fans are dropped. Record 60 ms.

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `predict_crowd` | prediction (reuse `t03_01` text, simplified) | – | – |
| `one_crowd` | manipulation (reused) | `crowd_a.i_e` changeable 0–300 step 50, expect 250 | `count(crowd_a,W(0,60))` = 15; `count(listener,W(0,60))` ≤ 0; `vmax(listener,W(28.75,60))` approx −53.93 ± 0.05 [P] |
| `link_b` | checkpoint + **E1 build** `{"proj":"b_to_listener"}` | setup a 250, b 250 | `count(listener,W(0,60))` approx 1 ± 0; `first(listener,W(0,60))` approx 32.0 ± 0.3 [P `two_crowds`] |
| `explain` | narrative | – | – |
| `stronger_links` | challenge "With only crowd A, make the listener fire by making each link stronger" | setup b 0; `proj_changeable` `a_to_listener` weight 1.0–2.0 step 0.1 | `count(listener,W(0,60))` ≥ 1 [K: expected about 1.4–1.5 nS] |

### 9.9 Lesson 2.3 "Push or brake"

- **Network**: `t01_02`'s `sender` (`LIF(i_e=250)`, size 10), `listener_e`, `listener_i` (`LIF(i_e=0)`), with `sender_to_e` = `EXC(1.0)` and `sender_to_i` = `INH(2.0)` (both AllToAll). Added for the remix: `busy` = `LIF(i_e=300)`, size 1; `brakes` = `LIF(i_e=250)`, size 10 (volleys at 27.8, about 62.0, about 96.2… ms [C]); `brakes_to_busy` = `INH(0)` AllToAll. Record 200 ms.
- The Excite/Calm choice is the link's `e_rev`, shown as a two-position switch (E7). Today: `proj_changeable` `e_rev` min −80, max 0, **step 80**, so it can only be 0 or −80.

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `predict_sign` | prediction (reuse `t01_02`, simplified to "up / down") | – | – |
| `choose_types` | challenge "Make listener E go up and listener I go down" | `proj_changeable`: `sender_to_e.e_rev` and `sender_to_i.e_rev`, −80…0 step 80; both start at 0 | `vmax(listener_e,W(28.75,60))` approx −57.339 ± 0.05 [P]; `extra_conditions`: `trace_min` of `listener_i.v` in W(28.75,60) approx −68.284 ± 0.05 [P] |
| `explain` | narrative (Dale's law in two sentences) | – | – |
| `brake_busy` | challenge "Busy fires about 8 times in 200 ms. Use the brake link to cut that to 4 or fewer." | `proj_changeable` `brakes_to_busy` weight 0–10 step 0.5 | `count(busy,W(0,200))` ≤ 4 (baseline 8 [C]) [K: the weight threshold] |

### 9.10 Lesson 2.4 "Timing is everything"

- **Network** (from example `coincidence_detector`, which is engine-verified):
  - `sender_a`, `sender_b` = `LIF(i_e=250)`, size 1.
  - `detector` = `LIF(i_e=0, tau_m=5, c_m=62.5)`, size 1.
  - `a_to_det`, `b_to_det`: `exp_cond` weight 14, delay 1, `tau_syn` 1, `e_rev` 0, conn `"OneToOne"`.
  - Record 60 ms (each sender fires exactly once in 60 ms while its push is ≤ 250 [C]).
- The student controls *when* B fires through B's push: a smaller push means a later spike. That links back to lesson 1.4's "the last millivolt is slow".

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `one_press` | checkpoint | `sender_b.i_e` 0 | `count(detector,W(0,60))` ≤ 0 [P: example `det_one_input` = 0] |
| `predict_two` | prediction "Both press at the same moment. Ring?" | – | – |
| `two_presses` | checkpoint | b 250 | `count(detector,W(0,60))` approx 1 ± 0 [P: `det_together` fires on every pair] |
| `predict_late` | prediction "B presses 4 ms late. Ring?" | b 235 (first spike ≈ 32.0 ms, +4.2 ms [C]) | observe `count(detector,W(0,60))` |
| `late` | checkpoint | b 235 | `count(detector,W(0,60))` ≤ 0 [K; the example shows 5 ms apart does not ring and 1 ms does] |
| `latest` | challenge "Find a push for B that makes it fire at least 1 ms after A, yet the detector still rings" | b `i_e` changeable 225–250 step 1 (label "B's push (smaller = later)") | `count(detector,W(0,60))` ≥ 1; `extra_conditions`: `{"kind":"difference","a":{"metric":"first_spike_time","pop":"sender_b","window":W(0,60)},"b":{"metric":"first_spike_time","pop":"sender_a","window":W(0,60)},"test":{"op":"ge","value":1.0}}` [K: expected b ≈ 244–246] |

### 9.11 Lesson 2.5 "Dominoes"

- **Network**: example `synfire_chain` translated to NetworkSpec, 1000 ms, `seed` 3:
  - `background` (poisson 100, 0.01).
  - `pacemaker` = `LIF(i_e=190)`, size 20.
  - `group_1`…`group_5` = `LIF(i_e=0)`, size 20.
  - `pacemaker→group_1` and `group_k→group_k+1`: `EXC(1.0)` AllToAll, delay 2.
  - `background→group_k`: `EXC(1.0)` FixedInDegree 20.
- **Today fallback**: `group_3_to_group_4` exists with weight 0, and `connect` is a manipulation that sets the weight to 1.

| Step | Body | Controls / setup | Conditions |
|---|---|---|---|
| `broken` | checkpoint (the link from 3 to 4 is missing) | – | `count(group_3,W(0,1000))` between 190 and 210; `count(group_4,W(0,1000))` ≤ 5 [K] |
| `predict_fix` | prediction "If you add the link from 3 to 4, how far does the wave go?" | – | – |
| `connect` | checkpoint + **E1 build** `{"proj":"group_3_to_group_4"}` | – | `count(group_4,…)` and `count(group_5,…)` between 190 and 210 [P: example, each group exactly 200, re-pin] |
| `explain` | narrative | – | – |
| `stop_at_4` | challenge "Make the wave stop at group 4: group 4 still fires, group 5 stays silent. Change only the last link." | `proj_changeable` `group_4_to_group_5` weight 0–1 step 0.05 | `count(group_4,W(0,1000))` between 190 and 210; `count(group_5,W(0,1000))` ≤ 5 [K: expected weight ≤ 0.6; the example's `try_this` asks about 0.5] |

### 9.12 Build challenge ★2 (needs E2)

- **Domino 4**: pinned `start` (`LIF(i_e=190)`, size 20) and pinned `end` (`LIF(i_e=0)`, size 20). The student builds at least 2 groups in between.
  - Conditions: `count(end,W(0,1000))` ≥ 150.
  - `extra_conditions` `difference(first(end), first(start))` ≥ 6 ms (at least 2 hops of about 3 ms).
  - With E4: `path_exists(start→end)` with length ≥ 3.
- **Doorbell** (built-in engine buttons): pinned `button_a`, `button_b` = `LIF(i_e=0, c_m=25)`, size 1, with `protocol`:
  - a: `i_e` 5000 at 50 ms, 0 at 51 ms;
  - b: the same at 50/51;
  - a: again at 150/151;
  - b: at 160/161.

  Each pulse gives exactly one spike [C]. Pinned `bell` = `LIF(i_e=0)`. Conditions: `count(bell,W(50,70))` ≥ 1; `count(bell,W(150,200))` ≤ 0.
- **Louder goes first**: pinned `drum_loud` (poisson 20 at 0.04), `drum_soft` (poisson 20 at 0.01), `ear_a`, `ear_b` = `LIF(i_e=0)`. The condition is the `difference` of `first_spike_time`.

---

## 10. What the checker cannot express today, and the smallest extension for each (rev 2)

| # | Need | Used by | Smallest extension | Where |
|---|---|---|---|---|
| **E1** | **Ghost slots**: the student creates a pop or link that the lesson already specifies | 1.2, 1.3, 2.1, 2.2, 2.5, ★1 fallback | New optional `Step` field `"build": [{"pop": id} \| {"proj": id}]`. Those ids are excluded from the run until the student creates them (the canvas shows a dashed outline or arrow; the student drops the matching shelf part or drags the link). Once created, the element takes the lesson's spec (params, weight). Metrics on a missing pop are undefined, so conditions fail with the on_fail text "Add the … first". The step passes when the ids exist and the conditions hold. Validation: every `build` id exists in `network`. | `format.rs` (`Step`), `validate.rs`, app `lesson/run.rs` (filter `NetworkSpec`), canvas ghost drawing |
| **E2** | **Free-build step** (partly blank challenge): the student adds any parts and links; checks use pinned ids | ★1–★5, P4–P20 | New `Step` field `"free_build": {"allow": ["bionet.lif","bionet.poisson","bionet.exp_cond"], "max_pops": 8}`. During that step, the student's edits are merged into the run's `NetworkSpec`. Pinned pops (all lesson pops) cannot be deleted or renamed. Conditions are unchanged (they name pinned pops only). Show-the-answer loads a `solution_network` (optional field). | `format.rs`, `lesson/run.rs`, `construction.rs` (lock pinned) |
| **E3** | **Role match** on a blank canvas: "some neuron group does X" | P1, P2 full versions, open project checks | `XQuery` gains optional `"pop_any": {"component": "bionet.lif"}` (instead of `pop`). It evaluates the metric on every matching pop and returns the value of the first pop whose test passes (or undefined). | `ext.rs` (`XQuery`), `xmetrics.rs` |
| **E4** | **Structure conditions** | P5, P7, P12, P13, Domino 4 | `XCondition` variants: `has_proj {pre, post, sign: "exc"\|"inh"\|"any"}`, `path_exists {from, to, min_len}`, `count_pops {component, test}`. Logic exists in `crates/bionet-game-data/src/detect.rs` (`synfire_chain` walk, inhibitory classification via `e_rev`). | `ext.rs`, a new `structure.rs` reusing the `detect.rs` helpers |
| **E5** | **Predictions never scored** | all | App only: remove prediction accuracy from stars/XP. Keep `preds_right_first` in the teacher CSV as diagnostic data. | `game/` score, `lesson/celebrate.rs` |
| **E6** | **Student-facing labels and display scale** for params | all | Lesson-level `"labels": {"neuron.i_e": {"text": "Push", "unit": "pA"}, "rain.rate": {"text": "Rain", "scale": 1000, "unit": "spikes/s"}}`, and an optional `under_the_hood` text on narrative/checkpoint steps. Display only; checks stay in internal units. | `format.rs`, `lesson/panel.rs` |
| **E7** | **Excite / Calm switch** for a link | 2.3, shelf links | Already expressible (`e_rev` control with step 80). UI: render a two-value proj control as a two-button switch labelled by E6. | `lesson/panel.rs` |
| **E8** | **Timed single spike on the built-in engine** for free building and the Critic's coincidence test | ★2, Doorbell, open projects | Add `single_spike` (and optionally `regular_input`) to `bionet-ref` built-ins. Both exist as `.bn` (`components/single_spike.bn`: one event rule, one state). Lessons work without it (one-shot LIF senders and protocol pulses), but a student building freely needs a "One spike" part. | `crates/bionet-ref/src/builtin.rs`, `engine.rs` pop kind, Julia parity test |

Not needed for Stages 1–2 (later stages): `alternation` metric (P11), weight-probe ratio over groups (P17; `ProjProbes` exists, it needs a group mean), adaptive neuron on the built-in engine (Stage 3 "A beat from a pair"; otherwise full engine).

**Check-text rule (applies to all):** condition descriptions shown to students come from E6 labels and a per-condition optional `"say"` string, e.g. `"say": "Neuron B fires about twice as fast as A"`. The machine description (`describe()`) is kept for the teacher and for tests only. This fixes the Critic's P10.
