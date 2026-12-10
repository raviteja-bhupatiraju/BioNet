# Designer 03: response to Critic and Teacher (round 2)

Read: `critic/01-audit.md`, `teacher/01-content-audit.md`, `teacher/02-learning-path.md`. My proposal is
revised in place (`02-proposal.md`, changed sections marked "(rev 2)").

## Designer → Critic

### Already handled by my proposal
| Critic finding | Where in 02 |
|---|---|
| P5 three run controls, two instruction channels | One Run action; guide card is the only instruction surface; canvas HUD replaced by one-line callouts (§3a, §4, P0-4, P0-5) |
| P6 three learning systems, two names | One Path on Home; world names dropped as a second taxonomy (§1) |
| P11 game noise | XP/ranks/badges off the bench, no toasts in lessons (§1, P1-5) — now stronger, see below |
| P12 Sandbox/Learn exclusive | One bench, shelf never locked; Remix bridge (§1, §5, P0-2, P1-1) |
| P13 discoverability of parts | 8-tile shelf, More parts behind (§5) — extended, see below |
| P15 IDE chrome | Bench bar replaces ribbon + review row (§3, P0-3) |
| P8 (partly) voltage needs zoom + click | Probe without zoom, auto-probe (P0-9) |
| P7 (partly) defaults fail silently | "Defaults that fire" (P0-7) |
| Acceptance 1, 2, 5 | first spike ≤ 3 actions, one accent per view, one instruction surface |

### Missed, now added (rev 2)
- **P1 / test 7: build steps.** I had no step type for "add and wire it yourself". Added: a **Build step** in the guide
  (checklist of structure goals that tick live as you edit, pinned groups with a lock glyph, optional dashed build
  zone, shelf filtered to allowed parts, behaviour check after Run). Wireframe §3d, P0-11.
- **P3 / test 4: guessing must be safe.** I kept 1–3 stars. Dropped: path shows *done ✓* and *solved ✓* only.
  Predictions are recorded for the warm-up deck, never scored.
- **P4 / test 3: researcher dialogs.** I only said "autosave". Now explicit: in a learner profile, **zero**
  save / preserve-recording / restart-replace dialogs; restart just restarts; leaving a lesson keeps the lesson's
  state silently; the preservation guards stay for Lab tools. P0-12.
- **P7 / test 8: defaults.** Neuron tile and "Add neuron" make **1 neuron**; a link between small groups defaults
  to "every cell to every cell" so a synapse exists; Coach flags "this link probably has no synapses" and "brake too
  weak to matter". Inhibition is a two-way toggle on the link chip, never a reversal-potential edit (§5c).
- **P8: canvas doesn't match the story.** New §5b: a single neuron is drawn as a cell (dendrites in, round body
  that fills with charge up to a firing ring, axon out); spikes travel along the link; brake links end in a bar
  (⊣), excite links in an arrow. Crowds collapse to the dot grid only when large.
- **P10: machine check text, raw ids.** Checks render as plain sentences ("Neuron B: 7 spikes, tallest +40 mV");
  canvas shows the group's label, never `patch_a`. Plot x-axis fits the run window. P0-10 extended.
- **P9 / test 6: words before use.** Units become small grey secondary text on controls; glossary hover on every
  term in cards, checks and Details labels (P1-8 promoted to P0-13 for cards and checks).
- **P14 / test 10: examples as patterns; timed input findable.** Shelf gets **Tap** (spikes at times you choose,
  `single_spike`/timed input). Shelf search ranks tile names and plain aliases first, so "one spike" → Tap.
  Example "Try this" text must use the same labels as Details (data fix, Teacher/Content lane).
- **Test 12: capstone is design.** Home's Path ends in the Open project with a design sheet (§1, P1-10).

### Where I disagree
1. **"The card's run as the only run control in lessons" (Critic §4).** I keep Run in the bench bar too, but as
   the *same action*: on a run step, the bar's Run triggers the step's capture, and only one of the two carries the
   accent (the card's). Reason: the bar is where Run lives when they build alone; hiding it in lessons means the
   lesson never teaches the bench. There is still exactly one *way* to run (one semantics), which is what test 5
   protects. If testing shows confusion, hide the bar Run during run steps (one flag).
2. **Test 2 "10 of 10 screens".** Agreed as a bar, but it needs the end card and Home to obey it too; today's
   celebration modal fails it by design. My end card has one primary (Next).
3. **Critic P2 (curriculum)** is the Teacher's; I only note the UI must support two maps (Path and Textbook
   track) without becoming two systems again: one Home, one progress store, Textbook track as a second tab.

## Designer → Teacher

### Already handled
- One card at a time, short steps, verbs as titles (§4); "Show finished network" / hints kept; Remix as
  "Make it yours" outside the lesson; Explore with the 17 hand-made examples; teacher entry on Home; one progress.
- "Card is the lesson", Reference closed by default (my "Read more" drawer).
- Sandbox tools inside lessons with pinned groups locked (my "never lock the shelf; lessons pass an allowed list").

### What your path demands that I lacked (now in rev 2)
| Your demand | UI answer (rev 2) |
|---|---|
| **Build step**: student adds/connects parts, checked on structure | Build step card (§3d): goal checklist with live ticks (`count_groups`, `has_path`, `has_inhibitory_proj` render as "✓ A neuron on the bench", "✓ Tap → Neuron", "✓ a brake link into Output"); pinned groups show a lock and can't be moved/deleted; shelf shows only allowed tiles; "Run to test" then behaviour check in plain words; hint ladder shows a ghost part/wire on the canvas at hint 2–3 |
| **1-neuron default vs "Add neuron makes 100"** | Neuron = 1 cell everywhere (shelf, bar Add, Ctrl+K). Group size is a stepper on the node and in Details ("How many: 1 · 10 · 100"); crowds are an explicit choice or come pre-built in lessons |
| **Inhibitory link without typing a reversal potential** | Link chip on the wire: `[ Excite | Brake ]` segmented toggle + strength slider. Brake = existing inhibitory synapse preset (e.g. `e_rev = −80 mV`); colour + ⊣ end change immediately. Raw target voltage only under Details > More settings |
| **Neuron/synapse look matches the story** | §5b: cell glyph with dendrites, body, axon; body fill = voltage between reset and firing ring (your bucket); spike = flash + click (optional sound) + dot travelling the link; threshold drawn as a ring on the body and as the dashed "firing line" on the plot; strength = wire thickness |
| **Push dial in lesson 1.1, live run, no Run button** | Push is a canvas part with an on-canvas dial (draggable), mirrored as a dial in the card; lessons can declare `live: true` → the sim runs continuously, the bar shows Pause only. P2-1 promoted to P0-14 |
| **See step: the app points at evidence** | Plot annotation API used by steps: highlight one trace segment, draw marker lines with labels ("same height"), ring a neuron on the canvas, fit x-axis to the run. P0-15 |
| **Under the hood (words / code / equation)** | Disclosure inside the Explain step card, three nested rows; "Go deeper: Textbook lesson 2.5" opens the reader drawer. I rename my "Book" drawer to **Go deeper** to match |
| **Done screen: "You can now…" + one Next** | End card in the guide column, one primary button; no stars, no XP |
| **Retire stars/XP/ranks/streaks, keep detector achievements** | Accepted. Detector achievements appear as a quiet line in the end card or on the challenge ("Achievement: Domino effect"), never as a toast over the canvas |
| **Build challenges with pinned groups + "Explain it" field** | Challenge = Build step + a two-sentence text box at the bottom of the card, saved with the network; visible in Teacher view |
| **Open project design sheet** | Guide column shows a Design sheet (5 fields) instead of steps; "Attach canvas" and "Attach Scope" buttons snapshot to the sheet; export via existing class export. P1-10 |
| **Teacher mode for projection; A/B/C vote** | View toggle: canvas + one plot + the card at 1.6× type, options labelled A/B/C, side panels hidden. P1-11 |
| **Textbook track** | Home tab "Textbook track" = today's course map (unchanged inside), plus "Go deeper" links |
| **Card fits at 1280×800** | One step visible at a time in a 320 px column; the 250-word cap is per lesson, so a step is ~40–60 words: fits without scrolling. Explain + Under the hood may scroll; Back/Next stay pinned |

### Where I disagree or want a change
1. **Lesson 1.2 needs the full engine (HH).** If the Julia engine fails to start, the second lesson of the
   first hour breaks. I'd ask for a built-in fallback (two `lif` neurons with a drawn spike shape, or reading mode
   with a recorded run) so the first stage never shows "full engine needed".
2. **Sound by default.** A click per spike is lovely alone, noisy in a class of 30. Default off, toggle in the
   bench bar's speed menu; Teacher mode turns it on for the projector.
3. **"Type a guess" (1.3 step 6).** Fine, but use a number field with a slider next to it (same control the
   student will drag next), so the guess and the action are one widget.
4. **Naming.** I proposed "Calm link", you use "brake". I adopt **Brake**. You use "Push" for current input; I
   keep "Excite / Brake" for links so "push" only ever means injected current.
5. **Sliders on the card vs on the canvas.** You put the Push dial on the card. I put the dial on the canvas
   *and* mirror it on the card, so students learn that the part on the bench is the thing they change (needed
   for building later, when there is no card).
