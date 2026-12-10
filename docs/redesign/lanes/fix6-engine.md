# Lane fix6-engine: the path runs on the built-in engine even when Julia is ready

Branch `fix6-engine`, worktree `dn1:~/code/BioNet-rd-fix6-engine`, display 187. Screenshots:
`.scratch/redesign/shots/fix6-engine/`.

Problem: on a PC with Julia, path lessons and the free bench ran on Julia, but the path (checks, calibrations,
defaults, Complete the circuit, capstone checks) was calibrated on `bionet-ref`. Walker / take turns did not
alternate (current brakes into Tiring neurons, fix5-complete's knife-edge finding).

## Done (commit `116dfbd`)
- **Engine routing** (`app.rs`): `wants_builtin_engine()` is true, unless Lab tools are on, for a `bionet.path.*`
  lesson with `engine: any` (path lessons, challenges, the project), and outside lessons for a bench whose parts are
  all `REF_SUPPORTED` (`problems::runs_on_builtin`). `route_engine()` acts only between runs (transport stopped, no
  test run, no lesson capture or demo, engine Ready/Built): built-in wanted → `engine.use_builtin()`; otherwise a
  waiting full engine → `switch_to_full()`. It runs every bench frame and once at lesson entry (`start_lesson`, before
  the first step, so a live step's autostart waits for the new engine). A lesson never changes engine after entry.
  After a switch the status is Handshaking and `built_hash`/`loaded` are cleared until the new engine's Ready.
- **`FallbackClient::use_builtin`** (`hostclient.rs`, new `EngineClient` method, default no-op): with the full engine
  ready (as primary or after `switch_to_full`), the built-in engine (the spare, or made on first use) becomes the
  engine and the full one is parked warm with its Ready kept, so `full_engine_waiting()` is true and
  `switch_to_full()` brings it back. No `engine_fallback` event, so no notice. Julia still starts in the background at
  launch, and the slow-start fallback is unchanged.
- **What content may count on** (`app.content_engine()`): the running engine, or `bionet-julia` while it waits beside
  the built-in one. It feeds Explore ("Needs the full engine"), Textbook availability/gating, the home map and reader,
  the shelf's greyed parts, Problems P009, construction and game availability. The running engine (`engine_name`)
  still drives the pairing (`snap::Pairing`), so under routing the path gets the built-in pairing (conductance brakes
  into Tiring neurons) and its defaults.
- Learners get no engine words. The routed switch has no notice, and "The full engine is ready…" now goes to Help >
  Recent messages for learners (it stays a toast with Lab tools). The old "switch to built-in without a fallback
  event" notice is gone, because that switch is now always a routing switch. stderr logs `bionet: switching to the
  built-in|full engine for this content`.
- Lab tools: today's choice (full engine whenever ready). Opening a path lesson turns Lab tools off (M5), so path
  lessons run on the built-in engine there too. Turning Lab tools on inside a lesson does not switch, and the engine
  pill shows the engine the lesson ran on.

## Tests (full suite 1788 pass, 0 fail; clippy has no new warnings)
- `hostclient::tests::the_ready_full_engine_waits_beside_the_built_in_one`: park and unpark twice; only Ready events.
- `hostclient::tests::the_app_picks_the_engine_for_the_content` (fake ready Julia + RefClient,
  `julia_ready_with_ref`): empty bench → ref (content engine Julia, BuiltIn pairing); p1_1, c3_walker, project_open
  → ref; Textbook t04_04_hh_circuit (needs Julia) → Julia; back to c3_walker → ref; Textbook t02_05 → Julia; bench →
  ref; adding `bionet.hh` → Julia; removing it → ref; no engine toasts or fallback messages; Lab tools on → Julia;
  c3_walker turns Lab tools off → ref and stays when they are turned on mid-lesson.
- `hostclient::tests::the_engine_never_changes_mid_run`: a Julia-only part added mid-run waits for Pause.
- `lesson::canvas_build::walker_passes_while_the_full_engine_is_ready`: with Julia ready, Walker built on the canvas
  (shelf, dragged Inhibit links, Coach pushes) passes, and so does Complete the circuit.
- `the_app_switches_to_the_full_engine_outside_lessons` now runs with Lab tools and a Textbook lesson (learners on an
  empty bench stay on the built-in engine).

## Real app (dn1, display 187, Julia installed)
- Julia started slowly (>8 s), so the learner fell back to the built-in engine at once. Julia then warmed up in the
  background. Lab tools on → "Full engine" pill (03). Off → back to built-in.
- Walker by hand: two Tiring neurons, Inhibit both ways ("strength 50 nS", a conductance brake), Coach pushes 300/270,
  Run → alternating bursts, all checks pass (09). Lab tools on mid-lesson: pill "Built-in engine" (10).
- Walker by Complete the circuit after clearing the canvas: alternating bursts, passes (12).
- Explore shows Open on the full-engine examples (14). "Leak or no leak" (perfect/quadratic IF) switched to Julia and
  ran after Julia had been parked and unparked (16).

## Known issues / left
- A bench with a built-in-only pairing (Excite/Inhibit into a Tiring neuron, conductance) and a Julia-only part
  switches to Julia, which cannot run that link. Rare. Needs a Julia conductance synapse into generated neurons.
- Changing structure while running and pressing Run again without pausing rebuilds on the current engine. The switch
  happens at the next pause.
- Textbook lessons with `engine: any` run on Julia when it is ready (as asked: "Julia for the Textbook track").
