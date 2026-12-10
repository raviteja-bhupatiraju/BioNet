# Plan: right dock ("side panel") width that stays where the user puts it

Audience: a Sonnet executor with no other context. Follow this file top to bottom. Every design decision is made here. Where the plan gives code, copy it. Where it gives a number, use exactly that number. If something cannot work as written (an API differs, a line moved), make the smallest change that keeps the behaviour described here, and list it under "Deviations" in your final report. Do not redesign.

Crate: `crates/bionet-app` (egui/eframe `=0.37.0`). Repo root: `/mnt/c/code/BioNet` (not a git repository: there is no `git diff`/`git stash`, so take the backup in step 0).

User report (Windows): "the right panel size behaviour is unintuitive: width resets or jumps." That is all we know. Section 1 lists every code path that changes the width on its own, with evidence.

---

## 1. Evidence: what makes the dock width reset or jump

Line numbers are from the tree as of 2026-11-14. egui/eframe paths are in `~/.cargo/registry/src/index.crates.io-*/egui-0.37.0/src/` (and `eframe-0.37.0/src/`) on dn1; I read them there.

### 1.1 How the dock is built today
- `app.rs:41-51`: `DOCK_MIN_W = 280`, `DOCK_DEFAULT_W = 460`, `DOCK_MAX_FRACTION = 0.45`, `dock_max_width(screen_w) = (screen_w * 0.45).max(DOCK_MIN_W)`.
- `app.rs:1004`: `let screen_w = ctx.content_rect().width();` (in points, so it depends on text size / zoom).
- `app.rs:1120-1124`: `egui::Panel::right("sidedock").resizable(true).default_size(DOCK_DEFAULT_W).min_size(DOCK_MIN_W).max_size(dock_max_width(screen_w))`.
- `app.rs:1126-1137`: the content is laid out in a child `Ui` clipped to the panel rect, and the panel is told it used exactly that rect, so content cannot widen the dock.
- `app.rs:1139-1146`: `self.dock_rect = side.response.rect` (the outer rect), or `Rect::NOTHING` when the dock is hidden.
- How egui 0.37 keeps a panel's width (verified in `containers/panel.rs`):
  - `PanelState { pub outer_rect: Rect }` (`panel.rs:43-51`), stored with `ctx.data_mut(|d| d.insert_persisted(id, state))` (`:63-65`), loaded with the public `PanelState::load(ctx, id)` (`:53-55`). It is re-exported as `egui::PanelState` (`lib.rs:483-490`).
  - Panel id = `parent_ui.scope_id().with_salt(self.id_salt)` (`:974-976`), with `id_salt = IdSalt::new(id_salt)` set in `Panel::new` (`:297`). The resize handle id is `id.with("__resize")` (`:36-38`, `:967-969`).
  - Width used each frame: `outer_size()` (`:1113-1127`) = the stored `PanelState` width, else `default_size`, **clamped to the size range**. `show_inside_dyn` also clamps the range max to the available width (`:703-710`).
  - Storing (`:907-922`): on **every frame that is not mid-drag**, egui stores the rect it actually showed. So a width that was clamped for one frame **becomes** the stored width.
  - Double-click on the handle (`:748-755`) only toggles `is_expanded`, which is `None` for a plain `Panel::show` (`:425-427`). On our panel a double-click does nothing.
- Persistence across launches: `crates/bionet-app/Cargo.toml` uses `eframe = "=0.37.0"` with default features. eframe's defaults (`eframe-0.37.0/Cargo.toml:61-72`) do not include `persistence`. `cargo tree -e features -i egui` on dn1 shows only `bytemuck, default_fonts, monochrome_emoji_fonts`. `eframe_app.rs` has no `save()`. So egui memory is never written to disk.
- Settings (`settings.rs:6-21`, **not** `storage.rs`; `storage.rs` only has `Paths`, `read_json`, `write_json`) has no dock width field.

### 1.2 Candidate causes

| # | Candidate | Verdict | Evidence |
|---|---|---|---|
| C1 | Width not kept across launches | **CONFIRMED** | No eframe `persistence` feature, no `App::save` (`eframe_app.rs`), no field in `Settings` (`settings.rs:8-21`). Each launch starts at `default_size(460)` (`panel.rs:1119-1120`). |
| C2 | Window gets narrower (restore-down, Aero Snap to half screen, a smaller monitor), the dock is clamped to 45 %, and it **stays** clamped when the window grows again | **CONFIRMED** | `max_size(dock_max_width(screen_w))` (`app.rs:1124`) → `outer_size` clamps (`panel.rs:1126`) → the clamped rect is stored every non-drag frame (`panel.rs:907-922`) → next frames read the clamped width. Example: 1920-pt window snapped to 960 → cap 432 → the 460 dock becomes 432 and stays 432 after maximising. Any window under 1022 pt makes the default 460 shrink for good. |
| C3 | Settings > Text size, or egui's built-in Ctrl+Plus / Ctrl+Minus UI zoom, makes the window narrower *in points*, so C2 happens | **CONFIRMED** (same mechanism) | `settings::apply_to_ctx` → `ctx.set_zoom_factor(text_scale)` (`settings.rs:79-82`); egui's `zoom_with_keyboard` is on by default (`egui memory/mod.rs:336`, run in `context.rs:2931-2933`; BioNet never turns it off). 1600 px at 160 % = 1000 pt → cap 450 → stored. |
| C4 | Switching workspace (Learn/Lab/Research, Ctrl+1/2/3) changes the width | **REFUTED** for the width itself | One panel id `"sidedock"` in every workspace (`app.rs:1120`). `set_workspace`/`enter_workspace`/`workspace_defaults` (`workspace.rs:154-192`) change only `workspace`, `problems_open` and `dock_tab`. `PanelVis` (`workspace.rs:95-106`) is per workspace, but all three default to `side: true`. Visible side effect: a different tab set (`dock_tabs`, `workspace.rs:136-145`) → C9. |
| C5 | Entering or leaving a lesson changes the width | **REFUTED** for the width | `workspace_tick` (`workspace.rs:194-209`) and `tutorial::set_active` (`tutorial/mod.rs:348-378`) switch workspace and dock tab only. `start_lesson`/`leave_lesson` set `dock_tab` (`lesson/run.rs:231`, `:276`). Side effect: C9. |
| C6 | Dock hidden (View > Panels > Side panel) and shown again restarts at the default | **REFUTED** within a session; **CONFIRMED** across launches via C1 | `PanelState` stays in `IdTypeMap`; it is only trimmed when memory is serialised (`util/id_type_map.rs:732-760`), which never happens here. |
| C7 | The dock grows to its content while a run is live | **REFUTED** (already fixed) | Clipped child (`app.rs:1126-1137`), guarded by `shot.rs:676-719` `dock_keeps_dragged_width_while_running` and `polish_shots.rs:289-307`. |
| C8 | Double-click on the resize edge does nothing (users expect "reset") | **CONFIRMED** | `panel.rs:748-755`: only toggles `is_expanded`, which is `None` for `show()`. |
| C9 | The tab row jumps on its own: at widths where not all labels fit, only the **selected** tab keeps its label (`widgets.rs:226-236`), so every change of the selected tab moves every tab. The selected tab is also changed by code: lesson start → Lesson (`lesson/run.rs:231`), lesson end → Inspector (`:276`), leaving Learn (`tutorial/mod.rs:373-374`), Help > Component docs (`filemenu.rs:454`), workspace defaults (`workspace.rs:181-191`) | **CONFIRMED** | `widgets.rs:230-236`: `let one: Vec<bool> = items.iter().map(|(v, ..)| *v == *value).collect();`. Together with C2/C3 (the dock is pushed under ~420 pt) this reads as "the dock jumped". |
| C10 | Minimising the window on Windows runs a frame with a 0-width screen and clamps the dock | **REFUTED** | eframe skips the UI pass for an invisible/minimised root viewport (`eframe native/wgpu_integration.rs:703`, `:726` → `update_logic_only`; `epi_integration.rs:377-383` "No egui pass is run"), and egui-winit sets `screen_rect` only when the size is positive (`egui-winit lib.rs:332`). The fix below makes this harmless anyway. |
| C11 | The width is in points, so resizing the window changes the canvas/dock ratio | **By design, kept** | Side panels in desktop apps (VS Code, Visual Studio, Office) keep their width when the window is resized and let the main area absorb the change. Points (not a fraction) also keep the dock's text layout the same at every text size. |
| C12 | Minimum too small or too large | **REFUTED** as a cause | 280 pt leaves 256 pt inside the 12-pt margins: the Inspector sliders and Problems cards still fit. This is a lower bound for dragging, not a jump. Kept. |

The likeliest things the user saw on Windows: C1 (every launch back at 460), C2 (Snap/restore/maximise leaves a narrower dock), C3 (text size), C9 (tabs shuffle when a lesson starts or ends), and C8 (double-click does nothing).

---

## 2. Intended behaviour (the rules we build)

R1. **One width for the whole app.** The width you drag is the width in Learn, Lab and Research, and in and out of lessons. There is no per-workspace width: a lesson switches the workspace to Learn by itself (`workspace_tick`), so a per-workspace width would make the dock jump whenever a lesson starts or ends. That is the bug we are removing.

R2. **Remembered across launches.** When you release the drag, the width is saved in `settings.json` as `"dock_width": <points>`. A missing key (old files, first run) means the default.

R3. **The window limits the width only for a while.** The dock shows at `clamp(chosen, DOCK_MIN_W, dock_max_width(window width))`. When the window, the text size or the UI zoom makes room again, the dock goes back to the chosen width. A clamped width is never saved as your choice. Only a drag (or a screen-reader resize) changes the choice. If you drag while the window is narrow, that new width is your choice.

R4. **Nothing else changes the width**: switching workspace, starting/leaving a lesson, changing tabs, running/pausing the simulation, hiding and showing the dock, changing the theme.

R5. **Reset**: double-click the dock's resize edge, or use View > Panels > **Reset side panel width**. Both go back to `DOCK_DEFAULT_W` (460) and clear the saved value. The menu command also shows the dock if it was hidden. No new keyboard shortcut: BioNet's single-key shortcuts are taken, Ctrl+0 is egui's zoom reset, and the menu can be reached with the keyboard.

R6. **First run**: 460 pt (fits every tab label in every workspace; `app.rs:42-44`), clamped by R3. It is fixed, not a fraction of the window, so the tab labels fit wherever there is room.

R7. **Limits**: min 280 pt (C12). Max 45 % of the window (keeps the canvas at least 55 % minus the left panel; `polish_shots.rs:297-298` checks the canvas stays wider than 400 pt). The saved value is limited to [280, 4000] when it is read (a corrupt file cannot make a 1e9 dock).

R8. **The tab row never rearranges by itself.** Which tabs show a label depends only on the dock width and the tab list, never on the selected tab. Labels are kept for the longest run of tabs from the left whose labels fit, and the rest are icon-only (tooltip and accessibility name keep the label). The row changes only when the width or the tab list changes. At 460 pt every tab list fits, so with R3 this happens only while you drag narrower or the window is narrow.

---

## 3. Design

### 3.1 Mechanism
egui stores the width it last *showed*. We keep the user's *choice* in `Settings::dock_width: Option<f32>` (None = default). Each frame:

1. `shown = dock::shown_width(dock::preferred(settings.dock_width), screen_w)`.
2. Before `Panel::show`: `dock::prime(ctx, id, shown)` writes `egui::PanelState` with that width, so egui starts from our width instead of its last clamped one. During a drag egui ignores the stored state and follows the pointer (`panel.rs:760-771`), so priming does not get in the way of dragging.
3. Build the panel with `.default_size(shown).size_range(Rangef::new(DOCK_MIN_W, dock_max_width(screen_w)))`.
4. After `show`: read the resize handle's response (`ctx.read_response(resize_id)`):
   - double-clicked → reset (R5);
   - drag stopped → `settings.dock_width = Some(actual.round())` and write settings.json;
   - dragged → `settings.dock_width = Some(actual)` (memory only);
   - otherwise, if the panel's actual width differs from the expected `shown.min(available)` by more than 1 pt, an AccessKit (screen reader) resize happened: treat it as "drag stopped".

Verified APIs (egui 0.37.0): `egui::PanelState { pub outer_rect: Rect }`; `IdTypeMap::get_persisted::<T>(&mut self, Id) -> Option<T>` and `insert_persisted(&mut self, Id, T)` (without the `persistence` feature `T: 'static + Any + Clone + Send + Sync`, `id_type_map.rs:50-54`); `Context::data_mut`; `Context::read_response(Id) -> Option<Response>`, which after a widget was created this pass returns this pass's flags (`context.rs:1637-1665`); `Response::{dragged, drag_stopped, double_clicked}` (`response.rs:241, 489, 501`); `Ui::scope_id`; `Id::with_salt(IdSalt)` and `Id::with` (`id.rs:121-140`); `egui::IdSalt::new` (`lib.rs:509`); `egui::Rangef::new`; `Panel::size_range(impl Into<Rangef>)` (`panel.rs:397-405`, clamps the default into the range). **Unverified (private egui detail, protected by a `debug_assert!` and the tests):** the panel id formula and the `"__resize"` suffix. Both are private in 0.37 and could change in another egui version.

### 3.2 Files touched

| File | Change | Shared with ui-titlebar? |
|---|---|---|
| `src/dock.rs` (new) | all dock-width logic plus tests | no |
| `src/lib.rs` | one new line `pub mod dock;` | maybe (one-line add) |
| `src/settings.rs` | new field `dock_width` (appended last), `Default`, `sanitized`, tests | **yes**: the titlebar plan also adds settings |
| `src/app.rs` | only the sidedock block (`let side = {` … `let side = match side {…}`) and the doc comment on `DOCK_DEFAULT_W` | **yes**: titlebar edits the top panels (`app.rs:977-997`) and maybe `startup` |
| `src/filemenu.rs` | one `MenuAction` variant and one `apply_menu` arm | **yes**: titlebar edits `menu_bar()` in the same file |
| `src/menubar.rs` | two rows in `MENU` (View > Panels) and the two test lists | maybe |
| `src/widgets.rs` | `tabs()` label rule plus a pure helper and tests | no |
| `src/sidedock.rs` | one stale comment | no |
| `src/headless.rs` | two helpers: `drag_dock_edge`, `double_click_dock_edge` | no |
| `src/shot.rs` | `dock_keeps_dragged_width_while_running` uses the helper and checks the saved width | no |

Do not touch `main.rs`, `eframe_app.rs`, `theme.rs`, or the top panels in `app.rs`.

### 3.3 Sequencing with `docs/plans/ui-titlebar.md`
- There is no git, so the two executors **must not run at the same time in `/mnt/c/code/BioNet`** (they would overwrite each other's files, and `dn1-build` syncs the whole folder to the same `dn1:~/code/BioNet`). Run this plan first (it is smaller and self-contained), then the titlebar plan.
- If the titlebar work has already landed when you start: re-read `settings.rs`, `app.rs`, `filemenu.rs` and `menubar.rs`, find every anchor below **by its text, not its line number**, keep the titlebar's fields and code, and still append `dock_width` as the **last** field of `Settings` and the last line of its `Default`.
- For the titlebar executor (repeat this in your report): `Settings` gains `dock_width` last. Add new fields after it. `settings::tests::old_settings_file_loads_new_fields_default` gains one `assert_eq!(s.dock_width, None);` line, so add your own asserts next to it and do not replace the test. In `app.rs` this plan changes only the sidedock block, which is far from the top panels.

---

## 4. Exact changes

### Step 0: backup and baseline (no code edits)
```bash
mkdir -p /mnt/c/code/BioNet/.scratch/dock-width-backup
cd /mnt/c/code/BioNet/crates/bionet-app/src
cp lib.rs settings.rs app.rs filemenu.rs menubar.rs widgets.rs sidedock.rs headless.rs shot.rs /mnt/c/code/BioNet/.scratch/dock-width-backup/
cd /mnt/c/code/BioNet && dn1-build check
```
Then start the baseline full suite in the background (to know which failures already exist):
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test nice -n 19 cargo nextest run -p bionet-app --no-fail-fast > /tmp/dockw-baseline.txt 2>&1; tail -n 30 /tmp/dockw-baseline.txt
EOF
```
Record the failing test names, if any, from the summary. Do not fix them.

### Step 1: harness helpers and baseline experiment (tests first)

**1a. `src/headless.rs`**: add these two methods inside `impl Headless`, right after `pub fn key(...)`. `Event`, `PointerButton`, `Modifiers` and `pos2` are already imported at the top of the file.
```rust
    /// Drag the right dock's resize edge (its left edge) by `delta` points, as a user does (negative = wider),
    /// release, move the pointer away, run 3 frames and return the dock's width.
    pub fn drag_dock_edge(&mut self, delta: f32) -> f32 {
        let d = self.app.dock_rect;
        let (y, x0) = (d.center().y, d.min.x);
        let x1 = x0 + delta;
        let mv = |x: f32| Event::PointerMoved(pos2(x, y));
        let btn = |x: f32, pressed: bool| Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![mv(x0)]);
        self.frame(vec![btn(x0, true)]);
        for k in 1..=10 {
            self.frame(vec![mv(x0 + delta * k as f32 / 10.0)]);
        }
        self.frame(vec![btn(x1, false)]);
        self.frame(vec![mv(x1 - 300.0)]);
        self.frames(3);
        self.app.dock_rect.width()
    }

    /// Double-click the right dock's resize edge, move the pointer away and run 3 frames.
    pub fn double_click_dock_edge(&mut self) {
        let d = self.app.dock_rect;
        let p = pos2(d.min.x, d.center().y);
        let btn = |pressed| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![btn(true)]);
            self.frame(vec![btn(false)]);
        }
        self.frame(vec![Event::PointerMoved(pos2(p.x - 300.0, p.y))]);
        self.frames(3);
    }
```

**1b. `src/shot.rs`**: in `fn dock_keeps_dragged_width_while_running` (around line 678), replace the block from `let (y, x0) = (d.center().y, d.min.x);` through `let w0 = h.app.dock_rect.width();` with:
```rust
                let w0 = h.drag_dock_edge(delta);
```
Then remove the now unused `use egui::{Event, PointerButton};` line in that test. Leave everything else as it is (the saved-width check comes in step 6).

**1c. `src/lib.rs`**: add a new line right after `pub mod guide;`:
```rust
pub mod dock;
```

**1d. Create `src/dock.rs`** with only the baseline tests for now (step 2 adds the code above them):
```rust
//! Width of the right dock ("side panel"). Plan: docs/plans/ui-dock-width.md.

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::app::{dock_max_width, DOCK_DEFAULT_W};
    use crate::headless::Headless;
    use crate::workspace::{Panel, Workspace};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0
    }

    /// 1600-wide window, demo loaded, dock dragged 140 pt wider. Returns (harness, dragged width).
    fn dragged(mut h: Headless) -> (Headless, f32) {
        h.frames(5);
        h.set_width(1600.0);
        h.app.load_demo();
        h.settle(10, 60);
        let before = h.app.dock_rect.width();
        let w0 = h.drag_dock_edge(-140.0);
        assert!(w0 > before + 100.0, "the drag did not widen the dock: {before} -> {w0}");
        (h, w0)
    }

    #[test]
    fn dock_width_survives_workspace_switches() {
        let (mut h, w0) = dragged(Headless::new());
        for w in [Workspace::Research, Workspace::Learn, Workspace::Lab, Workspace::Research, Workspace::Learn, Workspace::Lab] {
            h.app.set_workspace(w);
            h.frames(4);
            let got = h.app.dock_rect.width();
            assert!(near(got, w0), "{w:?}: dock {got}, dragged {w0}");
        }
    }

    #[test]
    fn dock_width_survives_lessons() {
        for start in [Workspace::Lab, Workspace::Research, Workspace::Learn] {
            let (mut h, w0) = dragged(Headless::with_ref());
            h.app.set_workspace(start);
            h.frames(3);
            h.app.start_lesson(0).unwrap();
            h.frames(4);
            assert!(near(h.app.dock_rect.width(), w0), "{start:?}: in the lesson {} vs {w0}", h.app.dock_rect.width());
            h.app.leave_lesson();
            h.frames(4);
            assert!(near(h.app.dock_rect.width(), w0), "{start:?}: after the lesson {} vs {w0}", h.app.dock_rect.width());
        }
    }

    #[test]
    fn dock_width_comes_back_after_a_narrow_window() {
        let (mut h, w0) = dragged(Headless::new());
        for narrow in [1000.0f32, 700.0] {
            h.set_width(narrow);
            h.frames(3);
            let got = h.app.dock_rect.width();
            assert!(near(got, dock_max_width(narrow)), "at {narrow}: dock {got}, cap {}", dock_max_width(narrow));
        }
        h.set_width(1600.0);
        h.frames(3);
        assert!(near(h.app.dock_rect.width(), w0), "after growing again: {} vs {w0}", h.app.dock_rect.width());
        // a drag while the window is narrow is the new choice
        h.set_width(1000.0);
        h.frames(3);
        let w1 = h.drag_dock_edge(100.0);
        assert!(w1 < dock_max_width(1000.0) - 50.0, "narrowing drag at 1000: {w1}");
        h.set_width(1600.0);
        h.frames(3);
        assert!(near(h.app.dock_rect.width(), w1), "the narrow-window drag is kept: {} vs {w1}", h.app.dock_rect.width());
    }

    #[test]
    fn double_click_on_the_edge_resets_the_width() {
        let (mut h, _) = dragged(Headless::new());
        h.double_click_dock_edge();
        assert!(near(h.app.dock_rect.width(), DOCK_DEFAULT_W), "after double-click: {}", h.app.dock_rect.width());
    }

    #[test]
    fn hidden_dock_keeps_its_width() {
        let (mut h, w0) = dragged(Headless::new());
        h.app.toggle_panel(Panel::SidePanel);
        h.frames(3);
        assert!(h.app.dock_rect.width() <= 0.0);
        h.app.toggle_panel(Panel::SidePanel);
        h.frames(3);
        assert!(near(h.app.dock_rect.width(), w0), "{} vs {w0}", h.app.dock_rect.width());
    }

    #[test]
    fn dock_width_steady_while_running() {
        let (mut h, w0) = dragged(Headless::new());
        h.app.transport.running = true;
        for _ in 0..12 {
            h.frames(10);
            assert!(near(h.app.dock_rect.width(), w0), "{} vs {w0}", h.app.dock_rect.width());
        }
    }
}
```
**Verify (baseline experiment):** `cd /mnt/c/code/BioNet && dn1-build check`, then
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast dock:: shot::tests::dock_keeps 2>&1 | tail -n 40
EOF
```
Expected on the unfixed code: `dock_width_comes_back_after_a_narrow_window` **fails** (the dock stays at 450 after growing, which proves C2) and `double_click_on_the_edge_resets_the_width` **fails** (C8). The others pass (C4-C7 refuted). Put the actual pass/fail list in your report as the experiment result. If one of the "expected pass" tests fails, note the message and carry on: the fix below sets the width every frame, which covers those paths too.

### Step 2: `src/dock.rs` logic
Put this **above** the `headless_tests` module, replacing the one-line `//!` header:
```rust
//! Width of the right dock ("side panel"). Plan: docs/plans/ui-dock-width.md.
//!
//! The width the user drags is the width shown: in every workspace, in and out of lessons, while running, after
//! the window (or the text size) made it narrower for a while, and at the next launch (`Settings::dock_width`).
//! egui itself keeps the width the panel was last *shown* at (`egui::PanelState`), so one narrow frame would clamp
//! it for good. We keep the choice ourselves and write the width to show into egui's state before every frame.
use crate::app::{dock_max_width, BioNetApp, DOCK_DEFAULT_W, DOCK_MIN_W};
use crate::workspace::Panel;

/// Id salt of the dock's `egui::Panel::right`.
pub const PANEL_SALT: &str = "sidedock";
/// Largest width accepted from settings.json (a corrupt file must not make a huge dock).
pub const SAVED_MAX_W: f32 = 4000.0;

/// The id egui 0.37 gives `Panel::right(PANEL_SALT)` shown in `ui` (`Panel::id`: `ui.scope_id().with_salt(IdSalt::new(salt))`).
/// This is also the key of its `egui::PanelState`.
pub fn panel_id(ui: &egui::Ui) -> egui::Id {
    ui.scope_id().with_salt(egui::IdSalt::new(PANEL_SALT))
}

/// The panel's resize handle (egui 0.37 `panel.rs` `resize_widget_id`: `id.with("__resize")`).
pub fn resize_id(panel: egui::Id) -> egui::Id {
    panel.with("__resize")
}

/// The width the user chose (outer width in points, margins included); `DOCK_DEFAULT_W` until they drag.
pub fn preferred(saved: Option<f32>) -> f32 {
    saved.unwrap_or(DOCK_DEFAULT_W)
}

/// The width the dock shows at in a window `screen_w` points wide: the choice, clamped to what the window allows.
pub fn shown_width(pref: f32, screen_w: f32) -> f32 {
    pref.clamp(DOCK_MIN_W, dock_max_width(screen_w))
}

/// A width read from settings.json: not finite -> None (default); otherwise limited to [DOCK_MIN_W, SAVED_MAX_W].
pub fn sanitize(saved: Option<f32>) -> Option<f32> {
    saved.filter(|w| w.is_finite()).map(|w| w.clamp(DOCK_MIN_W, SAVED_MAX_W))
}

/// Before `Panel::show`: make egui start this frame at `width` (it otherwise reuses the last width it showed).
/// A drag in progress is not affected: egui follows the pointer then.
pub fn prime(ctx: &egui::Context, panel: egui::Id, width: f32) {
    ctx.data_mut(|d| {
        let outer_rect = match d.get_persisted::<egui::PanelState>(panel) {
            Some(s) => egui::Rect::from_min_max(egui::pos2(s.outer_rect.max.x - width, s.outer_rect.min.y), s.outer_rect.max),
            None => egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 1.0)),
        };
        d.insert_persisted(panel, egui::PanelState { outer_rect });
    });
}

/// What the user did to the dock's edge this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeEvent {
    None,
    /// Mid-drag: the width now (not saved yet).
    Dragging(f32),
    /// Drag released, or a screen-reader resize: the width to keep and save.
    Released(f32),
    /// Double-click: back to the default.
    Reset,
}

/// Read after `Panel::show`. `expected` = the width we asked for, limited to the room there was
/// (`shown.min(available)`); `actual` = the panel's outer width this frame.
pub fn edge_event(ctx: &egui::Context, panel: egui::Id, expected: f32, actual: f32) -> EdgeEvent {
    let r = ctx.read_response(resize_id(panel));
    debug_assert!(r.is_some(), "dock: no resize handle under the expected id (egui Panel id scheme changed?)");
    let Some(r) = r else { return EdgeEvent::None };
    if r.double_clicked() {
        EdgeEvent::Reset
    } else if r.drag_stopped() {
        EdgeEvent::Released(actual)
    } else if r.dragged() {
        EdgeEvent::Dragging(actual)
    } else if (actual - expected).abs() > 1.0 {
        // AccessKit Increment / Decrement / SetValue on the handle (egui resizes without a drag)
        EdgeEvent::Released(actual)
    } else {
        EdgeEvent::None
    }
}

impl BioNetApp {
    /// Apply an `EdgeEvent` (called right after the dock was shown).
    pub(crate) fn dock_edge_event(&mut self, ctx: &egui::Context, ev: EdgeEvent, panel: egui::Id, screen_w: f32) {
        match ev {
            EdgeEvent::None => {}
            EdgeEvent::Dragging(w) => self.settings.dock_width = Some(w),
            EdgeEvent::Released(w) => {
                self.settings.dock_width = Some(w.round());
                crate::storage::write_json(self.paths.settings().as_deref(), &self.settings);
            }
            EdgeEvent::Reset => {
                self.reset_dock_width();
                prime(ctx, panel, shown_width(DOCK_DEFAULT_W, screen_w));
                ctx.request_repaint();
            }
        }
    }

    /// View > Panels > Reset side panel width, and a double-click on the dock's edge: back to `DOCK_DEFAULT_W`,
    /// the saved width is forgotten, and the dock is shown if it was hidden.
    pub fn reset_dock_width(&mut self) {
        self.settings.dock_width = None;
        if !self.panel_visible(Panel::SidePanel) {
            self.toggle_panel(Panel::SidePanel);
        }
        crate::storage::write_json(self.paths.settings().as_deref(), &self.settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shown_width_clamps_to_the_window() {
        assert_eq!(shown_width(600.0, 1600.0), 600.0);
        assert_eq!(shown_width(600.0, 1000.0), 450.0);
        assert_eq!(shown_width(100.0, 1600.0), DOCK_MIN_W);
        assert_eq!(shown_width(5000.0, 1600.0), 720.0);
        assert_eq!(shown_width(460.0, 500.0), DOCK_MIN_W);
        assert_eq!(preferred(None), DOCK_DEFAULT_W);
        assert_eq!(preferred(Some(512.0)), 512.0);
    }

    #[test]
    fn sanitize_saved_width() {
        assert_eq!(sanitize(None), None);
        assert_eq!(sanitize(Some(f32::NAN)), None);
        assert_eq!(sanitize(Some(f32::INFINITY)), None);
        assert_eq!(sanitize(Some(10.0)), Some(DOCK_MIN_W));
        assert_eq!(sanitize(Some(1e9)), Some(SAVED_MAX_W));
        assert_eq!(sanitize(Some(523.0)), Some(523.0));
    }
}
```
`self.paths` and `self.settings` are `pub` fields of `BioNetApp`. `panel_visible`/`toggle_panel` are `pub` in `workspace.rs:217-243`.

### Step 3: `src/settings.rs`
1. In `pub struct Settings`, add as the **last** field (after `pub backend: Backend,`):
```rust
    /// Width of the right dock (side panel) the user dragged: outer width in points. None = `app::DOCK_DEFAULT_W`.
    /// Shown clamped to what the window allows (`dock::shown_width`); the choice itself is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dock_width: Option<f32>,
```
2. In `impl Default for Settings`, add as the last line of the struct literal: `dock_width: None,`.
3. In `fn sanitized`, before `self` is returned (after the `self.high_contrast = ...;` line), add:
```rust
        self.dock_width = crate::dock::sanitize(self.dock_width);
```
4. Tests in `settings.rs` `mod tests`:
   - In `old_settings_file_loads_new_fields_default`, after `assert_eq!(s.backend, Backend::Auto);` add `assert_eq!(s.dock_width, None);`.
   - Add:
```rust
    #[test]
    fn dock_width_json() {
        let s: Settings = serde_json::from_str(r#"{"dock_width": 512}"#).unwrap();
        assert_eq!(s.dock_width, Some(512.0));
        let s: Settings = serde_json::from_str(r#"{"dock_width": null}"#).unwrap();
        assert_eq!(s.dock_width, None);
        assert!(!serde_json::to_string(&Settings::default()).unwrap().contains("dock_width"), "None is not written");
        let s = Settings { dock_width: Some(600.0), ..Default::default() };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.dock_width, Some(600.0));
        assert_eq!(Settings { dock_width: Some(5.0), ..Default::default() }.sanitized().dock_width, Some(crate::app::DOCK_MIN_W));
        assert_eq!(Settings { dock_width: Some(f32::NAN), ..Default::default() }.sanitized().dock_width, None);
    }
```
`startup` (`app.rs:270`) already reads and sanitises settings, so no change is needed there.

### Step 4: `src/app.rs` (sidedock block only)
1. Doc comment of `DOCK_DEFAULT_W` (`app.rs:42-43`): replace the two `///` lines with
```rust
/// Starting width of the right dock, and the width after a reset: room for every tab label at once (Learn: Reference,
/// Lesson, Inspector, Docs; Research: Inspector, Run, Sweep, Log, Docs). The user's own width: `Settings::dock_width`
/// (see `dock.rs`). `widgets::tabs` drops labels from the right when they do not fit.
```
2. Find the line `let side = {` that follows `let is_mock = self.engine_name.as_deref() == Some("mock");` (about `app.rs:1064`). Insert **immediately before** it:
```rust
        // the user's dock width, clamped to this window (dock.rs; docs/plans/ui-dock-width.md)
        let dock_id = crate::dock::panel_id(ui);
        let dock_w = crate::dock::shown_width(crate::dock::preferred(self.settings.dock_width), screen_w);
        let dock_room = ui.available_rect_before_wrap().width();
        if panels.side {
            crate::dock::prime(&ctx, dock_id, dock_w);
        }
```
3. Replace
```rust
            panels.side.then(|| egui::Panel::right("sidedock")
                .resizable(true)
                .default_size(DOCK_DEFAULT_W)
                .min_size(DOCK_MIN_W)
                .max_size(dock_max_width(screen_w))
```
with
```rust
            panels.side.then(|| egui::Panel::right(crate::dock::PANEL_SALT)
                .resizable(true)
                .default_size(dock_w)
                .size_range(egui::Rangef::new(DOCK_MIN_W, dock_max_width(screen_w)))
```
(leave `.frame(...)` and the `.show(ui, |ui| { ... })` body unchanged).
4. Replace
```rust
            Some(side) => {
                self.dock_rect = side.response.rect;
                side.inner
            }
```
with
```rust
            Some(side) => {
                self.dock_rect = side.response.rect;
                let ev = crate::dock::edge_event(&ctx, dock_id, dock_w.min(dock_room), side.response.rect.width());
                self.dock_edge_event(&ctx, ev, dock_id, screen_w);
                side.inner
            }
```
If the compiler now reports `DOCK_DEFAULT_W` as unused in `app.rs`, that is fine: it is `pub` and used by `dock.rs`. `ctx` is the `let ctx = ui.ctx().clone();` at the top of `fn frame`.

### Step 5: menu command
1. `src/filemenu.rs`, `pub enum MenuAction`: right after the `TogglePanel(crate::workspace::Panel),` variant add
```rust
    /// View > Panels > Reset side panel width (a double-click on the dock's edge does the same).
    ResetDockWidth,
```
   In `pub fn apply_menu`, right after the `MenuAction::TogglePanel(p) => self.toggle_panel(p),` arm add
```rust
            MenuAction::ResetDockWidth => self.reset_dock_width(),
```
2. `src/menubar.rs`, `MENU`: right after `row!(View, "Panels", "Status bar", A::TogglePanel(Panel::StatusBar), None, always),` add
```rust
    sep!(View, "Panels"),
    row!(View, "Panels", "Reset side panel width", A::ResetDockWidth, None, always),
```
3. `menubar.rs` tests: in `fn sample`, add `| A::ResetDockWidth` to the first arm (the long `A::Play | ... => vec![a.clone()]` list, e.g. after `A::ComponentDocs`). In `fn all_actions`, add `A::ResetDockWidth,` to `one_each` (after `A::ComponentDocs,`).
4. If the compiler reports another non-exhaustive `match` on `MenuAction`, add an arm that does the same as the `TogglePanel` arm there (or `vec![a.clone()]`-style for test lists).

### Step 6: more tests in `src/dock.rs` (`headless_tests`) and `shot.rs`
Add to `mod headless_tests` (add `use crate::app::BioNetApp;` and `use crate::settings::Settings;` to its `use` lines):
```rust
    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-dock-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn with_paths(mut h: Headless, d: &std::path::Path) -> Headless {
        h.app.paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        h
    }

    #[test]
    fn dock_width_is_saved_and_comes_back_at_the_next_start() {
        let d = tmp("save");
        let (h, w0) = dragged(with_paths(Headless::new(), &d));
        let saved = std::fs::read_to_string(h.app.paths.settings().unwrap()).unwrap();
        let s: Settings = serde_json::from_str(&saved).unwrap();
        assert!(near(s.dock_width.expect("dock_width saved"), w0), "{saved}");
        // a fresh app (new egui context, nothing in memory) shows the saved width
        let mut h2 = Headless::new();
        h2.app = BioNetApp::startup(Box::new(crate::headless::SilentEngine), h.app.paths.clone());
        h2.app.splash = None;
        h2.frames(5);
        assert!(near(h2.app.dock_rect.width(), w0), "after restart: {} vs {w0}", h2.app.dock_rect.width());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn reset_by_double_click_and_menu_forgets_the_saved_width() {
        let d = tmp("reset");
        let (mut h, _) = dragged(with_paths(Headless::new(), &d));
        h.double_click_dock_edge();
        assert!(near(h.app.dock_rect.width(), DOCK_DEFAULT_W));
        assert_eq!(h.app.settings.dock_width, None);
        let saved = std::fs::read_to_string(h.app.paths.settings().unwrap()).unwrap();
        assert!(!saved.contains("dock_width"), "{saved}");
        // the menu command, also from a hidden dock
        h.drag_dock_edge(-120.0);
        assert!(h.app.settings.dock_width.is_some());
        h.app.toggle_panel(Panel::SidePanel);
        h.frames(2);
        h.app.apply_menu(crate::filemenu::MenuAction::ResetDockWidth);
        h.frames(3);
        assert!(h.app.panel_visible(Panel::SidePanel), "reset shows the dock");
        assert!(near(h.app.dock_rect.width(), DOCK_DEFAULT_W), "{}", h.app.dock_rect.width());
        assert_eq!(h.app.settings.dock_width, None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn text_size_clamps_only_for_a_while() {
        let (mut h, w0) = dragged(Headless::new());
        h.app.settings.text_scale = 1.6;
        h.app.apply_settings_pending = true;
        h.frames(4);
        let cap = dock_max_width(h.ctx.content_rect().width());
        assert!(h.app.dock_rect.width() <= cap + 1.0, "{} > cap {cap}", h.app.dock_rect.width());
        h.app.settings.text_scale = 1.0;
        h.app.apply_settings_pending = true;
        h.frames(4);
        assert!(near(h.app.dock_rect.width(), w0), "{} vs {w0}", h.app.dock_rect.width());
        assert!(near(h.app.settings.dock_width.unwrap(), w0), "the choice was not overwritten");
    }
```
Also add, in the existing `dock_width_comes_back_after_a_narrow_window`, right after the first `for narrow in ...` loop: `assert!(near(h.app.settings.dock_width.unwrap(), w0), "a narrow window must not change the choice");`. In `dock_width_steady_while_running`, add inside the loop: `assert!(near(h.app.settings.dock_width.unwrap(), w0));`.

`shot.rs` `dock_keeps_dragged_width_while_running`: after the line `assert!(ws.iter().all(...), "dock width changed while running:...");` add
```rust
                assert!((h.app.settings.dock_width.unwrap_or(0.0) - w0).abs() < 1.0, "{scene}/{tab:?}/{delta}: saved {:?} vs shown {w0}", h.app.settings.dock_width);
```
No other existing test changes its expectation: `polish_shots.rs` `dock_stays_capped_over_eight_reference_pages` and `dock_cap_formula`, and `workspace.rs` `panels_toggle_and_speed_presets`, keep passing as they are.

### Step 7: tab row that does not rearrange on its own (`src/widgets.rs`)
1. Above `pub fn tabs<T: ...>`, add:
```rust
/// Width of an icon-only dock tab.
pub const TAB_ICON_W: f32 = 10.0 + 14.0 + 10.0;

/// Which dock tabs show their label, given each tab's full width and the room: the longest run of tabs from the
/// left whose labels fit; the rest are icon-only. It depends only on the widths, never on the selected tab, so the
/// row does not move when the selection changes (a lesson starting, a menu opening Docs, ...).
pub fn tab_labels(full: &[f32], avail: f32) -> Vec<bool> {
    let mut used = TAB_ICON_W * full.len() as f32;
    let mut out = vec![false; full.len()];
    for (i, f) in full.iter().enumerate() {
        let extra = (f - TAB_ICON_W).max(0.0);
        if used + extra > avail {
            break;
        }
        used += extra;
        out[i] = true;
    }
    out
}
```
2. In `tabs`, replace the block from the comment `// full labels when they fit; otherwise only the selected tab keeps its label, ...` through the end of the `let show_label: Vec<bool> = if ... { ... };` statement (and the local `const ICON_W` line) with:
```rust
    // labels from the left while they fit, then icons only (the tooltip and accessibility name keep the label)
    let full: Vec<f32> = items.iter().map(|(_, _, l, _, _)| 10.0 + 14.0 + 6.0 + text_w(ui, l, font_b.clone()) + 10.0).collect();
    let show_label = tab_labels(&full, avail);
```
   and in the next line change `ICON_W` to `TAB_ICON_W`: `let widths: Vec<f32> = full.iter().zip(&show_label).map(|(f, s)| if *s { *f } else { TAB_ICON_W }).collect();`.
3. Add to `widgets.rs` `mod tests`:
```rust
    #[test]
    fn tab_labels_keep_a_left_run_that_fits() {
        let i = TAB_ICON_W;
        assert_eq!(tab_labels(&[80.0, 80.0], 200.0), vec![true, true]);
        // three tabs of 100: all icons = 3i, each label adds 100 - i
        assert_eq!(tab_labels(&[100.0; 3], 3.0 * i + 2.0 * (100.0 - i)), vec![true, true, false]);
        assert_eq!(tab_labels(&[100.0; 3], 3.0 * i + 2.0 * (100.0 - i) - 1.0), vec![true, false, false]);
        assert_eq!(tab_labels(&[100.0; 3], 50.0), vec![false; 3]);
        // a run from the left: a later short label is not shown when an earlier one does not fit
        assert_eq!(tab_labels(&[100.0, 40.0, 100.0], 3.0 * i + 10.0), vec![false, false, false]);
        assert_eq!(tab_labels(&[], 10.0), Vec::<bool>::new());
    }
```
4. `src/sidedock.rs` (comment only): replace `// vertical only: a lesson card that needs more room may widen the dock, but never past the cap (app.rs, P0-2)` with `// vertical only: the dock's width is the user's (dock.rs); wider content is clipped by the child ui in app.rs`.

---

## 5. Ordered steps and verification

All Rust builds and tests run on dn1. Never start the GUI on dn1. Use `--message-format=short` for check and clippy, and summarise failures instead of pasting logs.

| # | Do | Verify |
|---|---|---|
| 0 | Backup and baseline (§4 Step 0) | `dn1-build check` passes; baseline suite result written down |
| 1 | Step 1 (helpers, `shot.rs` refactor, `pub mod dock;`, baseline tests) | `dn1-build check`; nextest `dock:: shot::tests::dock_keeps`: expect exactly the 2 failures named in Step 1 (that is the experiment result) |
| 2 | Steps 2, 3, 4 together (logic, settings field, app wiring) | `dn1-build check`; nextest `dock:: settings:: shot::tests::dock_keeps polish_shots::tests::dock workspace::` all pass |
| 3 | Step 5 (menu) and Step 6 (more tests) | `dn1-build check`; nextest `dock:: menubar:: settings:: shot::tests::dock_keeps` all pass |
| 4 | Step 7 (tabs) | `dn1-build check`; nextest `widgets:: dock:: workspace::` pass |
| 5 | Final: clippy and the full suite at the same time | see below |

Commands. After every batch of edits, run `cd /mnt/c/code/BioNet && dn1-build check` first (it also syncs the source), then:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast <filters from the table> 2>&1 | tail -n 40
EOF
```
Final (step 5), both lanes at once:
```bash
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; export PATH=$HOME/tools/nextest:$PATH; cd ~/code/BioNet
CARGO_TARGET_DIR=~/code/targets/BioNet-clippy cargo clippy -p bionet-app --all-targets --no-deps --message-format=short > /tmp/dockw-clippy.txt 2>&1 &
CARGO_TARGET_DIR=~/code/targets/BioNet-test cargo nextest run -p bionet-app --no-fail-fast > /tmp/dockw-suite.txt 2>&1 &
wait
grep -E "^(warning|error)" /tmp/dockw-clippy.txt | sort | uniq -c | head -n 40; tail -n 25 /tmp/dockw-suite.txt
EOF
```
Clippy: no new warnings in the files listed in §3.2. Suite: no failures except the ones in the Step 0 baseline.

If a test fails:
- `debug_assert` "no resize handle under the expected id": the egui id formula differs. Print `ctx.read_response` for `ui.scope_id().with("sidedock").with("__resize")` and compare. Fix `panel_id`/`resize_id` only.
- Double-click test fails but drags work: check that `double_click_dock_edge` hits the handle (`dock_rect.min.x`). Add one more `self.frame(vec![Event::PointerMoved(p)])` before the clicks. Do not change the 0.3 s egui double-click delay: the 4 frames take 0.067 s.
- Restart test: if `h2.app.dock_rect` is zero, the dock was hidden or covered by the start-up state. Check `panels().side` and the game welcome, and run 5 more frames. Do not weaken the width assertion.

---

## 6. Manual checklist for the user (Windows)

Build and run as usual (e.g. `scripts\run.ps1`). Then:
1. Drag the right panel's left edge wider (about 600). Quit. Start BioNet again: same width.
2. Snap the window to half the screen (Win+Left): the panel gets narrower. Maximise again (Win+Up): your width comes back.
3. Settings > Text size 160 %, then back to 100 %: same as 2.
4. Ctrl+1, Ctrl+2, Ctrl+3: the width does not change.
5. Start a lesson (Learn), then leave it: the width does not change.
6. Run the simulation for a while: the width does not change.
7. View > Panels > Side panel off, then on: same width.
8. Double-click the panel's edge: it goes back to the default (460). Drag again, then View > Panels > Reset side panel width: default again.
9. Drag the panel narrow until the tab labels turn into icons, then click through the tabs: the tabs do not move.
10. Optional: `%APPDATA%\BioNet\settings.json` has `"dock_width": <number>` after a drag, and no `dock_width` after a reset.

If something still "jumps", say which of 1-9 and what you did just before.

---

## 7. Definition of done, risks, uncertainties

**Done when**
- R1-R8 hold. Every test in Step 1, Step 6 and Step 7 passes, along with the existing `shot::tests::dock_keeps_dragged_width_while_running`, `polish_shots::tests::dock_*` and `workspace::tests::*`.
- `dn1-build check` is clean. Clippy (`--no-deps`) shows no new warnings. The full `bionet-app` suite has no failures beyond the baseline.
- Your report lists: the baseline experiment result (which Step-1 tests failed before the fix), any deviations, and the note for the titlebar executor (§3.3).

**Risks**
- The panel id and `"__resize"` id are private egui 0.37 details. An egui upgrade could change them. The `debug_assert!` in `edge_event` and the drag, double-click and restart tests catch that.
- Priming `PanelState` every frame overrides egui's own width memory. That is intended. Any future feature that relies on egui remembering the width (e.g. `show_collapsible`) has to go through `dock.rs`.
- AccessKit resizes are detected by a "width differs from what we asked for by more than 1 pt" rule. If a later change makes the panel's rect differ for another reason (e.g. a frame stroke outside the rect), that rule would save that width as the choice. The narrow-window and text-size tests guard the known cases.
- Settings are one JSON file: a mistyped `dock_width` (e.g. a string) makes `read_json` fall back to all defaults. This was already true for every field and is not changed here.
- The new tab-label rule changes how the tab row looks at narrow widths (screenshot scenes at 1024 px change). This is intended.

**Uncertainties**
- We do not know which case the user hit. §1.2 marks C1, C2, C3, C8 and C9 as confirmed from code; the manual checklist covers all of them.
- The restart test assumes `BioNetApp::startup` with `SilentEngine` shows the dock in Lab (as `workspace::tests::workspace_round_trip` does with the same engine). See §5 if not.
- How egui maps a zoom factor onto the headless `screen_rect` is not checked. `text_size_clamps_only_for_a_while` asserts only things that hold either way: the width stays within the cap, and the width comes back.
- There is no tooltip on the resize edge advertising "double-click to reset". egui does not expose the handle's response for `on_hover_text` before it is drawn. The menu item is the discoverable path.

---

## Executor notes

- Step 1 experiment on unfixed code (7 tests): `dock_width_comes_back_after_a_narrow_window` and `double_click_on_the_edge_resets_the_width` failed; `hidden_dock_keeps_its_width`, `dock_width_survives_workspace_switches`, `dock_width_steady_while_running`, `dock_width_survives_lessons` and `shot::tests::dock_keeps_dragged_width_while_running` passed. Exactly as predicted.
- Baseline suite before any edit: 563 tests, all passed.
- Deviation: the `dock_width_json` settings test (Step 3.4) was added together with Step 5/6, not in Step 2-4. No code deviation otherwise; the plan's code was used verbatim.
- Step 7: the `tab_labels` unit test sits first in `widgets.rs` `mod tests` (uses the existing `use super::*;`).
