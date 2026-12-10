# fix-build lane log (fix round 1)

Branch `fix-build`, worktree `dn1:~/code/BioNet-rd-fix-build`, display 187.

## Done
- **F1 links into Tiring neurons.** `snap::Pairing` (engine-aware): on the built-in engine the built-in synapses (`exp_cond`, `exp_cond_stdp`) also drive `adaptive_lif`; on Julia (and while the engine is unknown) the old rule stays (current synapse). Lessons accept the engine's substitute when a listed synapse cannot drive the target (`edit::link_allowed`), so Walker/project also build under Julia. Threaded through `hit::Scene`, `CanvasFrameState`, construction, Coach fixes.
- **F8 take turns from shelf defaults.** Calibrated on bionet-ref: Tiring neuron preset tau_a 500 ms, b_a 20 pA; Inhibit links get tau_syn 10 ms (e_rev -80, so V stops at -80 mV). Works for pushes 300-500 pA with the weaker 0.7-0.97 x the stronger (`defaults::...::shelf_tiring_neurons_take_turns`). Coach: P012 offers a push (not Random spikes) when only brakes come in; new P013 (same push -> lockstep, fix: 0.9x) and P014 (pushes too far apart, fix: 0.9x). Coach problems on the student's own parts now show in lessons and their fixes apply (only lesson parts are locked).
- **F3** `ComponentMatch.component` takes a string or a list (`Components`); project `build_it` counts `["bionet.lif", "bionet.adaptive_lif"]`.
- **F4/T3/D4 framing.** Fit includes ghosts and the cell's Push dial; refit on entering a build/free-build step and after a ghost fills; a canvas resize refits a view that showed everything, else keeps the centre.
- **D6/T2/F18/ruling 4 guide card.** Story -> YOUR CIRCUIT NEEDS (first open goal ringed) -> controls; "PARTS YOU CAN USE" removed; generic tip dropped when the story says it. Run / Lock in + goals + latest result pinned above Back/Next (height remembered per step, max 60%). Build steps: compact shelf strip "PARTS FOR THIS STEP" (allowed parts only, rows of >= 84 px tiles, accent on parts a ghost waits for, allowed link kinds), falls back to the full shelf if a step allows non-shelf parts. At 900 px the open guide pushes the canvas instead of overlaying it (fix-visual's auto-fold on canvas actions removed, it resized the canvas mid-drag).
- **F5/D5** Run is accent only when build goals pass; narrative steps with ghosts keep Next closed; disabled Next says "Add Neuron B first".
- **T4** a link dropped anywhere on a group's body (12 px margin) connects to its first input that fits.
- **T7 Domino 4** groups up to 20 cells link all-to-all (1.5 nS each, deterministic volley; chain calibration test); goal states 150 and caps at 220; hints adjusted.
- **F19** excitation into one neuron is shared: a new link takes its share and links still at their default re-split (brakes are not shared). New optional `hint` on body conditions, shown after a failed run instead of "Not yet. Look at the empty circles" (Doorbell, Domino 4).
- **F15** Details opens on a click on a part/link, never on add or link (`ws.details_open`, `app.inspect()` for programmatic).
- **F16** link kind is app state (`link_inhibit`), reset on New, lesson start and loading.
- **Ruling 7** Show the answer in a challenge only after a run and every hint (`answer_offered`).
- **Tests:** `lesson/canvas_build.rs` builds take-turns through the canvas (shelf clicks, link drags onto bodies, Coach fix buttons) on the free bench, in Walker and in the Open project, and grades the lesson runs. Plus pairing, body drop, component list, P013/P014, shared excitation, calibrations.

## Verified in the real app (display 187, `.scratch/redesign/shots/fix-build/`)
1.2 ghost in view, drop ticks, Next opens (02-03); Metronome solved (04-06); Doorbell: body drops, 15 nS shared default rings on single presses, set 6 -> passes (08-13); Walker: 2 Tiring neurons, Inhibit, Coach push x2 + P013 fix -> passes, voltage floor ~-70 mV (15-19); Open project with Tiring neurons passes (21-26); 900x600 guide beside the canvas, dial visible (27-29).

## Decisions / notes
- Doorbell's bell is faster than a default neuron, so the shared default (15 nS each) still rings on one press; the new per-goal hint tells the student to weaken the links. Kept rather than special-casing defaults.
- Julia engine: Inhibit into a Tiring neuron is still a current link (no conductance synapse that Julia runs into generated neurons).
- Minimum on-screen cell size (D11.5) not done beyond the fit (fit already maximises zoom up to 4x).

## Merges / final state
- Merged main three times (fix-live, fix-visual, fix-words). Kept fix-words' wording/labels (`add_goal`, `say_xcondition(&lesson, ..)`, "Lock in", path guesses answered on a later card, "goals without a tick") inside the fix-build card layout (prediction verdict now in the pinned `step_action`).
- Full workspace suite 1691/1691 pass (3 skipped) after the last merge; clippy shows no warnings in the files this lane wrote. HEAD `31c384b`.
- After the last merge, checked again in the app: Doorbell with default links shows the hint "Not yet. One button alone rings the bell: make each link weaker (try about 6)." (33-db-hint.png).
