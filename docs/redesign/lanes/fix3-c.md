# Lane fix3-c (final fixes, round 3)

Branch `fix3-c`, worktree `dn1:~/code/BioNet-rd-fix3-c`, display 188. Theme: no lost work around hand-ins; Explore
only offers what runs; the Coach and link defaults never undo a timing design silently.

## Done
- **M1 resumed work hands in "Checks: none"** (`handin.rs`): `restore_work` keeps the saved checks in
  `HomeState.restored_checks`; `current_work` uses them for every step with no report this session (a step that
  reports again uses its new report). Test: `a_solved_challenge_keeps_its_push_and_comes_back_on_reopen` now also
  leaves, reopens, hands in and finds the passed check.
- **M2 re-opening a finished challenge/project**:
  - Home's Open restores the saved work also when the entry is done (`home/mod.rs` `open_entry`); finished work comes
    back finished (all steps done, `completed`, no new celebration).
  - On restore a design that passed a build step becomes `passing_design`, so later edits go into
    `network_after_test` and the hand-in keeps the passing design.
  - `write_handin` never overwrites: a second hand-in the same day is `…-2.handin.json`, `-3`, ….
  - Restart lesson / "Do it again" first copies `.work/<id>.handin.json` to `.work/<id>-<UTC time>.handin.json`.
  - `start_lesson` clears `passing_controls`, `passing_design` and `restored_checks` (a fresh attempt doesn't inherit
    the last one's; saved work comes back through `restore_work` right after).
  - Test `a_finished_challenge_reopens_with_its_work_and_hand_ins_never_overwrite`.
- **M3 Explore and the engine**:
  - `explore_sections(…, full_engine)` returns `ExploreSections { start, needs_full, book }`. While the built-in engine
    runs, path examples with any part outside `REF_BUILTINS` move to a "Needs the full engine" section: their cards
    show a plain "Needs the full engine" badge where Open is (no button). `examples::runs_on_ref`.
  - Learners: `build_failed` "not supported by the reference engine" becomes one toast ("This network needs the full
    engine, which isn't running. Pick an example under "Start here"."), details in Recent messages; `probe_failed` is
    quiet for learners (it only follows a failed build).
  - `FallbackClient`: a primary that was only slow (asked fallback, or 60 s timeout) keeps starting in the background
    (`warming`); its `Ready` is kept. New `EngineClient::full_engine_waiting` / `switch_to_full`. The app switches only
    between runs: no lesson open, transport stopped, no test run, engine Ready/Built (`app.rs` `between_runs`), then
    toasts "The full engine is ready: every example and Textbook lesson runs now." If the full engine then stops, the
    spare built-in engine comes back (`engine_fallback` + its Ready).
  - Tests: `start_here_examples_run_on_the_built_in_engine` (every Start-here card opens and runs on bionet-ref with no
    engine error; spike_frequency_adaptation is under Needs the full engine), `the_full_engine_keeps_warming_after_the_fallback`,
    `the_app_switches_to_the_full_engine_outside_lessons`, `a_part_for_the_full_engine_is_one_plain_line_for_learners`.
- **L1 Coach push in a timing design** (`problems.rs`): P001 offers no push while a One spike / Steady beat waits for a
  link ("Draw a link from a spike source to it."); P005 offers no push for a neuron with 2+ excitatory links from timed
  inputs and says "Make its links stronger, or let two inputs arrive together." Test `timed_inputs_get_link_advice_not_a_push`.
- **L2 silent re-split** (`defaults.rs`, `apply.rs`): drawing a link that re-splits the links already into the target
  toasts one line: "The links into "Neuron 1" now share the work: each is 10 nS (was 15), so the inputs fire it
  together." (Chose the announcement over freezing: the shared default stays what lessons 2.1/Doorbell rely on.) Test
  `a_re_split_is_announced`.

## Notes
- Merge with main (fix3-b) conflicted only on `NEEDS_DRIVE` in `lesson/panel.rs`, which fix3-b removed; kept main.
- Files outside the lane's usual set touched minimally: `lesson/run.rs` (start/restart), `app.rs`, `engine.rs`,
  `hostclient.rs`, `examples.rs`, `problems.rs`, `defaults.rs`, `apply.rs`.

- While the engine is still starting (no name yet), Explore treats it as the built-in engine (commit 63586e9).

## Verification
- Full workspace suite after merging main: 1752 passed, 3 skipped. Home and hostclient tests passed again after the last commit.
- Real app, display 188 (`.scratch/redesign/shots/fix3-c/`). On dn1 the Julia engine answers within 8 s because its
  cache is warm, so Explore shows every card with Open (02). With `--engine ref` (06): "Start here" holds only examples
  the built-in engine runs, and "Needs the full engine" lists Leak or no leak, Neurons that get tired, Three synapses,
  AdEx, Izhikevich and the others, each with a plain badge where Open would be.
- The switch to a warmed-up Julia engine was not seen in the real app, because Julia never came up late here. The
  headless tests cover it.

## Left / known issues
- L3 (project "Test a prediction" uses the old free-running Restart), L4–L9 not done.
- What to watch still uses parameter names (L7).
- The archived `.work/<id>-<time>.handin.json` copies are not listed anywhere yet. A teacher or student can only reach
  them by opening the folder.
