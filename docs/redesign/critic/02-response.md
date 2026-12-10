# Critic, round 2: response to Designer and Teacher

My problem numbers (P1-P15) refer to `critic/01-audit.md`. D-Pn means the Designer's numbering, T§n the Teacher's sections. Every code claim below was checked in the source today; file:line references are given.

---

## Code facts both proposals depend on (verified)

These decide what is cheap and what is not. Read them before the two sections.

1. **Graded lesson runs use the live canvas model, but editing is locked in lessons.** `lesson/run.rs:562-577` (`begin_run`) calls `plan::apply_network`, which only writes params into pops and projections mapped from the lesson JSON (`lesson/plan.rs:233-251`), then `do_build()` builds the whole `self.model`. So a student-added group *would* be simulated. Its spikes would not be graded, because results are keyed through `inverse_map` (lesson ids only, `run.rs:182`). Editing is blocked in about 11 places: `construction.rs:50,65,240,524`, `app.rs:644,732,765,877,1185`, `palette.rs:562` ("Finish or leave the lesson…"), and `menubar.rs:282` (`locked_in_lesson`).
   → **"Pinned groups" is feasible (M, about half a day):** lift the locks, forbid deleting or renaming mapped pops, and keep conditions on pinned ids. Projection mapping is positional (`proj_map_of` zips spec order with `model.projs.keys()`, `plan.rs:255`), so student edits must never reorder or delete lesson projections.
2. **There are no structure checks and no "any group" checks in the checker.** `bionet-lesson/src/format.rs:297-356`: the step bodies are Narrative, Prediction, Manipulation, Challenge, Checkpoint and Reflection. `Condition` is a metric on a named `pop` (5 metrics, `format.rs:369`). `XCondition` (`ext.rs:319`) has Metric, Ratio, Difference and Reference, all by named pop or proj. Nothing reads topology. The detectors in `bionet-game-data/src/detect.rs` do read topology, but on a `SandboxSnapshot`, and `synfire_chain` returns false unless `sandbox_authored` (`detect.rs:221`). Only `first_action_potential` and `kaboom` run while `in_lesson` (`detect.rs:60-61`). `ei_balance` needs an E group of ≥ 50 and I/(E+I) between 0.10 and 0.35 (`detect.rs:280-285`).
   → **The Teacher's "checked by the existing lesson checker" (T§0, T§4.1) is only true for pinned-group puzzles.** Blank-canvas puzzles (P1-P3, P5 "blank", P11) need new code: a topology context in `check.rs`, new `XCondition` variants, and recording and naming spikes for student-created pops. That is L, not one day.
3. **Conditions are only evaluated inside a fixed-length capture.** `run.rs:745-776` (`update_live`) checks absolute windows during a "Run the experiment" capture. There is no condition on a free-running simulation and no sliding "last 1000 ms" window. The `UiTask` list (`format.rs:224-243`) has Run, Pause, Probe, SeeTrace, ZoomIn and Pan, but no "a spike happened".
   → **Teacher lesson 1.1 as written ("Run is continuous, no Run button; check spike_count ≥ 1; rate in the last 1000 ms") cannot be built on today's checker.** It needs a free-run condition evaluator (M).
4. **The built-in engine runs exactly 5 components:** `lif`, `poisson`, `exp_cond`, `exp_cond_stdp` and `adex`-as-simplification (`bionet-ref/src/builtin.rs`). Not included: izhikevich, regular_input, stim_step, single_spike, adaptive_lif, hh. The full engine "can take up to a minute" on first start, and "Run turns on when the engine is ready" (`splash.rs:205, 225`). On the built-in engine "the other components are greyed out, and many course lessons open in reading mode" (`splash.rs:216`).
   → Three of the Designer's 8 shelf tiles (Moody neuron, Steady beat, Push) and the Teacher's lessons 1.2 (HH), 3.4/P11 Walker (adaptive LIF), 3.5 and P6 Doorbell are **Julia-only**. "First spike in 60 s" is only true if lesson 1 runs on the built-in engine.
5. **Default links really are dead.** `model.rs:131` sets `FixedProb(0.1)`, weight 1 nS, delay 1.5 ms. `model.rs:94` makes a new neuron group 100 neurons and a new input group 50. Back-of-envelope with `exp_cond` (τ 5 ms, E 0 mV, C 250 pF): one 1 nS event lifts a LIF cell by about 1.3 mV, while threshold is 15 mV above rest. A 1→1 link needs about 15-20 nS for one spike to cause one spike. 50 Poisson inputs at 10 Hz, all-to-all at 1 nS, give about 2.5 nS of mean conductance, which is borderline. **No single weight can be right for both 1→1 and 100→100.** The default has to depend on the group sizes (see the decisions section).
6. **Toolbox search is a plain AND substring match with no ranking** (`palette.rs:551-554`). That is why "spike at" returned neuron models before "Single spike".
7. **The Teacher's numbers check out.** With R = τ/C = 80 MΩ, rheobase is 187.5 pA, the rate is 39 Hz at 300 pA and 21 Hz at 215 pA, the 20-30 Hz band is 213-253 pA, and the settling value is −53 mV at 150 pA. Lesson 1.3, step 7 ("size > 400" at 300 pA) is exactly at threshold at 400, so the condition must be strictly greater. Good work.

---

## Critic → Designer

### What it fixes
- **P6 (three systems, two names) and P15 (IDE chrome):** Home, Bench and Lab tools, one Path, and a 48 px bench bar. The menus drop from 77 to 22 entries. This is the right shape.
- **P5 (three run controls):** D-P0-5, "card Run and bar Run are the same action", plus a single accent. Fixed, *if* the overlay HUD really goes (D-P0-4 drops `hud.rs`). The step-6 contradiction (#18) came from the HUD and the card speaking at once.
- **P8 (voltage hidden behind zoom):** D-P0-9, probe at any zoom plus auto-probe. Cheap and high-value.
- **P12 (Learn locks Sandbox):** "Never lock the shelf in a lesson" plus "Remix this". This is the right bridge.
- **P13 (parts discovery):** 8 tiles plus "More parts (68)".
- **P4 (save dialogs):** autosave into My networks, and "Save results too" only in Lab tools. Fixed for the File-menu routes. The proposal does **not** list the lesson-navigation and restart routes. `docs/usability/2026-11-17-intuitiveness-review.md` §3 put the preservation guard on "Explicit lesson leave, restart, tutorial navigation and game lesson launch", and the "Keep this recording before restarting?" prompt fires on Space mid-lesson (#15). Every one of those call sites must be bypassed for non-Lab-tools users. Name them in the spec.
- **P11 (game noise):** toasts off during lessons; XP and badges moved to Profile.
- **P10, P14:** the vocabulary table and Details showing "What matters".

### What it does not fix, or makes worse
1. **P1 and P2 are not fixed by the shell. The Path is still the old course.** §1 says "One path of 8 chapters", which is units 0-7 under a new name. D-P0-1 reads "the tutorial manifest", so it is the book order again. A student opening Home > Path still meets Ohm's law, cables and the Hines algorithm before wiring a circuit. The shell must be built for the Teacher's Stages, not the 8 units (see Conflicts).
2. **Stars are kept (§1, "1-3 stars on path nodes").** Stars today are computed from prediction correctness ("Scientist: get 2 of 2 predictions right"), and that is exactly P3. Keeping stars without redefining what earns them keeps the punishment. Either drop them (the Teacher's position, and mine) or define them as done / solved challenge / explained, never as guesses being right.
3. **"Defaults that fire" (D-P0-7) gives no rule, only a wish** ("Exact value is the Teacher's / engine owner's call"). From fact 5, one constant cannot work for every group size. An implementer will pick a number like 4 nS, which will still fail 1→1 and will blow up E→E recurrence at 100→100. Write the rule into the spec (see Non-negotiables, item 4).
4. **Hiding the engine pill (§7 "hidden; shows only on failure")** combined with Julia-only shelf tiles means a student on the built-in engine sees greyed tiles and lessons opening "in reading mode" with no explanation. Either the 8 tiles must all run on the built-in engine (they don't: fact 4), or the pill stays as a quiet "Starting simulator… 40 s" until it's ready.
5. **Lab tools behind "⋯" (D-P1-3) is too hidden.** Students doing the Textbook track (Units 6-7 instruments, f-I curves, sweeps) and every teacher demoing a sweep need it. "Chapter 6 lessons turn Lab tools on themselves" only covers the lesson route, not free exploration. I want a labelled toggle in the bench bar ("Lab tools" with a switch) when the window is ≥ 1180 px, and in ⋯ below that. It must also be discoverable from Help search and F1.
6. **The "Moody neuron" (Izhikevich) on the 8-tile shelf is the wrong choice.** It is Julia-only, its four magic parameters (a, b, c, d) have no plain meaning, and no Stage-1-3 lesson uses it. The Teacher's puzzles need **a tiring neuron** (adaptation, for Walker / take turns) and **a timed input** (single spike or a burst at chosen times, for Doorbell / coincidence). My own two failed tasks (#56-57, #69) needed exactly those two parts. The shelf must be derived from the puzzles, not from the gallery.
7. **The Designer's lesson 1 (10 neurons, 300 pA pre-wired, "Press Run") and the Teacher's lesson 1.1 (one big neuron, dial from 0, auto-run) are different lessons.** See Conflicts.
8. **The canvas still draws a "group of N dots".** D-P0-9 and D-P1-7 help, but P8 also said that a one-neuron group is a tiny dot in a big empty box (#29, #49). A one-neuron group must be drawn as a single large neuron (the Teacher's 1.1 asks for exactly this: "drawn large in the centre, labelled Neuron"). It isn't in the build list. Add it (S-M, `paint.rs` / `lod.rs`).
9. **Silent link failure isn't covered by the Coach.** D-P0-8 moves the Problems panel but adds no new problems. It needs at least: "this link connects 1 → 1 at 10%: it probably has no synapse [Connect all]" and "the target never fired; this link is too weak [Make stronger]". Without these, P7 survives the redesign.
10. **The 900 px rail:** opening the guide "as overlay over canvas" at 900 px covers the canvas object the step's callout points at. Rule: when the guide is open as an overlay, a callout target that falls under it auto-pans into view. (You asked me to break it; that's the break.)
11. **"One accent" breaks on result steps.** After Lock in, the card shows Run (accent) while the Coach shows "[Give it a push]" (a fix button). If the fix button also gets the accent, there are two. Rule: Coach fix buttons are never accent-coloured during a lesson step that has its own action.

### Claims I doubt
- **"First spike in under 60 s, 3 actions":** that's 2 clicks (Start, Run) *if the engine is ready*. On a cold Windows machine the Julia engine needs up to about a minute (`splash.rs:205`), and Run stays disabled until then. Accept the claim only if lesson 1 always runs on `bionet-ref`, started at launch, with a hot switch to Julia later. Check whether the app can hold both; if it can't, lesson 1 forces the built-in engine and the engine changes on the first Julia-only lesson. Today, "use built-in" is sticky until restart (`splash.rs:220`), which must change.
- **"Removing the workspace switcher" is cheap (M):** there are 36 `Workspace::Learn` and 38 `Workspace::Research` references across `app.rs`, `dock.rs`, `menubar.rs`, `filemenu.rs`, `settings.rs`, `onboarding.rs`, `tutorial/mod.rs`, `research/` and the shot tests. Hiding the switcher is S. Re-deriving every behaviour from `lesson.is_some()` plus a Lab-tools flag is M-L. The shot tests (`shot.rs`, `polish_shots.rs`) will break in bulk; budget for that.
- **"P0 total ≈ one agent-day across 3-4 lanes":** no. Home (L) plus one bench (M) plus bench bar (M) plus guide column (M) plus vocabulary pass across six files (M) is 3-4 lane-days on their own, and every one of them touches `app.rs`, so merges will collide. A realistic one-day target is the subset in my top-10 list.
- **"Probe on group click"** conflicts with click-to-select for Details. Decide: one click = select the group *and* probe its neuron #0 (or the nearest neuron). Don't create a new probe pin on every click (pins accumulate today via `instruments::sync_pins`).

### Non-negotiables (Designer)
1. No save, preserve or restart-recording dialog ever appears for a profile without Lab tools. All routes, including lesson Next, Start over, Space mid-lesson, opening an example and New.
2. Exactly one instruction surface per step. The canvas HUD duplicate is removed, not restyled.
3. Lesson 1 produces a visible spike on the built-in engine within 60 s of a cold launch.
4. The shelf parts are exactly the parts the Stage 1-3 lessons and puzzles use, and a missing engine never greys out a core-path part.
5. Stars, if kept, never depend on a prediction being right.

---

## Critic → Teacher

### What it fixes
- **P1 (no building) and P2 (book order):** the five Stages plus 20 puzzles plus an open project with a rubric. This is the answer to the owner's question. It is the most important document of round 1.
- **P3 (punished guesses):** "Predictions never cost anything", stars and XP retired, wrong guesses fed into the review deck. Correct.
- **P9 (walls of text, units):** a 250-word cap per lesson, one new term per step, units in grey, results in words. The word-for-word 1.1-1.3 obey it.
- **P10 (machine checks):** "checkpoint conditions shown as plain sentences" ("Neuron A: 6 spikes, tallest +40 mV").
- **P11 (game noise):** detector achievements kept *only* because they check what was built. Right.
- **Teacher use:** a six-period plan, exit tickets, and CSV columns for challenges. Concrete and usable.

### What it does not fix, or creates
1. **The checker claims are overstated (fact 2).** Only pinned-group puzzles work with the existing conditions. P1 Metronome, P2, P3 (blank), P5 blank and P11 Walker (blank) need new code. **Make every Stage 1-3 puzzle pinned for the first release:** Metronome is a pinned `my_neuron` the student feeds, Domino is pinned `start` and `end` with a build zone between, and Walker is pinned `left` and `right` tiring neurons with the student adding the cross-inhibition. That moves the first release from L to M.
2. **Lesson 1.1 as written needs a free-run checker (fact 3).** Two options: (a) build a sliding-window condition on the free-running sim (M, but it pays off for every "turn the dial until…" step), or (b) rewrite 1.1 to use "Run" captures of 1000 ms after each dial change. I prefer (a). It's the more natural interaction, and Designer and Teacher both want direct manipulation. But it must be in the spec as a work item, not assumed.
3. **Julia dependence in the core path (fact 4):** 1.2 (HH, J), 3.4 and P11 Walker (J), 3.5 (J) and P6 Doorbell (J, timed inputs). Stage 1, lesson 2 needing Julia means a cold-start student hits "reading mode" in lesson 2. Fixes:
   - 1.2: keep HH (LIF can't honestly show spike height, since it resets), but ship it so it never blocks. Order the first Julia lesson after the engine has warmed up (start Julia in the background at launch), and show "Starting the realistic simulator…" in place of reading mode.
   - Doorbell: built-in is possible with `poisson` plus lesson `protocol` events that set rate at chosen times (`ProtocolEvent`, `ext.rs:100`) or a high-rate pulse. Rewrite it that way.
   - Walker: the built-in alternative (E→I→E loop) is a different lesson. Either add `adaptive_lif` to `bionet-ref` (S-M: one adaptation current, which pays for the whole "take turns" concept) or accept J. I recommend adding it to the built-in engine.
4. **24 lessons plus 20 puzzles in one day is not credible.** Every ADAPT entry means a new `lesson.json` with new steps, new conditions and numbers pinned on the engine. Teacher rule 7 even says "the implementer pins them on the engine", and `bionet-lessons-check` must pass. One day realistically delivers Stage 1 (5 lessons plus ★1) and Stage 2 (5 lessons plus ★2, pinned), engine-verified. Stages 3-5 should be specified, not built.
5. **Ordering inside Stage 2: 2.1 is the "first build task"**, but the shell must already allow editing in lessons (fact 1) and the link defaults must work (fact 5). That's a hard dependency on the Designer's P0-2 and P0-7. Put it in the spec's build order.
6. **Vocabulary drift between documents.** The Teacher uses "push", "brakes", "referee" and "firing line". The Designer uses "Calm link", "Push" and "Meter". Pick one set (below). "Firing line" vs the app's "Firing threshold" label also needs reconciling: the label and the lesson word must match on screen.
7. **The "Under the hood" code line is wrong as written.** 1.1 shows `v += push_effect; if v >= -50: spike(); v = -70`, but that omits the leak, which the very next lesson (1.3) says is the whole point. Use the real three-term update, or say "(leak comes in lesson 1.3)".
8. **Lesson 1.3 step 6** says "The answer is 187.5". The current slider steps by 5, so the student can't hit it; make sure the text says "between 185 and 190". The step passes on "push ≤ 200 and fires". Fine.
9. **Missing: how a student designs before the project.** Stages end in puzzles with a fixed goal. The jump from "solve a set goal with pinned parts" to "invent a circuit" (the project) is big. Add one **free design** prompt per stage from Stage 3 on ("Build anything that uses a brake; describe it in two sentences"), checked only by "it runs and some group fires", plus the teacher reading it. Cheap, and it rehearses the project.

### Claims I doubt
- "Every stage ends with a build challenge … checked by the existing lesson checker": false for blank canvases (fact 2).
- "About 24 lessons … roughly 3 hours": plausible for students. Not plausible to author in one day (point 4).
- P8 "detector `ei_balance`": it needs E ≥ 50 neurons and I/(E+I) between 0.10 and 0.35, and it doesn't run in lessons (fact 2). Use metric checks (`mean_rate`, `isi_cv`) on the pinned E group instead.
- P5 "detector `synfire_chain`": only runs if `sandbox_authored && !in_lesson`, and needs groups ≥ 10. Use `difference(first_spike_time)` along pinned groups instead.
- P16 and P17 "weight probe (`ProjProbes`)": these probe *lesson-declared* projections by id. A student-drawn STDP link has no id. Pin the plastic projection, or skip the weight check and test behaviour only (the bell alone fires after training).

### Non-negotiables (Teacher)
1. Predictions never affect reward, anywhere.
2. Every stage contains at least one task where the student adds parts and links themselves, with a behavioural check.
3. Stages 1-2 run entirely on the built-in engine, except 1.2 with a non-blocking fallback.
4. 250-word cap and one new term per step, enforced by a script (`bionet-tutorial-check` or a new lint), not by good intentions.
5. The capstone is design plus explanation, never "pick a model".

---

## Conflicts the coordinator must decide

| # | Conflict | Designer | Teacher | My ruling |
|---|---|---|---|---|
| C1 | What is "the Path"? | 8 chapters = today's units 0-7 | 5 Stages + project; the book course becomes the "Textbook track" | **Teacher.** Home > Path = Stages. The Textbook track is a second, collapsed list on the same Path screen. |
| C2 | Stars | Kept on path nodes | Retired | **Retire** from the main path. Progress = done / solved / explained. Old stars stay in the Textbook track only if they are recomputed without prediction correctness. |
| C3 | Game world art and names | World names as chapter subtitles; map look reused | Game layer retired | **Drop the world names** (two names per thing was P6). Keep the road-drawing look for the Stage path if it's cheap. |
| C4 | Lesson 1 | 10 neurons, push pre-wired at 300 pA, Press Run | 1 big neuron, dial from 0, continuous run | **Teacher's content, Designer's single-run rule:** 1 big neuron, dial from 0, auto-run. Requires the free-run checker (fact 3). If that can't be built today, use the Designer's version with *one* neuron. |
| C5 | Link names | Excite / Calm / Learn | "push or brake", inhibitory | **Excite / Inhibit / Learn**, with the plain gloss "(brake)" on first use. "Inhibition" is the word the lessons teach and the world uses; "Calm" would have to be untaught later. |
| C6 | Shelf contents | Neuron, Moody, Random, Steady beat, Push, Meter + links | Needs lif, poisson, timed input, tiring neuron, push | **Neuron, Tiring neuron, Random spikes, Timed spikes (single or burst at chosen ms), Push, Meter, plus Excite / Inhibit / Learn.** Moody goes into "More parts". |
| C7 | Where the Reference goes | Book drawer over Details | "Go deeper" panel, closed | Same thing; call it **"Go deeper"** (it isn't the book for main-path students). |
| C8 | Lab tools visibility | Behind ⋯ | (n/a; the Textbook track needs instruments) | **Labelled toggle in the bench bar at ≥ 1180 px.** |

---

## Decisions to write into the spec (both sides missed them)

- **Link default rule:** a new link created from the shelf uses `all-to-all` when either group has ≤ 10 neurons, otherwise `fixed probability 0.2`. Weight = W_fire / expected fan-in, where W_fire is the conductance that makes one presynaptic spike lift a default Neuron by about 20 mV (for 1→1 that's on the order of 15-20 nS; to be pinned on the engine). Inhibitory links use `e_rev = −80` and the same magnitude. Then the Coach flags "target never fired" and "expected synapses < 1".
- **New neuron group size:** 1 from the shelf ("Neuron"), drawn as one big cell. "Neuron group" with a count control is a second tile or a Details field.
- **Engine policy:** `bionet-ref` serves lesson 1 at once, and Julia warms up in the background. Lessons declare `engine`; a J lesson shows "Starting the realistic simulator (about 30 s)" rather than reading mode.

---

## Top 10 changes for about one day of agent time, ranked by movement toward the goal

1. **Kill learner-facing save, preserve and restart dialogs on every route** (lesson Next, Start over, Space mid-lesson, example open, New) unless Lab tools is on; autosave instead. *S-M, `filemenu.rs`, `lesson/run.rs`, the guard call sites from the 11-17 review.* (P4)
2. **Unlock editing in lessons with pinned groups:** lift the 11 locks (fact 1), protect mapped pops and projections from delete or rename, and keep grading on pinned ids. *M, `construction.rs`, `app.rs`, `palette.rs`, `menubar.rs`, `lesson/plan.rs`.* (P1, P12) This unblocks every build puzzle.
3. **Link and group defaults that work, plus two new Coach problems** (1→1 at p < 1; target never fired → [Make stronger]), and a one-control Excite/Inhibit choice on the wire. *S-M, `model.rs:94,131`, `problems.rs`, `inspector.rs`.* (P7)
4. **Remove the stars-for-correct-guesses rule and the in-lesson toasts and badges.** Completion = steps done. *S, `game/` score and strip, `celebrate.rs`.* (P3, P11)
5. **One instruction surface and one Run:** delete the canvas HUD duplicate, make the bar Run trigger the step's capture, and open lessons on the step card, not the reading. *S-M, `lesson/hud.rs`, `lesson/panel.rs`, `transport.rs`.* (P5, P9)
6. **Author Stage 1 (lessons 1.1-1.5) and Stage 2 (2.1-2.5) plus puzzles ★1 Metronome and ★2 Doorbell/Domino as pinned-group lessons on the built-in engine**, engine-verified, ≤ 250 words each. Put them as the main Path; the old course becomes the Textbook track list. *L, content plus `tutorial.json` / a new path manifest.* (P1, P2)
7. **Probe at any zoom, auto-probe neuron #0, and draw a one-neuron group as one large cell.** *S-M, `canvas.rs`, `hit.rs`, `instruments/mod.rs`, `paint.rs`.* (P8)
8. **Home screen v1:** hero "Make your first neuron fire" → lesson 1.1. Below it, the Path (Stages, then the Textbook track collapsed), My networks, Examples. The nickname form moves to after lesson 1. *M, new `home.rs`, `onboarding.rs`.* (P6)
9. **Engine policy:** start `bionet-ref` at launch for core lessons and warm Julia in the background, and replace "reading mode" with "starting…". *M, `engine.rs`, `splash.rs`.* (protects acceptance test 1)
10. **Shelf v1: the 6 parts from C6 plus the Excite/Inhibit/Learn link choice**, ranked search (exact name > blurb), and "More parts" for the rest. *M, `palette.rs`, `catalog.rs`.* (P13) If time is short, at least fix the search ranking and add "Timed spikes" and "Tiring neuron" to Common components.

Deferred on purpose (valuable, but not day-one): the full bench-bar rewrite, removing the workspace enum, the Book drawer, the responsive rail, structure checks for blank canvases, the `alternation` metric, Stages 3-5 content, Teacher mode, and adding adaptive LIF to `bionet-ref` (first thing on day two: it unlocks Walker on the built-in engine).
