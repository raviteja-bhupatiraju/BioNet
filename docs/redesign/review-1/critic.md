# Critic, review round 1: the redesigned BioNet, driven as a 16-year-old

Tree `BioNet-review1`, display 171, fresh profile, 1440x900 (plus one pass at 1180x800). About 110 real interactions: Home, lessons 1.1 (all of it), 1.2, 1.3 (build steps), a blank-bench take-turns build, a 1→1 build, a coincidence build, Doorbell, Walker, the Open project, Lab tools, Textbook track and Challenges. Screenshots: `.scratch/redesign/shots/review1-critic/NN-*.png` (written below as `#NN`).

## 1. Verdict

1. The first ten minutes now work. Home → first spike plus voltage trace takes 3 interactions. No dialog appears, wrong guesses cost nothing, and the end card is calm. This part is a real leap from round 0.
2. The build-it-yourself promise breaks where it matters most. The take-turns circuit, which is the path's signature design, **cannot be built** in the Walker challenge or in the Open project, because links into a Tiring neuron are refused (`#86`, `#92`). The capstone check also only counts plain Neurons.
3. Build steps send students to ghost outlines that are **off-screen**. The accent "Next" does nothing, and parts the student drops vanish from view (`#17`, `#19`, `#27`, `#36`).
4. On the free bench a learner **cannot re-run from 0 ms**, so any timed experiment (coincidence, One spike) cannot be checked without Lab tools and a researcher dialog (`#57`, `#67`).
5. Overall: Stage 1 is close to the goal. "Ends up designing their own networks" is blocked by about five concrete bugs, all S/M size. Fix F1–F7 and this becomes credible.

## 2. Acceptance tests (critic/01-audit.md §5)

| # | Test | Result | Evidence |
|---|---|---|---|
| 1 | First spike ≤3 clicks, ≤60 s | **PASS** | Start → drag Push → "Run the experiment" = 3 interactions, about 20 s for a human (`#01`→`#04`). No name modal. Caveats: card 1 has 3 short sentences. "Turn the Push dial up slowly until something happens": nothing happens until Run (`#03`). Before the run the voltage panel says "Zoom in until you see individual neurons…" for a single cell (`#02`). |
| 2 | One dominant next step | **PARTIAL** | 10 screens sampled; 7 are clear. Failures: 1.2 step 1, where the accent **Next is a dead button** and the real task is an invisible ghost (`#27`). The empty bench has no accent at all, plus three overlapping example links ("Look at examples", "Load demo network", "Browse examples…") (`#40`). 1.1 step 5: "The goal ticks when it does" invites live play that never happens (`#12`). |
| 3 | No researcher dialogs | **PASS** | Next lesson, Restart lesson (⋯), Space, Ctrl+N twice, Home mid-lesson, opening challenges: zero dialogs (`#16`, `#26`, `#49`). The "Keep this recording…" dialog appears only with Lab tools on (`#67`), as D5 allows. I did not open an Explore example. |
| 4 | Guessing is safe | **PASS** | Wrong on purpose in 1.1, 1.2 and 1.3. The feedback is kind and specific ("Not quite. Flat would mean nothing builds up…", `#07`, `#22`). There are no stars anywhere. |
| 5 | One run control per context | **PASS (caveat)** | Bar Run, Space and the card button all run the same capture (`#09`). The only callout ("Draw this link") agrees with the card (`#37`). Caveat: because bar Run = capture, live goals (1.1 `make_it_yours`) can never tick live (`#12`). |
| 6 | Words before use | **FAIL** | pA on card 1 (`#02`), Hz first seen as "measured 39.00 Hz" (`#07`), nS on the link chip (`#38`). Chips "Standard synapse" and "Learning synapse (spike timing)" (`#36`, `#84`). Tooltip "Input: current (i_syn)" (`#19`). "measured 4.143e-16" (`#31`). |
| 7 | Student builds by lesson 3 | **PARTIAL** | The student adds Neuron B (1.2) and Random spikes plus a link (1.3), and behaviour checks pass (`#39`). But both ghosts were off-screen. I needed 13 wheel clicks of zoom-out in 1.2 and 8 in 1.3 to see what I had built, and no text told me to (`#17`→`#19`, `#36`→`#37`). |
| 8 | No silent failure, 1→1 | **PASS** | 2 Neurons + Coach push + Excite link → Neuron 2 fires 1:1 (`#52`). Excite/Inhibit is one switch, a new neuron is one clickable cell. Nits: Strength is in nS into a Neuron but "−3600 pA" into a Tiring neuron (`#44`), and the chip shows "3600" while Details shows "−3600". |
| 9 | Take turns, blank bench, ≤10 min, lesson names only | **PARTIAL on the free bench / FAIL in lessons** | Free bench: 2 Tiring neurons + Coach push ×2 + Inhibit ×2 gives **lockstep firing** (`#45`). Push 400/300 gives **one wins forever** (`#47`). Only after copying lesson 3.4's 400/380 did they alternate (`#48`, about 3.5 min, 14 interactions). The Coach said nothing at any point. The Walker challenge (literally this test) and the Open project **refuse the links** (`#92`, `#86`). |
| 10 | Coincidence via "One spike" search | **PARTIAL** | "one spike" → One spike is the only and first result (`#53`). But the experiment cannot be run in learner mode. One spike fires at 10 ms, the free run passes it immediately, and Rewind view to 0 ms still shows 1900–1980 ms (`#57`, `#58`). Editing "When" does not reset time (`#63`, `#64`). Only Lab tools → Timed run → researcher dialog worked (`#67`→`#69`). Even then, default link strength (25 nS each, fan-in not recomputed for the second link) makes **each input fire the neuron alone** (`#69`, `#70`). Doorbell (a challenge) gives a runnable version, but its feedback is generic (`#76`). |
| 11 | One learning map | **PARTIAL** | Worlds, stars and XP are gone. But Path "1.1 Make it fire" and Textbook "1.1 The neuron and its all-or-none spike" share a number (`#72`). The window title reads "Lesson 1 · <title>" for every path lesson and challenge (`#16`, `#74`). The project breadcrumb is "Lesson 1 › Your own network" (`#80`). Continue points at the last-opened item (1.3, later Walker) while the path's ● marker sits on 1.2 (`#79`, `#94`). |
| 12 | Capstone is design | **FAIL (as built)** | The brief, the design-sheet reflections and "Hand in my work" exist (`#80`, `#83`, `#89`). But the check needs two linked **plain Neurons** (`project_open/lesson.json` step `build_it`: `path_exists` lif→lif, `pop_any` lif), links into Tiring neurons are refused, and turning a Push dial raises 4 red "engine reported a problem: unknown population p1 (param_rejected)" toasts (`#86`). I did not open Teacher view. |

## 3. Findings, ranked by damage to the goal

**F1. Take-turns cannot be built in lessons: links into a Tiring neuron are refused.**
- Evidence: Walker `#92`, Open project `#86`. The toasts read "Used Current synapse: the checked synapse does not fit this input" and then "That part is not needed in this lesson".
- Cause: `crates/bionet-app/src/snap.rs:17` `engine_pairs` forces `exp_curr` into any non-`lif` target (the Julia pairing rule). `c3_walker` and `project_open` allow only `exp_cond`/`exp_cond_stdp`, so `lesson/edit.rs:14` refuses the link.
- Inconsistency: lesson 3.4 itself uses `exp_cond`→`adaptive_lif`, which bionet-ref runs (engine log). The content tests pass only because they play `solution_network`, never the canvas path.
- Hurts: the expert goal. The signature design is unbuildable in its own challenge and in the capstone.
- Fix: when the run engine is built-in (always for path lessons), let `engine_pairs` accept `exp_cond`/`exp_cond_stdp` into `adaptive_lif`. Add a test that builds Walker through `add_link` (the canvas path) and grades it.
- Size: S. Lanes: **canvas** (snap), **engine** (test).

**F2. Turning a Push dial in a free-build step throws engine errors.**
- Evidence: `#86`, 4 red toasts: "The engine reported a problem: unknown population p1 (code param_rejected)".
- Cause: a live `SetParam` is sent for student-added pops that the running engine does not know yet.
- Hurts: everyone in challenges and the project. Red errors at the capstone read as "I broke it".
- Fix: for pops missing from the built network, mark the model stale (rebuild on next Run) instead of sending a live param. Never toast engine protocol errors to learners.
- Size: S. Lane: **engine**.

**F3. The capstone check only counts plain Neurons.**
- Evidence: `tutorial/path/project_open/lesson.json`, step `build_it`, `extra_conditions` (`path_exists` lif→lif, `spike_count` `pop_any` lif).
- Hurts: any student whose design uses Tiring neurons (take turns, rhythm), which is exactly what Stage 3 teaches.
- Fix: accept any neuron component (`lif` or `adaptive_lif`). The engine lane may need the matcher to take a list (`{"component_any": [...]}`).
- Size: S. Lanes: **content**, **engine** (matcher).

**F4. Ghost slots and freshly built parts land off-screen.**
- Evidence:
  - 1.2: Neuron B snaps to layout (0, 160) while the view is zoomed onto neuron A's big cell. Nothing visible changes (`#17`), and it appears only after 13 wheel clicks (`#19`).
  - 1.3: the rain group and the dashed arrow start are off the left edge (`#36`).
  - Restart resets the zoom, so it happens again (`#26`).
- Hurts: the first-hour builder. "Drop the part onto its dashed outline" points at nothing.
- Fix: on entering any step with `build`, and after each ghost is filled, run "Fit everything" over lesson parts plus ghosts (the View menu already has it). Also scale `layout` spacing to the cell drawing in path lessons.
- Size: S. Lanes: **engine** (`lesson/ghost.rs` trigger), **canvas** (fit).

**F5. The accent Next is a dead button on build steps.**
- Evidence: `#16`, `#27`. Next is enabled and accent-coloured before "Add the Neuron B" is done. Clicking it does nothing and says nothing.
- Hurts: the first hour. The one dominant action on the screen is a no-op (test 2).
- Fix: give Next no accent and no action until the build goals tick. When it is clicked early, show "Add Neuron B first" next to it. Move the accent to the shelf tile that is needed.
- Size: S. Lanes: **shell** (button), **engine** (goal state).

**F6. Prediction steps are spoiled or contradicted by their own run.**
- Evidence:
  - 1.1 step 2 asks "what does the line do between two spikes?" while step 1's sawtooth is still on the Voltage plot (`#05`).
  - 1.3 step 2's "Run to see" shows **0 Hz, no spikes**, because the rain is built only in step 3. The text then says "They scatter: each neuron fires at its own moments" (`#34`). The data says "None will fire", which was a wrong option.
- Hurts: predict→observe→explain, the core of the pedagogy.
- Fix: clear the Scope when a prediction step opens (shell). In 1.3, the prediction run must contain the rain: either build before predicting, or give the run a step-local network with the rain (content; engine if a step-local override is missing).
- Size: M. Lanes: **content**, **shell**.

**F7. A learner cannot re-run from 0 ms on the free bench.**
- Evidence:
  - The learner menus (`menubar.rs:251` `learner_row`) have no reset or restart, and the bench bar has none either.
  - Editing a part does not reset time (`#63`, `#64`).
  - Rewind view to "0 ms" keeps showing 1900–1980 ms with "No spikes in this time window" (`#57`, `#58`).
  - Only Lab tools → Timed run, with the "Keep this recording…" dialog, reaches t = 0 (`#67`, `#69`).
- Hurts: every timed design (One spike, coincidence, light switch) on the free bench and in the Open project.
- Fix: add "⟲ Restart" (t = 0, no dialog) to the learner bench bar next to Run. Fix Rewind so it shows the window it names, or hide it past the history buffer.
- Size: M. Lane: **shell**.

**F8. Take-turns on the free bench fails silently, and the brake is unphysical.**
- Evidence:
  - Coach default pushes 300/300 give lockstep firing (`#45`). 400/300 gives one winner forever (`#47`). The Coach is silent in both cases.
  - The Inhibit link into a Tiring neuron is a −3600 pA current, which drives V to −120 mV (`#48` axis).
- Hurts: test 9, and a teacher who sees −120 mV.
- Fix: after F1, make new links into `adaptive_lif` `exp_cond` with `e_rev −80` (bounded at −80 mV, same as lesson 3.4). Add Coach problems: "These two brake each other but fire in lockstep: make one push a little stronger" and "One neuron never fires: give it more push or more tiring".
- Size: M. Lanes: **canvas**, **engine** (calibration test).

**F9. Check texts are still machine output, and raw ids are back.**
- Evidence:
  - "Each neuron fires about 39 times a second — measured **780.00 spikes**" and "gaps are all the same — measured **4.143e-16**" (`#31`).
  - "measured 16.00 spikes" (`#04`).
  - Prediction checks with no `say`: "How often neuron_a fires, in times per second (from 200 to 1200 ms)" (`#21`) and "How often cells fires…" (`#33`).
  - Canvas, Scope and Details show `neuron_a`, `neuron_b`, `cells`, `rain`, `button_a` although the lessons declare labels such as "Neuron A" (`#16`, `#74`; `p1_2…/lesson.json` `labels`).
- Hurts: the first hour (P10 from round 0 is only half fixed).
- Fix: in `text.rs`, format the measured value per metric: counts as integers, rates as "39 a second", CV as "even" or "uneven". Show "measured …" only when it adds meaning. Use E6 labels for group names on the canvas, Scope legend, raster rows and Details name (canvas). Give prediction observes a `say` (content).
- Size: M. Lanes: **engine**, **canvas**, **content**.

**F10. Units and terms are used before they are explained.**
- Evidence: pA (`#02`), Hz (`#07`), nS (`#38`). Chips "Standard synapse", "Neuron (leaky integrate-and-fire)", "Learning synapse (spike timing)" (`#36`, `#84`). Port tooltip "Input: current (i_syn)" (`#19`).
- Fix: put a hover gloss on every unit ("pA: how hard the push is"). In "Parts you can use", use the shelf names (Neuron, Excite link…). Make port tooltips plain words only.
- Size: S. Lanes: **content** (glossary), **canvas** (chips, tooltip).

**F11. Lesson 1.1's live promise is false.**
- Evidence: "Turn the Push dial up slowly until something happens": nothing moves while the sim is stopped (`#03`). In "Make it yours", bar Run ran a 1000 ms capture at 0 pA and failed with a red ✗, and the dial was then dead (`#12`).
- Hurts: the first 2 minutes, and D10 as designed.
- Fix: on steps with `live`, make Run free-run and live-grade (the engine has `lesson/live.rs`). Otherwise change the card to "…then press Run".
- Size: S. Lanes: **engine**, **shell**.

**F12. Challenge work is lost on leaving.**
- Evidence: Walker reopened from Continue on an empty bench (`#95`), while its card says "Started · Hand in" (`#93`).
- Fix: restore `<My networks>/.work/<id>` on reopen.
- Size: M. Lanes: **home**, **engine**.

**F13. Continue points at the last thing opened, not the next lesson.**
- Evidence: after peeking at Walker, the hero says "Continue: Walker" (an unsolvable Hard challenge) while 1.2 is unfinished (`#94` vs `#79`).
- Fix: Continue = the lesson in progress, else the first not-done path lesson. Never a challenge the student only peeked at.
- Size: S. Lane: **home**.

**F14. Naming collisions.**
- Evidence: window title "Lesson 1 · …" for every path entry (`#16`, `#74`, `#80`). Project breadcrumb "Lesson 1 › Your own network" (`#80`). Path 1.1 vs Textbook 1.1 (`#72`). Group numbering is global ("One spike 1, One spike 2, Neuron 3", `#54`).
- Fix: title = breadcrumb ("Spark · 1.1 Make it fire"). Project crumb "Open project". Prefix Textbook numbers ("Ch 1.1"). Number parts per kind.
- Size: S. Lanes: **shell**, **home**, **canvas**.

**F15. Details auto-opens on every add.**
- Evidence: it shrinks the canvas by 340 px. My second drag (to x = 1100) landed on Details and was lost (`#41`). It also clips lesson parts (`#28`, `#77`).
- Fix: open Details only on an explicit click, not on add.
- Size: S. Lanes: **shell**, **canvas**.

**F16. The link kind silently persists across networks.**
- Evidence: Inhibit stayed selected after Ctrl+N (`#49`, `#50`), so the next link a student draws in a new network is a brake.
- Fix: reset to Excite on New, on lesson start and on example open.
- Size: S. Lane: **canvas**.

**F17. The Voltage placeholder is wrong for one-cell neurons.**
- Evidence: "Zoom in until you see individual neurons, then click one" before any run in every lesson (`#02`, `#16`, `#80`).
- Fix: pre-probe one-cell pops. Use the text "Press Run to see its voltage".
- Size: S. Lane: **shell** (`plots.rs:349`).

**F18. At 1180 px the guide hides the task.**
- Evidence: Walker's instruction is clipped behind Back/Next. The "Parts you can use" chips duplicate the shelf and push the goal out of view (`#95`). At 1440, check results sit below the fold under the shelf (`#39`, `#76`).
- Fix: drop the chips when the shelf is visible, and pin the step's goal text above the controls.
- Size: S. Lane: **shell**.

**F19. Coincidence feedback is generic.**
- Evidence: Doorbell with each button alone ringing the bell → "Not yet. Look at the empty circles…" (`#76`). The default strength guarantees this first failure.
- Fix: a Coach or check-specific hint: "One button alone rings the bell: make each link weaker". Also recompute fan-in strength for existing links when a second link joins the same target.
- Size: M. Lanes: **content**, **canvas**.

**F20. Polish.**
- Markdown "- " shown literally in the project card (`#80`). **content/shell**.
- ★ on every challenge card, echoing the retired stars (`#73`). **home**.
- "Hand in" on a never-opened Metronome card (`#73`, `#93`). **home**.
- 1.3's 200-cell rain swamps the raster, while the shelf's Random spikes has 10 cells (`#39`). **content**.
- Stuck tooltips drawn at the Scope's top-left ("Neuron 0", "Input: current (i_syn)", `#09`, `#19`). **canvas**.
- Textbook track says "The full engine is not running. 56 of 78 lessons open in reading mode" (`#71`). This may be the dn1 environment, but a student would read it as broken. **shell**.

## 4. What is now good and must not regress

- **Home**: one hero, one accent, "about 5 minutes · no science needed", no modal, and the name card appears after 1.1 (`#01`, `#29`). The path cards are clear.
- **First spike in 3 interactions**, with a cell that fills and flashes and a voltage sawtooth (`#04`).
- **Zero learner dialogs** through Next, Restart, Space, Ctrl+N and Home (`#16`, `#26`, `#49`).
- **Safe, specific wrong-guess feedback**, with no scores anywhere (`#07`, `#22`, `#34`).
- **End card** in the guide: You learned / Remember / Next lesson / Remix (`#15`).
- **Shelf** with 5 friendly parts and Excite/Inhibit/Learn. Search "one spike" gives One spike first (`#40`, `#53`).
- **Link chip** with the Excite | Inhibit switch and a plain "Inhibit is a brake" line (`#38`, `#44`).
- **Coach line with a one-click fix** ("gets no input → Give it a steady push") (`#41`, `#43`).
- **1 Neuron → 1 Neuron fires with defaults** (`#52`). A new neuron is one cell with a Push dial (`#50`).
- **Breadcrumb with stage names** ("Spark › 1.2 Louder means faster", "Connect › Challenge: Doorbell").
- **Lab tools as a labelled toggle** that brings back the research surfaces (Timed run, Setup, Sweep, Log, Problems) only on demand (`#66`).
- **Challenges as build puzzles** with plain goals and levels, and the **Open project with a design sheet and Hand in** (`#73`, `#83`, `#89`).
