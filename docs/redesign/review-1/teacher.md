# Review round 1: Teacher

Tree `BioNet-review1`, display 173, about 130 interactions. Screenshots: `.scratch/redesign/shots/review1-teacher/NN-*.png`. I played Stage 1 completely (1.1 to 1.5), Stage 2 through 2.3, plus challenge **Metronome** (Stage 1) and the free-build challenge **Domino 4** (Stage 2), as a 16-year-old with no book. I read every Stage 3 to 5 lesson, all challenges and the open project in `lesson.json`, and used the teacher side: I'm a teacher, Class, Misconceptions, Hand-ins (handed in two challenges as a student and opened them as the teacher), Open the network, and projector mode. I read the rewritten `docs/guide/teacher-guide.md` and `student-guide.md`.

## 1. Verdict

1. **Much closer to the goal than before.** Start to first spike takes under a minute with the live Push dial. Every lesson is short, warm and accurate, and the predict → run → explain → make-it-yours rhythm works on most cards. A student can now build inside lessons.
2. **The biggest teaching flaw is in the content.** In 9 of 24 lessons the guess step's **Run to see** runs the circuit *before* the student builds the new part. The student sees the old behaviour (silence, a flat line), and the card then says the opposite happened (T1). That breaks predict-observe-explain exactly where it matters most.
3. **Building works, but it is fiddly.** Ghost outlines open off-screen (T3). A link only connects if you drop it exactly on the small input dot (T4). On build and challenge steps the shelf pushes the goals and feedback below the fold of the card (T2). A student alone will get stuck on all three.
4. **The arc to "designs their own networks" is sound but thin at the top.** Ghosts fade to free build in the featured challenges (Domino 4, Calm the crowd, Referee, Pavlov) and then the project. But two shelf parts (One spike, Steady beat) are never taught, and the project has no planning step (T11).
5. **A teacher can teach with it, with care.** The hand-in round trip and the Misconceptions tab work. But a handed-in challenge can lose the student's actual solution (T5), the teacher guide does not mention Hand-ins or Projector mode at all, and its six-period plan is too dense to run (T8).

## 2. Findings, ranked by damage to the goal

### T1. Nine guess steps "run to see" the circuit before the student has built it, then claim a result the student did not see (content + engine, M)

- **Evidence.** `35-l13seen.png`: in lesson 1.3 the student guesses whether 20 neurons stay in step under random rain, presses **Run to see** and gets "measured 0.00 Hz". The raster says "No spikes yet". The card then says "They scatter: each neuron fires at its own moments." The rain does not exist yet; it is built on the next card. The same happens in `77-l21seen.png` (2.1: "measured −65.00 mV", a flat line, then "Its line gives a small bump").
- **Affected steps** (the guess comes right before a `build` step and has a non-empty `observe`): 1.3 `predict_rain`, 2.1 `predict_connect`, 2.5 `predict_fix`, 3.1 `predict_relax`, 3.3 `predict_brakes`, 3.4 `predict_turns`, 4.1 `predict_referee`, 4.3 `predict_loop`, 4.4 `predict_off`.
- **Who it hurts.** Every student, nine times. They learn that the screen and the card disagree, and so not to trust either.
- **Fix, content (S).** In those nine steps set `"observe": []` and make the `explanation` point forward instead of claiming a result. Exact texts:
  - 1.3 `predict_rain`: "Locked in. On the next card you add the rain and find out."
  - 2.1 `predict_connect`: "Locked in. Draw the link on the next card and watch the listener's line."
  - 2.5 `predict_fix`: "Locked in. Mend the chain on the next card and watch the spike rows."
  - 3.1 `predict_relax`: "Locked in. Build your answer on the next card and test it."
  - 3.3 `predict_brakes`: "Locked in. Add the brakes on the next card and see what the crowd does."
  - 3.4 `predict_turns`: "Locked in. Link the pair on the next card and watch the spike rows."
  - 4.1 `predict_referee`: "Locked in. Add the referee on the next card and compare the three rows."
  - 4.3 `predict_loop`: "Locked in. Close the loop on the next card and watch the end of the run."
  - 4.4 `predict_off`: "Locked in. Wire it on the next card and look after 600 ms."
- **Fix, engine (M).** A guess with an empty `observe` should not show a verdict ("Not quite…" / "You got it!") or `option_why` straight away. Show "Locked in: <answer>". Show the verdict and the `option_why` line after the next graded step passes (`lesson/panel.rs`, around line 617). The 1.4 numeric guess has the same problem: "Not quite. Compare your guess with the result below." appears with no result below (`52-l14locked.png`). Say instead: "Locked in: 200 pA. Find out on the next card."

### T2. On build and challenge steps the goals, Run button and feedback sit below the fold of the guide card (shell, M)

- **Evidence.** `66-c1.png`, `109-domino.png`, `110-dom1.png`. With the shelf docked under the guide, the card ends at y ≈ 530. **Run the experiment** is cut in half and every behaviour goal and all feedback are hidden. In Domino 4 I only learned *why* I failed ("End fires with almost every wave, measured 140") by scrolling a 300 px card (`114-domscroll.png`).
- **Who it hurts.** Every challenge, which is where students design. A student alone presses Run, sees Next stay grey, and does not know why.
- **Fix.** On build and free-build steps, keep the goals and result block visible. Two options:
  - Collapse the shelf to a single row of part tiles (5 tiles fit at 60 px).
  - Make the card's step body flexible and the shelf a fixed 150 px strip.

  Auto-scroll the card to the result after every graded run.

### T3. Ghost outlines open off-screen (engine `lesson/ghost.rs` + canvas, S)

- **Evidence.** `20-l12.png`: lesson 1.2 says "Drag a Neuron from the shelf onto the dashed outline", but there is no outline in view. Neuron B's ghost is at layout y = 160, below the visible canvas. I had to zoom out seven wheel notches (`22-zoomout2.png`). Lesson 1.3's rain ghost at x = −240 is also out of view (`36-l13build.png`, `37-l13zoom.png`).
- **Who it hurts.** The first build a student ever does (1.2). This is the first "what do I do now?" moment of the path.
- **Fix, engine/canvas.** When a step with `build` starts, fit the view to all lesson pops plus the ghosts (the same as pressing F).
- **Interim fix, content.** 1.2 `add_b` text: "Drag a Neuron from the shelf onto the dashed outline below neuron A. Its push is set to 350; A has 250." 1.3 `build_rain` explanation, first sentence: "The push is now off. Drag Random spikes onto the dashed outline on the left, then drag from it to the twenty neurons to link them."

### T4. A link only connects when it is dropped exactly on the small input dot (canvas, S)

- **Evidence.** In 1.3 I made two drags from the rain to the cells' body and to the dashed arrow's end; neither made a link (`39-l13link.png`, `40-l13link2.png`). Only a drop on the 8 px input circle worked (`41-l13link3.png`). The same in 2.1 (`79-l21body.png`: dropping on the listener's cell body shows a tooltip "Neuron 0" and does nothing) and in 2.2 (`90-l22tip.png`: dropping on the ghost's arrowhead shows a Push tooltip and does nothing).
- **Who it hurts.** Every link build from 1.3 on, which is most build steps.
- **Fix.** A link drag that ends anywhere on a group's body, or within ~30 px of a ghost arrow's end, connects to that group's input. Highlight the target group while hovering. The card text "drag from it to the twenty neurons" then becomes true.

### T5. A handed-in challenge can lose the student's solution, and the teacher sees machine text (home `handin.rs` + engine, S)

- **Evidence.** The Metronome hand-in (`~/BioNet/Hand-ins/2026-11-27-me-c1_metronome.handin.json`) has `"metronome": {"params": {}}`. The student's 390 pA push is gone, because step controls are lesson overrides, not model params. `69-c1explain.png` shows the dial back at 0 pA on the next step. A teacher who clicks **Open the network** gets a silent neuron.
- **Machine text.** The checks are stored as machine text, for example "spike_count of end in [0, 1000) ms >= 150", plus a spurious "control metronome.i_e in [0, 500]" (`126-tlist.png`). `handin.rs:119` uses `c.description`, not the condition's `say`.
- **Who it hurts.** The teacher grading challenges, and the student whose working circuit arrives broken.
- **Fix.**
  - Snapshot the network with the passing run's control values applied: keep the values of the last passing graded run, or simply do not reset controls when moving from a solved challenge step to its Explain step.
  - Store `say` (fallback `description`) in `CheckLine.text`.
  - Drop control-range lines from the checks.

### T6. Raw ids on the canvas and in the check lines, though lessons define labels (engine, S)

- **Evidence.**
  - The canvas shows `neuron_a`, `cell_a`, `listener_e`, `crowd_a` and `metronome`, though every lesson has `labels` ("Neuron A", "Listener E") (`47-l14.png`, `58-l15.png`, `98-l23.png`).
  - Guess readouts say "neuron_a's highest voltage (from 500 to 1000 ms)", "How often cell_a fires", "listener's highest voltage (from 28.75 to 60 ms)".
  - Metronome's goal reads "Add the Your neuron" (`66-c1.png`).
- **Who it hurts.** All students. The words on the card and the names on the canvas differ, and "28.75 ms" is noise.
- **Fix, engine.** Use `labels[pop].text` for canvas group names in lessons and in observe readouts. Round observe windows to whole ms.
- **Fix, content.** In `c1_metronome`, `c1_exactly_five` and `c1_late_bloomer`, change `"metronome": {"text": "Your neuron"}` to `{"text": "neuron"}`, so the goal reads "Add the neuron".

### T7. Domino 4: default links between 20-cell groups don't reliably pass the wave, the goal hides its number, and over-firing passes (content + canvas, S)

- **Evidence.** I built the chain exactly as the hints say (two groups of 20, three default links). End fired 140 spikes against an unstated ≥ 150: "End fires with almost every wave, measured 140.00" (`114-domscroll.png`). Hint 3 ("If a group stays quiet…") does not fit, because no group was quiet. After I raised the last link to 6 nS, End fired 300 spikes (two per wave, visible in the voltage trace) and the step passed (`117-domrun2.png`). The check has no upper bound.
- **Fix, content** (`c2_domino_4/lesson.json`):
  - Set the `say` of the spike-count condition to: "End fires with almost every wave: at least 150 spikes in the second (20 neurons × about 10 waves)".
  - Add a condition `spike_count end ≤ 220` with `say`: "…and only once per wave".
  - Hint 3: "If End fires on only some waves, make each link stronger. Try 6."
- **Fix, canvas.** Add a calibration test so a default link between two ≤ 20-cell groups passes a synchronous volley ≥ 90 % of the time. The current tests cover only 1→1.

### T8. The teacher guide is out of date and its six-period plan cannot be run (content, S)

- **Evidence.**
  - `teacher-guide.md` §6 lists Class, Misconceptions, Export/import and Class settings. **Hand-ins does not appear**, nor does the **Hand in my work** button.
  - §5 says "Students hand in the network (it is in their My networks folder) and their progress export". That is the old way.
  - §3 tells teachers to use the light theme and ⋯ → Settings for projection; **Projector mode** is never mentioned. The path-progress CSV and Highlight stage are not mentioned either.
  - `student-guide.md` §12 says "To hand work in, use Export my progress".
- **The plan is too dense.** Period 1 puts lessons 1.1–1.5 (37 nominal minutes, 30 step cards) plus Metronome (10) into a 30-minute main slot. As a student I needed the full period for 1.1–1.4.
- **Exact rewrites:**
  - **§5, last sentence →** "Students press **Hand in my work** on the project's end card (or **Hand in** on its Home card). This writes one file to `Documents\BioNet\Hand-ins\` with their network, design sheet, checks and hints used. Collect that folder from each computer and open it in the teacher view's **Hand-ins** tab."
  - **§6, new bullet after Misconceptions →** "**Hand-ins**: **Open hand-in files…** reads the `.handin.json` files students make with **Hand in my work** (challenges and the open project). The table shows each student, the work, the date, checks passed and answers written. Click a row to read the student's explanation and checks; **Open the network** puts the student's circuit on your bench, ready to run on the projector."
  - **§6, Export bullet, append →** "**Export path progress CSV** writes one row per student and path lesson (`class_code, profile_id, nickname, stage, lesson_id, title, kind, done`)."
  - **§6, Class settings bullet →** "**Class settings**: class-wide options for every profile on this computer, including **Highlight stage**, which marks one stage card 'Today in class' on every student's Home."
  - **§3, last paragraph →** "For projection, turn on **Projector mode** (avatar menu on Home → For teachers → Projector mode): light theme and 1.35× text. Turn it off to restore your settings."
  - **Student guide §12, last sentence →** "To hand in a challenge or your project, press **Hand in my work** on its end card (or **Hand in** on its card on Home) and tell your teacher. The file is saved in `Documents\BioNet\Hand-ins`."
  - **§1, the plan →** an eight-period unit:

    | Period | Lessons | Close |
    |---|---|---|
    | 1 | 1.1–1.3 | — |
    | 2 | 1.4–1.5 | Metronome |
    | 3 | 2.1–2.3 | — |
    | 4 | 2.4–2.5 | Domino 4 |
    | 5 | 3.1–3.4 | Calm the crowd as homework or for fast pairs |
    | 6 | 4.1–4.4 | Referee |
    | 7 | 5.1–5.4 | Project brief |
    | 8 | Project build | Gallery walk |

    Then state: "If you only have six periods, make 1.5, 2.4, 3.2 and 4.2 optional, and say so to the class."

### T9. Two controls labelled "Link type" in 2.3: the student can't tell which link each switch sets (content, S)

- **Evidence.** `104-l23choose.png`: "Link type [Excite|Inhibit]" appears twice, with nothing to say which listener each one belongs to.
- **Fix.** In `p2_3_excite_or_inhibit/lesson.json` `labels`, set:
  - `"sender_to_e.e_rev": {"text": "Link to listener E"}`
  - `"sender_to_i.e_rev": {"text": "Link to listener I"}`

### T10. Key-word chips teach a wrong idea, and the Coach contradicts a lesson (content + engine + canvas, S)

- **Wrong chips.** 1.5 "Rest after a spike" gets a **resting potential** chip (`63-chip.png`). That conflates the refractory period with the resting voltage, exactly the confusion a teacher spends time undoing. The cause is alias `"rest"` under "resting potential" in `tutorial/glossary.json` (line ~2249). In 2.1 the plain words "one spike" get a **One spike** chip, which is the shelf part (`82-l21giant.png`).
- **Fix, content.** Remove the alias `"rest"` from "resting potential".
- **Fix, engine.** Match part names ("One spike", "Steady beat", "Random spikes") only when capitalised as written.
- **Coach.** Lesson 1.5 is about the ceiling of firing, yet the Coach says "cell_a is firing out of control" all lesson (`60-l15seen.png`).
- **Fix, canvas.** Keep the Coach's firing problems silent inside lessons, as P001/P012 already are.

### T11. The arc to creative design is missing two parts and a planning step (content, M)

- **Evidence.** `grep` over `tutorial/path/**` finds `bionet.single_spike` in no lesson, and `bionet.regular_input` only inside Stage 5 networks. The student never places a **One spike** or **Steady beat**, yet the project's starting points use them ("Scared heartbeat: a Steady beat drives a heart Neuron"), and buttons and melodies need them.
- **Lesson 2.4.** It delays sender B with "B's push (smaller is later)". That is a hack that re-uses the word *push*, which students have just learned means *rate*.
- **Fix, lesson 2.4 (M).** Rebuild 2.4 around two **One spike** parts (a `build` step: "Drop two One spike parts on the outlines and link each to the detector"). Its challenge becomes: "Set B's **When** so it fires as late as possible after A, while the detector still fires."
- **Fix, Steady beat (S).** Use a **Steady beat** as the pacemaker in 2.5 instead of the 20-cell `pacemaker` with push 190.
- **Fix, project (S).** Add a reflection step to `project_open` between `does` and `build_it`:
  - id `plan`, title "Plan it"
  - prompt: "Before you build: list your groups (what each one is, how many neurons) and your links (from → to, Excite, Inhibit or Learn). Which circuit from the path is closest to yours?"
  - model_answer: "For example: two light sensors (Random spikes), two motor neurons (Neuron, 1 each). Left sensor → right motor, Excite; right sensor → left motor, Excite; motors inhibit each other. Closest: the referee."

### T12. Continue restarts a half-done lesson at step 1 (home/shell, S)

- **Evidence.** I left 2.3 at step 6 of 7. Home → Continue opened 2.3 at "Step 1 of 7" (`131-projbench.png`).
- **Who it hurts.** Students who are interrupted by the bell, which in a classroom is all of them.
- **Fix.** Reopen at the last unfinished step, with earlier steps marked done.

### T13. Small content fixes (content, S)

- **4.3 `explain.under_the_hood`** ends with an empty "**Go deeper:**". Replace that line with: "**Go deeper:** Textbook lesson 1.7 and the Explore example on persistent activity." (If there is no such Explore example, just "Textbook lesson 1.7.")
- **5.1 `explain.under_the_hood`**, first sentence. Today it says Hebb's rule "was measured in real synapses about 50 years later", which is imprecise: lasting strengthening was measured in 1973. Replace with: "The psychologist Donald Hebb guessed this rule in 1949. Lasting strengthening of real synapses was first measured in 1973, and the timing rule you see here in the late 1990s."
- **3.4 `explain.text`**: "Circuits like this drive walking and breathing." → "Circuits like this help drive walking and swimming." Breathing rhythm is not a simple half-centre.
- **Panel feedback** (`lesson/panel.rs:700`, engine): "Not yet. Look at the empty circles, change something, and run again." Failed goals are drawn as red ✗, not empty circles. Change it to "Not yet. Look at the goals marked ✗, change something, and run again."

### T14. Guess readouts carry a green ✓ even when the guess was wrong (engine, S)

- **Evidence.** In `77-l21seen.png`, `59`/`60-l15*.png` and `35-l13seen.png`, a green check sits next to "measured 455.00 Hz", directly above "Not quite.". Students read ✓ as "you were right".
- **Fix.** Show the observe line with a neutral icon and the words "We measured: …".

### T15. Projector mode doesn't make the bench readable from the back of a room (shell + canvas, M)

- **Evidence.** In `131-projbench.png` the frame turns light, but the canvas and Scope stay dark. Cells get *smaller*, because the canvas loses room to the larger text, and the raster labels stay small.
- **Fix.**
  - Light canvas and Scope palettes in projector mode.
  - Fit-to-view on lesson start.
  - Scale the Scope's font with the text size.

### T16. Teacher view details (home, S)

- **Unnamed challenges.** The per-student chips show the challenges as just "challenge challenge challenge" (`123-tstudent.png`). Use the names ("Metronome ✓", "Domino 4 ✓").
- **Raster row order.** Rows follow creation order, not the chain: Domino 4 lists start, end, Neuron 3, Neuron 4 (`113-domrun.png`), so lesson 2.5's "diagonal stripe" never appears in free builds. Order the rows along the links (canvas/plots lane).
- **Window title.** It reads "Lesson 1 · <title>" for every lesson (shell).

## 3. Step-by-step notes (what I saw as the student)

**1.1 Make it fire**
- What works: the dial is clear, it fires at about 190 pA live, and the flash and the filling body are lovely.
- "Guess the line": I chose wrong, and the `option_why` ("Flat would mean nothing builds up…") teaches.
- "See it" passes. Under the hood is short and right.
- "Make it yours" ticks live.
- About 4 minutes. Excellent.

**1.2 Louder means faster**
- The ghost is off-screen (T3).
- The guess and the "all or none" explanation are strong. The honest caveat in Under the hood is right.
- The "twice as fast" challenge with "doubling the rate did not need double the push" is a good nonlinearity lesson.

**1.3 Random rain**
- The lockstep run is clear.
- The guess step is broken by T1. The build has T3 and T4.
- Heavier rain passes; the explanation is good.

**1.4 The leaky bucket**
- Best lesson of Stage 1. The bucket-with-a-hole guess, the measured −53 mV and the "Only just" challenge make the threshold real.
- The numeric guess shows "Not quite" with no result (T1).
- The size challenge works.

**1.5 The speed limit**
- Correct and quick.
- The Coach contradicts the lesson (T10). The chip says resting potential (T10).

**Metronome**
- Drop onto the ghost (visible here), set the Push, Run, pass, explain, hand in. Works.
- The hand-in loses the push (T5).

**2.1 A message across the gap**
- The flat "two neurons" run is good. The guess is broken by T1. The link drop has T4.
- "Make it yours: giant synapse" teaches well, and the brainstem example is accurate.

**2.2 Strength in numbers**
- The best guess of the path (11 mV vs 15 mV), observed honestly.
- The arrow-tip drop failed (T4).
- The "stronger links" challenge needed three tries at 1.2, 1.4 and 1.6 nS. That is fine; the hint ladder covers it.

**2.3 Excite or inhibit**
- The hook and guess are clear.
- "Choose the links" has two identical labels (T9).
- The busy/brakes challenge passes at 8 nS; the explanation "Brakes slow a neuron down without switching it off" is good.

**Domino 4 (free build)**
- Adding parts, sizing to 20 in Details, linking and the live structure goal all work. This is real design.
- The goal hides its number and the defaults are too weak (T7). The card is clipped (T2).

## 4. Stages 3–5 and the project, read from `lesson.json`

- **Science.** Accurate and age-right throughout. I fixed the three loose sentences in T13. The honest notes are exactly the right teaching stance and must stay: the model's 135 Hz memory state, the spike shape not being drawn, and learning measured by behaviour rather than by weight.
- **Scaffolding fades properly:**
  - 3.1 builds a middle neuron and 2 links.
  - 3.3 builds a brake group and 2 links.
  - 3.4 builds 2 Inhibit links.
  - 4.1 builds a referee and 3 links.
  - 4.4 builds an eraser and 2 links.
  - Walker starts from an empty bench, then the free-build challenges, then the project.

  The sweets analogy in 4.2 (10, 8, 6 → 5, 3, 1) is the clearest explanation of winner-take-all I have seen at this level.
- **Repetition is a strength.** "Excitement turned into a brake through a middle neuron" recurs in 3.1, 4.4, Veto and Knee-jerk. That transferable pattern is what makes students designers. Say it out loud once: add to 4.4's explain text "Same trick as the knee-jerk: when you only have excitement, add a middle neuron that inhibits."
- **Where the arc is thin:**
  - The parts gap (T11).
  - No lesson asks the student to *plan* before building (T11).
  - The project's automatic check is trivial ("two linked Neurons, something fires"). That is acceptable, because the rubric carries the grade, but it means the app says "Your circuit runs" to anything.
  - Stage 5 has only one challenge (Pavlov), so learning circuits get the least design practice. A second one, for example "Teach it a pattern: from three inputs, make the learner end up listening only to the two that fire together", would close Stage 5.

## 5. What is now good and must not regress

- Home → **Start** → a live Push dial: first spike in under a minute, no modal, no menus (`01`–`04`).
- One instruction surface. The card's Run is the same as the bar's Run, and the accent sits only on the next action.
- The `option_why` feedback on wrong guesses: kind, specific, and it says where to look. No scores for guesses.
- Short cards, a collapsed **Under the hood**, and the "You learned / Remember" end card with Next lesson and Remix (`19`, `46`).
- The name card after 1.1, not before (`72`, `73`).
- Ghost snapping. Pinned lesson parts. Live structure goals that tick as you build (`67`, `81`, `113`).
- Free-build challenges, with "Parts you can use" and the greyed shelf.
- The teacher **Misconceptions** tab works with path lessons, populated from real wrong guesses (`133`).
- The hand-in round trip: student button → file → Hand-ins table with the explanation → **Open the network** runs the circuit on the teacher's bench (`126`–`128`).
- Every path lesson runs on the built-in engine with no waiting.
