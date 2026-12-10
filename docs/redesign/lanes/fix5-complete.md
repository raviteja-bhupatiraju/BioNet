# Lane fix5-complete: "Complete the circuit"

Branch `fix5-complete`, worktree `dn1:~/code/BioNet-rd-fix5-complete`, display 186, helpers `dn1:~/fix5complete186/`
(`lane.sh check|test|build|full`, `d.sh`). Screenshots: `.scratch/redesign/shots/fix5-complete/`.

Owner's request: "There should always be a complete button to complete the circuit for the student so that he can run
it. This is useful for testing too."

## Done (commit `27d87b7`)
- **Complete the circuit** (`lesson/complete.rs`): on every step that builds (build slots, a free build, the project's
  build step) the guide card shows a secondary "Complete the circuit" button under the story, from the first moment,
  with no gating (supersedes ruling 7 for these steps; hints unchanged). It:
  - fills the step's pending ghosts with their exact lesson specs and sets the step's answer values (c1 challenges);
  - on a free build merges the lesson's `solution_network`. The project uses the example circuit of the behaviour picked
    in Plan it, or the lesson's solution for "Something else" or no pick;
  - keeps the student's parts. A student part of a solution part's kind stands in for it and takes its size and
    settings. A student link between the same two parts takes the solution link's settings. Anything else of theirs is
    left as it is. Nothing is duplicated, and pressing it twice changes nothing ("already has every part");
  - draws a link that this engine cannot run into its neuron the way the canvas would (Julia: current brake into a
    Tiring neuron, still Inhibit). Before this, Walker on Julia hung on Run;
  - is one undo step ("Complete the circuit"), frames the view and toasts "The app completed the circuit. Press Run…".
  - The "…" menu says "Complete the circuit" on these steps. **Ctrl+Shift+Enter** does the same and is listed in
    Help > Keyboard and mouse.
- **Show the answer, my choice:** on build steps the two actions are unified into Complete (`show_answer()` forwards to
  it, `has_answer()` is false there). "Show the answer" stays only where it means setting values (parameter-only
  steps, with ruling 7's gating), plus the bar menu's "Show the answer" (play the finished lesson). The hidden "hint
  after the last hint places the answer" is removed.
- **Project examples** (data, `tutorial/path/project_open/lesson.json`): each behaviour option has a `solution`
  network and `layout` (new optional `ChooseOption.solution/layout` in bionet-lesson, validated under L512). These are
  the capstone-check circuits of fix2-work (take turns, doorbell, pacemaker, two-neuron memory loop, chain, timed
  brake, Pavlov), dumped exactly from the test builders. `NetworkSpec` and its parts now derive `PartialEq`.
- **Honest record:** in challenges and the project, `StepState.answer_shown` on a build step means the app completed
  it. `HandIn.completed_by_app` is in the work snapshot and the hand-in file, and survives leaving and reopening. The
  Teacher view shows "Completed by the app…" in the details and "(completed by the app)" in the checks column. The
  challenge result says "It works. The app completed this circuit: try building it yourself next.". The end card says
  so plainly, and **Now try it yourself** (= Do it again, archives the old work) takes the accent over Next lesson.
  Lessons just proceed (no record).
- Guides: one line each in the student and teacher guides; HTML re-rendered with pandoc (same command as
  `scripts/build-docs.sh`, without its `rm`).

## Tests
- `lesson/complete_play.rs`: a data-driven test over every `tutorial/path/**/lesson.json`. For each of the 34 build
  steps (from an empty bench, and from a half-built one where the student placed one part with shelf settings), it
  presses Complete and checks the step on bionet-ref: the run passes, or on a step without a run, every build goal
  ticks. A free build ends with exactly the solution's part count, and a second press changes nothing. Also: Undo/Redo
  is one step and the shortcut works; 1.2's ghost step completes and Next opens; a Walker hand-in records
  `completed_by_app` (also after reopening), and Do it again clears it; links on the Julia pairing; help row.
- `project_checks`: Complete for every Plan it pick (7 behaviours + Something else) passes the picked behaviour and is
  recorded; a student's own Tiring neuron is kept and used.
- The practice playthrough now uses Complete on build steps.

## Verified in the real app (display 186)
1.2: button visible, Complete ticks "Add Neuron B", Next opens; Ctrl+Z undoes, Ctrl+Shift+Enter redoes (02–05).
Calm the crowd: Complete → Run passes → end card "The app completed this circuit…" + Now try it yourself, which gives a
fresh bench (07–13). The hand-in file has `"completed_by_app": true`. Teacher view: headless shot
`home_teacher_handins` (Ada's sample hand-in is now marked). Walker with one Tiring neuron placed first: Complete keeps
it as one of the pair and passes on the built-in engine (26). Open project, pick "A chain passes a wave along" →
Complete → passes (33–35).

## Known issues / left
- **Julia engine + Tiring neurons:** with the Julia engine running (dn1's default when Julia is installed), Walker and
  the project's take-turns example get the canvas's current brake (−3600 pA, as a student drawing it gets). It runs but
  does not take turns. A sweep found only knife-edge passes (−1000 pA at 5 ms, −2500 pA at 20 ms). This is the same
  for a student's own canvas build on Julia, so it is not new; it needs a calibrated current brake into Tiring neurons
  for Julia. The path is designed for the built-in engine (D8), where everything passes.
- A challenge completed by the app still counts as solved on Home (progress unchanged); the record is in the work,
  the hand-in and the Teacher view.
- A student's extra parts or links that conflict with the solution are left alone, so in rare cases (an extra
  excitatory link breaking a behaviour) the completed circuit can still fail; Undo, or remove that link.
