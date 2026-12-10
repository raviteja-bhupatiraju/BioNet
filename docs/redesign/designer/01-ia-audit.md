# Designer 01: information architecture audit (current BioNet)

Date 2026-11-26. Evidence: live app on dn1 display 172 (fresh profile, 1440x900), shots in
`.scratch/redesign/shots/designer/NN-*.png` (written `D-NN` below), and scripted baseline shots in
`.scratch/redesign/shots/baseline/*.png` (written `B:name`). Code read: `app.rs` (frame layout), `menubar.rs`
(MENU table), `ribbon.rs`, `workspace.rs` (`dock_tabs`, panels), `palette.rs`, `lesson/panel.rs`, `lesson/hud.rs`,
`tutorial/mod.rs`, `tutorial/map.rs`, `game/mod.rs`, `theme.rs`, `widgets.rs`.

## 1. The map as it is

```
WINDOW (1440x900)
├─ Menu bar ──────────── File(16) Edit(8) View(14) Simulation(15) Tools(8) Learn(8) Help(8) = 77 entries, 7 menus
├─ Workspace switcher ── [Learn | Sandbox | Analyze]   (+ View>Workspace, Ctrl+1/2/3)    = 3 modes
├─ Engine pill ───────── "Full engine" / "Built-in engine" / "Mock engine"  + gear (Settings)
│
├─ LEARN workspace (first launch lands here)
│   ├─ "Learning" banner strip ("Open a lesson to use simulation tools. To build… choose Sandbox.")
│   ├─ Left pane = COURSE MAP
│   │    ├─ "World map" ghost button ──────────────► GAME WORLD MAP (full page, replaces canvas+panels)
│   │    │       9 worlds (Welcome Bench, Cortex City, Spike Springs, …, The Summit) = the same units,
│   │    │       nodes: lesson / boss(crown) / extra lab(diamond) / mini-game(square); XP, rank,
│   │    │       Badges 0/72, Daily practice, More, Close map; level card: 3 stars + bonus medals + Play
│   │    ├─ COURSE card + "Start learning →"
│   │    ├─ Search lessons
│   │    ├─ tabs: Lessons | Progress | Glossary | N(otes)  (4th tab clipped, D-01)
│   │    └─ Unit cards (Unit 0..7, each also named by its world) → Unit page / Progress → lesson rows (~78)
│   │          └─ "Extra labs" section per unit (15 stand-alone lessons from lessons/)
│   ├─ Canvas (empty state: "Start learning →")
│   ├─ Bottom = SCOPE (Raster + Voltage, 100ms/500ms/2s, "Add instrument")
│   └─ Right dock tabs: Lesson reading | Lesson | Properties | Component help   + Problems footer
│          Lesson reading = REFERENCE reader (markdown, math, widgets, "Start this lesson →")
│          Lesson        = step card list, Back/Next, Watch demo, Show finished network, Start over, Leave
│
├─ (in a lesson, any workspace) adds:
│   ├─ RIBBON: tabs Home | Build | Simulation | Recordings
│   │    Home: Run continuously, Step | Add neuron, Add input, Connect, Probe | Undo, Redo, Arrange, Flip | Help
│   ├─ "Review recordings" timeline row (scrubber, t, Latest)
│   ├─ Canvas GOAL HUD (floating card for challenge/task steps, duplicates the dock card)
│   └─ Leaving → "Save 'Untitled' before leaving the lesson?" Save / Don't save / Cancel
│
├─ SANDBOX workspace
│   ├─ Ribbon + Review recordings row (always)
│   ├─ Left pane = TOOLBOX: search, Common components(5), Neurons: simple(10), Neurons: detailed(5),
│   │     Dendrites and axons(2), Inputs(6), Current injection(5), Synapses(11), Learning and plasticity(7),
│   │     Warm-ups (not neurons)(7), For checking results(10)  = 68 parts, 10 groups; detail footer
│   │     "Add to canvas | Help | New links: Standard synapse | Browse examples…"
│   │     (locked during a lesson: "Finish or leave the lesson to build your own network", D-15)
│   ├─ Canvas empty state: Add a component… (Ctrl+K) | Continue learning → | Load demo network | Browse 90 examples
│   └─ Right dock tabs: Properties | Component help (+ Lesson when a lesson runs) + Problems footer
│
├─ ANALYZE workspace = Sandbox + ribbon group "Run protocol" + dock tabs Properties | Setup | Sweep | Log | Component help
│
├─ Overlays / dialogs: Welcome (nickname, avatar, class code), Examples gallery (90 cards, 27 topic chips),
│   Network actions (Ctrl+K), Help (F1), Settings, Celebration ("EXTRA LAB COMPLETE!" + quick check),
│   discovery toasts ("New discovery: Bench Warmer"), rewind confirm, save prompts, Teacher view, Profile
└─ Status bar (engine, compute device, built?, seed, time step)
```

How a student moves: first launch → Welcome modal → (Start learning) World map page → Play → Learn workspace
with Reading tab open → must click the Lesson tab → Next/answer/Next… → Run inside the card. To build: switch to
Sandbox (but the toolbox is locked until the lesson is left, which prompts a save dialog).

## 2. Counts

| Measure | Count | Evidence |
|---|---|---|
| Distinct learning systems for the same science | **6**: Course map, Game world map, Extra labs, Examples (90), Daily practice, Reference reader (+ Glossary, Notes, Quick tours) | D-01, D-02, B:lesson_picker, B:gallery |
| Names per unit | 2 ("Unit 1 · The Brain as Computer" = "Cortex City") | D-01, D-02 |
| Buttons that start learning on the first screen | **5** ("Start learning" x3, "Start this lesson", "Continue without a name") | D-01 |
| Filled primary-accent buttons visible at once on first screen | 4 | D-01 |
| Screen regions on first launch | 8 + modal (menu, switcher, banner, course pane, canvas, scope, 4-tab dock, Problems) | D-01 |
| Screen regions during a lesson | 10 (adds ribbon, review row, canvas HUD) | D-08 |
| Menu entries | **77** in 7 menus (incl. submenus) | `menubar.rs` MENU |
| Ribbon tabs / buttons on Home tab | 4 / 13 | D-03 |
| Workspaces | 3; dock tab set varies by workspace x lesson = **5 distinct tab sets** | `workspace.rs::dock_tabs` |
| Toolbox parts / groups | 68 / 10 | D-17, `components/` |
| Different "run" controls a student meets in lesson 0.1 | 5 (Run continuously, Step, Run to see (200 ms), Run the experiment, Run protocol) | D-13, B:experiment, B:ws_research |
| Ways to add a part | 4 (ribbon Add neuron/input, toolbox Add to canvas / double-click / drag, Ctrl+K Network actions, empty-state button) | D-17, B:network_actions |
| Actions from launch to first spike (lesson 0.1) | **~14** (incl. tab switch, 2 quizzes, 2 gestures, a scroll to find choices); lesson estimates "about 14 min" | D-01..D-14 |
| Vertical px of chrome above the canvas in a lesson | ~205 of 900 (23%) | D-03 |
| Canvas share of the window in a lesson, 1440x900 | ~710x470 px = 26% | D-03 |
| Canvas at 900x600 | ~335x170 px | B:ribbon_simulation_narrow |
| Scoring vocabulary on one level card | 3 stars (Finished/Scientist/Master) + Bonus medal (Bronze) + XP + rank + badges 0/72 | D-02 |

## 3. The deepest structural problems

**P1. Three products wearing one window.** The course (tutorial/), the game (game/) and the old lessons (lessons/,
"Extra labs") all present the same lessons with different containers, names and progress. The left pane says
"Unit 1 · The Brain as Computer · Cortex City · 0/33 stars"; the world map says "Cortex City"; extra labs say
"Goes with course lesson 2.5 (Unit 2)" and keep "their own progress, apart from the course". A teenager can't
tell which one is "the" path or whether finishing one counts for the other. *Evidence: D-01, D-02, B:lesson_picker, B:hud.*

**P2. Learning is a mode that locks you out of making.** Learn/Sandbox/Analyze are mode switches, and a lesson is
another mode on top. In a lesson, Sandbox shows a dead toolbox ("Finish or leave the lesson to build your own
network", D-15); leaving opens a save dialog about "recorded results" (D-16). The tab set of the right dock
changes in 5 ways. Building, the end goal of the course, is the thing you are told to stop doing to learn.
*Evidence: D-15, D-16, `workspace.rs::dock_tabs`.*

**P3. Instructions live in three places at once, and the default is the wrong one.** Pressing Play opens the
Reading tab (D-03), not the step; the student must discover the "Lesson" tab. Challenge steps then show the same
goal twice: a floating HUD on the canvas (covering the network it talks about, D-08, D-10) and the dock card
(D-08). Text even disagrees: HUD "drag the empty background with the right mouse button", card "drag the empty
canvas". *Evidence: D-03, D-04, D-08, D-10.*

**P4. Too many front doors, and a form before anything moves.** First screen: a nickname form over 4 filled
primary buttons that all mean "start" (D-01). The student is asked who they are before seeing why to care.
*Evidence: D-01.*

**P5. First spike is buried behind a lesson about the course.** Lesson 0.1 is meta ("What this course is",
"Where to look", a quiz about how lessons work) before the first Run. It took ~14 actions, two quizzes and a
scroll inside a card to reveal hidden answer choices (D-11 → D-12) before "Run to see". *Evidence: D-04..D-14.*

**P6. Feedback lands far from attention.** The student reads and clicks on the far right; the result appears
bottom-left in the raster and voltage plots (D-14). At overview zoom the canvas barely shows spikes. The voltage
plot asks the student to "Zoom in until you see individual neurons, then click one" (D-01, B:canvas_close): an
expert gesture just to see the most important picture in the course. *Evidence: D-14, B:plots, B:canvas_close.*

**P7. "Run" means five different things.** Run continuously (free-running), Step, "Run to see (200 ms)" and
"Run the experiment (200 ms)" in cards (fixed capture, graded), "Run protocol" in Analyze (timed changes),
"Build / restart" in the Simulation ribbon tab, plus an always-visible "Review recordings" scrubber.
During lesson steps the big purple "Run continuously" top-left competes with the card's run button.
*Evidence: D-13, B:experiment, B:ribbon_simulation_narrow, B:ws_research.*

**P8. Chrome eats the bench.** Menu bar + ribbon (with group captions) + review row ≈ 205 px; left pane 280 px;
right dock 420 px; scope 220 px. The canvas, where the science happens, gets about a quarter of the window, and
at 900x600 a 335x170 slot (B:ribbon_simulation_narrow). *Evidence: D-03, B:ws_lab_1180, B:ribbon_simulation_narrow.*

**P9. The toolbox is a taxonomy, not a toy box.** 68 parts in 10 groups with textbook names ("Simple neuron
(leaky integrate-and-fire)", "Warm-ups (not neurons)", "For checking results", "Current injection"). Synapses are
not placed but "chosen as the type of new links" (a hidden mode shown as a radio dot). Four different add paths
put things in different places. *Evidence: D-17, B:network_actions.*

**P10. Free building fails silently on the defaults.** I added "Random input" and a "Simple neuron", dragged a
connection and pressed Run: the input fires, the neuron never does (default link p = 0.1, 1 nS). A badge
"New discovery: Bench Warmer — Run a network you built yourself" pops anyway. The only explanation is in the
Problems footer at the bottom of the right dock, half off-screen (D-21). The first creative act ends in "it doesn't
work" and a reward for it. *Evidence: D-20, D-21.*

**P11. Properties speak the implementation.** Connection inspector: "Pattern: fixed probability", "excitatory
(set by its reversal potential)", "Inhibitory when the reversal potential (e_rev) is below the firing threshold
(v_th)", "Requires a rebuild: the next Run, Step or Build restarts at 0 ms and clears recorded results". Neuron:
7 parameters at the same weight, no "what will this do" hint, no grouping into "what matters first".
*Evidence: D-21, B:inspector.*

**P12. The game layer competes with the content.** Before a student has seen a neuron, the level card lists three
star criteria, a bonus medal, XP, rank "Neuron Newcomer", "Badges 0/72", "Daily practice: today's experiment".
Discovery toasts cover the canvas top (D-21, B:plots). Scoring is the loudest typography on the map page.
*Evidence: D-02, D-21, B:celebration.*

**P13. Expert persistence concepts surface to novices.** File menu: Save network / Save network as / Save
experiment / results / Restore saved draft / Export (6 kinds) / Document properties. Leaving a lesson asks to save
an "experiment". A student only needs "my networks are kept". *Evidence: D-16, D-18-menu-File.*

**P14. No bridge from guided to free.** "Show finished network" exists, but there is no "take this to my bench".
Examples are 90 cards filtered by 27 topic chips in textbook language (numerics, cable, compartments, balance),
not by "what you have learned so far". No challenge list outside the game map. *Evidence: B:gallery, D-04.*

**P15. Color and emphasis carry no role.** Purple is primary buttons, active tabs, chips, links, selected
toolbox row, Scope toggle, progress; orange is unit labels, progress bar, "Now" marker, input groups and warnings;
three purple filled buttons can sit on one screen (D-01, D-13). Headings in the dock (REFERENCE / Lesson 0.1 /
EXTRA LAB / unit chip / title) stack 4–5 levels before the content. *Evidence: D-01, D-04, B:hud.*

## 4. What works and must survive

- The predict → run → check step card (D-07, D-14 "You got it! … measured 40.00 Hz") is excellent pedagogy.
- Problems engine with one-click fixes ("Give it a steady push (300 pA)", "Show me", D-20) is a coach in disguise.
- "Show finished network", "Watch demo", lesson locking of changeable parameters, deterministic engine.
- Plain parameter names already exist ("Steady push (input current)", "Rest time after a spike").
- Themes/tokens are centralized in `theme.rs::Tokens`; layout is a handful of `egui::Panel` calls in
  `app.rs::frame`, so restructuring is cheap.
