# fix2-words lane log (review 2, fix round 2)

Branch `fix2-words`, worktree `dn1:~/code/BioNet-rd-fix2-words`, display 188.

## Done
- **R5 Calm the crowd**: calibrated through the canvas path on the built-in engine. Shelf-default brakes that only
  listen to the crowd always fire in step with it (crowd 15-25 a second, gaps CV 0.2-0.5: never "irregular"), whatever
  the brake strength (grid in the probe, 4 seeds). What passes robustly: the brakes also get the Input and brake each
  other (the solution's wiring), with Input -> brakes at about 1 nS (0.9-1.1 passes, 50-200 brake cells). Hints now
  lead there: (1) Neuron, How many 100, crowd -> brakes, brakes -> crowd Inhibit; (2) Input -> brakes and an Inhibit
  loop on the brakes (drop on their own input dot); (3) "make Input -> brakes stronger: try 1". Test
  `canvas_build::calm_the_crowd_passes_from_its_hints_through_the_canvas` builds it with clicks and drags, checks that
  shelf strengths alone fail, then hint 3 passes. Under pressure is a tuning step (no shelf parts), unchanged.
- **R6**: optional top-level `remember` in the lesson format (`bionet-lesson` `Lesson.remember`); the end card shows it
  whole, falling back to the first sentence of `correct_view`. Remember lines for every path lesson and challenge
  (Teacher's table for Stages 3-5 and challenges; Stage 1-2 and the project written in the same voice). Challenges get
  a past-tense `recap` line ("You built a referee that picks a winner on its own."), so `learning_goals` stay as the
  teacher's goals. End-card overline: "Challenge done" / "Project done". The writing lint covers `remember`.
- **R7**: a guided-build link drawn with the other kind connects but keeps the drawn kind; its goal reads "This link
  should be a brake: click it and pick Inhibit." (or Excite), the ghost arrow says "Click it, pick Inhibit", and
  the chip's Excite | Inhibit is allowed on that pinned link. Once switched, the link becomes the lesson's link exactly
  (no doubled strength). `structure::slot_wrong_kind` in bionet-lesson grades it, so a run's report agrees. Build
  texts of 3.1, 3.3, 3.4, 4.1, 4.4 ask the student to pick the kind instead of naming it.
- **R9**: Details says "Learning speed" / "Forgetting speed" for `a_plus` / `a_minus`.
- **Pavlov hints** (R1 content): Food about 25, the dashed Learn link starts weak, weaken it to about 0.3.
- **Project** (R4 content): build goal and Test-a-prediction prompts as the Teacher wrote them (numbers before and
  after), key words say "link" (not "synapse"), model answer with numbers.
- **DN5 result lines** (`lesson/text.rs`): no "we measured"; passed checks show their text, plus the value only when
  the text does not already say it; failed checks "… Not yet: 17 times a second each"; observations hidden before the
  run, no time windows ("after it settles" for rates measured after a start-up); whole numbers ("2 times a second",
  "less than once a second"), true minus "−50 mV", and a small bump reads "0.8 mV above rest" (2.1).
- **Critic N5 (latch)**: a live step keeps grading after it is done, so the tick goes and the number follows the dial
  (the step stays done). Live steps never show a red mark.
- **DN12 / 1.1 guess**: the shape guess runs 300 ms at 220 pA (about 25 a second, a readable sawtooth) and observes
  the highest voltage, not the rate.
- **Critic N4 (1.3)**: the explanation says the neurons no longer march in step and some spikes line up by chance
  (they share raindrops); the narrative says "its own mix of random drops".
- **Words**: no "bursts" on cards (Walker check "Each neuron fires in groups of spikes", 3.4, 3.1); Walker end card
  via Remember; "Tiring per spike" without the "pA" label; undo toasts use shelf and plain names ("Undid: Add Neuron",
  "Change Push").

## Outside my files (minimal, in commit messages)
- `lesson/panel.rs` (fix2-see): build-goal text comes from the live goal (R7 text); `result_line` call takes the mark
  and skips an observation without a value.
- `app.rs` undo labels; `inspector.rs` Tiring label; `docs_panel.rs` learning labels; `lesson/edit.rs`, `ghost.rs`,
  `run.rs`, `live.rs` for R7 and the latch.

## Not done / left
- DN13 (one-line story on checkpoints instead of "Just watch") needs a story field on checkpoints and a panel change
  (fix2-see's file); not done. DN14 (live tuning challenges) not done.
- Rate badges / Learn link look (the project and Pavlov hints refer to them) are fix2-learn's.

## Merges and verification
- Merged main twice (fix2-see + fix2-work, then fix2-learn). Kept main's Verdict result lines, DN7 fit, Starts/Stops
  at; added Remember lines to Remember the winner and Pattern detective; re-rendered the HTML guides (only student
  and teacher guides changed). Full suite after the last merge: 1734 passed, 3 skipped (incl. bionet-tutorial-check).
- In the real app (display 188, Julia engine): built Calm the crowd myself from the hints (hint 1 fails with a regular
  beat, "Not yet: 18 times a second each"; after hints 2 and 3 it passes at 9 a second, irregular); end card shows
  "CHALLENGE DONE", the past-tense recap and the Remember line. 3.4 Link the pair: an Excite link snaps with the goal
  "This link should be a brake: click it and pick Inhibit."; switching to Inhibit ticks it at the lesson's 20 nS.
- Found while playing (canvas, not fixed): a link from Input to the brakes is drawn on top of the Input -> crowd line,
  so a student can't see it and may draw it twice (that doubled drive and made the crowd too quiet until removed).
