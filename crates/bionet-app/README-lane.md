# Lane `app`: deviations from docs/plans/app.md

Crate `bionet-app` (binary `bionet-app`, library `bionet_app`). Features: `gui` (eframe/wgpu) and `mock` (in-process engine), both default.

## Deviations

1. **`egui::Id::new` is deprecated in egui 0.37.** Root ids use `egui::Id::unique(..)` (ids.rs, palette.rs, plots.rs, perf.rs, app.rs). Behaviour identical.
2. **hit test `zoom1_hits`:** the plan's point `(35, 0)` lies 5 px from the out port at `(40, 0)` and so hits the port (PORT_HIT_PX = 8). The test uses `(35, 20)` instead, which is outside the grid and clear of ports.
3. **`SelScene` wrapper** (interaction.rs): the plan says `impl SceneQuery for Scene`, but `Scene` has no selection. `SelScene { scene, selection }` implements the trait.
4. **`CanvasOutput` has an extra `outcome: ApplyOutcome` field** (the plan says canvas_ui returns the outcome too but lists no field).
5. **Palette double-click** is detected through `PointerState::button_double_clicked` while the item is hovered, because `Ui::dnd_drag_source` only senses drags.
6. **`ParamOutcome::SendLive(Box<Command>)`**: boxed to satisfy clippy `large_enum_variant`.
7. **Clippy is run with `--no-deps`** (bionet-core itself fails clippy and must not be edited).
8. **Headless tests** run `frames(5)` before `load_demo` and the first Space press: the engine only reports Ready on the second frame and the run command is ignored until then.
9. **Headless `frame()`** calls `FullOutput::textures_delta.clear()` because egui panics on a dropped, unapplied delta.
10. **builtin `exp_cond` also declares state `w`** (init 0, "per-synapse weight"), as in refengine 5.2; plan section 10 lists only `g`, but the event `AddTo{g, Var w}` needs `w` declared for valid IR.
11. **`SimHistory::truncate_after`** recomputes `last_spike` from the remaining spikes (plan test `replay_truncates` requires `last_spike[p1][0] == 5` after truncating from 10).
12. **Extras not in the plan:** `colors::{CANVAS_BG, GRID_DOT, TEXT_DIM, LABEL, NEUTRAL, WHITE, with_alpha}`; `NetworkModel::{body, port_world_pos}`; `hit::link_geoms`; `SimHistory::activity`; `inspector::display_scale`; `BioNetApp::{focus_neuron, now_s, pump_limited}`; `EngineStatus::{label, can_command, is_built}`; `inspector::{effect_to_text, rule_to_text}`.
13. **Cargo.lock:** not changed locally; cargo on dn1 resolves the dependencies. The coordinator regenerates the lock on merge.

## Unverified

The GUI has never been run by a human: wgpu rendering, window creation, real DnD from the palette, mouse wheel and trackpad feel, HiDPI, and the plots' follow behaviour are covered only by headless `Context::run_ui` passes (input events scripted), not by pixels.

# Lane `learn`: deviations from docs/plans/learn.md

1. **Julia host adapter written here (coordinator ruling D1).** The merged main had no adapter. Added optional dependency `bionet-host` behind feature `julia` (in `default`), `hostclient::{HostAdapter, FallbackClient, locate_engine_root}`. Default engine = Julia with automatic fallback to `RefClient`; `--engine julia|ref|mock`. (The plan's section 19.3 said RefClient is the default; the coordinator ruling overrides it.)
2. **Examples schema from content.md:** files are `network.json`, `example.json`, `view.json` (the plan said `network.bionet-view.json`). build.rs embeds `view.json`. No `examples/` directory exists in this lane copy, so `every_example_loads_and_builds` passes with "no examples embedded" and the gallery shows "No examples yet."; the loader is written against the content.md schema but has not run on real example files.
3. **serde limitation:** unknown fields on unit variants of internally tagged enums (`{"kind":"pan","x":1}`) are NOT rejected by serde; the test `task_and_demo_shapes` checks a struct variant instead.
4. **Problems section height:** `min(300, 34 + 130 n)` instead of `min(220, 34 + 70 n)`, because a problem card is about 120 px tall and the buttons were cut off.
5. **Lesson step list** scrolls the entered step into view once (`scroll_to_me`), otherwise the expanded step is clipped away in a 13-step lesson.
6. **Empty-canvas overlay** sits above the canvas, so the headless test `wheel_zoom_anchored` zooms at a point away from the centre.
7. **Playthrough helper tests** (`enter_step_resets_params`, `control_change_stops_capture`, `mock_engine_blocks_experiments`, `live_ticks_fill_in_order`) live in `lesson::playthrough` instead of `lesson::run::tests` (they need the RefClient helpers; `remap_union_probe` is in `lesson::run::tests`).
8. **`remap_frame` signature** takes the inverse pop map and the pop map separately; `StepState` has an extra `numeric_touched`; `UiCounters` module is `lesson::tasks`; `Celebration::new(start_s, n_quiz)`; `celebration_ui` takes `now_s`.
9. **Settings window** takes an extra `confirm_reset: &mut bool` for the inline confirmation.
10. **Library tests** accept extra `.bn` files (content lane adds 16): `embedded_all_compile` and `has_library` check presence, not an exact list.
11. **bionet-lesson unit-variant `Step`/`Lesson` literals** in validate tests were extended with the new fields; clippy `collapsible_match` fixes in validate.rs.
12. **Rendering of symbol glyphs** (`✓ ⇄ ✦ ▶ ⏸ ⚠ ✖`) shows as boxes in the CPU-rasterized PNGs (the headless font atlas path); the existing `▶ Run` button of the merged transport bar shows the same, so this is a screenshot artifact until a human looks at the real window. Unverified.

## Measurements (informational)
Lesson 0 `first_run` on bionet-ref: mean_rate cells [200,1000) = 44.5 Hz (>= 30); first spike of cells 12.7 ms (< 25); drive spike_count 1028 (> 0); v_max cells[0] = -50.0004 mV (in [-51, -49.5]). All pass.

# Lane `ui`: deviations from docs/plans/ui-polish.md

Fonts: Inter 4.1 (SIL OFL 1.1), assets/fonts/OFL-Inter.txt. Shipped installers must include that file.

1. **`Id::new` is deprecated in egui 0.37**: all ids use `Id::unique` (stable hash). The gallery/unsaved/restore modals now use stable ids (the old per-frame-random ids kept restarting the fade-in).
2. **Root ui style refresh**: `frame()` calls `ui.set_style(ctx.global_style())` after applying settings, otherwise the first frame uses the old text styles (panic on the custom `overline` style).
3. **`widgets::tabs`** items carry the tab colour as a 5th tuple field; `widgets` also has `run_button`, `button_wide`, `button_wide_enabled`, `icon_button_sized`, `tag_chip`, `section_colored` (helpers, no behaviour change). `widgets::Kind` is the button kind (not `bionet_core::ir::Kind`).
4. **Icons**: `Help` is drawn with strokes (a question-mark curve), not a text glyph (shapes are pure and have no fonts). `icons::shapes2` takes the second colour; `shapes` uses black for it.
5. **Lesson picker** shows the overline `LESSON {n}` (plan section 11.2) so the scene expects `LESSON 1` instead of `Lesson 1`.
6. **Plots**: when following, `t_end = max(t_now, window)` (not `t_now`) so the first window starts at 0 instead of showing negative time. Scene `plots` expects ` ms`, `threshold`, `mV` (a hover readout with ` ms · ` needs a hit on a trace). Dropped dependency `egui_plot` (no other use).
7. **Scenes**: `docs` renders at 1600x1500 so the whole component page is in the image (the page is longer than the dock). `differs_enough` threshold lowered from 5 % to 1 % (the splash is mostly flat background). Contact-sheet tiles of odd-sized scenes (`high_contrast` zoomed 1.4x) are resampled to 400x250 (`shot::fit_tile`).
8. **colors tests**: `lesson0_colors` (from_spec of lesson 0) is not written; `demo_roles` asserts by role on the demo.
9. **Selected-card ring, rail colour**: the slider rail uses egui's `widgets.inactive.bg_fill` (bg_sunken), not bg_active.
10. `lesson/playthrough.rs` was not touched (coordinator request).
