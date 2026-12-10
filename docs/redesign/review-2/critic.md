# Critic, review round 2: the fixed BioNet, driven as a 16-year-old

Tree `BioNet-review2`, display 171, fresh profile, 1440x900, plus passes at 1180x800 and 900x600 (light theme). About 115 interactions:
- lessons 1.1 (all of it), 1.2, 1.3 and 2.1 (build and guess steps);
- Walker from an empty bench, the Open project with a Tiring pair, then leaving and coming back to it;
- a coincidence build on the free bench, 1→1 on the free bench, Metronome at 900x600;
- Teacher view: PIN, Hand-ins, Open the network;
- Textbook track and Undo after a snap.

Screenshots are in `.scratch/redesign/shots/review2-critic/NN-*.png`, written below as `#NN`.

## 1. Verdict

1. Round 1's blockers are mostly gone:
   - Take-turns now builds and passes in Walker (about 13 interactions, `#52`) and in the Open project (`#66`), with no red toasts and a floor near −70 mV.
   - Ghosts are on screen, Next is no longer a dead button, and 1.1 is truly live.
2. The capstone now loses the student's work. Leave the Open project and press Continue:
   - every written answer (the design sheet) is wiped;
   - all parts are stacked on one spot (`#87`, `#90`);
   - the wiped state is then saved over the work file.

   This is new damage, introduced by F12.
3. Several screens still say one thing and show another:
   - 1.3 says "no two neurons fire at the same times" over a raster with visible vertical stripes (`#35b`).
   - 2.1 says "bumps up by less than one millivolt", but the bump is about 3 px tall (`#42b`).
   - "Make it yours" stays ticked at "28 times a second" while the neuron fires at about 60 (`#17`).
4. On guess steps the bar Run free-runs and shows the answer before Lock in (`#08`). Timed experiments on the free bench work only if you catch them inside a 2 s window, because Rewind still shows the wrong window (`#74`, `#78`).
5. Overall: Stages 1–3 are now credible for a student alone, and design is now possible. Fix N1 (data loss) before anyone hands in a project. Then fix N2–N6, and the goal is within reach.

## 2. Acceptance tests (critic/01-audit.md §5), compared with round 1

| # | Test | R1 | R2 | Evidence |
|---|---|---|---|---|
| 1 | First spike in ≤3 clicks and ≤60 s | PASS | **PASS** | Start, then one dial drag: the clock runs, the cell flashes, there are 16 spikes and the goal ticks with no Run (`#05`, `#06`). Caveat: card 1 still has 4 sentences before the action. |
| 2 | One next step | PARTIAL | **PARTIAL** | Fixed: Next is disabled until the ghost is filled (`#21`, `#22`). New: after the Metronome drop, and in Walker after the links, the accent sits on Run while Push is 0 pA, a run that must fail (`#105`, `#48`). The empty bench still offers 3 example links (`#68`). |
| 3 | No researcher dialogs | PASS | **PASS** | No dialog through Next, Home mid-lesson, Continue, Ctrl+N or Restart (`#26`, `#27`, `#83`). The only dialog (`#102`) came after I turned Lab tools on by mis-clicking at 1180, which D5 allows. |
| 4 | Guessing is safe | PASS | **PASS** | A wrong guess gets a kind, specific reply (`#11`). |
| 5 | One run control per context | PASS (caveat) | **PARTIAL** | On a guess step the bar Run free-runs before Lock in and reveals the sawtooth (`#08`). The card's "Run to see" captures. Two controls behave in two different ways. |
| 6 | Words before use | FAIL | **PARTIAL** | pA and mV are now introduced in 1.1, and rates read "39 times a second" (`#05`, `#11`). Still wrong: "bursts" (Walker goal, `#51`), "Mutual inhibition between adapting neurons…" (Walker end card, `#54`), key words "threshold"/"synapse" while the UI says firing line/link (`#67`), "Tiring pA" (`#88`), "Undid: Add lif" (`#106`), "−64.2 mV" in 2.1 (`#42`). |
| 7 | Student builds by lesson 3 | PARTIAL | **PASS** | 1.2 ghost on screen, drop ticks (`#21`, `#22`). 1.3 Random spikes plus a link dropped on the body, then build → guess → run (`#31`→`#35`). 2.1 the same (`#38`→`#42`). No zooming needed. |
| 8 | No silent failure, 1→1 | PASS | **PASS** | 2 Neurons + Coach push + Excite: Neuron 2 fires 1:1 (`#85`). |
| 9 | Take turns | PARTIAL / FAIL | **PASS** | Walker: 2 Tiring + Inhibit ×2 + Coach push ×2. The first run is lockstep, and the Coach line "a little less push (270 pA)" fixes it. Passes in about 4 min (`#47`→`#52`). The Open project passes with the same pair, set by dialling (`#64`→`#66`). No toasts. |
| 10 | Coincidence via plain search | PARTIAL | **PASS (caveats)** | Search "at a time" finds One spike only (`#69`). The second link shares the strength (15 nS each, `#72`). Together → fires (`#79`); 40 ms apart → quiet (`#82`). Caveats: Restart free-runs, so you must watch the 2 s window. Rewind labelled "0 ms" shows 400–480 ms, and history holds only about 20 s (`#74`, `#78`). Clicking a One spike draws a fake 0 mV "voltage" (`#80`). |
| 11 | One learning map | PARTIAL | **PARTIAL** | Window title = breadcrumb (`#05`), Path 1/27 = the stage counts (`#58`), parts are numbered per kind (`#70`). Still: challenge names repeat lesson names ("3.1 The knee-jerk" / "Knee-jerk", "4.1 The referee" / "Referee", "5.4 … (Pavlov's bell)" / "Pavlov's bell", `#44`, `#58`), and a challenge ends with "LESSON DONE" (`#54`). |
| 12 | Capstone is design | FAIL | **PARTIAL (new regression)** | A Tiring pair now passes (`#66`), Plan it exists (`#61`), and the Walker hand-in shows plain checks and the explanation in Teacher view (`#96`). But the check still only verifies "two linked neurons, one fires", not the student's stated behaviour. Reopening the project erases the answers and stacks the parts (`#87`, `#90`). The teacher's "Open the network" shows the circuit re-laid out and mirrored (`#97`). |

Score: 7 PASS, 5 PARTIAL, 0 FAIL (round 1: 5 PASS, 5 PARTIAL, 2 FAIL).

## 3. Round-1 findings F1–F20: are they fixed in the app?

| ID | Status | Evidence / what is left |
|---|---|---|
| F1 links into Tiring refused | **Fixed** | Walker and the project accept Inhibit links into Tiring neurons (`#48`, `#65`). |
| F2 dial → param_rejected toasts | **Fixed** | Dialling a new part in the project: no toast (`#64`). |
| F3 capstone counts only Neurons | **Fixed** (check still trivial, see N7) | Goal "Two neurons are linked (Neuron or Tiring neuron)" (`#62`, `#66`). |
| F4 ghosts off-screen | **Fixed** | 1.2, 1.3, 2.1 at 1440, and Metronome at 900x600: the ghost is in view on entry (`#21`, `#30`, `#38`, `#104`). |
| F5 dead accent Next | **Fixed** (new accent problem: N9) | Next is disabled until the drop (`#21`→`#22`). |
| F6 guesses spoiled / contradicted | **Partly** | Scope clears on guess steps; build comes before guess (`#07`, `#33`). The text still contradicts the screen in 1.3 (N4). The bar Run spoils (N2). |
| F7 cannot re-run from 0 | **Partly** | "Restart" is in the bar with no dialog (`#76`). It free-runs, though, and Rewind still shows the wrong window (`#74`, `#78`). |
| F8 take-turns defaults / −120 mV | **Fixed** | Lockstep at 300/300 is named by the Coach with a one-click fix; the floor is about −70 mV (`#50`→`#52`). |
| F9 machine check text, raw ids | **Mostly fixed** | "39 times a second", "uneven gaps", "Neuron A"/"Sender" everywhere (`#25`, `#35`, `#42`). Left: "Undid: Add lif" (`#106`), "−64.2 mV" (`#42`). |
| F10 units/terms before use | **Partly** | pA/mV glossed in 1.1. Left: the jargon listed under test 6. |
| F11 1.1 live promise false | **Fixed** (new latch bug: N5) | Live on entry, the dial acts at once (`#05`, `#06`, `#16`). |
| F12 challenge work lost on leaving | **Regressed** | Work comes back, but answers are erased, parts are stacked, and the erased state is saved (N1). |
| F13 Continue points wrong | **Fixed** | Continue reopens 1.2 at step 2 with Neuron B in place (`#26`, `#27`). After Walker was solved, it pointed at the next unfinished item (`#57`). |
| F14 naming collisions | **Mostly fixed** | Title and crumb are fixed, numbering is per kind. Left: challenge names that repeat lesson names, bench crumb "My network: My network" (`#68`). |
| F15 Details opens on add | **Fixed** | No auto-open in any build (`#22`, `#47`, `#71`). |
| F16 link kind persists | **Fixed** | Inhibit → Ctrl+N → Excite (`#83`). |
| F17 Voltage placeholder | **Fixed** | "Press Run to see the voltage here." (`#07`). |
| F18 guide hides task at 1180 | **Partly** | At 1180 the build-step goal "(Neuron or Tiring neuron)" is cut under the pinned controls (`#89`). At 1440 in Walker, "Go deeper" is half-covered (`#51`, `#52`). |
| F19 coincidence default strength | **Fixed** | Fan-in is shared, 15 nS each; together fires, apart quiet (`#72`, `#79`, `#82`). |
| F20 polish | **Partly** | ★ gone (`#43`), Markdown list gone (`#59`). Left: Textbook still reads "56 lessons need the full engine" on a machine with Julia (`#99`), the 1.3 rain is still 200 cells (`#31`), tooltips now sit on top of labels and the link chip (`#22`, `#32`, `#46`). |

## 4. The must-pass checks from the three response files

| Check | Result | Evidence |
|---|---|---|
| Critic 1: take turns designable (Walker, project, no red toasts, ≥ −85 mV) | **PASS** | `#52`, `#66`. Not re-done at 1180. |
| Critic 2: 1.1 live; step 2 plot empty until Run | **PASS (caveat)** | `#06`, `#07`. The bar Run spoils step 2 (`#08`). |
| Critic 3: build steps never lose the student | **PARTIAL** | Pass at 1440 and 900 (`#21`, `#31`, `#38`, `#104`). At 1180 the goal is clipped (`#89`). The accent is on a failing Run (`#105`). |
| Critic 4: screen and card agree in words | **FAIL** | 1.3 text vs stripes (`#35b`); 2.1 bump invisible (`#42b`); "Make it yours" number stale (`#17`). No `e-`, `.00` or `_` ids seen in 1.1–2.1. |
| Critic 5: coincidence from a blank bench | **PASS (caveats)** | `#69`→`#82`; see test 10. |
| Designer 1: live first spike, Pause shown, no capture | **PASS** | `#05`, `#06`. Slow-motion carry-over not tested. |
| Designer 2: build steps never hide the work (3 sizes); Details not on add; body drop | **PARTIAL** | Details and body drop pass (`#32`, `#39`). At 1180 the checklist is clipped (`#89`). |
| Designer 3: 2.1 cause and effect, bump ≥30 px | **FAIL** | The x-axis is 0–60 ms and names are Sender/Listener. The bump is about 3 px, because the Sender's trace forces the full −50…−70 range (`#42b`). "−64.2 mV" is a decimal. |
| Designer 4: design possible, no red toast | **PASS** | `#52`, `#66`. |
| Designer 5: one accent, and it is the real next action | **PARTIAL** | Light bench is cream (`#104`). The accent sits on Run at 0 pA (`#105`, `#48`). |
| Teacher 1: Walker from an empty bench + project | **PASS** | as above |
| Teacher 2: guesses match the screen (1.3, 2.1, 3.3, 4.3) | **FAIL** (1.3, 2.1); 3.3 and 4.3 not tested | `#35b`, `#42b` |
| Teacher 3: every build step without hunting (7 steps, 2 sizes) | **PARTIAL** | 1.2, 1.3 and 2.1 pass at 1440. 3.1, 4.1, Domino 4 and Calm the crowd were not tested. 1180 is clipped. |
| Teacher 4: 1.1 live, "Make it yours" ticks only while held | **FAIL (latch)** | The tick stays at 400 pA with the old "28 times a second" (`#17`). |
| Teacher 5: teacher round trip | **PARTIAL** | Walker hand-in: plain checks and explanation shown (`#96`), and "Open the network" runs and alternates (`#98`) but is mirrored (`#97`). A project reopened before hand-in sends empty answers (N1). Continue resumes at the step (`#27`). |

## 5. Findings, ranked by damage to the goal

**N1. Reopening the Open project (or a challenge) erases the written answers and piles the parts on one spot, then saves that.**
- Evidence:
  - Typed "My circuit does" and "Plan it", pressed Done, built and passed, went Home, then Continue.
  - Both neurons sat on the same spot, with double-drawn labels "338/300 pA" (`#87`, `#87b`, `#88`).
  - "Plan it" was empty (`#90`).
  - The work file `My networks/<profile>/.work/project_open.handin.json` now holds `"text": ""` for every answer and no positions.
- Cause:
  - `handin.rs:171` keeps only `doc` from `model_to_document` and drops the view, so there is no layout.
  - `restore_work` (`handin.rs:303`) restores parts, links and controls, never `steps[i].answer`/`draft_text`.
  - `tick` (`handin.rs:265`) then writes the emptied state back over the file.
- Same cause: the teacher's "Open the network" re-lays out and mirrors the student's circuit (`#97`).
- Hurts: the capstone, hand-ins, test 12 and the teacher. A student who takes two sessions loses the design sheet with no warning.
- Fix:
  - Store positions in the hand-in network (a `layout` map, or the view JSON next to `network`).
  - In `restore_work`, put back each Reflection step's text into `answer` and `draft_text`.
  - Skip the snapshot write on the frame of a restore.
  - Test: type answers, build, leave, Continue → answers and positions identical, and the file unchanged.
- Size: M. Lane: **home** (handin.rs), **engine** sign-off.

**N2. On a guess step the bar Run (and Space) free-runs before Lock in and shows the answer.**
- Evidence: 1.1 step 2, Run → full sawtooth on the Voltage plot while the three options are still unanswered (`#08`).
- Hurts: predict → observe → explain. Test 5: two run controls behave differently on one step.
- Fix: before Lock in on a guess step, disable bar Run and Space, with the tooltip "Lock in your guess first". After Lock in, they do the same as "Run to see". Edit `lesson/run.rs`, next to `on_live_step`.
- Size: S. Lane: **shell** (fix-live code).

**N3. 2.1's key evidence is invisible: the listener's bump is about 3 px tall.**
- Evidence: `#42`, `#42b`. The card says "bumps up by less than one millivolt", and the eye sees a flat line.
- Cause: the "<3 mV gets its own zoomed range" rule (fix-live D2) applies only when every trace in the plot is small. The Sender's spike forces −50…−70.
- Hurts: the first synapse lesson, which is the core idea of Stage 2.
- Fix: when a step's evidence is one neuron's voltage, draw that trace in its own zoomed band with the "zoomed in" tag, or plot only the evidence neuron on guess steps. File: `plots.rs`.
- Size: S. Lane: **shell** (plots, fix-live).

**N4. 1.3's explanation is contradicted by its own raster.**
- Evidence: "They scatter: no two neurons fire at the same times." The raster shows clear vertical stripes (`#35b`).
- Cause: `p1_3_random_rain/lesson.json:48` uses `FixedInDegree 100` from a 200-cell rain, so any two neurons share about 50% of their inputs.
- Hurts: a careful student, who learns that the card lies.
- Fix: make the rain 2000 cells with in-degree 100, scaling rate or weight to keep the mean at about 12 a second. Or reword to "They no longer march in step: each fires at its own moments, though some line up by chance". The shelf's Random spikes has 10 cells; make the two consistent.
- Size: S. Lane: **content**.

**N5. "Make it yours" latches: the tick and its number stay after the dial leaves the range.**
- Evidence: ticked at 245 pA ("we measured 28 times a second"). At 400 pA the neuron fires about 60 a second and the card still says 28 with a green tick (`#16`, `#17`).
- Hurts: the student who keeps playing learns the wrong number. This is also Teacher must-pass 4.
- Fix: while the live run continues, show the current measured value and untick when it leaves the range. Or freeze it as "You did it at 245 pA: 28 a second", and mark later values as such. File: `lesson/live.rs`.
- Size: S. Lane: **engine**.

**N6. Timed experiments on the free bench still depend on luck: Restart free-runs and Rewind lies.**
- Evidence:
  - Restart starts from 0 and keeps running (`#76`, `#77`).
  - With the 10 ms One spikes, the result is visible only in the 2 s window during the first 2 s (`#79`, `#82`).
  - Rewind dragged to "0 ms" shows 400–480 ms with "No spikes in this time window" (`#74`).
  - After about 30 s the history starts at 12.6 s, so 0 ms cannot be reached (`#78`).
- Hurts: every timed design (coincidence, light switch, One spike) in a free build and in the project.
- Fix:
  - When the network has timed parts (One spike, Steady beat with a phase), Restart runs from 0 to the last event + 300 ms, then pauses with the Scope fitted to that span.
  - Rewind shows [t, t+window]; when t is older than the history, the slider stops at the oldest step and says so.
- Size: M. Lane: **shell** (fix-live).

**N7. The capstone still checks nothing the student designed.**
- Evidence: the project goal is "two linked neurons, one fires" (`#62`). "Your circuit runs. Now explain it and test it like a scientist." accepts any circuit (`#66`).
- Hurts: test 12 ("the app verifies the behaviour").
- Fix: after "My circuit does", the student picks one behaviour from a menu (fires steadily / takes turns / one wins / remembers after the input stops / learns). Each maps to existing metric conditions (CV, alternation, rate ratio, persistent rate, weight change), and Build and test checks the chosen one.
- Size: M. Lanes: **content**, **engine**.

**N8. The canvas lies about inputs.**
- Evidence:
  - Hovering Random spikes says "Random spikes · cell 112 · click to see its voltage" (`#31`).
  - Clicking One spike 2 adds a flat yellow "voltage" at 0 mV and rescales the Voltage axis to 0…−60, squashing the real neuron's trace (`#80`).
- Hurts: anyone trying to read voltages. Inputs have no voltage.
- Fix: never probe input parts on click. Tooltip: "Random spikes · 200 sources · click to select". Files: canvas hit/tooltip and `plots.rs` probe.
- Size: S. Lane: **canvas**.

**N9. The accent goes to a Run that must fail.**
- Evidence: Metronome after the drop: Run is accent at Push 0 pA (`#105`). Walker after the links: the same at 0 pA (`#48`).
- Hurts: test 2. The student presses the accent, gets "Not yet", and only then finds the dial.
- Fix: when the structure goals pass but an input the check needs is zero, put the accent ring on the part's Push dial and show the Coach line "Give it a push". Run accent only once a run can pass the structure.
- Size: S. Lanes: **shell**, **canvas**.

**N10. Layout clipping at 1180, 1440 and 900.**
- Evidence:
  - 1180: the build-step goal "(Neuron or Tiring neuron)" is half under the pinned controls (`#89`).
  - 1440, Walker: "Go deeper" is overlapped by the pinned area (`#51`, `#52`).
  - 900: "Run the experiment (1200 ms)" overflows the card edge (`#105`).
  - The Coach line covers the link chip's Strength row (`#48`, `#49`), and the "Fixed:" toast covers the Coach text (`#49`, `#50`).
- Fix: the scroll area above the pinned block must end above it (no overlap). Wrap the card button text. Lift the chip above the Coach line. Show the toast above the Coach.
- Size: S. Lane: **shell**.

**N11. Words still leaking.**
- "A neuron fires in bursts" (Walker goal; "burst" is never taught) (`#51`).
- Walker end card: "Mutual inhibition between adapting neurons makes alternating bursts" (`#54`).
- Project key words "threshold", "synapse" while the UI says firing line and link (`#67`).
- "Tiring pA" in Details (`#88`); "Undid: Add lif" (`#106`); "−64.2 mV" (`#42`); "LESSON DONE" on a challenge (`#54`).
- 1.2 "IN THIS STEP: Push = 250 pA / Push = 350 pA" does not say which neuron is which (`#23`).
- Bench crumb "My network: My network" (`#68`).
- Challenge names repeat lesson names (Knee-jerk, Referee, Pavlov's bell).
- Fix:
  - Walker: "Each neuron fires in groups of spikes"; end card "Two tiring neurons that brake each other take turns".
  - Key words follow the UI words; undo text uses shelf names; "Neuron A push = 250 pA".
  - Rename the challenges ("Kick test", "Pick one", "Ring for dinner").
- Size: S. Lane: **content** (words), **canvas** (undo label).

**N12. The Textbook track still says "56 lessons need the full engine: they open as reading", on a machine where Julia is installed and launched (`#99`).**
- Cause: `home/mod.rs:422` counts against the current engine (built-in, used by the path), not against whether the full engine is available.
- Hurts: the teacher who opens the Textbook track.
- Fix: count against availability, and switch engine when a Textbook lesson opens.
- Size: S. Lane: **shell**.

**N13. Smaller ones.**
- Tooltips sit on the part's name label and on the open link chip (`#22`, `#32`, `#46`). Fix: offset the tooltip or hide it while a chip is open (canvas).
- The link chip stays open into the next step (`#33`) (canvas).
- In free builds new cells are small at default zoom, and the Push dial overlaps the name (`#46`, `#63`). Fit on add, as lessons do (canvas).
- The Coach says "Neuron 1 gets no input → steady push" right after a Neuron is dropped in a coincidence build, before the student has linked the One spikes (`#71`). Wait until the student stops editing (canvas/engine).
- After resizing from 900x600 back to 1440x900, the Scope stays in its one-card tab mode (`#107`) (shell).
- Pressing Undo after a snap works (`#106`), but its toast uses the raw id (in N11).

## 6. Good now, must not regress

- **Live first spike**: Start, one dial drag, the cell flashes, the goal ticks with no Run, Pause is shown (`#05`, `#06`).
- **Guess steps open clean**, and build comes before guess in 1.3 and 2.1 (`#07`, `#33`, `#40`).
- **Ghosts in view and fit after the drop**, at 1440 and 900 (`#21`, `#22`, `#30`, `#104`).
- **Next disabled until the build is done.**
- **A link dropped on the body connects** (`#32`, `#39`).
- **Details opens only on a click.** The link kind resets on New (`#83`).
- **Result lines in words**: "39 times a second", "uneven gaps", "no spikes", with lesson labels everywhere (`#11`, `#25`, `#35`).
- **Take-turns is designable from shelf defaults**, with a Coach that names lockstep and fixes it in one click (`#50`→`#52`). Inhibit is bounded near −70 mV.
- **Fan-in-shared default strength**: coincidence works from defaults (`#72`, `#79`, `#82`).
- **Continue resumes the right lesson at the right step** (`#27`).
- **Walker hand-in → Teacher view**: plain checks, the student's explanation, and Open the network runs their circuit (`#96`, `#98`).
- **Zero learner dialogs**, Space typed in an Explain box does not run (`#19`), light bench is cream (`#104`), per-kind part names (`#70`), window title = breadcrumb.

## 7. Process note

The scratchpad is shared between reviewers. My first helper script was overwritten by another reviewer's `d.sh`, which targets display 173, so four of my early inputs went to the Teacher's display 173:
- a click at (494,250) and a move+click at (490,252), on what was Start on Home;
- a drag (488,250)→(490,251);
- a click at (278,390), which was the Challenges tab.

I switched to private scripts in `scratchpad/critic171/`. The Teacher should know their session saw these inputs.
