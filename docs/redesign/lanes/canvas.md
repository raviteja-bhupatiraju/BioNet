# Canvas lane log (spec §3.4 Building)

Branch `canvas`, worktree `dn1:~/code/BioNet-rd-canvas`.

## Done
- **Defaults that work** (`defaults.rs`, new): new neuron / tiring neuron / steady beat / one spike = 1 cell; Random spikes = 10 cells at 20 Hz (`add_part` presets; lessons and documents keep component defaults via `add_pop`). New links drawn by the student (`add_link`): all-to-all when both ends ≤ 12 cells, else random with ≥ 10 senders per cell (p = clamp(10/pre, 0.1, 1)). Strength `clamp(30 / fan_in, 0.5, 25) nS` (conductance synapses), `clamp(1800 / fan_in, 20, 2500) pA` (signed current synapses, e.g. into the Tiring neuron); learning links may grow to 2×. Inhibit = `e_rev −80` and 2× strength (current synapses: negative weight, 2×).
- **Calibration tests on bionet-ref** (`defaults::tests::calibration`): Random spikes → Neuron fires 2–15 Hz (measured ~6.5 Hz); pushed Neuron → Neuron fires on ≥ 90 % of its spikes; an Inhibit link from a pushed neuron cuts a Random-spikes-driven neuron to ≤ 20 % of its rate.
- **Shelf** (`palette.rs`): Parts tiles Neuron, Tiring neuron, Random spikes, Steady beat, One spike (click to add, or drag); LINKS chips Excite / Inhibit / Learn choose what new links are (kind kept in egui memory, Learn = `exp_cond_stdp`); plain-word ranked search (`search_shelf`: "one spike"/"at a time" → One spike first, "brake" → Inhibit, "take turns" → Tiring neuron then Inhibit, "rhythm" → Steady beat); "More parts (68)" = the old full library (closed). `ShelfCtx.allow` greys tiles not in a lesson's `free_build.allow` ("Not needed in this lesson") and hides More parts; app passes the current step's `free_build.allow`.
- Display names: lif "Neuron (leaky integrate-and-fire)", poisson "Random spikes", adaptive_lif "Tiring neuron (adaptation)", regular_input "Steady beat (regular spikes)", single_spike "One spike (at a time you choose)"; new groups named "Neuron 1", "Random spikes 2", …
- **1-cell neuron drawn as a cell** (`paint::paint_cell`): dendrites to the input side, body that fills toward a firing ring with voltage, axon to the output; flashes on a spike; name under it; selection/hover/highlight rings. 1-cell neurons are always probed (`ProbeSet::desired`) so the fill has data. Big groups keep the dot grid; zoomed-out (blob) groups now flash on spikes too.
- **Probe at any zoom** (`hit.rs`): a click anywhere on a group body hits its nearest neuron (`GridLayout::nearest`) → select + probe.
- **Link chip** (`coach.rs`): on the single selected link: `Excite | Inhibit` + log Strength slider; edits go through `InspectorEdit::Proj` (undo). New `ProjEdit::Sign`; app applies link edits via `inspector::apply_proj_edit`.
- **Coach line** (`coach.rs`): top problem at the canvas bottom edge, one fix button (never accent), click text = show me. New problems: P010 link with no synapses (fix: Connect every cell), P011 brake too weak (< 25 % of the excitation into the same neuron; fix: Make it stronger), P012 nothing drives this neuron (fix: Add Random spikes). P012 is silent in lessons like P001.
- **Details "What matters"** (`inspector.rs`): Name, Part, then WHAT MATTERS (Neuron: Push + How many; Tiring neuron: Push, Tiring, How many; Random spikes: Rate; Steady beat: Beat; One spike: When), the rest under "More settings". Links: Excite/Inhibit switch + Strength first; synapse, pattern, delay, raw parameters under More settings. No "[group 2]" ids.
- Ghost slots: the engine lane paints them from `app.rs` after the canvas (`paint_lesson_ghosts`); the canvas hook I had left was removed as unused.

## Round 2 (after merging main with the engine's lesson-lock lifting)
- **Stuck box selection fixed** (`interaction.rs`): a press and release in the same frame (fast click) now finishes the gesture at once (click on background clears the selection, click on a group selects it). Test `same_frame_click_finishes`.
- **Push dial** (`dial.rs`, new): a one-cell neuron with an `i_e` shows a small dial below its dendrites, joined to the lowest one, with the value in pA under it. Drag right/up to push harder (2 pA per px, 0..max). Goes through `InspectorEdit::Param` (undo, live `SetParam` when built). In a lesson: a lesson neuron turns only when the step's controls list `i_e` for it (sent as `LessonControl`, capped at the control's max); other lesson neurons show a read-only dial; a student-added neuron turns freely (read-only while an experiment records). App passes `DialAccess::for_lesson(self.lesson.as_ref())` (one line in `app.rs`). Hidden when the cell is too small to grab.
- **Clusters**: neuron groups of 2-12 cells are drawn as a card with small cells (each with dendrites, axon, voltage fill when probed, spike flash), laid out up to 4 per row (`geom::cluster_pos`); their body grows with the count (30 world units per cell). A click picks the nearest small cell (`cluster_nearest`).
- **Spike dots**: when a sender fires, a white dot runs along each of its links, taking the link's delay (at least the length of a flash, so it can be seen) - cause then effect.
- Verified on display 184: dial at 0 then dragged to 380/600 pA makes Neuron 1 fire and drive Neuron 2 (`20-22.png`); a 16-frame strip shows the fill rising, the flash and the dot travelling to Neuron 2 (`24-runs.png`); 6- and 12-cell clusters (`25.png`, `26.png`); lesson 1.1 "Turn the Push dial up" with the dial driving the lesson control (`30-31.png`); the shelf inside the lesson greys everything but Neuron (`32.png`).

## app.rs touches (shell-owned, minimal)
CreateAtCenter uses `add_part`; `palette_ui(ui, &ShelfCtx{..}, search)`; CanvasFrameState gets `problems`, `ghosts`; after the canvas, `apply_edits(out.edits)` and `apply_problem_event(out.coach)`; ProjEdit apply moved to `inspector::apply_proj_edit`.

## Verified
- Full workspace suite on the branch (merged with main): 1643 passed, 0 failed; clippy clean on canvas files.
- Real app on display 184 (`.scratch/redesign/shots/canvas/03..12.png`): shelf; Random spikes -> Neuron -> Neuron built by dragging, both fire; chip switch to Inhibit (25 -> 50 nS) and the Coach line then says "Nothing drives Neuron 3"; Coach fix "Give it a steady push" makes Neuron 1 -> Neuron 2 fire one for one; search "at a time" -> One spike first.

## Known issues / left
- Links into the Tiring neuron use the current synapse `exp_curr` (snap's `engine_pairs`), which bionet-ref does not run yet: take-turns with Tiring neurons on the built-in engine needs the engine lane to accept `exp_cond` into `adaptive_lif` or run `exp_curr`.
- Unprobed cells of a cluster show only their spike flash (only probed neurons have a voltage trace).
- Lesson 1.1's goal "fires at least one spike" did not tick while running live (engine lane's checker, D10 uses "Run to test").

## Round 3 (merge with the shell's bench)
- Merged `main` (shell bench): `shot.rs` keeps the shell's bench scenes; the `inspector` scene expects DETAILS + WHAT MATTERS + Push. `shelf_works_in_a_small_window` opens the narrow "Parts" rail first.
- Fixed a layout break: in the new bench the empty-canvas overlay (an egui Area as wide as the canvas) swallowed shelf drops, so dragging the first part onto an empty canvas did nothing. The canvas now takes the drop by pointer position inside its rect, not by hover.
- Small input groups (e.g. Random spikes, 10 cells) use the cluster body too, drawn as spike dots that flash.
- Verified in the merged app on display 184 (`41-47.png`): shelf in the bench's left column, drag into an empty canvas, Random spikes -> Neuron -> Neuron firing, link chip on the selected link, Coach line along the canvas bottom, Push dial (200 pA), 5-cell cluster.
- bionet-app: 803/803 pass; clippy clean on canvas files.
