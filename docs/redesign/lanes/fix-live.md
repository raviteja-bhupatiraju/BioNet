# Lane fix-live (fix round 1)

Branch `fix-live`, worktree `~/code/BioNet-rd-fix-live`, display 186. Items (after the addendum): D1/F11, F2, F7
(+ Rewind), D2 (four automatic plot behaviours), D3/F17, D12, D18, addendum 8 (speed 1x on lesson entry). T14 went
to fix-words, F19 to fix-build.

## Done
- **D1/F11 live steps** (`lesson/live.rs`, `lesson/run.rs`, `app.rs`): entering a step with `live` sets
  `live_autostart`; `lesson_tick` starts the free run (`TransportCmd::Run`) once the engine can take it (not during a
  demo, not on a read-only/refused step). On a live step the bar Run / Space and the card's `RunExperiment` toggle
  or resume the free run, never a capture (`on_live_step`). The card shows "It is running now: change the dial and
  watch. The goal ticks by itself." while running, a plain Run (resume) while paused (minimal edit in
  `lesson/panel.rs`, `LessonUiCtx.live_running`). Dial changes go live (`SetParam`), the goal ticks in place, the run
  keeps going after it passes. `start_experiment` clears the autostart (tests and demos still capture).
- **Addendum 8**: `PendingAction::StartLesson`/`RestartLesson` reset the speed to 1x (`reset_speed`); `start_lesson`
  itself does not, so tests keep their max speed.
- **F2**: live params go only to an engine that runs the model's current structure (`engine_has_model`: built and
  structure hash matches) in the Details edit, the lesson controls and demos; a part added since the last build
  gets its value with the next build. Engine protocol errors `param_rejected`/`unknown_pop`/`unknown_proj` go to
  Help > Recent messages for learners (toast with Lab tools). Probe commands for a part added while running wait for
  the next build too (`sync_probes`; it raised "unknown population p3 (probe_failed)" in the real app). The bar now
  tells learners "Changed: press Restart to include it" while the old network keeps running.
- **F7**: bench bar "Restart" (left of Step) when not on a lesson run step and the clock has moved: rebuild + run
  from 0 ms, no question for learners (`restart_run`). Rewind view: the slider starts at the oldest step still in
  memory (`SimHistory::earliest_step`, `TransportInfo.min_step`); on a fresh run it is 0. A drag to 0 ms shows
  0-500 ms in the real app (I could not reproduce the critic's 1900 ms case; an instant xdotool click on the rail
  does not move an egui slider, a real press does).
- **D18**: entering a step clears the history (no stale fill, flash or traces, which also stops the old sawtooth
  spoiling 1.1's guess step). A changeable control the step reset shows "Push starts at 0 pA in this step." under
  "Your controls" until the student moves a control (`LessonRun.reset_controls`; minimal panel edit).
- **D2** (plots.rs, run.rs): (1) a lesson capture sets the Scope window to its run length (`run_ms`), shown as a
  selected "1200 ms" chip beside 100 ms / 500 ms / 2 s; back to 500 ms on leaving the lesson. (2) The dashed
  line is called "firing line" and is drawn for the focused neuron, else for every traced one-cell neuron. (3) see
  D12. (4) Evidence highlight: once a step's run finished, the time windows its checks read (body conditions or
  observe queries, not whole-run ones) are shaded on that group's raster band and on the voltage plot
  (`LessonRun::evidence`). Plus: a trace that moves less than 3 mV gets its own y-range (+-1 mV) with a "zoomed in"
  tag, so 2.1's 0.8 mV bump is visible.
- **D3/F17**: one-cell neurons were already auto-probed; the empty Voltage card now says "Press Run to see the
  voltage here." when a one-cell neuron exists, else "Click a neuron to see its voltage here."; empty raster: "Add a
  part from the shelf to see its spikes here."
- **D12**: raster bands (`raster_bands`): inputs on top, then neurons left to right on the canvas (also gives
  Domino's diagonal stripe, T16); inputs take at most 35% while neurons exist; every band at least 18 px, so every
  group gets its label. Hover/click map through the bands.

## Tests added
`live_goal_passes_while_the_neuron_runs` (autostart, bar Run pauses/resumes without capture, keeps running after
the tick), `a_new_part_is_not_sent_live_settings`, `restart_runs_again_from_zero_without_a_question`,
`built_cells_get_room_next_to_a_big_input`, `bands_share_by_size_when_all_are_neurons`, small-change range cases,
`earliest_step` in `truncation_counters`, voltage empty texts.

## Verified in the real app (:186)
Home -> Start: the bench opens with the clock running (Pause in the bar), flat voltage at -65 mV; dragging Push to
325 pA makes the neuron fill and fire at once, the goal ticks "Nice work!" while it keeps running, Next takes the
accent. Free bench: Restart appears after a run; Rewind to 0 ms works.
Lesson 1.1 end to end: guess step opens clean; its run shows 0-1200 ms with the firing line and the 200-1200 ms
check window shaded; step 4 opens clean; Make it yours runs on entry, 245 pA ticks live, bar Pause/Run pause and
resume without a capture. 2.1 step 1: axis 0-60 ms. Free bench: a part added while running, its dial turned: no
error; Restart includes it. Screenshots: `/mnt/c/code/BioNet/.scratch/redesign/shots/fix-live/`.

Full suite: 1671 pass, 3 skipped (commits 22f3567 and the follow-up on branch `fix-live`; main had nothing new).

## Left / notes
- Slow replay of short captures (designer D2.4) not done: opt-in per addendum 8.
- Legend still "neuron #0" and canvas names are ids (D7 belongs to fix-words).
