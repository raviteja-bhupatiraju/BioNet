# Engine lane log

Worktree `dn1:~/code/BioNet-rd-engine`, branch `engine`.

## Status
- **format ready** (commit `6341263`): spec §4 items 1–4 and 6 are in `bionet-lesson`; content can write lessons against them.
- **built-in parts ready**: bionet-ref runs `bionet.single_spike`, `bionet.regular_input`, `bionet.adaptive_lif`
  (tests in `crates/bionet-ref/tests/suite/parts.rs`: hand values from the .bn docs, b_a = 0 equals LIF bit for bit,
  compiled .bn IR runs identically to the fixtures, checkpoints). App `REF_SUPPORTED = bionet_lesson::REF_BUILTINS`.
- **app runtime**: ghosts, snapping, pinned parts, allowed parts, free-build merging, live structure goals, labels,
  `say`, E7 switch, under the hood (see below).
- **tutorial-check**: `run_ref::playthrough` uses `Lesson::playthrough_plan` (content lane made that 2-line change);
  build steps run the full lesson network (ghosts inserted), free-build steps run `solution_network`.
  **Test entry point for the content lane**: `crates/bionet-tutorial-check/tests/suite/path.rs` with
  `run_ref::playthrough(&lesson, seed, &mut RefExecutor)` then `check(&lesson, &results)`.

## App API (for shell / canvas lanes)
- `BioNetApp::lesson_allowed_parts() -> Option<Vec<String>>`, `lesson_allows_part(id)`: the shelf's allowed list
  (free_build.allow, else the step's ghost parts, else lesson.components). Parts outside it are refused with a toast.
- `lesson_pinned_pop(PopId)`, `lesson_pinned_proj(ProjId)`, `lesson_selection_pinned()`: lesson parts are pinned (no
  delete/rename/resize; params only via the step's controls). The Details lock (`InspectLock`) now applies only when
  the selection holds a pinned part.
- `lesson_edit_locked()`: true only while an experiment records (canvas `locked`, palette `locked` get this).
- `lesson/ghost.rs`: `paint_lesson_ghosts(ctx, canvas_rect)` is called once after `canvas_ui` in app.rs (dashed outline
  for a pop at its layout position, dashed arrow for a link). Any new part of the ghost's component (or a link between
  the ghost's two groups) snaps to the lesson's spec in `lesson_tick` (`reconcile_lesson_edits`).
- `LessonRun.live_goals`: build goals + structure conditions, recomputed every `lesson_tick`.
- Show the answer on build steps places the ghosts; on free-build steps adds the solution network's extra parts. The
  hint after the last text hint does the same (hint ladder).
- `lesson/panel.rs` (engine functions at the end of the file): `build_goals_ui` ("YOUR CIRCUIT NEEDS" live + "PARTS
  YOU CAN USE"), `sign_switch_ui` (E7), `under_the_hood_ui`; labels used by sliders and visible values; structure goals
  are left out of the behaviour list. Goal texts use `say` (text.rs `say_condition`, `say_xcondition`).

## Format contract (as implemented; serde names exactly as spec §4)
- `Step.build: [{"pop": id} | {"proj": id}]` (E1). Each element is built in exactly one step (L502); a built proj may
  not connect a pop built in a *later* step (L503). Projections of a built pop that are not themselves build slots
  appear automatically once their ends exist (app).
- `Step.free_build: {"allow": [component ids], "max_pops": n}` (E2). `allow` must be listed in `lesson.components`
  (L505). Lesson-level `"solution_network"`: the **complete** network (all lesson pops/projs under their ids with the
  same component/size, plus the added parts) (L506). Reference playthroughs run it on free-build steps.
- `XQuery.pop_any: {"component": id, "exclude": [ids]}` instead of `pop` (E3): spike metrics only, no `neurons`
  (L509). Passes if any matching pop (student-made included) passes. Student-made pops are named by the app's
  engine id (`p7` …) in results.
- `XCondition` kinds (E4), in `extra_conditions`:
  - `{"kind":"has_proj","pre":M,"post":M,"sign":"exc"|"inh"|"any"}` (sign default any), measured = number of such links, passes ≥ 1.
  - `{"kind":"path_exists","from":M,"to":M,"min_len":n}` (default 1), measured = longest simple chain (links).
  - `{"kind":"count_pops","component":id,"exclude":[…],"test":T}`.
  - `M` is a pop id string or `{"component": id, "exclude": [...]}`. Inhibitory = `_inh` synapse, negative weight or
    `e_rev` below the receiver's `v_th` (same rule as the app's links).
  - Structure conditions need no run: the app ticks them live (`bionet_lesson::structure::live_structure`).
- E6: lesson `"labels": {"<pop>": {"text"}, "<pop|proj>.<param>": {"text","unit","scale"}}` (L507); `"say"` on body
  `Condition`s and on every `XCondition` kind; `Step.under_the_hood` (markdown). Display only.
- Graded steps with `build` report one "Add the <name>" goal per slot first; any condition on a lesson pop missing
  from the run fails with `Add the <label> first`.
- `REF_BUILTINS` (ext.rs) = BNSS-1 builtins + `single_spike`, `regular_input`, `adaptive_lif`: an `engine: any`
  lesson may use them (L013).
- Lessons whose id starts with `bionet.path.` are exempt from L005–L007 (prediction/checkpoint/reflection required),
  and challenges with `build`/`free_build` need no changeable parameter (L328).
- `SimResults.topology` (stamped by `RunPlan::stamp`), `Lesson::playthrough_plan(step, ov, point)` (runs
  `playthrough_network`: solution network on free-build steps, else the full lesson network).

## Decisions
- No reuse of `bionet-game-data/detect.rs` (it depends on bionet-lesson; a cycle). The graph code is ~60 lines in
  `bionet-lesson/src/structure.rs`.
- Path-lesson exemption from the teaching-step rules keyed on the id prefix: simplest rule that keeps the old course strict.
- Ghost elements are removed from the model and kept as templates with their original ids (pop_map/proj_map stay
  valid); pending = id missing from the model, so undo/redo need no bookkeeping. Lesson parts (built ghosts too) are
  pinned. A build step's shelf offers only the ghost's parts.

## Verification (after the last merge of main)
- Workspace check clean. bionet-lesson 117 + bionet-ref 66 tests green; app lesson tests incl. `lesson/build_play.rs`
  (ghost link snapped + graded, pinned parts, allowed parts, free build + Show the answer graded with pop_any and
  path_exists on bionet-ref) green.
- Full suite 1623/1638; the 15 failures are all on main's list (`dn1:~/shots/rd-fails.txt`: canvas-lane naming, 1-cell
  defaults, inspector scene). `refclient::threaded_pause_…` passes 3/3 alone: 2 s wall-clock deadline on a 5000-neuron
  debug run, flaky under full-suite load (my LIF change adds one match per neuron).
- Screenshots: `.scratch/redesign/shots/engine/path_build.png`, `path_free_build.png`, `path_switch.png` (shot.rs scenes
  `path_build`, `path_free_build`, `path_switch`).

## Current synapses and "take turns" (commits 8ba8ea1, 7da3fa1)
- bionet-ref runs `bionet.exp_curr` (signed weight within w's range; negative inhibits) and `bionet.exp_curr_inh`
  (weight >= 0, subtracted); each spike adds sign * weight to a per-target current that decays with tau_syn (same
  delivery step as the conductance synapses). REF_BUILTINS has 9 ids; L110 accepts negative weights on `*_curr`.
  The built-in engine also accepts current synapses into plain LIF and conductance synapses into adaptive_lif (a
  superset of what the Julia engine pairs; lesson 3.4 relies on exp_cond -> adaptive_lif).
- Tests: hand values (100 pA, tau 5 ms -> 1.26 mV peak at ~9 ms; inh twin tau 10 ms -> -2.0 mV at ~14 ms), .bn fixture
  parity + checkpoints, `tiring_neurons_with_mutual_brakes_take_turns` (bursts of 8-10 spikes alternate; no tiring ->
  one wins; weak brakes -> interleaving), and the app test `lesson::build_play::two_tiring_neurons_with_mutual_inhibit_links_take_turns`
  with shelf parts + canvas defaults (exp_curr, Inhibit = -3600 pA) on the app's compiled components.
- That app test needed a Tiring-neuron preset: `defaults.rs part_presets` adaptive_lif tau_a 300 ms, b_a 30 pA
  (with the component defaults 100 ms / 20 pA the stronger neuron keeps the floor at the default brake strength).

## Live goals (commit df0aa39)
- `Step.live: {"window_ms": w}` on manipulation/challenge/checkpoint steps whose conditions are spike counts, rates or
  regularity (extra: those spike metrics or structure); no sweep/protocol/step dt; `run_ms` defaults to `w` (L511).
- App (`lesson/live.rs`): while the model's network runs freely (built, not stale, no capture), each new history step
  grades the conditions on `(t_now - w, t_now]` (times from the window start, the model's params and topology). A pass
  stores the report exactly like a capture (step done, "Nice work!"); unmet goals show as waiting, never as a cross.
  The window restarts on every control change and on entering the step; "Run the experiment" still works.
- Reference playthroughs run a capture of `w` ms (the default run length), so path tests need no change.
- Lesson 1.1: `wake` live 500 ms (spike_count >= 1 in [0, 500)), `make_it_yours` live 1000 ms (rate 20-30 in
  [0, 1000), pin updated, goal text "The goal ticks when it does."). Test `lesson::build_play::live_goal_passes_while_the_neuron_runs`.

## Known issues / left
- The old canvas goal HUD still lists behaviour goals (shell lane retires hud.rs).
- Role matches (`pop_any`) take spike metrics only (student pops have no recorded probes).
- No Julia parity run for the three new parts; the compiled .bn IR is checked against the bionet-ref fixtures and the
  .bn hand values instead.
