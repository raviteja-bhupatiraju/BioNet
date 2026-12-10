# Review round 2: Designer

Tree `BioNet-review2`, display 172, about 55 interactions. I drove 1.1 end to end, 1.2 steps 1–2, 2.1 steps 1–4, the free bench (take turns through the canvas with Coach fixes), Lab tools, the Metronome challenge, and Home (Path, Explore, Challenges). Both themes, at 1440x900, 1180x800 and 900x600. Screenshots are in `.scratch/redesign/shots/review2-designer/` (`NN-*.png`; `m12-slow.png` is a montage of three frames). As in round 1, the 1440 shots lose the bottom 22 px to the drive setup's title bar. That is not a finding.

## 1. Verdict

1. This is now a product, not a prototype. Lesson 1.1 runs live from the first second: turn the dial and the cell fills, flashes and ticks the goal. Nobody has to press Run. The structure, the names (Sender, Listener, Neuron A) and the light theme all hold.
2. The weak layer is still "watch it happen". Captures run faster than real time, so 1200 ms is over in under 0.6 s. The key bump in 2.1 is about 3 px tall because it shares an axis with the sender. Two-neuron voltage plots are a tangle of near-identical blues.
3. Craft is about 80%. The leftovers are words ("— we measured 39 times a second" right after "about 39 times a second", "−64.2 mV", "(from 29 to 60 ms)"), the unlabelled "IN THIS STEP: Push = 250 pA / Push = 350 pA", small cells in free build, and a broken card at 900x600.
4. Would a 16-year-old find it beautiful? Calm and clean, yes. Delightful, not yet. The canvas is mostly an empty black field with small cells. The spike flash strobes at high rates and fades through muddy grey. Narrative and end steps show a dead neuron at 0 pA.
5. About 80% of the way to the goal, up from 65%. Fixing N1–N6 below (two plot changes, real-time playback, the flash, the 900 card, result wording) would make Stages 1–2 self-teaching.

## 2. Verification of round-1 items

| Item | Status | Evidence / what's left |
|---|---|---|
| D1 live 1.1 | **Fixed** | `02-start`: clock running and Pause shown on entry. `03/04-dial`: drag to 320 pA fires and the goal ticks live. Left: no accent or pulse on the dial (the bar Pause has the emphasis). |
| D2 evidence | **Partly** | x-range fits the run (0–60 ms in 2.1, `30`), there is a labelled firing line, and the check windows are shaded (`09`, `35`). **Small-change zoom never fires when another trace is plotted**: `plots.rs:289 small_change_range` spans all traces, so 2.1's bump stays flat (`35`, `36`). Slow replay is not done, and captures are faster than real time (N2). |
| D3 empty states | **Fixed** | "Press Run to see the voltage here." Left: `RASTER_NO_SPIKES` (`plots.rs:477`) still says "firing threshold". |
| D4 framing | **Partly** | Ghosts are on screen at all sizes (`22`, `52`, `54`), Details does not open on add or link (`32`), and the body drop connects (`32`). Left: cells draw at about 55 px in 1.2 (`23`) and about 45 px on the free bench (`38`), and the name label collides with the Push dial ("Push" printed over "Tiring neuron 1"). D11.5's minimum size is not done. |
| D5 one accent | **Fixed** | One accent per screen everywhere I looked. Disputable: Metronome after the drop accents Run while push is 0 (`53`). |
| D6 card hierarchy | **Partly** | Story → checklist → controls, pinned action and result, compact "Parts for this step" strip (`22`, `52`). Left: "IN THIS STEP" is still there and unlabelled (N6). At 900x600 the pinned block overlaps the content (N4). |
| D7 names | **Fixed** | Canvas, raster, legend and Details all say Neuron A / Sender / Listener / Tiring neuron 1. New glitches: breadcrumb "My network: My network" (`app.rs:1237`); Home window title "BioNet — Untitled", later a stale "— My network" (`28`, `43`). |
| D8 result text | **Partly** | No red ✗, whole numbers for rates. Left: the echo "fires about 39 times a second — we measured 39 times a second" (`13`), "−64.2 mV", "(from 200 to 1200 ms)" (`27`, `35`). See N5. |
| D9 content order | **Fixed** | 2.1 is now Two neurons → Draw the link → Guess → … (`31`–`35`), and the 1.1 guess opens with a clean Scope (`05`). New problem: the 1.1 guess asks about the line's *shape* but observes the *firing rate* (N12). |
| D10 light theme | **Fixed** | Cream canvas, light cards (`44`–`46`). Left: voltage traces are pale and thin on white (N10). |
| D11 cell drawing | **Partly** | Dashed firing ring, kind-colour outline, ─┤ brake bar, words on wires ("Excite · weak"). Left: the flash fades through a grey disc and halo (`m12-slow.png`), it strobes at 39 Hz (`04`), and the minimum size is not done (N3, N7). |
| D12 raster bands | **Fixed** | Labelled bands, built cells get room (`27`, `41`). |
| D13 tooltips | **Fixed** | Tooltips appear at the pointer in plain words. Left: they cover the part's own name label (`23`, `32`, `40`). |
| D14 Lab-tools words | **Fixed** | No joke line, "Add a plot" only in Lab tools (`42`). |
| D15 Home | **Fixed** | Compact hero after 1.1, one-row name card, Explore "Start here" (`28`, `50`). Left: jargon topic chips, "Path 1/27", gaps in the Challenges grid (N17). |
| D16 900x600 | **Partly** | Scope strip with Spikes/Voltage tabs and the canvas readable (`47`, `54`). Left: the card overlap, the bar losing its breadcrumb, step dots, Speed and Lab tools, raster labels vanishing once the Rewind row appears (`47`). |
| D17 vocabulary | **Partly** | "Lock in" done, "firing line" on the plot. Left: a "threshold" key-word chip in 1.1 step 4 (`14`), "firing threshold" in the raster empty text, and "Push (pA)" where "Push" + muted "pA" was asked for. |
| D18 step reset | **Partly** | Stale traces are cleared on entry (`05`, `10`). I did not see the "Push starts at 0 pA" note in 1.1 step 5 (`16`). The real problem is that steps 4 and 6 zero the student's neuron (N9). |
| Craft 1 empty bench | Fixed | `37` |
| Craft 2 shelf footer | Fixed | `37` |
| Craft 3 bold body | Partly | Lessons are fine. The Metronome story is all bold (`52`). |
| Craft 4 key-word chips | **Not fixed** | Orphan "spike" chip on its own line (`05`, `14`). |
| Craft 5 running row | Fixed | "Runni…" truncates (`08`). |
| Craft 6 Explain placeholder | Partly | It is generic: "Type your answer here, in your own words." (`20`). |
| Craft 7 end-card name line | Fixed | `21` |
| Craft 8 ghost as a cell | Fixed | `52` is the best-looking screen in the app. |
| Craft 9 Home title row | Fixed | The window title text is still wrong. |
| Craft 10 single selection ring | Partly | Neuron B and the dropped neuron still show violet plus the kind colour (`24`, `53`). |
| Craft 11 Rewind row | **Not fixed** | It pushes the Scope down about 34 px after every run (`09`, `27`). |
| Craft 12 one next marker | Fixed | `28` |
| Craft 13/14 | Not checked | |

### Must-pass items

1. **Live first spike: PASS.** Fresh profile → Start → dial drag fires within a second and the goal ticks, with no Run press. After 1/10× in 1.1, lesson 1.2 opened at 1.0× (`22`). Inside a lesson the speed persists: 1.1 step 5 stayed at 1/10× and needed about 6 s per goal check. That is allowed by the ruling.
2. **Build steps never hide the work: PARTLY.** Ghost and parts are on screen at all three sizes, Details does not open on add, the card is fully visible at 1180 (`46`, `52`), and the body drop connects. **Fails at 900x600:** the pinned Run block covers the checklist and the Push control, and the button overflows the column (`54`). In `47` the answer text is clipped.
3. **2.1 reads as cause and effect: FAIL.** Guess → Locked in, link then Run, 0–60 ms axis, an answer in words, and labels everywhere all pass. Two things fail: the **bump is about 3 px**, not ≥30 px (`35`; clicking Listener does not rescale either, `36`), and the card shows "**−64.2 mV**" and "(from 29 to 60 ms)".
4. **Design is possible: PASS on the free bench.** Two Tiring neurons, Coach push ×2, Inhibit both ways, Coach "a little less push (270 pA)" → clean alternating bursts (`38`–`41`). I did not re-drive Walker or the project. fix-build logs both as passing.
5. **One accent, one theme: PASS.** One accent on every screen I checked. The light theme is light everywhere except the pale plot traces (N10).

## 3. Findings, ranked by damage to the goal

### N1. Two-neuron voltage plots can't show what the card describes (M) — shell (plots)
- **Evidence:** in 2.1 `35`/`45`, the card says "the listener's line bumps up by less than one millivolt". On a −70…−50 axis shared with the sender, that bump is about 3 px. In 1.2 `27` and take turns `41`, two sawtooth combs in near-identical colours overlap into noise. `small_change_range` (`plots.rs:289`) uses the span of *all* traces, so the "zoomed in" rule never fires in exactly the lesson it was written for.
- **Hurts:** must-pass 3, and goal 2 (understand what you built).
- **Fix:** draw one **lane per one-cell neuron** (up to 4) in the Voltage card, stacked, each with its own y-range. Apply `small_change_range` per lane, with a "zoomed in" tag on that lane. Lane label = the part name in its colour; a dashed firing line in each lane that contains it. Above 4 traces, keep the shared plot. The focused neuron gets the tallest lane (60%).
- **Size:** M. **Lane:** shell.

### N2. Captures are faster than real time, so the canvas never shows the event (M) — engine
- **Evidence:** at Speed 1.0×, a 1200 ms capture had finished 0.6 s after the click (`26`: clock 1200 ms). 2.1's 60 ms run is a blink (`30`). In 1.2 the student never sees B tick faster than A on the canvas; only the raster says so afterwards.
- **Hurts:** goal 2. The canvas is the most inviting surface, and in lessons it shows nothing happening.
- **Fix:** lesson captures play at the bar speed (1× = real time) with the existing "Finish now". Runs ≤ 200 ms play at 1/10× by default ("Slow motion: 60 ms takes 0.6 s"). Checks grade the same data.
- **Files:** `lesson/run.rs` capture pacing. **Size:** M. **Lane:** engine.

### N3. The spike flash strobes and fades to grey (S–M) — canvas
- **Evidence:** at 39 Hz and 1×, a full white disc flashes every 25 ms on a dark canvas (`04`). WCAG 2.3.1 sets a three-flashes-a-second limit for large bright areas, and this is a photosensitivity risk in a classroom. In slow motion the flash decays as a mid-grey disc plus a grey halo (`m12-slow.png`), which reads as "disabled", not "fired".
- **Fix:**
  1. Per cell, a full-body flash only when its on-screen spike rate is ≤ 3/s. Faster than that, flash only the outline (3 px, in the kind colour lightened 40%) and keep the fill visible.
  2. Interpolate the flash from `spike_flash` → the *fill colour*, never alpha-blend over the dark background. Halo: kind colour at 35% alpha → 0.
  3. Reduce motion: outline only, at any rate.
- **Files:** `paint.rs` (`paint_cell`, `seen_flash`). **Size:** S–M. **Lane:** canvas.

### N4. The guide card breaks at 900x600 (M) — shell
- **Evidence:** in `54` (Metronome), the pinned "Run the experiment" covers "YOUR CIRCUIT NEEDS" and the Push control, and the button runs past the column edge. In `47` (2.1), "Go deeper" collides with "Your guess", and the answer text is clipped below "You got it!". The bench bar keeps only ⌂, Step, Run and the clock: no breadcrumb, no step dots, no Speed, no Lab tools.
- **Fix:**
  1. Cap the pinned block at 45% of the column, give it a 1 px top border and an 8 px gap, and size the button to fit the column.
  2. When content plus pinned block overflow, collapse the story to two lines with "More ›".
  3. Under 1000 px, the bar keeps the step dots (they're 90 px) and turns Speed into an icon menu. Lab tools moves into ⋯.
  4. The Rewind row (craft 11) folds into the Scope header so the 190 px strip keeps its raster labels.
- **Files:** `lesson/panel.rs` container, `ribbon.rs`, `plots.rs`. **Size:** M. **Lane:** shell.

### N5. Result lines still read like a log file (S) — content (text helpers)
- **Evidence:**
  - "The neuron fires about 39 times a second — we measured 39 times a second" (`13`)
  - "The line tops out at the firing line — we measured -50 mV" (hyphen, not a minus sign)
  - "The listener's highest voltage (from 29 to 60 ms): -64.2 mV" (`35`)
  - "How often Neuron A fires (from 200 to 1200 ms)", shown *before* the run (`25`)
- **Fix** (`lesson/text.rs:186 result_line`):
  - Passed check: the `say` text alone, with a ✓. If the claim has no number, add the value after a comma: "✓ It fires 28 times a second".
  - Failed check: "Not yet: 17 times a second (goal: 20 to 30)".
  - Observations: drop the window. Use "after it settles" when the window starts after 0.
  - Voltages: whole mV with a true minus ("−64 mV"). Show the change instead of the level when the step is about a bump: "rose 0.8 mV".
  - Before the run, hide the observation lines (show them only once there is a value).
- **Size:** S. **Lane:** content.

### N6. "IN THIS STEP: Push = 250 pA / Push = 350 pA" (S) — shell
- **Evidence:** in 1.2 `23`–`25`, it doesn't say which push belongs to which neuron. It butts against the guess options with no spacing, so the options look like part of the block. The canvas dials already show both values.
- **Fix:** in `lesson/panel.rs:378 controls_ui`, skip visible-only controls whose part has a canvas dial (every one-cell neuron does). Otherwise render "Neuron A · push 250 pA", with 12 px space before the next section.
- **Size:** S. **Lane:** shell.

### N7. Free-build cells are tiny and labels collide with dials (M) — canvas, content
- **Evidence:**
  - Free bench: cells about 45 px in a 1100 px canvas, and "Push" drawn over "Tiring neuron 1" (`38`–`41`).
  - 1.2: A and B stacked vertically 320 px apart, about 55 px each, the rest of the canvas empty (`23`).
- **Fix:**
  1. Minimum on-screen cell diameter 72 px. The fit never zooms below that while ≤ 6 parts exist.
  2. Place the Push dial at the lower left with ≥ 8 px clearance from the name label. Move the name label under the body and the dial value beside the dial.
  3. Content: 1.2 layout side by side (A left, B right, ≤ 400 units apart), like 2.1, which looks great (`29`).
- **Files:** `canvas.rs` fit, `dial.rs`, `lessons/path/1.2`. **Size:** M. **Lane:** canvas + content.

### N8. Colour identity: silent recolour, two near-identical blues (S) — canvas
- **Evidence:**
  - Drawing two Inhibit links turned Tiring neuron 1 pink and Tiring neuron 2 vermillion with no explanation (`39` → `40`). `colors.rs:73 pop_role` recolours any neuron whose outputs are all inhibitory, and the pink is the Inhibit-link pink.
  - The first and second excitatory groups are sky blue and pale cyan: Neuron A and Neuron B look the same at a glance (`23`, `27`). The light theme gives cyan and petrol (`44`).
- **Fix:**
  1. Keep the role colour, because it teaches inhibitory cells. On the first recolour, show one Coach info line: "Tiring neuron 1 only brakes now, so it turns pink: brake neurons are pink."
  2. Shift the inhibitory group hue away from the link pink (link `#B4558F`, cell `#CC79A7` → a deeper magenta, or give the link a darker ink).
  3. Second excitatory colour: separate by lightness by at least 25 L* (e.g. deep blue `#0072B2` on dark, with its light ink). Draw the second group's outline with a 2 px double line, so A and B differ by shape as well as colour.
- **Size:** S. **Lane:** canvas.

### N9. Narrative, explain and end steps show a dead neuron (S–M) — content, engine
- **Evidence:**
  - 1.1 step 4 "Fill, fire, reset" explains filling with the canvas at 0 pA and nothing moving (`14`).
  - Step 6 resets the student's 225 pA neuron to 0 (`20`).
  - The end card sits over an empty cell (`21`).
- **Fix:** steps 4 and 6 and the end card run live at the last passing value (the step 5 push), at 1×. Mark them `live` in the lesson file, with controls carried over from the previous step. The end card then shows *their* neuron firing: the reward moment.
- **Size:** S–M. **Lane:** content + engine.

### N10. Light theme: plot traces are pale and thin (S) — shell
- **Evidence:** `45`/`46`: the sender trace is light cyan, 1 px, on white.
- **Fix:** run trace colours through `Bench::ink` like canvas and legend, 2 px at width < 500.
- **Size:** S. **Lane:** shell.

### N11. Live-mode x-axis shows absolute ms ("51100 51200 51300") (S) — shell
- **Evidence:** `03`, `18`. The numbers mean nothing to a student and change every frame.
- **Fix:** in free run, label the axis relative to now ("−400 ms … now") or in seconds with one decimal ("51.1 s").
- **File:** `plots.rs draw_x_axis`. **Size:** S. **Lane:** shell.

### N12. 1.1's guess asks about shape but measures rate, and the shape is unreadable (S) — content
- **Evidence:** "what does the line do between two spikes?" vs the observation "How often the neuron fires" (`07`). At 39 Hz over 1200 ms the voltage is a dense comb (`09`), so "climbs slowly, drops fast" can't be seen.
- **Fix:** run that step at 220 pA (about 25 Hz) with the Scope window at 200 ms. Change the observation to "The line's shape: climbs slowly, drops fast" with a verdict in words.
- **Size:** S. **Lane:** content.

### N13. Generic story "Just watch: there is nothing to change here." (S) — content
- **Evidence:** it is the whole body of 1.1 step 3 and 2.1 step 1 (`10`, `29`), from `lesson/panel.rs:687`. 2.1 opens a new stage with no story at all.
- **Fix:**
  - Give every checkpoint a one-line story. 2.1: "Sender gets a steady push. Listener gets none, and nothing joins them yet. Run and watch both."
  - 1.1 step 3 repeats step 2's run: merge it into step 2's answer, or make it the slow-motion replay.
  - Keep the panel fallback for the Textbook track only.
- **Size:** S. **Lane:** content.

### N14. Challenges that tune a number aren't live (S) — content
- **Evidence:** Metronome (45–55 Hz) needs repeated 1200 ms Run captures (`53`), while 1.1 step 5, the same task, ticks live.
- **Fix:** mark tuning steps `live` (Metronome, Exactly five, Late bloomer as fits the checker).
- **Size:** S. **Lane:** content.

### N15. Card micro-typography (S) — shell
- Wrapped goal and bullet lines need a hanging indent: "second" currently wraps under the circle (`10`, `16`, `21`).
- Key-word chips: one muted line, "Key words: neuron · voltage · push · spike", with hover gloss (craft 4).
- "Push (pA)" → "Push" plus a muted 12 px "pA".
- Value boxes use monospace digits next to sans "pA" ("0 pA"). Use tabular sans figures.
- Two hint affordances ("Hint" at top right and "Need a hint?"): keep one, the inline "Need a hint?".
- Challenge story: regular weight, action sentence bold (`52`).
- Tooltips: offset them so they never cover the part's own name label (`23`, `40`).
- The link chip persists into the next step (`33`): close it on step change.
- **Lane:** shell, canvas.

### N16. Word leftovers (S) — content, shell
- `plots.rs:477`: "No spikes yet: no neuron has reached its firing threshold. Give it more input (a steady push or a stronger link)." → "No spikes yet. Give it a bigger push or a stronger link."
- 1.1 step 4 key word "threshold" → "firing line" (glossary alias).
- Breadcrumb `app.rs:1237`: "My network: My network" → "My network".
- Window title on Home → "BioNet".

### N17. Home polish (S) — home
- "Path 1/27" → "Path · 1 of 27".
- Explore topic chips: hide "cable", "numerics" and "biophysics" under More topics. Lead with plain topics (single neuron, links, timing, rhythm, learning).
- Challenges tab:
  - Drop the redundant "Challenge" chip.
  - Use one difficulty scale (Explore has 3 dots, Challenges 4).
  - Fill the row: 4 columns at ≥ 1100 px; it leaves a 280 px hole at 1180 (`51`).

## 4. Highest-leverage polish left (what turns "clear" into "beautiful")

1. **Real time plus live wherever a number is tuned** (N2, N9, N14). Motion on the canvas is the product's hook, and today lessons mostly show stills.
2. **Voltage lanes per neuron** (N1). This one change makes 1.2, 2.1, the take-turns challenge and every two-cell lesson legible.
3. **Cell scale and composition** (N7): 72 px minimum, side-by-side layouts, clean label/dial spacing. The ghost cell in Metronome (`52`) shows how good a big cell looks.
4. **A flash that glows instead of strobing** (N3): fade from bright to the fill colour and avoid grey.
5. **The end-card moment**: the student's own neuron firing behind "Lesson done", and one line naming what they built.
6. **Explore and Challenges thumbnails**: a 120x60 render of each network's cells, or a raster sparkline. Text-only cards don't invite clicks.

## 5. Good now; must not regress

- **Live 1.1**: Pause shown on entry, dial on the canvas synced with the card slider, goal ticks in place, "It is running now: change the dial and watch." (`03`)
- **Ghost cell and ghost link**: the dashed cell "Your neuron" (`52`) and "Draw this link" (`31`). Drops on the body connect.
- **Card structure**: story → YOUR CIRCUIT NEEDS → controls → pinned action and result. The compact "Parts for this step" strip.
- **Guess flow**: options vanish on Lock in, "Your guess: …", Run to see, answer in words, a clean Scope on entry.
- **Evidence**: x-axis fitted to the run, labelled firing line, shaded check windows, labelled raster bands in canvas order.
- **Names everywhere** (Sender / Listener / Neuron A / Tiring neuron 1), "Excite · weak" on wires, the ─┤ brake.
- **Coach**: one-line problem plus one fix button, including the take-turns "a little less push (270 pA)" (`40`).
- **Light theme** end to end (`43`–`46`); one accent per screen; no stars, no dialogs.
- **Home**: Continue resumes at the right step (`44` resumed 2.1 at step 3), compact hero, one ● marker, name card after 1.1.
- **2.1's side-by-side layout** (`29`): the model for every two-part lesson.
