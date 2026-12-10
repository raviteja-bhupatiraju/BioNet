# Review round 3 (final): Teacher

Tree `BioNet-review3`, display 173, about 165 interactions, fresh profile. Screenshots: `.scratch/redesign/shots/review3-teacher/NNN-*.png`. Helper: a private script in my scratchpad (`teacher3_173/d.sh`).

What I did, as a 16-year-old with no book:
- Played all of Stage 5: 5.1, 5.2, 5.3, 5.4, **Pavlov's bell** and the new **Pattern detective**.
- Played **Remember the winner**, and **Calm the crowd** using only its hints.
- Played the **Open project** end to end ("Someone home": a knock that is remembered) and handed it in.
- Opened the hand-in as the teacher: Teacher view → Class → Hand-ins → Open the network → Run.
- Re-entered 4.1 to check R7 and R11, and read the final `docs/guide/teacher-guide.md` (the review tree's copy; the host copy is the old 15 Nov version).

## 1. Verdict

1. **The arc is now complete and it works.** Learning circuits work straight from the shelf. Pavlov passed on my first run with shelf links (`53`), and Pattern detective passed on my first run with Learn links, after a naive Excite try failed (`62`, `72`). A Learn link is dashed, says "Learn · starts weak", and shows its strength growing.
2. **The two capstones work.** Remember the winner joins a referee and a loop. My own project ("a knock is remembered") was checked by the app *for the behaviour I picked*. It handed in my design, not the circuit after my test, and the teacher saw everything: job, plan, pick, explanation, prediction with numbers, checks, and the network with its layout (`137`, `138`, `140`).
3. **Could a bright 16-year-old, alone and without the book, become someone who designs and explains their own creative networks with this? Yes**, for circuits built from excitation, inhibition, loops and Learn links. That covers reflexes, brakes, rhythms, referees, memories, switches and trained reflexes. The path makes them predict, build, measure ("12 /s" badges), explain and test a prediction, which is the habit of an expert.
4. **There is one must-fix dead end and four small must-fixes before students** (section 2). In guided builds such as 4.1, a link drawn with the wrong kind can become impossible to fix: no chip, Details greyed out, and the Inhibit tile gone (`150`, `153`, `155`). The Coach also calls a working memory "out of control" (`120`, `124`, `139`).
5. **A teacher can run the unit from the guide**, but needs four additions: a 9-period plan that includes Remember the winner and Stage 5's challenge, a one-page crib of each challenge's key move and number, the new measuring tools, and the checklist card.

## 2. Round-2 findings: status

| ID | Status | Evidence |
|---|---|---|
| R1 shelf Learn link learns | **Fixed.** Pavlov with shelf links (Excite food → drool, Learn bell → drool) passed on the first run, with no tuning. | `52`, `53` |
| R2 Learn looks and acts different | **Fixed.** The wire is dashed with a "learns" mark. The label reads "Learn · starts weak", and after a run it shows the strength growing; hover says "(it grew)". The chip and Details offer Excite / Inhibit / Learn. In 5.3 the together-link thickened and the random link thinned. Not done: an observe line with the strength number in 5.1 (the canvas shows it instead, which is enough). | `04`, `09`, `34c`, `35c`, `67` |
| R3 Stage 5 build step | **Fixed.** In 5.4 "Add a Learn link", the strip shows only Learn, and the dashed link drew on the first try. The guess then ran my link. | `41`, `42`, `44` |
| R4 project tests expertise | **Fixed**, and better than I asked. Plan it has a verifiable behaviour list. The build check tested "After a short cue … a neuron keeps firing to the end" on my own parts and said what was missing ("Nothing keeps firing to the end after the cue stops"). Rate badges ("333 /s") give the Test-a-prediction numbers, and Random spikes has **Starts at / Stops at**. | `105`, `106`, `110`–`120` |
| R5 Calm the crowd from hints | **Fixed.** Hint 1 failed: 18 a second, "fairly even gaps". Hint 2 failed at 24 a second. Hint 3 ("Input → brakes, try 1") passed at 7 a second, irregular. I never needed Show the answer. | `96`, `99`, `101` |
| R6 Remember lines | **Fixed.** Plain lines on every end card, and "You learned:" is in the past tense ("You joined a referee and memory loops into one circuit."). | `89`, `129` |
| R7 student chooses the link kind | **Partly fixed, with a new dead end.** The rule works: the goal changes to "This link should be a brake: click it and pick Inhibit", and the chip's Inhibit ticks it (`145`, `146`). But see **M1**. | `145`–`158` |
| R8 Hand-in clipped | **Fixed.** "Hand in my work" sits on its own line. | `89`, `130` |
| R9 "Learning speed" | **Fixed** (`docs_panel.rs:154`). The lesson controls and Details use the same name. | `13`, `46` |
| R10 unnamed student | **Fixed.** The Class tab shows "Me (no name yet)" with correct per-stage counts, and the guide tells teachers to ask for names on day 1. | `134` |
| R11 typing into a lesson box | **Fixed.** Typed values took on Enter in 5.1 (0.25), 5.2 (12), and 5.4 (0.6, 0.2). I could not re-reach 4.1's "Make it yours" because of M1; the fix (`update_while_editing(false)`) is the same widget. | `15`, `26`, `47`, `48` |
| T5 hand-in keeps the design | **Fixed.** The `network` in the file holds the loop at 2.5 nS (my passing design). `network_after_test` holds it at 1.5 nS (the change I tested). | hand-in JSON, `138` |
| T16 teacher details | **Fixed.** Breadcrumb window titles, the Class tab and hand-in rows ("3 of 3 passed · 5 of 5 answered"). | `134`, `137` |

## 3. Must-fix before students

### M1. A wrong-kind link in a guided build can be impossible to fix (canvas + shell, S). Blocking.

- **Evidence**, 4.1 "Add the referee":
  1. I drew Referee → Choice A with the default kind. The goal changed to "This link should be a brake: click it and pick Inhibit", and the chip opened, so I fixed it (`145`, `146`).
  2. I drew Referee → Choice C the same way and pressed Escape. Clicking the link again opens **Details with everything greyed out** (Excite / Inhibit / Learn, Delete) and **no chip** (`150`, `153`). Clicking the label, closing Details or zooming out did not help (`151`–`158`).
  3. The shelf strip under the card was gone, because the referee neuron was placed (DN4 rule). So the student cannot pick **Inhibit** before redrawing either.
  4. The only way out is Ctrl+Z, and redrawing still gives the default kind with no chip (`155`). A student is stuck at a step whose goal tells them to "click it".
- **Cause.**
  - `coach::chip_anchor` (`coach.rs:85–91`) returns `None` when the chip rectangle under the link's midpoint does not fit in the canvas. Referee → Choice C routes along the bottom edge.
  - `inspector::proj_ui` (`inspector.rs:578–584`) disables the whole link panel when `cx.lock` is set, including the kind switch that `lesson_filter_edit` (`lesson/edit.rs:132`) would accept for a `wrong_kind` link.
- **Fixes.**
  - (a) `chip_anchor`: clamp the chip into `canvas.shrink(8.0)`, flipping it above the link when there is no room below, instead of hiding it.
  - (b) `proj_ui`: keep the kind switch enabled when the link is in `run.wrong_kind`; pass a flag in `InspectorCtx`.
  - (c) DN4: hide the build strip only when **all** build goals are ticked, not when the parts are placed.
  - (d) Goal text, R7 (content/`lesson/text`): name the link, because two identical lines appeared (`148`). Use "The link from Referee to Choice C should be a brake: click it and pick Inhibit."
  - (e) Add a regression test: draw every guided link of 3.1, 3.3, 3.4, 4.1 and 4.4 with the wrong kind at 1440×900 and at 1180×800, then fix it through the chip or Details.
- **Owners:** canvas (a), shell (b, c), content (d).

### M2. The Coach calls a working memory "out of control" (canvas/coach + content, S)

- **Evidence.**
  - My project's memory passed the app's own behaviour check. The Coach then said "Someone home is firing out of control — Halve the excitatory links into it" (`120`, `124`), and the teacher saw the same message (`139`).
  - Remember the winner holds A at 301 a second (`86`), and 4.3's memory runs at about 250 a second.
  - `concepts.rs:60` tells the student that hundreds a second "usually means the network is out of control".
  - So a student who obeys the Coach breaks a correct design, and the lesson and the Coach contradict each other.
- **Fix now (S).** In `problems.rs` (~344), skip the runaway problem for a group whose self-loop is the reason it fires. Two ways to do it:
  - skip it while the current step's picked behaviour or goals pass, or
  - skip it when the group's only excitatory input after its inputs stop is its own loop.
  In that case show, at most, a neutral note: "A memory loop fires very fast here. Real memory cells fire slower: Go deeper."
- **Later (M, content/engine).** Retune the path's memory circuits (4.3, 4.4, Light switch, Remember the winner, project) to a calmer on-state, e.g. a loop plus a small brake group at about 30 to 80 a second, so the science and the Coach agree.

### M3. The combination capstone is hidden and optional (home/path + guide, S)

- **Evidence.**
  - Remember the winner is the 4th Stage 4 challenge, behind "+ 3 more challenges". It does not count in "Path 6/27" or the stage's "0 of 5 done" (`141`).
  - The guide lists it only "for fast pairs", although it says it is "the template for most projects" and the rubric's Design level 3 is "Combines two circuits from the path".
  - Pattern detective is likewise behind "+ 1 more".
- **Fix.**
  - In `tutorial/path.json`, put `c4_remember_the_winner` **first** among Stage 4's challenges, so it is the one shown and counted on the stage card. Referee becomes an extra, since 4.1 to 4.2 already teach it.
  - Keep Pavlov first in Stage 5.
  - Update the guide (M5).

### M4. "Test a prediction" has no fixed experiment run (content/shell, S)

- **Evidence.** The Test step has no "Run the experiment (4000 ms)" button, and the bar's Run free-runs past 6 s (`124`). The badge reads "over the last second", so a before/after comparison depends on when the student pressed Pause (`126`).
- **Fix.** Give `project_open` step `test` the same pinned **Run the experiment (4 s)** as `build_it`. After the run, show one neutral observe line per student group, e.g. "Someone home: 333 a second after it settles". Then the "number before / number after" that the prompt asks for comes from the same 4-second experiment.

### M5. Teacher guide: what a teacher still needs (content/docs, S)

The guide is clear on the unit rhythm, pairs, projector, grading, hand-ins and privacy, and I could run the unit from it. Four gaps would cost a teacher a lesson:

1. **The period plan doesn't fit Stage 5 and skips the capstone.** Period 7 packs 5.1 to 5.4 (36 min) plus the project brief into 45 minutes. Pavlov, Pattern detective and Remember the winner are not scheduled. Replace §1's table with a 9-period plan:

| Period | Lessons | Close |
|---|---|---|
| 1 | 1.1–1.3 | – |
| 2 | 1.4–1.5 | Challenge **Metronome** |
| 3 | 2.1–2.3 | – |
| 4 | 2.4–2.5 | Challenge **Domino 4** |
| 5 | 3.1–3.4 | **Calm the crowd** (homework or fast pairs) |
| 6 | 4.1–4.4 | – |
| 7 | Challenge **Remember the winner**, then 5.1–5.2 | – |
| 8 | 5.3–5.4 | Challenge **Pavlov's bell**; project brief, *My circuit does*, *Plan it* |
| 9 | Project build, test, explain | Gallery walk |

   Add: "With eight periods, set Remember the winner as homework after period 6."

2. **A one-page challenge crib** (new §4b, "When a pair is stuck"). For each path challenge, give the key move and the number the hints lead to. For example:
   - Calm the crowd: "100 brakes; Input → brakes about 1; brakes inhibit themselves."
   - Remember the winner: "a loop on each choice, about 2.5."
   - Pavlov: "food link about 25; the Learn link starts at 0.3."
   - Pattern detective: "a Learn link from each input; nothing else."
   - Referee: "10 referee cells."

   Today the teacher has to play every challenge to help a pair.

3. **The measuring and debugging tools**, in §5 and §3: the "12 /s" badges, **Starts at / Stops at** on Random spikes, and the **When your circuit doesn't work** card (four lines). The project's *Test a prediction* depends on them. The student guide has them (`student-guide.md:118–127`); the teacher guide doesn't.

4. **What "Open the network" opens.** Say that it is the design as it last passed, and that the changed circuit from *Test a prediction* is in the file too, so the teacher knows which one is on the projector.

## 4. Later (after students start)

- **L1. Pattern detective is rated Expert but solved by hint 1** (`72`): three Learn links, no tuning. The learning is all in "Explain it". Either rate it Hard, or make the design real: e.g. "the hum is too weak to train; choose how many listener cells or how strong the hum must be" (content, S–M).
- **L2. Wire routing in guided builds is spaghetti.** In 4.1 the three Referee links loop around the referee and along the canvas bottom, cross each other, and their "Click it, pick Inhibit" labels overlap "Excite · medium" (`148`, `156`). Ghost arrows point at the choice's *output* dot (`144`). Route lesson links on the near side and aim ghosts at the input dot (canvas, M).
- **L3. Wires are hard to click.** In Pattern detective it took 3 clicks to select A → listener among converging wires (`65`–`69`). Widen the hit area near the midpoint and prefer the wire under the label (canvas, S).
- **L4. The teacher can open only the design.** Add "Open the tested version" when `network_after_test` exists (home, S).
- **L5. Remember the winner's window is narrow.** A loop at 1.5 nS fails with "no spikes" (`85`); 2.5 to 3 passes. The result line could add "your loop is too weak to keep A going on its own" when A stops right at 500 ms (content/engine, S).
- **L6. Hand-in toast wording.** The toast names the full folder path (`130`). That is fine on Windows, but say "Documents › BioNet › Hand-ins" in student words (home, S).

## 5. The arc, judged as a teacher

| Goal | Where it is met now |
|---|---|
| First spike fast, never lost | Stages 1–2 (round 2), unchanged. In Stage 5 every guess ran the real circuit and every "Make it yours" passed in 1 or 2 tries with the hint numbers. |
| Understand in own words | Every lesson ends in an "In your own words" step with a model answer after Done. Every challenge ends in "Explain it". The project needs 3 course words. |
| Design own networks | 17 challenges, 2 of them combination/learning capstones. The project checks the picked behaviour on the student's own parts and says what is missing. |
| Explain and test them | The project's design sheet (plan → build → explain → predict with numbers → reflect) is the scientific method in miniature, and it all reaches the teacher. |
| A teacher can teach it | Period plan, projector mode, Misconceptions, Hand-ins with the design, a rubric. Needs M5. |

**Final answer to the owner's question.** A bright 16-year-old who works through the path alone, about 9 periods, will finish having designed, built, measured, tested and explained a circuit of their own. They will know why it works in words like spike, firing line, excite, inhibit, loop and Learn link. That is the owner's "expert by the end", at high-school level. They will not reach dendrites, ion channels or the maths; that is the Textbook track's job, and Go deeper leads there. Fix M1 to M5 first: M1 can stop a class cold in 4.1, and M2 teaches the wrong lesson at the moment of success.

## 6. What is now good and must not regress

- Learn links from the shelf learn within a run. They are dashed, labelled "starts weak", and show their strength growing (label, thickness, hover).
- Build → guess → run in every lesson, including 5.4's Learn link. A guess runs only after Lock in.
- Rate badges on free builds and the project, never in guided lessons, so they never answer a guess. Starts at / Stops at on inputs.
- The **When your circuit doesn't work** card from the Coach's place and every free build.
- Plan it's behaviour pick, and the check that tests it on the student's own parts and says what is missing.
- The hand-in holds the design plus the tested variant. The teacher sees the pick, every answer, the checks and the network with its layout.
- Calm the crowd's hint ladder ends in a pass without Show the answer.
- End cards: past-tense "You learned", plain "Remember", Hand in on its own line.
- "Me (no name yet)" in the Class tab.

## 7. Teaching state of the product (for the owner)

> BioNet now teaches. A 16-year-old with no book can go from "make one neuron fire" to designing, testing and explaining a small brain circuit of their own in about nine class periods, and every step has them build first, guess, run and say what happened in their own words. In this round I played the whole learning stage, both new capstone challenges and the open project as a student, then marked the project as a teacher. Learning circuits now work straight from the parts shelf, and students can see a link grow. Free builds show firing rates, so students can measure their own designs. The final project checks the behaviour the student promised, on their own circuit, and hands the teacher the design together with the student's plan, explanation and tested prediction. One bug can still strand a class: in lesson 4.1, a link drawn the wrong way sometimes cannot be switched to a brake (M1). The built-in Coach also calls a correct memory circuit "out of control", which contradicts the lesson (M2). Three small content changes make the "combine two circuits" capstone part of the main path and give teachers a 9-period plan and a stuck-pair crib (M3 to M5). These are all small fixes, about a day of work. With them done, I would put BioNet in front of a class.
