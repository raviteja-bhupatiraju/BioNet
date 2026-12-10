# Plan: lane `ui` (BioNet visual polish: themes, fonts, icons, canvas, plots, splash)

Audience: a Sonnet executor with no other context. Follow this file top to bottom. Every design decision is made here. Where the plan gives code, copy it. Where it gives a number or a colour, use exactly that value. If something truly cannot work as written (an API does not exist, a merged type differs), make the smallest change that keeps the described behaviour and record it under "Deviations (lane ui)" at the end of `crates/bionet-app/README-lane.md`. Do not redesign.

Reference project: PiSim (`/mnt/c/code/PSM/crates/pisim/src/ui/theme.rs`, `icons.rs`, `app.rs` fns `splash` and `top_bar`). You may read them for style; everything you need is restated here.

---

## 0. Ground rules

### 0.1 When and where
- This lane runs on top of main **after lane learn merged** (it has: the coordinator confirmed this on 2026-11-13). Lane copy: `rsync -a --exclude target --exclude dist --exclude target-win /mnt/c/code/BioNet/ /mnt/c/code/BioNet-ui/`. If `/mnt/c/code/BioNet-ui` already exists, ask the coordinator before overwriting. All work happens in `/mnt/c/code/BioNet-ui`; `dn1-build` maps it to `dn1:~/code/BioNet-ui`.
- The merged `crates/bionet-app` follows `docs/plans/app.md` and `docs/plans/learn.md`. This plan names functions of those modules (`canvas_ui`, `plots_ui`, `transport_ui`, `menu_bar`, `sidedock_ui`, `lesson_tab_ui`, `gallery_window`, `settings_window`, `empty_canvas_ui`, `goal_hud`, `celebration_ui`, `build_scene`, `Headless`, ...). If a merged signature differs slightly, follow the merged code and keep this plan's behaviour.
- Unit tests stay in `#[cfg(test)] mod tests` inside each module (no `tests/` dir in bionet-app).

### 0.2 Ownership (touch nothing else)
| Path | What you do |
|---|---|
| `crates/bionet-app/**` | everything in this plan |
| `crates/bionet-app/assets/fonts/**` | new: vendored Inter font files + licence (§5.2) |
| `docs/NEEDS.md` | append the entries of §22 |
Never edit any other crate, `lessons/`, `components/`, `examples/`, the root `Cargo.toml`.

### 0.3 Dependencies
No new crates.io crates. Exactly two changes in `crates/bionet-app/Cargo.toml`:
1. `egui = { version = "=0.37.0", default-features = false, features = ["default_fonts", "monochrome_emoji_fonts"] }` (adds the NotoEmoji (OFL) and emoji-icon-font (MIT) faces that already ship inside the `epaint_default_fonts` crate; no new crate; they are the safety net for symbols inside lesson prose, §5.3).
2. Remove the line `egui_plot = ...` in step 10, after `grep -rn egui_plot crates/` shows no remaining use (plots become hand-painted, §13). If anything outside `plots.rs` still uses it, keep the dependency and note it under Deviations.

### 0.4 Builds and verification (per `~/.claude/rules/rust-builds.md`)
Never compile locally. Never start a GUI on dn1. Batch edits, verify once, fix all errors from one run.
```bash
# V1: compile check of the workspace (also syncs the source to dn1)
cd /mnt/c/code/BioNet-ui && dn1-build check

# V2: targeted tests (after V1). Replace <filter>.
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-ui
export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-ui-test cargo nextest run -p bionet-app <filter> 2>&1 | tail -40
EOF

# V3: feature combinations (after V1)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-ui
cargo check -p bionet-app --all-targets --no-default-features --features mock --message-format=short 2>&1 | tail -20
cargo check -p bionet-app --all-targets --no-default-features --message-format=short 2>&1 | tail -20
EOF

# V4: end of lane only: clippy and the full workspace suite at the same time
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-ui
export PATH=$HOME/tools/nextest:$PATH
(CARGO_TARGET_DIR=~/code/targets/BioNet-ui-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short -- -D warnings > /tmp/ui-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/ui-clippy.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-ui-test cargo nextest run --workspace > /tmp/ui-test.log 2>&1; echo "test exit $?" >> /tmp/ui-test.log) &
wait
tail -25 /tmp/ui-clippy.log; tail -30 /tmp/ui-test.log
EOF

# V5: headless screenshots, both themes (after V1). <tag> = before | after
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-ui
rm -rf /tmp/ui-shots-<tag> && CARGO_TARGET_DIR=~/code/targets/BioNet-ui-test cargo run -q -p bionet-app --no-default-features --features mock -- --headless --shot all --theme both --contact-sheet --out-dir /tmp/ui-shots-<tag>; echo "exit $?"
find /tmp/ui-shots-<tag> -name '*.png' | wc -l
EOF
mkdir -p /mnt/c/code/BioNet-ui/dist/shots/<tag> && scp -r 'dn1:/tmp/ui-shots-<tag>/*' /mnt/c/code/BioNet-ui/dist/shots/<tag>/
```
Target dirs (never shared): check `~/code/BioNet-ui/target` (dn1-build), tests and V5 `~/code/targets/BioNet-ui-test`, clippy `~/code/targets/BioNet-ui-clippy`. Never `cargo clean` outside these. Never two heavy cargo commands at once in this lane. The native Windows build is the coordinator's job.

---

## 1. Defects found by the coordinator (fix first; each has a check)

Screenshots `/mnt/c/code/BioNet/.scratch/screenshots/shots-win/empty.png` and `gallery.png` (native headless build of main) show:

| # | Defect | Cause (diagnosed while planning) | Fix (§) | Check |
|---|---|---|---|---|
| F1 | Examples gallery renders translucent over the whole app | egui fades every new `Window`/`Area` in over `style.animation_time`; the learn harness captures scenes 4 frames (67 ms) after opening, i.e. mid fade-in. It is a capture-timing artifact, but the window is also a plain non-modal `Window` that grows to the screen width (F2) | Harness settles before capture (§19.2); gallery becomes an opaque centred `egui::Modal` with a dimmed backdrop and fixed width (§18) | `shot::tests::gallery_is_opaque_modal` (§19.4); a rasterizer test `opaque_rect_exact` proves the CPU rasterizer is not the cause |
| F2 | Example cards broken: tag chips one character per line, title/one-liner overlap, Open floats | `horizontal_wrapped` inside an `egui::Grid` cell gets ~0 available width; `Frame::group` in a Grid cell with `set_width` fights the grid's column sizing | Fixed-size cards placed by explicit rects (§18.2) | `gallery_cards_layout` (§19.4): no tag text galley is taller than one line; Open button rect inside the card's bottom-right quadrant |
| F3 | Symbol glyphs (✦ ⇄ ▶ ✓ ⚠ ✖, the arrow after "Start lesson 1") render as boxes | app has only egui's `default_fonts` (Ubuntu-Light + Hack in Monospace only); none of these is in Ubuntu-Light. GUI builds partly hide it through the OS font provider, headless never | Inter (OFL) embedded, Hack added as a proportional fallback, emoji faces enabled, and every chrome symbol replaced by painted icons (§5, §8) | `glyph::tests` (§19.4): (a) source scan: no forbidden symbol in any string literal of `crates/bionet-app/src`; (b) every char of every string literal, lesson JSON text and concept page is covered by the loaded fonts; (c) runtime scan: every char of every text shape of every scene is covered by the font of its section |
| F4 | Palette entries show a leading box per item | `●`/`◆` glyph prefix in the Proportional family | painted kind icon in the population-family colour (§11.7) | covered by F3 (a); `palette` appears in scene `empty` |
| F5 | Transport status "network changed: will rebuild" and top-right controls cramped/clipped at 1600 px | one `ui.horizontal` row with right-aligned status that overflows | responsive two-row top bar with three width modes (§10) | `topbar_fits` test at widths 1600, 1280, 1024 (§19.4) |

---

## 2. Key decisions (made; do not revisit)

D1. **One theme module.** `src/theme.rs` owns all design tokens: `Tokens` (interface chrome: panels, text, buttons) per theme, `Bench` (canvas and plot screens), and the data palette. The active `Tokens`/`Bench` are stored in the egui context (`ctx.data`) and read with `theme::tokens(ctx)` / `theme::bench(ctx)`. No global statics (tests render both themes in one process).

D2. **Themes: Dark (default), Light, System, High contrast.** System follows `ctx.system_theme()` (Dark when unknown, e.g. headless). High contrast is a dark theme with black backgrounds, white text and a yellow accent; it replaces learn's `high_contrast` checkbox (kept in the settings file for migration, §16).

D3. **The bench stays dark.** Canvas and plots ("the lab bench and the scope screens") use the dark `Bench` tokens in both Dark and Light; High contrast uses a black bench. Reasons: spike flashes, glows and the Okabe-Ito data colours are tuned for a dark ground (all ≥ 3:1 there, §4.4); in Light, Okabe yellow/orange would fail; PiSim does the same with its schematic canvas. Light changes only chrome.

D4. **Population colour = one colour per population, used everywhere.** Card header, neuron dots, raster marks, voltage traces and legend chips of a population share one Okabe-Ito colour picked by role (Input, excitatory, inhibitory by Dale's rule, §4.5). Lesson 0 text relies on "orange group drive" and "blue group cells": the rule gives exactly that. Every colour cue also has a shape or text cue (kind icon in the header, bar vs arrow link ends, band labels in the raster).

D5. **Fonts: embed Inter 4.1 Regular and SemiBold (SIL OFL 1.1)** under `crates/bionet-app/assets/fonts/` with the licence file. Monospace stays egui's built-in Hack. Justification: egui's default proportional face is Ubuntu-Light, a light weight with thin strokes that reads poorly at 12-13 px (worse on the Light theme and for the low-vision learners lesson settings target), lacks ✓ and arrows, and egui has no bold (`RichText::strong` only changes colour). Inter is designed for UI at small sizes and gives a real semibold for hierarchy. OFL permits bundling and embedding when the licence ships alongside.

D6. **No symbol glyphs in chrome.** Buttons, status marks, chips, tabs, menus and headers use painted vector icons (`src/icons.rs`, §8). Symbols may remain only inside prose that comes from other crates or content files (lesson JSON, `UiTask::describe` in bionet-lesson), and the glyph tests guarantee they are covered by a font.

D7. **Plots are hand-painted** (`plots.rs` UI part rewritten; pure helpers and their tests stay). This gives population bands with labels, a shared time crosshair with a readout, a threshold reference line and bench styling; `egui_plot` is removed.

D8. **Animations are time-boxed.** Every animation has a fixed duration and easing (§17). Custom animations push their end time into `BioNetApp::anim_until`; the frame requests a repaint only while `now < anim_until` (plus the existing running/handshaking rules). egui's own `animate_*` helpers repaint only while they move. Reduce motion sets every duration to 0 or a static alternative.

D9. **Splash only in the GUI path.** `BioNetApp::startup` (GUI) enables the splash; `BioNetApp::new` (tests, headless) does not, except the explicit `splash` scenes.

D11. **Colourful by role** (user request). Warm backgrounds, a violet accent, kind colours (neurons sky blue, inputs orange, synapses pink-purple) on icons, palette groups and docs, per-tab colours, a green Run and amber Pause, a gradient lesson progress bar (§4.8), and a painted icon for every component (§8.2). All text stays ≥ 4.5:1 and data colours stay Okabe-Ito.

D10. **Verification without golden images.** The harness renders every scene in Dark and Light, writes before/after PNGs and contact sheets for humans, and the tests assert: tokens (exact hex), contrast ratios (computed), colour-blind separation (computed), expected texts, non-blank images, presence of theme-token pixels, glyph coverage, no clipped/overlapping top-bar text, opaque modal, and the repaint policy. No pixel-exact comparisons.

---

## 3. File layout

New files (all under `crates/bionet-app/`):
```
assets/fonts/Inter-Regular.ttf      vendored, sha256 40d692fce188e4471e2b3cba937be967878f631ad3ebbbdcd587687c7ebe0c82
assets/fonts/Inter-SemiBold.ttf     vendored, sha256 78a843fade9d4612a5567302fb595b56976eb5fcebf4fea5a5912d638bafcde3
assets/fonts/OFL-Inter.txt          Inter's LICENSE.txt, sha256 262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a
src/theme.rs        ThemeChoice, Tokens, Bench, data palette, fonts, Visuals/Style mapping, apply(), text helpers (§4-§7)
src/contrast.rs     WCAG luminance/contrast, CIELAB, colour-vision-deficiency simulation, ΔE (pure; §4.6)
src/icons.rs        Icon enum, pure shape builders, paint(), ALL list (§8)
src/widgets.rs      buttons, icon buttons, segmented control, tabs, cards, chips, badges, section header, status marks,
                    callout, toast frame, toast_kind() (§9)
src/anim.rs         easing re-exports, durations, Fade/phase helpers, anim_until bookkeeping (§17)
src/splash.rs       SplashState, splash_ui(), FACTS, engine pill (§14)
src/glyph.rs        [cfg(test)] source string scanner + coverage helpers (§19.4)
```
Changed files: `Cargo.toml`, `README-lane.md`, `src/lib.rs`, `src/colors.rs`, `src/settings.rs`, `src/app.rs`, `src/filemenu.rs`, `src/transport.rs`, `src/sidedock.rs`, `src/inspector.rs`, `src/palette.rs`, `src/onboarding.rs`, `src/docs_panel.rs`, `src/examples.rs`, `src/problems.rs` (UI strings only if any), `src/lesson/{panel,hud,celebrate}.rs`, `src/canvas.rs`, `src/paint.rs`, `src/hit.rs`, `src/recording.rs`, `src/plots.rs`, `src/perf.rs`, `src/headless.rs`, `src/shot.rs`, `src/main.rs`, `src/eframe_app.rs`.

`src/lib.rs`: add `pub mod theme; pub mod contrast; pub mod icons; pub mod widgets; pub mod anim; pub mod splash;` and `#[cfg(test)] mod glyph;`.

---

## 4. Design tokens (exact sRGB hex)

### 4.1 `ThemeChoice` and `ThemeKind`
```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeChoice { #[default] Dark, Light, System, HighContrast }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind { Dark, Light, HighContrast }
/// System -> Light when the OS says Light, else Dark. Others map 1:1.
pub fn resolve(choice: ThemeChoice, system: Option<egui::Theme>) -> ThemeKind
```

### 4.2 Chrome tokens (`Tokens`, all `Color32`, plus `name: &'static str` and `dark: bool`)
`pub const fn hex(rgb: u32) -> Color32` (0xRRGGBB, opaque). `Tokens::DARK`, `Tokens::LIGHT`, `Tokens::HIGH_CONTRAST` are `pub const`; `Tokens::of(kind)`.
The look is **warm and colourful, not grey-on-grey** (user request): Dark is a warm aubergine-navy with a violet accent; Light is a warm paper white; colour is used for kinds, headers, tab highlights, buttons and lesson progress (§4.8), while every text pair stays ≥ 4.5:1 (§4.7).

| Token | Use | Dark | Light | High contrast |
|---|---|---|---|---|
| bg_base | panel_fill, top bars, docks | `#16141F` | `#FBF8F3` | `#000000` |
| bg_raised | cards, windows, modals, tooltips, buttons | `#1F1C2B` | `#FFFFFF` | `#0A0A0A` |
| bg_sunken | text edits, drag values, tracks, segmented track | `#100E17` | `#F3EEE6` | `#000000` |
| bg_hover | hovered widgets, open menus | `#2A2639` | `#EFE8DD` | `#1F1F1F` |
| bg_active | pressed widgets, slider rail, progress track | `#353047` | `#E5DCCD` | `#333333` |
| line | separators, card borders (decorative) | `#332F45` | `#E2D9CB` | `#C8C8C8` |
| line_strong | emphasised dividers | `#48425E` | `#CDBFAA` | `#FFFFFF` |
| input_border | borders of inputs and buttons (needs 3:1) | `#6E6889` | `#8C8170` | `#FFFFFF` |
| text | body text | `#EEEAF5` | `#231F2E` | `#FFFFFF` |
| text_muted | secondary text (`weak_text_color`) | `#A9A3BC` | `#5C566B` | `#E0E0E0` |
| text_faint | disabled text and decoration only (never informative text) | `#706A86` | `#9A93A6` | `#BDBDBD` |
| accent | primary buttons, focus, selected controls, links | `#A08CFF` | `#5B47D6` | `#FFE600` |
| accent_hover | primary hover | `#B6A6FF` | `#4A37C2` | `#FFF066` |
| accent_soft | selected backgrounds, current-step glow | `#2E2752` | `#ECE8FF` | `#3D3700` |
| on_accent | text/icons on accent | `#120B2A` | `#FFFFFF` | `#000000` |
| success | pass marks, "live" badge, lesson progress fill | `#34C79A` | `#007553` | `#5CF2C0` |
| warning | warnings, "rebuild" badge, stars | `#F2A33A` | `#8F5400` | `#FFB000` |
| danger | errors, fail marks | `#FF7F50` | `#B03F12` | `#FF8A50` |
| info | info marks, spinners | `#56B4E9` | `#0067A3` | `#7AC8FF` |
| success_soft | chip/toast/callout tint | `#163A30` | `#DFF4EA` | `#003D2B` |
| warning_soft | | `#3D2C12` | `#FCEFD8` | `#3D2A00` |
| danger_soft | | `#41201A` | `#FCE5DA` | `#3D1A0A` |
| info_soft | | `#153149` | `#DEEFFA` | `#0A2A40` |
| kind_neuron | neuron-kind icons, palette group colour, docs headers | `#56B4E9` | `#0068A8` | `#7AC8FF` |
| kind_input | input-kind icons and group colour | `#F2A33A` | `#9A5800` | `#FFB000` |
| kind_synapse | synapse-kind icons and group colour | `#E58AC0` | `#A83A7C` | `#FF8CD0` |
| kind_other | other kinds | `#A9A3BC` | `#5C566B` | `#E0E0E0` |
| kind_neuron_soft | icon tile background, palette row hover | `#16314A` | `#DDEEFA` | `#0A2A40` |
| kind_input_soft | | `#3D2C12` | `#FCEFD8` | `#3D2A00` |
| kind_synapse_soft | | `#3B1F35` | `#F9E3F0` | `#3D0F2C` |
| kind_other_soft | | `#2A2639` | `#EFE8DD` | `#1F1F1F` |
| tab_lesson | Lesson tab icon + underline, lesson progress accents | `#F2A33A` | `#9A5800` | `#FFB000` |
| tab_inspector | Inspector tab icon + underline | `#56B4E9` | `#0068A8` | `#7AC8FF` |
| tab_docs | Docs tab icon + underline | `#3FC1A8` | `#006B5E` | `#5CF2C0` |
| shadow_alpha (u8) | window shadow alpha (black) | 120 | 40 | 0 |
| popup_shadow_alpha (u8) | popup/tooltip shadow alpha | 100 | 30 | 0 |

The kind colours are the Okabe-Ito hues (sky blue, orange, reddish purple) lightened for dark chrome or darkened for light chrome only as far as text contrast needs, so "blue = neurons, orange = inputs, pink-purple = synapses" holds everywhere (palette, icons, canvas, docs, gallery).

### 4.3 Bench tokens (`Bench`; `Bench::DARK` used by Dark and Light, `Bench::HIGH_CONTRAST`)
| Token | Use | Bench::DARK | Bench::HIGH_CONTRAST |
|---|---|---|---|
| canvas_bg | canvas and splash background | `#0E0D14` | `#000000` |
| grid_minor | grid dots every 50 world units | `#221F2D` | `#333333` |
| grid_major | grid dots every 250 world units | `#2F2B3D` | `#555555` |
| card_body | population card body | `#18161F` | `#0A0A0A` |
| card_body_hover | hovered card body | `#1F1C28` | `#141414` |
| card_border | card outline | `#332F45` | `#FFFFFF` |
| card_title | header title text | `#EEEAF5` | `#FFFFFF` |
| card_sub | secondary text on card body, link labels | `#A9A3BC` | `#E0E0E0` |
| plot_bg | plot area | `#0E0D14` | `#000000` |
| plot_frame | plot card outline | `#2A2638` | `#FFFFFF` |
| plot_grid | gridlines, band separators | `#1F1C29` | `#3A3A3A` |
| plot_band_alt | alternate raster band fill | `#13111A` | `#0D0D0D` |
| axis_text | tick labels, axis titles | `#958FA8` | `#E0E0E0` |
| chip_bg | readout chips, link label chips | `#1F1C2B` | `#141414` |
| crosshair | hover crosshair (used at alpha 140) | `#FFFFFF` | `#FFFFFF` |
| selection | selected card/link outline + glow | `#A08CFF` | `#FFE600` |
| focus | focused neuron ring, focused raster row | `#FF7A33` | `#FF7A33` |
| highlight | problem "Show me" pulse, threshold line | `#E69F00` | `#FFB000` |
| spike_flash | neuron flash colour | `#FFFFFF` | `#FFFFFF` |
| link_exc | excitatory links, valid snap | `#009E73` | `#2BD9A8` |
| link_inh | inhibitory links | `#CC79A7` | `#FF8CD0` |
| snap_invalid | invalid link preview (always dashed too) | `#D55E00` | `#FF8A50` |

### 4.4 Data palette (in `colors.rs`, unchanged Okabe-Ito constants)
Keep the existing constants (`ORANGE #E69F00`, `SKY_BLUE #56B4E9`, `BLUISH_GREEN #009E73`, `YELLOW #F0E442`, `BLUE #0072B2`, `VERMILLION #D55E00`, `REDDISH_PURPLE #CC79A7`) and `port_type_color` (Spikes YELLOW, Voltage SKY_BLUE, Current BLUISH_GREEN, Conductance ORANGE, Rate REDDISH_PURPLE, other `#A9A3BC`). Remove `CANVAS_BG`, `GRID_DOT`, `TEXT_DIM`, `LABEL` (replaced by `Bench` tokens); fix every use.

Contrast of data marks on the bench (WCAG non-text needs ≥ 3:1; all pass; values computed):
| Colour | on canvas_bg `#0E0D14` | on card_body `#18161F` |
|---|---|---|
| SKY_BLUE | 8.38 | 7.76 |
| BLUISH_GREEN | 5.65 | 5.23 |
| REDDISH_PURPLE | 6.32 | 5.85 |
| VERMILLION | 5.00 | 4.63 |
| ORANGE | 8.58 | 7.95 |
| YELLOW | 14.62 | 13.53 |
| selection `#A08CFF` | 7.08 | 6.55 |
| focus `#FF7A33` | 7.44 | 6.89 |
`BLUE #0072B2` is not used on the bench (too dark there); it stays only for legacy references.

### 4.5 Population colours (`colors::population_colors`)
```rust
pub const POP_INPUT: [Color32; 2] = [ORANGE, YELLOW];
pub const POP_EXC: [Color32; 2] = [SKY_BLUE, BLUISH_GREEN];
pub const POP_INH: [Color32; 2] = [REDDISH_PURPLE, VERMILLION];
pub const POP_OTHER: Color32 = Color32::from_rgb(0x9A, 0xA5, 0xB8);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum PopRole { Input, Excitatory, Inhibitory, Other }
/// Input: component kind Input. Inhibitory: kind Neuron, at least one outgoing projection (pre == pop, post != pop
/// or self loop included), and every outgoing projection is links::is_inhibitory. Excitatory: any other Neuron.
/// Other: any other kind.
pub fn pop_role(model: &NetworkModel, catalog: &Catalog, pop: PopId) -> PopRole
/// Walk pops in PopId order; the k-th pop of a role gets that role's palette[k % 2] (Other: POP_OTHER).
pub fn population_colors(model: &NetworkModel, catalog: &Catalog) -> BTreeMap<PopId, Color32>
```
`BioNetApp` computes `pop_colors` once per frame (after `check_network`) and passes `&pop_colors` to canvas, plots, inspector header and legend (new field `pop_colors: &'a BTreeMap<PopId, Color32>` in `CanvasFrameState` and `PlotsCtx`; missing pop -> POP_OTHER).
Tests (`colors::tests`): `demo_roles` (`NetworkModel::demo`: Input poisson -> ORANGE, E -> SKY_BLUE, I (only outgoing projection is the inhibitory j3) -> REDDISH_PURPLE; if the merged demo differs, assert by role); `lesson0_colors` (`from_spec` of lesson 0: drive ORANGE, cells SKY_BLUE); `two_excitatory` (two isolated lif -> SKY_BLUE, BLUISH_GREEN); `cycle_wraps` (three isolated lif -> third is SKY_BLUE).

### 4.6 Contrast and colour-blind math (`src/contrast.rs`, pure)
```rust
pub fn srgb_to_linear(c: u8) -> f64        // c/255; <= 0.04045 -> /12.92 else ((c+0.055)/1.055)^2.4
pub fn luminance(c: Color32) -> f64         // 0.2126 R + 0.7152 G + 0.0722 B (linear)
pub fn contrast_ratio(a: Color32, b: Color32) -> f64   // (L_hi + 0.05) / (L_lo + 0.05)
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Vision { Normal, Protan, Deutan, Tritan }
pub const ALL_VISIONS: [Vision; 4] = [Vision::Normal, Vision::Protan, Vision::Deutan, Vision::Tritan];
/// Machado et al. (2009) severity-1.0 matrices on linear RGB, result clamped to [0,1] per channel:
/// Protan [[0.152286,1.052583,-0.204868],[0.114503,0.786281,0.099216],[-0.003882,-0.048116,1.051998]]
/// Deutan [[0.367322,0.860646,-0.227968],[0.280085,0.672501,0.047413],[-0.011820,0.042940,0.968881]]
/// Tritan [[1.255528,-0.076749,-0.178779],[-0.078411,0.930809,0.147602],[0.004733,0.691367,0.303900]]
pub fn simulate_linear(c: Color32, v: Vision) -> [f64; 3]
/// linear RGB -> XYZ (sRGB D65: X = .4124564r+.3575761g+.1804375b; Y = .2126729r+.7151522g+.0721750b;
/// Z = .0193339r+.1191920g+.9503041b), X /= 0.95047, Z /= 1.08883, f(t) = cbrt(t) if t > 216/24389 else
/// (24389/27*t + 16)/116; L = 116 fy - 16, a = 500 (fx - fy), b = 200 (fy - fz).
pub fn lab(c: Color32, v: Vision) -> [f64; 3]
pub fn delta_e76(a: Color32, b: Color32, v: Vision) -> f64     // Euclidean distance in Lab
pub fn min_pairwise_delta_e(colors: &[Color32], v: Vision) -> f64
```
Values computed with exactly this math while planning (tests rely on them):
- `contrast_ratio(#FFFFFF, #000000) = 21.0`; `contrast_ratio(#777777, #FFFFFF) = 4.478` (±0.001).
- `lab(#FFFFFF, Normal) = (100, 0, 0)` (±0.01); `lab(#FF0000, Normal) = (53.24, 80.09, 67.20)` (±0.05).
- Population palette `[SKY_BLUE, BLUISH_GREEN, REDDISH_PURPLE, VERMILLION, ORANGE, YELLOW]` min ΔE76: Normal 33.4 (vermillion/orange), Protan 20.7 (sky/purple), Deutan 17.0 (orange/yellow), Tritan 16.1 (sky/green). Test threshold: ≥ 15.0 in all four.
- link_exc vs link_inh (`#009E73` vs `#CC79A7`): Normal 87.5, Protan 36.2, Deutan 17.9, Tritan 76.8 -> threshold ≥ 15.0 (and the bar/arrow end shapes carry the meaning anyway).
- selection (`#A08CFF`) vs focus: ≥ 78 in all. link_exc vs snap_invalid: ≥ 37 in all.

### 4.7 Contrast table (text needs ≥ 4.5:1; computed while planning; `theme::tests::text_contrast` recomputes all)
| Pair (fg / bg) | Dark | Light | HC |
|---|---|---|---|
| text / bg_base, bg_raised, bg_sunken, bg_hover | 15.36, 14.07, 16.15, 12.35 | 15.17, 16.07, 13.91, 13.20 | 21.00, 19.80, 21.00, 16.48 |
| text / bg_active | 10.64 | 11.82 | 12.63 |
| text_muted / base, raised, sunken, hover | 7.50, 6.87, 7.89, 6.03 | 6.61, 7.00, 6.06, 5.76 | 15.91, 15.00, 15.91, 12.49 |
| accent / base, raised, sunken, hover | 6.66, 6.11, 7.01, 5.36 | 5.98, 6.33, 5.48, 5.20 | 16.57, 15.62, 16.57, 13.01 |
| success / base, raised, sunken, hover | 8.48, 7.77, 8.92, 6.82 | 5.40, 5.72, 4.96, 4.70 | 14.92, 14.06, 14.92, 11.71 |
| warning / base, raised, sunken, hover | 8.73, 8.00, 9.18, 7.02 | 5.77, 6.11, 5.29, 5.02 | 11.46, 10.81, 11.46, 9.00 |
| danger / base, raised, sunken, hover | 7.28, 6.67, 7.66, 5.86 | 5.56, 5.89, 5.10, 4.84 | 9.00, 8.49, 9.00, 7.07 |
| info / base, raised, sunken, hover | 7.89, 7.23, 8.29, 6.34 | 5.71, 6.05, 5.24, 4.97 | 11.53, 10.87, 11.53, 9.05 |
| kind_neuron / base, raised, sunken, hover | 7.89, 7.23, 8.29, 6.34 | 5.59, 5.92, 5.13, 4.87 | 11.53, 10.87, 11.53, 9.05 |
| kind_input / base, raised, sunken, hover | 8.73, 8.00, 9.18, 7.02 | 5.26, 5.57, 4.82, 4.58 | 11.46, 10.81, 11.46, 9.00 |
| kind_synapse / base, raised, sunken, hover | 7.56, 6.93, 7.95, 6.08 | 5.57, 5.90, 5.11, 4.85 | 9.91, 9.35, 9.91, 7.78 |
| kind_other / base, raised, sunken, hover | 7.50, 6.87, 7.89, 6.03 | 6.61, 7.00, 6.06, 5.76 | 15.91, 15.00, 15.91, 12.49 |
| tab_lesson / base, raised, sunken, hover | 8.73, 8.00, 9.18, 7.02 | 5.26, 5.57, 4.82, 4.58 | 11.46, 10.81, 11.46, 9.00 |
| tab_inspector / base, raised, sunken, hover | 7.89, 7.23, 8.29, 6.34 | 5.59, 5.92, 5.13, 4.87 | 11.53, 10.87, 11.53, 9.05 |
| tab_docs / base, raised, sunken, hover | 8.15, 7.47, 8.57, 6.55 | 6.07, 6.43, 5.57, 5.29 | 14.92, 14.06, 14.92, 11.71 |
| on_accent / accent, accent_hover | 6.95, 8.93 | 6.33, 8.03 | 16.57, 17.91 |
| accent / accent_soft; text / accent_soft | 5.03; 11.60 | 5.29; 13.43 | 9.50; 12.04 |
| text / success_soft, warning_soft, danger_soft, info_soft | 10.54, 11.31, 12.25, 11.31 | 13.98, 14.14, 13.28, 13.65 | 12.34, 13.73, 15.55, 14.81 |
| success/success_soft, warning/warning_soft, danger/danger_soft, info/info_soft | 5.82, 6.43, 5.81, 5.81 | 4.98, 5.38, 4.87, 5.14 | 8.76, 7.49, 6.67, 8.13 |
| kind_X / kind_X_soft (neuron, input, synapse, other) | 5.79, 6.43, 6.09, 6.03 | 4.99, 4.90, 4.85, 5.76 | 8.13, 7.49, 7.61, 12.49 |
| text / kind_X_soft (neuron, input, synapse, other) | 11.27, 11.31, 12.36, 12.35 | 13.53, 14.14, 13.22, 13.20 | 14.81, 13.73, 16.12, 16.48 |
| Bench: axis_text / plot_bg, card_body, card_body_hover, chip_bg | 6.23, 5.77, 5.40, 5.38 | (same bench) | 15.91, 15.00, 13.96, 13.96 |
| Bench: card_title / same four | 16.31, 15.10, 14.12, 14.07 | (same) | 21.0, 19.8, 18.42, 18.42 |
| Bench: card_sub / same four | 7.96, 7.37, 6.89, 6.87 | (same) | 15.91, 15.0, 13.96, 13.96 |
| Population colours as text on plot_bg (raster band labels) | sky 8.38, green 5.65, purple 6.32, verm 5.00, orange 8.58, yellow 14.62 | (same) | (same) |
| Card header title on header tint `mix(card_body, pop, 0.30)` | sky 8.41, green 9.89, purple 9.29, verm 10.29, orange 8.37, yellow 6.50 | (same) | n/a (HC header tint = card_body, title white) |
Non-text (≥ 3:1, WCAG 1.4.11): input_border / bg_base, bg_raised, bg_sunken: Dark 3.47, 3.18, 3.65; Light 3.61, 3.83, 3.31; HC 21.0. Focus ring (accent) / bg_base: 6.66, 5.98, 16.57. `text_faint` (Dark 3.55, Light 2.79 on base) and `line` are decorative or disabled-only (WCAG exempts disabled controls); never use them for informative text. Muted text on the header tint fails, so card headers carry only `card_title` text.

### 4.8 Where colour goes (colourful chrome; first-class requirement)
Grey surfaces stay calm; colour marks meaning and structure. Use exactly these assignments:
| Element | Colour |
|---|---|
| Palette group headers `NEURONS` / `INPUTS` / `SYNAPSES` / `OTHER` | overline text in kind_neuron / kind_input / kind_synapse / kind_other, plus a 3 px rounded bar of that colour left of the header |
| Component icon tiles (palette, inspector header, docs page header, gallery cards) | tile 24x24 (palette 22x22), radius 6, fill kind_X_soft, icon strokes kind_X (§8.2) |
| Canvas card header | population colour tint (§12.2) + the component icon in the population colour |
| Dock tabs | each tab's icon always in its tab colour (tab_lesson, tab_inspector, tab_docs); the selected tab's 2 px underline and a soft pill `alpha(tab colour, 40)` behind it in that tab colour |
| Primary buttons | accent fill; Run uses `success` fill with on-colour `t.bg_base` (Dark 8.48:1, Light: `#FFFFFF` on `#007553` 5.72:1, HC black) so "go" reads green; Pause uses `warning` fill with `t.bg_base` text (Dark 8.73:1; Light white on `#8F5400` 6.11:1) |
| Lesson progress bar | fill = horizontal 3-stop gradient tab_lesson -> warning -> success over the bar's full width (mesh with per-vertex colours), clipped to the done fraction; track bg_active |
| Lesson step timeline | done nodes success, current node tab_lesson ring + accent_soft halo, connectors success above done nodes |
| Section overlines in the inspector | PARAMETERS kind colour of the selected component; STATE info; PORTS warning; EQUATIONS accent |
| Problem cards | left stripe and icon in the severity colour (danger / warning / info) |
| Lesson picker cards | 4 px top stripe in tab_lesson; completed: success stripe + `Done` chip |
| Gallery cards | 4 px top stripe in the kind colour of the example's first population component (kind_neuron if unknown); difficulty dots filled warning |
| Docs pages | title row with the component icon tile; concept pages a tile with Icon::Book in tab_docs |
| Celebration | star and title in warning; confetti from the population palette |
| Top bar | logo in accent; engine pill colours §14.3; Run/Pause as above |
Never use colour alone: every coloured element also has text, an icon or a shape.

---

## 5. Typography and fonts

### 5.1 Families
- `"inter"` = Inter-Regular, `"inter-semibold"` = Inter-SemiBold (from `include_bytes!("../assets/fonts/Inter-....ttf")`).
- `FontFamily::Proportional` = `["inter", "Hack", "Ubuntu-Light", "egui-icons", "NotoEmoji-Regular", "emoji-icon-font"]`.
- `FontFamily::Name("bold".into())` = `["inter-semibold", "Hack", "Ubuntu-Light", "egui-icons", "NotoEmoji-Regular", "emoji-icon-font"]`.
- `FontFamily::Monospace` = `["Hack", "inter", "Ubuntu-Light", "egui-icons", "NotoEmoji-Regular", "emoji-icon-font"]`.
Hack sits right after Inter because it has ⇄ ↶ ↷ ▾ ▸ ↔ that Inter lacks (coverage checked while planning: Inter has ✓ ⚠ ● ○ ▶ ★ → ← ◆ ■ • … “ ” ’ — · ×; NotoEmoji/emoji-icon-font have ✖ ℹ ⏸ ⏩ ⏳ ⚙; ✦ and ✕ are in none -> forbidden).
```rust
pub fn font_definitions() -> egui::FontDefinitions   // FontDefinitions::default() (keeps Hack, Ubuntu-Light, egui-icons, emoji faces) + the two Inter faces + the three family lists above
pub fn bold() -> FontFamily { FontFamily::Name("bold".into()) }
pub fn install_fonts(ctx: &egui::Context)            // ctx.set_fonts(font_definitions()) once per ctx: guard with ctx.data temp flag Id "bionet_fonts_installed"
```

### 5.2 Vendoring Inter (exact procedure)
```bash
mkdir -p /tmp/inter && cd /tmp/inter
curl -sSL -o Inter-4.1.zip https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip
echo "9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e  Inter-4.1.zip" | sha256sum -c
unzip -o -q Inter-4.1.zip LICENSE.txt extras/ttf/Inter-Regular.ttf extras/ttf/Inter-SemiBold.ttf
mkdir -p /mnt/c/code/BioNet-ui/crates/bionet-app/assets/fonts
cp extras/ttf/Inter-Regular.ttf extras/ttf/Inter-SemiBold.ttf /mnt/c/code/BioNet-ui/crates/bionet-app/assets/fonts/
cp LICENSE.txt /mnt/c/code/BioNet-ui/crates/bionet-app/assets/fonts/OFL-Inter.txt
cd /mnt/c/code/BioNet-ui/crates/bionet-app/assets/fonts && sha256sum *    # must match §3
```
If the download fails, stop and tell the coordinator (do not substitute another font). Also add one line to `crates/bionet-app/README-lane.md`: `Fonts: Inter 4.1 (SIL OFL 1.1), assets/fonts/OFL-Inter.txt. Shipped installers must include that file.`

### 5.3 Text styles (set in `theme::apply`, sizes in points before `text_scale` zoom)
| `TextStyle` | Font | Size |
|---|---|---|
| Small | inter | 12.0 |
| Body | inter | 14.0 |
| Button | inter | 14.0 |
| Heading | bold | 18.0 |
| Monospace | Hack | 13.0 |
| `Name("title")` | bold | 22.0 |
| `Name("overline")` | bold | 11.0 (use with `.extra_letter_spacing(0.6)` and text_muted) |
Role table (use these everywhere; helpers in §5.4):
| Role | Style |
|---|---|
| Window and modal titles | Heading (18 bold) |
| Panel section headers ("PARAMETERS", "GOALS", "LESSON 1 · STEP 2 OF 7") | overline 11 bold, letter spacing 0.6, text_muted, uppercase as written |
| Lesson title | bold 20 |
| Step title, card titles in the dock | bold 15 |
| Body and step prose | Body 14 |
| Hints, why-text, captions | inter 13 text_muted |
| Numbers in inspector, readouts, clock | Monospace 13 (clock 15) |
| Units next to numbers | inter 12 text_muted |
| Canvas card title | bold 12.5 (screen size, not zoomed) |
| Canvas N=size, link labels | inter 11 |
| Plot ticks | Monospace 10.5 axis_text; axis titles inter 11 axis_text |
| Splash wordmark / subtitle | bold 40 / inter 15 |
| Empty-state titles | title (22 bold) |

### 5.4 Text helpers (`theme.rs`)
```rust
pub fn b(text: impl Into<String>) -> RichText            // RichText::new(text).family(bold())
pub fn overline(text: &str, t: &Tokens) -> RichText      // .text_style(Name("overline")).extra_letter_spacing(0.6).color(t.text_muted)
pub fn muted(text: impl Into<String>, t: &Tokens) -> RichText   // size 13, color text_muted
pub fn mono(text: impl Into<String>) -> RichText         // .monospace()
```
Replace every `RichText::new(x).strong()` and `ui.strong(x)` in bionet-app with `theme::b(x)` (51 call sites at planning time: `grep -rn '\.strong()\|ui\.strong(' crates/bionet-app/src`). Keep explicit `.size(..)` calls; keep explicit colours only where §11 says so.

---

## 6. Spacing, rounding, strokes, shadows (constants in `theme.rs`)
```rust
pub const SP_XS: f32 = 4.0; pub const SP_S: f32 = 6.0; pub const SP_M: f32 = 8.0;
pub const SP_L: f32 = 12.0; pub const SP_XL: f32 = 16.0; pub const SP_XXL: f32 = 24.0;
pub const R_SM: u8 = 4;    // checkboxes, small badges, swatches
pub const R_MD: u8 = 8;    // buttons, inputs, tabs, menus, segmented controls
pub const R_LG: u8 = 12;   // cards, windows, modals, toasts, plot cards
pub const R_XL: u8 = 16;   // splash card, celebration card
pub const CONTROL_H: f32 = 30.0;   // standard button height
pub const SMALL_CONTROL_H: f32 = 26.0;
pub const TOPBAR_MENU_H: f32 = 36.0;
pub const TOPBAR_TRANSPORT_H: f32 = 46.0;
pub const HAIRLINE: f32 = 1.0; pub const FOCUS_W: f32 = 2.0; pub const SELECT_W: f32 = 2.0;
pub fn window_shadow(t: &Tokens) -> Shadow { Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(t.shadow_alpha) } }
pub fn popup_shadow(t: &Tokens) -> Shadow  { Shadow { offset: [0, 4], blur: 14, spread: 0, color: Color32::from_black_alpha(t.popup_shadow_alpha) } }
pub fn card_shadow() -> Shadow             { Shadow { offset: [0, 3], blur: 12, spread: 0, color: Color32::from_black_alpha(120) } } // bench cards, not in HC
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32   // = colors::lerp on rgb, opaque
pub fn alpha(c: Color32, a: u8) -> Color32               // = colors::with_alpha
```
(`Shadow` fields in epaint 0.37: `offset: [i8; 2], blur: u8, spread: u8, color`.)

---

## 7. egui Style / Visuals mapping (`theme::apply`)

```rust
pub struct Applied { pub kind: ThemeKind, pub tokens: Tokens, pub bench: Bench }
/// Install fonts (once), build visuals and style for the resolved theme, store tokens + bench in ctx data,
/// pin egui's theme to it, set the native title bar theme. Called from settings::apply_to_ctx.
pub fn apply(ctx: &egui::Context, choice: ThemeChoice, text_scale: f32, reduce_motion: bool) -> Applied
pub fn tokens(ctx: &egui::Context) -> Tokens     // ctx.data(|d| d.get_temp(Id::new("bionet_tokens"))).unwrap_or(Tokens::DARK)
pub fn bench(ctx: &egui::Context) -> Bench       // same with "bionet_bench", default Bench::DARK
```
(If `Id::new` is deprecated in egui 0.37 as learn found, build these two ids the way the merged code builds root ids and use the same id in getter and setter.)

`settings::apply_to_ctx(ctx, s)` becomes: `ctx.set_zoom_factor(s.text_scale); theme::apply(ctx, s.theme, s.text_scale, s.reduce_motion);` and nothing else (delete learn's `override_text_color` / stroke tweaks: High contrast is now a theme). The app stores `last_system_theme: Option<egui::Theme>`; each frame, if `settings.theme == System` and `ctx.system_theme() != last_system_theme`, set `apply_settings_pending = true`.

Visuals (start from `Visuals::dark()` for Dark/HC, `Visuals::light()` for Light; `t` = tokens):
| Field | Value |
|---|---|
| dark_mode | `t.dark` |
| override_text_color | `None` |
| weak_text_color | `Some(t.text_muted)` |
| hyperlink_color | `t.accent` |
| faint_bg_color | `t.bg_raised` |
| extreme_bg_color | `t.bg_sunken` |
| text_edit_bg_color | `Some(t.bg_sunken)` |
| code_bg_color | `t.bg_sunken` |
| warn_fg_color / error_fg_color | `t.warning` / `t.danger` |
| window_corner_radius | `CornerRadius::same(R_LG)` |
| window_shadow | `window_shadow(&t)` |
| window_fill | `t.bg_raised` |
| window_stroke | `Stroke::new(1.0, t.line)`; HC `Stroke::new(1.5, t.line_strong)` |
| menu_corner_radius | `CornerRadius::same(R_MD)` |
| panel_fill | `t.bg_base` |
| popup_shadow | `popup_shadow(&t)` |
| selection.bg_fill / selection.stroke | `t.accent_soft` / `Stroke::new(1.0, t.accent)` |
| text_cursor.stroke | `Stroke::new(2.0, t.accent)` |
| button_frame | true |
| collapsing_header_frame | false |
| indent_has_left_vline | true |
| striped | false |
| slider_trailing_fill | true |
| handle_shape | `HandleShape::Circle` |
| interact_cursor | `Some(CursorIcon::PointingHand)` |
| disabled_alpha | 0.5 |
Widgets (`v.widgets.X`; every `corner_radius = CornerRadius::same(R_MD)`; `expansion = 0.0` for all five states):
| State | bg_fill | weak_bg_fill | bg_stroke | fg_stroke |
|---|---|---|---|---|
| noninteractive | bg_base | bg_raised | (1.0, line) | (1.0, text) |
| inactive | bg_sunken | bg_raised | (1.0, input_border) | (1.0, text) |
| hovered | bg_hover | bg_hover | (1.0, accent) | (1.5, text) |
| active | bg_active | bg_active | (1.0, accent) | (2.0, text) |
| open | bg_hover | bg_hover | (1.0, line_strong) | (1.0, text) |
HC: bg_stroke widths become 1.5 (inactive, noninteractive) and 2.0 (hovered, active).

Style (`ctx.all_styles_mut`):
| Field | Value |
|---|---|
| spacing.item_spacing | `vec2(8.0, 6.0)` |
| spacing.button_padding | `vec2(12.0, 5.0)` |
| spacing.window_margin | `Margin::same(16)` |
| spacing.menu_margin | `Margin::same(6)` |
| spacing.indent | 16.0 |
| spacing.interact_size | `vec2(40.0, 28.0)` |
| spacing.slider_width | 160.0 |
| spacing.slider_rail_height | 4.0 |
| spacing.combo_width | 140.0 |
| spacing.text_edit_width | 200.0 |
| spacing.icon_width / icon_width_inner / icon_spacing | 16.0 / 9.0 / 6.0 |
| spacing.tooltip_width | 320.0 |
| spacing.menu_width | 220.0 |
| spacing.scroll | `ScrollStyle::floating()` then `bar_width = 8.0` |
| interaction.tooltip_delay | 0.4 |
| interaction.show_tooltips_only_when_still | true |
| animation_time | 0.15 (reduce motion: 0.0) |
| scroll_animation | default; reduce motion: `ScrollAnimation::none()` (if that constructor is missing, use `ScrollAnimation { points_per_second: f32::INFINITY, duration: Rangef::new(0.0, 0.0) }`) |
| drag_value_text_style | `TextStyle::Monospace` |
| text_styles | §5.3 |
Then: `ctx.set_theme(if t.dark { egui::Theme::Dark } else { egui::Theme::Light })`, `ctx.set_visuals_of(Theme::Dark, v.clone())`, `ctx.set_visuals_of(Theme::Light, v)` (one look regardless of OS switch), `ctx.send_viewport_cmd(ViewportCommand::SetTheme(if t.dark { SystemTheme::Dark } else { SystemTheme::Light }))`, store tokens and bench. Remove `ctx.set_theme(ThemePreference::Dark)` from `main.rs` and `headless.rs` (apply does it).

---

## 8. Painted icons (`src/icons.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon { Play, Pause, Step, Stop, FastForward, Build, Fit, ZoomIn, ZoomOut, Undo, Redo, Flip, Tidy, Settings,
    Help, Info, Warning, Error, Success, Check, Close, ChevronDown, ChevronRight, ChevronLeft, ArrowRight, Follow,
    Probe, Lesson, Sliders, Book, Wrench, Target, Hourglass, Spinner, Star, Neuron, KindNeuron, KindInput, Gauge, Dot, Ring }
pub const ALL: [Icon; 41] = [ /* every variant in declaration order */ ];
/// Pure: the shapes of `icon` centred at `c` in a square of side `s`, colour `col`. `phase` (0..1) is used only by Spinner.
pub fn shapes(icon: Icon, c: Pos2, s: f32, col: Color32, phase: f32) -> Vec<Shape>
pub fn paint(p: &Painter, c: Pos2, s: f32, icon: Icon, col: Color32) { p.extend(shapes(icon, c, s, col, 0.0)) }
pub fn paint_spinner(p: &Painter, c: Pos2, s: f32, col: Color32, now_s: f64)   // phase = fract(now_s)
```
Drawing (h = s/2, sw = max(1.5, s/9.0) stroke width, all strokes round-capped look from short segments; coordinates relative to c):
| Icon | Drawing |
|---|---|
| Play | filled triangle (-0.55h,-0.9h), (-0.55h,0.9h), (0.9h,0) |
| Pause | two filled rects centred at (±0.42h, 0), size (0.55h, 1.8h), radius 1 |
| Step | filled triangle (-0.9h,-0.85h),(-0.9h,0.85h),(0.35h,0) + filled rect at (0.75h,0) size (0.32h,1.7h) |
| Stop | filled rounded square side 1.5h, radius 2 |
| FastForward | two filled triangles: (-0.95h,-0.8h),(-0.95h,0.8h),(0,0) and (0,-0.8h),(0,0.8h),(0.95h,0) |
| Build | hammer: handle segment (-0.7h,0.8h)->(0.2h,-0.1h) width sw*1.2; head filled rotated rect: quad (-0.1h,-0.75h),(0.55h,-0.1h),(0.8h,-0.35h),(0.15h,-1.0h) |
| Fit | four corner brackets at (±0.85h,±0.85h), arms 0.5h, stroke sw |
| ZoomIn / ZoomOut | circle stroke r 0.6h at (-0.15h,-0.15h), handle (0.3h,0.3h)->(0.9h,0.9h) width sw*1.3, plus / minus inside of length 0.6h |
| Undo | arc r 0.65h from angle 200° to 470° (polyline 16 pts, clockwise screen), arrowhead filled triangle at the start pointing tangentially (size 0.45h) |
| Redo | mirror of Undo in x |
| Flip | two arrows: top (−0.85h,−0.35h)->(0.85h,−0.35h) head right; bottom (0.85h,0.35h)->(−0.85h,0.35h) head left; heads 0.35h |
| Tidy | three left-aligned bars from x=−0.85h: lengths 1.7h, 1.1h, 1.4h at y −0.6h, 0, 0.6h, height 0.3h, radius 1 |
| Settings | gear: 8 filled teeth rects (0.3h × 0.35h) at radius 0.78h rotated k·45°, ring stroke r 0.55h width sw*1.4, centre hole is background (just the ring) |
| Help | circle stroke r 0.9h + text "?" bold 1.2h centred (ASCII is allowed) |
| Info | circle stroke r 0.9h + dot r 0.12h at (0,−0.45h) + bar (0,−0.15h)->(0,0.5h) width sw*1.2 |
| Warning | triangle stroke (0,−0.9h),(0.95h,0.8h),(−0.95h,0.8h) + bar (0,−0.3h)->(0,0.25h) + dot r 0.1h at (0,0.52h) |
| Error | filled circle r 0.9h + X in `on` colour: segments ±0.38h diagonals width sw*1.2 (two-colour icons take the second colour from `icons::paint_status`, §9.9) |
| Success | filled circle r 0.9h + Check inside in the second colour |
| Check | polyline (−0.7h,0),(−0.2h,0.55h),(0.75h,−0.6h) width sw*1.3 |
| Close | two diagonals ±0.7h width sw*1.2 |
| ChevronDown / Right / Left | polyline of 3 points: down (−0.6h,−0.3h),(0,0.3h),(0.6h,−0.3h); right/left rotated |
| ArrowRight | shaft (−0.8h,0)->(0.8h,0) + head lines to (0.2h,±0.6h) |
| Follow | vertical bar at x=0.75h (height 1.6h) + filled triangle (−0.85h,−0.6h),(−0.85h,0.6h),(0.35h,0) |
| Probe | electrode: segment (−0.8h,0.8h)->(0.4h,−0.4h) width sw, filled circle r 0.28h at (0.55h,−0.55h), short tick (−0.95h,0.95h)->(−0.6h,0.6h) |
| Lesson | graduation cap: filled rhombus (0,−0.8h),(0.95h,−0.3h),(0,0.2h),(−0.95h,−0.3h) + arc stroke under it from (−0.5h,0) to (0.5h,0) bottom at y 0.55h + tassel (0.75h,−0.3h)->(0.75h,0.5h) |
| Sliders | three horizontal lines at y −0.6h,0,0.6h from −0.9h to 0.9h width sw; knobs filled circles r 0.22h at x −0.3h, 0.4h, −0.5h |
| Book | two page quads: left (−0.9h,−0.7h),(−0.05h,−0.55h),(−0.05h,0.8h),(−0.9h,0.65h) stroke; right mirrored; spine line |
| Wrench | handle segment (−0.75h,0.75h)->(0.15h,−0.15h) width sw*1.6 + open ring arc r 0.4h at (0.4h,−0.4h) from 120° to 420° width sw*1.4 |
| Target | circles r 0.85h and 0.45h stroke + dot r 0.12h + four ticks outside the big circle |
| Hourglass | two filled triangles tip to tip: (−0.6h,−0.85h),(0.6h,−0.85h),(0,0) and (0,0),(0.6h,0.85h),(−0.6h,0.85h) |
| Spinner | arc r 0.75h spanning 270°, start angle = phase·360°, width sw*1.3 |
| Star | filled 5-point star, outer r 0.95h, inner r 0.4h, first point up (convex polygon fan: draw as 5 triangles from centre) |
| Neuron (logo) | soma filled circle r 0.32h at (−0.25h,0); three dendrites: polylines from soma to (−0.9h,−0.6h), (−0.95h,0.15h), (−0.6h,0.75h) width sw; axon (0.05h,0)->(0.85h,0) width sw*1.2; terminal filled circle r 0.14h at (0.9h,0) |
| KindNeuron | filled circle r 0.55h |
| KindInput | filled rhombus (0,−0.65h),(0.65h,0),(0,0.65h),(−0.65h,0) |
| Gauge | arc r 0.85h from 180° to 360° (upper half) width sw + needle (0,0.25h)->(0.45h,−0.45h) width sw*1.2 + hub r 0.12h |
| Dot | filled circle r 0.4h |
| Ring | circle stroke r 0.4h width sw |
Test `icons::tests::every_icon_has_shapes`: for each `ALL` icon at c (50,50), s 16: `shapes` non-empty, and the union of `Shape::visual_bounding_rect()` lies inside `Rect::from_center_size(c, vec2(16,16)).expand(3.0)`. `all_listed` (ALL has 41 distinct entries; add a `match` over every variant in the test so a new variant breaks the build until listed).

### 8.1 Glyph -> icon replacement (inventory at planning time; re-run the grep, the rule is "no forbidden symbol in any string literal")
Forbidden in bionet-app string literals: `✦ ⇄ ↶ ↷ ⚙ ⏸ ⏩ ⏳ ✖ ✕ ℹ ▾ ▸ ▶ ■ ● ○ ◆ ⚠ ✓ ★ ⟳ ⏵` (and their `\u{..}` escapes: 2726 21C4 21B6 21B7 2699 23F8 23E9 23F3 2716 2715 2139 25BE 25B8 25B6 25A0 25CF 25CB 25C6 26A0 2713 2605 27F3 23F5). Allowed typographic characters: `→ ← ↔ • … “ ” ’ — · × − µ ° ²` (they are font-covered; the coverage test proves it).
Find them: `grep -rnP '[\x{2726}\x{21C4}\x{21B6}\x{21B7}\x{2699}\x{23F8}\x{23E9}\x{23F3}\x{2716}\x{2715}\x{2139}\x{25BE}\x{25B8}\x{25B6}\x{25A0}\x{25CF}\x{25CB}\x{25C6}\x{26A0}\x{2713}\x{2605}]|\\u\{(2726|21c4|21b6|21b7|2699|23f8|23e9|23f3|2716|2715|2139|25be|25b8|25b6|25a0|25cf|25cb|25c6|26a0|2713|2605)\}' crates/bionet-app/src`
| Where (planning-time file) | Was | Becomes |
|---|---|---|
| transport.rs Run/Pause | `▶ Run` / `⏸ Pause` | primary button Icon::Play "Run" / Icon::Pause "Pause" |
| transport.rs dirty badge | `⚠ network changed: will rebuild` | warning chip Icon::Warning "Network changed: will rebuild" (§10) |
| filemenu.rs right cluster | `⚙`, `↶ Undo`, `↷ Redo`, `⇄ Flip`, `✦ Tidy` | icon buttons Settings, Undo, Redo (icon only, same tooltips) and icon+label "Flip" (Icon::Flip), "Tidy" (Icon::Tidy) |
| filemenu.rs `Open recent ▸` | `▸` suffix | label "Open recent" (egui draws the submenu arrow itself) |
| filemenu.rs Lessons menu | `✓ Lesson n: title` | `Lesson n: title — done` |
| sidedock.rs severities | `✖ ⚠ ℹ` | status icons (§9.9) |
| sidedock.rs collapse | `▾`/`▸` | Icon::ChevronDown / ChevronRight icon button |
| sidedock.rs fix button | `✦ {label}` | small primary button Icon::Wrench "{label}" |
| lesson/panel.rs marks | `✓ ✖ ⏳ ○` | `widgets::status_mark` (§9.9) |
| lesson/panel.rs buttons | `▶ Watch demo`, `■ Stop demo`, `⏩ Finish now`, `■ Stop`, `▶ Run the experiment (…)`, `▶ Run to see`, `Finish ★`, `Next →`, `← Back` | icon+label: Play "Watch demo", Stop "Stop demo", FastForward "Finish now", Stop "Stop", Play "Run the experiment ({run_ms} ms)", Play "Run to see", Star "Finish", "Next" + trailing ArrowRight, ChevronLeft "Back" |
| lesson/panel.rs texts | `✓ Great! Press Next →`, `✓ Nice work!`, `✓ Done (with help)…`, `★ Lesson complete!`, `⚠ Lessons need a real engine…` | success callout with Icon::Success + the text without the symbol (`Great! Press Next →`, `Nice work!`, `Done (with help). Try again on your own later!`), card title Icon::Star + `Lesson complete!`, warning callout + `Lessons need a real engine. Start BioNet without --engine mock.` |
| lesson/hud.rs | `✓ Goal reached!` | success callout `Goal reached!` |
| lesson/celebrate.rs | `✕` close | icon button Close |
| examples.rs | `●○○` dots, `✕` | painted Dot/Ring icons + word; Close icon button |
| palette.rs | `● name` / `◆ name` | KindNeuron / KindInput icon (12 px) in the role colour (§11.7) + name |
| inspector.rs | `⇄ Flip` | icon+label Flip |
| app.rs demo caption | `▶ Demo: {caption}` | Icon::Play + `Demo: {caption}` |
| lesson/run.rs | `▶` in a toast | remove the symbol from the toast text (`Here is one answer. Press Run the experiment to see it work.`) |
| docs_panel.rs back link | `← Docs` | ChevronLeft "Docs" ghost button (`←` may stay in prose) |
Learn's scene expected texts still match after this (they do not contain the symbols: e.g. `Watch demo`, `Set the delay to 0.1 ms`, `Start lesson 1`).

### 8.2 Component icons (one per component; first-class requirement)
Every component in `components/*.bn` (21 at planning time) gets its own painted icon, designed per family, shown in: palette rows (22 px tile), canvas card headers (14 px, no tile, in the population colour), inspector header (28 px tile), docs component page title (28 px tile), gallery cards (16 px tiles, one per distinct component of the example, at most 4) and drag ghosts.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompIcon { Lif, LifCurr, PerfectIf, AdaptiveLif, Adex, Izhikevich, Qif, Hh, RateUnit, ResonateFire, SurrogateLif,
    Poisson, RegularInput, BurstInput, SingleSpike, ExpCond, ExpCondStdp, ExpCurr, ExpCurrInh, AlphaCurr, DeltaCurr,
    FallbackNeuron, FallbackInput, FallbackSynapse, FallbackOther }
pub const ALL_COMP: [CompIcon; 25] = [ /* declaration order */ ];
/// id with or without the "bionet." prefix; unknown ids -> the fallback of `kind`.
pub fn comp_icon(id: &str, kind: bionet_core::ir::Kind) -> CompIcon
/// Pure. Design box 24x24 with origin at the top-left; point (x, y) maps to rect.min + (x, y) * u, u = rect.width()/24;
/// stroke widths are multiplied by u and clamped to >= 1.0 px. `fg` = stroke/fill colour, `bg` = colour for negative
/// space (signs inside filled shapes; the tile fill, or the card header tint on the canvas).
pub fn comp_icon_shapes(icon: CompIcon, rect: Rect, fg: Color32, bg: Color32) -> Vec<Shape>
pub fn comp_tile(ui: &mut Ui, icon: CompIcon, kind: Kind, size: f32) -> Response   // tile: radius 6*size/24, fill kind_X_soft, icon kind_X, inner padding 2*size/24
```
Primitives below use design units: `C(x,y,r)` filled circle, `O(x,y,r,w)` circle stroke, `L(x1,y1,x2,y2,w)` segment, `P([pts],w)` open polyline, `F([pts])` filled convex polygon, `R(x1,y1,x2,y2,r,w)` rounded-rect stroke, `A(cx,cy,r,a0,a1,w)` arc polyline (angles in degrees, screen y down, 0° = +x, 16 segments), `H(x,y,len,dir)` filled arrowhead triangle (length len, half-width len*0.55, pointing along dir in degrees).

**Neuron family template** (kind_neuron): soma `C(7.5,12,4.2)`; dendrites `P([(4.4,9.2),(2.6,7),(1.2,6.4)],1.5)` and `P([(4.4,14.8),(2.6,17),(1.2,17.6)],1.5)`; the right half (x 12.5-23.5) holds a **trace glyph** (stroke width 1.6, round look):
| Icon | Trace glyph (right half) + badge |
|---|---|
| Lif | `P([(12.5,17),(14,14.6),(15.5,13.2),(17,12.4),(17,5),(17,18.5),(18.5,15.6),(20,14),(21.5,13),(23.5,12.4)],1.6)` (leaky exponential rise, spike, reset) |
| LifCurr | Lif trace + current badge: filled square `F([(20.5,19),(23.5,19),(23.5,22),(20.5,22)])` |
| PerfectIf | straight ramps (no leak): `P([(12.5,18),(17,10.5),(17,5),(17,18.5),(23.5,11)],1.6)` |
| AdaptiveLif | spikes with growing gaps, straight ramps: `P([(12.5,17),(13.8,12),(13.8,5),(13.8,17.5),(16.2,12),(16.2,5),(16.2,17.5),(20.2,12),(20.2,5),(20.2,17.5),(23.5,14)],1.4)` |
| Adex | same spike times as AdaptiveLif but each upstroke curls up (exponential): `P([(12.5,17),(13.2,15.8),(13.6,13.5),(13.8,5),(13.8,17.5),(15.4,16),(16,13.5),(16.2,5),(16.2,17.5),(18.8,16),(19.9,13.5),(20.2,5),(20.2,17.5),(23.5,15.5)],1.4)` + adaptation bar `L(13,21,23,21,1.4)` |
| Izhikevich | burst of three then rest: `P([(12.5,16),(13.6,12),(13.6,5),(13.9,15),(15,12),(15,5),(15.3,15),(16.4,12),(16.4,5),(16.7,16.5),(23.5,16)],1.4)` |
| Qif | parabolic approach: `P([(12.5,14),(13.5,15.2),(14.5,15.6),(15.5,15.2),(16.5,13.8),(17.3,11.5),(18,8),(18.3,5),(18.3,18.5),(19.5,17.5),(21,16.6),(23.5,16.2)],1.6)` |
| Hh | full action potential with overshoot and undershoot: `P([(12.5,15),(14.5,15),(15.5,13.5),(16.3,6),(17,4.8),(17.8,7),(18.6,16.5),(19.6,18),(21,16.4),(23.5,15.2)],1.6)` |
| RateUnit | sigmoid (no spikes): `P([(12.5,18),(15,17.6),(16.6,16.4),(17.6,14),(18.4,10.5),(19.4,8),(21,6.8),(23.5,6.4)],1.6)`; soma drawn hollow `O(7.5,12,4.2,1.6)` instead of filled |
| ResonateFire | growing oscillation then spike: `P([(12.5,13),(13.5,11.8),(14.5,13),(15.5,14.4),(16.5,12.6),(17.5,10.6),(18.5,13),(19.3,15.4),(20.3,11),(20.8,5),(20.8,18.5),(23.5,14)],1.4)` |
| SurrogateLif | Lif trace + learning badge: `A(20.5,19.5,2.6,200,470,1.3)` + `H` at the arc's end (angle 470°) length 2.2 |
| FallbackNeuron | axon `L(11.7,12,21,12,1.8)` + terminal `C(21.8,12,1.6)` |

**Input family template** (kind_input): baseline `L(1.5,19.5,22.5,19.5,1.2)`; ticks are `L(x,y_top,x,19.5,1.8)`:
| Icon | Drawing |
|---|---|
| Poisson | dice `R(1.5,3.5,12.5,14.5,2.5,1.6)` with pips `C(4.5,6.5,1.2)`, `C(7,9,1.2)`, `C(9.5,11.5,1.2)`; irregular ticks at x 15 (top 9), 16.6 (top 12), 21 (top 8) |
| RegularInput | metronome: five equal ticks at x 3, 7.5, 12, 16.5, 21, all top 7 |
| BurstInput | two groups of three: x 3, 4.8, 6.6 and 14, 15.8, 17.6, all top 7 |
| SingleSpike | one tick `L(12,4,12,19.5,2.2)` + cap `C(12,4,1.6)` |
| FallbackInput | source bar `F([(2,6),(5,6),(5,19.5),(2,19.5)])` + three ticks at x 10, 15, 20 top 9 |

**Synapse family template** (kind_synapse): stalk `L(6,1.5,6,5,1.6)`; bouton at (6,8.6) r 3.6 — **filled** `C(6,8.6,3.6)` for current synapses, **hollow** `O(6,8.6,3.6,1.6)` for conductance synapses; postsynaptic membrane `P([(1.5,15.5),(6,13.8),(10.5,15.5)],1.8)`; sign inside the bouton: plus `L(4.4,8.6,7.6,8.6,1.3)` + `L(6,7,6,10.2,1.3)` or minus `L(4.4,8.6,7.6,8.6,1.3)`, drawn in `bg` when the bouton is filled and in `fg` when hollow. Right half (x 11.5-23.5) = the kernel curve on its own baseline `L(11.5,20,23.5,20,1)`:
| Icon | Bouton / sign | Kernel curve (width 1.6) |
|---|---|---|
| ExpCond | hollow, plus | exp decay: `P([(12.5,20),(12.5,6),(14,10),(16,13.4),(18,15.6),(20,17.2),(23.5,18.6)],1.6)` |
| ExpCondStdp | hollow, plus | ExpCond curve + learning badge `A(20,6.5,2.6,200,470,1.3)` + `H` at 470° length 2.2 |
| ExpCurr | filled, plus | exp decay (as ExpCond) |
| ExpCurrInh | filled, minus | mirrored exp (inhibitory current pulls down): baseline `L(11.5,6,23.5,6,1)`, `P([(12.5,6),(12.5,19),(14,15),(16,11.6),(18,9.4),(20,7.8),(23.5,6.6)],1.6)` |
| AlphaCurr | filled, plus | alpha: `P([(12,20),(13.5,14),(15,9),(16.5,7.8),(18,9.6),(20,13.6),(23.5,18)],1.6)` |
| DeltaCurr | filled, plus | impulse `L(17.5,20,17.5,6,2.2)` + `H(17.5,6,2.4,270)` |
| FallbackSynapse | filled, plus | flat `L(12.5,13,23.5,13,1.6)` |
**FallbackOther** (kind_other): `R(3,3,21,21,4,1.6)` + `C(12,12,3)`.

Mapping (component id -> icon -> palette colour; ids carry the `bionet.` prefix in the catalog):
| Component id | Icon | Kind colour |
|---|---|---|
| lif | Lif | kind_neuron |
| lif_curr | LifCurr | kind_neuron |
| perfect_if | PerfectIf | kind_neuron |
| adaptive_lif | AdaptiveLif | kind_neuron |
| adex | Adex | kind_neuron |
| izhikevich | Izhikevich | kind_neuron |
| qif | Qif | kind_neuron |
| hh | Hh | kind_neuron |
| rate_unit | RateUnit | kind_neuron |
| resonate_fire | ResonateFire | kind_neuron |
| surrogate_lif | SurrogateLif | kind_neuron |
| poisson | Poisson | kind_input |
| regular_input | RegularInput | kind_input |
| burst_input | BurstInput | kind_input |
| single_spike | SingleSpike | kind_input |
| exp_cond | ExpCond | kind_synapse |
| exp_cond_stdp | ExpCondStdp | kind_synapse |
| exp_curr | ExpCurr | kind_synapse |
| exp_curr_inh | ExpCurrInh | kind_synapse |
| alpha_curr | AlphaCurr | kind_synapse |
| delta_curr | DeltaCurr | kind_synapse |
| any other id | Fallback{Neuron, Input, Synapse, Other} by `ComponentIr.kind` | kind colour of that kind |
The colour of an icon is always its kind colour in chrome (tiles) and the population colour on canvas headers (where the population colour is of the same hue family by §4.5). On a header the icon's `bg` is the header tint.
Tests (`icons::tests`): `comp_icons_in_box` (every `ALL_COMP` icon in rect (0,0)-(24,24): non-empty, union of visual bounding rects inside the rect expanded by 1.5); `every_library_component_has_icon` (for every component of `library::load_catalog().0`: `comp_icon(id, kind)` is not a fallback; fails when a new component file lands without an icon, which is intended: add an icon); `fallbacks_by_kind` (`comp_icon("x.unknown", Kind::Input) == FallbackInput`, same for Neuron, Synapse, other kinds -> FallbackOther); `prefix_optional` (`comp_icon("lif", ..) == comp_icon("bionet.lif", ..)`); `distinct_shapes` (no two non-fallback icons produce identical shape lists at 24 px).

---

## 9. Components (`src/widgets.rs`)

All helpers read `let t = theme::tokens(ui.ctx());` once. Sizes in points.

### 9.1 Buttons
```rust
pub enum Kind { Primary, Secondary, Danger, Ghost }
pub fn button(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str, enabled: bool) -> Response
pub fn button_small(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str, enabled: bool) -> Response   // height 26, text 13
pub fn button_trailing(ui: &mut Ui, kind: Kind, label: &str, icon: Icon, enabled: bool) -> Response       // icon after label ("Next →")
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool, selected: bool) -> Response          // 30 x 30
```
Layout: height `CONTROL_H` (30); padding x 12 (14 for Primary); icon 14 px, gap 7; label `TextStyle::Button`, Primary and Danger labels in `bold()`; radius `R_MD`. `allocate_exact_size(vec2(w, h), Sense::click())` with `w = pad + icon + gap + text + pad`. Hover/press colours animate with `ctx.animate_bool_with_time_and_easing(id, hovered, 0.12, emath::easing::cubic_out)` (reduce motion: time 0.0) and `mix(normal, hover, k)`.
| Kind | fill normal / hover / pressed | stroke | label & icon colour | disabled |
|---|---|---|---|---|
| Primary | accent / accent_hover / mix(accent, on_accent, 0.15) | none | on_accent | fill bg_active, label text_faint |
| Secondary | bg_raised / bg_hover / bg_active | 1.0 input_border (hover 1.0 accent) | text | fill bg_raised, stroke line, label text_faint |
| Danger | danger_soft / danger_soft / mix(danger_soft, danger, 0.2) | 1.0 danger (hover 2.0) | danger | as Secondary disabled |
| Ghost | transparent / bg_hover / bg_active | none | text_muted (hover text) | label text_faint |
`icon_button`: Ghost square 30x30, icon 16 px; `selected` -> fill accent_soft, icon accent. Tooltip `tip` (also `on_disabled_hover_text(tip)`). Focus ring (any button with `resp.has_focus()`): `rect_stroke(rect.expand(2.0), R_MD + 2, Stroke::new(FOCUS_W, t.accent), StrokeKind::Outside)`.
Run and Pause are Primary-shaped but coloured by §4.8 (Run: fill `success`, label/icon `t.bg_base` in Dark and HC, `#FFFFFF` in Light; Pause: fill `warning`, same label rule; hover = `mix(fill, WHITE, 0.12)` in Dark/HC, `mix(fill, BLACK, 0.10)` in Light). Where Primary (accent) is used: `Start lesson 1`, `Run the experiment`, `Run to see`, `Lock in my guess`, `Next` (when enabled), `Finish`, Save in Save-as, `Restore it`, `Save` in the unsaved prompt, problem fix buttons, gallery Open. Danger: `Yes, reset`, `Replace`, `Don't save`. Everything else Secondary or Ghost (menu-bar Flip/Tidy/Undo/Redo/Settings and docs back links are Ghost).

### 9.2 Segmented control
`pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool` (changed): track `bg_sunken`, radius R_MD, height 28, inner padding 2; segments equal width = max label width + 20; selected segment fill `bg_raised` (Dark/HC: `bg_hover`), stroke 1.0 line, label bold text; others label text_muted, hover label text. Selected-segment x animates with `animate_value_with_time(id, x, 0.18)` (RM 0). Used for: theme choice, raster window 100/500/2000 ms.

### 9.3 Tabs (side dock)
`pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, items: &[(T, Icon, &str, &str /*tip*/)]) -> bool`: row height 34; each tab = icon 14 + gap 6 + label 14 (bold when selected), padding x 10; icons always in the tab's own colour (§4.8: tab_lesson, tab_inspector, tab_docs); selected text `text` on a pill `alpha(tab colour, 40)`; unselected text_muted, hover bg_hover pill (radius R_MD); a 2 px underline in the tab colour under the selected tab (rounded ends, width = tab width − 12), its x and width animate over 0.18 s cubic_out (RM jump); 1 px `line` under the whole row. Dock: Lesson (Icon::Lesson), Inspector (Icon::Sliders), Docs (Icon::Book), tooltips unchanged from learn.

### 9.4 Cards
```rust
pub fn card<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R                // Frame fill bg_raised, stroke (1, line), radius R_LG, inner margin 12, full width
pub fn card_accent<R>(ui: &mut Ui, accent: Color32, f: impl FnOnce(&mut Ui) -> R) -> R  // same + 3 px left stripe in `accent` painted inside the left edge (radius on left corners)
pub fn card_selected<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R       // stroke (1.5, accent), plus a 3 px accent_soft outer ring
```
Replace every `egui::Frame::group(ui.style())` in bionet-app with `card` (or the variants named in §11), and every `egui::Frame::popup(ui.style())` used for overlays (HUD, notes, toasts, demo caption) with `widgets::overlay_frame(&t)` = Frame fill bg_raised, stroke (1, line) (HC 1.5 line_strong), radius R_LG, inner margin 12, shadow `popup_shadow`.

### 9.5 Chips and badges
`pub fn chip(ui: &mut Ui, icon: Option<Icon>, text: &str, fg: Color32, bg: Color32) -> Response`: height 20, radius 10, padding x 8, icon 11 px, text 12 bold. Badges: `live` = chip(success, success_soft); `rebuild` = chip(warning, warning_soft); `lesson` = chip(accent, accent_soft); tags in the gallery = chip(text_muted, bg_sunken) with 1 px line stroke. `pub fn swatch(ui: &mut Ui, c: Color32)` = 10x10 rect radius 3 (legend).

### 9.6 Section header
`pub fn section(ui: &mut Ui, text: &str)`: `ui.add_space(SP_L)`, `ui.label(theme::overline(text, &t))`, `ui.add_space(SP_XS)`. Texts are written in uppercase where used: `PARAMETERS`, `STATE`, `PORTS`, `EQUATIONS`, `LINK`, `YOUR CONTROLS` (the visible lesson text `Your controls` from learn stays as the label of the section helper call: write `section(ui, "YOUR CONTROLS")` **and** keep `ui.label("Your controls")`? No: learn's scene `hud` expects the text `Your controls`, so for that one header use `ui.label(theme::b("Your controls"))` instead of an overline. Same for `Try these:` and `GOALS` (learn expects `GOALS` uppercase: use the overline helper with text `GOALS`).

### 9.7 Inspector rows with units
`pub fn param_row(ui: &mut Ui, spec: &ParamRow) -> ParamRowOut` used inside `egui::Grid::new(..).num_columns(4).spacing([10.0, 6.0])`:
- col 1: vertical: friendly name (`docs_panel::friendly_param`, inter 13 text) and below it the parameter id (`tau_m`, Monospace 11 text_muted); hover = decl.doc.
- col 2: `DragValue` width 84, Monospace 13, right-aligned via `ui.with_layout(Layout::right_to_left(Align::Center))`, value shown with `inspector::display_scale`, 4 significant digits (`custom_formatter(|v, _| format_sig(v, 4))`; add pure `pub fn format_sig(v: f64, digits: usize) -> String` in inspector.rs: `0` -> "0"; otherwise round to `digits` significant digits and trim trailing zeros; tests: 20.0 -> "20", 0.012345 -> "0.01235" (round half away from zero on the decimal string), -59.9412 -> "-59.94", 250.0 -> "250", 1234.56 -> "1235").
- col 3: unit label inter 12 text_muted (empty unit -> nothing).
- col 4: horizontal: badge (`live` or `rebuild`, or `lesson` during a lesson for changeable params) + `icon_button(Icon::Help, "What is this?")` 22x22 that opens Docs (learn's `?` behaviour).
- locked rows (learn §15.3): DragValue disabled, hover `Locked during the lesson.`.
Inspector header for a population: a card with a 4 px left stripe in the population colour, a `comp_tile(.., 28)` left of the title, title = editable name (TextEdit singleline, bold 15), subtitle `{component name} · {N} neurons` text_muted, `Flip` secondary small button right-aligned. Then sections `PARAMETERS`, `STATE`, `PORTS` (each port: 10 px port-type colour dot (out filled, in ring) + `in i_syn · Current` text), `EQUATIONS` (Monospace 12 inside a `bg_sunken` frame radius R_MD padding 8). Projection header: stripe in link_exc or link_inh, title `{pre} → {post}`, subtitle `{synapse name} · excitatory|inhibitory` (word always present; colour is not alone).

### 9.8 Sliders
egui `Slider` with the visuals above: rail 4 px (`bg_active`), trailing fill accent, circular handle (`interact_size.y`-derived) filled bg_raised with 1.5 px accent stroke (from visuals.widgets). Value text Monospace (via `drag_value_text_style`). Lesson sliders: label row above the slider (`friendly name` link + unit), slider full width minus 70, value right with unit. Transport speed slider: `show_value(false)` + Monospace label `speed_label(..)` width 52.

### 9.9 Status marks and icons with two colours
```rust
pub enum Status { Pass, Fail, Pending, Idle, Info, Warning, Error }
pub fn status_mark(ui: &mut Ui, s: Status, now_s: f64, reduce_motion: bool) -> Response     // 16 x 16
pub fn paint_status(p: &Painter, c: Pos2, size: f32, s: Status, t: &Tokens, now_s: f64, reduce_motion: bool)
```
| Status | Drawing | Colours |
|---|---|---|
| Pass | Icon::Success | circle success, check in `t.bg_base` (Dark 8.43:1, Light 5.29:1 white-ish on #007553, HC black) |
| Fail | Icon::Error | circle danger, X in bg_base |
| Pending | Icon::Spinner rotating (phase = fract(now_s)); RM: Icon::Hourglass static | info |
| Idle | Icon::Ring | text_faint (decorative; the row text says what it is) |
| Info | Icon::Info | info |
| Warning | Icon::Warning | warning |
| Error | Icon::Error | danger + X bg_base |
Pending marks require repaint while visible: they are only shown during a capture, when the app already repaints.

### 9.10 Callouts
`pub fn callout(ui: &mut Ui, s: Status, text: &str)`: frame fill = `{success|info|warning|danger}_soft` (Pass->success, Info->info, Warning->warning, Error/Fail->danger), radius R_MD, inner margin (10, 8), status icon 16 + wrapped text 13 in `text` colour (contrast ≥ 11:1, §4.7).

### 9.11 Toasts
Keep `toasts: VecDeque<(String, f64)>` (learn tests read it). Add:
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ToastKind { Info, Success, Warning, Error }
/// Starts with "Could not", "The run did not start", "The recording failed", or contains ": " with a lowercase
/// snake_case code before it (engine error "{code}: {message}") -> Error; equals hostclient::FALLBACK_TEXT or
/// starts with "You changed a setting" -> Warning; starts with "Saved", "Fixed:", "Undid:", "Redid:" -> Success;
/// else Info.
pub fn toast_kind(text: &str) -> ToastKind
```
Drawing (replaces learn's toast Area): `egui::Area` id "toasts" at `canvas_rect.left_bottom() + vec2(16, -16)`, pivot LEFT_BOTTOM, Order::Foreground; toasts stacked upward (newest at the bottom) with 8 px gap; each: `card_accent` style in `overlay_frame` (stripe colour by kind: info/success/warning/danger), min width 240, max width 380, status icon 16 + wrapped text 14. Enter: over 0.18 s after creation, x offset −16 -> 0 and opacity 0 -> 1 with cubic_out; exit: during the last 0.3 s before expiry opacity 1 -> 0 (quad_in). Creation time = expiry − `TOAST_SECONDS` (learn's constant). RM: no offset, opacity 1 until expiry. Opacity via `ui.set_opacity(..)` (egui 0.37; if missing, multiply colours by alpha). Each visible toast extends `anim_until` to the end of its enter phase and to its expiry.
Tests (`widgets::tests`): `toast_kinds` (`"Could not save: x"` Error; `"build_failed: boom"` Error; FALLBACK_TEXT Warning; `"Saved a.bionet.json"` Success; `"Undid: Move"` Success; `"Connecting is locked during the lesson."` Info).

### 9.12 Tooltips
egui tooltips use `Frame::popup` = window_fill (bg_raised) + popup_shadow + menu radius (R_MD) with the visuals above; nothing else to do. Tooltip width 320, delay 0.4 s.

---

## 10. Top bar (responsive; `filemenu.rs::menu_bar`, `transport.rs::transport_ui`)

Both panels keep their ids and order (`Panel::top("menu")` then `Panel::top("transport")`), with explicit frames:
- menu: `.exact_size(TOPBAR_MENU_H)` (if `exact_size` is missing on `Panel` in 0.37, use `.min_size`/`.default_size` with `resizable(false)`), `.frame(Frame::new().fill(t.bg_base).inner_margin(Margin::symmetric(10, 4)))`.
- transport: `.exact_size(TOPBAR_TRANSPORT_H)`, `.frame(Frame::new().fill(t.bg_base).inner_margin(Margin::symmetric(10, 6)))`. egui draws the panel separator with `noninteractive.bg_stroke` (line).

Width mode from the panel's `ui.available_width()` (W):
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum BarMode { Wide, Medium, Narrow }
pub fn bar_mode(w: f32) -> BarMode   // w >= 1480 Wide; w >= 1180 Medium; else Narrow
```
### 10.1 Menu row
Left: logo (Icon::Neuron 20 px in accent) + `BioNet` bold 15 + (Wide/Medium) the document title text_muted 13 `— {title}` plus ` •` when dirty (`BioNet — Lesson {n}` in a lesson); then the egui `MenuBar` with File, Edit, View, Lessons, Help (unchanged items, ghost style comes from visuals). Right (right-to-left): `icon_button(Settings, "Settings")`, engine pill (§14.3), separator, `icon_button(Redo, "Redo: {label}")`, `icon_button(Undo, "Undo: {label}")`, then Flip and Tidy: Wide/Medium icon+label Ghost buttons `Flip`, `Tidy`; Narrow icon-only with the same tooltips. Use `egui::Sides::new().show(ui, left, right)` (egui 0.37 `containers::Sides`: right side is laid out first and the left side shrinks/clips); if `Sides` is missing, lay out the right cluster first in `Layout::right_to_left` inside the full row and then the left part in the remaining rect via `ui.scope_builder(UiBuilder::new().max_rect(left_rect))`.
### 10.2 Transport row
Left group (inside a container frame fill bg_raised, radius R_LG, inner margin (6, 4), stroke (1, line)):
1. `Build`: Secondary Icon::Build "Build" (Narrow: icon_button "Build / rebuild (B)").
2. Run/Pause: Icon::Play "Run" (success fill) / Icon::Pause "Pause" (warning fill) per §9.1 and §4.8, min width 96 (all modes keep the label).
3. `Step`: Secondary Icon::Step "Step" (Narrow: icon only, tip "Step (.)").
4. step count: DragValue 1..=10000 width 52, Monospace, hover `Steps per Step press`.
Middle group: Icon::Gauge 14 text_muted + speed slider (Wide 140, Medium 110, Narrow 90) + speed label Monospace width 52; separator; scrub: label `time` text_muted (Wide only) + scrub slider taking the remaining width minus the right group (min 120, max 520); while dragging, the learn text `→ t = {..} ms` next to it; `icon_button(Follow, "Follow the newest time", selected = follow)`; `icon_button(Help, "Keyboard and mouse")` (learn's `?`).
Right group (right-to-left, laid out first with `Sides`):
1. Clock: `t = {t:.1} ms` Monospace 15 text (all modes); Wide/Medium: below/beside it `step {n}` Monospace 12 text_muted (Narrow: inside the clock tooltip).
2. Realtime factor chip (Wide only): chip(text_muted, bg_sunken) `{rt:.2}× real time` when Stats exist.
3. Dirty chip when `needs_build`: Wide chip(Icon::Warning, `Network changed: will rebuild`, warning, warning_soft); Medium `Will rebuild` (tooltip the long text); Narrow icon-only chip (tooltip the long text).
4. Last error chip (when present): chip(Icon::Error, `{code}`, danger, danger_soft) with tooltip `error: {code}: {message}` (all modes; never the long message inline).
The learn status text (`ready`) moves into the engine pill (§14.3); remove it from the transport row.
Disabled transport buttons (status Disconnected/Handshaking/Failed) show `on_disabled_hover_text`: Handshaking `The engine is still starting. You can already build your network.`; Failed `The engine stopped. See the message in the top bar.`; Disconnected `No engine.`.

---

## 11. Side dock and other panels

### 11.1 Side dock (`sidedock.rs`)
- Panel frame: fill bg_base, inner margin (12, 8). Tabs via `widgets::tabs` (§9.3).
- Problems section pinned at the bottom: a 1 px line above; header row height 30: `theme::b("Problems")`, then per non-zero severity a chip with the status icon and count (Error: danger/danger_soft, Warning: warning/warning_soft, Info: info/info_soft), right: chevron icon button (tip `Show problems` / `Hide problems`). When there are no problems the header shows a Pass status icon 14 next to the title.
- Empty body: `callout(Pass, ..)` is too loud; use: `theme::b("No problems found")` + muted 13 `BioNet checks your network all the time. Try setting a link's delay to 0!` (learn texts).
- Problem card: `card_accent(severity colour)`; row: status icon 16 + `theme::b(title)` 14 wrapped; why: muted 13 wrapped; button row: fix `button_small(Primary, Wrench, label)`, `button_small(Secondary, Target, "Show me")`, `button_small(Ghost, Book, "Learn why")`. Gap between cards 8.
- Height rule (learn): keep learn's computation of the problems height, but with card height estimate 110 instead of learn's constant (`min(300, 34 + 110 n)`).

### 11.2 Lesson tab (`lesson/panel.rs`)
- Picker: heading `Lessons` (Heading), muted intro; one `card` per lesson: overline `LESSON {n}`, title bold 15, summary muted 13 (max ~3 lines: `Label::new(..).wrap()`), footer row: left a chip `Done` with Icon::Check (success/success_soft) or `{done}/{total} steps` chip (text_muted/bg_sunken); right Primary `Start` / Secondary `Play again`. Broken lesson: `card_accent(danger)` + `callout(Error, "This lesson file has a mistake: {err}")`.
- Active lesson, top: overline `LESSON {n}`, title bold 20; `About this lesson` collapsing (default closed); progress bar: track 6 px `bg_active` radius 3, fill = the tab_lesson -> warning -> success gradient of §4.8, width animated with `animate_value_with_time(id, frac, 0.3)` (RM 0), right of it Monospace 12 text_muted `{done}/{total}` (learn's monospace text kept).
- Action row (`horizontal_wrapped`): Secondary small buttons `Watch demo` (Icon::Play; while running `Stop demo` Icon::Stop), `Show finished network`, `Start over`, Ghost small `Leave lesson`; tooltips from learn.
- Mock-engine banner: `callout(Warning, "Lessons need a real engine. Start BioNet without --engine mock.")`.
- Step list as a vertical timeline: left gutter 28 px; each step node centred at x = gutter/2: Done = Pass mark 18 px; Current = 18 px ring 2 px accent with the number bold 11 accent inside and a 4 px accent_soft halo ring; Reachable = ring 1.5 px input_border with the number text_muted; Unreachable = ring text_faint, number text_faint. A 2 px vertical connector between consecutive nodes in `line` (segments above a done node in `success`). Non-current rows: title 14 (`text` if reachable, `text_faint` otherwise), clickable as in learn. Current step: `card_selected` placed right of the gutter containing title bold 15 and the step body (learn's content; replace marks and buttons per §8.1; `In this step` -> section overline `IN THIS STEP`; `Try these:` stays a bold label because the `lesson` scene expects it).
- Experiment block: Primary `Run the experiment ({run_ms} ms)`; while capturing: a progress bar (same style as above, fill `info`) with Monospace `Running… {t:.0} / {run_ms:.0} ms`, Secondary small `Finish now` (FastForward) and `Stop` (Stop); condition rows: `status_mark` + text 14 + (after evaluation) Monospace 13 text_muted ` — measured {value:.2} {unit}`.
- Result texts: Passed -> `callout(Pass, "Nice work!")` then the explanation; Failed -> `callout(Warning, "Not yet. Look at the empty circles, change something, and run again.")`; prediction verdicts `callout(Pass, "You got it!")` / `callout(Info, "Not quite, and that is how we learn.")`; checkpoint on_fail `callout(Warning, on_fail)`.
- Footer: Secondary `Back` (ChevronLeft), Primary trailing `Next` (ArrowRight) / Primary `Finish` (Star); disabled tooltip learn's.
- Lesson complete card: `card_accent(success)` with Icon::Star 16 (warning colour) + bold `Lesson complete!`, text, Primary trailing `Next lesson` (ArrowRight).

### 11.3 Goal HUD (`lesson/hud.rs`)
`overlay_frame`, width 330, at learn's position. Expanded: overline `LESSON {n} · STEP {k} OF {m}` with `icon_button(ChevronDown, "Shrink this card so it does not cover your network")` right (replaces `[Hide]`, keep the learn hover text); title bold 16; goal text 14; overline `GOALS`; rows with `status_mark`; hints as `callout(Info, "Hint {i}: {text}")`; `Need a hint?` Secondary small (Icon::Help); `Still stuck? …` muted; `Show me the answer` Secondary small; passed `callout(Pass, "Goal reached!")`. Collapsed: one row `{step title} · Goals {done}/{total}` + `icon_button(ChevronRight, "Show")` (learn's `[Show]` becomes this icon button with hover `Show`; the event is unchanged).

### 11.4 Demo caption and "What to watch" note
Both use `overlay_frame`. Caption: Icon::Play 14 accent + `Demo: {caption}` 14 + Secondary small `Stop demo`. Note: header row bold `What to watch` + `icon_button(Close, "Hide this note")`; body 14; `Try this:` bold; bullets `• {t}`.

### 11.5 Celebration (`lesson/celebrate.rs`)
Keep learn's layout and motion; restyle: backdrop black alpha 150; card `overlay_frame` with radius R_XL, width 440, inner margin 20; `LESSON COMPLETE!` title style 24 bold in `warning` (Dark #E69F00 8.04:1 on bg_raised 7.25; Light #8F5400 6.11; HC #FFB000); Icon::Star 28 above it in warning; quiz option buttons Secondary full width, feedback via `callout(Pass, "Yes! {why}")` / `callout(Warning, "Not quite. …")`; bottom buttons Primary trailing `Next lesson` (ArrowRight), Secondary `Replay`, Ghost `Back to lessons`; close `icon_button(Close, "Close")` top right. Confetti colours = `POP_INPUT ∪ POP_EXC ∪ POP_INH`. Celebration end time (slide 0.4 s, confetti 2.5 s) extends `anim_until` (RM: no motion, no extension).

### 11.6 Onboarding (`onboarding.rs`) and empty states
- Empty canvas overlay (learn texts unchanged): above the title a painted illustration 160x56: two mini population cards (36x28, radius 6, card_body fill, card_border stroke, header strips ORANGE and SKY_BLUE 4 px) joined by a link_exc bezier with an arrowhead; then `Your canvas is empty` (title style 22 bold, bench card_title), subtitle 14 bench card_sub, buttons row: Primary trailing `Start lesson 1` (ArrowRight; the visible text is exactly `Start lesson 1`), Secondary `Load demo network`, Ghost `Browse {n} examples`. The overlay sits on the bench, so it uses bench text tokens.
- Nothing selected (Inspector): card with Icon::Sliders 20 text_muted + bold `Nothing selected`, the learn sentence, then the learn bullets as rows each with a 6 px accent dot (painted) instead of `• ` (keep the sentence text after the bullet unchanged; drop the leading `• `).
- Plot empty states: §13.6. Docs home: unchanged texts, links styled as Ghost rows with Icon::ChevronRight.

### 11.7 Palette (`palette.rs`)
Frame: fill bg_base, inner margin 10. Headings `NEURONS`, `INPUTS`, `SYNAPSES`, `OTHER` as overlines in their kind colour with a 3 px kind-coloured bar (§4.8; learn used `Neurons` etc.; the visible change of case is intended). Each component row (drag source, height 30, radius R_MD, hover kind_X_soft): `comp_tile(icon, kind, 22)` (§8.2) + name 14 + right-aligned `icon_button(Help, one_sentence)` 22 px (learn's `?` -> ShowDocs). Greyed (unsupported by the practice engine or unfinished) rows: name text_faint, icon text_faint, hover keeps learn's explanation. Synapse rows: egui radio (styled by visuals) + name; note under group muted 12. Bottom: Secondary full-width `Load demo network`, Ghost full-width `Browse examples`. The whole list is inside a `ScrollArea::vertical()` (19+ components at planning time overflow at 1000 px).

### 11.8 Settings window (`settings.rs`, theme switcher) — see §16.

### 11.9 File windows and modals (`filemenu.rs`)
Inherit visuals. Buttons per §9.1 (Save/Restore Primary, Replace/Don't save Danger, Cancel Secondary). Modals (`Save your changes?`, `Pick up where you left off?`) get a frame width 380 and the title as Heading.

---

## 12. Canvas look (`canvas.rs`, `paint.rs`, `hit.rs`, `recording.rs`)

Read `let b = theme::bench(ui.ctx());` once in `canvas_ui`; `look.high_contrast` is true exactly when the theme is High contrast (§16).

### 12.1 Background and grid
Fill `b.canvas_bg`. Minor dots every 50 world units (1.5 px squares, `b.grid_minor`) when `50*zoom >= 12` (learn rule); major dots every 250 world units (2.5 px squares, `b.grid_major`) when `250*zoom >= 24`; majors replace minors at the same position. Same 20 000-dot cap.

### 12.2 Population cards
Geometry: body = `body_rect` in screen (unchanged world geometry, hit-testing and layout tests unchanged). Header strip **above** the body: `pub const HEADER_PX: f32 = 22.0;` `header = Rect::from_min_max(body_s.left_top() - vec2(0, HEADER_PX), body_s.right_top())`, drawn only when `show_label(body_s)` (width ≥ 40); card radius `r = (8.0 * zoom).clamp(3.0, 12.0)`; the card outline encloses header + body (header top corners rounded, body bottom corners rounded).
Drawing order per population (z-order as learn):
1. Shadow: `card_shadow().as_shape(card_rect, r)` when `body_s.width() >= 40` and not HC.
2. Body fill `b.card_body` (hovered: `card_body_hover`), radius r on the bottom corners (top corners r too when no header).
3. Header (when shown): fill `mix(b.card_body, pop_color, 0.30)` (HC: `card_body`), top corners rounded; 2 px top line in `pop_color`; the component icon `comp_icon_shapes(comp_icon(id, kind), 14x14 rect at x+5 vertically centred, pop_color, header tint)` (§8.2); title `{name}` bold 12.5 `b.card_title`, elided with `…` to the space left; right-aligned `N={size}` inter 11 `b.card_title`. (Elision: `LayoutJob` with `wrap = TextWrapping { max_width, max_rows: 1, break_anywhere: true, overflow_character: Some('…') }`.)
4. Border: `rect_stroke(card_rect, r, Stroke::new(1.0, b.card_border), StrokeKind::Inside)` (HC 1.5).
5. Blob LOD (zoom < 0.5): body as a pill (learn) filled `mix(b.card_body, pop_color, 0.25 + 0.75 * min(1, activity * 5))`; no header (width < 40 mostly).
6. Neurons (Dots/Circles, learn batches): idle colour `mix(b.card_body, pop_color, 0.55)`; flashing colour `lerp(idle, b.spike_flash, easing::cubic_out(level))` with `level = history.flash_level(pop, idx)` (§12.6); at Circles LOD, a neuron with `level > 0.3` also gets a glow disc radius `1.8 * r_neuron` in `alpha(pop_color, (90.0 * level) as u8)` pushed into a separate glow batch drawn before the dots. Reduce motion: always idle colour, no glow (learn rule).
7. Highlight pulse (learn §13.3): `rect_stroke(card_rect.expand(6), r + 6, width, b.highlight)`, width as learn.
8. Selection glow (selected pops): strokes outside `card_rect`: (expand 0, width 2.0, `b.selection`), (expand 3, width 4.0, alpha 90), (expand 7, width 6.0, alpha 30); the glow alpha multiplies by `ctx.animate_bool_with_time(Id(("selglow", pop.0)), selected, 0.15)` (RM 0). Hover (not selected): (expand 0, width 1.5, alpha(b.selection, 140)). HC: selection width 3.0, hover 2.5 (learn values).
9. Focused neuron ring: `b.focus`, width 2.0 (learn geometry).

### 12.3 Header hit-testing (`hit.rs`)
In `hit_test`, step 2 (bodies): a population is also hit when `show_label(body_s)` and the screen point lies in its header rect (same formula, `HEADER_PX` exported from `canvas.rs` or put in `lod.rs` as `pub const HEADER_PX`; put it in `lod.rs` to avoid a hit -> canvas dependency) -> `Hit::Pop(id)`. Ports are tested before bodies as now. Test `hit::tests::header_hits_pop`: demo pop p1 at zoom 1, the screen point 10 px above the body's top centre -> `Hit::Pop(p1)`; 30 px above -> not p1.

### 12.4 Ports
Out ports: filled circle radius `PORT_RADIUS_PX` in port-type colour with a 1.5 px `b.card_body` rim; In ports: `b.canvas_bg` fill + 2 px port-type ring. Hovered port (hit == Port): radius + 2 and a halo circle radius + 6 in `alpha(colour, 50)`. HC: an extra 1 px white rim (learn).

### 12.5 Links
- Casing: the bezier stroked first with width `w + 3` in `alpha(b.canvas_bg, 200)` (separates links from cards and each other).
- Stroke: width `w = link_width_px(..)` (+1.5 in HC, learn), colour `b.link_exc` / `b.link_inh`; hovered link (hit == Link) colour `lerp(colour, WHITE, 0.25)` and width + 1.
- End: tip point `tip = p3 - tangent * PORT_RADIUS_PX`. Excitatory: filled triangle length `8 + 1.5 w`, half-width `3 + 0.75 w`. Inhibitory: flat bar perpendicular, length `10 + w`, thickness 3, centred at `tip - tangent * 1.5`. Only when chord > 30 px (learn).
- Selected: under the casing two strokes `width + 6` alpha 60 and `width + 3` alpha 140 in `b.selection`.
- Label at Circles LOD: chip (bench chip_bg, radius 6, padding 4x2) at `cubic_point(0.5)` with inter 11 `b.card_sub`: `{conn_short} · w {weight}`.
- Problem highlight (learn): the orange underlay uses `b.highlight`.
- Link preview while dragging (learn): valid `b.link_exc` solid 2 px; invalid `b.snap_invalid` dashed + reason text in a chip (bench chip_bg) with `b.snap_invalid` text (5.0:1 on canvas); none `b.card_sub`.

### 12.6 Spike flash level (`recording.rs`)
```rust
/// 0..=1: 1 at the step of the last spike, falling linearly to 0 at FLASH_MS of simulated time; 0 if never spiked.
pub fn flash_level(&self, pop: PopId, idx: u32) -> f32
```
Test `flash_level_decays`: spike at step 10 (dt 0.1); latest 10 -> 1.0; latest 25 -> 0.5; latest 40 -> 0.0; never -> 0.0. `flashing` stays (learn tests).

### 12.7 Box select, DnD ghost
Box select: fill `alpha(b.selection, 24)`, stroke 1 px `b.selection`. DnD ghost: a card silhouette (body `BODY_MIN_SIZE*zoom`, header strip in the role colour of the dragged component's kind) at alpha 120.

---

## 13. Plots (hand-painted; `plots.rs`)

Keep the pure helpers and their tests (`row_to_neuron`, `neuron_row`, `raster_series`, `decimate_minmax`, `nearest_trace`, `RASTER_POINT_CAP`). Replace the egui_plot UI.

### 13.1 State
`BioNetApp` gains `pub plot_view: PlotView`:
```rust
#[derive(Clone, Debug, Default)]
pub struct PlotView { pub t_end: f64, pub hover_t: Option<f64> }
```
`PlotsCtx` gains `view: &'a mut PlotView`, `follow: &'a mut bool` (the transport's follow flag, so dragging a plot can turn it off), `pop_colors`, `catalog` (for v_th lookup), `bench: Bench`, `now_s: f64`.
Each frame: if `*follow` (regardless of running) `view.t_end = t_now`. Window = `*window_ms`. x range `[t_end - window, t_end]`.

### 13.2 Layout
Bottom panel (learn ids, `.resizable(true).default_size(240.0).min_size(160.0)`) frame fill bg_base inner margin (12, 8). **Panel size is never derived from content** (coordinator hotfix in plots.rs: `available_height - 24` inside the resizable panel made it shrink on every repaint): read `let area = ui.available_rect_before_wrap();` once, lay the header out in a fixed 26 px strip at its top, give the two plot cards exactly the rest (`area.height() - 26 - 8`), and finish with `ui.allocate_rect(area, Sense::hover())` so the panel's content size equals its current size. No widget inside a resizable panel (bottom plots, left palette, right dock) may request (allocate) a size computed from `ui.available_*()` plus or minus a constant (a `ScrollArea::max_height` cap like the dock's is fine, because it never grows the panel); scroll areas use `auto_shrink([false, false])` and take the available size. Header row height 26: overline `SPIKES` + legend: per population (model order) `swatch(pop_color)` + name 12 text_muted; right: `segmented(window_ms, [(100.0,"100 ms"),(500.0,"500 ms"),(2000.0,"2 s")])`. Below: two plot cards side by side, raster 55 % and voltage 45 % of the width, gap 12; each card: fill `b.plot_bg`, stroke (1, `b.plot_frame`), radius R_LG; plot area inside the card with gutters left 58, right 10, top 26 (card title row: `Raster` / `Voltage` bold 12 in `b.card_title`; the voltage title row also holds the trace legend chips), bottom 24.
Pure helpers to add (with tests, §13.8):
```rust
pub struct PlotXf { pub rect: Rect, pub x0: f64, pub x1: f64, pub y0: f64, pub y1: f64 }   // y0 at rect.bottom, y1 at rect.top
impl PlotXf { pub fn to_screen(&self, x: f64, y: f64) -> Pos2; pub fn from_screen(&self, p: Pos2) -> (f64, f64) }
pub fn nice_ticks(lo: f64, hi: f64, target: usize) -> Vec<f64>
// raw = (hi-lo)/target; step = 10^floor(log10(raw)) * m with m the smallest of {1, 2, 5, 10} such that step >= raw;
// ticks = every multiple of step in [lo, hi] (inclusive with 1e-9 tolerance); empty if hi <= lo
pub fn band_layout(offsets: &[(PopId, u32, u32)], top: f32, bottom: f32) -> Vec<(PopId, f32, f32)>  // row 0 at top
pub fn voltage_range(traces: &[(NeuronRef, Vec<[f64; 2]>)]) -> (f64, f64)
// default (-75, -45); else (min(data) - 2, max(data) + 2) snapped outward to multiples of 5, then union with the default
pub fn format_tick(v: f64, step: f64) -> String   // decimals = max(0, -floor(log10(step))) ; "-0" printed as "0"
pub fn raster_readout(t: f64, n: Option<(&str, u32)>) -> String   // "{t:.1} ms" or "{t:.1} ms · {name} #{i}"
pub fn voltage_readout(t: f64, hit: Option<(&str, u32, f64)>) -> String  // "{t:.1} ms" or "{t:.1} ms · {name} #{i} · {v:.1} mV"
```

### 13.3 Axes and grid (both plots)
Vertical gridlines at `nice_ticks(x0, x1, 6)`: 1 px `b.plot_grid`; tick labels Monospace 10.5 `b.axis_text` centred under each line (skip a label that would overlap the previous one); axis title `t (ms)` inter 11 `b.axis_text` at the bottom-right of the gutter.

### 13.4 Raster
- Bands: `band_layout` over the plot area; odd bands filled `b.plot_band_alt`; 1 px `b.plot_grid` separator between bands; label in the left gutter: population name bold 11.5 in its population colour (contrast §4.7), right-aligned 6 px from the plot, vertically centred, only if the band is ≥ 14 px tall.
- Spikes: one mesh; each spike a rect width 2.0 px, height `clamp(row_px * 0.8, 1.5, 6.0)` where `row_px = plot_height / total_rows`, colour = population colour; points = `raster_series(.., RASTER_POINT_CAP)`.
- Focused neuron: a 1 px horizontal line `alpha(b.focus, 150)` across the plot at its row; its spikes drawn as filled diamonds 7 px in `b.focus` on top.
- Click (no drag): `row_to_neuron` at the pointer row -> focus request (learn behaviour).

### 13.5 Voltage
- y range `voltage_range` over traces in the window; horizontal gridlines at `nice_ticks(y0, y1, 4)` with Monospace labels in the left gutter and axis title `V (mV)` rotated? egui cannot rotate text easily: write `mV` above the tick labels at the top-left of the gutter (inter 11 axis_text).
- Threshold line: if a trace is focused and its population has a parameter named `v_th` (read the value with the same getter the inspector uses), draw a dashed (6 on, 4 off via `paint::dashed_polyline`) 1 px line `alpha(b.highlight, 170)` with the label `threshold` inter 10 `b.highlight` at the right end above the line.
- Traces: per probed neuron (learn's traces, windowed, `decimate_minmax(xs, ys, plot width px)`), `Shape::line(points, Stroke(width, colour))`; colour = population colour; focused width 2.0 alpha 255, others width 1.2 alpha 130.
- Legend chips in the card title row (right-aligned, at most 4, then `+{k}`): `swatch(colour)` + `{pop} #{i}` 11 + Monospace 11 `{v:.1} mV` (latest value); focused chip has a 1 px `b.focus` outline. Click a chip -> focus that neuron.
- Click on the plot: `nearest_trace(.., y_tol = 2.0)` -> focus (learn).

### 13.6 Empty states
Raster: no populations -> centred muted 13 `Add a group of neurons to see its spikes here.`; populations but no spikes in the window -> `Press Run to see spikes here.` (with Icon::Play 14 before it). Voltage: no traces -> Icon::Probe 18 + learn's `Click a neuron (zoom in on a population) to probe its voltage.` (bench card_sub colour).

### 13.7 Hover crosshair, drag, double-click
- When the pointer is over either plot area: `view.hover_t = Some(t at pointer x)`; both plots draw a vertical 1 px line `alpha(b.crosshair, 140)` at `hover_t` (shared time cursor); the hovered plot also draws a horizontal line at the pointer y (raster) or a 4 px dot at the hit trace point (voltage).
- Readout chip next to the pointer (offset (12, 12), flipped to stay inside the card): bench chip_bg, 1 px plot_frame, radius 6, padding (6, 3), inter 12 `b.card_title`: raster `raster_readout(t, row_to_neuron(..).map(|n| (name, n.index)))`; voltage `voltage_readout(t, nearest trace within 4 mV -> (name, idx, value))`.
- Primary drag horizontally on a plot: `*follow = false; view.t_end -= dx / plot_width * window` (clamped to `[window, max(t_now, window)]`). Double-click on a plot: `*follow = true`.
- No repaint is requested by hovering (egui repaints on pointer movement).

### 13.8 Tests (`plots::tests`)
`nice_ticks_cases` (`(0,100,5)` -> `[0,20,40,60,80,100]`; `(-12.5,487.5,6)` -> `[0,100,200,300,400]`; `(-75,-45,4)` -> `[-75,-70,…,-45]` step 10? compute: raw 7.5 -> step 10 -> `[-70,-60,-50]`; `(5,5,4)` -> `[]`); `xf_roundtrip` (rect (0,0)-(200,100), x 0..10, y -80..-40: to_screen(5,-60) == (100,50); from_screen inverse within 1e-9); `bands` (offsets [(p1,0,100),(p2,100,300)], top 0, bottom 400 -> p1 0..100, p2 100..400); `voltage_range_cases` (no traces -> (-75,-45); a trace min -82.3 max -48 -> (-85,-45)); `readouts` (`raster_readout(123.45, Some(("E", 7)))` == `"123.5 ms · E #7"`; `voltage_readout(10.0, Some(("cells", 0, -61.24)))` == `"10.0 ms · cells #0 · -61.2 mV"`; `raster_readout(3.0, None)` == `"3.0 ms"`); `format_tick_cases` (`(0.0, 20.0)` "0", `(-0.0, 1.0)` "0", `(2.5, 0.5)` "2.5", `(100.0, 100.0)` "100").

---

## 14. Splash, engine start, engine pill (`src/splash.rs`)

### 14.1 State and rules
```rust
pub const SPLASH_MIN_S: f64 = 0.8;      // shown at least this long (no flash)
pub const SPLASH_HINT_S: f64 = 1.5;     // then the slow-start hint appears
pub const SPLASH_CONTINUE_S: f64 = 3.0; // then "Continue without waiting"
pub const SPLASH_MAX_S: f64 = 20.0;     // then it dismisses itself; the engine pill keeps showing progress
pub const SPLASH_FADE_S: f64 = 0.25;
#[derive(Clone, Debug)]
pub struct SplashState { pub start_s: Option<f64>, pub dismissed_at: Option<f64>, pub fact: usize }
impl SplashState {
    pub fn new(fact: usize) -> Self
    /// Engine "settled" = status is Ready, Built, Building or Failed.
    pub fn update(&mut self, now_s: f64, settled: bool)   // sets start_s on first call; dismisses when (settled && now-start >= MIN) or now-start >= MAX
    pub fn dismiss(&mut self, now_s: f64)
    pub fn opacity(&self, now_s: f64, reduce_motion: bool) -> f32   // 1 until dismissed; then 1 - quad_in((now-dismissed)/FADE) (RM: 0 at once)
    pub fn visible(&self, now_s: f64, reduce_motion: bool) -> bool  // opacity > 0
}
pub const FACTS: [&str; 8] = [
  "Your brain has about 86 billion neurons.",
  "A spike lasts about one thousandth of a second.",
  "Most neurons in the cortex fire only a few spikes per second.",
  "One cortical neuron can receive thousands of synaptic inputs.",
  "Spikes travel along axons at speeds from under 1 to over 100 metres per second.",
  "In 1926 Edgar Adrian showed that a stronger stimulus makes a neuron fire more often, not with bigger spikes.",
  "About one in five neurons in the cortex is inhibitory.",
  "Louis Lapicque described the integrate-and-fire idea in 1907.",
];
pub fn splash_ui(ctx: &egui::Context, s: &mut SplashState, now_s: f64, look: Look) -> bool   // true = Continue pressed
```
`BioNetApp` gains `pub splash: Option<SplashState>` (None in `new`; `startup` sets `Some(SplashState::new((unix_secs / 7) as usize % FACTS.len()))`). In `frame()`, after `pump_engine`: if Some, `update(now_s, settled)`; draw `splash_ui` as the **last** overlay (after toasts) while visible; on Continue -> `dismiss(now_s)`; when not visible any more -> `splash = None`. While visible: extend `anim_until` to `now_s + 0.1` unless reduce motion (then `request_repaint_after(250 ms)`).

### 14.2 Drawing (`egui::Area` id "splash", `Order::Debug`? no: `Order::Foreground`, fixed at screen min, sized to the screen; `ui.set_opacity(opacity)`)
- Full-screen fill `b.canvas_bg`; dot grid every 28 px, 1 px `b.grid_minor`.
- Centre c = screen centre − (0, 60): logo halo: 4 circles radius 60 + 10k filled `alpha(t.accent, (14 − 3k) * pulse)` with `pulse = 0.7 + 0.3 * sin(2π · 0.35 · now)` (RM: pulse 1.0); disc radius 52 fill `mix(b.canvas_bg, t.accent, 0.18)`, ring 3 px accent; Icon::Neuron 64 px accent inside.
- `BioNet` bold 40 `b.card_title` at c + (0, 96); `A simulator for learning how real neurons work.` inter 15 `b.card_sub` at c + (0, 132).
- Membrane-trace strip 360 x 64 centred at c + (0, 196): a LIF sawtooth: per 1.1 s cycle, v rises `1 - exp(-τ/0.35)` from rest (bottom) to threshold (a dashed line at 25 % from the top in `alpha(b.highlight, 150)`), then a vertical spike to the top and a drop below rest; scrolled left at 120 px/s (x offset = now·120 mod period width); stroke 2 px accent; RM: static (offset 0).
- Status: `Starting the simulation engine…` 14 `b.card_title` at c + (0, 250) with a Spinner 14 info before it (RM Hourglass). After `SPLASH_HINT_S`: `The first start can take up to a minute while Julia gets ready.` 13 `b.card_sub` below. After `SPLASH_CONTINUE_S`: Secondary button `Continue without waiting`.
- Bottom (screen bottom − 48): `Did you know? {FACTS[fact]}` 14 `b.card_sub`, wrapped to max width 520, centred.
- The splash uses bench tokens in every theme (it is on the bench), so it is the same in Dark and Light.

### 14.3 Engine pill (menu row, right cluster)
`pub fn engine_pill(ui: &mut Ui, status: &EngineStatus, engine_name: Option<&str>, now_s: f64, look: Look)`: chip height 22, radius 11, padding x 9, text 12 bold:
| State | Icon | Text | fg / bg | Tooltip |
|---|---|---|---|---|
| Handshaking | Spinner (RM Hourglass) | `Starting engine…` | info / info_soft | `The simulation engine is starting. The first start can take up to a minute.` |
| Building | Spinner | `Building…` | info / info_soft | `Preparing your network for the engine.` |
| Ready/Built, engine starts with "julia" (case-insensitive) or any other name except below | Dot | `Julia engine` (or the engine name when it does not start with "julia") | success / success_soft | `Engine: {name}` |
| Ready/Built, `bionet-ref` | Dot | `Practice engine` | warning / warning_soft | `hostclient::FALLBACK_TEXT` |
| Ready/Built, `mock` | Dot | `Mock engine` | text_muted / bg_sunken | `Test engine with made-up neurons. Lessons need a real engine.` |
| Failed(msg) | Error | `Engine stopped` | danger / danger_soft | `{msg}` |
| Disconnected | Ring | `No engine` | text_muted / bg_sunken | `No engine.` |
Spinner phase uses `now_s`; the app already repaints while Handshaking/Building.

---

## 15. Empty states (summary)
| Place | Content |
|---|---|
| Canvas, no populations, no lesson | §11.6 illustration + learn texts + buttons |
| Inspector, nothing selected | §11.6 |
| Problems, none | §11.1 |
| Raster / voltage | §13.6 |
| Lessons, none embedded | muted `No lessons found.` |
| Gallery, none | `No examples yet.` (learn) centred with Icon::Book 24 |
| Docs component without references | the section is omitted (learn) |

---

## 16. Settings and theme switcher (`settings.rs`)

`Settings` gains `pub theme: ThemeChoice` (`#[serde(default)]` via the struct-level default). `high_contrast: bool` stays for file compatibility.
```rust
impl Settings {
    /// learn's clamps, then migration: if high_contrast && theme == Dark -> theme = HighContrast;
    /// then high_contrast = (theme == HighContrast).
    pub fn sanitized(self) -> Self
    pub fn look(&self) -> Look   // reduce_motion as before; high_contrast = theme == HighContrast
}
```
Settings window (`egui::Window::new("Settings")`, `.fixed_size([420.0, 0.0])`, not resizable, not collapsible, title Heading):
- overline `APPEARANCE`; label `Theme`; `segmented(&mut s.theme, [(Dark,"Dark"),(Light,"Light"),(System,"System"),(HighContrast,"High contrast")])`; under it muted 12: `System follows your computer's light or dark setting.`
- `Text size` row (learn slider unchanged).
- `Reduce motion (no spike flashes, no confetti, no sliding)` checkbox (learn text).
- Remove learn's `High contrast (brighter text and outlines)` checkbox (now a theme). The `settings` scene expects `High contrast`: the segment label provides it.
- overline `SAVING`; autosave checkbox (learn text).
- overline `PROGRESS`; Danger button `Reset lesson progress…` and learn's inline confirm (Danger `Yes, reset`, Secondary `Cancel`).
- Any change sets `out.changed` (app re-applies and writes settings, learn behaviour).
Tests (`settings::tests`, keep learn's): `theme_default_dark` (`{}` -> theme Dark); `migrates_high_contrast` (`{"high_contrast": true}` sanitized -> HighContrast and high_contrast true); `theme_json_names` (`{"theme":"light"}` -> Light; `{"theme":"high_contrast"}` -> HighContrast; serialize System -> `"system"`); `look_follows_theme`.

---

## 17. Animations (`src/anim.rs`; exact durations and easing)

```rust
pub use egui::emath::easing;
pub const HOVER_S: f32 = 0.12; pub const TAB_S: f32 = 0.18; pub const SEGMENT_S: f32 = 0.18; pub const SELECT_GLOW_S: f32 = 0.15;
pub const PROGRESS_S: f32 = 0.30; pub const TOAST_IN_S: f64 = 0.18; pub const TOAST_OUT_S: f64 = 0.30;
pub fn dur(d: f32, reduce_motion: bool) -> f32 { if reduce_motion { 0.0 } else { d } }
/// Normalised progress of a time-boxed animation, clamped to [0, 1].
pub fn progress(now_s: f64, start_s: f64, dur_s: f64) -> f32
/// Keeps the latest end time of all running custom animations.
#[derive(Clone, Copy, Debug, Default)] pub struct AnimUntil(pub f64);
impl AnimUntil { pub fn extend(&mut self, end_s: f64); pub fn active(&self, now_s: f64) -> bool /* now_s < self.0 */ }
pub fn toast_phase(now_s: f64, expires_s: f64, total_s: f64, reduce_motion: bool) -> (f32 /*x offset px*/, f32 /*opacity*/)
```
| Animation | Duration | Easing | Mechanism | Reduce motion |
|---|---|---|---|---|
| Button / icon-button hover and press tint | 0.12 s | cubic_out | `animate_bool_with_time_and_easing` (egui repaints only while moving) | instant |
| Tab underline slide, segmented selection | 0.18 s | cubic_out | `animate_value_with_time` | instant |
| Card selection glow fade-in/out | 0.15 s | linear | `animate_bool_with_time` | instant |
| Lesson progress bar fill | 0.30 s | linear (egui) | `animate_value_with_time` | instant |
| Toast enter | 0.18 s | cubic_out, x −16 -> 0, opacity 0 -> 1 | custom, `AnimUntil` | no motion, opacity 1 |
| Toast exit | last 0.30 s | quad_in opacity 1 -> 0 | custom, `AnimUntil` to expiry | instant removal at expiry |
| Tidy | 0.30 s | cubic out (learn `TidyAnim`) | learn (already repaints while running) | jump (learn) |
| Spike flash | FLASH_MS simulated (3 ms) | cubic_out on level | follows sim time; repaint comes from `running` | off |
| Problem "Show me" pulse | 2.5 s, 1 Hz sine | sine | learn (`highlight` keeps repainting) | steady 3 px |
| Splash logo pulse | 0.35 Hz sine, while visible | sine | `AnimUntil` per frame | static |
| Splash trace scroll | 120 px/s | linear | same | static |
| Splash fade-out | 0.25 s | quad_in | `AnimUntil` | instant |
| Spinner | 1 rev/s | linear | shown only while Handshaking/Building/capturing (already repainting) | Hourglass |
| Celebration slide + confetti | 0.4 s / 2.5 s | ease-out (learn) | `AnimUntil` | none (learn) |
| egui internals (collapsing, windows fade-in) | 0.15 s | egui | `style.animation_time` | 0.0 |
Repaint rule in `frame()` (replace learn's `animating` expression): `let anim_active = self.anim_until.active(self.now_s); if self.transport.running || anim_active || lesson demo/capture/celebration (learn) || self.tidy_anim.is_some() || self.highlight.is_some() || matches!(status, Handshaking | Building{..}) { ctx.request_repaint() }`; toasts keep `request_repaint_after` for their expiry. Nothing else may call `request_repaint()` unconditionally.
Tests (`anim::tests`): `progress_clamps`; `cubic_out_mid` (`easing::cubic_out(0.5) == 0.875`); `toast_phases` (total 4 s, expires at 10: now 6.0 -> (−16, 0); now 6.09 -> x ≈ −16·(1−cubic_out(0.5)) = −2.0, opacity 0.875; now 8.0 -> (0, 1); now 9.85 -> opacity 1 − quad_in(0.5) = 0.75; RM now 6.0 -> (0, 1)); `anim_until_extend` (extend 3 then 2 -> 3; active(2.9) true, active(3.0) false); `splash_rules` (start 0, not settled at 0.5 -> visible; settled at 0.5 -> still visible (min 0.8); settled at 0.9 -> dismissed at 0.9, opacity at 1.025 = 1 − quad_in(0.5) = 0.75, at 1.2 -> 0, invisible; never settled -> dismissed at 20.0; RM opacity 0 right after dismissal).

---

## 18. Examples gallery (`examples.rs`; F1, F2)

### 18.1 Modal
`gallery_window(ctx, open, examples) -> Option<usize>` keeps its signature but draws `egui::Modal::new(<id>)` (learn used `egui::Modal` for the unsaved prompt; reuse its id style) with `.backdrop_color(Color32::from_black_alpha(150))` if that builder exists (else the Modal default backdrop) and `.frame(Frame::new().fill(t.bg_raised).stroke(window_stroke).corner_radius(R_LG).inner_margin(20).shadow(window_shadow))`. Content width fixed: `ui.set_width(GALLERY_W)` with `pub const GALLERY_W: f32 = 744.0;` (2 cards + gap). Header row: Heading `Examples` + right `icon_button(Close, "Close")`; muted intro (learn text); then a `ScrollArea::vertical().max_height(screen.height() * 0.75 - 120)` with the card grid. Close on: close button, Escape, click on the backdrop (`modal_response.should_close()`), or Open. If `egui::Modal` is unavailable, use a full-screen `Area` (Order::Foreground) painting the backdrop and a centred `Area` with the frame; record under Deviations.
### 18.2 Cards (fixed size, explicit rects)
`pub const CARD_W: f32 = 366.0; pub const CARD_H: f32 = 176.0; pub const CARD_GAP: f32 = 12.0;` columns = `max(1, floor((GALLERY_W + CARD_GAP) / (CARD_W + CARD_GAP)))` = 2. For card i: `(col, row) = (i % cols, i / cols)`; rect from the scroll content origin; allocate the whole grid height first with `ui.allocate_space(vec2(GALLERY_W, rows * (CARD_H + CARD_GAP) - CARD_GAP))`, then draw each card in `ui.scope_builder(UiBuilder::new().max_rect(card_rect).layout(Layout::top_down(Align::Min)))` (egui 0.37; if `scope_builder` is missing use `ui.allocate_new_ui(UiBuilder::new().max_rect(..), ..)` or `ui.child_ui`).
Card content (fill bg_raised... the modal is already bg_raised, so cards use `bg_base` in Light and `bg_sunken` in Dark/HC; stroke (1, line), radius R_LG, inner margin 14):
0. A 4 px top stripe in the kind colour of the example's first population (§4.8) and, top-right, up to 4 `comp_tile(.., 16)` for the distinct components of the example (populations then synapses, document order).
1. Title bold 15, one line, elided with `…` (LayoutJob wrap max_rows 1), width reduced by the tiles.
2. One-liner 13 text_muted, at most 2 lines, elided (max_rows 2).
3. Difficulty row: three 8 px painted dots (filled `t.accent` for d, rings `t.input_border` for the rest) + 12 text `Easy` / `Medium` / `Hard`.
4. Tags: chips (§9.5) in a horizontal-wrapping row limited to the card's inner width (a `ui.horizontal_wrapped` **inside the fixed-width card ui**, so it has width), at most 2 rows (stop adding chips when the next would start a third row; then a `+{k}` chip).
5. Open: Primary `Open` (or disabled with the learn hover) positioned at the card's bottom-right: `ui.put(Rect::from_min_size(card.right_bottom() - vec2(14 + w, 14 + 30), vec2(w, 30)), ..)` with `w` = measured button width.
Gallery is a modal: while open, keyboard shortcuts are not collected (`collect_shortcuts` already returns [] when egui wants keyboard input; additionally skip shortcuts when `show_gallery`).

---

## 19. Screenshot harness and tests (`headless.rs`, `shot.rs`, `glyph.rs`)

### 19.1 Headless changes
- `Headless::with_engine` no longer calls `ctx.set_theme`; the app's first frame applies settings (learn's `apply_settings_pending`).
- `pub fn themed(mut self, choice: ThemeChoice) -> Self { self.app.settings.theme = choice; self.app.apply_settings_pending = true; self }`.
- New fields: `pub last_repaint_delay: std::time::Duration` (from `out.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.repaint_delay).unwrap_or(Duration::MAX)`).
- `pub fn settle(&mut self, min: usize, max: usize)`: run `min` frames, then frames until `last_repaint_delay > Duration::from_millis(500)` or `max` frames in total.
- `pub fn hover(&mut self, p: Pos2)`: one frame with `Event::PointerMoved(p)`.
- `pub fn set_width(&mut self, w: f32)`: `screen = Rect::from_min_size(pos2(0,0), vec2(w, 1000))`.
- A test-only engine for splash scenes: `pub struct SilentEngine;` (`EngineClient`: `send` ignores, `try_recv` None, `wants_hello` true) and `Headless::silent()`.

### 19.2 Scenes
`SHOTS` becomes 21 names (learn's 13 + 8 new):
```rust
pub const SHOTS: [&str; 21] = ["empty", "lesson", "hud", "experiment", "problems", "docs", "concept", "celebration", "settings",
  "gallery", "save_prompt", "tidy", "high_contrast", "splash", "engine_starting", "canvas_close", "plots", "inspector",
  "toasts", "topbar_narrow", "lesson_picker"];
pub fn build_scene(name: &str) -> Result<Headless, String> { build_scene_themed(name, ThemeChoice::Dark) }
pub fn build_scene_themed(name: &str, theme: ThemeChoice) -> Result<Headless, String>
```
Every scene: construct, `.themed(theme)`, `frames(5)`, setup (learn's for the old ones), then `settle(10, 60)` instead of learn's `frames(4)` (fixes F1 capture timing). New setups:
| Name | Engine | Setup | Expected texts |
|---|---|---|---|
| splash | silent | `app.splash = Some(SplashState::new(5))`, settle(10,60) then 120 more frames (2 s: hint visible) | `BioNet`, `A simulator for learning how real neurons work.`, `Starting the simulation engine`, `The first start can take up to a minute`, `Did you know?` |
| engine_starting | silent | splash Some, frames(200) (3.3 s), then `app.splash.as_mut().unwrap().dismiss(now)`, settle | `Starting engine`, `Your canvas is empty` |
| canvas_close | mock | `load_demo()`, `transport.speed_slider = 0.75`, run 40 frames (`run_transport(Run)` then frames), Pause, select p2, set view zoom 3.0 centred on p2 (`view.zoom_at(..)` or `ViewTransform` math), focus neuron p2#0 | `E` (population name of p2 in the demo; use the merged demo name) |
| plots | mock | `load_demo()`, focus p2#0 (probe), Run for 120 frames, Pause, `hover` at the centre of the voltage plot area | ` ms · ` (readout), `threshold`, `mV` |
| inspector | mock | `load_demo()`, select p2, `dock_tab = Inspector` | `PARAMETERS`, `live`, `mV` |
| toasts | mock | `load_demo()`, `toast("Saved demo.bionet.json")`, `toast("Could not open: missing file")`, `toast(FALLBACK_TEXT)` | `Saved demo.bionet.json`, `Could not open`, `practice engine` |
| topbar_narrow | mock | `set_width(1024)`, `load_demo()`, set a structural change so `needs_build` (e.g. change p2 size) | `Run` |
| lesson_picker | ref | `dock_tab = Lesson` | `Lessons`, `Lesson 1`, `Start` |
`expected_texts` keeps learn's lists, with these changes: `settings` adds `Theme`, `Dark`, `Light`, `System`. The `high_contrast` scene now sets `settings.theme = HighContrast` (instead of the bool) and renders the same in both theme runs.
`theme_texts(name, theme)` adds nothing for Light (texts are theme-independent).

### 19.3 CLI and outputs
`main.rs` adds `--theme dark|light|both` (default `dark`, i.e. learn's flat output) and `--contact-sheet`.
- `--theme both`: writes `<out_dir>/dark/<name>.png` and `<out_dir>/light/<name>.png`.
- `--contact-sheet`: also writes `<out_dir>/contact-<theme>.png`: tiles of every scene downscaled ×0.25 (box filter, 400x250 each), 4 columns, 8 px gap, background `#000000`; pure `pub fn downscale(img: &Image, k: usize) -> Image` and `pub fn contact_sheet(imgs: &[Image], cols: usize, gap: usize) -> Image` in shot.rs.
- Exit code 0 only if every scene of every requested theme built, had its texts and was written.
**Before/after:** step 2 adds only the theme flag (mapping `light` to `ctx.set_theme(egui::Theme::Light)` at that point because the theme module does not exist yet) and captures `dist/shots/before/{dark,light}/` from main's look; the final step captures `dist/shots/after/{dark,light}/` + contact sheets. Scenes that do not exist in "before" (new ones) are simply missing there.

### 19.4 Tests
`theme::tests` (feature-independent):
- `tokens_exact`: every field of `Tokens::DARK`, `LIGHT`, `HIGH_CONTRAST`, `Bench::DARK`, `Bench::HIGH_CONTRAST` equals the hex in §4.2/§4.3 (write the expected tables as arrays of `(name, Color32)` pairs built from a `fn fields(&Tokens) -> Vec<(&'static str, Color32)>` helper that the test and the debug print share).
- `text_contrast`: for each theme, every chrome pair of the §4.7 table (all rows above the bench rows, including kind_X, tab_X, kind_X_soft and status soft pairs; built from token names) has `contrast_ratio >= 4.5`; Run/Pause labels (Dark/HC: bg_base on success/warning; Light: #FFFFFF on success/warning) ≥ 4.5; bench text pairs ≥ 4.5; population colours on `plot_bg` ≥ 4.5; card title on each header tint ≥ 4.5. On failure print the full table.
- `nontext_contrast`: input_border vs bg_base/bg_raised/bg_sunken ≥ 3.0; accent vs bg_base ≥ 3.0; every population colour, selection, focus, link_exc, link_inh, snap_invalid vs canvas_bg and card_body ≥ 3.0 (both benches).
- `cvd_palette`: `min_pairwise_delta_e(POP palette, v) >= 15.0` for every `Vision`; link_exc/link_inh ≥ 15.0 for every vision and both benches; print the minima.
- `resolve_system` (System+Some(Light) -> Light; System+None -> Dark; System+Some(Dark) -> Dark; HighContrast -> HighContrast).
- `fonts_vendored`: `include_bytes!` sizes > 300_000 for both faces; `include_str!("../assets/fonts/OFL-Inter.txt")` contains `SIL Open Font License`.
`contrast::tests`: the reference values of §4.6.
`glyph` (`#[cfg(test)] mod glyph`, feature-independent part + headless part under `feature = "mock"`):
- `pub fn string_literals(src: &str) -> Vec<String>`: a small lexer over Rust source: skips `//` line comments and `/* */` block comments, char literals (`'x'`, `'\u{..}'`), lifetimes; handles `"…"` with escapes (`\n \t \\ \" \' \0 \u{XXXX}` decoded) and raw strings `r"…"`, `r#"…"#`. Tests: `lexer_basics` (`let a = "x\u{2192}y"; // "no"` -> `["x→y"]`; raw string `r#"a"b"#` -> `[a"b]`; `'"'` is not a string start).
- `no_forbidden_symbols`: walk `concat!(env!("CARGO_MANIFEST_DIR"), "/src")` recursively (std::fs), every `.rs` file except `glyph.rs` and `icons.rs`, every literal: no char of the forbidden set (§8.1). Failure message lists `file: literal`.
- `all_text_covered`: `let ctx = egui::Context::default(); theme::install_fonts(&ctx); let _ = ctx.run_ui(Default::default(), |_| {});` then for every char (non-control) in: all string literals of the source walk, all `embedded::lesson_sources()` texts, all `concepts::CONCEPTS` titles and bodies, all `splash::FACTS`: `ctx.fonts_mut(|f| f.has_glyph(&FontId::proportional(14.0), c) && f.has_glyph(&FontId::new(14.0, theme::bold()), c))`. Failure lists the missing chars with their code points and where they occur.
- `scenes_text_covered` (mock): for every scene (Dark): for every `Shape::Text` (walk nested `Shape::Vec`), for every section of `galley.job.sections`, every char in `job.text[section.byte_range]` has a glyph in `section.format.font_id` (via `h.ctx.fonts_mut`). This catches glyphs emitted by egui's own widgets too (e.g. a submenu arrow); if one is found, replace that widget usage with a painted alternative and record it.
`shot::tests` (mock):
- `all_scenes` (learn's, now over the 21 names, Dark) and `all_scenes_light` (same over Light): build, expected texts, `differs_enough`, write PNGs to `temp_dir()/bionet-ui-shots/{theme}/`.
- `theme_pixels_present`: for scenes `empty`, `problems`, `inspector`, `plots`, `lesson`: in both themes at least 2 % of pixels equal `Bench::DARK.canvas_bg` exactly, and at least 2 % equal the theme's `bg_base` exactly (Dark `#12161F`, Light `#F4F6FA`); for `high_contrast` at least 2 % equal `#000000` and none of the Dark `bg_base`. (Compare un-premultiplied RGB of opaque pixels.)
- `opaque_rect_exact` (rasterizer, no egui): a red full-image quad then an opaque gray `#1A202C` quad (10..20 square) -> pixel (15,15) is exactly `[0x1A,0x20,0x2C,255]` (shows the rasterizer does not create translucency).
- `gallery_is_opaque_modal`: scene `gallery` in both themes: the pixel 40 px right of the modal's left edge and 20 px below its top (find the modal rect: the layer of the modal's `Area` via `h.ctx.memory(|m| m.area_rect(id))` with the modal's area id; if not obtainable, use the centred rect of width `GALLERY_W + 40` at the screen centre's x and the first row whose pixels equal `bg_raised`) equals `tokens.bg_raised`; the pixel at (10, 500) (canvas/left panel behind the backdrop) is darker than without the gallery (luminance of the same pixel in scene `empty` × 0.7 or less).
- `gallery_cards_layout`: in scene `gallery`, collect text shapes: every text whose string is a tag of some example has a galley height ≤ 1.5 × its font size (no vertical wrapping); every `Open` text lies in the right half of the screen-space rect of the card it belongs to (cards are found as the rects in `shot::card_rects(h)` = the shapes of type `Shape::Rect` with size `(CARD_W, CARD_H)` ±1 px). With zero embedded examples the test passes and prints `no examples embedded`.
- `topbar_fits`: for widths 1600, 1280, 1024: scene `topbar_narrow` setup at that width; collect text shapes whose visual rect lies within `y < TOPBAR_MENU_H + TOPBAR_TRANSPORT_H + 4`: every rect is inside `[0, width]` in x, and no two such text rects intersect (shrink each by 0.5 px before testing). Also `bar_mode` values (1600 Wide, 1280 Medium, 1024 Narrow, 1480 Wide, 1179.9 Narrow).
- `idle_requests_no_repaint`: `Headless::new()`, frames(5), `load_demo()`, frames(120) -> `last_repaint_delay > Duration::from_secs(1)`; after a toast, `last_repaint_delay` is finite and ≤ `TOAST_SECONDS`; 6 s later frames(10) -> again > 1 s.
- `running_requests_repaint`: after `run_transport(Run)` + frames(3): `last_repaint_delay == Duration::ZERO`.
- `reduce_motion_no_anim`: settings.reduce_motion = true, toast pushed, frames(2): `anim_until` not beyond now + toast expiry handled only by `request_repaint_after` (assert `!app.anim_until.active(now + 0.01)`).
- `panel_sizes_stable`: scene `plots` (both themes): record `app.canvas_rect` and the bottom panel height (`app.canvas_rect.bottom()` to screen bottom) after `settle`, run 60 more frames (paused), both unchanged (±0.5 px); same for scene `empty`.
- `contact_sheet_size`: 21 images 1600x1000, k 4, 4 columns, gap 8 -> 4*400+3*8 = 1624 wide, 6 rows -> 6*250+5*8 = 1540 high.
Keep learn's `crc_vectors`, `png_layout`, `raster_triangle`.

---

## 20. Ordered steps (each ends with its verification)

Batch the edits of a step, run its checks once, fix everything from that run, rerun only what failed.

1. **Lane copy and reading.** Create `/mnt/c/code/BioNet-ui` (§0.1). Read `docs/plans/learn.md` §10.3, §12.4, §13.5, §15, §17; `crates/bionet-app/README-lane.md`; `src/{app,canvas,plots,transport,filemenu,sidedock,settings,shot,headless,examples,palette,onboarding,inspector,colors,hit,recording,paint,main}.rs`, `src/lesson/{panel,hud,celebrate}.rs`. Look at `/mnt/c/code/BioNet/.scratch/screenshots/shots-win/{empty,gallery}.png`. Check: V1 on the untouched copy must pass; V2 with filter `shot::` must pass (if not, stop and tell the coordinator).
2. **Harness theme flag + before shots** (§19.3 "before" part only: `--theme dark|light|both` via `ctx.set_theme`, `--contact-sheet`, `downscale`, `contact_sheet`, `Headless::settle` used by scenes). Check: V1; V2 `shot::`; V5 with `<tag> = before` (13 scenes × 2 themes + 2 sheets).
3. **contrast.rs + theme tokens** (§4, §6 constants; `Tokens`, `Bench`, `ThemeChoice`, `resolve`, `population_colors` in colors.rs). Check: V2 `contrast:: theme:: colors::`.
4. **Fonts** (§5: vendor Inter, Cargo egui feature, `font_definitions`, `install_fonts`, text helpers) + `glyph.rs` lexer and `all_text_covered` (expect failures listing forbidden/uncovered chars: that list is your to-do for step 6/8). Check: V1; V2 `theme::tests::fonts glyph::tests::lexer` (other glyph tests may still fail until step 8).
5. **Visuals mapping + settings** (§7, §16; `apply_to_ctx` rewritten; System re-apply; headless/main no longer force Dark; `themed()`). Check: V1; V2 `settings:: theme::`.
6. **icons.rs, widgets.rs, anim.rs** (§8, §9, §17). Check: V2 `icons:: widgets:: anim::`.
7. **Top bar** (§10, engine pill §14.3) + `topbar_narrow` scene + `topbar_fits`. Check: V1; V2 `shot::tests::topbar_fits`.
7b. **Component icons** (§8.2: `CompIcon`, `comp_icon`, `comp_icon_shapes`, `comp_tile`) wired into palette, canvas header, inspector, docs, gallery. Check: V2 `icons::`.
8. **Side dock, lesson UI, HUD, celebration, onboarding, palette, docs, file windows, settings window, toasts, gallery modal and cards** (§11, §18, §9.11) and the glyph replacements of §8.1. Check: V1; V2 `glyph:: shot:: lesson:: settings:: widgets::` (all glyph tests must pass now); V3.
9. **Canvas** (§12 incl. `HEADER_PX` hit test, `flash_level`). Check: V2 `hit:: recording:: canvas paint:: colors::` and `shot::tests::all_scenes`.
10. **Plots** (§13) and removal of `egui_plot` (§0.3). Check: V1; V2 `plots:: shot::`; V3.
11. **Splash** (§14) + scenes `splash`, `engine_starting`. Check: V2 `anim:: splash shot::`.
12. **Repaint audit** (§17 rule; grep `request_repaint` in bionet-app and justify each call against the table) + `idle_requests_no_repaint`, `running_requests_repaint`, `reduce_motion_no_anim`. Check: V2 `shot::`.
13. **Finish.** V4 (clippy -D warnings + full workspace suite); V5 with `<tag> = after` (21 scenes × 2 themes + 2 contact sheets); look at both contact sheets yourself (Read the PNGs) and fix anything visibly broken (overlaps, clipped text, boxes); append NEEDS (§22); write Deviations; walk §21.

---

## 21. Definition of done
- [ ] Only owned paths changed (§0.2); no crates.io dependency added; egui features include `monochrome_emoji_fonts`; `egui_plot` removed (or a Deviation says why not).
- [ ] `assets/fonts/` holds the two Inter TTFs and `OFL-Inter.txt` with the sha256 of §3; README-lane mentions the licence.
- [ ] V1, V3 pass; V4 clippy clean and the workspace suite green.
- [ ] Every test named in this plan exists and passes, including `tokens_exact`, `comp_icons_in_box`, `every_library_component_has_icon`, `panel_sizes_stable`, `text_contrast`, `nontext_contrast`, `cvd_palette`, `no_forbidden_symbols`, `all_text_covered`, `scenes_text_covered`, `all_scenes`, `all_scenes_light`, `theme_pixels_present`, `gallery_is_opaque_modal`, `gallery_cards_layout`, `topbar_fits`, `idle_requests_no_repaint`, and every learn test still passes.
- [ ] F1-F5 (§1) fixed; their checks pass; the `after` gallery PNG shows an opaque centred modal with two columns of intact cards.
- [ ] `dist/shots/before/{dark,light}/` and `dist/shots/after/{dark,light}/` exist with `contact-dark.png` / `contact-light.png` in `after/`.
- [ ] Every library component shows its own painted icon in the palette, canvas headers, inspector, docs and gallery; colour is used per §4.8 (kinds, headers, tabs, buttons, lesson progress).
- [ ] No symbol glyph in chrome; every colour cue has a shape or text partner (kind icons, arrow vs bar, status icons, `excitatory|inhibitory` word, band labels, Easy/Medium/Hard).
- [ ] Reduce motion: no flashes, no slides, no confetti, no pulsing; idle app requests no repaint.
- [ ] Final report: tests per module, contact-sheet paths, contrast/CVD minima printed by the tests, deviations.

---

## 22. `docs/NEEDS.md` entries (append)
```
## Lane ui
UI1 (lesson): UiTask::describe() texts contain the symbols ▶ and ⏸ ("Press ▶ Run", "Press ⏸ Pause"). They render through egui's emoji faces (enabled by lane ui), but the rest of the UI uses painted icons. Consider plain words ("Press Run") in a later lesson-crate change.
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).
```

---

## 23. Pitfalls
- **egui 0.37 APIs**: verified on dn1: `Visuals` fields of §7 exist (`weak_text_color`, `text_edit_bg_color`, `window_highlight_topmost`, `slider_trailing_fill`, `handle_shape`, `disabled_alpha`); `Shadow { offset: [i8;2], blur: u8, spread: u8, color }`; `Shadow::as_shape(rect, radius)`; `ctx.set_fonts`, `ctx.system_theme()`, `ctx.set_visuals_of`, `ctx.set_theme`, `ViewportCommand::SetTheme(SystemTheme)`; `ctx.animate_bool_with_time_and_easing`, `animate_value_with_time`; `emath::easing::{cubic_out, quadratic_in, ..}` (the quad functions are named `quadratic_in`/`quadratic_out`); `FontsView::has_glyph(&mut self, &FontId, char)` via `ctx.fonts_mut`; `FontData::from_static`; `FullOutput.viewport_output[..].repaint_delay`. Unverified (fallbacks given in place): `Panel::exact_size`, `egui::Sides`, `Modal::backdrop_color`, `ui.scope_builder`, `ui.set_opacity`, `ScrollAnimation::none`. When unsure, grep `~/.cargo/registry/src/*/egui-0.37.0/src` on dn1.
- **Fonts must be installed before the first `run_ui` text layout** in tests that query glyphs; `ctx.fonts_mut` panics before the first `run_ui`.
- **`set_fonts` is expensive**: install once per context (guard flag); theme switches only change visuals.
- **Bold is a family, not a style**: `RichText::strong()` is only a colour. Use `theme::b`.
- **Windows and modals fade in**: never capture or assert pixels before `settle` (F1).
- **`horizontal_wrapped` needs width**: never put it inside an `egui::Grid` cell; give it a fixed-width parent (F2).
- **Learn tests read texts**: keep every learn string that a learn test or scene expects (`Watch demo`, `Try these:`, `GOALS`, `Your controls`, `No problems found`, `Start lesson 1`, `LESSON COMPLETE!`, …). Only remove the symbols.
- **Light theme on the bench**: do not use chrome tokens (`t.text`, `t.bg_*`) for anything drawn on the canvas or plots; use `Bench`. The empty-canvas overlay and splash are on the bench.
- **Premultiplied colours**: `Color32::from_rgba_unmultiplied` for alpha tints (`theme::alpha`), never `from_rgba_premultiplied` with straight values.
- **Content-dependent panel sizing**: never size content inside a resizable panel from `available_height()`/`available_width()` minus a constant (the coordinator hotfixed exactly this in plots.rs); allocate the available rect exactly (§13.2); `panel_sizes_stable` guards it.
- **Performance**: raster mesh and neuron batches stay single meshes; glows only at Circles LOD; card shadows only when the card is ≥ 40 px wide; no per-neuron text.
- **Determinism**: no clocks in pure helpers; splash fact index computed once in `startup`.
- **dn1 is shared**: one heavy cargo command at a time; never `cargo clean` outside `~/code/BioNet-ui` and `~/code/targets/BioNet-ui-*`; never start a GUI there.

## 24. Uncertainties (decided here; revisit when named)
| Topic | Decision | Revisit when |
|---|---|---|
| Accent hue | periwinkle `#8C9EFF` / `#4352D6` (outside the data hues) | user feedback |
| Bench in Light | stays dark | users ask for a light canvas (needs a second data palette checked by `cvd_palette`) |
| Plot interaction | drag pans time, double-click follows; no zoom | users want y zoom |
| Inhibitory colouring | Dale's rule on outgoing links | mixed populations appear |
| Splash max | 20 s, then pill only | Julia start times measured on learners' machines |
| Emoji faces | enabled (+~0.7 MB) as a safety net for prose | lesson strings drop symbols (UI1) |

## Deviations (lane ui)
(Executor: list here and in `crates/bionet-app/README-lane.md` every change from this plan, with the reason.)
