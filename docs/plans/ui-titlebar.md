# Plan: app-drawn title bar (menu row = title bar)

Audience: a Sonnet executor with no other context. Follow this file top to bottom. Every design decision is made here. Where the plan gives code, copy it (adjust only what the compiler forces). Where it gives a number or a colour, use exactly that value. If something truly cannot work as written (an API differs, a test assumption is off), make the smallest change that keeps the described behaviour and record it under a new heading "Deviations (lane titlebar)" at the end of `crates/bionet-app/README-lane.md`. Do not redesign.

---

## 0. The problem and the outcome

User report (Windows): "Logo, name, project name are still left most, not the menu."

Cause (verified in the code):
- `crates/bionet-app/src/main.rs` `run_gui` builds `egui::ViewportBuilder::default().with_title("BioNet").with_inner_size([1600.0, 1000.0]).with_min_inner_size([900.0, 600.0])`. Decorations are the default (native). No icon is set, so eframe uses its default egui icon (`eframe-0.37.0/src/native/epi_integration.rs: load_default_egui_icon`).
- `app.rs` (in `BioNetApp::frame`, near line 1263) sends `ViewportCommand::Title(self.window_title())` whenever the title changes. `filemenu.rs` `window_title()` returns `"BioNet — <doc title>[ •]"` or `"BioNet — Lesson N"`.
- So Windows draws its title bar (icon + "BioNet — Untitled •") above the app's own menu row (`filemenu.rs` `menu_bar`, `egui::containers::Sides`: left = `menubar::menus_ui` (File … Help), right = settings gear, engine pill, Learn|Lab|Research switcher).

Required outcome (custom mode): ONE top row, 36 pt high (`theme::TOPBAR_MENU_H`, unchanged), from left to right:

```
| File Edit View Simulation Tools Learn Help | ▢ BioNet  Untitled •      (empty, draggable)      Learn|Lab|Research  (engine pill)  ⚙  | — | ▢ | ✕ |
  ^ menus (never collapse)                     ^ divider, logo mark, name, project (collapse)                                            ^ window buttons, flush right/top
```

- The OS title bar is gone (window created undecorated). The window title is still set (taskbar, Alt+Tab, screen readers use it).
- Everything in the row that is not a widget drags the window; double-click toggles maximise; right-click opens a small window menu.
- 8 pt resize borders (4 pt on the top edge) and 16 pt corners with resize cursors; off while maximised.
- A fallback "Use the system title bar" (setting + `BIONET_SYSTEM_TITLEBAR=1`) gives exactly today's look (native bar + today's menu row, no logo, no window buttons).

---

## 1. Ground rules

### 1.1 Where
- Work directly in `/mnt/c/code/BioNet` (no lane copy; the folder is not a git repo). Before the first edit, back up the files you will touch:
  `mkdir -p /mnt/c/code/BioNet/.scratch/titlebar-backup && cp crates/bionet-app/src/{main.rs,app.rs,filemenu.rs,menubar.rs,settings.rs,theme.rs,widgets.rs,headless.rs,shot.rs,lib.rs} /mnt/c/code/BioNet/.scratch/titlebar-backup/` (run from `/mnt/c/code/BioNet`).
- `dn1-build` maps `/mnt/c/code/BioNet` to `dn1:~/code/BioNet`.

### 1.2 Files you touch (nothing else)
| File | Change |
|---|---|
| `crates/bionet-app/src/titlebar.rs` | NEW: mode, layout plan, title block, window buttons, drag region, resize edges, tests |
| `crates/bionet-app/src/lib.rs` | `pub mod titlebar;` |
| `crates/bionet-app/src/main.rs` | decide the mode before the window exists; `with_decorations`; hand the mode to the app |
| `crates/bionet-app/src/app.rs` | two fields; menu panel frame per mode; resize edges call; settings_window call |
| `crates/bionet-app/src/filemenu.rs` | `title_parts`; `window_title` via `title_parts`; `menu_bar` per mode |
| `crates/bionet-app/src/menubar.rs` | `menus_ui` gets a trailing closure (drawn inside the MenuBar after Help) |
| `crates/bionet-app/src/settings.rs` | `system_titlebar` field, default, WINDOW section, new parameter, tests |
| `crates/bionet-app/src/theme.rs` | title bar constants and colours |
| `crates/bionet-app/src/widgets.rs` | `focus_ring` becomes `pub(crate)` |
| `crates/bionet-app/src/headless.rs` | `viewport_info`, `commands`, `last_cursor` |
| `crates/bionet-app/src/shot.rs` | 2 new scenes, expected texts, `file_menu_is_first` rewritten |
| `crates/bionet-app/README-lane.md` | deviations only (if any) |

No new crates, no Cargo.toml change, no asset files.

### 1.3 Builds and verification (from `~/.claude/rules/rust-builds.md`)
- Never compile, check or test on this host. Never start the GUI on dn1 (it cannot be seen there; the GUI is verified only by the user on Windows, §9).
- Batch edits; verify once per step; fix all compiler errors from one run.
- Sync + check: `cd /mnt/c/code/BioNet && dn1-build check` (rsyncs the source, then `cargo check --workspace --all-targets`). Run it after every edit batch, before any ssh test run (ssh runs use the synced copy).
- Targeted tests (the login shell on dn1 is fish, so always send bash):
  ```bash
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh
  export PATH=$HOME/tools/nextest:$PATH
  cd ~/code/BioNet
  CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app titlebar file_menu_is_first topbar_fits open_file_menu_shows_shortcuts settings
  EOF
  ```
  (nextest takes several substring filters; adjust the list per step as written below.) If nextest is missing, use `cargo test -p bionet-app <filter>` with the same target dir.
- Final (once, §8 step 8): clippy and the full bionet-app suite concurrently, each in its own target dir, then `wait`. Summarise failures; never paste whole logs.
- Use `egui::Id::unique(...)` for ids (`Id::new` is deprecated in egui 0.37; see README-lane.md deviation 1 of lane ui).

---

## 2. Verified egui / eframe 0.37 facts (read from `~/.cargo/registry/src/index.crates.io-*/` on dn1)

Verified in source (exact names):
- `egui::ViewportBuilder::with_decorations(self, decorations: bool) -> Self` (egui-0.37.0/src/viewport.rs:372). Also present: `with_transparent`, `with_resizable`, `with_icon`, `with_min_inner_size`. macOS-only: `with_fullsize_content_view`, `with_title_shown`, `with_titlebar_buttons_shown`, `with_titlebar_shown` (NOT used by this plan).
- `egui::ViewportCommand` (viewport.rs:1085, derives `Clone, Debug, PartialEq, Eq`): `Close`, `CancelClose`, `Title(String)`, `StartDrag`, `BeginResize(ResizeDirection)`, `Minimized(bool)`, `Maximized(bool)`, `Fullscreen(bool)`, `Decorations(bool)`, `Resizable(bool)`, `EnableButtons{..}`, `Icon(..)`, `Focus`, ... There is NO "show system/window menu" command (winit has `Window::show_window_menu`, egui does not expose it).
- `egui::viewport::ResizeDirection { North, South, East, West, NorthEast, SouthEast, NorthWest, SouthWest }` (viewport.rs:1060).
- `egui::ViewportInfo` (data/input/viewport_info.rs, derives `Clone, Debug, Default, PartialEq`): `maximized: Option<bool>`, `minimized: Option<bool>`, `fullscreen: Option<bool>`, `focused: Option<bool>`, `inner_rect`, `outer_rect`, `native_pixels_per_point`, `fn close_requested()`. Read with `ctx.input(|i| i.viewport().maximized)` (`InputState::viewport`, input_state/mod.rs:501).
- `egui::RawInput.viewports: ViewportIdMap<ViewportInfo>`; `RawInput::default()` inserts `(ViewportId::ROOT, ViewportInfo::default())` and `focused: true`.
- `egui::FullOutput.viewport_output[&ViewportId::ROOT].commands: Vec<ViewportCommand>` (viewport.rs:1295) — this is how the headless harness can capture commands. `platform_output.cursor_icon` holds the cursor.
- egui-winit 0.37 (`egui-winit-0.37.0/src/lib.rs`): `StartDrag` → `window.drag_window()` only if `window.has_focus()`; `BeginResize(d)` → `window.drag_resize_window(..)`; `Maximized(v)` → `set_maximized` and updates `info.maximized`; `Minimized(v)` likewise; `Decorations(v)` → `set_decorations(v)` and on Windows `set_undecorated_shadow(!v && not fullscreen)`; at window creation it calls `with_undecorated_shadow(!decorations && !fullscreen)` on Windows, so an undecorated BioNet window gets the DWM drop shadow automatically.
- `ViewportCommand::Close` pushes `ViewportEvent::Close`, so next frame `close_requested()` is true; the app's existing "unsaved changes" interception in `app.rs` (`CancelClose` + `PendingAction::Quit`) works unchanged for the custom close button.
- winit 0.30.13 on Windows (`platform_impl/windows/window_state.rs`, `event_loop.rs`): an undecorated window KEEPS `WS_CAPTION | WS_SYSMENU | WS_SIZEBOX | WS_MAXIMIZEBOX | WS_MINIMIZEBOX` ("required styles to properly support common window functionality like aero snap") and hides the frame by answering `WM_NCCALCSIZE`. When maximised it clamps the client rect to the monitor work area (no overflow under the taskbar). winit does NOT handle `WM_NCHITTEST`, so the OS never offers resize edges or caption hit areas: resizing must use `BeginResize`. `drag_window()` posts `WM_NCLBUTTONDOWN(HTCAPTION)` (so Aero Snap drag-to-edge, drag-to-top-to-maximise and drag-down-to-restore work); `drag_resize_window()` posts `WM_NCLBUTTONDOWN(HTLEFT/HTTOP/...)`. With the undecorated shadow, winit's hack shifts the client rect by 1 px, which "leads to a small black 1px border on the top" (winit comment).
- `egui::Response`: `double_clicked()`, `drag_started_by(PointerButton)`, `hovered()`, `is_pointer_button_down_on()`, `has_focus()`, `context_menu(|ui| ..) -> Option<InnerResponse<()>>`, `on_hover_text`, `widget_info(..)`. `egui::WidgetInfo::labeled(Role, bool, label)`.
- `egui::Context`: `send_viewport_cmd(ViewportCommand)`, `set_cursor_icon(CursorIcon)`, `content_rect()`, `animate_bool_with_time_and_easing` (already used in widgets.rs).
- `egui::CursorIcon::{ResizeHorizontal, ResizeVertical, ResizeNwSe, ResizeNeSw}` exist (data/output.rs).
- `egui::Area`: `new(Id)`, `order(Order)`, `fixed_pos`, `constrain(bool)`, `movable(bool)`, `interactable(bool)`, `sense(Sense)`. IMPORTANT: a non-movable interactable Area senses `Sense::CLICK` on its own rect by default (containers/area.rs:559); this plan sets `.sense(Sense::hover())` so the area never blocks clicks.
- Hit testing (hit_test.rs): widgets of all layers are tested top layer first; within a layer, the later-registered widget wins ties; widgets that sense only hover never take clicks or drags. Hence: (a) a `click_and_drag` interaction registered over the whole bar BEFORE the bar's widgets is "the empty part of the bar"; (b) painted text/logo allocated with `Sense::hover()` stays draggable; (c) edge strips in a Foreground Area beat panels and the canvas.
- `egui::MenuBar::ui` calls `ui.set_min_size(vec2(ui.available_width(), ..))` — it takes the whole remaining width. Therefore the title block must be drawn INSIDE the MenuBar closure after the last menu (§4.4), not after `menus_ui` returns.
- `egui::containers::Sides` with `.shrink_left()` lays out the RIGHT side first (right-to-left, `Align::Center`), then gives the left side `top_width - right_width - spacing`. So, inside the left side, `ui.available_width()` after the menus is the exact room left for the title block.

Not verified (the user checks these on Windows, §9):
- U1: Windows 11 rounded corners on the undecorated window (likely, because winit keeps `WS_CAPTION`/`WS_SIZEBOX` and egui-winit enables the DWM shadow).
- U2: Alt+F4 and Alt+Space (system menu) still work (likely, `WS_SYSMENU` is kept).
- U3: Win+Z (Snap Layouts by keyboard) works; the Snap Layouts flyout on hovering the maximise button does NOT (needs `WM_NCHITTEST` → `HTMAXBUTTON`; not reachable through egui/winit).
- U4: `RawInput.focused` follows window focus in eframe (used only for dimming the title text when the window is inactive).
- U5: dragging the bar right after a press with small movement starts the OS move smoothly (egui's own `custom_window_frame` example uses the same `drag_started_by(Primary)` → `StartDrag` pattern).

`ViewportCommand::Decorations(bool)` exists in 0.37, but this plan does NOT switch decorations at runtime (§3.3).

---

## 3. Design decisions

### 3.1 Custom chrome on Windows, native elsewhere by default
Decision: setting `system_titlebar: bool`, default `!cfg!(windows)`:
- Windows: default custom bar (what the user asked for).
- Linux/macOS: default system bar. macOS users expect the traffic lights (egui's macOS-only "transparent titlebar" options would be the right tool there; not used, not relied on). Linux: Wayland/X11 compositors differ; nobody asked. The custom bar still works there if a user unticks the setting (all used APIs are cross-platform; no `#[cfg]` code paths are needed, only the default).

Why default ON for Windows although the user cannot preview it: the request is explicit, the menus still work inside the custom bar (so the setting is always reachable), and two recovery paths exist (setting, env var). The trade-offs below are accepted.

### 3.2 What is lost on Windows without native decorations, and how it is handled
| Lost / changed | Handling |
|---|---|
| OS resize borders (winit has no `WM_NCHITTEST`) | App-drawn edges: 8 pt left/right/bottom, 4 pt top, 16 pt corners, resize cursors, `BeginResize` on press (§4.7). Off when maximised or fullscreen. |
| Caption drag, double-click maximise | Drag region = every part of the row that is not a button (`StartDrag` on drag start; double-click → `Maximized(!max)`). Drag from maximised restores (OS behaviour of `HTCAPTION` drag). |
| Aero Snap | Kept: Win+arrows (window styles kept), drag to screen edges / top (HTCAPTION drag). |
| Snap Layouts flyout when hovering maximise (Win11) | Lost (U3). Accepted; Win+Z likely still works. |
| System menu on icon click / right-click on title | Replaced by an in-app context menu on right-click of the drag region: Minimize, Maximize/Restore, Close. Alt+Space likely still works (U2). Double-click on the logo does NOT close the window (deliberately not copied). |
| Native shadow, Win11 rounded corners | egui-winit turns on the undecorated DWM shadow; rounded corners likely (U1). Known 1 px dark line at the very top (winit hack). Accepted. |
| Native close-button red, min/max hover | Re-created with theme colours; close hover `#C42B1C` with white glyph (the Windows 11 value), §4.6. |
| Inactive-window dimming | Title text and window-button glyphs use `text_faint` when `!ctx.input(|i| i.focused)`. |
| Native title text for taskbar/Alt+Tab | Kept: `ViewportCommand::Title` is still sent in both modes. |
| Window icon (taskbar) | Unchanged (still eframe's default icon; out of scope, see §10 R6). |

### 3.3 Safety switch
- Setting `Settings::system_titlebar` (persisted in `settings.json` via the existing `storage::read_json`/`write_json`). UI: Settings window, new section "WINDOW", checkbox "Use the system title bar".
- Environment variable `BIONET_SYSTEM_TITLEBAR`: values `1|true|yes|on` (trimmed, case-insensitive) force the system bar; `0|false|no|off` force the custom bar (handy for trying it on Linux); anything else or unset = the setting decides. When the variable decides, the Settings window says so.
- When it takes effect: at the NEXT START only. eframe creates the window with fixed decorations; `ViewportCommand::Decorations` exists and would work at runtime, but toggling decorations on a live Windows window changes the outer/inner size relation (the client area jumps by the frame size) and mixes two layouts in one session. A restart is simple and predictable; the Settings note says "Takes effect the next time BioNet starts." The running session keeps its mode (`BioNetApp::titlebar`), so the UI always matches the real window.
- System mode = byte-for-byte today's behaviour: native decorations, the menu row exactly as now (margins `symmetric(10, 4)`, Sides height `TOPBAR_MENU_H - 8.0`, no title block, no window buttons, no resize edges).

### 3.4 Logo
There is no logo asset (only `assets/fonts/`; `grep -ri logo src` finds only comments; the installer has no .ico). Do not add one. The mark is painted: an 18 × 18 pt rounded square (radius `R_SM` = 4) filled `t.accent_soft`, with the existing chrome glyph `icons::Icon::Neuron` painted at size 13 in `t.accent` at its centre. Next to it the word "BioNet" (13 pt semibold, `theme::bold()`, `t.text`).

### 3.5 Sizes (all in egui points, so they follow DPI and the text-size zoom automatically)
Add to `theme.rs` after `TOPBAR_TRANSPORT_H`:
```rust
/// App-drawn title bar (docs/plans/ui-titlebar.md).
pub const TITLEBAR_BTN_W: f32 = 46.0;
pub const TITLEBAR_GLYPH: f32 = 10.0;
pub const RESIZE_EDGE: f32 = 8.0;
pub const RESIZE_EDGE_TOP: f32 = 4.0;
pub const RESIZE_CORNER: f32 = 16.0;
/// Empty, draggable room the title block always leaves free.
pub const TITLE_DRAG_MIN: f32 = 48.0;
/// The project name is shortened (…) down to this width, then hidden.
pub const TITLE_PROJECT_MIN: f32 = 80.0;
/// Below this window width the "Use the practice engine now" offer in the custom bar is an icon button.
pub const TITLEBAR_COMPACT_W: f32 = 1200.0;
/// Close button hover / pressed fill (same in every theme, as on Windows 11) and its glyph colour.
pub const CLOSE_HOVER: Color32 = hex(0xC42B1C);
pub const CLOSE_PRESSED: Color32 = hex(0xA9271A);
pub const ON_CLOSE: Color32 = Color32::WHITE;
```
Row height stays `TOPBAR_MENU_H` = 36 in both modes, so `SETTINGS_TOP`, game banners and every test that uses `TOPBAR_MENU_H + TOPBAR_TRANSPORT_H` stay valid. The top edge band is 4 pt (not 8) so the menus' top half stays clickable; corners take precedence.

### 3.6 Narrow windows: what collapses first
Minimum window width stays 900 (`with_min_inner_size`). Order of collapse (first to go first):
1. Project name is shortened with "…" down to `TITLE_PROJECT_MIN` (80 pt).
2. Project name hidden.
3. Word "BioNet" hidden (logo mark and divider stay).
4. Logo mark and divider hidden (only the drag gap is left).
5. (Independent) below `TITLEBAR_COMPACT_W` the practice-engine offer button becomes a 30 pt icon button (`Icon::FastForward`), so the right cluster never squeezes the menus during a slow engine start.
Never collapsed: the seven menus, the workspace switcher, the engine pill, the settings gear, the three window buttons. The title block always leaves `TITLE_DRAG_MIN` (48 pt) of empty drag room or is not shown at all. When the project name is shortened or hidden, the hover tooltip on the title block shows the full `window_title()` (plus the file path when the document has one).

Rough widths (estimates for orientation, not used by code): menus ≈ 356, right cluster ≈ 520 (switcher ≈ 200, pill ≈ 106, gear 30, separator, window buttons 138 + 8). At 900 the title block is hidden; at ~1000 the logo shows; from ~1150 "BioNet" + a shortened name; at 1600 everything.

### 3.7 Accessibility and motion
- Window buttons are real widgets (`Sense::click()`, focusable with Tab, activated with Space/Enter like every egui button), with `WidgetInfo::labeled(Role::Button, true, label)` and a tooltip of the same text: "Minimize", "Maximize" / "Restore", "Close". Focus ring: `widgets::focus_ring` (made `pub(crate)`).
- No Alt/F10 requirement: menus are clicked as today; no new shortcuts. Keyboard window control stays with the OS (Alt+F4, Win+arrows).
- Tab order in the right cluster follows creation order (right to left: Close, Maximize, Minimize, gear, pill, switcher). This matches today's right cluster (gear before switcher). Accepted.
- Hover fades use `anim::dur(anim::HOVER_S, theme::reduce_motion(ctx))` → 0 with Reduce motion (instant colour, no fade). No other animation.
- Title text contrast: "BioNet" `t.text`, project `t.text_muted` (both already contrast-checked tokens); inactive window: `t.text_faint` for both (decorative state, like Windows).

---

## 4. Code

### 4.1 `crates/bionet-app/src/lib.rs`
In line 12, append ` pub mod titlebar;` (keep the one-line style):
`pub mod workspace; pub mod menubar; pub mod export; pub mod runmeta; pub mod research; pub mod editor; pub mod userlib; pub mod titlebar;`

### 4.2 NEW `crates/bionet-app/src/titlebar.rs`
Write this file. It compiles without the `gui` feature (only egui is used).

```rust
//! The app-drawn title bar (docs/plans/ui-titlebar.md): which mode this run uses, the title-block layout plan,
//! window buttons, the drag region and the resize edges of the undecorated window. Pure helpers are tested here.
use crate::icons::{self, Icon};
use crate::theme::{self, alpha, mix, Tokens};
use egui::viewport::ResizeDirection;
use egui::{pos2, vec2, Color32, CornerRadius, CursorIcon, FontId, PointerButton, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, ViewportCommand};

/// `BIONET_SYSTEM_TITLEBAR=1` forces the operating system's title bar for this run (recovery switch).
pub const ENV: &str = "BIONET_SYSTEM_TITLEBAR";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarMode {
    /// Undecorated window; the menu row is the title bar.
    Custom,
    /// Native decorations; the menu row as before.
    System,
}

/// Some(true) = system bar, Some(false) = custom bar, None = not set / not understood.
pub fn env_choice(v: Option<&str>) -> Option<bool> {
    match v?.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// The mode of this run and whether the environment variable decided it.
pub fn resolve(system_setting: bool, env: Option<&str>) -> (TitlebarMode, bool) {
    let of = |system: bool| if system { TitlebarMode::System } else { TitlebarMode::Custom };
    match env_choice(env) {
        Some(system) => (of(system), true),
        None => (of(system_setting), false),
    }
}

/// Read once in `main` before the window exists (decorations are fixed at creation).
pub fn startup_mode(paths: &crate::storage::Paths) -> (TitlebarMode, bool) {
    let s = crate::storage::read_json::<crate::settings::Settings>(paths.settings().as_deref()).sanitized();
    resolve(s.system_titlebar, std::env::var(ENV).ok().as_deref())
}

// ---- title block layout (pure) ----

pub const LOGO_W: f32 = 18.0;
pub const DIVIDER_W: f32 = 1.0 + 2.0 * theme::SP_M;
pub const GAP: f32 = theme::SP_S;
pub const NAME: &str = "BioNet";
pub const TITLE_SIZE: f32 = 13.0;

/// What the title block shows. `project_w`: the drawn width of the project text (None = hidden).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitlePlan {
    pub divider: bool,
    pub logo: bool,
    pub name: bool,
    pub project_w: Option<f32>,
    pub truncated: bool,
}

impl TitlePlan {
    pub const NONE: TitlePlan = TitlePlan { divider: false, logo: false, name: false, project_w: None, truncated: false };

    /// Total width of the block for a measured name width.
    pub fn width(&self, name_w: f32) -> f32 {
        let mut w = 0.0;
        if self.divider {
            w += DIVIDER_W;
        }
        if self.logo {
            w += LOGO_W;
        }
        if self.name {
            w += GAP + name_w;
        }
        if let Some(p) = self.project_w {
            w += GAP + p;
        }
        w
    }
}

/// Collapse order (docs/plans/ui-titlebar.md 3.6): shorten the project, drop it, drop the name, drop the logo.
/// `avail`: room after the menus; the block always leaves `TITLE_DRAG_MIN` free or is not shown.
pub fn plan(avail: f32, name_w: f32, project_w: f32) -> TitlePlan {
    let budget = avail - theme::TITLE_DRAG_MIN;
    let base = DIVIDER_W + LOGO_W;
    let with_name = base + GAP + name_w;
    let fixed = with_name + GAP;
    if budget >= fixed + project_w {
        TitlePlan { divider: true, logo: true, name: true, project_w: Some(project_w), truncated: false }
    } else if budget >= fixed + theme::TITLE_PROJECT_MIN {
        TitlePlan { divider: true, logo: true, name: true, project_w: Some(budget - fixed), truncated: true }
    } else if budget >= with_name {
        TitlePlan { divider: true, logo: true, name: true, project_w: None, truncated: false }
    } else if budget >= base {
        TitlePlan { divider: true, logo: true, name: false, project_w: None, truncated: false }
    } else {
        TitlePlan::NONE
    }
}

/// The logo mark: a soft rounded square with the neuron glyph.
pub fn paint_logo(p: &egui::Painter, c: Pos2, t: &Tokens) {
    p.rect_filled(Rect::from_center_size(c, vec2(LOGO_W, LOGO_W)), CornerRadius::same(theme::R_SM), t.accent_soft);
    icons::paint(p, c, 13.0, Icon::Neuron, t.accent);
}

/// Divider, logo, "BioNet" and the project text, sized by `plan` from the room left in `ui`.
/// Hover-only, so the block stays part of the drag region. `tooltip`: the full title (and path).
pub fn title_block(ui: &mut Ui, project: &str, tooltip: &str, active: bool) {
    let t = theme::tokens(ui.ctx());
    let (name_col, proj_col) = if active { (t.text, t.text_muted) } else { (t.text_faint, t.text_faint) };
    let name_font = FontId::new(TITLE_SIZE, theme::bold());
    let proj_font = FontId::proportional(TITLE_SIZE);
    let name_g = ui.painter().layout_no_wrap(NAME.to_string(), name_font, name_col);
    let proj_full = ui.painter().layout_no_wrap(project.to_string(), proj_font.clone(), proj_col);
    let pl = plan(ui.available_width(), name_g.size().x, proj_full.size().x);
    if pl == TitlePlan::NONE {
        return;
    }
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
            let mut job = egui::text::LayoutJob::single_section(project.to_string(), egui::TextFormat::simple(proj_font, proj_col));
            job.wrap = egui::text::TextWrapping { max_width: w, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
            p.layout_job(job)
        } else {
            proj_full
        };
        p.galley(pos2(x, cy - g.size().y / 2.0), g, proj_col);
    }
    resp.on_hover_text(tooltip);
}

// ---- window buttons ----

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WinButton {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl WinButton {
    pub fn label(self) -> &'static str {
        match self {
            WinButton::Minimize => "Minimize",
            WinButton::Maximize => "Maximize",
            WinButton::Restore => "Restore",
            WinButton::Close => "Close",
        }
    }
    pub fn command(self) -> ViewportCommand {
        match self {
            WinButton::Minimize => ViewportCommand::Minimized(true),
            WinButton::Maximize => ViewportCommand::Maximized(true),
            WinButton::Restore => ViewportCommand::Maximized(false),
            WinButton::Close => ViewportCommand::Close,
        }
    }
    /// The middle button for the current window state.
    pub fn max_or_restore(maximized: bool) -> WinButton {
        if maximized { WinButton::Restore } else { WinButton::Maximize }
    }
}

fn paint_glyph(p: &egui::Painter, c: Pos2, b: WinButton, col: Color32) {
    let h = theme::TITLEBAR_GLYPH / 2.0;
    let s = Stroke::new(1.0, col);
    match b {
        WinButton::Minimize => {
            p.line_segment([pos2(c.x - h, c.y + 0.5), pos2(c.x + h, c.y + 0.5)], s);
        }
        WinButton::Maximize => {
            p.rect_stroke(Rect::from_center_size(c, vec2(2.0 * h, 2.0 * h)), CornerRadius::same(1), s, StrokeKind::Inside);
        }
        WinButton::Restore => {
            // front square (lower left) and the visible corner of the back square (upper right)
            p.rect_stroke(Rect::from_min_size(pos2(c.x - h, c.y - h + 2.0), vec2(8.0, 8.0)), CornerRadius::same(1), s, StrokeKind::Inside);
            p.add(Shape::line(vec![pos2(c.x - h + 2.0, c.y - h + 2.0), pos2(c.x - h + 2.0, c.y - h), pos2(c.x + h, c.y - h), pos2(c.x + h, c.y + h - 2.0), pos2(c.x + h - 2.0, c.y + h - 2.0)], s));
        }
        WinButton::Close => {
            p.line_segment([pos2(c.x - h, c.y - h), pos2(c.x + h, c.y + h)], s);
            p.line_segment([pos2(c.x + h, c.y - h), pos2(c.x - h, c.y + h)], s);
        }
    }
}

/// One window button: `TITLEBAR_BTN_W` x the row height, flush with the top of the window.
pub fn win_button(ui: &mut Ui, b: WinButton, active: bool) -> Response {
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(theme::TITLEBAR_BTN_W, theme::TOPBAR_MENU_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, b.label()));
    let hk = ui.ctx().animate_bool_with_time_and_easing(resp.id, resp.hovered(), crate::anim::dur(crate::anim::HOVER_S, rm), crate::anim::easing::cubic_out);
    let down = resp.is_pointer_button_down_on();
    let glyph = if active { t.text } else { t.text_faint };
    let (fill, col) = match (b, down) {
        (WinButton::Close, true) => (theme::CLOSE_PRESSED, theme::ON_CLOSE),
        (WinButton::Close, false) => (alpha(theme::CLOSE_HOVER, (255.0 * hk) as u8), mix(glyph, theme::ON_CLOSE, hk)),
        (_, true) => (t.bg_active, t.text),
        (_, false) => (alpha(t.bg_hover, (255.0 * hk) as u8), glyph),
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::ZERO, fill);
    paint_glyph(p, rect.center(), b, col);
    if resp.has_focus() {
        crate::widgets::focus_ring(p, rect.shrink(2.0), &t);
    }
    resp.on_hover_text(b.label())
}

/// Close, Maximize/Restore, Minimize, added right to left (call inside the right-to-left side of `Sides`).
/// Sends the viewport command of the clicked button.
pub fn window_buttons(ui: &mut Ui, maximized: bool, active: bool) {
    let old = ui.spacing().item_spacing.x;
    ui.spacing_mut().item_spacing.x = 0.0;
    for b in [WinButton::Close, WinButton::max_or_restore(maximized), WinButton::Minimize] {
        if win_button(ui, b, active).clicked() {
            ui.ctx().send_viewport_cmd(b.command());
        }
    }
    ui.spacing_mut().item_spacing.x = old;
}

// ---- drag region ----

/// The whole bar as one click-and-drag area. Register it BEFORE the bar's widgets so they sit on top of it.
pub fn drag_region(ui: &Ui, rect: Rect) -> Response {
    ui.interact(rect, egui::Id::unique("bionet_titlebar_drag"), Sense::click_and_drag())
}

/// Double-click toggles maximise, a drag moves the window (the OS takes over), right-click opens the window menu.
/// The drag starts on `drag_started` (not on press) so a double-click is never swallowed by the OS move loop.
pub fn handle_drag_region(ctx: &egui::Context, resp: &Response, maximized: bool) {
    if resp.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if resp.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    resp.context_menu(|ui| {
        for b in [WinButton::Minimize, WinButton::max_or_restore(maximized)] {
            if ui.button(b.label()).clicked() {
                ctx.send_viewport_cmd(b.command());
                ui.close();
            }
        }
        ui.separator();
        if ui.button(WinButton::Close.label()).clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            ui.close();
        }
    });
}

// ---- resize edges ----

/// The eight resize zones of a window whose content rect is `r` (no overlaps, no gaps along the border).
/// Top corners are RESIZE_CORNER wide and RESIZE_EDGE high, bottom corners RESIZE_CORNER square.
pub fn edge_rects(r: Rect) -> [(Rect, ResizeDirection, CursorIcon); 8] {
    let (e, et, c) = (theme::RESIZE_EDGE, theme::RESIZE_EDGE_TOP, theme::RESIZE_CORNER);
    let mm = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
    [
        (mm(r.min.x + c, r.min.y, r.max.x - c, r.min.y + et), ResizeDirection::North, CursorIcon::ResizeVertical),
        (mm(r.min.x + c, r.max.y - e, r.max.x - c, r.max.y), ResizeDirection::South, CursorIcon::ResizeVertical),
        (mm(r.min.x, r.min.y + e, r.min.x + e, r.max.y - c), ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (mm(r.max.x - e, r.min.y + e, r.max.x, r.max.y - c), ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (mm(r.min.x, r.min.y, r.min.x + c, r.min.y + e), ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (mm(r.max.x - c, r.min.y, r.max.x, r.min.y + e), ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (mm(r.min.x, r.max.y - c, r.min.x + c, r.max.y), ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (mm(r.max.x - c, r.max.y - c, r.max.x, r.max.y), ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
    ]
}

/// Resize zones on top of everything (Foreground area, hover-only so the area itself never blocks clicks).
/// Off while maximised or fullscreen. `BeginResize` is sent on the press (the OS then owns the drag).
pub fn resize_edges_ui(ctx: &egui::Context) {
    let (max, full) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
    if max || full {
        return;
    }
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("bionet_resize_edges"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .constrain(false)
        .movable(false)
        .interactable(true)
        .sense(Sense::hover())
        .show(ctx, |ui| {
            for (k, (rect, dir, cursor)) in edge_rects(screen).into_iter().enumerate() {
                let resp = ui.interact(rect, egui::Id::unique(("bionet_resize_edge", k)), Sense::click_and_drag());
                if resp.hovered() || resp.is_pointer_button_down_on() {
                    ctx.set_cursor_icon(cursor);
                }
                if resp.hovered() && ctx.input(|i| i.pointer.primary_pressed()) {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
                }
            }
        });
}
```
Notes for the executor:
- If `egui::Id::unique` does not accept a tuple, use `egui::Id::unique("bionet_resize_edge").with(k)`.
- If `Painter::rect_stroke` in 0.37 takes `impl Into<CornerRadius>` it still accepts `CornerRadius::same(1)`.
- If `Shape::line` wants a `PathStroke`, pass `s` (Stroke converts) or `egui::epaint::PathStroke::from(s)`.

### 4.3 `crates/bionet-app/src/theme.rs`
Add the constants of §3.5 after `pub const TOPBAR_TRANSPORT_H: f32 = 46.0;`. Nothing else.

### 4.4 `crates/bionet-app/src/menubar.rs`
Change `menus_ui` so callers can draw after "Help" inside the MenuBar (MenuBar takes the full remaining width, §2):
```rust
/// The seven menus, left to right; `trailing` draws right after "Help" in the same row (the title block).
pub fn menus_ui(ui: &mut egui::Ui, app: &BioNetApp, trailing: impl FnOnce(&mut egui::Ui)) -> Vec<MenuAction> {
    let mut out = Vec::new();
    egui::MenuBar::new().ui(ui, |ui| {
        for m in Menu::ALL {
            // ... unchanged loop body ...
        }
        trailing(ui);
    });
    out
}
```
The only caller is `filemenu.rs` `menu_bar`.

### 4.5 `crates/bionet-app/src/filemenu.rs`

a) Replace `window_title` with `title_parts` + `window_title` (output must stay byte-identical):
```rust
/// The project part of the title and whether it has unsaved changes ("Lesson N" during a lesson).
pub fn title_parts(&self) -> (String, bool) {
    match &self.lesson {
        Some(r) => (format!("Lesson {}", self.lessons.get(r.entry).map_or(r.entry + 1, |e| e.number)), false),
        None => (self.doc.title.clone(), self.dirty()),
    }
}

pub fn window_title(&self) -> String {
    let (p, dirty) = self.title_parts();
    format!("BioNet \u{2014} {p}{}", if dirty { " \u{2022}" } else { "" })
}

/// Project text of the custom title bar: the project part plus the unsaved marker.
pub fn titlebar_project(&self) -> String {
    let (p, dirty) = self.title_parts();
    format!("{p}{}", if dirty { " \u{2022}" } else { "" })
}
```

b) Replace `menu_bar` (update its doc comment):
```rust
/// The menu row. Custom title bar (`TitlebarMode::Custom`): it is the window's title bar — the seven menus
/// (`menubar::MENU`) leftmost, then the title block (logo, "BioNet", project), empty draggable room, the
/// workspace switcher, the engine pill, the settings gear and the window buttons. System title bar: as before,
/// without title block and window buttons (the OS title bar carries the name).
pub fn menu_bar(&self, ui: &mut egui::Ui) -> Vec<MenuAction> {
    use crate::icons::Icon;
    use crate::theme;
    use crate::titlebar::{self, TitlebarMode};
    use crate::workspace::Workspace;
    let custom = self.titlebar == TitlebarMode::Custom;
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let active = ctx.input(|i| i.focused);
    if custom {
        let drag = titlebar::drag_region(ui, ui.max_rect());
        titlebar::handle_drag_region(&ctx, &drag, maximized);
    }
    let project = self.titlebar_project();
    let tooltip = match &self.doc.path {
        Some(p) if self.lesson.is_none() => format!("{}\n{}", self.window_title(), p.display()),
        _ => self.window_title(),
    };
    let compact = custom && ctx.content_rect().width() < theme::TITLEBAR_COMPACT_W;
    let height = if custom { theme::TOPBAR_MENU_H } else { theme::TOPBAR_MENU_H - 8.0 };
    let (mut out, right) = egui::containers::Sides::new().shrink_left().height(height).show(
        ui,
        |ui| {
            crate::menubar::menus_ui(ui, self, |ui| {
                if custom {
                    titlebar::title_block(ui, &project, &tooltip, active);
                }
            })
        },
        |ui| {
            let mut out = Vec::new();
            if custom {
                titlebar::window_buttons(ui, maximized, active);
                ui.add_space(theme::SP_M);
            }
            ui.spacing_mut().item_spacing.x = 6.0;
            if widgets::icon_button(ui, Icon::Settings, "Settings (Ctrl+,)", true, false).clicked() {
                out.push(MenuAction::Settings);
            }
            crate::splash::engine_pill(ui, &self.status, self.engine_name.as_deref(), self.fallback_reason.as_deref(), self.now_s, self.settings.look());
            if self.offer_practice_engine() {
                let tip = "The full engine is taking long to start. The practice engine runs the simple neuron types right away.";
                let clicked = if compact {
                    widgets::icon_button(ui, Icon::FastForward, &format!("{}. {tip}", crate::hostclient::USE_PRACTICE_NOW), true, false).clicked()
                } else {
                    widgets::button_small(ui, Kind::Secondary, None, crate::hostclient::USE_PRACTICE_NOW, true).on_hover_text(tip).clicked()
                };
                if clicked {
                    out.push(MenuAction::UsePracticeEngine);
                }
            }
            ui.separator();
            // ... switcher block unchanged ...
            out
        },
    );
    out.extend(right);
    out
}
```
(Keep the existing switcher block exactly as it is today.) `titlebar::drag_region(ui, ui.max_rect())`: if the borrow checker objects, bind `let bar = ui.max_rect();` first.

### 4.6 `crates/bionet-app/src/app.rs`
a) Fields of `BioNetApp` (after `last_title: String,`):
```rust
    /// Title bar of this run (fixed at window creation; docs/plans/ui-titlebar.md). Headless runs use Custom.
    pub titlebar: crate::titlebar::TitlebarMode,
    /// `BIONET_SYSTEM_TITLEBAR` decided `titlebar` (the Settings window says so).
    pub titlebar_forced: bool,
```
In `BioNetApp::new`: `titlebar: crate::titlebar::TitlebarMode::Custom, titlebar_forced: false,` (headless tests and screenshots show what Windows users see). `startup` does not change these; `main.rs` sets them.

b) The menu panel (line ~978) uses a mode-dependent frame:
```rust
let menu_margin = if self.titlebar == crate::titlebar::TitlebarMode::Custom { egui::Margin { left: 6, right: 0, top: 0, bottom: 0 } } else { egui::Margin::symmetric(10, 4) };
let menu = egui::Panel::top("menu").exact_size(crate::theme::TOPBAR_MENU_H).frame(top_frame(menu_margin)).show(ui, |ui| self.menu_bar(ui)).inner;
```
(Window buttons sit flush with the top-right corner; the menus keep their position within ~4 pt.)

c) Resize edges: directly after `self.splash_ui_frame(&ctx);` add
```rust
if self.titlebar == crate::titlebar::TitlebarMode::Custom {
    crate::titlebar::resize_edges_ui(&ctx);
}
```
(Late in the frame so its cursor icon wins over earlier widgets; Foreground order puts it above panels, canvas and dialogs.)

d) Keep the `ViewportCommand::Title` block unchanged (taskbar / Alt+Tab).

e) In the Settings block (~line 1446) pass the new argument: `crate::settings::settings_window(ctx, &mut open, &mut s, &mut confirm, student_choice.then_some(&mut gf), self.titlebar_forced)`.

### 4.7 `crates/bionet-app/src/main.rs` (`run_gui`)
```rust
#[cfg(all(feature = "gui", feature = "mock"))]
fn run_gui(engine: &str, profile: Option<&str>) {
    use bionet_app::storage::Paths;
    use bionet_app::titlebar::{startup_mode, TitlebarMode};
    bionet_app::crash::install(Paths::from_env().crash_log());
    // decorations are fixed when the window is created: decide the title bar now (setting, or BIONET_SYSTEM_TITLEBAR)
    let (titlebar, titlebar_forced) = startup_mode(&Paths::from_env());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BioNet")
            .with_inner_size([1600.0, 1000.0])
            .with_min_inner_size([900.0, 600.0])
            .with_decorations(titlebar == TitlebarMode::System),
        // renderer, wgpu_options: unchanged
        ..
    };
    // ...
        Box::new(move |_cc| {
            let mut app = bionet_app::BioNetApp::startup(make_engine(&engine), Paths::from_env());
            app.titlebar = titlebar;
            app.titlebar_forced = titlebar_forced;
            // profile selection unchanged
            ...
        }),
```
No `with_transparent` (not needed: the DWM shadow comes from egui-winit). No platform `#[cfg]` here.

### 4.8 `crates/bionet-app/src/settings.rs`
a) Field (after `backend`):
```rust
    /// Draw the operating system's title bar instead of BioNet's own (read at startup; `BIONET_SYSTEM_TITLEBAR` overrides).
    pub system_titlebar: bool,
```
Default: `system_titlebar: !cfg!(windows),`.

b) `settings_window` gets a last parameter `titlebar_forced: bool` (doc: "`BIONET_SYSTEM_TITLEBAR` decides this run"). After the "ENGINE AND EDITOR" block (before the GAME block) add:
```rust
        ui.add_space(theme::SP_S);
        ui.label(theme::overline("WINDOW", &t));
        out.changed |= ui.checkbox(&mut s.system_titlebar, "Use the system title bar").changed();
        ui.label(egui::RichText::new("Takes effect the next time BioNet starts. Turn it on if the window is hard to move or resize.").size(12.0).color(t.text_muted));
        if titlebar_forced {
            ui.label(egui::RichText::new("BIONET_SYSTEM_TITLEBAR is set, so this run ignores this choice.").size(12.0).color(t.warning));
        }
```
c) Tests (add to `mod tests`):
```rust
    #[test]
    fn system_titlebar_default_per_platform() {
        assert_eq!(Settings::default().system_titlebar, !cfg!(windows));
        let s: Settings = serde_json::from_str(r#"{"text_scale":1.2}"#).unwrap();
        assert_eq!(s.system_titlebar, !cfg!(windows));
        let s: Settings = serde_json::from_str(r#"{"system_titlebar":true}"#).unwrap();
        assert!(s.system_titlebar);
    }
```

### 4.9 `crates/bionet-app/src/widgets.rs`
`fn focus_ring(` → `pub(crate) fn focus_ring(`. Nothing else.

### 4.10 `crates/bionet-app/src/headless.rs`
Add fields to `Headless`:
```rust
    /// Viewport state given to egui each frame (tests set `maximized` / `fullscreen`).
    pub viewport_info: egui::ViewportInfo,
    /// Every viewport command the app sent, oldest first (tests clear it).
    pub commands: Vec<egui::ViewportCommand>,
    /// Cursor icon of the last frame.
    pub last_cursor: egui::CursorIcon,
```
Initialise in `with_engine`: `viewport_info: egui::ViewportInfo::default(), commands: Vec::new(), last_cursor: egui::CursorIcon::Default,`.

In `frame`:
```rust
let mut input = egui::RawInput { screen_rect: Some(self.screen), time: Some(self.time), events, ..Default::default() };
input.viewports.insert(egui::ViewportId::ROOT, self.viewport_info.clone());
let app = &mut self.app;
let mut out = self.ctx.run_ui(input, |ui| app.frame(ui, None));
// ... texture mirroring unchanged ...
if let Some(v) = out.viewport_output.get(&egui::ViewportId::ROOT) {
    self.commands.extend(v.commands.iter().cloned());
}
self.last_cursor = out.platform_output.cursor_icon;
```
(`RawInput::default()` already holds a default ROOT `ViewportInfo`, so screenshots do not change.) Add two helpers in `impl Headless`:
```rust
    /// Primary button down at `p` (no release).
    pub fn press(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    }
    pub fn release(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    }
```
Note: `commands` also collects `SetTheme` (theme apply) and `Title`; tests match on the variants they care about.

### 4.11 `crates/bionet-app/src/shot.rs`
a) `SHOTS`: length 27 → 29; append `"titlebar_1180", "titlebar_system"`.
b) In `build_scene_themed`'s `match name` add:
```rust
        "titlebar_1180" => {
            h.set_width(1180.0);
            h.app.load_demo();
            h.app.doc.title = "Song learning in a balanced network, second attempt".into();
        }
        "titlebar_system" => {
            h.app.titlebar = crate::titlebar::TitlebarMode::System;
            h.app.load_demo();
        }
```
c) `expected_texts`: `"titlebar_1180" => &["File", "Help", "BioNet", "Research"],` and `"titlebar_system" => &["File", "Help", "Research"],`; extend `"settings"` with `"Use the system title bar"`.
If `titlebar_1180` misses "BioNet" because the right cluster is wider than estimated (§3.6), change the scene width to 1280 (not the algorithm) and note it under Deviations.
d) Rewrite `file_menu_is_first` (keep its name; doc: "The menu row starts with the seven standard menus, File first; the custom bar then shows the title block, the system bar has no logo text."):
```rust
    #[test]
    fn file_menu_is_first() {
        use crate::titlebar::TitlebarMode;
        for mode in [TitlebarMode::Custom, TitlebarMode::System] {
            for w in [1600.0, 1000.0, 900.0] {
                let mut h = Headless::new().themed(ThemeChoice::Dark);
                h.app.titlebar = mode;
                h.frames(5);
                h.set_width(w);
                h.app.load_demo();
                h.settle(6, 40);
                let mut row: Vec<(String, egui::Rect)> = visible_texts(&h.last_shapes, h.screen).into_iter().filter(|(_, r)| r.max.y < crate::theme::TOPBAR_MENU_H).collect();
                row.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
                let names: Vec<&str> = row.iter().map(|(t, _)| t.as_str()).collect();
                assert_eq!(&names[..7], &["File", "Edit", "View", "Simulation", "Tools", "Learn", "Help"], "{mode:?} width {w}: {names:?}");
                match mode {
                    TitlebarMode::System => assert!(!names.contains(&"BioNet"), "width {w}: logo text in the system-bar menu row: {names:?}"),
                    TitlebarMode::Custom if w >= 1600.0 => {
                        assert_eq!(names[7], "BioNet", "width {w}: {names:?}");
                        assert!(names[8].starts_with("Untitled"), "width {w}: {names:?}");
                    }
                    TitlebarMode::Custom => {
                        if let Some(i) = names.iter().position(|n| *n == "BioNet") {
                            assert_eq!(i, 7, "width {w}: {names:?}");
                        }
                    }
                }
                for ws in ["Learn", "Lab", "Research"] {
                    assert!(names.contains(&ws), "{mode:?} width {w}: switcher segment {ws} missing: {names:?}");
                }
                for (t, r) in &row {
                    assert!(r.max.x <= w + 0.5, "{mode:?} width {w}: {t:?} outside the window: {r:?}");
                }
                for i in 0..row.len() {
                    for j in i + 1..row.len() {
                        assert!(!row[i].1.shrink(0.5).intersects(row[j].1.shrink(0.5)), "{mode:?} width {w}: {:?} overlaps {:?}", row[i], row[j]);
                    }
                }
            }
        }
    }
```
e) `topbar_fits` stays as is (it now exercises the custom bar at 1600/1280/1024: no overlaps, all inside).

Other existing tests need no change: `menubar::open_file_menu_shows_shortcuts` (finds "File" in the row), `polish_shots::settings_below_the_menu` (row height unchanged), `one_primary_entry_point` (the project text is "Untitled", not "Course"), `hung_engine_offers_the_practice_engine` (1600 pt wide, so the text button is shown). If any other test fails because it now sees "BioNet"/"Untitled" text or a window button in the top 36 pt, fix the test's filter (exclude texts with `r.max.y < TOPBAR_MENU_H` where it is not about the bar), never the bar, and list it under Deviations.

---

## 5. Layout algorithm (summary of what §4 implements)

Custom mode, window content rect `W` (width `w`):
1. Panel "menu": rect `[0, w] x [0, 36]`, inner margin left 6, others 0, fill `bg_base`.
2. Drag region: `ui.interact(panel inner rect = [6, w] x [0, 36], click_and_drag)`, registered first.
3. `Sides::shrink_left`, height 36. Right side (right to left, centred): Close `[w-46, w]`, Max/Restore `[w-92, w-46]`, Minimize `[w-138, w-92]` (all `y 0..36`, spacing 0), 8 pt gap, gear (30), pill, optional practice offer (icon if `w < 1200`), separator, switcher. Spacing 6 between those.
4. Left side width = `w - 6 - right_width - item_spacing`. Inside the MenuBar: File … Help, then `title_block` with `plan(available_width, name_w, project_w)`:
   - `budget = avail - 48`; `fixed = 17 + 18 + 6 + name_w + 6`
   - `budget ≥ fixed + project_w` → full; `≥ fixed + 80` → project shortened to `budget - fixed` with "…"; `≥ 17 + 18 + 6 + name_w` → no project; `≥ 35` → logo only; else nothing.
5. Everything not covered by a click/drag widget (gaps, the title block, the space between title and switcher, the padding around buttons) is drag region.
6. Resize zones (custom mode, not maximised, not fullscreen), Foreground area over `W`: N `[16, w-16] x [0, 4]`, S `[16, w-16] x [h-8, h]`, W `[0, 8] x [8, h-16]`, E `[w-8, w] x [8, h-16]`, NW `[0, 16] x [0, 8]`, NE `[w-16, w] x [0, 8]`, SW `[0, 16] x [h-16, h]`, SE `[w-16, w] x [h-16, h]`. The NE zone covers the top 8 pt of the close button's right third (as on Windows).

Hover/pressed colours:
| Button | normal | hover (fades in `HOVER_S`, instant with Reduce motion) | pressed |
|---|---|---|---|
| Minimize, Maximize/Restore | transparent, glyph `text` (`text_faint` inactive) | `bg_hover`, glyph unchanged | `bg_active`, glyph `text` |
| Close | transparent, glyph `text` / `text_faint` | `CLOSE_HOVER #C42B1C`, glyph white | `CLOSE_PRESSED #A9271A`, glyph white |

---

## 6. Tests

### 6.1 Pure tests in `titlebar.rs` (`#[cfg(test)] mod tests`)
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_and_setting_resolve() {
        assert_eq!(resolve(false, None), (TitlebarMode::Custom, false));
        assert_eq!(resolve(true, None), (TitlebarMode::System, false));
        assert_eq!(resolve(false, Some("1")), (TitlebarMode::System, true));
        assert_eq!(resolve(false, Some(" TRUE ")), (TitlebarMode::System, true));
        assert_eq!(resolve(true, Some("0")), (TitlebarMode::Custom, true));
        assert_eq!(resolve(true, Some("maybe")), (TitlebarMode::System, false));
        assert_eq!(resolve(false, Some("")), (TitlebarMode::Custom, false));
    }

    #[test]
    fn plan_collapses_in_order() {
        let (nw, pw) = (50.0, 120.0);
        let fixed = DIVIDER_W + LOGO_W + GAP + nw + GAP;
        let full = plan(theme::TITLE_DRAG_MIN + fixed + pw, nw, pw);
        assert_eq!(full, TitlePlan { divider: true, logo: true, name: true, project_w: Some(pw), truncated: false });
        let cut = plan(theme::TITLE_DRAG_MIN + fixed + 90.0, nw, pw);
        assert!(cut.truncated && (cut.project_w.unwrap() - 90.0).abs() < 1e-3, "{cut:?}");
        let no_proj = plan(theme::TITLE_DRAG_MIN + fixed + 10.0, nw, pw);
        assert!(no_proj.name && no_proj.project_w.is_none(), "{no_proj:?}");
        let logo = plan(theme::TITLE_DRAG_MIN + DIVIDER_W + LOGO_W + 5.0, nw, pw);
        assert!(logo.logo && !logo.name, "{logo:?}");
        assert_eq!(plan(theme::TITLE_DRAG_MIN + 10.0, nw, pw), TitlePlan::NONE);
        assert_eq!(plan(-5.0, nw, pw), TitlePlan::NONE);
    }

    #[test]
    fn plan_keeps_the_drag_room_and_is_monotonic() {
        let (nw, pw) = (52.0, 200.0);
        let mut last = 0.0f32;
        for i in 0..900 {
            let avail = i as f32;
            let p = plan(avail, nw, pw);
            let w = p.width(nw);
            assert!(p == TitlePlan::NONE || w + theme::TITLE_DRAG_MIN <= avail + 1e-3, "avail {avail}: {p:?} width {w}");
            assert!(w + 1e-3 >= last, "avail {avail}: block got narrower ({last} -> {w})");
            if let Some(pw_shown) = p.project_w {
                assert!(pw_shown >= theme::TITLE_PROJECT_MIN - 1e-3, "avail {avail}: {p:?}");
            }
            last = w;
        }
    }

    #[test]
    fn edge_zones_tile_the_border() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 1000.0));
        let z = edge_rects(r);
        for (a, _, _) in &z {
            assert!(r.contains_rect(*a) && a.width() > 0.0 && a.height() > 0.0, "{a:?}");
        }
        for i in 0..z.len() {
            for j in i + 1..z.len() {
                assert!(z[i].0.intersect(z[j].0).area() <= 0.0, "{:?} overlaps {:?}", z[i], z[j]);
            }
        }
        let dir_at = |p: Pos2| z.iter().find(|(a, _, _)| a.contains(p)).map(|(_, d, _)| *d);
        assert_eq!(dir_at(pos2(2.0, 500.0)), Some(ResizeDirection::West));
        assert_eq!(dir_at(pos2(1598.0, 500.0)), Some(ResizeDirection::East));
        assert_eq!(dir_at(pos2(800.0, 2.0)), Some(ResizeDirection::North));
        assert_eq!(dir_at(pos2(800.0, 998.0)), Some(ResizeDirection::South));
        assert_eq!(dir_at(pos2(2.0, 2.0)), Some(ResizeDirection::NorthWest));
        assert_eq!(dir_at(pos2(1598.0, 2.0)), Some(ResizeDirection::NorthEast));
        assert_eq!(dir_at(pos2(2.0, 998.0)), Some(ResizeDirection::SouthWest));
        assert_eq!(dir_at(pos2(1598.0, 998.0)), Some(ResizeDirection::SouthEast));
        assert_eq!(dir_at(pos2(800.0, 6.0)), None, "the top band is only RESIZE_EDGE_TOP high");
        assert_eq!(dir_at(pos2(20.0, 500.0)), None);
        // every border point belongs to a zone
        for k in 0..=160 {
            let x = k as f32 * 10.0;
            for p in [pos2(x.min(1599.9), 0.1), pos2(x.min(1599.9), 999.9)] {
                assert!(dir_at(p).is_some(), "{p:?}");
            }
        }
        for k in 0..=100 {
            let y = (k as f32 * 10.0).min(999.9);
            for p in [pos2(0.1, y), pos2(1599.9, y)] {
                assert!(dir_at(p).is_some(), "{p:?}");
            }
        }
    }

    #[test]
    fn buttons_send_the_right_commands() {
        assert_eq!(WinButton::Minimize.command(), ViewportCommand::Minimized(true));
        assert_eq!(WinButton::Maximize.command(), ViewportCommand::Maximized(true));
        assert_eq!(WinButton::Restore.command(), ViewportCommand::Maximized(false));
        assert_eq!(WinButton::Close.command(), ViewportCommand::Close);
        assert_eq!(WinButton::max_or_restore(true), WinButton::Restore);
        assert_eq!(WinButton::max_or_restore(false), WinButton::Maximize);
    }
}
```

### 6.2 Headless tests in `titlebar.rs` (`#[cfg(all(test, feature = "mock"))] mod headless_tests`)
Shared setup helper:
```rust
#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use super::*;
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};
    use egui::{Event, Modifiers, PointerButton as PB};

    const W: f32 = 1600.0;

    fn bar(mode: TitlebarMode) -> Headless {
        let mut h = Headless::new();
        h.app.titlebar = mode;
        h.frames(5);
        h.app.load_demo();
        h.settle(6, 40);
        h.commands.clear();
        h
    }
    fn row(h: &Headless) -> Vec<(String, Rect)> {
        let mut r: Vec<(String, Rect)> = visible_texts(&h.last_shapes, h.screen).into_iter().filter(|(_, r)| r.max.y < theme::TOPBAR_MENU_H).collect();
        r.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
        r
    }
    fn btn_center(i: usize) -> Pos2 {
        // 0 = Close, 1 = Maximize/Restore, 2 = Minimize
        pos2(W - theme::TITLEBAR_BTN_W * (i as f32 + 0.5), theme::TOPBAR_MENU_H / 2.0)
    }
    fn has(h: &Headless, c: &ViewportCommand) -> bool {
        h.commands.iter().any(|x| x == c)
    }
    /// A point of the bar with no widget: halfway between the end of the project text and the first right-side text.
    fn empty_spot(h: &Headless) -> Pos2 {
        let r = row(h);
        let proj = r.iter().find(|(t, _)| t.starts_with("Untitled")).expect("project text").1;
        let right = r.iter().filter(|(_, x)| x.min.x > proj.max.x).map(|(_, x)| x.min.x).fold(f32::INFINITY, f32::min);
        pos2((proj.max.x + right) / 2.0, theme::TOPBAR_MENU_H / 2.0)
    }
    // tests below
}
```
Tests (write each as `#[test] fn ...`):
1. `menus_come_first_then_the_title` — `bar(Custom)`; `names[..7]` are the seven menus; "File" has the smallest `min.x` of every text in the row; `x(Help).max < x(BioNet).min < x(project).min`; project text starts with "Untitled" and ends with " \u{2022}" (load_demo makes the document dirty); the project text's `max.x` is smaller than the `min.x` of the switcher segment "Research".
2. `project_name_is_painted_in_the_bar` — `bar(Custom)`; set `h.app.doc.title = "My network".into(); h.settle(3, 20);`; a row text starts with "My network"; the last `ViewportCommand::Title(t)` in `h.commands` equals `h.app.window_title()` (the title is still sent for the taskbar, but the bar does not depend on it).
3. `lesson_title_in_the_bar` — `Headless::with_ref()`, `titlebar = Custom`, `frames(5)`, `h.app.start_lesson(0).unwrap()`, `settle(6, 40)`; a row text equals "Lesson 1" (or the lesson's `number`; use `format!("Lesson {}", h.app.lessons[h.app.lesson.as_ref().unwrap().entry].number)`), and no row text starts with "Untitled".
4. `window_buttons_send_commands` — `bar(Custom)`; `h.click(btn_center(2))` → `has(Minimized(true))`; `h.click(btn_center(1))` → `has(Maximized(true))`; `h.commands.clear(); h.viewport_info.maximized = Some(true); h.frames(2); h.click(btn_center(1))` → `has(Maximized(false))`; `h.click(btn_center(0))` → `has(Close)`; then `h.frames(3)` and assert the app did not panic and (demo is dirty) no assertion about quitting (headless has no backend; the command is what matters).
5. `maximize_button_names_its_state` — `bar(Custom)`; hover `btn_center(1)` and run `h.frames(45)` with the pointer there (use `h.hover(p)` once, then `h.frames(45)`); `collect_texts` contains "Maximize". Move away (`h.hover(pos2(800.0, 500.0))`), set `viewport_info.maximized = Some(true)`, hover again + 45 frames → contains "Restore".
6. `double_click_toggles_maximize` — `bar(Custom)`; `let p = empty_spot(&h); h.click(p); h.click(p);` → `has(Maximized(true))` and not `has(StartDrag)`; `h.commands.clear(); h.viewport_info.maximized = Some(true); h.frames(20);` (longer than the double-click window) `h.click(p); h.click(p);` → `has(Maximized(false))`.
7. `drag_moves_the_window` — `bar(Custom)`; `let p = empty_spot(&h); h.press(p); for k in 1..=10 { h.frame(vec![Event::PointerMoved(p + vec2(3.0 * k as f32, 0.0))]); } h.release(p + vec2(30.0, 0.0));` → `has(StartDrag)`; not `has(Maximized(true))`.
8. `drag_on_the_title_text_moves_too` — same as 7 but `p` = centre of the "BioNet" text rect → `has(StartDrag)` (the title block is hover-only).
9. `menus_still_open` — `bar(Custom)`; click the "File" text centre; `collect_texts` contains "New" and "Ctrl+N"; no `StartDrag` in `commands`.
10. `resize_edges` — `bar(Custom)`; `h.hover(pos2(3.0, 500.0))` → `h.last_cursor == CursorIcon::ResizeHorizontal`; `h.press(pos2(3.0, 500.0))` → `has(BeginResize(ResizeDirection::West))`; `h.release(..)`; `h.hover(pos2(W - 3.0, 997.0))` → `ResizeNwSe`, press → `BeginResize(SouthEast)`; `h.hover(pos2(800.0, 2.0))` → `ResizeVertical`; `h.hover(pos2(theme::RESIZE_EDGE + 6.0, 500.0))` → cursor is none of the four resize cursors. Then `h.commands.clear(); h.viewport_info.maximized = Some(true); h.frames(2); h.hover(pos2(3.0, 500.0));` → cursor not a resize cursor; `h.press(pos2(3.0, 500.0))` → no `BeginResize(_)` in `commands`.
11. `system_mode_is_todays_bar` — `bar(System)`; row has no "BioNet" and no text starting with "Untitled"; the right-most row text is a switcher segment ("Research"); `h.hover(pos2(3.0, 500.0))` → cursor not a resize cursor; clicking `pos2(W/2.0, 18.0)` twice → no `Maximized(_)`, no `StartDrag`.
12. `narrow_900_fits` — `bar(Custom)` then `h.set_width(900.0); h.settle(6, 40);` (note `W` is 1600 in helpers; compute button rects with 900 here); row texts all inside `[0, 900]`, pairwise non-overlapping, the seven menus present and not shortened (no text ends with '\u{2026}' among the menus); clicking the close button centre `pos2(900.0 - 23.0, 18.0)` → `has(Close)`.
13. `narrow_with_practice_offer_fits` — `crate::polish_shots::build("pb_engine_hung", ThemeChoice::Dark)` (check `build` is `pub`; it is at polish_shots.rs:61), `h.set_width(900.0); h.settle(4, 20);`; the practice offer is now an icon (no row text equals `USE_PRACTICE_NOW`); the seven menus present; no overlaps in the row.
14. `close_hover_is_red_with_reduce_motion` — `bar(Custom)` with `h.app.settings.reduce_motion = true; h.app.apply_settings_pending = true;` before the settle; `h.hover(btn_center(0)); h.frames(1);` `let img = crate::shot::render(&h);` pixel at `(W as usize - 4, 30)` equals `[0xC4, 0x2B, 0x1C, 255]` (index `img.px[y * img.w + x]`). (Point chosen inside the close button, off the glyph, below the NE zone.)

### 6.3 Existing tests changed
- `shot.rs::file_menu_is_first` rewritten (§4.11 d).
- `shot.rs` scenes `titlebar_1180`, `titlebar_system` added; `settings` expected text extended. These run inside `all_scenes` / `all_scenes_light` (slow: they raster every scene; run them once in step 7, not per edit).
- `settings.rs::system_titlebar_default_per_platform` added.

---

## 7. Out of scope
No protocol, engine, file-format, installer or icon-asset change. No runtime `ViewportCommand::Decorations` toggling (§3.3).

---

## 8. Ordered implementation steps

Step 1 — constants, settings, helpers (no behaviour change yet).
- Edit `theme.rs` (§3.5), `widgets.rs` (§4.9), `settings.rs` (§4.8 a and c; add the parameter and the WINDOW section of b), `app.rs` §4.6 e (pass `false` for now if the field does not exist yet — or do step 2 in the same batch; recommended: do steps 1-4 as one batch).

Step 2 — `titlebar.rs` + `lib.rs` (§4.1, §4.2, pure tests §6.1).

Step 3 — wiring: `menubar.rs` (§4.4), `filemenu.rs` (§4.5), `app.rs` (§4.6 a-d), `main.rs` (§4.7).

Step 4 — `headless.rs` (§4.10).
- Verify steps 1-4: `cd /mnt/c/code/BioNet && dn1-build check`. Fix all errors from one run. Then:
  `cargo nextest run -p bionet-app titlebar::tests settings` (dn1, test target dir, §1.3).

Step 5 — headless tests (§6.2).
- `dn1-build check`, then `cargo nextest run -p bionet-app titlebar file_menu_is_first open_file_menu_shows_shortcuts topbar_fits settings_below_the_menu hung_engine one_primary_entry_point`.
- If a headless test fails, read the failure and fix the CODE when the code disagrees with §3/§5; fix the TEST only when its geometry assumption is wrong (e.g. `empty_spot` lands on a widget) and record that under Deviations.

Step 6 — `shot.rs` (§4.11).
- `dn1-build check`, then `cargo nextest run -p bionet-app file_menu_is_first topbar_fits`.

Step 7 — screenshots (slow): `cargo nextest run -p bionet-app all_scenes all_scenes_light panel_sizes_stable polish_scenes`. The PNGs land in `$TMPDIR/bionet-ui-shots/{dark,light}/` on dn1 (`std::env::temp_dir()`; `rs-env.sh` sets `TMPDIR`). Copy `titlebar_1180.png`, `titlebar_system.png`, `ws_lab.png`, `topbar_narrow.png` from both folders to `/mnt/c/code/BioNet/.scratch/screenshots/titlebar-shots/{dark,light}/` (`scp dn1:<path> ...`) and look at them with the Read tool: menus leftmost, divider + logo + "BioNet" + shortened name, empty gap, switcher, pill, gear, three window buttons flush top-right; system scene unchanged from today.

Step 8 — final gate, once, concurrently:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet
(CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > $TMPDIR/bn-titlebar-clippy.log 2>&1; echo "clippy exit $?" >> $TMPDIR/bn-titlebar-clippy.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app > $TMPDIR/bn-titlebar-test.log 2>&1; echo "tests exit $?" >> $TMPDIR/bn-titlebar-test.log) &
wait
grep -E "^(warning|error)" $TMPDIR/bn-titlebar-clippy.log | grep -E "titlebar|filemenu|menubar|settings|headless|shot|theme|widgets|main|app\.rs" | head -40
tail -3 $TMPDIR/bn-titlebar-clippy.log
grep -E "FAIL|panicked|Summary" $TMPDIR/bn-titlebar-test.log | head -40
EOF
```
- No new clippy warnings in the touched files (pre-existing warnings elsewhere are not yours). All bionet-app tests pass. Summarise; do not paste logs.
- Do not run `dn1-build release`, `scripts/build-release.ps1` or the installer script unless the user asks.

Step 9 — write the hand-over (your final message): what changed, the files, test results, the Deviations, and the user checklist of §9 verbatim.

---

## 9. Manual checklist for the user (Windows; only the user can see the real window)

Get a build the usual way (e.g. `scripts/fetch-windows-dev.sh` in WSL, then `scripts\run.ps1` in PowerShell). Then check, in this order (the first three matter most):
1. Top row: File is the first thing on the left; then a thin divider, the small purple mark, "BioNet" and the project name; the Windows title bar is gone; minimise / maximise / close at the top right; close turns red on hover.
2. Move: drag the empty part of the bar (and the "BioNet" text) — the window moves; drag to the top edge → maximises; drag to a side → snaps; drag down from maximised → restores. Double-click the empty bar → maximise / restore.
3. Resize: every edge and corner shows a resize cursor and resizes; nothing happens at the edges while maximised. Maximised window does not cover the taskbar.
4. Buttons: minimise, maximise ↔ restore (icon changes), close. With unsaved changes, close asks "Save your changes?" as before.
5. Right-click the empty bar → Minimize / Maximize (Restore) / Close.
6. Keyboard: Alt+F4 closes (with the save prompt when needed); Win+Up / Win+Down / Win+Left / Win+Right snap; Alt+Space opens the system menu (U2); Win+Z (U3).
7. Look: shadow around the window; rounded corners on Windows 11 (U1); a 1 px dark line at the very top is a known winit artefact. Click another window → the title text dims (U4).
8. Two monitors with different scaling: move the window across; the bar, buttons and edges keep their size relative to the text.
9. Narrow the window to its minimum: menus stay complete; the project name shortens with "…", then the name parts disappear; buttons never overlap.
10. Recovery: Edit → Settings… → WINDOW → tick "Use the system title bar", restart → the Windows title bar is back and the menu row looks exactly as before. Untick + restart → custom bar again. Emergency: in PowerShell `$env:BIONET_SYSTEM_TITLEBAR = "1"; .\scripts\run.ps1` (permanently: `setx BIONET_SYSTEM_TITLEBAR 1`, then start BioNet from a new shell or the Start menu); the Settings window then shows the orange note that the variable decides.

If 2 or 3 does not work, use 10 and report which item failed.

---

## 10. Definition of done, risks, uncertainties

Done when:
- In custom mode (headless default, Windows default) the top row is: seven menus (File first, left-most painted text), divider, logo, "BioNet", project with " •" when unsaved, empty drag room, switcher, pill, gear, Minimize, Maximize/Restore, Close; no overlaps at 900–1600 pt; collapse order as §3.6.
- `main.rs` creates the window undecorated in custom mode and decorated in system mode; the title command is still sent.
- Window buttons, double-click, drag, right-click menu and resize edges emit exactly the commands of §4.2 (headless tests 4–10 pass); edges off when maximised/fullscreen.
- System mode (setting or `BIONET_SYSTEM_TITLEBAR=1`) shows today's bar unchanged (test 11, `file_menu_is_first` System branch, `titlebar_system` scene).
- Settings window has the WINDOW section; `settings.json` persists `system_titlebar`; default `!cfg!(windows)`.
- All bionet-app tests pass on dn1; no new clippy warnings in touched files; screenshots of step 7 looked at; Deviations recorded; hand-over contains §9.

Risks:
- R1 Edge strips and the bar's drag region fight with widgets near the window border (palette at the left edge, dock scrollbars at the right edge, status bar at the bottom): the outer 8 pt of those become resize zones; egui's interact radius (5 pt) can widen the zone where no widget is under the pointer. Test 10 guards the inner side; the user checks feel (§9.3).
- R2 Foreground area above dialogs and popups: a menu or dialog that touches the window edge loses its outer 8 pt to resizing. Accepted.
- R3 Windows-only behaviours (U1–U5) cannot be tested on dn1. The setting and env var are the fallback.
- R4 `StartDrag` is only honoured when the window has focus (egui-winit checks `has_focus`); the first press on an unfocused window focuses it and the drag works from the next press on some systems. Accepted (same as egui's example).
- R5 Width estimates of §3.6 are estimates; the algorithm uses measured widths, so only the `titlebar_1180` scene expectation may need the 1280 fallback (§4.11 c).
- R6 Taskbar/Alt+Tab icon is still eframe's default egui logo (`NativeOptions` sets none). Not part of this request; a later task can add `with_icon` from a real asset.
- R7 macOS/Linux with the custom bar ticked off-default: works through the same egui commands but is not designed for (no traffic lights on macOS). Default there is the system bar.

What the user should check by hand first: §9 items 1, 2 and 3 (layout, move/snap/double-click, resize). If any fails, item 10 restores today's behaviour without a new build.

---

## Executor notes

Deviations from the plan (smallest change each):
1. Deviations are recorded here, not in `README-lane.md` (instruction from the caller).
2. Dock-width fix merged first: `system_titlebar` was added AFTER `dock_width` in `Settings` and `Default`; the new assertion sits next to the existing `dock_width == None` one in `old_settings_file_loads_new_fields_default`.
3. Test 11 `system_mode_is_todays_bar`: the plan said the right-most row text is the switcher segment "Research". In the row the engine pill text ("Mock engine") is right of the switcher, so the test now asserts "Research" is one of the last two row texts and that no window buttons or title block exist.
4. Test 13 `narrow_with_practice_offer_fits` failed with the plan's algorithm: at 900 pt with the practice offer shown (pill "Starting engine..."), the right cluster (window buttons 138 + gear + pill + offer icon + switcher) was about 40 pt too wide, so the switcher's "Learn" overlapped the menu "Help". Fix: `splash::engine_pill_sized(.., compact)` (new; `engine_pill` is a wrapper with `compact = false`) draws the pill as a 30 pt icon-only pill with the text in its tooltip. `menu_bar` uses it only when the custom bar is below `TITLEBAR_COMPACT_W` AND the practice-engine offer is showing. File touched beyond the plan's list: `src/splash.rs`.
5. The plan's 6.2 tests were written as in the plan otherwise; `Modifiers` and `PointerButton` imports in `headless_tests` were dropped (unused). A small `drag_from` helper and `is_resize` helper were added to the test module.
