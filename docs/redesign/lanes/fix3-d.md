# fix3-d lane log (review 3, final fixes: the Teacher's M1-M5)

Branch `fix3-d`, worktree `dn1:~/code/BioNet-rd-fix3-d`, display 189. Helpers in `dn1:~/fix3d189/` (`lane.sh
check|test|build|full`) and `dn1:~/code/fix3d189/d.sh` (drive wrapper). Screenshots: `.scratch/redesign/shots/fix3-d/`.

## Done
- **M1 a wrong-kind lesson link is always fixable**
  - `coach::chip_anchor` no longer hides the chip when it does not fit under the link: `chip_place` puts it under the
    link's middle, above it when there is no room below, clamped into `canvas.shrink(8)` (None only when the middle is
    off the canvas or the canvas is smaller than the chip).
  - Details: `InspectLock.kind_open` (set when the selected link is in `run.wrong_kind`). `inspector::proj_ui` is split
    into `proj_kind_ui` (name and Excite/Inhibit/Learn, enabled when `kind_open`) and `proj_settings_ui` (strength,
    more settings, Delete: still locked). `lesson_filter_edit` already accepted the Kind edit.
  - Build strip (app.rs, DN4): a slot link drawn with the wrong kind keeps the strip and its link kinds until it is fixed.
  - Goal text names the link (`structure::fix_kind_goal(lesson, slot, inhibit)`): "The link from Referee to Choice C
    should be a brake: click it and pick Inhibit."
  - Tests: `coach::the_chip_stays_inside_the_canvas`; `canvas_build::every_guided_link_drawn_with_the_wrong_kind_can_be_fixed`
    draws every guided link of 3.1, 3.3, 3.4, 4.1 and 4.4 with the other kind on the canvas, clicks away, clicks the
    link again and fixes it: at 1440x900 through Details, at 1180x800 through the chip (a lesson at 1180 wide has no
    room for Details). Also checks the named goal and that the strip offers the needed kind.
- **M2 Coach and memories**: P002 (`problems.rs`) checks `held_by_own_loop`: the group is on a loop of excitatory links
  back to itself and every busy excitatory input comes from that loop (its cue has stopped). Then it is an Info note
  with no fix: "A memory loop keeps "X" firing very fast" / "Nothing else drives it now: its own loop keeps it on, as
  a memory does. Real memory cells fire slower, a few tens of times a second." A group still driven by its cue keeps
  the "out of control" warning and the Halve fix. Concept `rate_vs_spikes` now says that a memory loop can fire that
  fast here. Test `p002_spares_a_memory_held_by_its_own_loop`. Not retuned: calmer memory circuits (4.3, 4.4, Light
  switch, Remember the winner, project) are left for later, as the review suggests.
- **M3**: `c4_remember_the_winner` is Stage 4's first challenge in `tutorial/path.json` (shown and counted on the stage
  card: "0 of 5 done", "+ 3 more challenges"); Pavlov stays first in Stage 5. Home counts the first challenge, so no
  code change was needed.
- **M4**: a written step with `run_ms` runs (`lesson::run::reflection_runs`, used by `step_needs_run`, `step_runs`,
  `has_action`, `step_action`). The project's `test` step has `run_ms: 4000`: a pinned "Run the experiment (4000 ms)"
  (the bar's Run does the same), then one line per neuron group, "Neuron 1: 8 times a second at the end of the run"
  (`LessonUiCtx.group_rates`, from `canvas::group_rates` over the run's last second, so it matches the badges). The
  prompt says to note the number before and after from that run. Test
  `the_project_test_step_runs_four_seconds_and_says_the_rates`.
- **M5 teacher guide** (`docs/guide/teacher-guide.md`): the 9-period plan (Remember the winner in period 7, Pavlov in
  8, project build/test/explain in 9; eight-period and six-period variants); Remember the winner as Stage 4's challenge
  and the template for projects; new **4b. When a pair is stuck** (the checklist card and a one-page crib of all 17
  path challenges: key move and number); measuring tools in §3 (rate badges, Starts at / Stops at, the checklist);
  §5 the 4 s test run; §6 what **Open the network** opens (the design as it last passed; the tested variant is in the
  file as `network_after_test`); a line on the Coach's memory note. HTML re-rendered with pandoc for teacher-guide,
  student-guide and install-and-troubleshooting (same command as `scripts/build-docs.sh`, without its `rm`).
- **Coordinator addition, flash wording**: fix3-b made fast firing a steady glow. 1.1's explanation now reads "Each
  time the cell lights up, that is a spike: a tiny pulse about 1 ms long. Fire it slowly to see each one. Spikes carry
  everything you think and feel." (card word limit); student guide (§first spike, canvas) and the install
  troubleshooting row say "lights up" / "glows steadily". Left: the Textbook track's welcome lesson (u00) says "Each
  dot that flashed" (not a path lesson).

## Verified in the real app (display 189, Julia engine available, fresh profile)
- Home: Stage 4 card lists "Challenge: Remember the winner", "+ 3 more challenges" (`02`).
- 4.1 Add the referee: Referee → Choice C drawn with Excite routes along the canvas bottom; the goal reads "The link
  from Referee to Choice C should be a brake…", the strip comes back with Excite / Inhibit, the chip shows above the
  link (`06`). After Escape, clicking the link again shows the chip and Details with Excite / Inhibit / Learn enabled
  (`08`); Inhibit in Details ticks the goal (`09`).
- Open project, Something else, two Neurons + Random spikes: Test a prediction shows "Run the experiment (4000 ms)";
  the run stops at 4000 ms and the card says "Neuron 1: 8 times a second at the end of the run", matching the badges
  (`18`, `20`).

## Commits and suite
- `e91fd66` M1; `b2b4f3a` M2-M5 + flash wording; merges of main (fix3-b, then fix3-c).
- Full workspace suite: 1749 passed before the last merge; after merging main (fix3-c): 1756 passed, 3 skipped.

## Underdog (coordinator follow-up)
- The old hint 2 ("a second, strong link from input C to choice C") was refused by fix3-a's duplicate-link rule, and
  C's links are pinned lesson links. New hints lead to a **relay**: (1) more drive for C from somewhere other than its
  input's rate; the links already there are fixed, but you may add a group; (2) a Neuron with How many 20, Input C →
  relay → Choice C; (3) Input C → relay strong (try 10), relay → C about 4. Calibrated through the canvas on the
  built-in engine: shelf strengths (3 and 0.5) fail; Input C → relay 8-15 with relay → C 3-6 passes (C 48-116 /s,
  A ≤ 2.75 /s), except 8 with 3. A brake on A instead never passes (A falls silent, but C stays at about 7 /s).
- Solution network: `boost_c` replaced by the relay group (20 cells) and its two links, with the canvas's own patterns
  (FixedProb 0.1 from the 100 inputs, all-to-all into C). Teacher-guide crib row updated; HTML re-rendered.
- Test `canvas_build::underdog_passes_from_its_hints_through_the_canvas`: builds the relay with shelf clicks and drags,
  checks the lesson's links are untouched and that shelf strengths fail, then hint 3 passes. Path tests green.

## For the coordinator (not fixed here)
- At 1180 px wide a lesson has no room for Details: the chip is the only way to switch a link there (it is now always
  shown).
