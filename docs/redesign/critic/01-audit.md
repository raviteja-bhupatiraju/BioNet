# Critic, round 1: student audit of current BioNet

Method: fresh profile on dn1 display 171, real debug build, 1440x900. I played a 16-year-old who has never heard of neurons or the book: about 75 interactions in one session (first run, lesson 0.1, lesson 1.1 in full, the start of 1.2, then Sandbox, where I tried to build "two neurons that take turns" and "fires only when two inputs arrive together", then Examples and the World map). I also read the code and content. Screenshots are in `.scratch/redesign/shots/critic/NN-*.png` (written below as `#NN`). Baseline headless shots were checked too (`baseline/ws_research.png` and others).

---

## 1. Session timeline

| # | Step | What I saw | What I thought / what went wrong |
|---|---|---|---|
| 01 | Launch | Modal "Make your first neuron fire: choose the first lesson on the map. Press Run…" with Nickname/avatar/class code. Behind it: left sidebar "COURSE … Follows the textbook *Brain Simulation* by Anthony S. Maida. You do not need the book…", a centre "Start learning", and a right panel of Reference text ("The Reference tab, which you are reading now…", "pseudocode"). | Three "Start learning" buttons are visible at once (modal, sidebar, centre). The book is mentioned three times before I have done anything. The text says "Reference tab", but the tab is labelled **Lesson reading**. |
| 02 | Start learning | A full-screen **World map**: Player 1, 0 XP, "Neuron Newcomer", Daily practice, Badges 0/72, 9 worlds (Welcome Bench, Cortex City, Spike Springs…), legend "Crown: boss · Diamond: extra lab · Square: mini-game · Dotted ring: try an earlier level first". | The modal said "Make your neuron fire", but I got a game map with a legend to learn. I picked the only node marked UP NEXT. |
| 03 | Play | Lesson 0.1. Canvas: two boxes, "drive 100 neurons" → "cells 100 neurons". Right panel opens on **Lesson reading** (a long essay), not on the steps. Ribbon: Home/Build/Simulation/Recordings tabs with 11 buttons. | Where is the thing I'm supposed to do? A small link reads "Go to the Lesson tab". The labels "Lesson reading" and "Lesson" sit side by side. |
| 04 | Click **Run continuously** | Raster fills with dots, the voltage plot shows a sawtooth, cells flash. **First spike after 3 clicks, about 40 s.** | Something moved, which is good. But I don't know what a raster or mV is. The run keeps going with no end: t = 22 683 ms by #05. |
| 05 | Lesson tab | Card "What this course is" (3 paragraphs, including the book again). Star line "This try can still earn 3 stars". "Watch demo" is disabled, plus "Show finished network", "Start over", "Leave lesson". | Before step 1 I have already met stars, XP and the book. |
| 06-07 | Steps 2-3 | A guess question appears, I answer it and press "Lock in my guess". | The prediction pattern is clear, which is good. |
| 09 | Step "Where to look" | Asks me to pan with a right-drag and zoom with the wheel. | I only found out the gestures from the card. |
| 11-13 | Step 4 | Guess "About 40", then the card's own **Run to see (100 ms)** button. | Now there are two run buttons: the ribbon's "Run continuously" and the card's "Run to see". |
| 14-16 | Step 5 "Press Run" | The overlay's goals say "Press ▶ Run (or Space)…". The card has a third button, "Run the experiment (200 ms)". I pressed Space and got the modal **"Keep this recording before restarting? … Saving just the network does not keep results. [Cancel] [Save experiment / results…] [Restart and replace recording]"**. | Minute 5 of the welcome lesson and I'm asked about data preservation. I had no idea what to pick, so I chose Restart. |
| 18-22 | Step 6 "Listen to one neuron" | The overlay says "Zoom in on 'cells' and click one neuron". The card says **"Just watch: there is nothing to change here."** | The two instructions contradict each other. The grid of 100 neurons only shows numbers and becomes clickable after a lot of zooming (#20-21). |
| 24 | Step 7 + finish | "LESSON COMPLETE!", 3 stars, +115 XP, "New badge: First Spike", "New badge: **Lab Graduate**", "Unlocked on the map…", a 3-question quick check, then Next lesson / Replay / Back to the map. | A "Lab Graduate" badge for the welcome screen. The finish modal is so crowded that the useful "You learned" bullets get buried. |
| 25-27 | Next lesson | A modal: **"Save 'Untitled' before starting the lesson? Recorded results have not been preserved…" [Save] [Don't save] [Cancel]**. | I never made anything called "Untitled". Every lesson change hits this wall again (#43). |
| 28-29 | Lesson 1.1 | Canvas: two big empty boxes, "patch_a 1 neuron" and "patch_b 1 neuron". Step 2 is a paragraph of numbers (86 billion, 16 billion, 10-20 µm, 1 m) plus keyword chips. | Raw IDs like `patch_a`. The body, dendrite and axon from the text don't appear anywhere on the canvas. |
| 30-34 | Step 3 prediction | "Steady push (input current) = 700 pA … 1000 pA. Will each spike of patch B be taller?" I guessed "Yes, much taller" (wrong). Run to see: checks read "patch_a's highest voltage (from 0 to 100 ms) — measured 39.66 mV". Toast: **"New discovery: All or None. Make a Hodgkin-Huxley cell fire a full action potential."** The star line drops to **"This try can still earn 1 star"**. | pA is never explained. The toast throws "Hodgkin-Huxley" at me. One honest wrong guess cost two of three stars, although lesson 0.1 had just told me "Wrong guesses are fine" (`tutorial/u00_welcome/t00_01_welcome/reader.md:23`). As a student I learn to stop guessing honestly. |
| 35-38 | Steps 4-5 | Checks like "patch_a's highest voltage is between 39 and 40.3 mV (from 0 to 10 ms)". In step 5 I drag a slider to 200 pA, then press "Run the experiment". | The slider itself is good. The check texts read like unit tests. |
| 39-41 | Steps 6-7 | "Inputs spread from the dendrites to the soma… trigger zone… axon" with 6 keyword chips and no picture. Then a free-text reflection. Done gave 1 star and +30 XP. | The anatomy arrives as plain text, after the experiment rather than tied to it. |
| 43-45 | Lesson 1.2 | The save modal again. Canvas: "sender 10 neurons" → listener_e (`all · 1 nS`), listener_i (`all · 2 nS`). Step 1 is a 7-line paragraph (nanometres, calcium, synaptic cleft). | "nS" and "all ·" appear without any explanation. |
| 46 | Click **Sandbox** mid-lesson | The Toolbox is replaced with "Finish or leave the lesson to build your own network." The lesson panel stays. | The workspace switch only half worked. |
| 47 | Leave lesson | An empty canvas with four calls to action ("Add a component… (Ctrl+K)", "Continue learning", "Load demo network", "Browse 90 examples"), a 63-component Toolbox in 12 categories, a right-panel 3-step list, and a "Browse examples…" button. | Six places compete to be my next step. |
| 48 | **Add neuron** | A box with **100 neurons**. Problems: "'Simple neuron 1' gets no input… [Give it a steady push (300 pA)] [Show me]". | The Problems panel with a one-click fix is excellent. But I wanted *a* neuron, not 100. |
| 49-51 | Set the count to 1 twice, fix the push twice | It works, but it takes 6 interactions per neuron. | |
| 52 | Drag output → input | It connects. The inspector shows "Pattern: fixed probability, Probability 0.100, Strength 1 nS, Delay 1.50 ms… Requires a rebuild… Synapse target voltage 0 mV. Inhibitory when the reversal potential (e_rev) is below the firing threshold (v_th)". | To make a link inhibitory I have to know about "reversal potential", e_rev and v_th. **1→1 neuron at p = 0.1 means a 90% chance of no synapse at all**, and Problems says "No problems found". |
| 53-55 | Change the pattern to all-to-all, target to −80 mV | The link turns pink and the label changes to "inhibitory". | I only found −80 because the help sentence used it as an example. |
| 56-57 | Back-link 2→1, inhibitory, Run | Both neurons fire steadily at the same rate. **They do not take turns.** The back link is still p = 0.1. "New discovery: Bench Warmer". | My design failed silently. Nothing tells me why (no synapse? too weak? no fatigue?). This is the moment a student gives up. |
| 58 | Click neuron 1 | The voltage plot shows a sawtooth with a threshold line, and Activity shows "rate 40 Hz". | Seeing the voltage is good, but it's 1 click deep and undiscoverable. |
| 59-62 | Browse examples, search "take turns" | One hit: "Half-center oscillator: left, right, left, right" (**Hard**). It opens behind another "Save 'Untitled'…" modal. Its "What to watch / Try this" card is excellent. "Try this" says "Set **b_a** to 0… make **tau_a** shorter", but Properties labels these "Adaptation jump" and "Adaptation fade time" (#64). | So the answer was "tiring neurons" (adaptation), which no lesson I'd seen teaches as a design tool. Card symbols and inspector labels don't match. |
| 65 | Run the example | The raster shows alternating bursts. | This is the "aha" I should have reached myself. |
| 66-69 | Ctrl+N (save modal again), Add input | "Random input 1, 50 neurons, 10 Hz". For "fires only when two inputs arrive together" I need two inputs at chosen times. A Toolbox search for "spike at" returns 9 neuron models first. "Single spike" (`palette.rs:51`) sits in the collapsed **Inputs** group, below the fold. | I couldn't find a timed input without being told. Coincidence detection was abandoned. |
| 70-73 | Learn menu → World map, The Summit | Learn menu: Course, World map, Extra labs, Glossary, Notes, Progress, Profile, Teacher view. Map: "Welcome Bench **3/6** stars" right after a 3-star finish. Summit = **"The Model Chooser: pick the simplest model that answers the question."** | The final goal of the whole journey is *choosing* a model, not *designing* a network. |

---

## 2. Top 15 problems, ranked by damage to the goal

**P1. No lesson ever asks the student to build a network.** Every one of the 78 course lessons loads a finished network (`tutorial/*/*/lesson.json` → `network.pops/projs`). Step types are narrative 225, checkpoint 165, prediction 144, reflection 78, manipulation 32, challenge 19, and all 19 challenges are "change only X's parameter" (e.g. `t03_04_synaptic_delay/lesson.json:655`). The goal checks query metrics only (v_max, rate, trace…). There is no check for "a group exists" or "a connection exists". Even boss *Build-a-Neuron* (`game/bosses/b6_build_neuron/lesson.json`) is prebuilt cable tuning. *Hurts:* becoming an expert. *Why:* the skill the owner wants ("design their own creative networks") is never practised, scaffolded or assessed. Students graduate as parameter-tweakers. (Evidence of the result: #56-57, where I failed my first design.)

**P2. The curriculum follows the textbook's chapters, not the path to network design.** Units 4-7 (40 lessons) cover conductance models, cables, compartments, the Hines algorithm, tridiagonal solvers, Crank-Nicolson and phase planes (`wc` on readers: 37k words). The network topics a student needs for creative design (E/I balance, winner-take-all, oscillators, STDP in circuits) live outside the course in "Extra labs" (`lessons/04_balance`, `06_wta`, `05_stdp`) or as Hard examples. The Summit is a model-picking quiz (`game/campaign.json` → `summit.tagline`). *Hurts:* week 2 and expert. *Why:* a high-school student meets numerical-methods lessons long before ever wiring a circuit. The motivation ("build a brain") goes unanswered for weeks.

**P3. Wrong predictions are punished, which contradicts the teaching method.** One wrong guess in 1.1 dropped "can still earn" from 3 to 1 star (#31→#33). Meanwhile `t00_01_welcome/reader.md:23` says "Wrong guesses are fine". *Hurts:* first hour. *Why:* predict-observe-explain only works if guessing is safe. Stars tied to correct guesses train students to peek at "Show finished network" or guess timidly.

**P4. Data-preservation modals interrupt learning.** "Keep this recording before restarting?" appeared in lesson 0.1, step 5 (#15). "Save 'Untitled' before starting the lesson?" appeared on every Next lesson (#27, #43), on opening an example (#61) and on New (#66). *Hurts:* first hour. *Why:* the student never chose to make "Untitled"; the jargon ("Recorded results have not been preserved", "Save experiment / results") is adult-researcher language. These came out of the 11-17 review's fix for researchers (`docs/usability/2026-11-17-intuitiveness-review.md` §3) and were applied to learners too.

**P5. Three competing run controls and two instruction channels in one lesson.** The ribbon has "Run continuously"/Space, the card has "Run to see (100 ms)" and "Run the experiment (200 ms)", and the canvas overlay says "Press ▶ Run (or Space)". The overlay and the card contradict each other in step 6 ("Zoom in and click one neuron" vs "Just watch: there is nothing to change here", #18). "Run continuously" runs forever in the background (t = 22 683 ms, #05). *Hurts:* first hour. *Why:* the student must work out which button "counts". That is guessing, which the brief forbids.

**P6. Three overlapping learning systems with two names for everything.** Unit 1 "The Brain as Computer" is also "Cortex City", and Lesson 1.1 is also a map "level". Course sidebar, World map, Extra labs, 90 examples, Load demo network, Daily practice, Glossary, Notes, Progress, Profile and Teacher view are all reachable from the Learn menu (#70) plus the sidebar tabs ("Lessons | Progress | Glossary | N…", truncated). Stars disagree: Welcome Bench 3/6 after a 3-star finish (#71), because a hidden diamond lab counts. *Hurts:* first hour and week 2. *Why:* "what do I do now?" has 5 plausible answers. Game vocabulary (XP, ranks, badges, bosses, diamonds, dotted rings) is extra material to learn and teaches nothing about brains.

**P7. Defaults sabotage first builds.** "Add neuron" makes **100 neurons** (`crates/bionet-app/src/model.rs:94`). New links default to **fixed probability 0.1** (`model.rs:131`), so a 1→1 link most likely has no synapse at all. Problems reports "No problems found" (#52, #57). Making a link inhibitory means typing −80 into "Synapse target voltage" and knowing about "reversal potential (e_rev)… firing threshold (v_th)" (#52). *Hurts:* expert path. *Why:* the first self-made circuit fails silently, and nothing helps the student find out why.

**P8. The canvas doesn't show neurons the way the lessons talk about them.** Each group is a big box with a dot grid. One neuron is a tiny dot in an empty box (#29, #49). Dendrite, soma and axon (taught in 1.1, step 6) never appear. Activity is a flash on a dot. To see a voltage you must "Zoom in until you see individual neurons, then click one" (the plot placeholder text), which is hidden and multi-step (#19-21). *Hurts:* first hour. *Why:* the main object on screen doesn't match the student's mental model, so concepts stay as words.

**P9. Walls of text and unexplained units before any experience.** In lesson 0.1 the reader opens first (#03). Card 1 is 3 paragraphs, including the book (#05). Lesson 1.1 step 2 is a paragraph of numbers (#29). Lesson 1.2 step 1 is 7 lines of chemistry (#44). Readers run 400-990 words each. pA, mV, nS, ms, "resting potential", "reversal potential", "raster" and "conductance" all appear before they are explained, or never get explained. *Hurts:* first hour. *Why:* the target student won't read 579 words before acting, and units without meaning make the numbers noise.

**P10. Machine-generated check texts and raw IDs.** Examples: "patch_a's highest voltage is between 39 and 40.3 mV (from 0 to 10 ms)", "cells neuron 0's highest voltage is between −51 and −49.5 mV (from 0 to 200 ms)" (#22, #35), and group names `patch_a`, `listener_e`, `cell_a`. *Hurts:* first hour. *Why:* a student can't tell which result matters or what it means. The insight lives in the one sentence of feedback after the run, which is often below the fold (#34).

**P11. Game noise during learning.** Toasts such as "New discovery: All or None. Make a Hodgkin-Huxley cell fire…" (in 1.1, #33) and "Bench Warmer" (#57). Badges "Lab Graduate" for the welcome (#24). XP bars, ranks ("Membrane Tinkerer"), Badges 5/72, daily streak. *Hurts:* first hour (attention) and teachers (looks like a toy). *Why:* each toast covers the canvas and adds vocabulary. Rewards aren't tied to understanding.

**P12. Sandbox and Learn are mutually exclusive, and the switch half-works.** Clicking Sandbox in a lesson shows "Finish or leave the lesson to build your own network" while the lesson panel stays open (#46). "Leave lesson" drops you onto an empty canvas with 6 competing calls to action (#47). *Hurts:* week 2 and expert. *Why:* the natural loop "learn an idea → try it in my own build" is blocked. There is no "take this into my sandbox" bridge.

**P13. Discoverability of building blocks.** The 63 components sit in 12 categories with scientific names ("Ion channels with voltage held fixed (clamp)", "Two-variable spiking model (FitzHugh-Nagumo)", #68). The one input a beginner needs for a timing experiment, "Single spike", is collapsed under Inputs. "Add input" gives a random 50-neuron source (#67). Search is fuzzy and ranks neuron models above it (#69). *Hurts:* expert path. *Why:* the student can't find the parts their idea needs, so creativity stops at parts lookup.

**P14. Examples are the best design teacher, but they are disconnected and jargon-filtered.** The topic chips are "numerics", "cable", "f-I curve", "compartments", "refractoriness" (#59). The one example that matched my idea is rated **Hard** (#60). "Try this" uses code symbols `b_a`, `tau_a` while Properties says "Adaptation jump/fade time" (#62 vs #64). There's no link from an example back to the lesson that explains its mechanism. *Hurts:* expert path. *Why:* examples could be the "design pattern library", but today they read as a research gallery.

**P15. The ribbon and panels are an IDE, not a learning space.** Visible at once: a 4-tab ribbon with 11 buttons, a Review recordings scrubber, t = …ms, a Full engine badge, 4 right-panel tabs ("Lesson reading | Lesson | Properties | Component help"), a 4-tab sidebar, Scope with Add instrument, and 100 ms/500 ms/2 s. During lesson 0.1, "Add neuron", "Connect" and "Probe" are visible but disabled (#03). *Hurts:* first hour and teacher (screen projection). *Why:* everything competes for attention and nothing signals "look here now".

---

## 3. Verdict on the end goal: "expert who designs creative networks"

**No path exists today.** What does exist:

1. The course (78 lessons) teaches observation and parameter changes on prebuilt networks, in book order. It never requires adding a group, choosing an input, wiring a connection, or deciding E vs I. The design skill is untaught and untested (P1).
2. The Sandbox is a capable research editor, but the first self-made circuit hits bad defaults (100 neurons, p = 0.1, inhibition via reversal potential) and fails silently (P7). The Problems panel catches "no input", but not "this connection probably has zero synapses" or "inhibition too weak to matter".
3. Circuit motifs (mutual inhibition, oscillators, winner-take-all, E/I balance, coincidence detection, learning with STDP) exist only as Extra labs and examples (half-center rated Hard). They are never taught as reusable *design patterns* with a "build it yourself" step.
4. The capstone (The Summit) asks which model to *choose*, not what to *build*.

**Where it breaks:** right after lesson 1.2. The student understands "excite vs inhibit" but is never asked to wire one. The next 20 lessons go deeper into single-cell biophysics instead. A student who opens the Sandbox in week 1 (as I did) fails in under 10 minutes with no path to recovery.

**What would count as a path** (for the Designer and Teacher to fill in; I will test against it): a spine of maybe 12-20 core lessons that ends in open design, where each one adds one building block *the student places and wires themselves*. Book-depth units (cables, HH, numerics, Hines) become optional branches. There should be at least one graded "design from a blank canvas" task per unit, checked by behaviour ("these two alternate", "fires only on coincidence"), not by matching a solution. The finale should be a self-chosen design brief plus explanation.

---

## 4. What works well and must survive

- **Predict → run → check loop** with "Lock in my guess" and a measured result shown against the guess (#07, #33). The core of the pedagogy is right. Just stop punishing wrong guesses.
- **Short, embedded "Run to see (100 ms)" buttons** that run exactly the needed window and check the result automatically. Keep this as the *only* run control inside lessons.
- **Problems panel with one-click fixes** ("gets no input → Give it a steady push (300 pA) / Show me", #48). This is the best feature for independent learners. Extend it to connection and dynamics problems.
- **Plain-language parameter labels** ("Leak time", "Membrane size (capacitance)", "Firing threshold", "Rest time after a spike", "Steady push (input current)", #48).
- **Slider controls inside the step card** with the target stated (#37).
- **Voltage plot with threshold line and live rate** once a neuron is probed (#58).
- **Example search by plain intent** ("take turns" found the half-center oscillator) and the **"What to watch / Try this" card** on examples (#60, #62).
- **"You learned" bullets and the free-text reflection with "One possible answer"** (#24, #41).
- **Drag output dot → input dot to connect** worked first try (#52), with a coloured link (green excitatory, pink inhibitory).
- **Deterministic engine and checked lessons.** The science and the checks are trustworthy (brief ground rule).
- **"Show finished network"** as a recovery path (keep it, but don't let it compete with the first action).

---

## 5. Acceptance tests for the redesigned app

Each is checkable by a person (or a scripted drive) on a fresh profile at 1440x900 and at 1180 wide.

1. **First spike.** Fresh profile → a visible spike *and* its voltage trace in **≤ 3 clicks and ≤ 60 s**. No modal asks for a name first, and no text block longer than 2 sentences appears before it.
2. **One next step.** At every screen of the first hour, exactly one primary call to action is visually dominant. A tester asked "what do you do now?" answers correctly within 5 s, in 10 of 10 sampled screens.
3. **No researcher dialogs for learners.** Over lessons 1-5 played in a row (including Next lesson, Start over, pressing Space, opening an example), **zero** save/preserve/restart-recording dialogs appear for a learner profile.
4. **Guessing is safe.** Answering every prediction wrong in a lesson still allows the maximum reward (if rewards exist). Feedback names what to look at, not "you lost a star".
5. **One run control per context.** Inside a lesson step there is exactly one way to run, and the overlay and the card never give different instructions (scripted check: no two instruction surfaces visible at once).
6. **Words before use.** Every unit symbol (mV, pA, nS, ms, Hz) and every term in a check or label is introduced (hover or first-use inline) *before* or *at* its first appearance. A scripted scan of lessons 1-5 lists no unexplained term.
7. **Student builds within lesson 3.** By the end of the third core lesson the student has, from an empty or partial canvas, added at least one neuron, one input, and one connection *themselves*, and a behaviour check passes ("the neuron fires", "B fires after A").
8. **Silent failure impossible for basic circuits.** Building 1-neuron→1-neuron with defaults produces a synapse that actually fires the target, *or* Problems flags it with a one-click fix. An inhibitory link is one control ("excite / inhibit"), not a reversal-potential edit. A new neuron defaults to a size that shows as a single, clickable neuron.
9. **Take-turns test.** A student who has finished the core path builds "two neurons that take turns" from a blank canvas in **≤ 10 minutes without hints**, using only names they met in lessons. Reproduce with a tester or a scripted path that uses only lesson-taught parts.
10. **Coincidence test.** Same for "fires only when two inputs arrive together": the timed input is findable by plain search ("one spike", "at a time") as the **first result**.
11. **One learning map.** Every lesson has exactly one name and one location. The progress count shown on the map equals the count in the sidebar, and there is no second taxonomy (worlds vs units) for the same content.
12. **Capstone is design.** The final required activity is an open design brief (student picks a behaviour, builds it, the app verifies the behaviour, and the student writes a 3-sentence explanation). A teacher can see the result in Teacher view.

---

Not tested this round: Teacher view, Analyze workspace, instruments, hint and "Show me the answer" flows, minigames, Extra labs launch, narrow (1180) layout live.
