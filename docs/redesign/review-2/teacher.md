# Review round 2: Teacher

Tree `BioNet-review2`, display 173, about 200 interactions. Screenshots: `.scratch/redesign/shots/review2-teacher/NN-*.png`. I played the whole of Stage 3 (3.1 to 3.4 plus the free-build challenge **Calm the crowd**) and the whole of Stage 4 (4.1 to 4.4 plus the free-build challenge **Referee**). In Stage 5 I played 5.1, 5.4 and the free-build challenge **Pavlov's bell**. I played the **Open project** end to end: brief, My circuit does, Plan it, build, How it works, Test a prediction, What next, Hand in. I re-checked 1.1, 1.3, 2.1 and 2.2, Continue, the teacher view and Projector mode. I played as a 16-year-old with no book. I read every Stage 3 to 5 `lesson.json` and the shipped part defaults.

(The Critic's helper sent 4 stray inputs to :173 early on, as the coordinator reported. They hit Home before 1.3, and I redid those steps.)

## 1. Verdict

1. **Stages 1 to 4 now teach well in the real app.** Every guided build step in Stages 3 and 4 worked first time. The outline was in view, a link dropped on the body connected, the guess ran the built circuit, and the explanation matched the screen. All of round 1's T1 to T4 are fixed.
2. **Stage 5 and the free bench do not support learning circuits.** A **Learn** link from the shelf cannot learn in a 4-second run (its default learning step is 20× smaller than the lessons'). It looks exactly like an Excite link, and nobody ever places one before the Pavlov challenge. I solved Pavlov only by editing "Strengthen step" under More settings.
3. **Group-sized free builds are luck.** In **Calm the crowd** I followed every hint (a 100-cell brake group, links both ways, a stronger brake, input to the brakes) and failed 4 runs. I passed only with **Show me the answer**, whose wiring (10 inputs per cell at 4 nS, plus brakes inhibiting brakes) no hint mentions.
4. **The project runs, but it cannot yet show expertise.** The check passes anything that fires. The hand-in stores the circuit as it was *after* the test step (my "scare" was set to 0), not the design. The student has no number for "how fast does my neuron fire", which is exactly what Test a prediction needs.
5. **Could this student design and explain their own network by the end? Yes for excitation and inhibition circuits (reflex, brake, referee, memory, switch); not yet for learning, balanced crowds or timed inputs.** Five fixes close that gap (R1 to R5). A teacher can run Stages 1 to 4 tomorrow.

## 2. Round-1 findings T1 to T16

| ID | Status | Evidence |
|---|---|---|
| T1 guess before build | **Fixed.** Build → guess → run in 1.3, 2.1, 3.1, 3.3, 3.4, 4.1, 4.3 and 4.4. Each guess's run shows what the explanation says. | `13`/`14` (rain scatters), `18` (bump), `26`/`27`, `51`, `63`, `92`, `114`, `125` |
| T2 goals below the fold | **Fixed.** Run, goals and result are pinned above Back/Next on every build and challenge step. | `76`, `135`, `155` |
| T3 ghosts off-screen | **Fixed.** Outlines are in view on entry with no zoom (1.3, 3.1, 3.3, 4.1, 4.4). | `09`, `22`, `46`, `88`, `122` |
| T4 drop on the dot only | **Fixed.** Links dropped on a cell's or group's body connect. | `11`, `24`, `49`, `90`, `124`, `134` |
| T5 hand-in loses the solution | **Partly fixed.** Checks use `say` and the control lines are gone (Referee and project files). **New:** the project file stores the circuit in its last state, not the design (R4). | `2026-11-27-me-c4_referee.handin.json`, `…project_open…` |
| T6 raw ids | **Fixed.** Canvas, legends and results use the labels ("Choice A", "Middle neuron"). Windows are rounded ("from 29 to 60 ms"). | `22`, `92`, `188a` |
| T7 Domino 4 | **Fixed in content** (150 / ≤ 220, new hint 3). Not played this round. | `c2_domino_4/lesson.json` |
| T8 teacher guide | **Fixed.** Eight-period plan, Projector mode, Hand-ins, Highlight stage, Plan it. | `docs/guide/teacher-guide.md` lines 27–34, 68, 91, 99, 101 |
| T9 two "Link type" | **Fixed.** "Link to listener E/I". | `p2_3…/lesson.json` |
| T10 chips and Coach | **Fixed in content.** The "rest" alias is gone. I did not re-play 1.5's Coach. | `glossary.json` |
| T11 One spike, Steady beat, Plan it | **Fixed.** 2.4 uses One spike, 2.5 uses Steady beat, and the project has **Plan it**. | `169-plan.png`; json |
| T12 Continue | **Fixed.** It resumed 2.2 at step 2. | `188-cont2.png` |
| T13 small texts | **Fixed.** 3.4 says "walking and swimming", 5.1's Hebb dates are right, 4.3 has its Go deeper, and "goals without a tick" is used. | json |
| T14 green ✓ on wrong guess | **Fixed.** Observe lines are neutral: "How many spikes … : 18 spikes". | `144-l51seen.png` |
| T15 projector | **Fixed.** Light bench and Scope, about 1.35× text, Spikes/Voltage tabs. | `194`, `195a` |
| T16 teacher details | **Window title: fixed** (a breadcrumb). **Class tab: a regression for unnamed students** (R10). | `191-tclass.png` |

**Stage 1 regression check.** 1.1 is live: turning the dial makes the cell fire with no Run (`02`). 1.3's guess run shows 20 scattered rows (`14`), and 2.1's shows the bump (`18`). No regressions.

## 3. Findings, ranked by damage to the goal

### R1. A shelf Learn link can't learn, and Pavlov is unsolvable from its hints (canvas/build `defaults.rs` + content, S–M)

- **Evidence.** These are my runs in **Pavlov's bell**:
  1. I wired Food → Drool (Excite) and Bell → Drool (Learn) from shelf defaults. Both links came in at 2.73 nS, so the bell fired the dog before training: "Before training … measured 10 spikes" ✗ (`155`).
  2. I set the bell's link to 0.3 nS. Then food alone (one cell at 2.73 nS) never fired Drool (`158`). Hint 1 says "a strong Excite link" with no number.
  3. I set Food to 15 nS, then 40 nS. Drool fired during training, but "After training … no spikes" ✗ (`162`, `163`).
  4. I opened More settings and changed **Strengthen step** from 0.01 to 0.5 nS. Only then did it pass (`166`).
- **Cause.** `components/exp_cond_stdp.bn:14`: `a_plus = 0.01` nS. Every learning lesson is calibrated at 0.2 to 0.8 (5.4 `quick_study` solution 0.8; `c5_pavlov` solution `a_plus 0.2, weight 0.3, food 25 nS`). From the shelf, learning is 20× too slow to show in a 2 to 4 second run.
- **Who it hurts.** Pavlov, and any project that uses "a reflex you can train" (one of the brief's ideas). The student concludes that learning doesn't work.
- **Fix, canvas/build (S).**
  - Shelf **Learn** preset: `weight 0.3, a_plus 0.2, a_minus 0.24, w_max 4` (the c5 solution values). A new Learn link always starts at 0.3 nS. It should not take a fan-in share, because a Learn link must start weak.
  - Add a calibration test, like `shelf_tiring_neurons_take_turns`: shelf Learn bell → drool plus shelf Excite food → drool at the hinted strength must pass `c5_pavlov` through the canvas path.
- **Fix, content (S)**, `c5_pavlov/lesson.json` hints:
  1. "Food must make the drool neuron fire every time: link Food to Drool with a strong Excite link (about 25)."
  2. "Link the bell to the drool neuron with a **Learn** link (the dashed one on the shelf). It starts weak, so the bell does nothing at first."
  3. "If the bell already makes the dog drool before training, click its Learn link and make it weaker (about 0.3)."

### R2. A Learn link looks and acts like an Excite link, and its growth is never shown (canvas + engine, M)

- **Evidence.**
  - On the canvas, Bell → Drool (Learn) is drawn solid green, exactly like Food → Drool (Excite). The shelf icon is dashed, the canvas line is not (`154`).
  - The link chip says "**Excite · medium**" and offers only **Excite | Inhibit** (`156`). Details says Excite | Inhibit too; only More settings reveals "Learning synapse (spike timing)" (`157`).
  - In 5.1 and 5.4 nothing on screen shows the strength growing. The design promised "watch a synapse's strength bar grow while both cells fire" (`02-learning-path.md` Stage 5, 5.1). The student infers learning only from spikes in the last second (`144`, `150`).
- **Who it hurts.** Every Stage 5 student. "A link that changes its own strength" is the one new idea of the stage, and the screen hides it.
- **Fix.**
  - Draw Learn links dashed, in the Excite colour, with the chip "**Learn** · starts weak".
  - The chip and Details show **Learn** as a third, selected kind.
  - After a run, the chip and hover show "Strength 0.3 → 2.4 nS (grew)". This needs the engine to report the weight at the end of the run (mean `w` per projection).
  - In 5.1 `together`, add an observe line "The Learn link's strength at the end", so the number appears in the card.

### R3. Stage 5 has no build step; the student first places a Learn link in the Pavlov challenge (content, M)

- **Evidence.** `grep '"build"'` finds 0 build steps in all five Stage 5 files. Stages 3 and 4 have one in every lesson.
- **Fix.** In `p5_4_teach_a_reflex`, remove `bell_to_drool` from the starting network and add a step after `bell_only`:

  ```json
  {"id": "build_learn", "title": "Add a Learn link",
   "body": {"type": "narrative", "text": "The bell isn't linked to the drool neuron yet. Pick the dashed Learn link on the shelf and drag from the bell to the drool neuron. A Learn link starts weak and can grow."},
   "build": [{"proj": "bell_to_drool"}]}
  ```

  The guess `predict_pavlov` then runs the circuit the student wired. This is the same build → guess → run pattern as Stages 3 and 4.

### R4. The open project cannot test expertise yet (content + home `handin.rs` + canvas, M)

- **Evidence** (`171`–`184` and the hand-in JSON):
  1. **Trivial check.** The build check passed on my first run because the heart has a push ("Two neurons are linked", "One of your neurons fires"). The scare could have been unlinked.
  2. **Wrong network in the hand-in.** In "Test a prediction" I set Scare to 0 Hz. The handed-in network has `scare rate 0.0`, so the teacher opens a circuit that never shows its job.
  3. **No numbers.** For "the heart beats faster" I had no rate figure. I wrote "a bit slower" from the look of a raster. The lessons always gave "we measured 18 times a second"; the free bench never does.
  4. **No timing.** My plan said "Scare from 1000 ms". Random spikes has no start time (Details: Rate, How many, `174`). Steady beat has Start/Stop (`176`), but students learn Steady beat as "a metronome", not as a timed cue.
- **Fixes.**
  - **Hand-in (home, S).** Snapshot the network as it was at the last *passing* run of `build_it`, and add the network at hand-in time as `"network_after_test"`.
  - **Numbers on the free bench (canvas/plots, S).** After a run, raster band labels show the rate: "Neuron 1 · 39/s". Hovering a band shows "39 spikes a second (0–2000 ms)". This is the single most useful tool for a student's own experiments.
  - **Timing (engine/canvas, S).** Give Random spikes **Starts at / Stops at (ms)** under What matters, as Steady beat has.
  - **Content, `project_open` `build_it` goal (S)** →
    > "Build your circuit from any parts. Press Run, and check that it does the job you wrote in step 2: look at the spike rows and the numbers next to them. The app only checks that two neurons are linked and something fires; your teacher checks the job."
  - **Content, `test` prompt (S)** →
    > "Change one thing and predict first. Write: I predict that if I change X, then Y will happen, because Z. Write down the number before (the spikes a second next to the row), make the change, run, and write the number after."

### R5. Calm the crowd can't be solved from the hints with shelf defaults (canvas/build + content, M)

- **Evidence** (`70`–`82`). I made the moves in this order:
  1. Neuron → How many 100, link the crowd to the brakes, Inhibit link back. Fail (`76`).
  2. Inhibit link at 15 nS (hint 3, "make the Inhibit link stronger"). Fail (`77`).
  3. Linked the Input to the brakes. Fail (`78`).
  4. All three hints, then **Show me the answer**, then a pass (`81`, `82`).
- **Cause.** The solution (`c3_calm_the_crowd/lesson.json:114–205`) uses `FixedInDegree 10` at 4 nS for brakes → crowd, plus brakes → brakes. The shelf's group-to-group default is all-to-all with a fan-in share. Nothing on the card leads there.
- **Fix, canvas/build (M).** Add a calibration test, `shelf_brakes_calm_a_crowd`: a 100-cell brake group built with shelf links (crowd → brakes Excite, brakes → crowd Inhibit), plus the hint's strength, must pass `c3_calm_the_crowd`. If all-to-all can't, the default Inhibit pattern for groups larger than 20 should become 10 random inputs per cell.
- **Fix, content.** Once the test passes, hint 3 states the number it found, e.g. "Still running away? Make your Inhibit link stronger: try 4." Apply the same test to **Under pressure** and the Stage 3 brake ideas in the project.

### R6. "Remember:" on the end cards is teacher jargon (engine `celebrate.rs` + content, S)

- **Evidence.** When a lesson has no `remember`, the end card shows the first sentence of `misconception.correct_view` (`celebrate.rs:40-43, 120`). Examples:
  - "Recurrent excitation is positive feedback…"
  - "STDP is asymmetric: pre-before-post potentiates…"
  - "A bistable group can be switched off actively…"
  - "Each neuron makes one kind of synapse." (fine)
  - Referee challenge: "Shared inhibition picks a winner with no comparing unit." (`139`)

  `correct_view` is written for the teacher's Misconceptions tab and must stay as it is.
- **Fix, engine (S).** Read an optional top-level `"remember"` string first, and fall back to `correct_view`.
- **Fix, content (S).** Add `"remember"`:

| Lesson | remember |
|---|---|
| 3.1 | "A neuron makes only one kind of link. To turn excitement into a brake, put a braking neuron in between." |
| 3.2 | "Neurons that excite each other feed on themselves: without brakes, they run away." |
| 3.3 | "Brakes that the crowd excites push back harder when it gets busy, so it stays calm without going silent." |
| 3.4 | "Two tiring neurons that brake each other take turns. No clock needed: the rhythm comes from the pair." |
| 4.1 | "A shared referee takes the same amount off every group, so a small lead becomes a clear win." |
| 4.2 | "Take the same amount away from everyone, and small differences become big ones." |
| 4.3 | "A group that excites itself can keep firing after the cue is gone. That is a memory." |
| 4.4 | "A braking neuron can switch a memory off. Then quiet holds itself, just like firing did." |
| 5.1 | "A Learn link grows when its sender fires just before its listener." |
| 5.2 | "Just before: the link grows. Just after: it shrinks. Timing within about 20 ms decides." |
| 5.3 | "Inputs that fire together, just before the listener, win the strongest links." |
| 5.4 | "A cue that keeps coming just before a response gets wired to it." |
| Calm the crowd | "Your brakes listen to the crowd and push back. That keeps it calm." |
| Referee | "One shared brake picks a winner. Nobody has to compare the groups." |
| Knee-jerk / Veto / Walker / Light switch / Underdog / Pavlov | "Sensors excite; a middle neuron brakes the other muscle." / "A brake stronger than the push silences a neuron." / "Brakes plus tiredness make a rhythm." / "A loop holds ON; a brake sets it back to OFF." / "Wiring, not input, decided the winner." / "Pair the cue with the response and the Learn link does the rest." |

- **Challenge "You learned:" lines.** These are imperative ("Build winner-take-all from scratch.", `139`). Rewrite `learning_goals` to past tense, e.g. `c4_referee`: "You built a referee that picks a winner on its own."

### R7. Guided builds fix the link kind for the student (canvas/engine `snap.rs`, S)

- **Evidence.** In 3.4 `build_pair` I drew both links without choosing **Inhibit** on the shelf, which a lesson start resets to Excite. Both snapped as Inhibit and the pair took turns (`60`, `61`, `63`). In Stages 3 and 4 the student never has to *decide* "brake or push" until a free-build challenge. That decision is the core design skill of the stage.
- **Fix.** If the drawn kind differs from the ghost's kind, still connect, but leave the build goal unticked with the line "This link should be a brake: click it and pick **Inhibit**." The goal ticks once the kind is right. The student then decides, and correcting is one click.

### R8. Challenge end-card buttons are clipped at 1440 px (shell, S)

- **Evidence.** `139-refend.png`: "Next lesson · Remix this · → H…": the **Hand in** button is cut at the card edge.
- **Fix.** Wrap the button row (`horizontal_wrapped`), or put **Hand in my work** on its own line under the two others, as on the project card (`183`).

### R9. Vocabulary drift on Learn links (content + canvas, S)

- **Evidence.** The same parameter is called "Learning speed" (5.1, 5.4 controls) and "Strengthen step" (Details, `157`). The Learn link's chip says "Excite".
- **Fix.** In Details, label `a_plus` **Learning speed** and `a_minus` **Forgetting speed**, matching the lessons, and say Learn on the chip (R2).

### R10. A student without a name is invisible in the teacher's Class tab (home, S)

- **Evidence.** This profile (default "Me", 10 of 27 path items done) shows "No student profiles yet" in Teacher view → Class (`191`).
- **Fix.** List unnamed local profiles as "Me (no name yet)". In the teacher guide §6, add: "Ask every student to press **Add my name** (avatar menu) on day 1, or their progress won't show by name."

### R11. Typing into a lesson control's box did not take in 4.1 (shell, S; low confidence)

- **Evidence.** In 4.1 `strict` I clicked the Push box, selected all, typed 110 and pressed Enter, three ways. The value stayed (`96b`–`96d`); the slider worked (`96e`). The same typing worked in 3.1 and 3.3. Please re-test.

## 4. Stages 3 to 5 as the student (what works)

- **3.1 Knee-jerk.** The best build of the path. Drop the middle neuron, link it, brake the back muscle. The guess "Pause while the leg kicks" ran the built circuit and matched. The "within 5 ms" challenge passed at 4 nS on the second try.
- **3.2 Runaway.** The solid block of spikes is dramatic, and the microphone analogy lands. The "weaker loop" challenge with "Brakes are the better fix" is a good design lesson.
- **3.3 Brakes keep it calm.** Building feedback inhibition onto a crowd, then guessing "calm and irregular", then seeing it: excellent. Tuning to 15–30 Hz at 3 nS worked.
- **3.4 Beat from a pair.** Left/right bursts are visible in the raster. "Make each turn last longer" passed at 10 on both after one try at 15. (R7 applies.)
- **4.1 / 4.2 Referee and close race.** The referee build, the guess "A wins; B and C slow down a lot", and the sweets analogy together form the strongest decision sequence I've seen at this level. Flipping C to win at about 20 spikes/s works.
- **4.3 / 4.4 Memory and switch.** Dragging a group back onto itself to make a loop is a memorable move. The ON/OFF switch with "Same trick as the knee-jerk" names the transferable pattern, as asked in round 1.
- **Referee (free build).** One referee neuron gave C 5.9/s ✗. Setting How many to 10 passed (`135`, `137`). That is real design: the number of cells mattered, and the result line said so in numbers.
- **5.1 / 5.4.** The guesses are honest ("Not quite. Something did change while they fired together."). The learning-speed challenges pass. But see R2 and R3: the student watches learning rather than wiring it.
- **Project flow.** Brief → one sentence → **Plan it** → build with all 5 parts and 3 link kinds → explain with key words → predict → reflect → **Hand in my work** (`167`–`184`). The rhythm is right, and Plan it makes the student think before building.

## 5. Is the arc complete? What is still missing for "expert"

The student can now **design** circuits made of excitation and inhibition (reflex, brake, referee, memory, switch, rhythm) and **explain** them. The path repeats the transferable patterns, and the project frames the work as science. Four things still separate that from "expert":

1. **Measure your own circuit.** Lessons hand the student numbers; the free bench gives none (R4). An expert reads spikes per second, first-spike time and Learn-link strength off their own design.
2. **Learning as a building block.** Fix the shelf Learn link (R1), make it visible (R2), and build one in a lesson (R3). Then add a second Stage 5 challenge (round-1 request, still open): **Pattern detective**. "Three inputs; make the listener end up answering only the two that fire together. Use Learn links."
3. **Combining two circuits before the project.** The rubric's level 3 is "own combination of two learned circuits", but no challenge asks for one. Add a capstone challenge before the project, **Remember the winner**: "A referee picks A, B or C; make the winner keep firing after the inputs stop (add a loop to each choice group)." It reuses 4.1 and 4.3, and it is the template for most student projects.
4. **Debugging as a skill.** Calm the crowd and Pavlov showed that a student's own circuit usually fails for one of four reasons: silence, runaway, a too-weak link, or a learning link that starts too strong. Add a one-card "When your circuit doesn't work" checklist, linked from every free-build hint ladder. Its four lines:
   - "Nothing fires: give it a push or a stronger link."
   - "Everything fires flat out: add brakes."
   - "A link does nothing: make it stronger, or use more sender cells."
   - "A Learn link already works before training: start it weaker."

With R1 to R5 and items 1 to 3, I would expect a bright 16-year-old to finish with a working, explained, tested circuit of their own, which is the owner's test.

## 6. What is now good and must not regress

- Build → guess → run in every Stage 1 to 4 lesson. The guess's run shows exactly what the explanation claims.
- Outlines in view on entry; links connect on the body; the pinned Run, goals and result block; neutral observe lines; result lines in words with numbers ("we measured 26 times a second each").
- Lesson labels everywhere (canvas, legend, Details, goals) and breadcrumb window titles.
- Free-build challenges with live structure goals and a hint ladder that ends in **Show me the answer** only after a real try.
- **Plan it** in the project, and hand-ins with plain-language checks and the student's own answers.
- Continue resumes at the step. Projector mode gives a light, large bench.
- 1.1 live from the first second.
