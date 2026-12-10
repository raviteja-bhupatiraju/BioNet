# Review round 3 (final): Designer

Tree `BioNet-review3`, display 172 (now stopped). About 90 interactions. I drove:
- the first run, from a fresh profile, and all six steps of 1.1 plus its end card;
- 1.2 steps 1–2, 1.3 step 1, and 2.1 steps 1–3 in both themes;
- 5.4 (Pavlov) steps 1–3: drew the Learn link and watched it learn;
- the free bench twice (dark at 1440; dark at 900 and 1180 with Lab tools on and off);
- the Metronome challenge at 900x600, light;
- Home: Path, Challenges and Explore.

Window sizes were 1440x900, 1180x800 and 900x600. Screenshots are in `.scratch/redesign/shots/review3-designer/`:
- `NN-*.png` are single screens;
- `m*.png` are burst montages (frames 100–200 ms apart), used for the flash checks.

As before, the 1440 shots lose about 22 px at the bottom to the drive setup's title bar. Helper scripts are in my scratchpad `designer3_172/`.

## 1. Verdict

1. **About 87% of the way to the goal, up from 80%.** Stages 1–2 now teach on their own:
   - 1.1 is live, the end card shows the student's own neuron firing, and runs play in real time (I measured 5.9 s of sim in 5.9 s of wall time);
   - 2.1's slow-motion run and the zoomed lane for each neuron finally make cause and effect visible (`26a`, `31`);
   - Pavlov's Learn link visibly thickens while it learns (`39a`/`39b`).
2. **One safety item is left, and it blocks use with students: the anti-strobe fix covers only the spike flash, not everything that pulses.**
   - Groups of dots still flash pure white in unison: 1.3 opens with 20 cells firing in step at 39 a second (`m53`).
   - Input dots light up 60% at any rate.
   - The voltage fill of every fast-firing cell empties and refills like a strobe (`m15`).
   - On a classroom projector these are large, bright and above 3 Hz.
3. **Small screens still break the key moment.** At 900x600, 2.1's Voltage strip falls back to one shared plot, so the listener's bump is a flat line again (`61`). The Metronome controls sit under the pinned block (`74`).
4. **Craft is about 88%.** The leftovers are free-bench polish:
   - rate badges float away from their parts and overprint names ("Steady 10 /s 1", `68`/`69`);
   - the Coach bar covers the cells it talks about (`48`);
   - links route off the canvas (`49`);
   - a developer-speak Save dialog still appears (`70`).
5. **Words are close.** "Just watch: there is nothing to change here." is still the whole story on 1.1 step 3, 1.3, 2.1 and 5.4 (DN13). "firing threshold" is still in the raster's empty text. The breadcrumb reads "My network: My network 2".

## 2. DN1–DN17 status

| Item | Status | Evidence / what's left |
|---|---|---|
| DN1 voltage lanes | **Fixed at ≥1180, not fixed at 900** | 2.1's listener bump fills its zoomed lane with a "zoomed in" tag (`31`, `58b`, `59`). In 1.2, A and B get a lane each (`23b`). **At 900x600 the strip is under `LANE_MIN_H` (34 px, `plots.rs:430`), so it falls back to the shared plot and the bump is flat (`61`).** Small: each lane's name tag ("Neuron A −62.3 mV") sits on the trace, and the firing line is grey in one lane and amber in the other (`23a`). |
| DN2 real-time runs | **Fixed** | Wall clock = sim clock. 2.1 shows "Slow motion: 60 ms takes 0.6 s." (`26a`). The x-axis switches to seconds after 10 s ("42.0", `14`). Below 10 s it still shows "1900 2000…" absolute ms, which is acceptable. |
| DN3 no strobing | **Partly. Must-fix below (M1)** | A single cell above 3/s gets the outline glow, not a white disc (`03`, `m15`). Still flashing: group dots (`canvas.rs:~545`, `flash_level` with no 3 Hz gate, `m53`), input dots (`lit = full.max(0.6*glow)`, `canvas.rs:533`), and the voltage fill, which resets at the firing rate (`m15`, `m82`). In light theme the glow is olive/khaki (`m82`), which reads as "sick", not "fired". |
| DN4 card at 900x600 | **Partly** | 2.1 folds the story to "More ›" and the result fits, but the explanation is only reachable by scrolling inside the pinned block (`60`, `62`). "Go deeper ›" is half-clipped (`60`). Metronome: the Push slider sits under the pinned block and you must scroll the card to reach it (`74`, `75`). The "Not yet" box is clipped (`76`). The bar moves Speed and Lab tools into ⋯ (`73`), but drops the breadcrumb and step dots. |
| DN5 result lines | **Mostly fixed** | No "we measured", true minus signs, "0.8 mV above rest" (`31`). Left: "The listener stays at rest: 0 mV above rest" (`26b`), "fires at least one spike: 20 spikes" (`03`), "How often Neuron A fires after it settles: 29 times a second" (`23b`). |
| DN6 "IN THIS STEP" | **Fixed** | Gone in 1.2 (`21`). |
| DN7 cell size / dial vs name | **Partly** | Names clear the dials. Cells are about 90 px at 1440 in lessons. Still below 72 px: Drool in 5.4 (about 58 px, `33`), all cells at 900 (about 55–60 px, `60`, `65`), and the free bench with Lab tools on (`68`). A single-neuron input (Steady beat, Food) draws as a large empty card with a 4–6 px dot (`33`, `67`). |
| DN8 pink / colour identity | **Partly** | The toast "Neuron 1 only brakes now, so it turns pink" works (`49`), and the second neuron of the same colour gets a double outline (`20`). Left: a brake cell is the same pink as the Inhibit wire (`49`), and other cells silently swap colour when one turns pink (Tiring neuron 1 went cyan → blue, `48` → `49`). |
| DN9 dead neuron | **Fixed** | Step 4, step 6 and the end card run live at the student's push (`11`, `16`, `18`). |
| DN10 light traces | **Fixed** | `58b`, `59`. |
| DN11 live axis | **Fixed** | Seconds after 10 s (`14`). |
| DN12 1.1 shape guess | **Fixed** | 300 ms at 220 pA gives a readable sawtooth and "−50 mV" (`07b`). |
| DN13 checkpoint stories | **Not fixed** | "Just watch: there is nothing to change here." is the whole story of 1.1 step 3, 1.3 step 1, 2.1 step 1 and 5.4 step 1 (`08`, `25`, `41`, `33`). |
| DN14 live tuning challenges | **Not fixed** | Metronome still needs Run captures, and a failed one shows a **red ✗** plus an amber warning box (`76`). The red ✗ is a regression of D8. |
| DN15 micro-typography | **Partly** | Fixed: key words on one muted line, one hint affordance, no "Hint" at top right. Not fixed: hanging indent (`08`, `27`: "second"/"Listener" wrap under the circle), "Push (pA)", monospace "0 pA", tooltips covering the part's own name (`20`, `48`, `65`, `72`), the link chip carrying into the next step (`29`). |
| DN16 word leftovers | **Partly / regressed** | Home window title is "BioNet" (fixed). `plots.rs:642` still says "no neuron has reached its firing threshold" (`02`, `26a`). The 1.1 step 4 key word is still "threshold" (`11`). **Breadcrumb regressed:** "My network: My network 2" (`67`), because `app.rs:1290` only special-cases the exact string "My network". |
| DN17 Home polish | **Not fixed** | Still there: "Path 1/27"; the "Challenge" chip on every challenge card; 4 difficulty dots on Challenges vs 3 on Explore; a 280 px hole in a 3-column grid at 1440 and 1180 (`55`, `77`); Explore chips leading with biophysics / cable / numerics (`56`). |

Summary: **7 fixed** (DN2, 6, 9, 10, 11, 12, plus DN5 mostly), **7 partly** (DN1, 3, 4, 7, 8, 15, 16), **3 not fixed** (DN13, 14, 17). **2 regressions:** the breadcrumb, and the red ✗ on failed challenge checks.

## 3. Must-fix before students

### M1. Remove every above-3 Hz full-area flicker (photosensitivity) — canvas — S–M

- **Evidence:**
  - `m53`: the 1.3 grid of 20 cells turns pure white together. They fire in perfect step at about 39 a second, and this is the first group a student meets.
  - `m15` / `m82`: a single cell's blue voltage disc (about 120 px) collapses from full to empty at each spike: 22 times a second in 1.1 step 5, and on any fast free-bench cell.
  - `m51`: Random spikes and Bell input dots flip between amber and cream on every spike.
- **Why it blocks:** WCAG 2.3.1 sets a limit of 3 flashes a second. Projected in a classroom, these areas get much bigger than the screen-size exemption assumes, and one student with photosensitive epilepsy is enough.
- **Fix:**
  1. Group dots (`canvas.rs`, the `Lod::Circles` / `Lod::Dots` loop that uses `history.flash_level`): pass each cell through the same gate as `seen_flash` (full flash only when its spikes are ≥ 1/3 s apart, and never under Reduce motion). Otherwise tint only the dot's outline. A synchronous group above 3/s should read as a steady lit grid, not white pulses.
  2. Input dots (`canvas.rs:533`): `lit = flash.full` only. Use the glow for a ring, never the fill.
  3. Voltage fill (`neuron_fill`, `paint_cell`):
     - while a cell's on-screen spike gap is under 1/3 s, draw the fill from a smoothed voltage (exponential, τ ≈ 150 ms, reset ignored);
     - at most, let the fill drop over 120 ms;
     - so fast firing shows a steady, nearly full disc with a glowing outline.
  4. Light theme: the glow colour is "kind colour lifted toward spike_flash", which gives olive on cream (`m82`). Use the kind colour lightened toward white at 60% instead.
  5. Add a test that samples every element's luminance over 1 s of a 40 Hz synchronous group and asserts no more than 3 transitions above 10% luminance.

### M2. The 2.1 bump must survive 900x600 — shell (plots) — S

- **Evidence:** `61`. Below `LANE_MIN_H` the Voltage strip goes back to the shared plot and the listener is flat. 900x600 is the classroom-laptop size this round was asked to hold.
- **Fix:** when the lanes don't fit, keep **one** lane for the focused neuron. In a lesson, focus the neuron the current step observes (2.1: the Listener). Give it the whole strip with the small-change zoom and "zoomed in". Show the others only as name chips that switch focus on click.

### M3. The pinned block must not hide the step's own controls or explanation — shell (`lesson/panel.rs`) — S

- **Evidence:**
  - `74`: in Metronome at 900, the Push slider sits under the pinned block.
  - `60`: in 2.1 at 900, "Just after the sender's spike, the listener's line bumps up…" is reachable only by scrolling inside the pinned block (`62`).
  - `76`: the "Not yet" box is clipped.
  - `60`: "Go deeper ›" is half-clipped.
- **Fix:**
  1. Leave the "Nothing makes your neurons fire yet…" Coach line out of the pinned block. The canvas Coach already says it.
  2. Under 650 px of card height, put the result text in the pinned block and move Run up into the card as a compact button.
  3. Never let a clipped line show. Fold "About this lesson" and "Go deeper" into a single "More ›" row.

### M4. Rate badges must belong to their part — canvas (fix2-learn) — S

- **Evidence:**
  - `68`/`69`: the badge overprints the name: "Steady 10 /s 1", "St 10 /s beat 1".
  - `50`/`66`: neuron badges float 40–60 px off their cells, one top-right and another top-left, so "7.0 /s" sits nearer Neuron 1's dial than its own Tiring neuron.
  - The format flips between "9.0 /s" and "10 /s" every frame (`m51`).
- **Fix:**
  - one anchor rule: for a cell, a pill just below its name label; for a card, at the right end of the header, after the name, never over it;
  - always whole numbers ("7 a second" on hover);
  - the text "7 /s" in the kind colour;
  - update at most 4 times a second.

### M5. Stop the Save dialog in front of a student — shell (filemenu) — S

- **Evidence:** `70`: opening a challenge from Home with Lab tools on gives "Save 'My network 2' before starting the lesson? Recorded results have not been preserved. Save an experiment with the network and recordings…" with three buttons. Lab tools persists, so a curious student who toggled it once gets this forever.
- **Fix:** `filemenu.rs:211` should keep the network silently, as it already does for learners. Ask only when the *recordings* are dirty and the user is in the Textbook track. Also make Lab tools reset to off when a path lesson or challenge opens.

### M6. Breadcrumb regression — shell — S

- **Evidence:** `67`, `app.rs:1290`.
- **Fix:** show `network_label(title)` alone; never put "My network: " in front.

## 4. Later polish, ranked

1. **DN13 stories.** One line per checkpoint:
   - 2.1: "Sender gets a steady push. Listener gets none, and nothing joins them yet. Run and watch both."
   - 1.3: "Twenty copies of the same neuron, same push. Run: do they march together?"
   - 5.4: "Ring the bell alone first. Does the dog drool?"
   - Merge 1.1 step 3 into step 2's answer (it repeats the run).
2. **"That flash was a spike"** (1.1 step 1 explanation, `03`, `83`). At most pushes the student now sees an outline glow, not a flash. Make it "That glow was a spike…", or let the *first* spike of a lesson always get the full flash: one flash is safe.
3. **Coach bar and the "A checklist" pill cover parts** (`48`, `50`, `66`). Lay the canvas out with a reserved 56 px bottom band while the Coach shows, or place the bar in the canvas corner with no parts nearby.
4. **Links route off the canvas** (`49`: the Neuron 1 → Tiring neuron 1 Inhibit link loops out under the Scope). For a backwards link, route above the parts within the view, and refit so every wire stays visible.
5. **The link chip shows Learn in Stage 2** (`28`) and stays open into the next step (`29`). Hide Learn until Stage 5 (or until the student has seen it). Close the chip on step change.
6. **One-cell inputs as big empty cards** (Food, Steady beat 1: `33`, `67`). Draw a one-cell input as a compact "source" glyph (a 48 px rounded square with the input icon) instead of a 100x130 card with a 6 px dot.
7. **Rest-level fill reads as "lit"** (`79`/`81`). At 160–170 pA the cell sits full and blue with no spike for seconds, so students will think it fired. Map the fill so the last 2 mV below the firing line are visibly *not* full (a 0.85 cap with a gap), and full only at a spike.
8. **DN14 live tuning challenges**, and no red ✗ on a failed check (`76`). Use the neutral "Not yet: 57 a second (goal 45 to 55)".
9. **DN17 Home:** "Path · 1 of 27", drop the "Challenge" chip, one difficulty scale, 4 columns at ≥1100 px, plain topic chips first ("single neuron · links · timing · rhythm · learning"). Also hide "Hand in" on a challenge that isn't solved (`77`).
10. **DN15 leftovers:** hanging indents on goal lines; "Push" with a muted "pA"; tabular sans digits in value boxes; tooltips offset so they never cover the part's own name.
11. **Words:**
    - `plots.rs:642` → "No spikes yet. Give it a bigger push or a stronger link."
    - the 1.1 step 4 key word "threshold" → "firing line";
    - "stays at rest: 0 mV above rest" → "stays at rest ✓";
    - "fires at least one spike: 20 spikes" → "It fires ✓";
    - in the status bar, the amber "History full: only the newest 200,000 samples per trace are kept" → hide it outside the Textbook track;
    - the Learn hover's "Each spike arrives 1 ms later" → hide it below Stage 5.
12. **The free bench at 900** (`64`): "Browse examples…" overlaps the link tiles. Pin the footer below the shelf scroll area.
13. **The Learn link** (`36`): the chip covers the Learn wire's own "learns" mark and the Food wire; put the chip below the midpoint of the selected wire on the side away from other wires. Where an Excite link and a Learn link end at the same input dot, offset their last 20 px so the two stay distinguishable.

## 5. Accessibility notes

- **Photosensitivity:** see M1. That is the only safety issue I found.
- Reduce motion exists and turns the full flash into the glow. It does not touch the fill sawtooth or the group flashes. M1 covers both.
- Colour: Neuron A and B, and Sender and Listener, now differ by a double outline as well as colour (good). Brake identity is pink cell + pink wire. Add the ─┤ shape on the cell outline too, so that colour-blind students get it from shape alone.
- Text contrast is fine in both themes. The muted hint text on cream ("Need a hint?", `78`) is about 3.9:1, which is borderline; darken it one step.
- Keyboard: not tested this round.

## 6. Good now; must not regress

- **Live 1.1, real-time runs, and the live end card** with the student's own neuron (`03`, `18`).
- **2.1 at ≥1180:** slow-motion run, zoomed listener lane, "0.8 mV above rest" (`31`, `59`).
- **The guess flow:** Run disabled until Lock in (`05`).
- **Pavlov:** a dashed Learn wire with a ⊕ mark, thickening while it learns; hover "strength 0.3 → 4 nS (it grew)" (`39b`, `40`). This is the best "watch it learn" moment in the app.
- **Spikes travel visibly along wires** (`m51`, frame 3).
- **The brake toast**, Coach one-line fixes, Timed run in Lab tools, Speed and Lab tools in ⋯ at 900.
- **Light theme end to end**, one accent per screen, Home's compact hero and name card.

## 7. Design state of the product (for the owner)

BioNet now looks and behaves like one calm, coherent product. A newcomer gets a live neuron in the first minute, every run plays at a speed you can watch, and the key lessons show cause and effect on screen. The 2.1 "message across the gap" bump and Pavlov's link thickening as it learns are genuinely good teaching moments. Both themes are clean, with one highlighted action per screen and plain names everywhere.

Before students use it, one safety fix is needed. Some things still flicker faster than three times a second: groups of cells, input dots, and the fill of fast-firing neurons. That has to go before it is projected in a classroom.

Two layout fixes are needed for small laptop screens. The key voltage bump disappears at 900x600, and the guide card hides its own controls there.

Everything else is polish:
- a few one-line stories still say "Just watch: there is nothing to change here";
- badges and Coach bars on the free bench overlap the parts;
- Home is not quite tidy yet;
- some challenges still need a Run press where a live dial would do.

I would put it at about 87% of the goal. After the six must-fixes (about two days of focused work), I would be comfortable handing it to a class.
