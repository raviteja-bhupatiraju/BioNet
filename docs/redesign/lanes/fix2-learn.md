# fix2-learn lane log (review 2, fix round 2 addendum)

Branch `fix2-learn`, worktree `dn1:~/code/BioNet-rd-fix2-learn`, display 189. Helper scripts in `dn1:~/fix2learn189/`
(`lane.sh check|build|test|testv`, `probe.sh <lesson> [PATH_SET] [seed]` = calibration via `path_probe`, `full.sh`,
`gen_rtw.py` = generator of the Remember the winner lesson).

## Done
- **R1 Learn links learn from the shelf** (`defaults.rs`): a new Learn link starts at 0.3 nS with `a_plus 0.2,
  a_minus 0.24, w_max 4` (Pavlov's calibration) and takes no share of the excitation into its target (excitation
  sharing ignores Learn links), so Food → Drool keeps the full 25 nS. Test `lesson::canvas_build::pavlov_is_passed_with_shelf_links_through_the_canvas`:
  Learn bell → drool and Excite food → drool, dragged on the canvas, pass `c5_pavlov` with no tuning; the run records
  the Learn link growing 0.3 → ~4 nS.
- **R2 Learn links look and act different**
  - Canvas: dashed wire in the Excite colour with a small "learns" mark (ring with a plus) at its middle; its width
    follows the current strength (2.5 px weak → 7 px at `w_max`); wire label "Learn · starts weak", after/while
    running "Learn · 0.3 → 4 nS"; hover "Learn link, strength 0.3 → 4 nS (it grew)".
  - Link chip and Details: a three-way `Excite | Inhibit | Learn` switch (`coach::kind_switch`, `ProjEdit::Kind`,
    `defaults::set_kind`: swaps the synapse, Learn starts weak, leaving Learn takes the shared default again). Details
    explains "A Learn link starts weak and grows when its spikes help the next cell fire."
  - Weights from the engine: **bionet-ref** accepts projection probes on `w` (`add_probe`/`state` with a projection
    id), the app sends a strength probe for every Learn link at Build (`engine::weight_probe_commands`, up to 32
    synapses sampled, half the expected count for random patterns so it works on Julia too) and `SimHistory.weights`
    keeps the mean per step (rewinds with the rest).
- **R3 Stage 5 build step**: 5.4 `build_learn` (Teacher's JSON); the build strip appears for a step that builds a Learn
  link (app.rs, minimal), showing only the Learn chip. Test `teach_a_reflex_has_the_student_add_the_learn_link`.
- **R4b firing rates on the bench**: a "12 /s" badge per group over the last second of the run (follows Rewind), on
  the free bench and in challenges / the project from their free build on; guided lessons show none (no answers to
  guesses). Small cards get the badge beside them.
- **R4c timed Random spikes**: `bionet.poisson` has `t_start` / `t_stop` (0 / 1e7, live) in the .bn, the app's
  built-in IR, bionet-ref (counter-based stream, so the spikes while on equal the untimed ones) and the Julia engine
  (CPU and CUDA kernels). Details shows **Starts at** / **Stops at** for Random spikes and Steady beat (5 ms drag
  steps, "never" for an input that never stops). Tests in bionet-ref (`timed_random_spikes_…`, `weight_probe_…`) and
  Julia `test_builtin.jl` ("timed poisson"); Julia stems json bnss proto builtin golden checkpoint plasticity: 369 pass.
- **Pattern detective** (`s5_learn/c5_pattern_detective`, level 4): A and B fire together, C 10 ms later, a hum
  (Random spikes 500–4000 ms) makes the listener fire while it learns; checks: before learning silent [0,500), after
  learning A+B fire it [4000,4500), C alone does not [4500,5000). Shelf Learn links at their defaults pass (5 seeds,
  and the canvas test `pattern_detective_is_passed_with_shelf_learn_links`: A, B grow > 1 nS, C shrinks).
- **Remember the winner** (`s4_decide/c4_remember_the_winner`, level 3, capstone before the project): the solved
  referee is given, inputs stop at 500 ms (timed Random spikes); the student adds a loop to each choice; A must keep
  firing ≥ 10/s in [700,1500) while B and C ≤ 2/s. Fast loops are bistable from 2.2 to 2.8 nS; hint 3 says "try 2.5"
  (the shelf default 0.5 does not hold). Canvas test `remember_the_winner_is_passed_with_three_loops`.
- **"When your circuit doesn't work"** (`helpcard.rs`): the Teacher's four lines in a small centred window, opened
  from the Coach's place on the canvas ("Circuit not doing its job? A checklist", when the Coach sees no problem in a
  circuit that has run) and from the hint ladder of every free build, the project included (one link in
  `lesson/panel.rs`, `LessonEvent::FixCard`). Tests `free_bench_shows_rates_and_the_checklist_after_a_run`,
  `the_project_links_the_checklist_and_guided_lessons_show_no_rates`.
- Path tests: both new challenges play through on bionet-ref (seeds 1–5) and fail when the learner does nothing
  (`path_challenges_need_the_learner`); `path.json` lists them. Guides mention the new challenges, Learn link look,
  rate badges, Starts at / Stops at and the checklist (`docs/guide/*.md`; HTML not re-rendered).

## Verified in the real app (display 189, `.scratch/redesign/shots/fix2-learn/`)
- Pavlov's bell built from the shelf: Learn bell → drool (dashed), Excite food → drool, Run the experiment: both goals
  pass with no tuning; the Learn wire thickens, its label reads "Learn · 0.3 → 4 nS", hover "(it grew)"; chip and
  Details show the three kinds; badges Bell 10 /s, Drool 10 /s; checklist link opens the card (`05`–`10`).
- Pattern detective passes with three Learn links from the shelf; C's link stays thin (`13`).
- Free bench: Random spikes Starts at 1000 / Stops at 2000 → spikes only in that second (`17`–`19`).
- 5.4 step 2 "Add a Learn link": strip with only Learn, ghost "Draw this link", label "Learn · starts weak" (`23`, `24`).
- Home Challenges: 17 challenges, "Remember the winner" on one line (`11`).

## Merge and suite
- Merged main (fix2-see, fix2-work) at `64f1669`: conflicts in app.rs (build strip: Learn links too, hidden once placed per DN4), canvas.rs (Coach accent + checklist link), canvas_build.rs (both test sets); `ProjEdit::Sign` → `ProjEdit::Kind` in fix2-work's lesson edits. fix2-work's capstone "learns a pairing" check is spike-based (no dependence on Learn defaults).
- Full workspace suite after the merge: 1734/1734 pass (3 skipped); clippy clean in the files this lane touched. Display 189 stopped.

## Decisions
- Learn links take no share of a neuron's excitation (else the bell made Pavlov's food link 2.73 nS).
- Remember the winner sits in Stage 4 ("Decide and remember"), the last challenge before Stage 5 and the project.
- Pattern detective is checked by behaviour, not weight ratios, so it runs on the built-in engine like Pavlov.
- Rate badges are hidden in guided lessons so they never answer a guess.

## Not done / known issues
- 5.1's observe line "The Learn link's strength at the end" (R2 last bullet): observe lines take spike metrics only;
  a weight metric would be a lesson-format change. The canvas shows the strength growing in 5.1 instead.
- The project hand-in, Pavlov hint texts and "Learning speed" naming are other lanes' (fix2-work, fix2-words).
- Raster band labels with rates (Teacher R4 alternative) not done: the canvas badges cover it; plots are fix2-see's.
- Shelf-default loops (0.5 nS, 5 ms) do not hold a memory; Remember the winner needs the hinted 2.5. The on state is
  fast (~250 spikes a second), as in 4.3.
