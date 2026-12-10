# fix4-canvas lane log (polish round, canvas/drawing)
Branch `fix4-canvas`, worktree `dn1:~/code/BioNet-rd-fix4-canvas`, display 186. Helper scripts in `dn1:~/fix4canvas186/`
(`lane.sh check|build|test|testv`, `full.sh`). Screenshots: `.scratch/redesign/shots/fix4-canvas/`.

## Done
- **L4 bench stays put** (`app.rs`, `hit.rs`, `canvas.rs`): a part added from the shelf (drag or click) refits the view
  only when its extent (body, header, name, dial) would be off-screen or under the Coach band, or when it is the first
  part and its cell is too small to read (DN7; the old "≤ 6 parts" refit on every drop is gone, `MIN_CELL_PARTS`
  removed). A dropped part is nudged (`hit::settle_part` / `clear_offset`, 20 world units at a time, shortest move,
  up/down first) off the wires that were there before it, off other parts and out of the Coach band. A new link whose
  curve leaves the view refits.
- **Coach band** (`geom::COACH_BAND_PX` 56, `fit_clear`, `clear_area`): every fit (auto and View > Fit) leaves the
  bottom band free; drops keep out of it. Canvases under 280 px high keep their full height.
- **Backward links loop above the parts** (`links::link_geom_routed`, `LOOP_CLEARANCE` 48 so they clear card
  headers), not under the Scope/Coach; fit includes the loops.
- **Link chip** (`coach.rs`): Learn shows only where it is taught (`BioNetApp::offer_learn`: free bench, or a lesson
  whose allowed parts include the Learn synapse: Stage 5 and the project), or when the link already learns; same rule
  in Details (`InspectorCtx.offer_learn`). The chip closes on step change (`enter_step` drops link selections). Its place
  is chosen among below / above / four corners beside the wire's middle by fewest wire samples and parts under it, never
  over the middle (the "learns" mark and wire label) and never under the floating Details sheet
  (`CanvasFrameState.covered` = `dock_rect`); it stays above the Coach band.
- **Source glyph** (`canvas::is_source`, `draw_source`): a one-cell input (One spike, one-cell Steady beat) is a rounded
  square with its part icon, a short axon to its out dot, its name under it, lighting on a spike (same M1 flash/glow
  rules as cells), cell-style selection/hover/highlight rings. No header (hit test too).
- **Near-threshold fill** (`canvas::voltage_fill`, `SUB_FILL_MAX` 0.85): subthreshold fill is scaled to at most 0.85 of
  the firing ring; only a spike reaches the ring (fast firing keeps its steady 0.9 fill plus glow outline).
- **Tooltips** (`canvas::canvas_tip`): on a cell or source glyph (name under the part) the tooltip opens above the
  pointer; on cards (name in the header) below it as before.

## Tests added
`geom::fit_clear_keeps_the_coach_band_free`, `hit::a_part_dropped_on_a_wire_moves_off_it`,
`hit::a_dropped_part_keeps_out_of_the_coach_band_and_off_other_parts`, `coach::the_chip_keeps_off_other_wires`
(incl. Details sheet), `canvas::a_cell_near_its_firing_line_is_not_full`, headless `canvas::bench_tests::*` (drop on a
wire lands off it and the view does not move; cell tooltip clear of its name; one-cell input is a compact glyph; chip
offers Learn on the free bench, not in 2.3, and closes on the next step). Link tests updated for loops above.

## Verified in the real app (display 186, `01-11.png`)
Steady beat as a glyph; tooltip "Neuron 1 · click to see its voltage" above the cell, name visible (`04`); Excite link
chip below the wire (`05`); a Neuron dropped on the wire lands under it, view unchanged (`06`); backward Neuron 1 ->
Neuron 2 link loops above, chip placed above clear of both wires (`07`); 1.1 at 170 pA (-51.4 mV) shows a clear gap to
the dashed firing line (`10`), at 190 pA firing with the glow outline (`11`); the fitted cell sits above the Coach band.

## Notes / left
- Lesson ghost slots of one-cell inputs are still drawn as dashed cards (`lesson/ghost.rs`).
- Parts the student drags into the Coach band by hand can still sit under the Coach line (only fits and drops avoid it).
