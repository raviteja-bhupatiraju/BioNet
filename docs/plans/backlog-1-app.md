# Backlog 1: app (title bar lesson detail, restart hints, plot text size)

Planner: Opus, 2026-11-15. Executor: Sonnet, no other context needed. Crate: `crates/bionet-app` (all paths below are
relative to `/mnt/c/code/BioNet/crates/bionet-app/` unless they start with `/`).

Three items, executed in the order of section 4:

- **T (title bar)**: the custom title bar's tooltip names the unit and the step ("Unit 1: The Brain as Computer",
  "Step 3 of 7: Stronger push, bigger spike?"); the visible bar text gets " · Step 3 of 7" when it fits.
- **R (restart hints)**: the two settings that apply only at the next start (window frame, compute device) say so,
  show an inline "Saved. Close and reopen BioNet ..." note after a change, and raise one toast per run.
- **P (plot text size)**: Settings > Plot text size (Normal / Large / Extra large = 1.0 / 1.25 / 1.5), persisted,
  applied at once, through one mechanism (`plots::PlotText`, fed by `theme::plot_text(ctx)`) used by every plot text.

---

## 0. Rules for the executor

### 0.1 Hard rules
- Do not change component ids, lesson ids, step ids, pinned numbers, grading values.
- Do not touch anything under `/mnt/c/code/BioNet/docs/` except this plan's "Executor notes" section at the end.
  No test reads a guide file for the strings changed here (checked: only `filemenu.rs:863-865` mention guide file
  names, and they test file locations, not contents). The student guide's Settings section and
  `docs/guide/img/settings.png` become stale; that is out of scope (say so in the Executor notes, nothing else).
- Strings the code READS stay unchanged: `hostclient.rs` fallback markers, `research/status.rs`
  `COMPUTE_DEVICE_PREFIX = "Compute device"` (the new Settings texts may start with "Compute device"; nothing parses
  them), `settings::TITLEBAR_CHECK`, `settings::TITLEBAR_FORCED`, `RESET_*`.
- Shot expected texts that must keep matching (by `contains`): the `settings` scene needs "Settings", "Text size",
  "Reduce motion", "High contrast", "Theme", "Dark", "Light", "System", "standard window frame",
  "Reset all progress", "Advanced (compute device, code editor)" (`shot.rs:386`). The plan keeps all of them.
- Vocabulary: workspaces are **Learn / Sandbox / Analyze**; the in-app simulator is the **built-in engine**, the
  Julia one the **full engine**.
- Files this plan edits: `src/settings.rs`, `src/theme.rs`, `src/plots.rs`, `src/titlebar.rs`, `src/filemenu.rs`
  (only `title_parts`'s neighbourhood and the 4 tooltip lines of `menu_bar`), `src/instruments/shots.rs`, plus these
  extra files with reasons:
  - `src/app.rs`: 3 added lines (the Settings window's toast must go through `BioNetApp::toast`; the Settings window
    has no access to the app).
  - `src/tutorial/widgets/plot.rs` and `src/tutorial/widgets/field2d.rs`: the small plots inside lesson pages are
    plots too ("consistent across ALL plots"); text and gutter sizes only, 9 lines in total. The later
    backlog-3-lessonfeatures executor works on the same crate after this plan; these edits are small and local.
  - `src/shot.rs` (shared test file): exactly two edits, listed with exact OLD/NEW (C24, C25). No edits to
    `src/polish_shots.rs` or `src/tutorial/shots.rs` (checked: `polish_shots.rs:247-252` calls
    `plots::empty_text`, whose signature does not change).
- Edit with the Edit tool by OLD text (line numbers are for orientation; they shift after earlier edits in the same
  file). Read a file before editing it. Where an OLD text occurs twice in a file, the plan says `replace_all`.
- Do not edit other comments than the ones the change table lists.
- All builds, tests and clippy run on dn1 (section 4 commands). Never start the GUI. Headless `--headless --shot`
  runs are allowed (no window).

### 0.2 Decisions (final; do not revisit)
1. **OS window title unchanged.** `window_title()` stays "BioNet — Lesson 1.3 · title". The step is NOT added to the
   OS title: it would change the taskbar entry and make screen readers re-announce the window at every step; the
   lesson HUD already shows "LESSON 1.3 · STEP 3 OF 7". Only the custom bar's own text and tooltip get the detail.
2. **Visible custom bar text in a lesson**: "Lesson 1.1 · The neuron and its all-or-none spike · Step 3 of 7" when
   all of it fits. Narrow-window drop order: (1) the " · Step 3 of 7" suffix, (2) the lesson title is shortened with
   "…", (3) the project text, (4) "BioNet", (5) the logo (2-5 are today's `titlebar::plan`). The tooltip always
   carries the full detail; with no title block shown the HUD carries it.
3. **Tooltip text** (lines joined with `\n`): line 1 `window_title()`; in a course lesson line 2
   "Unit {n}: {unit title}" from the course manifest; in any lesson the last line "Step {i} of {n}: {step title}"
   ("Step {i} of {n}" if the step title is empty); outside a lesson line 2 is the file path of a saved network (as
   today). Extra labs and bosses have no unit line.
4. **Restart-only settings** (found by reading how each setting is applied): `system_titlebar` (read once in
   `main.rs:145` before the window exists) and `backend` (read by `hostclient::backend_env_from_settings()` when the
   engine process is spawned, `hostclient.rs:92`). All others apply at once: `text_scale`, `theme`, `reduce_motion`
   (`apply_to_ctx` on every change, `app.rs:1578`), `autosave` (`filemenu.rs:373`), `workspace` (switches at once,
   `app.rs`), `editor_command` (read at each use, `editor.rs:215`), game features (`game_set_features`),
   `dock_width` (not in the Settings window), and the new `plot_text`.
5. **"This run started with"** values for the two restart-only settings are kept in egui temp data
   (`Id::unique("bionet_settings_at_start")`), taken the first time the Settings window is drawn in this run (only
   the Settings window changes these two fields, so that snapshot equals the values this run uses).
   The inline note shows while the setting differs from that snapshot; the toast shows once per run per setting
   (`Id::unique("bionet_restart_toasts")`), the first time a click makes it differ. No toast and no "Saved" note for
   the window frame while `BIONET_SYSTEM_TITLEBAR` forces it (the existing forced note explains).
6. **Plot text vs Text size**: Text size (`text_scale`, egui zoom factor) scales the whole UI, plots included. Plot
   text size multiplies only the text drawn inside plots and instruments (and the gutters that hold that text), on
   top of Text size. UI wording: Text size keeps its label; the new row is "Plot text size" with the one-line note
   "Only plot and instrument labels, on top of Text size." and the hover text "Larger plot labels are easier to read
   on a projector." on its label.
7. **Mechanism**: `theme::set_plot_text(ctx, k)` / `theme::plot_text(ctx) -> f32` (egui temp data, default 1.0,
   clamped to [1.0, 1.5]), set by `settings::apply_to_ctx`. `plots::PlotText { k }` with `px/prop/mono/bold` is the
   only way plot code sizes text; at k = 1.0 every number is multiplied by exactly 1.0, so Normal is pixel-identical
   to today (except the readout-box wrap, decision 9).
8. **What scales with k**: every plot font size; the card title row (26), the plot area's left (58) and bottom (24)
   gutters, `FIGURE_TOP_WITH_YLABEL` (42), legend chip height (20) and offsets (3, 13), the minimum raster band
   height for a name (14), the heatmap colour-bar position (190 from the right) and the legend reserve beside it
   (200), the Scope header legend labels (12 pt), the empty-state thresholds. Not scaled: the right gutter (10),
   chip paddings, marker and icon sizes except the Press Run icon, line widths.
9. **Readout box lines wrap** at the plot width (`painter.layout(..., (area.width() - 24.0).max(40.0))` instead of
   `layout_no_wrap`): at Extra large a long readout line no longer runs under the plot clip. At Normal this only
   changes lines that were already cut off.
10. **Lesson-page plots** (`MiniPlot`, `field2d`) follow Plot text size too (fonts and gutters). Canvas cards,
    diagrams, SVG book figures, the lesson panel and the inspector are not plots and do not change.
11. **Settings window scrolls** when it is taller than the window (it already overflowed at Text size 160 %): an
    `egui::ScrollArea` inside the window, `max_height = content height - SETTINGS_TOP - SETTINGS_CHROME_H`.
    The window gets a fixed id `Id::unique("bionet_settings")` so tests can read its rect.
12. **Persistence**: field `plot_text: PlotTextSize` added LAST in `Settings` and in `Default` (after `dock_width`
    and `system_titlebar`; there are no later fields today). JSON names `"normal" | "large" | "extra_large"`;
    missing = Normal; an unknown value or a wrong type reads as Normal without discarding the rest of the file.
13. **Screenshot scenes at a plot text size**: any scene name may end in `+large` or `+xl`
    (`settings::plot_text_scene`), e.g. `plots+xl`, `ws_lab_1180+large`, `instr_fi+xl`, `instr_app+xl`. Not added
    to `SHOTS` / `SCENES` (no change to the `all` runs).

---

## 1. Change table

Risk: L low, M medium. Test ids refer to section 2.

| id | item | file:line (today) | OLD | NEW | risk | test |
|---|---|---|---|---|---|---|
| C1 | P | settings.rs:1 | `//! User settings and accessibility: theme, text size, reduce motion.` | `//! User settings and accessibility: theme, text size, plot text size, reduce motion.` | L | - |
| C2 | P | settings.rs:25-26 | field `system_titlebar` (last field) | same, then field `plot_text` (3.1) | L | S1-S4 |
| C3 | P | settings.rs:56-57 | end of `impl Backend` | add `PlotTextSize`, `lenient_plot_text`, `plot_text_scene` (3.1) | L | S1-S4 |
| C4 | P | settings.rs:71 | `system_titlebar: !cfg!(windows),` | same + `plot_text: PlotTextSize::Normal,` | L | S2 |
| C5 | P | settings.rs:98-101 | `apply_to_ctx` | + `theme::set_plot_text(ctx, s.plot_text.scale());` | L | S5 |
| C6 | R,P | settings.rs:113-116 | title-bar consts | new/changed consts (3.2) | L | S6-S9 |
| C7 | R | settings.rs:131-135 | `SettingsOut` | + `restart_toast: Option<&'static str>` | L | S7 |
| C8 | R,P | settings.rs:137-226 | `settings_window` | new body (3.3): scroll area, Plot text row, restart notes, toasts | M | S5-S11 |
| C9 | P | theme.rs:511-513 | `reduce_motion` fn | + `plot_text`, `set_plot_text` (3.4) | L | TH1 |
| C10 | P | plots.rs:242 | `const GAP: f32 = 12.0;` | same + `PlotText` struct (3.5) | L | PL1 |
| C11 | P | plots.rs:248-268 | `card_frame`, `plot_area`, `raster_gutter`, `raster_area` | take `pt` (3.5) | M | PL1, PL2 |
| C12 | P | plots.rs:270-309 | `draw_x_axis`, `draw_x_axis_labeled`, `readout_chip` | take `pt` (3.5) | M | PL2, PL3 |
| C13 | P | plots.rs:369-375 | `empty_note` head | take `pt` (3.5) | M | PL2 |
| C14 | P | plots.rs:412-747 | `plots_ui` (25 sites) | through `pt` (3.5) | M | PL2 |
| C15 | P | plots.rs:765-774 | `figure_layout(card, fig)` | `figure_layout(card, fig, pt)` | L | PL1 |
| C16 | P | plots.rs:835-1087 | `paint_figure` (20 sites) | through `pt`; readout wraps (3.5) | M | PL3, PL4 |
| C17 | P | plots.rs:1232 | `figure_layout(..., &fig)` in test | `..., &fig, PlotText::NORMAL)` | L | existing `overlay_aligns` |
| C18 | P | tutorial/widgets/plot.rs:73-87,154-155,164-166 | `MiniPlot` gutters, font, legend chip, `from_screen` | scaled by `k` (3.6) | L | MP1 |
| C19 | P | tutorial/widgets/field2d.rs:253,304,312,324 | shrink and font lines | scaled by `k` (3.6) | L | existing field2d tests |
| C20 | R | app.rs:1586-1588 | `if out.reset_progress { ... }` | same + toast (3.7) | L | S8, S9 |
| C21 | T | filemenu.rs:413-414 | end of `title_parts` | + `title_step`, `title_unit`, `title_tooltip` (3.8) | L | T2, T3 |
| C22 | T | filemenu.rs:514-518, 526 | inline tooltip + `title_block(ui, &project, &tooltip, active)` | `title_tooltip()`, `title_step()` passed (3.8) | L | T2, T3 |
| C23 | T | titlebar.rs:101-152 | after `plan`; `title_block` | + `STEP_SEP`, `plan_with_step`; `title_block` takes `step` (3.9) | M | T1-T3 |
| C24 | P | shot.rs:198-200 | head of `build_scene_themed` | `+large`/`+xl` suffix (3.10) | L | PL2, screenshots |
| C25 | P | shot.rs:380-382 | head of `expected_texts` | strip the suffix (3.10) | L | screenshots |
| C26 | P | instruments/shots.rs:28-29, 325-336, 339-341 | `expected_texts`, `render_scene`, `render_app_scene` | suffix + `set_plot_text` (3.11) | L | PL3, screenshots |

---

## 2. Tests (new and updated), with inputs and expected outputs

All new tests go into existing test modules unless a new module is named. `Headless` tests need feature `mock`
(default features include it).

### settings.rs, `mod tests` (append after `look_follows_theme`)
- **S1 `plot_text_json`**: `serde_json::from_str::<Settings>("{}")` -> `plot_text == PlotTextSize::Normal`;
  `{"plot_text":"large"}` -> Large; `{"plot_text":"extra_large"}` -> ExtraLarge;
  `{"plot_text":"huge","reduce_motion":true}` -> Normal and `reduce_motion == true`;
  `{"plot_text":3}` -> Normal; `{"plot_text":null}` -> Normal;
  `serde_json::to_string(&PlotTextSize::ExtraLarge)` == `"\"extra_large\""`.
- **S2 `plot_text_is_the_last_field`**: `serde_json::to_string(&Settings::default()).unwrap()` ends with
  `"plot_text":"normal"}`; a round trip of `Settings { plot_text: PlotTextSize::Large, ..Default::default() }` gives
  back Large.
- **S3 `plot_text_scale_and_labels`**: scales `[1.0, 1.25, 1.5]` and labels `["Normal", "Large", "Extra large"]` for
  `PlotTextSize::ALL` in order.
- **S4 `plot_text_scene_suffix`**: `plot_text_scene("plots+large") == Some(("plots", Large))`,
  `plot_text_scene("instr_fi+xl") == Some(("instr_fi", ExtraLarge))`, `plot_text_scene("plots") == None`,
  `plot_text_scene("ws_lab_1180+xl") == Some(("ws_lab_1180", ExtraLarge))`.
- **Updated `old_settings_file_loads_new_fields_default`**: add `assert_eq!(s.plot_text, PlotTextSize::Normal);`
  after `assert_eq!(s.system_titlebar, !cfg!(windows));` (the first one, line 261).
- **S6 `restart_notes_say_next_start`**: `TITLEBAR_NOTE.ends_with(RESTART_NOTE)`,
  `BACKEND_NOTE.ends_with(RESTART_NOTE)`, `BACKEND_NOTE.starts_with("Compute device")`, and
  `crate::widgets::toast_kind(TITLEBAR_TOAST) == crate::widgets::ToastKind::Info` and the same for `BACKEND_TOAST`.

### settings.rs, `mod window_tests` (Headless)
Helper change: in `confirming()`, add `h.set_height(1400.0);` as its second line (after `let mut h = Headless::new();`)
so the two reset tests keep the confirm button unscrolled with the new rows.
- **S5 `plot_text_applies_at_once`**: `Headless::new()`, `frames(3)`, `load_demo()`, `settle(6, 40)`. Collect the
  font sizes of text shapes equal to "t (ms)" (`t.galley.job.sections[0].format.font_id.size`): `[11.0, 11.0]`.
  `show_settings = true`, `frames(3)`, click the centre of the visible text "Large" (`visible_texts`), `frames(3)`.
  Expect `h.app.settings.plot_text == Large`, `crate::theme::plot_text(&h.ctx) == 1.25`, sizes `[13.75, 13.75]`.
- **S7 `restart_hints_sit_under_both_restart_settings`**: `set_height(1400.0)`, `frames(3)`, `show_settings = true`,
  `frames(3)`. Texts contain `TITLEBAR_NOTE`; click the visible "Advanced (compute device, code editor)"; `frames(3)`;
  texts contain `BACKEND_NOTE`; texts contain neither `TITLEBAR_PENDING` nor `BACKEND_PENDING`; `h.app.toasts` is
  empty.
- **S8 `changing_the_frame_notes_it_and_toasts_once`**: `set_height(1400.0)`, open Settings as in S7. Let
  `before = h.app.settings.system_titlebar`. Click the visible text `TITLEBAR_CHECK` (find with `visible_texts`, the
  text equals the constant). `frames(3)`. Expect `system_titlebar == !before`, texts contain `TITLEBAR_PENDING`,
  `toasts.iter().filter(|(t, _)| t == TITLEBAR_TOAST).count() == 1`. Click it again, `frames(3)`: value `== before`,
  no `TITLEBAR_PENDING`, toast count still 1. Click a third time, `frames(3)`: `TITLEBAR_PENDING` back, toast count
  still 1.
- **S9 `changing_the_compute_device_notes_it_and_toasts_once`**: `set_height(1400.0)`, open Settings, open
  Advanced as in S7, click the visible text "GPU" (exact), `frames(3)`. Expect `settings.backend == Backend::Gpu`,
  texts contain `BACKEND_PENDING`, one `BACKEND_TOAST`. Click "Automatic", `frames(3)`: no `BACKEND_PENDING`.
- **S10 `forced_frame_shows_no_pending_note`**: `set_height(1400.0)`, `h.app.titlebar_forced = true`, open Settings,
  click `TITLEBAR_CHECK`, `frames(3)`: texts contain `TITLEBAR_FORCED`, not `TITLEBAR_PENDING`; no `TITLEBAR_TOAST`.
- **S11 `settings_window_fits_the_window`**: default 1600 x 1000. `frames(3)`, `show_settings = true`, `frames(3)`.
  `let r = h.ctx.memory(|m| m.area_rect(egui::Id::unique(SETTINGS_ID))).expect("settings window");`
  `r.max.y <= h.screen.max.y + 0.5`; visible texts contain "Plot text size", "Text size" and
  "Advanced (compute device, code editor)". Then click "Advanced (compute device, code editor)", `frames(5)`: the
  window rect bottom is still `<= h.screen.max.y + 0.5` (the content scrolls).

### theme.rs, new module at the end of the file
- **TH1 `plot_text_defaults_and_clamps`**: `let ctx = egui::Context::default();` `plot_text(&ctx) == 1.0`;
  `set_plot_text(&ctx, 1.25)` -> 1.25; `9.0` -> 1.5; `0.5` -> 1.0; `f32::NAN` -> 1.0.

### plots.rs
- **PL1 `plot_text_scales_fonts_and_gutters`** (in `mod tests`): `PlotText { k: 1.5 }.prop(11.0).size == 16.5`;
  `.mono(10.5)` size 15.75 and family `egui::FontFamily::Monospace`; `.bold(12.0).size == 18.0`;
  card `Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 300.0))`:
  `plot_area(card, PlotText::NORMAL) == Rect::from_min_max(pos2(58.0, 26.0), pos2(590.0, 276.0))`,
  `plot_area(card, PlotText { k: 1.5 }) == Rect::from_min_max(pos2(87.0, 39.0), pos2(590.0, 264.0))`;
  a `Figure::new("V", "t (ms)", "v (mV)")` with one line (as in `overlay_aligns`):
  `figure_layout(card, &fig, PlotText { k: 1.5 }).area.min.y == 63.0`, with `PlotText::NORMAL` `== 42.0`;
  `raster_gutter_at(20.0, 500.0, 1.5) == 87.0`, `raster_gutter_at(20.0, 500.0, 1.0) == raster_gutter(20.0, 500.0)`,
  `raster_gutter_at(400.0, 500.0, 1.5) == 150.0`.
- **PL2 `scope_text_fits_at_every_plot_text_size`** (in `mod scope_layout_tests`): for each size in
  `PlotTextSize::ALL` build `crate::shot::build_scene_themed(name, Dark)` with name `"plots"`, `"plots+large"`,
  `"plots+xl"`; then `h.hover(h.app.canvas_rect.center()); h.frames(2);` (no readout chip). Walk all shapes
  (recurse into `Shape::Vec`) into `(text, rect = from_min_size(pos, galley.size()), clip_rect, font size, elided)`.
  `title` = rect of the text "Raster: one dot per spike" (must exist). `cards` = items with
  `clip.min.y >= title.min.y - 20.0`. Expect, per size with `k = size.scale()`:
  1. `crate::theme::plot_text(&h.ctx) == k`;
  2. exactly 2 `cards` items with text "t (ms)", each font size within 0.01 of `11.0 * k`;
  3. every `cards` item: `clip.expand(0.5).contains_rect(rect)` (nothing cut);
  4. no two `cards` items overlap: `!a.rect.shrink(0.5).intersects(b.rect.shrink(0.5))`;
  5. no `cards` item with text in `["Random input", "Excitatory (E)", "Inhibitory (I)"]` is `elided`;
  6. some item (anywhere) with text "Excitatory (E)" has font size within 0.01 of `12.0 * k` (header legend).
  Baseline rule: the Normal pass is today's layout. If check 3 or 4 fails at Normal, the failure is pre-existing:
  exclude exactly that text (check 3) or that pair of texts (check 4) by string for all three sizes, and write it in
  the Executor notes. Never change Normal geometry to make it pass.
- The two existing tests in `scope_layout_tests` stay as they are.

### instruments/shots.rs, `mod tests`
- **PL3 `instrument_text_fits_at_every_plot_text_size`**: helper
  `fn figure_texts(name, size, card) -> (Vec<(String, Rect, Rect, f32)>, String /*title*/, String /*y label*/)`
  (Stage 1200 x 700, `crate::theme::set_plot_text(&stage.ctx, size.scale())`, 3 frames of `panel.show(ui, card, ..)`
  as in `hopf_labels_clear_of_the_readout`; title and y label from `panel.fig`). Scenes
  `["instr_fi", "instr_isi", "instr_phase_fhn", "instr_gating", "instr_rate", "instr_space_time"]` x
  `PlotTextSize::ALL` x cards `[Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)),
  Rect::from_min_size(pos2(16.0, 16.0), vec2(788.0, 488.0))]`. Expect:
  1. the text equal to the title has font size within 0.01 of `12.0 * k`;
  2. every text: `card.expand(0.5).contains_rect(rect)` and `clip.expand(0.5).contains_rect(rect)`;
  3. no two texts overlap (`shrink(0.5)`), except pairs where one text is the y-axis label and the other parses as
     `f64` (a y tick next to the y label: known, not in scope).
  Same baseline rule as PL2 (pre-existing Normal failure -> exclude exactly that text/pair for all sizes, report).
- **PL4 `hopf_labels_clear_at_every_plot_text_size`**: the body of `hopf_labels_clear_of_the_readout` in a loop over
  `PlotTextSize::ALL`, with `crate::theme::set_plot_text(&stage.ctx, size.scale())` after `Stage::new`; same
  assertions.

### tutorial/widgets/plot.rs, new module at the end of the file
- **MP1 `gutters_grow_with_plot_text`**: `r = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 200.0))`;
  `MiniPlot::plot_rect(r, 1.0) == Rect::from_min_max(pos2(46.0, 8.0), pos2(390.0, 170.0))`;
  `MiniPlot::plot_rect(r, 1.5) == Rect::from_min_max(pos2(69.0, 12.0), pos2(390.0, 155.0))`.

### titlebar.rs
- **T1 `step_is_dropped_first`** (in `mod tests`): `(nw, pw, sw) = (50.0, 200.0, 290.0)`,
  `fixed = DIVIDER_W + LOGO_W + GAP + nw + GAP`, `all = theme::TITLE_DRAG_MIN + fixed + sw`.
  `plan_with_step(all, nw, pw, Some(sw)) == (plan(all, nw, sw), true)` and its `project_w == Some(sw)`;
  `plan_with_step(all - 1.0, ..)` -> `(p, false)` with `p.project_w == Some(pw)` and `!p.truncated`;
  `plan_with_step(theme::TITLE_DRAG_MIN + fixed + 100.0, ..)` -> `(p, false)`, `p.truncated`, project_w 100 (1e-3);
  for `avail` in 0..900: `plan_with_step(avail, nw, pw, None) == (plan(avail, nw, pw), false)`;
  for `avail` in 0..1200 with `Some(sw)`: width never decreases as avail grows, block + `TITLE_DRAG_MIN <= avail`
  unless NONE, and `shown` implies `project_w == Some(sw)`.
- **T2 `lesson_tooltip_names_unit_and_step`** (in `mod headless_tests`): `Headless::with_ref()`,
  `titlebar = Custom`, `set_width(2000.0)`, `frames(5)`, `crate::tutorial::debug_open_tutorial(&mut h.app)`,
  `frames(2)`, `crate::tutorial::debug_open_lesson(&mut h.app, "t01_01_computing_element")`, `settle(6, 40)`.
  Expect lesson id `"bionet.tutorial.t01_01_computing_element"`, `n = steps.len()` (7 today; assert `n >= 3`).
  `debug_mark_done_until(2)`, `lesson_goto(2)`, `settle(3, 20)`. Expect
  `title_step() == Some("Step 3 of {n}")`, `title_unit() == Some("Unit 1: The Brain as Computer")`,
  `title_tooltip().lines()` == `[window_title(), "Unit 1: The Brain as Computer", "Step 3 of {n}: {steps[2].title}"]`
  (today "Step 3 of 7: Stronger push, bigger spike?"), `!window_title().contains("Step ")`.
  `row(&h)` has a text starting with "Lesson 1.1 \u{b7} " and ending with "\u{b7} Step 3 of {n}".
  Hover the centre of the row text "BioNet", `frames(45)`: some collected text contains
  "Unit 1: The Brain as Computer". Then `hover(pos2(800.0, 500.0))`, `set_width(1180.0)`, `settle(6, 40)`: no row
  text contains "Step ", and a row text starts with "Lesson 1.1".
  Fallback (only if the hover assertion alone fails): delete that one hover assertion, keep the rest, and report it
  in the Executor notes; do not change how `title_block` senses the pointer.
- **T3 `extra_lab_tooltip_has_no_unit`**: `Headless::with_ref()`, Custom, `frames(5)`, `start_lesson(0).unwrap()`,
  `settle(6, 40)` (1600 wide). `title_unit() == None`; tooltip lines ==
  `[window_title(), "Step 1 of {n}: {steps[0].title}"]`; a row text starts with "Extra lab \u{b7} " and ends with
  "\u{b7} Step 1 of {n}".
- Existing `lesson_title_in_the_bar` keeps passing unchanged (it checks `starts_with`).

---

## 3. Code

### 3.1 settings.rs: data model (C2, C3, C4)

C2. OLD:
```rust
    /// Draw the operating system's title bar instead of BioNet's own (read at startup; `BIONET_SYSTEM_TITLEBAR` overrides).
    pub system_titlebar: bool,
}
```
NEW:
```rust
    /// Draw the operating system's title bar instead of BioNet's own (read at startup; `BIONET_SYSTEM_TITLEBAR` overrides).
    pub system_titlebar: bool,
    /// Text in plots and instruments (Normal / Large / Extra large), on top of `text_scale`; applied at once.
    #[serde(deserialize_with = "lenient_plot_text")]
    pub plot_text: PlotTextSize,
}
```

C3. OLD (end of `impl Backend`):
```rust
            Backend::Gpu => "GPU",
        }
    }
}
```
NEW:
```rust
            Backend::Gpu => "GPU",
        }
    }
}

/// Settings > Plot text size: the labels and numbers inside plots and instruments, on top of Text size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlotTextSize {
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl PlotTextSize {
    pub const ALL: [PlotTextSize; 3] = [PlotTextSize::Normal, PlotTextSize::Large, PlotTextSize::ExtraLarge];
    /// Factor for every plot text size (`theme::plot_text`).
    pub fn scale(self) -> f32 {
        match self {
            PlotTextSize::Normal => 1.0,
            PlotTextSize::Large => 1.25,
            PlotTextSize::ExtraLarge => 1.5,
        }
    }
    /// Shown in Settings.
    pub fn label(self) -> &'static str {
        match self {
            PlotTextSize::Normal => "Normal",
            PlotTextSize::Large => "Large",
            PlotTextSize::ExtraLarge => "Extra large",
        }
    }
}

/// A plot text value BioNet does not know (a newer or hand-edited file) reads as Normal instead of discarding the
/// whole settings file.
fn lenient_plot_text<'de, D: serde::Deserializer<'de>>(d: D) -> Result<PlotTextSize, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

/// Screenshot scene names may end in "+large" or "+xl" (the scene at Plot text size Large / Extra large).
pub fn plot_text_scene(name: &str) -> Option<(&str, PlotTextSize)> {
    if let Some(base) = name.strip_suffix("+large") {
        Some((base, PlotTextSize::Large))
    } else {
        name.strip_suffix("+xl").map(|base| (base, PlotTextSize::ExtraLarge))
    }
}
```
(The search string `            Backend::Gpu => "GPU",\n        }\n    }\n}` is unique: `env_value` has `Some("gpu")`.)

C4. OLD: `            system_titlebar: !cfg!(windows),` NEW:
```rust
            system_titlebar: !cfg!(windows),
            plot_text: PlotTextSize::Normal,
```

C5. OLD:
```rust
pub fn apply_to_ctx(ctx: &egui::Context, s: &Settings) {
    ctx.set_zoom_factor(s.text_scale);
    theme::apply(ctx, s.theme, s.text_scale, s.reduce_motion);
}
```
NEW:
```rust
pub fn apply_to_ctx(ctx: &egui::Context, s: &Settings) {
    ctx.set_zoom_factor(s.text_scale);
    theme::apply(ctx, s.theme, s.text_scale, s.reduce_motion);
    theme::set_plot_text(ctx, s.plot_text.scale());
}
```

### 3.2 settings.rs: constants (C6)
OLD:
```rust
/// Title-bar checkbox and its notes (A13).
pub const TITLEBAR_CHECK: &str = "Use your computer's standard window frame instead of BioNet's own";
pub const TITLEBAR_NOTE: &str = "Try this if you can't drag or resize the window. Takes effect after BioNet restarts.";
pub const TITLEBAR_FORCED: &str = "Your computer's settings force the standard frame for now.";
```
NEW:
```rust
/// Title-bar checkbox and its notes (A13).
pub const TITLEBAR_CHECK: &str = "Use your computer's standard window frame instead of BioNet's own";
/// Said under every setting that applies only at the next start (backlog-1 R).
pub const RESTART_NOTE: &str = "Takes effect the next time you start BioNet.";
pub const TITLEBAR_NOTE: &str = "Try this if you can't drag or resize the window. Takes effect the next time you start BioNet.";
pub const TITLEBAR_FORCED: &str = "Your computer's settings force the standard frame for now.";
/// Shown while the saved choice differs from the one this run started with.
pub const TITLEBAR_PENDING: &str = "Saved. Close and reopen BioNet to switch the window frame.";
pub const TITLEBAR_TOAST: &str = "Window frame saved. It changes the next time you start BioNet.";
pub const BACKEND_NOTE: &str = "Compute device for the full engine: CPU or graphics card (GPU). Takes effect the next time you start BioNet.";
pub const BACKEND_PENDING: &str = "Saved. Close and reopen BioNet to use this compute device.";
pub const BACKEND_TOAST: &str = "Compute device saved. It changes the next time you start BioNet.";
/// Plot text size row (backlog-1 P).
pub const PLOT_TEXT_LABEL: &str = "Plot text size";
pub const PLOT_TEXT_NOTE: &str = "Only plot and instrument labels, on top of Text size.";
pub const PLOT_TEXT_TIP: &str = "Larger plot labels are easier to read on a projector.";
/// Id of the Settings window (tests read its rect).
pub const SETTINGS_ID: &str = "bionet_settings";
/// Height of the Settings window outside its scrolling content: title row (about 55), margins (about 35), 8 px air.
pub const SETTINGS_CHROME_H: f32 = 98.0;
```

C7. OLD:
```rust
pub struct SettingsOut {
    pub changed: bool,
    pub reset_progress: bool,
}
```
NEW:
```rust
pub struct SettingsOut {
    pub changed: bool,
    pub reset_progress: bool,
    /// A toast to show (a restart-only setting was just changed; once per run per setting).
    pub restart_toast: Option<&'static str>,
}
```

### 3.3 settings.rs: Settings window (C8)
Replace the whole `settings_window` function (from its doc comment line
`/// Settings window. \`confirm_reset\` is ...` through the closing `}` before `#[cfg(test)]`) with:
```rust
/// Values of the restart-only settings as this run started with them: taken the first time the Settings window is
/// drawn (only this window changes them), kept in egui temp data.
fn started_with(ctx: &egui::Context, s: &Settings) -> (bool, Backend) {
    ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(egui::Id::unique("bionet_settings_at_start"), || (s.system_titlebar, s.backend)))
}

/// `text` the first time this run that restart-only setting `k` (0 window frame, 1 compute device) asks for it.
fn restart_toast_once(ctx: &egui::Context, k: usize, text: &'static str) -> Option<&'static str> {
    ctx.data_mut(|d| {
        let shown = d.get_temp_mut_or_insert_with(egui::Id::unique("bionet_restart_toasts"), || [false; 2]);
        (!std::mem::replace(&mut shown[k], true)).then_some(text)
    })
}

/// Settings window. `confirm_reset` is the inline "reset all progress" confirmation state. `game_features`:
/// the active profile's "Game features" switch (None = hidden, e.g. when the teacher decides).
/// `titlebar_forced`: `BIONET_SYSTEM_TITLEBAR` decides this run. `game_on`: the game layer is on (the reset text
/// names stars, XP, badges and streak only then).
pub fn settings_window(ctx: &egui::Context, open: &mut bool, s: &mut Settings, confirm_reset: &mut bool, game_features: Option<&mut bool>, titlebar_forced: bool, game_on: bool) -> SettingsOut {
    let mut out = SettingsOut::default();
    let t = theme::tokens(ctx);
    let start = started_with(ctx, s);
    let note = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(color)).wrap());
    };
    // the content scrolls when the window is too short for it (large Text size, small window)
    let max_h = (ctx.content_rect().height() - SETTINGS_TOP - SETTINGS_CHROME_H).max(160.0);
    // below the two top bars, so the window never covers the menu (P2-22)
    egui::Window::new(theme::b("Settings").size(18.0))
        .id(egui::Id::unique(SETTINGS_ID))
        .fixed_size([420.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, SETTINGS_TOP])
        .open(open)
        .show(ctx, |ui| {
        egui::ScrollArea::vertical().id_salt("settings_scroll").max_height(max_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.label(theme::overline("APPEARANCE", &t));
        ui.label("Theme");
        out.changed |= widgets::segmented(
            ui,
            &mut s.theme,
            &[(ThemeChoice::Dark, "Dark"), (ThemeChoice::Light, "Light"), (ThemeChoice::System, "System"), (ThemeChoice::HighContrast, "High contrast")],
        );
        note(ui, "System follows your computer's light or dark setting.", t.text_muted);
        // ui-polish D3: the bench stays dark on purpose; say so where people choose Light (P2-22)
        note(ui, BENCH_NOTE, t.text_muted);
        ui.add_space(theme::SP_S);
        ui.horizontal(|ui| {
            ui.label("Text size");
            let mut pct = (s.text_scale * 100.0).round();
            if ui.add(egui::Slider::new(&mut pct, 80.0..=160.0).step_by(10.0).custom_formatter(|v, _| pct_label(v)).custom_parser(|t| t.trim().trim_end_matches('%').trim().parse().ok())).changed() {
                s.text_scale = pct / 100.0;
                out.changed = true;
            }
        });
        // backlog-1 P: plot labels only, on top of Text size (which scales everything)
        ui.horizontal(|ui| {
            ui.label(PLOT_TEXT_LABEL).on_hover_text(PLOT_TEXT_TIP);
            out.changed |= widgets::segmented(ui, &mut s.plot_text, &PlotTextSize::ALL.map(|p| (p, p.label())));
        });
        note(ui, PLOT_TEXT_NOTE, t.text_muted);
        out.changed |= ui.checkbox(&mut s.reduce_motion, "Reduce motion (no spike flashes, no confetti, no sliding)").changed();
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("SAVING", &t));
        out.changed |= ui.checkbox(&mut s.autosave, "Keep a recovery copy of my network every 10 seconds").changed();
        note(ui, "If BioNet closes unexpectedly, it offers this copy the next time it starts. Use File > Save to keep your work.", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WORKSPACE", &t));
        out.changed |= widgets::segmented(ui, &mut s.workspace, &crate::workspace::Workspace::ALL.map(|w| (w, w.label())));
        note(ui, "BioNet opens in this workspace. Learn: the course, step by step. Sandbox: build your own networks. Analyze: measurements, sweeps and data export. Switch any time at the top right (Ctrl+1, 2, 3).", t.text_muted);
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WINDOW", &t));
        let frame_changed = ui.checkbox(&mut s.system_titlebar, TITLEBAR_CHECK).changed();
        out.changed |= frame_changed;
        note(ui, TITLEBAR_NOTE, t.text_muted);
        if titlebar_forced {
            note(ui, TITLEBAR_FORCED, t.warning);
        } else if s.system_titlebar != start.0 {
            // backlog-1 R: no confirmation; say it is saved and when it applies
            note(ui, TITLEBAR_PENDING, t.info);
            if frame_changed {
                out.restart_toast = restart_toast_once(ctx, 0, TITLEBAR_TOAST);
            }
        }
        if let Some(g) = game_features {
            ui.add_space(theme::SP_S);
            ui.label(theme::overline("GAME", &t));
            out.changed |= ui.checkbox(g, "Game features (stars, XP, badges and the world map)").changed();
        }
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("PROGRESS", &t));
        if *confirm_reset {
            ui.add(egui::Label::new(reset_confirm_text(game_on)).wrap());
            ui.horizontal(|ui| {
                if widgets::button(ui, Kind::Danger, None, RESET_YES, true).clicked() {
                    out.reset_progress = true;
                    *confirm_reset = false;
                }
                if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                    *confirm_reset = false;
                }
            });
        } else if widgets::button(ui, Kind::Danger, None, RESET_BUTTON, true).clicked() {
            *confirm_reset = true;
        }
        ui.add_space(theme::SP_S);
        egui::CollapsingHeader::new("Advanced (compute device, code editor)").id_salt("settings_advanced").default_open(false).show(ui, |ui| {
            ui.add(egui::Label::new(BACKEND_NOTE).wrap());
            let device_changed = widgets::segmented(ui, &mut s.backend, &[Backend::Auto, Backend::Cpu, Backend::Gpu].map(|b| (b, b.label())));
            out.changed |= device_changed;
            if s.backend != start.1 {
                note(ui, BACKEND_PENDING, t.info);
                if device_changed {
                    out.restart_toast = restart_toast_once(ctx, 1, BACKEND_TOAST);
                }
            }
            ui.horizontal(|ui| {
                ui.label("Code editor");
                out.changed |= ui.add(egui::TextEdit::singleline(&mut s.editor_command).desired_width(240.0)).changed();
            });
            note(ui, "Leave empty to use VS Code, or type the full path of the program that opens component files.", t.text_muted);
        });
        });
    });
    if out.changed {
        *s = s.clone().sanitized();
    }
    out
}
```
Notes: `theme::Tokens` has `info` (theme.rs:66). If the borrow checker rejects `out` being used in nested closures,
it will not: the closures are `FnOnce`/sequential exactly as today; `start` is `Copy`. If rustfmt-style indentation
of the doubled closure bothers clippy, it will not (clippy does not lint indentation).

### 3.4 theme.rs (C9)
OLD:
```rust
pub fn reduce_motion(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(egui::Id::unique("bionet_reduce_motion"))).unwrap_or(false)
}
```
NEW:
```rust
pub fn reduce_motion(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(egui::Id::unique("bionet_reduce_motion"))).unwrap_or(false)
}

/// Settings > Plot text size as a factor (1.0, 1.25, 1.5) for every text the plot painters draw; 1.0 when unset.
pub fn plot_text(ctx: &egui::Context) -> f32 {
    ctx.data(|d| d.get_temp(egui::Id::unique("bionet_plot_text"))).unwrap_or(1.0)
}

/// Set by `settings::apply_to_ctx`; clamped to [1.0, 1.5], NaN -> 1.0.
pub fn set_plot_text(ctx: &egui::Context, k: f32) {
    let k = if k.is_finite() { k.clamp(1.0, 1.5) } else { 1.0 };
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("bionet_plot_text"), k));
}
```
Append at the very end of theme.rs:
```rust
#[cfg(test)]
mod plot_text_tests {
    use super::*;

    #[test]
    fn plot_text_defaults_and_clamps() {
        let ctx = egui::Context::default();
        assert_eq!(plot_text(&ctx), 1.0);
        for (set, want) in [(1.25, 1.25), (9.0, 1.5), (0.5, 1.0), (f32::NAN, 1.0)] {
            set_plot_text(&ctx, set);
            assert_eq!(plot_text(&ctx), want, "set {set}");
        }
    }
}
```

### 3.5 plots.rs (C10-C17): the central mechanism and every call site

C10. OLD: `const GAP: f32 = 12.0;` NEW:
```rust
const GAP: f32 = 12.0;

/// Plot text sizes and the gutters that hold them (Settings > Plot text size, read from `theme::plot_text`). Every
/// text the plot painters of this file draw is sized here; at `k = 1.0` (Normal) the plots are exactly as before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotText {
    pub k: f32,
}

impl PlotText {
    pub const NORMAL: PlotText = PlotText { k: 1.0 };
    pub fn of(ctx: &egui::Context) -> PlotText {
        PlotText { k: theme::plot_text(ctx) }
    }
    /// A Normal-size length (points) at this scale.
    pub fn px(self, normal: f32) -> f32 {
        normal * self.k
    }
    pub fn prop(self, normal: f32) -> egui::FontId {
        egui::FontId::proportional(self.px(normal))
    }
    pub fn mono(self, normal: f32) -> egui::FontId {
        egui::FontId::monospace(self.px(normal))
    }
    pub fn bold(self, normal: f32) -> egui::FontId {
        egui::FontId::new(self.px(normal), theme::bold())
    }
}
```

C11. OLD:
```rust
fn card_frame(painter: &egui::Painter, card: Rect, b: &Bench, title: &str) {
    painter.rect(card, egui::CornerRadius::same(theme::R_LG), b.plot_bg, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    painter.text(card.min + vec2(12.0, 13.0), egui::Align2::LEFT_CENTER, title, egui::FontId::new(12.0, theme::bold()), b.card_title);
}

fn plot_area(card: Rect) -> Rect {
    Rect::from_min_max(card.min + vec2(58.0, 26.0), card.max - vec2(10.0, 24.0))
}

/// Left gutter of the raster card: room for the longest group name (11.5 pt bold) plus 16 px, at least the standard
/// 58 px and at most 30 % of the card (a longer name still ends in "…").
pub fn raster_gutter(name_w: f32, card_w: f32) -> f32 {
    (name_w + 16.0).clamp(58.0, (card_w * 0.3).max(58.0))
}

/// The raster's plot area: like `plot_area`, with the left gutter sized for the group names.
fn raster_area(card: Rect, name_w: f32) -> Rect {
    let mut a = plot_area(card);
    a.min.x = card.min.x + raster_gutter(name_w, card.width());
    a
}
```
NEW:
```rust
fn card_frame(painter: &egui::Painter, card: Rect, b: &Bench, title: &str, pt: PlotText) {
    painter.rect(card, egui::CornerRadius::same(theme::R_LG), b.plot_bg, Stroke::new(1.0, b.plot_frame), egui::StrokeKind::Inside);
    painter.text(card.min + vec2(12.0, pt.px(13.0)), egui::Align2::LEFT_CENTER, title, pt.bold(12.0), b.card_title);
}

fn plot_area(card: Rect, pt: PlotText) -> Rect {
    Rect::from_min_max(card.min + vec2(pt.px(58.0), pt.px(26.0)), card.max - vec2(10.0, pt.px(24.0)))
}

/// Left gutter of the raster card: room for the longest group name (11.5 pt bold) plus 16 px, at least the standard
/// 58 px and at most 30 % of the card (a longer name still ends in "…").
pub fn raster_gutter(name_w: f32, card_w: f32) -> f32 {
    raster_gutter_at(name_w, card_w, 1.0)
}

/// `raster_gutter` at plot text scale `k`: the 58 px minimum grows with the text.
pub fn raster_gutter_at(name_w: f32, card_w: f32, k: f32) -> f32 {
    let min = 58.0 * k;
    (name_w + 16.0).clamp(min, (card_w * 0.3).max(min))
}

/// The raster's plot area: like `plot_area`, with the left gutter sized for the group names.
fn raster_area(card: Rect, name_w: f32, pt: PlotText) -> Rect {
    let mut a = plot_area(card, pt);
    a.min.x = card.min.x + raster_gutter_at(name_w, card.width(), pt.k);
    a
}
```

C12. Axis and chip helpers. Each line below: OLD -> NEW.
- `fn draw_x_axis(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench) {` ->
  `fn draw_x_axis(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, pt: PlotText) {`
- `    draw_x_axis_labeled(painter, area, xf, b, "t (ms)");` -> `    draw_x_axis_labeled(painter, area, xf, b, "t (ms)", pt);`
- `fn draw_x_axis_labeled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str) {` ->
  `fn draw_x_axis_labeled(painter: &egui::Painter, area: Rect, xf: &PlotXf, b: &Bench, label: &str, pt: PlotText) {`
- (277) `    let lg = painter.layout_no_wrap(label.to_string(), egui::FontId::proportional(11.0), b.axis_text);` ->
  `    let lg = painter.layout_no_wrap(label.to_string(), pt.prop(11.0), b.axis_text);`
- (285) `        let g = painter.layout_no_wrap(format_tick(t, step), egui::FontId::monospace(10.5), b.axis_text);` ->
  `        let g = painter.layout_no_wrap(format_tick(t, step), pt.mono(10.5), b.axis_text);`
- (292) `    let label_top = area.bottom() + 23.0 - lg.size().y;` -> `    let label_top = area.bottom() + pt.px(23.0) - lg.size().y;`
- (296) `fn readout_chip(painter: &egui::Painter, card: Rect, pointer: Pos2, text: &str, b: &Bench) {` ->
  `fn readout_chip(painter: &egui::Painter, card: Rect, pointer: Pos2, text: &str, b: &Bench, pt: PlotText) {`
- (297) `    let g = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(12.0), b.card_title);` ->
  `    let g = painter.layout_no_wrap(text.to_string(), pt.prop(12.0), b.card_title);`

C13. `empty_note` head. OLD:
```rust
fn empty_note(p: &egui::Painter, card: Rect, area: Rect, texts: EmptyTexts, col: Color32, bg: Color32) -> egui::Vec2 {
    let size = if card.width() < 240.0 { 11.5 } else { 13.0 };
    let font = egui::FontId::proportional(size);
    let in_plot = area.width() - 16.0 >= EMPTY_SHORT_W;
    let line = if in_plot { area.width() - 16.0 } else { card.width() - 12.0 }.clamp(30.0, 360.0);
    let word_w = |w: &str| p.layout_no_wrap(w.to_string(), font.clone(), col).size().x;
    let text = empty_text(texts, line, &word_w);
```
NEW:
```rust
fn empty_note(p: &egui::Painter, card: Rect, area: Rect, texts: EmptyTexts, col: Color32, bg: Color32, pt: PlotText) -> egui::Vec2 {
    let size = pt.px(if card.width() < 240.0 { 11.5 } else { 13.0 });
    let font = egui::FontId::proportional(size);
    let in_plot = area.width() - 16.0 >= pt.px(EMPTY_SHORT_W);
    let line = if in_plot { area.width() - 16.0 } else { card.width() - 12.0 }.clamp(30.0, pt.px(360.0));
    let word_w = |w: &str| p.layout_no_wrap(w.to_string(), font.clone(), col).size().x;
    // the choice of text works in Normal-size units, so every plot text size picks it by words per line
    let text = empty_text(texts, line / pt.k, &|w: &str| word_w(w) / pt.k);
```

C14. `plots_ui`. OLD -> NEW:
- (414) `    let t = theme::tokens(ui.ctx());\n    let mut focus_req = None;` (first occurrence is in `plots_ui`; the pair is unique) ->
  `    let t = theme::tokens(ui.ctx());\n    let pt = PlotText::of(ui.ctx());\n    let mut focus_req = None;`
- (439) `                let text_w = |ui: &Ui, s: &str| ui.painter().layout_no_wrap(s.to_string(), egui::FontId::proportional(12.0), t.text_muted).size().x;` ->
  `                let text_w = |ui: &Ui, s: &str| ui.painter().layout_no_wrap(s.to_string(), pt.prop(12.0), t.text_muted).size().x;`
- (448) `                            ui.label(theme::muted(label, &t).size(12.0)).on_hover_text(names.join(", "));` ->
  `                            ui.label(theme::muted(label, &t).size(pt.px(12.0))).on_hover_text(names.join(", "));`
- (453) `                    ui.label(theme::muted(&p.name, &t).size(12.0));` -> `                    ui.label(theme::muted(&p.name, &t).size(pt.px(12.0)));`
- (469-471) OLD:
  ```
    let name_w = cx.model.pops.values().map(|p| ui.painter().layout_no_wrap(p.name.clone(), egui::FontId::new(11.5, theme::bold()), b.axis_text).size().x).fold(0.0, f32::max);
    let r_area = raster_area(raster_card, name_w);
    let v_area = plot_area(volt_card);
  ```
  NEW:
  ```
    let name_w = cx.model.pops.values().map(|p| ui.painter().layout_no_wrap(p.name.clone(), pt.bold(11.5), b.axis_text).size().x).fold(0.0, f32::max);
    let r_area = raster_area(raster_card, name_w, pt);
    let v_area = plot_area(volt_card, pt);
  ```
- (519) `    card_frame(&painter, raster_card, &b, "Raster: one dot per spike");` -> `    card_frame(&painter, raster_card, &b, "Raster: one dot per spike", pt);`
- (521) `    draw_x_axis(&rp, r_area, &rxf, &b);` -> `    draw_x_axis(&rp, r_area, &rxf, &b, pt);`
- (530) `        if y1 - y0 >= 14.0 {` -> `        if y1 - y0 >= pt.px(14.0) {`
- (534) `                let mut job = egui::text::LayoutJob::single_section(p.name.clone(), egui::TextFormat::simple(egui::FontId::new(11.5, theme::bold()), pop_col(cx, *pop)));` ->
  `                let mut job = egui::text::LayoutJob::single_section(p.name.clone(), egui::TextFormat::simple(pt.bold(11.5), pop_col(cx, *pop)));`
- (594-599) OLD:
  ```
            let g = rp.layout_no_wrap(RASTER_PRESS_RUN.0.to_string(), egui::FontId::proportional(13.0), b.card_sub);
            let total = g.size().x + 22.0;
            if total <= r_area.width() - 8.0 {
                let c = r_area.center();
                icons::paint(&rp, pos2(c.x - total / 2.0 + 7.0, c.y), 14.0, Icon::Play, b.card_sub);
                rp.galley(pos2(c.x - total / 2.0 + 22.0, c.y - g.size().y / 2.0), g, b.card_sub);
  ```
  NEW:
  ```
            let g = rp.layout_no_wrap(RASTER_PRESS_RUN.0.to_string(), pt.prop(13.0), b.card_sub);
            let total = g.size().x + pt.px(22.0);
            if total <= r_area.width() - 8.0 {
                let c = r_area.center();
                icons::paint(&rp, pos2(c.x - total / 2.0 + pt.px(7.0), c.y), pt.px(14.0), Icon::Play, b.card_sub);
                rp.galley(pos2(c.x - total / 2.0 + pt.px(22.0), c.y - g.size().y / 2.0), g, b.card_sub);
  ```
- (601) `                empty_note(&rp, raster_card, r_area, RASTER_PRESS_RUN, b.card_sub, b.plot_bg);` ->
  `                empty_note(&rp, raster_card, r_area, RASTER_PRESS_RUN, b.card_sub, b.plot_bg, pt);`
- (605) `            empty_note(&rp, raster_card, r_area, texts, b.card_sub, b.plot_bg);` ->
  `            empty_note(&rp, raster_card, r_area, texts, b.card_sub, b.plot_bg, pt);`
- (621) `        readout_chip(&painter.with_clip_rect(raster_card), raster_card, p, &text, &b);` ->
  `        readout_chip(&painter.with_clip_rect(raster_card), raster_card, p, &text, &b, pt);`
- (630) `    card_frame(&painter, volt_card, &b, "Voltage");` -> `    card_frame(&painter, volt_card, &b, "Voltage", pt);`
- (632) `    draw_x_axis(&vp, v_area, &vxf, &b);` -> `    draw_x_axis(&vp, v_area, &vxf, &b, pt);`
- (638) `        vp.text(pos2(v_area.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), egui::FontId::monospace(10.5), b.axis_text);` ->
  `        vp.text(pos2(v_area.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), pt.mono(10.5), b.axis_text);`
- (640) `    vp.text(pos2(volt_card.min.x + 12.0, v_area.top() + 4.0), egui::Align2::LEFT_TOP, "mV", egui::FontId::proportional(11.0), b.axis_text);` ->
  `    vp.text(pos2(volt_card.min.x + 12.0, v_area.top() + 4.0), egui::Align2::LEFT_TOP, "mV", pt.prop(11.0), b.axis_text);`
- (651) `                    vp.text(pos2(v_area.right() - 2.0, y - 2.0), egui::Align2::RIGHT_BOTTOM, "threshold", egui::FontId::proportional(10.0), b.highlight);` ->
  `                    vp.text(pos2(v_area.right() - 2.0, y - 2.0), egui::Align2::RIGHT_BOTTOM, "threshold", pt.prop(10.0), b.highlight);`
- (668) `        let g = empty_note(&vp, volt_card, v_area, texts, b.card_sub, b.plot_bg);` ->
  `        let g = empty_note(&vp, volt_card, v_area, texts, b.card_sub, b.plot_bg, pt);`
- (676 and 1030, identical lines) `        let font = egui::FontId::proportional(11.0);` -> `        let font = pt.prop(11.0);`
  (**replace_all**: both sites are in functions that define `pt`).
- (677) `        let mfont = egui::FontId::monospace(11.0);` -> `        let mfont = pt.mono(11.0);`
- (683) `            vp.galley(pos2(x, volt_card.min.y + 13.0 - g.size().y / 2.0), g, b.card_sub);` ->
  `            vp.galley(pos2(x, volt_card.min.y + pt.px(13.0) - g.size().y / 2.0), g, b.card_sub);`
- (692) `            let r = Rect::from_min_size(pos2(x - w, volt_card.min.y + 3.0), vec2(w, 20.0));` ->
  `            let r = Rect::from_min_size(pos2(x - w, volt_card.min.y + pt.px(3.0)), vec2(w, pt.px(20.0)));`
- (693) `            if r.min.x < volt_card.min.x + 70.0 {` -> `            if r.min.x < volt_card.min.x + pt.px(70.0) {`
- (734) `        readout_chip(&vp, volt_card, p, &text, &b);` -> `        readout_chip(&vp, volt_card, p, &text, &b, pt);`

C15. OLD:
```rust
/// Plot area inside the card (same gutters as the Scope cards) and the data transform.
pub fn figure_layout(card: Rect, fig: &Figure) -> FigureLayout {
    let mut area = plot_area(card);
    if !fig.y_label.is_empty() {
        // room for the y-axis label between the title row and the plot, so they never overlap (P3-23)
        area.min.y = card.min.y + FIGURE_TOP_WITH_YLABEL;
    }
```
NEW:
```rust
/// Plot area inside the card (same gutters as the Scope cards, grown with the plot text) and the data transform.
pub fn figure_layout(card: Rect, fig: &Figure, pt: PlotText) -> FigureLayout {
    let mut area = plot_area(card, pt);
    if !fig.y_label.is_empty() {
        // room for the y-axis label between the title row and the plot, so they never overlap (P3-23)
        area.min.y = card.min.y + pt.px(FIGURE_TOP_WITH_YLABEL);
    }
```

C16. `paint_figure`. OLD -> NEW:
- (837-839) OLD:
  ```
    let painter = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
    card_frame(&painter, card, b, &fig.title);
    let lay = figure_layout(card, fig);
  ```
  NEW:
  ```
    let painter = ui.painter().with_clip_rect(card.intersect(ui.clip_rect()));
    let pt = PlotText::of(ui.ctx());
    card_frame(&painter, card, b, &fig.title, pt);
    let lay = figure_layout(card, fig, pt);
  ```
- (847) `        draw_x_axis_labeled(&painter, area, &xf, b, &fig.x_label);` -> `        draw_x_axis_labeled(&painter, area, &xf, b, &fig.x_label, pt);`
- (853) `            painter.text(pos2(area.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), egui::FontId::monospace(10.5), b.axis_text);` ->
  `            painter.text(pos2(area.left() - 6.0, y), egui::Align2::RIGHT_CENTER, format_tick(*v, ystep), pt.mono(10.5), b.axis_text);`
- (855) `        painter.text(pos2(card.min.x + 12.0, area.top() - 2.0), egui::Align2::LEFT_BOTTOM, &fig.y_label, egui::FontId::proportional(11.0), b.axis_text);` ->
  `        painter.text(pos2(card.min.x + 12.0, area.top() - 2.0), egui::Align2::LEFT_BOTTOM, &fig.y_label, pt.prop(11.0), b.axis_text);`
- (878) `        let bar = Rect::from_min_size(pos2(card.right() - 190.0, card.top() + 8.0), vec2(90.0, 10.0));` ->
  `        let bar = Rect::from_min_size(pos2(card.right() - pt.px(190.0), card.top() + pt.px(13.0) - 5.0), vec2(90.0, 10.0));`
- (887) `        painter.text(pos2(bar.left() - 4.0, bar.center().y), egui::Align2::RIGHT_CENTER, format!("{:.1}", h.lo), egui::FontId::monospace(10.0), b.axis_text);` ->
  `        painter.text(pos2(bar.left() - 4.0, bar.center().y), egui::Align2::RIGHT_CENTER, format!("{:.1}", h.lo), pt.mono(10.0), b.axis_text);`
- (888) `        painter.text(pos2(bar.right() + 4.0, bar.center().y), egui::Align2::LEFT_CENTER, format!("{:.1} {}", h.hi, h.label), egui::FontId::monospace(10.0), b.axis_text);` ->
  `        painter.text(pos2(bar.right() + 4.0, bar.center().y), egui::Align2::LEFT_CENTER, format!("{:.1} {}", h.hi, h.label), pt.mono(10.0), b.axis_text);`
- (958) `            clip.text(at, al, &rl.label, egui::FontId::proportional(10.5), b.highlight);` -> `            clip.text(at, al, &rl.label, pt.prop(10.5), b.highlight);`
- (1007-1009) OLD:
  ```
        let font = egui::FontId::monospace(11.0);
        let fit = ((area.height() * 0.45 / 14.0) as usize).clamp(1, 8);
        let gs: Vec<_> = fig.readout.iter().take(fit).map(|l| painter.layout_no_wrap(l.clone(), font.clone(), b.card_title)).collect();
  ```
  NEW:
  ```
        let font = pt.mono(11.0);
        let fit = ((area.height() * 0.45 / pt.px(14.0)) as usize).clamp(1, 8);
        // lines wrap at the plot width, so a long line is never cut by the plot's clip at a large plot text size
        let gs: Vec<_> = fig.readout.iter().take(fit).map(|l| painter.layout(l.clone(), font.clone(), b.card_title, (area.width() - 24.0).max(40.0))).collect();
  ```
- (1023) `        let g = painter.layout(n.clone(), egui::FontId::proportional(11.0), b.highlight, area.width() - 16.0);` ->
  `        let g = painter.layout(n.clone(), pt.prop(11.0), b.highlight, area.width() - 16.0);`
- (1030) handled by the replace_all in C14.
- (1031) `        let x = card.right() - if fig.heatmap.is_some() { 200.0 } else { 10.0 };` ->
  `        let x = card.right() - if fig.heatmap.is_some() { pt.px(200.0) } else { 10.0 };`
- (1044) `        let title_w = painter.layout_no_wrap(fig.title.clone(), egui::FontId::new(12.0, theme::bold()), b.card_title).size().x;` ->
  `        let title_w = painter.layout_no_wrap(fig.title.clone(), pt.bold(12.0), b.card_title).size().x;`
- (1055) `            let r = Rect::from_min_size(pos2(lx, card.top() + 3.0), vec2(widths[k], 20.0));` ->
  `            let r = Rect::from_min_size(pos2(lx, card.top() + pt.px(3.0)), vec2(widths[k], pt.px(20.0)));`
- (1063) `            painter.text(pos2(lx, card.top() + 13.0), egui::Align2::LEFT_CENTER, format!("+{hidden} more"), font, b.card_sub);` ->
  `            painter.text(pos2(lx, card.top() + pt.px(13.0)), egui::Align2::LEFT_CENTER, format!("+{hidden} more"), font, b.card_sub);`
- (1067) `        let g = painter.layout(msg.clone(), egui::FontId::proportional(13.0), b.card_sub, (area.width() - 40.0).max(60.0));` ->
  `        let g = painter.layout(msg.clone(), pt.prop(13.0), b.card_sub, (area.width() - 40.0).max(60.0));`
- (1077) the line starting `            readout_chip(&painter, card, p, &format!(` ends with `), b);` -> make it end with `), b, pt);`
  (only that ending changes).

C17. OLD: `        let lay = figure_layout(Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(900.0, 300.0)), &fig);` NEW:
`        let lay = figure_layout(Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(900.0, 300.0)), &fig, PlotText::NORMAL);`

After C10-C17 a `grep -n "FontId::" src/plots.rs` must list only the four lines inside `impl PlotText` and the one
`egui::FontId::proportional(size)` in `empty_note` (whose `size` is already scaled). Add PL1 to `mod tests` and PL2 to
`mod scope_layout_tests` (section 2).

### 3.6 Lesson-page plots (C18, C19)

tutorial/widgets/plot.rs:
- OLD:
  ```
    /// Plot rect inside `rect` (room for ticks and labels).
    pub fn plot_rect(rect: Rect) -> Rect {
        Rect::from_min_max(rect.min + vec2(46.0, 8.0), rect.max - vec2(10.0, 30.0))
    }

    pub fn paint(&self, p: &Painter, rect: Rect, b: &theme::Bench) {
        p.rect_filled(rect, theme::R_MD, b.plot_bg);
        let pr = Self::plot_rect(rect);
  ```
  NEW:
  ```
    /// Plot rect inside `rect` (room for ticks and labels); `k`: Settings > Plot text size (`theme::plot_text`).
    pub fn plot_rect(rect: Rect, k: f32) -> Rect {
        Rect::from_min_max(rect.min + vec2(46.0 * k, 8.0 * k), rect.max - vec2(10.0, 30.0 * k))
    }

    pub fn paint(&self, p: &Painter, rect: Rect, b: &theme::Bench) {
        p.rect_filled(rect, theme::R_MD, b.plot_bg);
        let k = theme::plot_text(p.ctx());
        let pr = Self::plot_rect(rect, k);
  ```
- `        let font = egui::FontId::proportional(11.0);` -> `        let font = egui::FontId::proportional(11.0 * k);`
- `            p.rect_filled(Rect::from_min_size(pos2(lx, pr.top() + 4.0), vec2(w, 14.0)), 3.0, b.chip_bg);` ->
  `            p.rect_filled(Rect::from_min_size(pos2(lx, pr.top() + 4.0), vec2(w, 14.0 * k)), 3.0, b.chip_bg);`
- `            p.line_segment([pos2(lx + 3.0, pr.top() + 11.0), pos2(lx + 10.0, pr.top() + 11.0)], Stroke::new(2.0, col));` ->
  `            p.line_segment([pos2(lx + 3.0, pr.top() + 4.0 + 7.0 * k), pos2(lx + 10.0, pr.top() + 4.0 + 7.0 * k)], Stroke::new(2.0, col));`
- OLD:
  ```
    /// Plot coordinates of a screen point inside `rect` (for click-to-pick).
    pub fn from_screen(&self, rect: Rect, q: egui::Pos2) -> (f64, f64) {
        let pr = Self::plot_rect(rect);
  ```
  NEW:
  ```
    /// Plot coordinates of a screen point inside `rect` (for click-to-pick; `k` as in `plot_rect`).
    pub fn from_screen(&self, rect: Rect, q: egui::Pos2, k: f32) -> (f64, f64) {
        let pr = Self::plot_rect(rect, k);
  ```
  (`from_screen` has no callers today; checked with grep.)
- Append MP1 as `#[cfg(test)] mod plot_text_tests { use super::*; #[test] fn gutters_grow_with_plot_text() {...} }`.

tutorial/widgets/field2d.rs (both functions take `p: &Painter`; `theme` is imported):
- **replace_all** `    let pr = rect.shrink2(vec2(24.0, 18.0));` (lines 253 and 312) with
  ```
    let k = theme::plot_text(p.ctx());
    let pr = rect.shrink2(vec2(24.0 * k, 18.0 * k));
  ```
- **replace_all** `    let font = egui::FontId::proportional(11.0);` (lines 304 and 324) with
  `    let font = egui::FontId::proportional(11.0 * k);`

### 3.7 app.rs (C20)
OLD:
```rust
            if out.reset_progress {
                self.reset_all_progress();
            }
```
NEW:
```rust
            if out.reset_progress {
                self.reset_all_progress();
            }
            if let Some(t) = out.restart_toast {
                self.toast(t);
            }
```

### 3.8 filemenu.rs (C21, C22)
C21. OLD:
```rust
            None => (self.doc.title.clone(), self.dirty()),
        }
    }
```
NEW:
```rust
            None => (self.doc.title.clone(), self.dirty()),
        }
    }

    /// "Step 3 of 7" of the running lesson (the lesson HUD's numbering); None outside a lesson.
    pub fn title_step(&self) -> Option<String> {
        let r = self.lesson.as_ref()?;
        Some(format!("Step {} of {}", r.current + 1, r.steps.len()))
    }

    /// "Unit 1: The Brain as Computer" for a course lesson, from the course manifest; None for extra labs, bosses and
    /// outside a lesson.
    pub fn title_unit(&self) -> Option<String> {
        let r = self.lesson.as_ref()?;
        crate::lesson::text::course_number(&r.lesson.id)?;
        let (u, _) = self.tutorial.data.manifest.lesson(&r.lesson.id)?;
        Some(format!("Unit {}: {}", u.unit, u.title))
    }

    /// Tooltip of the custom title bar's title block: the window title, then the unit and the step with its title
    /// during a lesson, else the file of a saved network (backlog-1 T).
    pub fn title_tooltip(&self) -> String {
        let mut lines = vec![self.window_title()];
        match &self.lesson {
            Some(r) => {
                lines.extend(self.title_unit());
                if let Some(step) = self.title_step() {
                    match r.lesson.steps.get(r.current).map(|s| s.title.as_str()).filter(|t| !t.is_empty()) {
                        Some(title) => lines.push(format!("{step}: {title}")),
                        None => lines.push(step),
                    }
                }
            }
            None => lines.extend(self.doc.path.as_ref().map(|p| p.display().to_string())),
        }
        lines.join("\n")
    }
```
(The OLD text is unique: it is the end of `title_parts`.)

C22. OLD:
```rust
        let project = self.titlebar_project();
        let tooltip = match &self.doc.path {
            Some(p) if self.lesson.is_none() => format!("{}\n{}", self.window_title(), p.display()),
            _ => self.window_title(),
        };
```
NEW:
```rust
        let project = self.titlebar_project();
        let tooltip = self.title_tooltip();
        let step = self.title_step();
```
and OLD `                        titlebar::title_block(ui, &project, &tooltip, active);` NEW
`                        titlebar::title_block(ui, &project, step.as_deref(), &tooltip, active);`

If `s.title` is not a `String` (it is: `view.rs:449` formats it with `{}`), adapt only the `.as_str()` call.

### 3.9 titlebar.rs (C23)
After the `plan` function (OLD anchor: the line `        TitlePlan::NONE\n    }\n}` that ends `plan`, unique) add:
```rust

/// Between the lesson title and its step in the bar: "Lesson 1.3 · title · Step 3 of 7".
pub const STEP_SEP: &str = " \u{b7} ";

/// `plan` for the project text with the lesson step appended (`with_step_w`) when all of it fits unshortened, else
/// for the project alone: the step is the first thing a narrowing bar drops (the tooltip and the HUD still say it).
/// Returns the plan and whether the step is shown.
pub fn plan_with_step(avail: f32, name_w: f32, project_w: f32, with_step_w: Option<f32>) -> (TitlePlan, bool) {
    if let Some(w) = with_step_w {
        let p = plan(avail, name_w, w);
        if p.project_w.is_some() && !p.truncated {
            return (p, true);
        }
    }
    (plan(avail, name_w, project_w), false)
}
```
Replace `title_block` (doc comment + function, lines 109-152) with:
```rust
/// Divider, logo, "BioNet" and the project text (plus " · Step 3 of 7" during a lesson when it fits), sized by
/// `plan_with_step` from the room left in `ui`. Hover-only, so the block stays part of the drag region.
/// `tooltip`: the full title (and unit, step or path).
pub fn title_block(ui: &mut Ui, project: &str, step: Option<&str>, tooltip: &str, active: bool) {
    let t = theme::tokens(ui.ctx());
    let (name_col, proj_col) = if active { (t.text, t.text_muted) } else { (t.text_faint, t.text_faint) };
    let name_font = FontId::new(TITLE_SIZE, theme::bold());
    let proj_font = FontId::proportional(TITLE_SIZE);
    let name_g = ui.painter().layout_no_wrap(NAME.to_string(), name_font, name_col);
    let with_step = step.map(|s| format!("{project}{STEP_SEP}{s}"));
    let with_g = with_step.as_ref().map(|s| ui.painter().layout_no_wrap(s.clone(), proj_font.clone(), proj_col));
    let proj_g = ui.painter().layout_no_wrap(project.to_string(), proj_font.clone(), proj_col);
    let (pl, step_shown) = plan_with_step(ui.available_width(), name_g.size().x, proj_g.size().x, with_g.as_ref().map(|g| g.size().x));
    if pl == TitlePlan::NONE {
        return;
    }
    let (text, proj_full) = match (step_shown, with_step.as_deref(), with_g) {
        (true, Some(s), Some(g)) => (s, g),
        _ => (project, proj_g),
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(pl.width(name_g.size().x), theme::TOPBAR_MENU_H - 8.0), Sense::hover());
    let p = ui.painter();
    let cy = rect.center().y;
    let mut x = rect.min.x;
    if pl.divider {
        let lx = x + theme::SP_M + 0.5;
        p.line_segment([pos2(lx, cy - 8.0), pos2(lx, cy + 8.0)], Stroke::new(theme::HAIRLINE, t.line_strong));
        x += DIVIDER_W;
    }
    if pl.logo {
        paint_logo(p, pos2(x + LOGO_W / 2.0, cy), &t);
        x += LOGO_W;
    }
    if pl.name {
        x += GAP;
        p.galley(pos2(x, cy - name_g.size().y / 2.0), name_g.clone(), name_col);
        x += name_g.size().x;
    }
    if let Some(w) = pl.project_w {
        x += GAP;
        let g = if pl.truncated {
            let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat::simple(proj_font, proj_col));
            job.wrap = egui::text::TextWrapping { max_width: w, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
            p.layout_job(job)
        } else {
            proj_full
        };
        p.galley(pos2(x, cy - g.size().y / 2.0), g, proj_col);
    }
    resp.on_hover_text(tooltip);
}
```
(When `pl.truncated` is true the step is never shown, so `text` is the project then; the code stays general.)
Add T1 to `mod tests`, T2 and T3 to `mod headless_tests`.

### 3.10 shot.rs (C24, C25; shared file: only these two edits)
C24. OLD:
```rust
pub fn build_scene_themed(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    if name.starts_with("game_") {
```
NEW:
```rust
pub fn build_scene_themed(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    // "plots+large", "ws_lab+xl", ...: the scene at Plot text size Large / Extra large (backlog-1 P)
    if let Some((base, size)) = crate::settings::plot_text_scene(name) {
        let mut h = build_scene_themed(base, theme)?;
        h.app.settings.plot_text = size;
        h.app.apply_settings_pending = true;
        h.settle(10, 60);
        return Ok(h);
    }
    if name.starts_with("game_") {
```
C25. OLD:
```rust
pub fn expected_texts(name: &str) -> &'static [&'static str] {
    match name {
        n if n.starts_with("game_") => crate::game::shots::expected(n),
```
NEW:
```rust
pub fn expected_texts(name: &str) -> &'static [&'static str] {
    if let Some((base, _)) = crate::settings::plot_text_scene(name) {
        return expected_texts(base);
    }
    match name {
        n if n.starts_with("game_") => crate::game::shots::expected(n),
```

### 3.11 instruments/shots.rs (C26)
- OLD:
  ```
pub fn expected_texts(name: &str) -> &'static [&'static str] {
    match name {
        "instr_phase_fhn" =>
  ```
  (match up to `"instr_phase_fhn" =>`; keep the rest of that line) NEW: insert, after the `{` of the fn, the lines
  ```
    if let Some((base, _)) = crate::settings::plot_text_scene(name) {
        return expected_texts(base);
    }
  ```
- OLD:
  ```
pub fn render_scene(name: &str, theme: ThemeChoice) -> Result<(Vec<String>, Image), String> {
    if name == "instr_app" {
        return render_app_scene(theme);
    }
    let s = scene_spec(name)?;
    let mut panel = InstrumentPanel::new(s.spec.clone());
    let colors = BTreeMap::new();
    let mut stage = Stage::new(theme, 1200.0, 700.0);
  ```
  NEW:
  ```
pub fn render_scene(name: &str, theme: ThemeChoice) -> Result<(Vec<String>, Image), String> {
    // "instr_fi+large", "instr_app+xl": the scene at Plot text size Large / Extra large
    let (name, size) = crate::settings::plot_text_scene(name).unwrap_or((name, crate::settings::PlotTextSize::Normal));
    if name == "instr_app" {
        return render_app_scene(theme, size);
    }
    let s = scene_spec(name)?;
    let mut panel = InstrumentPanel::new(s.spec.clone());
    let colors = BTreeMap::new();
    let mut stage = Stage::new(theme, 1200.0, 700.0);
    crate::theme::set_plot_text(&stage.ctx, size.scale());
  ```
- OLD:
  ```
fn render_app_scene(theme: ThemeChoice) -> Result<(Vec<String>, Image), String> {
    let mut h = crate::headless::Headless::new().themed(theme);
  ```
  NEW:
  ```
fn render_app_scene(theme: ThemeChoice, size: crate::settings::PlotTextSize) -> Result<(Vec<String>, Image), String> {
    let mut h = crate::headless::Headless::new().themed(theme);
    h.app.settings.plot_text = size;
  ```
- Add PL3 and PL4 to `mod tests`.

---

## 4. Ordered steps (each ends with a dn1 verification)

Common commands. CHECK:
```bash
cd /mnt/c/code/BioNet && dn1-build check
```
TEST (replace `<filters>`):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet; CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app <filters> --no-fail-fast
EOF
```
`dn1-build check` syncs the source; always run CHECK before TEST. Fix all compiler errors of one CHECK run together.

**Step 1 - settings data model and theme mechanism (C1-C5, C9).** Add S1-S4, the updated
`old_settings_file_loads_new_fields_default`, and TH1. CHECK. TEST filters: `settings::tests theme::plot_text_tests`.
Expect all pass.

**Step 2 - plots and lesson-page plots (C10-C19).** Add PL1 and MP1 (PL2 waits for step 3). Run
`grep -n "FontId::" src/plots.rs` locally (expected result in 3.5). CHECK. TEST filters:
`plots:: tutorial::widgets instruments::`. Expect all pass (existing `overlay_aligns`, `raster_gutter_fits_group_names`,
`time_label_fits_inside_the_scope_cards`, `raster_group_names_are_not_cut`, `instrument_scenes`,
`hopf_labels_clear_of_the_readout`, field2d tests unchanged and green).

**Step 3 - scene suffix and layout guards (C24-C26, PL2, PL3, PL4).** CHECK. TEST filters:
`plots::scope_layout_tests instruments::shots`. Apply the baseline rule of section 2 if a Normal pass fails; any
failure at Large/Extra large only is a real layout bug: fix it in plots.rs by scaling the offending offset with
`pt.px(..)` (never by changing a Normal value) and rerun.

**Step 4 - Settings window and restart hints (C6-C8, C20).** Add S5-S11 and the `confirming()` helper line. CHECK.
TEST filters: `settings::`. Then TEST filters `shot::` (the `settings` scene's expected texts) - if the repo has no test
named with `shot::` that renders scenes, skip this second run.

**Step 5 - title bar (C21-C23, T1-T3).** CHECK. TEST filters: `titlebar::`.

**Step 6 - full suite and clippy (batch complete).** CHECK first, then both at once:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast > /tmp/bl1-test.log 2>&1; echo "test exit $?" >> /tmp/bl1-test.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > /tmp/bl1-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/bl1-clippy.log) &
wait
tail -n 25 /tmp/bl1-test.log; grep -E "warning|error" /tmp/bl1-clippy.log | grep -E "settings.rs|theme.rs|plots.rs|titlebar.rs|filemenu.rs|instruments/shots.rs|tutorial/widgets/(plot|field2d).rs|app.rs|shot.rs" ; tail -n 3 /tmp/bl1-clippy.log
EOF
```
Expect `test exit 0` and no clippy warning in the touched files. A failure in a test this plan did not touch: check
whether it reads one of the changed strings or `figure_layout`; fix within this plan's files; otherwise report.

**Step 7 - screenshots (section 6), look at every image, record findings in the Executor notes.**

---

## 5. Definition of done
1. `cargo nextest run -p bionet-app` on dn1: all tests pass, including S1-S11, TH1, PL1-PL4, MP1, T1-T3.
2. `cargo clippy -p bionet-app --all-targets --no-deps`: no warnings in the touched files.
3. `grep -n "FontId::" src/plots.rs` shows only the `impl PlotText` lines and the `empty_note` line.
4. A settings file without `plot_text` loads as Normal; `{"plot_text":"huge"}` keeps the other settings (S1).
5. `Settings` serializes `plot_text` as its last key (S2).
6. Changing Plot text size in the Settings window changes plot text sizes in the same session (S5).
7. The two restart-only settings show "Takes effect the next time you start BioNet."; a change shows the "Saved. Close
   and reopen BioNet ..." note and one toast per run (S7-S10).
8. The Settings window never runs past the bottom of a 1600 x 1000 window (S11).
9. The custom bar's tooltip names unit and step in a course lesson; the step suffix is dropped first when narrow (T2).
10. Screenshots of section 6 rendered and looked at; findings in the Executor notes.
11. No file under `docs/` changed except the Executor notes of this plan; no id, step id, pinned number or grading
    value changed (`git diff --stat` if the tree is a git repo, else compare the touched-file list with section 0.1).

---

## 6. Screenshots to render and LOOK at

Render on dn1 (scene names with `+large` / `+xl` use the suffix of decision 13):
```bash
cd /mnt/c/code/BioNet && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo build -p bionet-app --quiet
B=~/code/targets/BioNet-test/debug/bionet-app
O=~/code/BioNet/dist/backlog-1
mkdir -p $O
for s in settings plots plots+large plots+xl ws_lab+xl ws_lab_1180+xl lesson hud titlebar_1180 \
         instr_fi+large instr_fi+xl instr_isi+xl instr_phase_fhn+xl instr_gating+xl instr_space_time+xl instr_bifurcation+xl instr_app+xl; do
  $B --headless --shot "$s" --theme dark --out-dir $O || echo "FAILED $s"
done
EOF
mkdir -p /mnt/c/code/BioNet/dist/backlog-1 && rsync -a dn1:code/BioNet/dist/backlog-1/ /mnt/c/code/BioNet/dist/backlog-1/
```
Every scene must print `ok`. Open each PNG from `/mnt/c/code/BioNet/dist/backlog-1/` with the Read tool and check:

| scene | check |
|---|---|
| settings | the new row "Plot text size  [Normal | Large | Extra large]" under Text size with the one-line note; window frame note ends "Takes effect the next time you start BioNet."; the whole window ends above the bottom edge; no scroll bar visible at this size; Advanced header visible |
| plots | identical layout to today's (Normal): compare with a fresh render of the same scene from before step 2 if available, else check nothing moved visibly against `/mnt/c/code/BioNet/.scratch/screenshots/ux-integration/` images of the Scope |
| plots+large, plots+xl | bigger "t (ms)", tick numbers, "mV", "threshold", card titles, raster group names and the header legend; nothing cut at the card edges; tick numbers do not touch each other or "t (ms)"; the voltage legend chip (name, #index, value) sits inside its chip and inside the title row; group names whole |
| ws_lab+xl, ws_lab_1180+xl | the Scope at Extra large inside the whole Sandbox layout; at 1180 the raster gutter may shorten "Excitatory (E)" to "Excitatory…" (30 % cap, allowed as at Normal); the rest of the UI unchanged |
| instr_*+large / +xl | title, legend chips and "+N more" in the title row, not over the title; y label between title row and plot; readout box lines wrap inside the plot, not cut; reference-line labels (bifurcation "Hopf ≈ …") not under the readout box; colour bar labels (space-time) beside the bar, not over the title |
| instr_app+xl | the bottom panel's phase plane at Extra large in the whole app; tab strip and toolbar unchanged (they follow Text size, not Plot text size) |
| lesson | title bar reads "BioNet  Extra lab · Meet BioNet: look, play, listen · Step 2 of 7" (or as much of it as the decision-2 order allows) |
| hud | title bar shows the extra lab title with its step, or without the step if it does not fit; nothing overlaps the workspace switcher |
| titlebar_1180 | unchanged from today (no lesson: no step) |

Write one line per scene into the Executor notes ("ok" or what is wrong and what was done).

---

## 7. Risks
- **Normal must stay pixel-identical** (except readout wrap): every scaled number is `x * 1.0` at Normal. A typo in
  an OLD/NEW pair (e.g. `pt.px(23.0)` written as `pt.px(24.0)`) would shift Normal layouts; PL1 and the existing
  scope tests catch the gutters, the screenshots catch the rest.
- **Readout wrap at Normal** in narrow cards (lesson-embedded instruments): lines that used to be cut now wrap and the
  box gets taller; `fit` still caps the count of lines (not rows). Accepted (decision 9).
- **Pre-existing overlaps** found by the new layout guards at Normal: handled by the baseline rule; never "fix" Normal.
- **Heatmap with legend chips**: no scene has both; the colour bar and the legend reserve scale together.
- **Settings window height**: measured today 95..850 px at 1600 x 1000; the plan adds about 56 px. `SETTINGS_CHROME_H`
  (98) is an estimate; if S11 fails by a few px, raise it to 110 and rerun (only that constant).
- **Title-block tooltip** under a hover-only widget above the drag region: T2 has a fallback (section 2).
- **Status bar shows the new compute device at once** (`research/status.rs:129` reads `settings.backend`) although the
  engine keeps the old one until restart. Out of scope (file not owned); note it in the Executor notes as a follow-up.
- **Text size 160 % + Extra large** multiplies to 2.4x: not covered by a layout test (the headless screen in points
  shrinks with the zoom); the Settings window scrolls, plots keep their gutters proportional. Mention in the notes if
  the executor sees a problem in a manual `plots+xl` check (none planned).
- **backlog-3-lessonfeatures** runs after this plan and may edit `tutorial/widgets/plot.rs` / `field2d.rs`: the edits
  here are 9 small lines; its executor rebases on them.

---

## Executor notes
Executor: Sonnet, 2026-11-15. All seven steps done in order; every step ended with `dn1-build check` and its filters (green).

**Results.** Full workspace suite on dn1 (Julia variables set, the two grading tests excluded): 1521 run, 1521 passed, 4 skipped by the filter/ignore (nextest summary), `grep -c ' SKIPPED'` = 0. Clippy (`--workspace --all-targets --no-deps`): only the 3 known warnings in bionet-core/bionet-proto. One clippy warning of mine (type_complexity in `instruments/shots.rs` `figure_texts`) was fixed with a `TextItem` alias after the full run; `instrument_text_fits...` and `hopf_labels...` re-run green and clippy re-run clean.

**Deviations.**
1. `settings_window`: the plan's `.fixed_size([420.0, 0.0])` collapsed the new scroll area (egui's fixed_size sets max height 0; the window showed only the top part and S7-S11 failed). Replaced by `.default_width(420.0).min_width(420.0).max_width(420.0)` (same width, no height limit) and added `.min_scrolled_height(max_h)` to the ScrollArea (with `auto_shrink [false, true]` the area grows to `max_h` and shrinks to its content). `SETTINGS_CHROME_H` stays 98; S11 passes at 1600 x 1000 and after opening Advanced.
2. C1-C8 (all of settings.rs, incl. the new window) were applied in step 1 because the settings code needs its constants; the S5-S11 tests were added there too. S5 failed until step 2 (plot wiring), as expected.
3. `tutorial/widgets/plot.rs`: in the legend loop the loop variable `k` shadowed the new scale `k`; the legend loop variable is now `i` (no behaviour change).
4. PL4 was added as a new test `hopf_labels_clear_at_every_plot_text_size` (same body via helper `hopf_labels_clear(size)`); the original `hopf_labels_clear_of_the_readout` stays as it was.
5. PL2/PL3 collect all problems and assert once (so one run shows every failure); the new tests are named `scope_text_fits_at_every_plot_text_size` (plots.rs, `scope_layout_tests`) and `instrument_text_fits_at_every_plot_text_size`.
6. Screenshots went to `/mnt/c/code/BioNet/.scratch/screenshots/backlog1/` (not `backlog-1`) as the task said; two extra Normal/Large comparison renders (ws_lab_1180, ws_lab_1180+large) are in `.scratch/screenshots/backlog1/extra/`.
7. T2: the hover assertion passed as written, no fallback used.

**Pre-existing overlaps at Normal.** None found: PL2 and PL3 passed at Normal without any exclusion, so no text or pair was excluded anywhere.

**Screenshots (dark), all printed `ok`, all looked at.**
- settings: new "Plot text size [Normal | Large | Extra large]" row with the one-line note under Text size; window-frame note ends "Takes effect the next time you start BioNet."; window ends well above the bottom; no scroll bar; Advanced header visible. ok
- plots (Normal): identical layout to .scratch/screenshots/ux-integration Scope. ok
- plots+large, plots+xl: bigger t (ms), ticks, mV, threshold, titles, header legend and the group name; nothing cut; the voltage chip sits inside its chip and the title row. At the docked Scope height (about 150 px) the raster at XL drops "Random input" and "Inhibitory (I)" (row too short for the name, per the minimum band height rule) and keeps "Excitatory (E)". ok
- ws_lab+xl, ws_lab_1180+xl: Scope at XL inside the Sandbox, rest of UI unchanged; at 1180 the raster gutter shortens the name to "Excitato..." (30 % cap, allowed); the voltage empty-note spans over the tick numbers in the narrow card, as it already does at Normal (ws_lab_1180). "mV" and the "-50" tick sit close at 1180 + XL (touching, not overlapping). ok
- instr_fi+large, instr_fi+xl, instr_isi+xl, instr_phase_fhn+xl, instr_gating+xl, instr_bifurcation+xl: titles and legend chips in the title row, y label between title row and plot, readout boxes inside the plot, "Hopf = ..." labels at the bottom, not under the readout, "start" label fine. ok
- instr_space_time+xl: colour-bar labels beside the bar at the top right, not over the title; the y label "neuron (compartment)" sits flush on the heatmap edge (2 px gap by design). ok
- instr_app+xl: the docked phase plane is only about 100 px high, so at XL the (one-line) readout box covers most of it; tab strip, toolbar and the rest unchanged. Accepted limit of a tiny docked panel (not changed).
- lesson: bar reads "BioNet  Extra lab · Meet BioNet: look, play, listen · Step 2 of 7". ok
- hud: "Extra lab · The membrane as an RC circuit, then threshold: the LIF · Step 12 of 13" fits, nothing overlaps the workspace switcher. ok
- titlebar_1180 (no lesson): unchanged, project text truncated with an ellipsis, no step. ok

**Follow-ups / out of scope.** The student guide Settings section and `docs/guide/img/settings.png` are stale (docs not touched, as ruled). The status bar (`research/status.rs`) shows the newly chosen compute device at once although the engine keeps the old one until restart. Text size 160 % x Extra large (2.4x) was not checked by a layout test or screenshot.
