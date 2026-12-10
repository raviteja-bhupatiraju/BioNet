# Review round 1: Designer

Tree `BioNet-review1`, display 172, about 70 interactions. Screenshots: `.scratch/redesign/shots/review1-designer/` (`NN-*.png`; `m24-slow.png`, `m49.png`, `m55.png` are frame montages). Judged against `designer/02-proposal.md` rev 2.

Note on the screenshots: at 1440x900 the window plus its 22 px title bar is 922 px tall on a 900 px screen, so the bottom ~22 px of the Scope (the x-axis labels) is cut off in the 1440 shots. That comes from the drive setup, not the app, and is not a finding. At 1180x800 the Scope fits (`62-lesson-1180.png`).

## 1. Verdict

1. The structure matches the design: Home → Bench → Lab tools, one bench bar, the guide column, the shelf, the end card, no dialogs. Someone who saw the old app would see a different product. This is a real step toward the goal.
2. The main moment fails, though. Lesson 1.1 is not live. Turning the Push dial does nothing until you press Run, and the run is a 500 ms capture that finishes before you can look. The student never sees the flash that the card then explains.
3. Cause and effect is hard to read from start to finish: plot axes don't fit the run, the 0.8 mV bump can't be seen, no firing line is drawn in lessons, and checks read "measured 39.00 Hz". The student has to take the card's word for things the screen doesn't show.
4. Build steps work mechanically (the ghost link in 2.1 is good). But the view doesn't frame the ghost, the Details panel hides what you just built, the step's own Run scrolls out of sight, and the accent sits on the wrong control.
5. Verdict: about 65% of the way there. The skeleton is right, and the "watch it happen" layer the design depended on is missing. Fix D1–D6 and a 16-year-old could get through Stage 1–2 alone. Today they finish 1.1 by obeying the card, not by seeing.

## 2. Findings, ranked by damage to the goal

### D1. Lesson 1.1 is not live: "turn the dial until something happens" and nothing happens (L)
- **Evidence:** `10-lesson11.png` → `11/12-dial-*.png`: dial turned to 330 pA, clock still `0 ms`, body empty, bar shows Run. The accent is on "Run the experiment (500 ms)", which contradicts the card's instruction. After Run (`13-run-0s.png`) the 500 ms capture is already finished when the first screenshot lands. The card then says "That flash was a spike…" about a flash nobody saw. `lesson.json` declares `live: {window_ms: 500}` on steps 0 and 4. `lesson/live.rs` grades only "while the model's network runs freely", but nothing ever starts free running, and the bar's Run triggers the capture instead. Live mode can't be reached.
- **Hurts:** acceptance test 1 (first spike, never lost) and the whole "explorable" promise. This is the first 60 seconds.
- **Fix:**
  - On entering a step with `live`, start free running at 1× automatically. The bar shows `❚❚ Pause`, the card shows no Run button, and the accent goes on the dial (canvas dial gets a 1.2 s pulse ring; the card slider label gets the accent underline).
  - Dial edits apply live (`SetParam`, already wired).
  - The live goal ticks in place, with "✓ That flash was a spike…" appended.
  - Keep "Run to test" only as a fallback link under the goal ("Not ticking? Run a 0.5 s test").
  - Files: `lesson/run.rs` / `lesson/live.rs` (auto-run on step entry when `step.live.is_some()`), `ribbon.rs`/`transport.rs` (bar Run = resume free run on live steps, never a capture), `lesson/panel.rs` (hide the run button on live steps).
- **Lanes:** engine (runtime), shell (bar/card).

### D2. Evidence isn't shown where the card says to look (StepFocus, P0-15, was not built) (M)
- **Evidence:**
  - `43-l21-s1run.png` / `49-dot-h.png`: a 60 ms run drawn on a 0–500 ms axis fills the left 10% of the plot. The listener's 0.8 mV bump (the whole point of 2.1) is invisible on a −70…−50 mV axis. The card still says "the listener's line bumps up".
  - `22-step3.png` / `25-step3-done.png`: "The line tops out at the firing line", but no firing line is drawn. A dashed "threshold" line shows only after you select a neuron in free build (`58-select-neuron.png`), and it is called "threshold", not "firing line".
  - Captures run at full speed, so the fill / flash / dot sequence is over in a blink (`13-run-0s.png`).
- **Hurts:** goal 2 ("understand what they built"). Students learn to trust the text instead of the screen.
- **Fix:**
  1. Lesson captures set the Scope x-range to the run window (`[0, run_ms]`), and the 100 ms / 500 ms / 2 s chips move to "Fit".
  2. When the focused trace moves less than 3 mV, its voltage y-range auto-zooms to the trace ±1 mV, and a small "zoomed in" tag appears top right.
  3. Always draw the firing line on the voltage plot of a 1-cell lesson neuron: dashed, label **"firing line"** (not "threshold").
  4. Short captures (≤ 200 ms) play back on the canvas at 1/10× after they compute ("Replaying slowly…", skippable with the Finish now button already there), so the fill → flash → dot → bump chain can be watched.
  5. Lesson schema `focus: {"trace":"listener","window":[25,60]}` highlights that segment for 2 s after the run.
- **Files:** `plots.rs`, `instruments/overlay.rs`, `lesson/run.rs`.
- **Lanes:** shell (plots), engine (focus field / replay).

### D3. The Voltage plot's empty state is wrong on every lesson (S)
- **Evidence:** `10-lesson11.png`, `36-l12.png`, `50-freebench.png`: "Zoom in until you see individual neurons, then click one to record its voltage." (`plots.rs:349`). The 1-cell neuron is auto-probed, zooming does nothing, and the first instruction on the first screen is wrong.
- **Fix:** `VOLTAGE_EMPTY = ("Press Run to see the voltage here.", "Press Run to see the voltage.", "Press Run.")`. If no probe exists: "Click a neuron to see its voltage here." Also `RASTER_EMPTY` (`plots.rs:347`): "Add a group of neurons…" → "Add a part from the shelf to see its spikes here."
- **Lane:** shell.

### D4. Build steps: the view doesn't frame the work, and panels hide what you just built (M)
- **Evidence:**
  - `36-l12.png`, `37-zoomout.png`: lesson 1.2's ghost for Neuron B is below the visible canvas, so "drop onto its dashed outline" points at nothing on screen. After the drop the check ticks, but Neuron B is still off-screen (`38-dropped.png`, `39-zoomout2.png`).
  - `48-l21-linked.png`: drawing the link auto-opens Details. The canvas shrinks without panning, the listener disappears, and the wire shows "all · 1 nS".
  - At 1180 the floating Details sheet covers the selected neuron and its neighbour (`60-free-1180.png`). At 900 the guide overlay covers the sender you're told to drag from (`c64.png`).
  - In Lab tools, Neuron 3 disappears behind the right column (`57-labtools.png`).
- **Hurts:** acceptance test (build in a lesson); "never lost".
- **Fix:**
  1. On step entry: fit the view to the lesson network including ghosts, with a 64 px margin, max zoom 1.0.
  2. After a ghost is filled: animate a refit over 250 ms.
  3. Whenever the canvas rect changes (Details, Lab tools, rail): keep the world point under the old canvas centre at the new centre. If the selection would be hidden, pan it into view.
  4. Don't auto-open Details after drawing a link. The link chip on the wire is enough (it already exists). Open Details only on an explicit click on a part.
  5. At 1180, anchor the Details sheet to the side away from the selection.
  6. At 900, the open guide pushes the canvas instead of overlaying it (canvas = window − 260 px).
- **Files:** `canvas.rs` (fit / keep-centre), `app.rs` (Details auto-open after link), `workspace.rs::bench_layout`.
- **Lanes:** canvas, shell.

### D5. The one-accent rule is broken in the places that matter most (S)
- **Evidence:**
  - Run is accent-filled while the build goal is unmet (`47-l21-s3.png`, `67-metronome.png`).
  - Next is accent before Neuron B exists (`36-l12.png`).
  - The **Scope** label is an accent-filled pill on every bench.
  - Excite is accent in the chip, in Details and on the shelf (`48`, `53`).
  - The "All topics" chip and the difficulty dots are accent (`05-explore.png`).
  - "Hint", "Go deeper ›", "Push (pA)", "Do it again · Home" are violet text (`10`, `35`).
  - The step dot and the Start/Continue/Next accent are correct.
- **Fix:**
  - Accent goes to the first unmet thing, in this order: build goal (the ghost pulses and the card checklist row gets an accent ○) → step action (Run / Lock in) → Next.
  - Run stays neutral and enabled until build goals pass.
  - Scope label: plain 13 px semibold text, no pill.
  - Selected segment in segmented controls: `text` colour on `card_body_hover` with a 1 px `text` border.
  - Explore chips: same neutral selected style. Difficulty dots in `text_muted`.
  - Hint / Go deeper / Do it again / Home: `text_muted` with underline on hover.
  - Control labels ("Push"): `text` colour, with the unit in muted 12 px ("Push · pA").
- **Files:** `lesson/panel.rs`, `widgets.rs`, `plots.rs` (Scope header), `palette.rs`, `coach.rs`, `home/view.rs`.
- **Lanes:** shell, canvas, home.

### D6. Guide card hierarchy: the story comes after the checklist, and the step's action scrolls out of view (M)
- **Evidence:**
  - `36-l12.png`, `67-metronome.png`: the card reads STEP / title / IN THIS STEP "Push = 250 pA" / YOUR CIRCUIT NEEDS / tip / PARTS YOU CAN USE chip "Neuron (leaky integrate-and-fire)" / and only then the story "Neuron A gets a steady push…". The tip and the story repeat the same instruction ("Drop the part…" / "Drag a Neuron…").
  - The guide column is split: card (scrolling) on top, shelf below. In Metronome after the drop, the card's Run is scrolled under the Back/Next row and shows as a 4 px violet strip (`68-metronome-built.png`).
  - `step_body` calls `controls_ui` and `build_goals_ui` before the body (`lesson/panel.rs:543-544`).
- **Fix:**
  1. Card order: eyebrow → title → story body (≤ 3 lines) → YOUR CIRCUIT NEEDS (checklist; drop the generic tip when the story already says it) → controls → the step action → result.
  2. Remove "PARTS YOU CAN USE": the shelf below already shows the allowed parts.
  3. During build/free-build steps, the shelf in the guide column becomes a compact strip: only allowed tiles, 64 px tall, label "Parts for this step". "More parts" and the LINKS help are hidden.
  4. Pin the step's action button above Back/Next (sticky), so it never scrolls away.
  5. "IN THIS STEP: Push = 250 pA / Push = 350 pA" → "Neuron A: push 250 · Neuron B: push 350" (use the E6 labels), or drop the block when a control shows the same value.
- **Files:** `lesson/panel.rs` (engine functions + container), `app.rs::guide_column`.
- **Lanes:** shell, engine.

### D7. The canvas, Scope and Details show ids, not names (S)
- **Evidence:**
  - Canvas labels "neuron", "neuron_a", "neuron_b", "sender", "listener", "metronome" (`10`, `36`, `42`, `68`), even though lesson 1.1 declares `labels: {"neuron": {"text":"Neuron"}}`.
  - Scope legend "neuron #0", "sender #0" (`plots.rs:727`).
  - Details selector "neuron_b".
  - "Add the Your neuron" (`bionet-lesson/src/structure.rs:101`, `lesson/panel.rs:727`).
  - Free build numbers parts globally: "Random spikes 1, Neuron 2, Neuron 3" (`52-parts3.png`).
  - The window title says "Lesson 1 · <title>" for every path lesson (`filemenu.rs:477` uses `place_label`).
- **Fix:**
  - Canvas, raster rows, voltage legend and Details all use the E6 label when present, else the name with its first letter capitalised and `_` → space ("Neuron a").
  - Voltage legend: drop "#0" for 1-cell groups; otherwise "Crowd · cell 3".
  - Goal text: `format!("Add {}", with_article(label))`, giving "Add your neuron" / "Add Neuron B".
  - Per-kind counters: Neuron 1, Neuron 2, Random spikes 1.
  - Window title = the bench-bar breadcrumb ("Spark › 1.2 Louder means faster").
- **Lanes:** canvas (canvas / Details / counters), engine (`slot_name`), shell (title, legend).

### D8. Check results are machine strings, and failure is a red ✗ (S)
- **Evidence:**
  - "measured 22.00 spikes", "measured 39.00 Hz", "measured −50.00 mV", "measured 0.00 Hz" (`13`, `21`, `25`, `31`).
  - "listener's highest voltage (from 28.75 to 60 ms)" (`45`).
  - A red ✗ with "Not yet. Look at the empty circles, change something, and run again." while no empty circle is on screen (`31-step5-run.png`, `lesson/panel.rs:700`).
  - Prediction steps answer "You got it!" (`21-run-c.png`), which goes against D3's spirit.
- **Fix:**
  - For `bionet.path.*` lessons, drop the "— measured X unit" suffix (`lesson/panel.rs:480`) and render `say` with the value in words and whole numbers: "It fired 22 times a second", "It stayed at rest (−65 mV)".
  - Unmet goals: amber ○, never a red ✗. The callout reads "Not yet: 0 spikes a second. Try a bigger push." (use the condition's `say` plus direction).
  - Prediction results say "Here's what happened:" in every case.
  - Content: every condition in Stages 1–5 needs a `say` (2.1 step 2 has none).
- **Lanes:** engine (panel text), content (`say` coverage).

### D9. The content contradicts the screen in Connect 2.1 and spoils 1.1's prediction (S)
- **Evidence:**
  - 2.1 step 2 says "Now link the sender to the listener… what will the listener do?" There is no link; it gets built in step 3. The result then says "Its line gives a small bump" while the run shows the listener flat at −65.00 mV (`46-l21-s2run.png`).
  - 1.1 step 2 "Guess the line" asks what the voltage does between spikes, while the Scope still shows step 1's sawtooth: the answer is on screen (`16-step2.png`).
- **Fix:**
  - 2.1: order the steps Two neurons → **Draw the link** (build) → Guess → Run and see → Explain.
  - Shell: clear the Scope traces when entering a Predict step (show "Lock in your guess, then Run to see.").
- **Lanes:** content, shell.

### D10. Light theme is half done: the canvas and plots stay black (S–M)
- **Evidence:** `66-light-bench.png`: cream chrome around a near-black canvas and black plot cards. `theme.rs:308-335` defines `Bench::DARK` and `Bench::HIGH_CONTRAST`, with no light set. Projector mode switches to light and gets the same black slab, the worst case on a projector.
- **Fix:** add `Bench::LIGHT`:
  - canvas `#FAF8F3`, grid minor `#ECE8DF`, grid major `#DED8CC`
  - card `#FFFFFF`, card border `#D9D3C7`, card title `#1D1A24`, card sub `#5E586B`
  - plot bg `#FFFFFF`, plot frame `#D9D3C7`, plot grid `#EEEAE2`, axis text `#6B6578`
  - spike flash `#FFB000` (white won't show on cream)
  - links: exc `#00876A`, inh `#B4558F`
  - selection = accent
  
  Select it whenever `theme == Light`. Check the cell fill (`#2F7FB5`) and dial against the cream background.
- **Lane:** shell.

### D11. Cell drawing and canvas legibility: the cause-and-effect chain exists but is too faint (M)
- **Evidence:**
  - `m24-slow.png`: the body fills radially toward a thin grey inner ring inside a thick blue outer ring. Which ring is the "firing line" is not obvious. The spike flash is a lighter blue disc, not the white 80 ms flash in the spec.
  - `m55.png`: the white dot along the link is visible but small (~8 px) on a 1.5 px line.
  - In free build, lone neurons render at ~40 px next to a 135 px Random-spikes card (`52-parts3.png`). The Push dial at that zoom is a 25 px smudge.
  - Wires carry "all · 1 nS" (`48`).
  - The excite arrowhead is hard to see; the brake ─┤ was not seen.
- **Fix:**
  1. Firing ring: 2 px dashed in `text_muted`, at the full-fill radius. The outer body outline uses the kind colour. On hover over the ring, show the tooltip "firing line".
  2. Flash: fill the whole body with `spike_flash` for 80 ms plus a 1-frame expanding halo (body radius → +40%, alpha 0.6 → 0).
  3. Spike dot 12 px, with a 2 px glow in the link colour. Links 2.5 px at zoom 1. Arrowhead 10 px. Inhibit links end in an 12 px bar.
  4. Wire labels only on hover or selection, in words ("Excite · medium").
  5. Minimum on-screen size: when a part is added, if a 1-cell neuron would draw smaller than 72 px, zoom the view so it is at least 72 px (cap at the fit of all parts). Draw the Random-spikes card at the same world scale as a cell (≈ 1.6× cell width).
- **Files:** `paint.rs` (`paint_cell`), `lod.rs`, `dial.rs`, `canvas.rs`.
- **Lane:** canvas.

### D12. The raster hides the cells you built (S–M)
- **Evidence:** `56-free-scope.png`: the 10-cell Random spikes takes ~90% of the raster height. Neuron 2 and Neuron 3 are squeezed into a 6 px strip with no labels. Only "Random spikes 1" is labelled.
- **Fix:**
  - One band per group, each labelled.
  - Bands for 1-cell groups are at least 18 px tall.
  - Input groups take at most 35% of the height together.
  - Order: inputs on top, then neurons in canvas left-to-right order.
  - Band label colour = the part's canvas colour (this already works for lesson groups, keep it).
- **File:** `plots.rs`.
- **Lane:** shell.

### D13. Hover tooltips appear in the wrong place and use jargon (S)
- **Evidence:** "Neuron 0" (`11-dial-turned.png`, `37-zoomout.png`) and "Input: current (i_syn)" (`53`, `54`) appear at the bottom-left of the canvas, over the Scope label, instead of at the pointer.
- **Fix:** anchor canvas hover tooltips at the pointer (+12, +16). Text: port tooltips "in: inputs arrive here" / "out: spikes leave here"; cell tooltip "Neuron 2 · click to see its voltage".
- **Files:** `canvas.rs` / `hit.rs`.
- **Lane:** canvas.

### D14. Lab tools and the learner Scope leak old words (S)
- **Evidence:**
  - With Lab tools on, Details' empty state says "1. Select a component in Toolbox and click Add to canvas. 2. Use Connect in the toolbar…" (`onboarding.rs:123`, `57-labtools.png`). Neither Toolbox nor Connect exists any more.
  - The Problems panel says "Try setting a link's delay to 0!".
  - Learners see an **Add instrument** button on every Scope.
- **Fix:**
  - Empty state: "Nothing selected. Click a part or a link on the canvas to see its settings."
  - Problems: drop the joke line.
  - "Add instrument" appears only with Lab tools on, renamed "Add a plot".
- **Lane:** shell.

### D15. Home: the Path sits below the fold, and Explore greets a 16-year-old with AdEx (S–M)
- **Evidence:**
  - At 1180x800 the hero, links and name card push the Path tabs to y = 567 and the first lesson rows to y ≈ 740 (`61-home-1180.png`).
  - The 330 px hero repeats on every tab (`03`–`06`).
  - Explore opens with "One model, many personalities: AdEx", "Forward Euler against exponential Euler", 27 topic chips and coloured card strips (`05-explore.png`).
  - My networks squeezes 7 templates into one row with truncated text (`04`).
  - Textbook track: orange "COURSE" / "UNIT 0" eyebrows, the description twice, a blue reading-mode banner, a card inside a card that is 785 px wide in a 1120 px column (`06`).
  - Stage subtitles truncate ("Reflex, brakes, rhyt…", "Winners and …").
  - An empty grid cell sits next to Stage 5 (`02-home-scrolled.png`).
- **Fix:**
  1. Hero 180 px tall on non-Path tabs (art 120 px, title 28 px, button), and also on Path once lesson 1.1 is done.
  2. Name card: one 56 px row ("Keep your progress under a name? [Your name] [Keep it] Not now"), with the class code behind "Have a class code?".
  3. Explore: first section "Start here" with the 17 hand-made examples. The topic chips collapse to the 8 largest plus "More topics ▾". The expert set goes under "From the textbook". No coloured top strips.
  4. Templates: 4 per row, 2 rows, no truncation (3-line description, 13 px).
  5. Textbook track: neutral eyebrows, one description, the reading-mode note as one muted line ("56 lessons need the full engine: they open as reading. How to add it ›"), no nested card, full width.
  6. Stage subtitles wrap to a second line instead of truncating.
  7. Put the Open project card in the free grid cell next to Stage 5.
- **Files:** `home/view.rs`, `examples.rs`.
- **Lane:** home.

### D16. At 900x600 the Scope is taller than the canvas (M)
- **Evidence:** `c63.png`: canvas ≈ 240 px, Scope ≈ 250 px. The neurons are cut off at the canvas bottom (no refit). The breadcrumb and step dots are gone, and the rail shows only "3/6".
- **Fix:**
  - Below 700 px window height, the Scope is a 130 px strip with tabs `Spikes | Voltage`.
  - Canvas refits as in D4.
  - The rail shows the step title vertically, or opens by default on step entry and auto-collapses after the student's first canvas action.
- **Files:** `workspace.rs::bench_layout`, `plots.rs`.
- **Lane:** shell.

### D17. Vocabulary drift (S)
- Card says "firing line", the key-word chip "threshold" says "In an integrate-and-fire model it is a fixed number" (`c28.png`). Glossary: give `threshold` the alias "firing line" and the short text "The voltage where a neuron fires. Called the firing line in BioNet."
- "Lock in my guess" → "Lock in".
- Shelf chip "Neuron (leaky integrate-and-fire)" and "Standard synapse" in the cards → "Neuron", "Excite link".
- Group jargon in the card tip "Drag from the dot on the right of the first group to the second group" → "Drag from Sender's yellow dot to Listener's green dot."
- **Lanes:** content (glossary), engine (panel strings), canvas (`palette.rs` display names in chips).

### D18. Step entry resets controls without saying so (S)
- **Evidence:** entering step 4 ("Fill, fire, reset") puts the dial at 0 pA while the body still shows the last run's fill (`26-step4.png`). Step 2 silently resets to 300 pA (`16-step2.png`).
- **Fix:** on a step change that sets params, clear the stale canvas fill/flash state. If a control value changes, show a 1-line muted note in the card ("Push set to 300 for this step").
- **Lanes:** engine, canvas.

## 3. Small craft fixes (each S; together a big step up in polish)

1. Free-bench empty state: centre the "Look at examples · Load demo network" row under the centred text (now left-aligned at x = 345, `50`). Draw the illustration with the cell glyph, not two boxes.
2. "Browse examples…" at the bottom of the shelf is clipped (`50`): give the shelf footer 12 px bottom padding, or drop it (Home already has Explore).
3. Card body weight: step 1 body and the Make-it-yours prompt render **bold**, other steps regular (`10` vs `16`). Use regular 15 px everywhere and bold only for the action sentence.
4. Key-word chips wrap orphaned ("spike" on its own line, `16`): put them after the body on one line, or as a muted line "Key words: neuron · voltage · push · spike" with hover.
5. The running progress row overflows the 320 px column ("Running… 4(", goal text clipped, `19-run-a.png`): wrap or truncate with an ellipsis inside the column.
6. Explain text box has no placeholder (`33`): "In one sentence: what does the neuron do with a steady push?"
7. End card: add the spec's "Keep your progress? Add a name →" line (it only appears on Home now) (`35`).
8. Ghost pop: draw the ghost as a dashed **cell glyph**, not an 80x60 box, with the label below it ("Your neuron"). It currently overflows the box: "Add Your neuron here" (`67`).
9. Window title row on Home is an empty 36 px strip with only ⚙ (`01`): move ⚙ next to the Me chip and hide the row on Home.
10. Selection ring: one 2 px accent ring. Today it's accent plus the kind colour, doubled (`58`). The probe marker ◎ in the body competes with the fill: put it at the axon tip.
11. "Rewind view" row pushes the Scope down 34 px after every run: fold the scrubber into the Scope header row, right of the time chips.
12. Path rows: two "next" markers show at once (1.2 ● and 2.1 ◐, `61`). Keep ● only for the Continue target and use ◐ for started.
13. Push dial: the value under the dial is hidden by its own tooltip while dragging (`30`). Show the tooltip above the dial, or not during a drag.
14. Breadcrumb dots: add a tooltip per dot with the step title, and make done dots clickable (back-navigation).

## 4. What is good now and must not regress

- **Home**: hero copy "Make your first neuron fire · about 5 minutes · no science needed", one accent Start, the "or Open the bench and build · Look at examples · I'm a teacher" row, Continue with stage eyebrow, the Path as stage cards with ✓/●/○ rows and minutes, the name prompt only after 1.1, light Home (`01`, `07`, `41`).
- **One click from Start to the bench**, no splash, no modal, no save dialogs anywhere I went (lessons, Home ↔ bench, free build, Lab tools).
- **Bench bar**: ⌂ Home · breadcrumb "Spark › 1.1 Make it fire" · step dots · Undo/Redo · Step · Run · Speed (with "Slow motion (1/10×)") · time · labelled Lab tools toggle · ⋯. Exactly the spec.
- **Guide end card** ("Lesson done · You learned · Remember · Next lesson ▶ · Remix this"), green ✓ eyebrow, no stars or XP anywhere.
- **Ghost link** in 2.1: violet dashed arrow with "Draw this link", ticking "Add the link…" live (`47`). Make the ghost pop as good.
- **Push dial on the canvas** joined to the dendrite and synced with the card slider (`11`). The concept of the **cell glyph** with a voltage fill; **spike dots travelling along links** (`m55.png`); input cells that flash.
- **Colour pairing**: a group's canvas colour matches its raster label and voltage legend (sender blue, listener green). Keep it.
- **Coach line** at the canvas bottom with one fix button ("Neuron 2 gets no input · Give it a steady push (300 pA)", `51`).
- **Shelf**: 5 friendly tiles, greyed tiles "not needed" in lessons, Excite/Inhibit/Learn link chips with glyphs, search hint "try 'brake'", More parts (68) closed.
- **Link chip** on the new wire (Excite | Inhibit + Strength) and Details "WHAT MATTERS" (Push, How many) with More settings collapsed.
- **Threshold line** on the voltage plot when a neuron is selected (rename it, keep it, show it in lessons).
- **Responsive skeleton**: 1180 floating Details, 900 rail. The mechanics exist; they need refit and push behaviour (D4, D16).
