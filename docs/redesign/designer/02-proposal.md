# Designer 02: redesign proposal

One sentence: **BioNet becomes one bench with a guide beside it.** You always work on the same canvas. A lesson is
a guide card next to the bench, not a different mode. Making things is never locked. Everything advanced is still
there, behind one door.

Principles used throughout: one obvious next step; the result shows up where you are looking; one accent colour
for "do this now"; one name per thing; progressive disclosure (8 parts, then 68; 3 settings, then all).

Problem references (P1..P15) point to `01-ia-audit.md`.

**Rev 2 (after reading Critic 01 and Teacher 01/02; reasoning in `03-response.md`).** Changed sections are marked
"(rev 2)". Main changes: the Path is the Teacher's 5 stages plus the Open project, with the book course as a
Textbook track tab; stars dropped (no score ever depends on a prediction); a **Build step** for lessons and
challenges; 1-neuron default; Excite/Brake toggle on links; a canvas look that matches the story (cell glyph,
filling body, travelling spikes); live lessons with an on-canvas Push dial; evidence highlighting for See steps;
no save/preserve dialogs for learners; "Book" renamed "Go deeper".

---

## 1. New information architecture (rev 2)

Three places. That's all a student ever needs to know.

```
                ┌──────────────────────────────────────────────────────────────┐
                │  HOME  (full window, opens on launch)                        │
                │  Continue ▸ | Path (5 stages + project) | Challenges |        │
                │  My networks | Gallery | Textbook track                      │
                └──────────────┬───────────────────────────────────────────────┘
                     open a lesson / network / challenge / template
                               ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│  BENCH  (the one workspace)                                                   │
│   left: GUIDE (lesson card)  or  SHELF (parts)  — same column, two faces      │
│   centre: CANVAS          right: DETAILS (only when something is selected)    │
│   bottom: SCOPE strip     top: bench bar (Home, title, Run, Step, speed, time)│
└──────────────┬───────────────────────────────────────────────────────────────┘
               │ "Lab tools" door (button in the bench bar ⋯ menu, remembered per user)
               ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│  LAB TOOLS (advanced, same bench, extra right-drawer tabs + full menus)       │
│  Timed experiment (protocol) · Sweep · Instruments · Experiment log · Export  │
│  · Seed & time step · Engine · Edit component source · all 68 parts default   │
└──────────────────────────────────────────────────────────────────────────────┘
   Overlays, any time: GO DEEPER (reference reader drawer) · GLOSSARY popovers · HELP (F1) · SETTINGS
```

### What happens to every current surface

| Current | New home | Action |
|---|---|---|
| Learn / Sandbox / Analyze switcher | gone from the screen | **Removed.** `Workspace` enum stays internally: Lab = bench, Learn = bench + guide (derived from `lesson.is_some()`), Research = Lab tools on |
| Course map (left pane, 78 lessons, book order) | **Home > Textbook track** | Moved unchanged inside; reached also from every lesson's "Go deeper" |
| (new) Teacher's main path | **Home > Path**: Stage 1 Spark · 2 Connect · 3 Circuits with a job · 4 Decide and remember · 5 Learn · Open project; each stage = 4–5 lessons + ★ build challenge | New (content by Teacher) |
| Game world map | **Home > Path** visual | Merged. The map's *look* (nodes on a road) becomes the path drawing. World names retired as a second taxonomy. One progress store |
| Extra labs (15) | `02`–`06` absorbed into stages; `01`, `10`–`17` attached to Textbook track units; `00` retired | Moved (Teacher's table) |
| Bosses / mini-games | b1/b3 → stage challenges; other bosses → Textbook track chapter challenges; estimate minigames → warm-ups | Moved |
| Examples gallery (90) | **Home > Gallery** (17 hand-made first, filter "Uses what I've learned") and templates in **My networks > New from…** | Moved |
| Daily practice / review deck | **Home > Continue** card ("5-minute warm-up"), fed by the student's own wrong predictions, no penalty | Moved, quiet |
| Stars, Scientist/Master criteria, medals | **Retired.** Path nodes show *not started / done ✓ / challenge solved ✓* | Removed (rev 2) |
| XP, ranks, streaks, count badges | **Retired** (Teacher audit §4) | Removed (rev 2) |
| Discovery badges with detectors | Kept as **achievements**: a quiet line in the end card / challenge, listed in Profile; never a toast over the canvas | Kept, quieted |
| Welcome modal (nickname, avatar, class code) | Profile, asked **after** lesson 1 ("Want to keep your progress under a name?") | Moved |
| Reference reader ("Lesson reading" tab) | **Go deeper drawer** opened from "Under the hood › Go deeper" in the Explain step, glossary links, or `G` key | Moved; closed by default; never a peer tab |
| Lesson tab (step cards) | **Guide** (left column) | Moved, primary |
| Canvas goal HUD | anchored **callouts** on the canvas (one line, points at the object) | Replaced; no duplicated text |
| Toolbox (68 parts) | **Shelf**: 8 friendly parts + "More parts (68)" opens today's full list | Re-skinned |
| Properties / Inspector | **Details** panel (right), appears on selection, closes on Esc/empty click | Kept, simplified top section |
| Component help tab | "?" in Details header and in shelf tooltips → opens the Go deeper drawer at the component page | Merged |
| Save/preserve dialogs ("Save 'Untitled' before…", "Keep this recording before restarting?") | **None in a learner profile.** Restart restarts; lesson changes keep state silently; guards stay in Lab tools | Removed for learners (rev 2) |
| Problems footer | **Coach line** at the bottom edge of the canvas (one message, one fix button) | Moved up front |
| Ribbon (4 tabs, 13+ buttons) + Review row | **Bench bar** (one 48 px row) | Replaced |
| Review recordings scrubber | appears in the Scope strip when paused with data | Moved |
| Analyze dock tabs Setup/Sweep/Log | Lab tools drawer | Moved behind door |
| Menus (77 entries) | File, Edit, View, Help (~22 entries) by default; **Lab** menu + full items when Lab tools on | Trimmed, nothing deleted |
| Save network / Save experiment / Restore draft | Autosave into **My networks**; "Save results with this network" only in Lab tools | Simplified |
| Teacher view, Teacher guide | Home > avatar menu > "For teachers" | Moved |
| Status bar | Lab tools only | Hidden by default |

Nothing of scientific value is deleted: every component, instrument, export, protocol, sweep and lesson stays
reachable, at most two clicks behind the Lab tools door.

---

## 2. First-run flow (rev 2) (target: first spike in under 30 s, 2 actions: Start, turn the dial)

**Screen 1 — Home, first launch (no profile yet).** No modal, no name.

```
┌────────────────────────────────────────────────────────────────────────────────────────────┐
│ ◉ BioNet                                                                      ⚙   ( ? )    │
├────────────────────────────────────────────────────────────────────────────────────────────┤
│                                                                                            │
│        Build little brains. Watch them think.                                              │
│                                                                                            │
│   ┌──────────────────────────────────────────────────────────┐                             │
│   │  [ live mini canvas: one neuron flashing on a loop ]      │                            │
│   │                                                           │                            │
│   │  Make your first neuron fire                              │                            │
│   │  2 minutes · no science needed                            │                            │
│   │                                     [  Start  ▶  ]  ← the only accent button          │
│   └──────────────────────────────────────────────────────────┘                             │
│                                                                                            │
│   or   Open the bench and build   ·   Look at examples   ·   I'm a teacher                 │
│                                                                                            │
└────────────────────────────────────────────────────────────────────────────────────────────┘
```

**Screen 2 — Bench, Lesson 1.1 "Make it fire", step 1 (Hook).** Teacher's script (`teacher/02` §7). One
neuron, drawn large as a cell (§5b), a Push part wired to it with a dial on the canvas, mirrored on the card.
The lesson is **live** (`live: true`): time runs as soon as the lesson opens; the bar shows Pause, not Run.

```
┌ ⌂ Home │ Spark › 1.1 Make it fire  ●○○○○         ↶ ↷ │   [ ❚❚ Pause ]  1×  │  1.2 s        ⋯ ┐
├─────────────────────────────┬──────────────────────────────────────────────────────────────┤
│ STEP 1 OF 5                 │                                                              │
│ Wake it up                  │      ╭─────╮                  dendrites    axon              │
│                             │      │ ◔   │ Push               \ │ /  ╭──────╮              │
│ This is a neuron: one cell  │      │ 0 ▸ │═════════════════▶ ─┼─  │ ░░░░ │────────○       │
│ from a brain. Right now it  │      ╰─────╯   ← drag the dial  / │ \  │ ◯ ring = firing line │
│ is quiet. Let's wake it up. │       pA                           ╰──────╯              │
│                             │                                     Neuron                   │
│ Turn the Push dial up slowly│                                                              │
│ until something happens.    │                                                              │
│   Push  ◔━━━━━━━━━━  0      │                                                              │
│                             ├──────────────────────────────────────────────────────────────┤
│                             │ VOLTAGE  ──────────────────────── - - - - firing line - - -  │
│                             │ SPIKES   (empty)                                             │
└─────────────────────────────┴──────────────────────────────────────────────────────────────┘
```
Accent = the dial (on both canvas and card, linked). The body's fill rises as the student turns the dial.

**Screen 3 — the first spike (≈20 s in).** Body fills to the ring → flash + optional click → a dot travels down
the axon; the voltage line climbs and drops; the card's check passes and adds the explanation in place:

```
│ ✓ That flash was a spike: a │      │ 220▸│═══════▶ ─┼─  │ ✸✸✸✸ │──•─────○                 │
│ tiny electric pulse, about a│                                                              │
│ thousandth of a second long.│ VOLTAGE  /|  /|  /|  /|  /|  - - - firing line - - -          │
│ Spikes are how neurons talk.│ SPIKES    |   |   |   |   |                                  │
│              [ Next ▸ ]     │                                                              │
```

Steps 2–5 follow the Teacher's card (Predict "what does the line do between spikes?" → See: one climb highlighted
on the plot, firing line labelled → Explain: fill, fire, reset; Under the hood closed → Make it yours: 20–30
spikes a second, live counter under the dial). Predictions never change any score.

End card (in the guide column, replaces the celebration modal):

```
│ ✓ Lesson 1.1 done                     │
│ You can now: make a neuron fire, and  │
│ read its voltage line: fill, fire,    │
│ reset.                                │
│                                       │
│ [ Next lesson ▸ ]        Remix ✎      │
│ Keep your progress?  Add a name →     │  ← the old Welcome form, optional and late
```

**Through Stage 1–2.** Controls are taught when they matter: Run appears in 1.2 (first non-live lesson; the
card's step says "Press Run" and the bar Run is the same action); Probe in 1.3 (two neurons, "click a neuron to see
its line"); pan/zoom in 1.5 (a crowd larger than the view); **add and connect in ★1 Metronome and 2.1** (Build
steps, §3d). The shell needs: live lessons, on-canvas dials, auto-probe, live measure in the card, plot
annotations (§4), Build steps with an allowed-parts list.

---

## 3. The main working layout

### 3a. Lesson in progress, 1440x900

```
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐ 48
│ ⌂  Circuits › 3.3 Brakes keep it calm ●●●○○○  ↶ ↷  ⊕Add ⟶Link ◎Probe │ [▶ Run] ⏭ 1×▾ │ 412 ms │ ⋯ │
├──────────────────────────────┬────────────────────────────────────────────────────┬───────────────┤
│ STEP 3 OF 6           Hint ? │                                                    │ DETAILS   ✕   │
│                              │   ┌────────┐      ┌──────────┐      ┌────────┐     │ Brake link    │
│ Predict                      │   │ random │─────▶│ ●●●●●●●● │◀─ ─┤│ ●●●●   │     │ Brakes → Crowd│
│ Make the brake stronger.     │   │ spikes │excite│ ●●●●●●●● │brake │ ●●●●   │     │ [Excite|Brake]│
│ What happens to the crowd's  │   └────────┘      └──────────┘      └────────┘     │ Strength      │
│ group's firing?              │                     ▲ callout: "this link"         │ ━━━━●━━  4 nS │
│                              │                                                    │ Delay         │
│  ( more )( less )( same )    │                                                    │ ━●━━━━  1.5ms │
│        [ Lock in ]           │                                                    │ ▸ More settings│
│                              │                                                    │               │
│ ▸ Under the hood             │  ⓘ Coach: The blue group is quiet. [Give it a push]│               │
│ Key words: inhibition ⓘ      ├────────────────────────────────────────────────────┴───────────────┤
│                              │ SPIKES ▏random ┆┆┆┆┆┆┆┆┆ ▏blue ┆ ┆ ┆ ┆ ▏calm ┆┆ ┆┆   │ VOLTAGE blue #3│
│ ◂ Back             Next ▸    │        ─────────────────────────────── 0 … 500 ms    │ /|/| /|  /|    │
└──────────────────────────────┴──────────────────────────────────────────────────────┴───────────────┘
   320 px guide                       ~780 px canvas (≈ 50 % of window)                  340 px (on select)
```

Rules:
- The guide column is the only place instructions live. Step card on top, Back/Next pinned at the bottom.
  "Under the hood › Go deeper" opens the reader drawer *over the Details column* (not over the canvas).
- (rev 2) Check results are written as sentences in words first ("The crowd fires about 9 times a second —
  calm"), never as metric strings or group ids. Group labels on the canvas are plain words ("Crowd", "Brakes").
- Accent appears on exactly one control: the step's next action (Lock in here; Run on a run step; Next after a
  result). Top-bar Run is neutral unless the step's action is Run.
- Canvas callouts: max one at a time, 1 line, pointer to the object, auto-hide after the step.
- Details closes when nothing is selected; the canvas grows into its space.
- Scope strip sits directly under the canvas (the canvas and its plots share a column, so cause and effect
  are vertically aligned). Height 180 px, resizable. Voltage auto-probes neuron #0 of the selected group, or the
  lesson's named neuron.

### 3b. Free building, 1440x900 (rev 2)

```
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ⌂  My network: "Rhythm maker" ✎          ↶ ↷  ⊕Add ⟶Link ◎Probe │ [▶ Run] ⏭ 1×▾ │ 0 ms │ ⋯        │
├──────────────────────────────┬────────────────────────────────────────────────────────────────────┤
│ PARTS     🔍 "one spike"…    │                                                                    │
│ ┌──────┐ ┌──────┐            │                 (canvas)                                           │
│ │ \◯─  │ │ \◯≈  │            │                                                                    │
│ │Neuron│ │Tiring│            │         Drag a part here to start.  ← empty state, one line        │
│ └──────┘ │neuron│            │         or  [ Start from a template ▾ ]                            │
│ ┌──────┐ └──────┘            │                                                                    │
│ │ ┆┆┆  │ │ |  | │            │                                                                    │
│ │Random│ │ Drum │            │                                                                    │
│ │spikes│ │      │            │                                                                    │
│ └──────┘ └──────┘            │                                                                    │
│ ┌──────┐ ┌──────┐            │                                                                    │
│ │ |  ||│ │ ◔    │            │                                                                    │
│ │ Tap  │ │ Push │            │                                                                    │
│ └──────┘ └──────┘            │                                                                    │
│ LINKS: drag dot → dot, then  │                                                                    │
│ pick  Excite ─▶ · Brake ─┤   │                                                                    │
│       (Learning ─▶ at Stage 5)│                                                                   │
│                              ├────────────────────────────────────────────────────────────────────┤
│ More parts (68) ▸            │ SPIKES  (empty: "Run to see spikes here")                          │
│ ─────────────────            │                                                                    │
│ Challenges: 3 new ▸          │                                                                    │
└──────────────────────────────┴────────────────────────────────────────────────────────────────────┘
```

Link creation is direct: drag from an output dot to an input dot → a chip appears on the new wire
`[ Excite | Brake ]  ━━●━━ strength` (segmented toggle, drag strength). Replaces today's hidden
"New links: Standard synapse" mode. Probe is a tool (click any neuron), not a shelf part.

### 3d. Build step (lesson or challenge), 1440x900 (rev 2, new)

The student adds and wires parts themselves and is checked on **structure** (live) and **behaviour** (after Run).
Example: ★3 Veto (Teacher P7), partly built: `Input`, `Veto`, `Output` are pinned.

```
┌───────────────────────────────────────────────────────────────────────────────────────────────────┐
│ ⌂  Circuits › ★ Veto                         ↶ ↷  ⊕Add ⟶Link ◎Probe │ [▶ Run to test] 1×▾ │ ⋯      │
├──────────────────────────────┬────────────────────────────────────────────────────────────────────┤
│ BUILD CHALLENGE      Hint ?  │                     ┌ ─ ─ ─ build zone ─ ─ ─ ┐                     │
│ Veto                         │   🔒Input  ─────────▶                          ─────────▶ 🔒Output  │
│ The output repeats the input,│                     │                        │                     │
│ until Veto turns on at 500 ms│   🔒Veto  ●         │       (empty)          │                     │
│                              │                     └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘                     │
│ YOUR CIRCUIT NEEDS           │                                                                    │
│ ✓ Input reaches Output       │     ghost wire (hint 2): Veto ─ ─ ─┤ Output                       │
│ ○ a brake link into Output   │                                                                    │
│ ○ Veto connected             │                                                                    │
│                              │  ⓘ Coach: Output fires, but nothing can stop it yet.              │
│ WHEN YOU RUN IT              │                                                                    │
│ ○ Output follows Input before├────────────────────────────────────────────────────────────────────┤
│   500 ms                     │ SPIKES  Input ┆┆┆┆┆┆┆┆┆┆┆┆┆┆┆┆   Veto        ┆┆┆┆┆┆┆┆┆             │
│ ○ Output goes quiet after    │         Output ┆┆┆┆┆┆┆┆┆┆┆┆┆┆┆┆                                   │
│                              │         0 ─────────── 500 ─────────── 1000 ms  (window marks)      │
│ PARTS YOU CAN USE            │                                                                    │
│ [Neuron] [Excite] [Brake]    │                                                                    │
│ Explain it (2 sentences) ▾   │                                                                    │
└──────────────────────────────┴────────────────────────────────────────────────────────────────────┘
```

Rules:
- **Structure goals** (Teacher's `has_path`, `has_inhibitory_proj`, `count_groups`, role match) render as a
  checklist that ticks *while* the student edits (cheap graph checks every frame or on model change).
- **Behaviour goals** tick after "Run to test" (fixed window from the lesson; the bar's Run becomes this action).
  Failed goals say what to look at, with the evidence highlighted on the Scope (window marks, §4).
- **Pinned groups**: lock glyph, can't be moved/renamed/deleted, can be linked to and probed.
- **Allowed parts**: the shelf shows only the step's list; "More parts" hidden unless the challenge allows it.
- **Hint ladder**: 1 = text; 2 = ghost part or ghost wire on the canvas; 3 = "Show the answer" (places it; logged
  as shown, costs nothing).
- **Explain it**: two-sentence text box, saved with the network, shown in Teacher view. Never graded.
- **Blank-canvas challenges** (Metronome, Walker) have no pins; role-match goals read "Some neuron fires 9–11
  times a second" and tick on whichever group qualifies (that group gets a subtle ring).

### 3c. Degrading

| Width | Guide / Shelf | Canvas | Details | Scope | Bench bar |
|---|---|---|---|---|---|
| 1440 | 320 px column | flexible (≥ 700) | 340 px column on selection | 180 px strip, raster + voltage side by side | full labels |
| 1180 | 280 px column | flexible (≥ 560) | **floating sheet** over the canvas's right edge (shadowed, 320 px, Esc closes) | 160 px, raster + voltage | Add/Link/Probe icon-only with tooltips; title truncates first |
| 900 | **collapsible**: 260 px, or a 44 px rail showing step number "3/6" + chevron; opens as overlay over canvas | full width minus rail (≈ 800) | bottom sheet (40 % height) | 130 px, tabs `Spikes | Voltage` (one at a time) | Home, Run, Step, time, ⋯ only; Undo/Redo move into ⋯ |

At 900 the step card's text is still fully visible when the rail is open; the canvas never drops below 60 % of
the window (today: 335x170 px at 900x600).

---

## 4. Guidance in context (rev 2)

- **Where instructions live:** the guide card only. One step = one instruction + one action. The step title is
  a verb ("Press Run", "Connect the two groups", "Predict"). Explanations come *after* the action, in the result
  box. The card follows the Teacher's template: Hook · Predict · Do · See · Explain (+ Under the hood) · Make it
  yours; one step visible at a time.
- **See steps point at the evidence (rev 2):** a step can ask the shell to (a) highlight a trace segment for 2 s,
  (b) draw labelled marker lines on a plot ("same height", "firing line"), (c) ring a neuron on the canvas,
  (d) fit the plot's x-axis to the run window, (e) shade check windows ("before 500 ms / after"). One API
  (`StepFocus`) used by lessons and by failed build goals.
- **Predictions are free (rev 2):** after Lock in, the result box says what happened and why your option was
  plausible (`option_why`); no star line, no "can still earn".
- **Live lessons (rev 2):** a lesson may run continuously from the start; the bar shows Pause/Step only, the card
  has no run button, checks evaluate on a rolling window.
- **The next step is always obvious:** exactly one accent-filled control on screen. If the step waits on a canvas
  action, the target pulses (reuse `app.highlight` / `show_target`) and a callout names it.
- **Learning the canvas** (each taught once, at the moment it's needed, never as a tour):

| Gesture | First taught | Callout text |
|---|---|---|
| Change a value on the bench | 1.1: drag the Push dial | dial pulses |
| Run / Step | 1.2 (first non-live lesson) / when slow motion is needed | Run pulses |
| Probe | 1.3: "Click a neuron to see its line." | Any click on a neuron or group probes it; no zoom needed |
| Pan / zoom | 1.5 (crowd bigger than the view) | "Scroll to zoom, drag empty space to move." |
| Add | ★1 Metronome: "Drag a Neuron onto the bench." | "Drag me →" on the tile |
| Connect | 2.1: "Draw the arrow from Sender to Listener." | Animated ghost wire between the two dots |
| Excite / Brake | 2.3: "Make this link a brake." | Chip on the wire pulses |

- **Coach line** (from `problems.rs`): bottom edge of the canvas, one message at a time, one fix button, plus
  "Why?" which opens Go deeper. During free building it is the voice that says what to try next. (rev 2) New
  coach rules: "this link probably has no synapses" (sparse pattern into a small group), "brake too weak to
  matter", "group never fired after N s".
- **Go deeper drawer:** today's reader, unchanged inside, opened beside the canvas (over Details). Glossary terms
  in cards, checks, Details labels and shelf tooltips show a popover definition (`glossary.json` `short`).
- **Units stay quiet (rev 2):** controls show the plain name large and the unit small grey ("Push 220 · pA").
- **Hints:** "Hint" link at the card top-right (today's "Need a hint?"), stays.

---

## 5. Building your own networks, without fear (rev 2)

The ladder from guided to free, each rung visible on Home and on the bench:

1. **Build steps inside lessons** from ★1 and 2.1 on (§3d): the student places and wires parts, checked live.
2. **Remix.** Every lesson end card has "Remix ✎": copies the lesson's network into My networks and opens it on
   the bench with the full shelf. The example's `try_this` list appears as optional "Try this" goals in the guide.
3. **Templates.** My networks > "New from…": Empty · One neuron + push · Two neurons talking · Crowd with brakes
   (E/I) · Walker (half-center) · Learning pair (STDP). Teacher picks the 6 from the 17 hand-made examples.
4. **Build challenges.** One ★ per stage (Teacher P1–P20), on Home > Challenges and the shelf footer; partly
   built (pinned) or blank. Solved = ✓; "Explain it" saved.
5. **Open project.** The last Path node: the guide column shows the Design sheet (§5d).
6. **Blank bench.** Always one click from Home ("Open the bench and build").

**Shelf (rev 2): 8 tiles + links.** More tiles unlock with stages; "More parts (68)" always reachable; search
matches tile names and plain aliases first ("one spike", "at a time" → Tap; "tired" → Tiring neuron).

| Tile | Underlying component | One-line tooltip | Unlock |
|---|---|---|---|
| Neuron | `lif.bn`, **1 cell** | One brain cell. Fills with charge and fires at the firing line. | Stage 1 |
| Push | `stim_dc` / `stim_step.bn` (dial on canvas) | A steady push of current into a neuron. | Stage 1 |
| Random spikes | `poisson.bn` | Spikes at random moments, like rain. | Stage 1 |
| Drum | `regular_input.bn` | Spikes at a steady beat you set. | Stage 2 |
| Tap | `single_spike` / timed input | Spikes exactly when you say ("50 ms, 52 ms"). | Stage 2 |
| Tiring neuron | `adaptive_lif.bn` | A neuron that slows down when it fires a lot. | Stage 3 |
| Moody neuron | `izhikevich.bn` | Bursts, chatters or adapts: same cell, four numbers. | Stage 3 (optional 3.5) |
| Learning link | `exp_cond_stdp.bn` | A link that grows when it helps the next cell fire. | Stage 5 |
| *Links* Excite ─▶ / Brake ─┤ | standard synapse, two presets | Makes the next cell more / less likely to fire. | Stage 2 |

Probe is a bench-bar tool (any click on a neuron), not a part.

### 5b. How neurons and links look on the canvas (rev 2, new)

The picture on the bench must be the picture in the story (Critic P8, Teacher audit row 13).

```
 single neuron (size 1)                         small group (2–12)          crowd (13+)
       dendrites      body         axon          ┌────────────────┐         ┌──────────────┐
         \  |  /   ╭────────╮                    │ ◯ ◯ ◯ ◯        │         │ ·:·:·:·:·:·: │
  in ○── ─┼─────── │░░░░░░░░│ ◯ ──────────── ○  │ ◯ ◯ ◯ ◯   ×8   │  ×100   │ :·:·:·:·:·:· │
         /  |  \   │ ▓▓▓▓▓▓ │ firing ring  out   └────────────────┘         └──────────────┘
                   ╰────────╯                    each ◯ = mini body           dot grid (today's
                    Neuron                       with its own fill            renderer), flashes
```

- **Body fill = voltage** from reset (empty) to the firing line (full), the "bucket". The **firing ring** is drawn
  on the body; on a spike the body flashes white, the fill drops to empty, and a dot runs along the axon and every
  outgoing link (speed shows the link's delay). Optional click sound (off by default; on in Teacher mode).
- **Ports in plain view:** input on the dendrite side (left), output at the axon tip (right). Today's green and
  yellow dots stay, but labelled on hover "in" / "out".
- **Links:** excite = green line with an arrowhead ─▶; brake = pink line ending in a bar ─┤ (standard
  neuroscience notation); learning = dashed ─▶ whose thickness changes live with the weight. Thickness =
  strength. Label on hover only ("Brake · strong"), never `p=0.1 · 1 nS`.
- **Push** draws as a dial joined to the dendrite; **Tap/Drum** as a small spike-train glyph; **Random spikes**
  as rain dots. Labels are the group's plain name; ids never shown.
- **Group size** is a stepper on the node's corner `×1 ▾` (1 · 2 · 5 · 10 · 100) and in Details "How many".
  Changing it re-renders across the three forms above. Probing a group probes its first cell.

### 5c. Defaults and the Excite/Brake toggle (rev 2, new)

- **Neuron = 1 cell** everywhere: shelf tile, bar "Add", Ctrl+K, double-click. (Today `model.rs:94` = 100.)
- **New link pattern:** if both ends have ≤ 12 cells, "every cell to every cell" (a synapse always exists);
  bigger groups keep a random pattern with a density that gives each target ≥ 10 inputs. (Today `model.rs:131`
  p = 0.1 gives a 1→1 link a 90 % chance of no synapse.)
- **New link strength:** calibrated so the default sender makes a default 1-cell Neuron fire (exact value pinned
  by the engine owner / Teacher). "The first thing you build works."
- **Excite | Brake** segmented toggle on the wire chip and at the top of Details. Brake = the existing inhibitory
  preset (target voltage −80 mV, or the inhibitory synapse component). Raw "Synapse target voltage" stays under
  More settings for Lab tools users, with the plain explanation.
- No achievement for a network whose target never fired.

### 5d. Open project: Design sheet (rev 2, new)

The guide column shows five fields instead of steps (Teacher §5): *My circuit does* · *Parts* (auto-filled list +
"Attach canvas" snapshot) · *How it works* (glossary words detected and underlined) · *Test: I predict that if I
change X, Y will happen, because Z* (+ "Attach Scope") · *What surprised me*. "Check it runs" runs the circuit and
attaches the Scope. Export through the existing class export; visible in Teacher view.

---

## 6. Visual language

- **Hierarchy:** three levels only in any panel: *eyebrow* (12 px caps, muted: "STEP 3 OF 6"), *title*
  (20 px semibold: "Predict"), *body* (15 px). Delete stacked labels like "REFERENCE / Lesson 0.1 / EXTRA LAB /
  unit chip" — breadcrumb lives in the bench bar.
- **Type scale:** 12 / 13 / 15 / 20 / 28 (Home hero 36). Body 15 px (today 14–16 mixed). Numbers in results in
  20 px tabular figures.
- **Colour roles** (`theme.rs::Tokens`):
  - `accent` (violet) = **the one next action** and the current-step marker. Nothing else. Active tabs, chips,
    links → neutral text + underline / `text` colour.
  - `success` green = correct / done; `warning` amber = coach notes; `danger` red = destructive only.
  - Part kind colours (neuron blue, input orange, synapse pink) stay on the canvas and shelf tiles only; orange no
    longer used for headings or progress.
  - Spike flash: white; selection: accent outline.
- **Density:** chrome ≤ 48 px top; panels 16 px padding; one card per step, no nested cards. Canvas background
  one step lighter than panels so the bench reads as the stage.
- **Buttons:** Primary (accent fill) max one per view; Secondary (outline) for alternatives; Ghost for tertiary.
  Run uses the accent only when it's the step's action, otherwise neutral fill with a play glyph; while running it
  becomes Pause (amber outline).
- **Motion:** card advance 150 ms slide; spike flash 80 ms; pulse on the target 1.2 s loop, off under
  `reduce_motion`. (rev 2) Completion = the end card's tick animates in, no stars, no full-screen modal; a
  spike's dot travelling along a link at the link's delay.
- **Empty states:** every empty panel says the one thing to do, in one line, with the control named exactly as
  on screen ("Drag a part here", "Press Run to see spikes here").
- Light theme offered on first Home for classrooms with projectors ("Dark / Light" toggle top right).

---

## 7. Vocabulary (rev 2)

| Current | Proposed |
|---|---|
| Learn / Sandbox / Analyze (workspaces) | Home · Bench · Lab tools |
| World map / Extra labs / new main path | Path (Stages 1–5, lessons, ★ challenges, Open project) |
| Course (78 lessons in book order) | Textbook track |
| Unit 1 · The Brain as Computer / Cortex City | Textbook track · Unit 1 (world names retired) |
| Lesson reading / Reference / Read the lesson page | Under the hood › Go deeper |
| Examples | Gallery |
| `patch_a`, `listener_e` (group ids on canvas) | plain labels ("Neuron A", "Listener") |
| "patch_a's highest voltage is between 39 and 40.3 mV (from 0 to 10 ms)" | "Neuron A's spike reached about +40 mV" |
| Stars / Scientist / Master / Bronze, XP, rank | (retired) done ✓ · solved ✓ · achievements |
| Lesson (dock tab) | Guide |
| Toolbox / Components / palette | Parts |
| Common components | (gone: the 8 tiles) |
| Add to canvas | drag, or double-click a tile |
| Simple neuron (leaky integrate-and-fire) | Neuron (subtitle: leaky integrate-and-fire) |
| Izhikevich neuron (many firing patterns) | Moody neuron (subtitle: Izhikevich) |
| Adaptive LIF | Tiring neuron |
| Random spike source / Random input | Random spikes |
| Regular input | Drum |
| Single spike / timed spikes | Tap |
| Current step (electrode) / steady current | Push |
| Standard synapse, excitatory / inhibitory | Excite link / Brake link |
| Synapse target voltage (reversal potential) −80 mV | [Excite \| Brake] toggle (raw value under More settings) |
| Number of neurons 100 | How many ×1 |
| Connection / projection / link | Link |
| Group [group 2] / population | Group |
| Properties / Inspector | Details |
| Component help | ? (opens the part's page in Go deeper) |
| Problems | Coach |
| Run continuously | Run |
| Run to see (200 ms) / Run the experiment (200 ms) | Run (the card says "runs 200 ms") |
| Run protocol / Timed experiment | Timed run (Lab tools) |
| Build / restart | Restart |
| Review recordings / Latest | Rewind view / Now |
| Probe | Probe (tooltip: "see one neuron's voltage") |
| Scope | Scope (kept: short, nice) |
| Add instrument | Add a plot (Lab tools) |
| Lock in my guess | Lock in |
| Start over / Leave lesson | Restart step / Exit lesson |
| Show finished network | Show the answer |
| Save network / Save experiment / results | (autosaved) / Save results too (Lab tools) |
| Strength 1 nS / Pattern: fixed probability | Strength / How many connect (more settings) |
| Steady push (input current) | Push (current) |
| Daily practice: today's experiment | Warm-up |
| Badges 0/72, XP, Neuron Newcomer | (retired; detector achievements listed in Profile) |
| Full engine / Built-in engine / Mock engine (pill) | hidden; shows only on failure ("Simulator problem") |

---

## 8. Prioritized build list (rev 2)

Sizes: S ≤ 1 h, M ≈ 2–4 h, L ≈ a day, for one agent. P0 total ≈ 1.5 agent-days, split across 5 lanes (rev 2
adds P0-11..P0-16; checker work for Build steps is shared with the Teacher's lesson lane).

### P0 — the redesign does not work without these

| # | Item | Files | Size |
|---|---|---|---|
| P0-1 | **Home screen** (full window, replaces Welcome modal and Learn landing): hero "Make your first neuron fire", Continue card, Path (stages → lessons ✓, ★ challenges, Open project), Challenges, My networks, Gallery, Textbook track tab (today's course map), avatar menu (Profile/Teacher). (rev 2: no stars) | new `home.rs`; `app.rs` (route), `onboarding.rs` (retire modal), `tutorial/map.rs` (reuse row/progress fns), `game/ui/map.rs` (reuse path drawing) | L |
| P0-2 | **One bench**: hide workspace switcher; left column = Guide when `lesson.is_some()`, Shelf otherwise; right column = Details only on selection; dock tabs become Details + (Lab tools tabs when on). Never lock the shelf in a lesson; lessons pass an allowed-parts list instead | `app.rs::frame`, `workspace.rs` (`dock_tabs`, panels), `sidedock.rs`, `titlebar.rs` | M |
| P0-3 | **Bench bar** replacing ribbon + review row: Home, breadcrumb/title, step dots, Undo/Redo, Add/Link/Probe, Run/Pause + Step + speed, time, ⋯ (menu; Go deeper opens from cards). Rewind scrubber moves into the Scope strip when paused with data | `ribbon.rs`, `transport.rs`, `menubar.rs`, `theme.rs` (TOPBAR heights) | M |
| P0-4 | **Guide column**: move `lesson/panel.rs::active` into the left column; open on the step, not the reading; drop the canvas HUD duplicate (`hud.rs`) in favour of a one-line anchored callout; "Read more" opens the reader as a drawer | `lesson/panel.rs`, `lesson/hud.rs`, `tutorial/reader/view.rs` (drawer host), `app.rs` | M |
| P0-5 | **One Run**: the card's run button and the bench-bar Run are the same action on run steps (bar Run triggers the step's capture); accent moves to whichever control is the step's action; target pulse via `highlight` | `lesson/run.rs`, `lesson/panel.rs`, `transport.rs`, `app.rs::run_transport` | S |
| P0-6 | **Shelf of 8 tiles** (§5) + "More parts (68)"; alias search; **Excite \| Brake** chip on new wires and atop Details (rev 2) | `palette.rs`, `canvas.rs`/`interaction.rs` (wire chip), `catalog.rs` (tile metadata, aliases), `inspector.rs` | M |
| P0-7 | **Defaults that fire** (rev 2, §5c): Neuron = 1 cell; ≤ 12-cell ends link all-to-all; calibrated strength; no achievement unless the target spiked; new coach rules (no-synapse link, weak brake) | `model.rs` (:94, :131), `palette.rs`, `construction.rs`, `problems.rs`, `game/` detector | S |
| P0-8 | **Coach line**: top problem + fix button at the canvas bottom edge (move from dock footer) | `problems.rs`, `sidedock.rs`, `canvas.rs` overlay | S |
| P0-9 | **Probe without zoom**: clicking a group probes its nearest neuron at any zoom; auto-probe neuron #0 of the first group in lessons | `canvas.rs`, `hit.rs`, `instruments/mod.rs::sync_pins` | S |
| P0-10 | **Visual + vocabulary pass**: accent only on primary action, type scale, labels per §7; check results as plain sentences; canvas shows labels not ids; plot x-axis fits the run (rev 2) | `theme.rs`, `widgets.rs`, string sites in `palette.rs`, `inspector.rs`, `ribbon.rs`, `menubar.rs`, `lesson/panel.rs`, `lesson/text.rs`, `plots.rs` | M |
| P0-11 | **Build step** (rev 2, §3d): structure goals ticking live (`has_path`, `has_inhibitory_proj`, `count_groups`, role match), behaviour goals after "Run to test", pinned groups (lock), build zone, allowed-parts shelf filter, hint ladder with ghost part/wire, "Explain it" box | `lesson/panel.rs`, `lesson/run.rs`, `lesson/tasks.rs`, `canvas.rs`/`paint.rs` (lock, zone, ghost), `palette.rs`; checker kinds in `bionet-lesson` (shared with Teacher lane) | L |
| P0-12 | **No researcher dialogs for learners** (rev 2): skip save/preserve/restart-replace guards unless Lab tools is on; lessons autosave state | `filemenu.rs` (PendingAction), `app.rs` (`recording_replacement_ui`, `rewind_confirmation_ui`), `lesson/run.rs` | S |
| P0-13 | **Words before use** (rev 2): glossary popovers in cards, checks, Details labels, shelf tooltips; units as small grey secondary text | `tutorial/glossary.rs`, `lesson/text.rs`, `inspector.rs`, `widgets.rs` | M |
| P0-14 | **Live lessons + on-canvas Push dial** (rev 2; was P2-1): `live: true` runs from open, bar shows Pause/Step; Push part draws a draggable dial linked to the card control | `lesson/run.rs`, `transport.rs`, `canvas.rs`, `paint.rs`, `interaction.rs` | M |
| P0-15 | **StepFocus / evidence highlighting** (rev 2): highlight trace segment, labelled marker lines, ring a neuron, shade check windows, fit x-axis | `plots.rs`, `instruments/overlay.rs`, `paint.rs`, lesson schema field | M |
| P0-16 | **Cell glyph rendering** (rev 2, §5b): 1-cell neuron as dendrites/body/axon with voltage fill and firing ring; small groups as mini bodies; spike dot travels along links; brake links end in ─┤; size stepper on node | `paint.rs`, `lod.rs`, `geom.rs`, `canvas.rs` | M |

### P1 — makes it delightful and complete

| # | Item | Files | Size |
|---|---|---|---|
| P1-1 | **Remix this** button (lesson end + step menu): copy lesson network to My networks, open on bench | `lesson/run.rs`, `docio.rs`, `userlib.rs` | S |
| P1-2 | **My networks** with autosave (replaces Save network / Save as dialogs for students); templates "New from…" (6 curated examples) | `storage.rs`, `docio.rs`, `examples.rs`, `home.rs` | M |
| P1-3 | **Lab tools door**: one toggle (⋯ menu + Settings) that shows Setup/Sweep/Log/Instruments tabs, full menus, status bar, "Save results too" | `workspace.rs`, `menubar.rs`, `research/` | M |
| P1-4 | **Challenges** list on Home + shelf footer (★1–★5 + P-puzzles; uses P0-11) | `home.rs`, `game/campaign` adapter, `lesson/` | M |
| P1-5 | Game layer retired on the student path (rev 2): no stars/XP/ranks/streaks; detector achievements as a quiet line; no toasts during lessons; celebration modal → end card "You can now…" + Next | `game/ui/*`, `lesson/celebrate.rs`, `game/mod.rs` | M |
| P1-10 | **Design sheet** for the Open project (rev 2, §5d): 5 fields in the guide column, attach canvas/Scope snapshots, export | `lesson/panel.rs` (sheet mode), `export.rs`, `game/ui/teacher.rs` | M |
| P1-11 | **Teacher mode** (rev 2; was P2-3 in part): projector view (canvas + one plot + card at 1.6×, options A/B/C), sound on | `settings.rs`, `app.rs`, `theme.rs` | M |
| P1-6 | **Details panel** top section "What matters" (2–3 params with sliders) + "More settings" disclosure; jargon tooltips move to "?" | `inspector.rs` | M |
| P1-7 | Spike flash visible at overview zoom (group-level pulse when zoomed out) | `paint.rs`, `lod.rs` | S |
| P1-8 | Go deeper drawer (reader as a drawer; Under the hood words/code/equation disclosure in Explain steps) | `tutorial/reader/`, `lesson/panel.rs` | M |
| P1-9 | Responsive rules of §3c (rail at 900, floating Details at 1180, Scope tabs at 900) | `app.rs`, `dock.rs`, `tutorial/mod.rs` (NARROW_W) | M |

### P2 — later

| # | Item | Files | Size |
|---|---|---|---|
| P2-1 | (moved to P0-14) | | |
| P2-2 | Gallery filter "Uses what I've learned" (tag examples by stage) | `examples.rs`, examples metadata | S |
| P2-3 | Class features: class code, lesson lock-step for the class | `game/ui/teacher.rs`, `settings.rs` | M |
| P2-6 | Per-spike click sound (off by default) | `app.rs`, audio backend if present | S |
| P2-4 | Trim menus to File/Edit/View/Help by default (Lab menu when tools on) | `menubar.rs` (`enabled_fn`/visibility flag on MenuSpec) | S |
| P2-5 | Light theme default suggestion on Home | `theme.rs`, `home.rs` | S |

### Build order suggestion (rev 2)
Lane A: P0-2, P0-3, P0-5, P0-12 (shell). Lane B: P0-4, P0-9, P0-14, P0-15 (guide, live lessons, evidence).
Lane C: P0-1 (Home). Lane D: P0-6, P0-7, P0-8, P0-10, P0-13 (shelf, defaults, coach, words). Lane E: P0-11,
P0-16 (build steps, cell glyph) with the Teacher lane's checker kinds. Merge, then P1 in the same lanes.

### Open questions (rev 2)
- Teacher: a built-in-engine fallback for lesson 1.2 (HH needs the full engine); exact calibrated default link
  strength; the 6 templates; per-stage shelf unlocks (my table in §5 is a proposal).
- Critic: please try to break the "one accent" rule, the bar-Run-equals-card-Run choice (`03-response.md`), the
  live checklist in Build steps, and the 900 px rail. Lab tools for Textbook track Units 6–7: those lessons turn
  Lab tools on themselves, with a callout.
