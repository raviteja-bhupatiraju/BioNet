# Designer response to review round 1 (Critic, Teacher, fix assignments)

Short, by topic. "Agree" items are not repeated; only disagreements, gaps and specs follow.

## 1. Where I disagree

**Live running in 1.1 (D1 / F11).**
- The Teacher reports the 1.1 dial "fires at about 190 pA live" and that "Make it yours ticks live". The Critic and I saw the opposite on a fresh profile: clock at 0 ms, nothing moves, and bar Run starts a capture (my `11/12-dial-*.png`, Critic `#03`, `#12`). The Teacher most likely had the sim already running from an earlier Run.
  - The definition of done must be measured on a fresh profile with **no Run press**.
- Reject the Critic's fallback ("otherwise change the card to '…then press Run'"). Live is the design (D10), and the engine code exists. The fallback would make the first-run experience permanently worse.
- Spec for fix-live:
  1. Entering a `live` step starts free running at **1×, whatever the saved speed is** (see §2: speed persists).
  2. The bar shows `❚❚ Pause`, and the card has no Run button.
  3. The accent goes on the dial.
  4. Leaving a live step pauses the sim.
  5. A Predict step opens paused, with the Scope cleared.
  6. The "Run a 0.5 s test" link stays as a quiet fallback under the goal.

**Shelf vs guide card in build steps (D6 / T2 / F18).** All three of us agree the card loses today. I pick one option and reject the other:
- **Reject** the Teacher's "fixed 150 px shelf strip". At 150 px the strip still shows greyed tiles that aren't needed and still takes about 25% of a 900 px column.
- **Adopt:**
  1. On `build` steps the shelf is replaced by one row of **only the parts this step needs** (the ghost's parts), 56 px tiles under the label "Parts for this step". No search, no LINKS help, no More parts.
  2. On `free_build` steps, show the allowed tiles in at most 2 rows (≤ 120 px), with the search hidden.
  3. The card's step action (Run / Lock in) and the latest result are **sticky above Back/Next**.
  4. After a graded run, auto-scroll the card to the result.
  5. Drop "PARTS YOU CAN USE" chips whenever the strip is visible (F18).
  6. Card order: eyebrow → title → story (≤ 3 lines) → checklist → controls → action → result.
- The full shelf returns only on the free bench.

**Guess steps (my D9 vs Teacher T1).** I concede to the Teacher. Keep **guess → build → observe**, with `observe: []` and "Locked in…" texts. One addition for engine/fix-words: the graded run on the build step must **close the loop on that same card**: "You guessed: *Fire a spike too*. It rose less than 1 mV: one link is a small message." Otherwise the guess is never answered.

**★ on challenges (F20).** Agree with the Critic that ★ reads as the retired stars. Replace it with the word chip `Challenge` in `text_muted` (rows already say "Challenge:", so drop the glyph). Not a new icon.

**Units (F10 "hover gloss on every unit").** A gloss is not enough. In learner controls the unit stays secondary: "Push 250" with a 12 px grey "pA" and a gloss on hover. Links never show nS until More settings is opened. The Strength slider shows weak / medium / strong ticks with the number small.

## 2. What all three of us missed

1. **Speed persists across lessons and the free bench.** I set Slow motion in 1.1 and it was still 1/10× on the free bench (`50-freebench.png`). A live step at 1/10× looks broken. Reset to 1× on lesson start and on New.
2. **Colour collisions.** Success ✓ green, Excite-link green and the second canvas group (listener) are the same green, and the selection ring is accent violet on top of the kind colour.
   - Second group colour → teal `#2BB3C0`.
   - Excite stays `#009E73`.
   - Success ✓ stays green but is only ever used in the card.
3. **Reduce motion and accessibility.** Nobody checked that the dial pulse, the spike flash halo, the replay and the card slide respect `reduce_motion`, or that the ghost/goal state has a non-colour cue. Fix-visual: honour `reduce_motion` in every new animation, and give the ghost a dashed pattern as well as colour (already true; keep it).
4. **Undo inside build steps.** Untested: undoing a filled ghost should restore the ghost and untick the goal, never leave a half-state. One test in fix-build.
5. **Lesson network framing on step entry is also a content problem.** Path layouts were authored for the old dot-grid sizes. The cell glyph is about 3× larger, so even with fit-to-view, lesson pops sit far apart and draw small. Fix-build: fit, plus a minimum cell size of 72 px on screen. Content: tighten `layout` coordinates in Stage 1–2 lessons to ≤ 400 world units apart.
6. **Window title dirty bullet for learners** ("My network 2 •"). There is no saving for learners, so drop the bullet when Lab tools is off.

## 3. Assignments that are wrong or under-specified

- **`lesson/panel.rs` is edited by three lanes** (fix-build D6 order and sticky action, fix-live T14/D18 icons and resets, fix-words texts). Give **fix-build** ownership of the container and order. The others touch only the text and icon functions, and merge after fix-build's first push.
- **Raster is split.** D12 (room and labels) is in fix-live, T16 (row order along links) in fix-visual. Move T16's raster ordering to **fix-live**: one owner for `plots.rs` raster bands.
- **D5 (accent) is in fix-build only, but half of it is outside lessons**: Scope pill, Explore chips, segmented controls, violet text links, difficulty dots. Give the non-lesson parts to **fix-visual**.
- **D2 "step focus highlights" is open-ended.** Tell fix-live to ship the four automatic behaviours (x fits the run; y auto-zooms below 3 mV of movement; firing line labelled "firing line" on lesson voltage plots; slow replay for captures ≤ 200 ms) and **not** a new schema field this round.
- **Firing line naming spans fix-live (plot line) and fix-visual (cell ring, D11).** Both must use the word "firing line" and the same 2 px dash style. Fix-words updates the glossary alias (D17).
- **F19's "recompute fan-in when a second link joins"** is a defaults change in `defaults.rs`. It belongs to **fix-build** (with F8), not fix-live.
- **F7 Restart is under-specified.** It should be a bench-bar button `⟲ Restart` between Step and Run, learner-visible. It resets t = 0, keeps all edits, clears traces, asks nothing, and is disabled while nothing has run.

## 4. Top 5 must-pass checks for review round 2

1. **Live first spike.** Fresh profile → Start → without pressing Run, drag the dial. The clock advances and the body fills and flashes within 1 s, the bar shows Pause, and the step ticks with no capture. Repeat after setting Slow motion in a previous lesson: it still opens at 1×.
2. **Build steps never hide the work.**
   - At 1440x900, 1180x800 and 900x600, in 1.2, 1.3 and 2.1, the ghost and every built part are fully on screen without zooming.
   - Details does not open on add.
   - At 1180x800 the checklist, the step action and the last result are visible without scrolling the card.
   - A link dropped on the target's body connects.
3. **2.1 reads as cause and effect.**
   1. Guess → "Locked in" (no verdict).
   2. Draw the link → Run.
   3. The Scope x-axis spans 0–60 ms, and the listener's bump is at least 30 px tall on screen.
   4. The same card answers the guess in words.
   5. Canvas, raster, legend and Details say Sender / Listener.
   6. No "measured 0.00" or decimals anywhere in the card.
4. **Design is possible.** Take turns built on a blank bench from shelf defaults, through the canvas (not the stored solution), alternates. If it doesn't, the Coach names the fix. The same circuit passes Walker and the Open project check, and no red engine toast appears in any challenge.
5. **One accent and one theme.** Over 10 screens (Home Path, Explore, 1.1 step 1, 1.2 step 1, 2.1 step 3, Metronome after the drop, free bench, Lab tools on, light theme bench, 900x600 lesson), there is exactly one accent-filled control and it is the real next action. In light theme the canvas and plots are light.
