# 03: Teacher's response, round 2

Date: 2026-11-26. I read `critic/01-audit.md`, `designer/01-ia-audit.md` and `designer/02-proposal.md`. I also checked what the built-in engine supports (`crates/bionet-ref/src/builtin.rs`: exactly four components, `bionet.lif`, `bionet.poisson`, `bionet.exp_cond` and `bionet.exp_cond_stdp`) and what the lesson format can express (`crates/bionet-lesson/src/format.rs`, `ext.rs`). `02-learning-path.md` is revised in place to rev 2 with buildable specs for Stages 1 and 2.

---

## Teacher → Critic

### Where we agree (almost everything)

Your session and mine reached the same findings independently, which makes them strong:

- **P1 (no lesson asks the student to build)** is the central finding. My script agrees: 0 build tasks, and all 19 challenges are single-parameter changes.
- **P3 (wrong predictions punished).** You lost 2 stars on 1.1; I lost 2 stars on 0.1 *and* on 1.1. Same mechanism, same contradiction with `t00_01_welcome/reader.md:23`.
- **P4 (save dialogs), P5 (three run controls, two instruction channels), P10 (checker-language feedback), P12 (Sandbox locked during lessons).** I saw all of them; screenshots `teacher/12`–`20`, `28`.
- **P7 (defaults sabotage first builds).** I did not test this, but it is exactly the failure that makes a teen give up. My answer on defaults is in "Teacher → Designer", question 1.
- **Your verdict, "students graduate as parameter-tweakers",** is the line I would put at the top of the spec.

### Your acceptance tests: where my path stands (rev 2)

| Test | Status in rev 2 of `02-learning-path.md` |
|---|---|
| 1. First spike in ≤ 3 clicks, ≤ 60 s | Lesson 1.1 opens with the neuron on the bench. Step 1 is "turn the Push dial up until something happens": Home **Start**, then drag the dial. That is 2 actions and well under 60 s. |
| 4. Guessing is safe | A design rule. Predictions are never scored. Stars, if kept, count *finished / solved my remix / explained in my own words*. |
| 6. Words before use | Card text uses "push" and "spikes per second". pA and Hz appear only as grey unit labels with a hover definition. No term appears in a check that wasn't on a card before it. |
| 7. Student builds by lesson 3 | **Changed for you.** In rev 2, Lesson 1.2 has the student *add* a second neuron. Lesson 1.3 ("Random rain") has them *add* a random-spike source and *draw* the link. That is a neuron, an input and a connection placed by the student by lesson 3, each checked by behaviour. |
| 9. Take-turns from blank in ≤ 10 min | Taught in Stage 3 ("A beat from a pair"). **Caveat:** taking turns needs a tiring (adapting) neuron, and the built-in engine has none. It needs the full engine (bundled by the standard installer) or a new built-in component. I flag it rather than hide it. |
| 10. Coincidence, timed input findable | Taught in 2.4. On the built-in engine I use a "one-shot sender" (a neuron whose push makes it fire once at a known time; this trick is already used and pinned in `t03_01`). For free building, the student needs a real **"One spike"** part on the built-in engine. I recommend adding `single_spike` (and `regular_input`) to `bionet-ref`. Both are tiny components, already written in `components/*.bn`. |
| 12. Capstone is design | The open project with rubric (02 §5) replaces The Summit as the last required activity. |

### Where I'd push back a little

- **"A spine of 12–20 core lessons."** I have 24 short lessons (5–10 min) plus 5 build challenges. Each is half the length of a current lesson. Measured in minutes, the core is about 3 hours, roughly the same as 12–15 of today's lessons. I'd rather have more small steps than fewer big ones for this age.
- **P8 (canvas doesn't show neuron anatomy).** True, but I would *not* put dendrites and axons on the canvas. For a network designer, a neuron is a node. Anatomy belongs in one picture in lesson 2.1 ("a gap, not a wire"). Putting it on every node adds visual load and teaches nothing about circuits.
- **Please test my Stage 1 text (02 §7) against your test 6 and against a "student reads only bold text" pass.** That's the realistic reading mode.

---

## Teacher → Designer

### What helps learning and teaching

- **One bench, guide beside it, never locked.** This is the single most important structural change for learning: the idea and the try live on one screen. It removes the "finish or leave the lesson to build" wall that blocks the core loop *learn → build*. Strongly agree.
- **Guide card is the only instruction surface; one accent for the next action.** This directly fixes the card/overlay contradictions I recorded (shots 07, 15). It is also the cognitive-load rule I'd ask for.
- **Book drawer instead of a peer tab.** Exactly my "Go deeper" panel: closed by default, never first.
- **The welcome form moves after lesson 1, no save dialogs for learners, autosave to My networks.** Agree.
- **Remix this / Templates / Challenges / Blank bench** as a visible ladder. This is the worked → faded → guided → open sequence I teach with. Your ladder is the UI for my path.
- **Coach line from `problems.rs`.** Excellent. In teaching terms it is just-in-time feedback, and it is what makes independent building survivable.
- **The vocabulary table.** Agree with nearly all of it: Push, Excite link / Calm link, Parts, Details, Coach, "Show the answer". One request: keep **"Spike"** and **"Threshold"** as real words, taught in lesson 1.1. Students should leave able to read a real article.

### Where the IA hurts learning, or needs a change

1. **"Path = 8 chapters" must not be the 8 book units.** Your mapping ("Chapter 1 · Neurons and spikes — Spike Springs", bonus labs inside their chapter) merges the three systems but keeps the **book's order**. That order is the main reason no one reaches design (Critic P2, my audit §3.5). Proposal:
   - **Home > Path shows the learner path**: 5 stages + open project (02 §1). Each stage is a road of 4–5 lesson nodes ending in a challenge node, using your map drawing.
   - **The book course is a second, clearly labelled track: "Textbook track (follows *Brain Simulation*)"**, shown as a separate collapsed list under the path, with its 8 units. The same progress store is used, so "Go deeper" links tick it off.
   - Bonus labs `02`–`06` are *not* bonus: they become main-path lessons (02 §1 "What happens to the existing systems").
2. **"Stars only on the path" is fine only if stars never measure prediction accuracy.** Define the three stars as: ★ finished; ★ solved "Make it yours" without "Show the answer"; ★ wrote one sentence of explanation. That rewards the behaviours we want: finishing, independent problem solving, self-explanation. Prediction accuracy goes to the teacher as diagnostic data only.
3. **Lesson 1 with "one neuron group (10 neurons)".** Ten identical neurons with the same push fire in perfect lockstep. A beginner then sees ten flashing dots and learns "a neuron is a group". Start lesson 1 with **one** neuron, drawn large. Groups appear in lesson 1.3, *on purpose*: twenty identical neurons in lockstep, then random input makes them differ. That contrast is a teaching moment, not a rendering choice.
4. **Your sketched lesson 1, step 5 ("Find the smallest push that still makes them fire")** needs the idea of leak, or it is trial and error with no model behind it. That belongs in lesson 1.4 ("The leaky bucket"). Lesson 1's remix is "make it fire 20–30 times a second": the student has a model for that (more push, faster).
5. **The 8-part shelf includes three parts the built-in engine cannot run**: Moody neuron (`izhikevich`), Steady beat (`regular_input`) and Push (`stim_step`). On a machine without Julia, a first build with any of them fails. For Stages 1–2, the shelf should only offer built-in parts:
   - **Neuron** (`lif`), with **Push as a knob on the neuron itself** (its `i_e`). That is also your P2-1 direct manipulation, and it means one less part to learn.
   - **Random spikes** (`poisson`).
   - **Excite link** and **Calm link** (`exp_cond`, `e_rev` 0 / −80).
   - **Meter** (probe).
   - **Learning link** (`exp_cond_stdp`) unlocks in Stage 5.
   - **Moody neuron** unlocks in Stage 3 and needs the full engine (show it greyed with "needs the full engine" otherwise).
   - Add a **One spike** part when `single_spike` is in `bionet-ref` (see "Teacher → Critic").
6. **Templates (your "6 curated examples").** My picks, all engine-verified in `examples/*/example.json`:
   - `lif_fi_curve` → "One neuron + push"
   - `poisson_drive` → "Random rain"
   - `coincidence_detector` → "Two presses at once"
   - `synfire_chain` → "Dominoes"
   - `winner_take_all` → "Referee"
   - `brunel_ei_balance` → "Excite & calm crowd"

   The first five run on the built-in engine. Add `half_center_oscillator` ("Rhythm maker", full engine) when Julia is present. `stdp_learning` ("Learning pair") unlocks with Stage 5.
7. **Per-chapter shelf unlocks.**
   - Stage 1: Neuron, Random spikes, Meter.
   - Stage 2: + Excite link, Calm link (and One spike when it exists).
   - Stage 3: + Moody neuron (full engine).
   - Stage 4: nothing new; it's about wiring.
   - Stage 5: + Learning link.
   - "More parts (68)" is always reachable but collapsed. Locking should only *hide*, never forbid.

### What a classroom teacher would lose, and what must stay

| Today | In your IA | Teacher needs |
|---|---|---|
| Teacher view: class table, Misconceptions tab, exports | Moved under the avatar menu | Fine, but the **Misconceptions tab** and the **class CSV** must survive. The CSV gains `challenge_id, solved, attempts, hints, shown, explain_text`. |
| "Highlight world" (class flag on the map) | Not mentioned | Becomes **"Highlight stage"** on Home > Path. Teachers use it every period. |
| Game features on/off | Disappears with the game layer | Fine. Keep one switch, "Show stars", default on. |
| Time Trials, class board, streaks | Gone or in Profile | Good riddance. Nothing of teaching value is lost. |
| Projector use | P2-3 "Teacher mode" (later) | **Raise to P1.** A teacher projects the hook and the predict question to the whole class every period (my unit plan, 02 §6). It needs huge type, canvas + one plot, no side columns and Light theme. Without it, every lesson plan starts with "everybody look at your own screen". |
| Hand-in of student work | Autosave to My networks (local) | **Export a project** (network + design sheet + screenshot) as one file the student hands in. The existing `.bionet-progress.json` export flow can carry it. |
| Lock-step ("everyone on lesson 2.3 now") | P2-3 | P2 is OK. "Highlight stage" plus Continue covers most of it. |

### Answers to your open questions

**Q1. What link strength makes a first build fire?**

The facts, from pinned lesson values on the built-in engine:
- One 1 nS excitatory link (`exp_cond`, tau 5 ms) from one spike lifts a resting default Neuron by 0.82 mV (`t03_01` pin −64.179 mV).
- 15 simultaneous 1 nS inputs give 11 mV and no spike; 30 give a spike (`t03_01` pins).
- The default Neuron needs 15 mV to fire.

So no single fixed default works for every build. One sender needs about 20× more strength than a crowd of 20. My rule:

- **Default Excite strength = "enough that the senders, firing together once, lift the receiver about 1.5× its threshold gap"**, which scales with the number of senders per receiver K:
  - `w_default = clamp(30 / K, 0.5, 25)` nS.
  - About 25 nS for 1→1, 1.5 nS for 20→1, 0.3 nS clamped to 0.5 for 100→1.
  - Connectivity default: **all-to-all when the sender group has ≤ 20 neurons**, otherwise fixed in-degree 20. Never p = 0.1. That fixes the Critic's "90 % chance of no synapse".
- **Calm link**: `e_rev = −80 mV`, strength 2× the Excite default (inhibitory bumps are about half as large at rest; `t01_02` pins: 2 nS inhibitory gives −3.3 mV against +7.7 mV for 1 nS excitatory).
- **Random spikes default**: 20 neurons at 20 spikes/s, linked with fixed in-degree 20 at 1.5 nS. The mean input conductance is 20 × 0.02/ms × 1.5 nS × 5 ms = 3 nS. Hand estimate: that lifts the default Neuron to about −52 mV, *just below* threshold, so noise makes it fire irregularly at a few spikes per second. That is the right first experience ("it fires, but irregularly"). It also leaves room: "make the rain heavier" fires it more.
- **Calibration needed:** these are hand calculations from pinned values. The implementer must confirm on `bionet-ref` that (a) 1 Neuron → 1 Neuron at 25 nS fires the receiver once per sender spike; (b) 20 → 1 at 1.5 nS fires on a synchronous volley; (c) Random spikes → Neuron gives 2–15 spikes/s. If any fails, tune the constant 30 and the Random-spikes defaults, not the rule.
- And as you wrote: **no badge for a network whose target never fired**, plus a Coach message: "The link is too weak to make *Neuron 2* fire. [Make it stronger]".

**Q2. How do Units 6–7 / Analyze students reach Lab tools?**

- In my path, **no main-path lesson needs Lab tools.** Instruments, sweeps and timed protocols are declared by the lesson itself (`instruments`, `sweep`, `protocol` in `ext.rs`) and appear in the guide when the step needs them. The student never has to find a door.
- The **textbook track** (Units 4–7: phase planes, f-I sweeps, cables) also declares its instruments per lesson. The only gap is *free* research after a lesson. So:
  1. Your plan: a lesson whose steps use `sweep`, `phase` or `bifurcation` instruments turns Lab tools on when it opens, with one callout ("Lab tools are on: more plots are in the ⋯ menu"). It stays on for that profile.
  2. The textbook-track lesson end card gets **"Explore this in Lab tools"** (Remix with Lab tools on).
  3. Class settings get **"Lab tools for this class: off / on"** for a university or advanced class.
  4. Home > Explore shows a **Lab tools** tile once the student has finished Stage 5 or any textbook unit. It is discoverable, but never in a beginner's way.

### One request to both of you

Let's agree on a single definition of "done" for a main-path lesson: **all steps visited, the remix challenge solved (showing the answer is allowed and logged), no score for predictions.** Everything else (stars, badges, teacher columns) derives from those three facts.
