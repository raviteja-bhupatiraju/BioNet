# Lane fix2-work (fix round 2)

Branch `fix2-work`, worktree `dn1:~/code/BioNet-rd-fix2-work`, display 186. Theme: student work is never lost; run
controls are honest; the capstone checks the design.

## Done
- **N1 (P0) work loss** (`handin.rs`): the work file now keeps the layout (`view`, the `.view.json` state next to
  `network`), each written answer with `submitted` and the behaviour `choice`. `restore_work` puts parts back where
  they were, puts back every answer (submitted ones as the step's answer and result, drafts in the box) and the
  pick, and records the snapshot signature so reopening never rewrites the file. The teacher's "Open the network"
  loads the student's layout (no Tidy, no mirror). Regression test
  `canvas_build::the_open_project_comes_back_with_its_answers_and_layout` (Home → project → design sheet → build →
  pass → draft → Home → Continue: same step, answers, draft, positions, file bytes; teacher view same layout).
- **T5** hand-in keeps the design: `HomeState.passing_design` = network + layout at the last passing run of a step
  where the student builds; the hand-in's `network` is that design, `network_after_test` / `view_after_test` hold the
  circuit after the test step when it differs (the work reopens with the latter).
- **N2 guess steps**: before Lock in, the bar Run / Step / Restart are disabled ("Lock in your guess first…"), Space
  and `.` toast the same; after Lock in the bar Run is the card's "Run to see". Test `a_guess_step_runs_only_after_lock_in`.
- **N6 free-bench runs** (`testrun.rs`): Restart on the free bench (no lesson, no Lab tools) is a **test run** from
  0 ms of a visible length: 2 s, or until 0.5 s after the last timed input (One spike `t_spike`, Steady beat
  `t_start`/`t_stop`), in half seconds, at most 10 s. Label "Restart (2.5 s)", bar time "640 ms / 2.5 s"; it plays at
  the bar speed (paced Step chunks), stops by itself, and the Scope window is set to the run length so the whole run
  is in view afterwards; Run keeps going after it; Pause stops it. Rewind now shows the moment picked **and what
  follows** (Rewind to 0 ms shows the start); the slider label is clamped to the oldest kept step and says
  "(the oldest BioNet still has)". Lessons and Lab tools keep the old Restart.
- **N7 / R4a capstone checks the design**:
  - `bionet-lesson`: new `XCondition::Behaviour { behaviour, neurons, say }` (`behaviour.rs`): take_turns,
    coincidence, rhythm, memory, wave, brake, learn. Each searches the stamped topology for parts in the right
    roles (any names) and judges the spikes; a failure says what is missing in student words (shown after the
    goal line). New `Step.choose { prompt, for_step, options[{label, checks}] }` and `Lesson::with_choice` (the
    target step checks its own conditions plus the picked option's). Validation L512.
  - App: the pick list in the guide above Plan it's question (`lesson/choose.rs`, `LessonEvent::Pick`); Done waits
    for a pick; a new pick after passing makes the build step to be tested again. Captures now stamp the
    student's own part parameters too (a behaviour reads "pushed"). Hand-in `Written.choice`; Teacher view shows
    "Picked: …"; teacher guide §5/§6 updated.
  - Lesson `project_open`: Plan it offers 7 behaviours + "Something else (your teacher checks it)" (that one keeps
    "two linked neurons"); build_it runs 4 s, base goals "A part is linked to one of your neurons" (live) and
    "One of your neurons fires".
  - Tests: `lesson::project_checks` builds, for every behaviour, a circuit a student builds from shelf parts (a
    few dials) that passes and a plausible wrong one that fails on the behaviour with the right reason (lockstep
    pair; too-strong doorbell; Steady-beat-driven rhythm; no loop back; later chain neurons pushed; brake on from
    the start; food never stops). bionet-lesson unit tests per behaviour. Tutorial-check
    `path_project_checks_the_picked_behaviour`: the example light vehicle passes "Something else" and fails every
    behaviour; card texts now include the pick list.
- **N9** Run gives up the accent while nothing drives any neuron (`problems::nothing_drives`): a line above Run says
  to give a push, and the Coach's fix button takes the accent instead.
- **N8** input parts (Random spikes, One spike, Steady beat) select on click and never get a probe; tooltip
  "Random spikes · 10 sources of spikes · click to select"; a raster click on an input row selects it.
- **R10** a "Me" profile with path progress shows in the Class tab as "Me (no name yet)"; teacher guide asks for
  names on day 1.

## Notes / decisions
- Minimal edits in fix2-see's `lesson/panel.rs`: the pick list call, Done waits for a pick, behaviour result lines
  append their reason, Run accent / hint for N9, `LessonUiCtx.nothing_drives`.
- fix2-words will rewrite the project build goal / test prompt (Teacher R4): my wording in `project_open` is
  short; keep their words, but the goal must still say the app tests what was picked in Plan it.
- Default excitation sharing re-splits a link that sits at its default strength when another link is added: test
  circuits set strengths once all links exist (what a student sees too).

## Verification
- Full workspace suite (before the last small commits): 1711/1713, the two failures were a Rewind test that expected
  the old window (updated) and a timing-flaky refclient test that passes alone; afterwards `bionet-app` 847/847,
  bionet-lesson and the tutorial-check path tests all pass. Clippy: no warnings in this lane's files.
- Real app, display 186 (`.scratch/redesign/shots/fix2-work/`): Open project → My circuit does → Plan it with the
  pick list (05) → two Tiring neurons; with nothing pushed Run is plain and the Coach's push takes the accent (07, 08)
  → lockstep run fails "The two neurons fire at the same moments, not in turns" (10) → Coach 270 pA → passes (11) →
  moved a neuron, typed a draft, Home → Open: back at How it works with the draft, the moved layout and both pushes;
  Plan it shows the pick and answer (15, 16); the work file's md5 was unchanged by reopening. Free bench: hovering a
  One spike says "1 source of spikes · click to select" (22a); "Restart (2 s)" plays "1502 ms / 2 s" at real time and
  stops at 2000 ms with the whole run in the Scope (25, 26). 1.1 guess step: bar Run disabled, nothing runs (30).

## Known issues / left
- Headless harness quirk: in the project, clicking the "Tiring neuron" shelf tile by its label sometimes added a
  Steady beat (tile positions read from the previous frame); the regression test adds parts through the palette
  event instead. Not seen in the real app.
- The Rewind slider is mostly unneeded after a test run (the window shows the whole run).

## Merge with main (fix2-see, fix2-words)
- Merged main: kept fix2-see's card layout/pacing and fix2-words' texts; my pick list, Done gating, behaviour
  reasons and Run accent sit on top (`LessonUiCtx` has both `nothing_drives` and `bar_speed`). fix2-words' project
  build goal said the app only checks "two neurons linked"; it now says the app tests the picked job (and fits the
  250-word card with fix2-words' longer test prompt). Full workspace suite after the merge: 1720/1721, the one
  failure (project card words) fixed and the path tests re-run green.
- Re-checked the live free run of 1.1 in the real app after the merge: 10.7 s of wall time gave 10.9 s of simulated
  time with Push 0, and 10.8 s gave 10.8 s while firing at 300 pA (`c40`/`c41`, `c43`/`c44`): real time at 1.0x, so
  no fix was needed.
