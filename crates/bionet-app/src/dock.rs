//! Width of the right dock ("side panel"). Plan: docs/plans/ui-dock-width.md.
//!
//! The width the user drags is the width shown: in every workspace, in and out of lessons, while running, after
//! the window (or the text size) made it narrower for a while, and at the next launch (`Settings::dock_width`).
//! egui itself keeps the width the panel was last *shown* at (`egui::PanelState`), so one narrow frame would clamp
//! it for good. We keep the choice ourselves and write the width to show into egui's state before every frame.
use crate::app::{dock_max_width, BioNetApp, CANVAS_MARGIN_W, CANVAS_MIN_FRACTION, DOCK_DEFAULT_FRACTION, DOCK_DEFAULT_W, DOCK_MIN_W};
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

/// The width the dock shows at while the user has not dragged it (`Settings::dock_width` is None), in a window
/// `screen_w` wide where `room` points are left after the left panel. Learn and Sandbox: 30 % of the window, at most
/// `DOCK_DEFAULT_W`; Analyze: `DOCK_DEFAULT_W` (room for its five tab labels). Never so wide that the canvas gets
/// less than `CANVAS_MIN_FRACTION` of the window, and always within `shown_width`'s limits (A10). At 1600 points
/// this is exactly `DOCK_DEFAULT_W` in every workspace.
/// Lay `add` out in a child clipped to the panel's current rect and tell the panel it used exactly that rect. A resizable
/// side panel stores the width its content used, so live content (numbers, long labels) wider than the width the user
/// dragged to would otherwise widen the panel by itself and make the edge move.
pub fn clipped_to_panel<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let r = ui.available_rect_before_wrap();
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(*ui.layout()));
    child.set_clip_rect(r.intersect(ui.clip_rect()));
    let out = add(&mut child);
    ui.advance_cursor_after_rect(r);
    out
}

pub fn default_width(ws: crate::workspace::Workspace, screen_w: f32, room: f32) -> f32 {
    let base = if ws == crate::workspace::Workspace::Research { DOCK_DEFAULT_W } else { (screen_w * DOCK_DEFAULT_FRACTION).min(DOCK_DEFAULT_W) };
    let canvas_cap = room - screen_w * CANVAS_MIN_FRACTION - CANVAS_MARGIN_W;
    shown_width(base.min(canvas_cap), screen_w)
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
    /// Show `tab` in the right column: a Lab tools tab, or (Lab tools off) the drawer for Go deeper and part help.
    /// Details needs no drawer: it shows while something is selected.
    pub(crate) fn show_dock_tab(&mut self, tab: crate::sidedock::DockTab) {
        use crate::sidedock::DockTab;
        self.dock_tab = tab;
        if !self.lab_tools() {
            self.ws.drawer = matches!(tab, DockTab::Reference | DockTab::Docs).then_some(tab);
            self.ws.details_open |= tab == DockTab::Inspector;
        }
        if !self.panel_visible(Panel::SidePanel) {
            self.toggle_panel(Panel::SidePanel);
        }
    }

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

    #[test]
    fn default_width_rules() {
        use crate::workspace::Workspace;
        assert_eq!(default_width(Workspace::Lab, 1600.0, 1380.0), DOCK_DEFAULT_W);
        assert_eq!(default_width(Workspace::Research, 1600.0, 1380.0), DOCK_DEFAULT_W);
        assert!((default_width(Workspace::Lab, 1180.0, 960.0) - 354.0).abs() < 0.01);
        // the canvas share wins over the 30 % default
        assert!((default_width(Workspace::Research, 1024.0, 724.0) - (724.0 - 409.6 - 16.0)).abs() < 0.01);
        // never below the minimum
        assert_eq!(default_width(Workspace::Lab, 700.0, 500.0), DOCK_MIN_W);
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::app::{dock_max_width, BioNetApp, DOCK_DEFAULT_W};
    use crate::headless::Headless;
    use crate::settings::Settings;
    use crate::workspace::{Panel, Workspace};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1.0
    }

    /// 1600-wide window, Lab tools on (the resizable dock is theirs), demo loaded, dock dragged 140 pt wider.
    /// Returns (harness, dragged width).
    fn dragged(mut h: Headless) -> (Headless, f32) {
        h.frames(5);
        h.app.set_lab_tools(true);
        h.set_width(1600.0);
        h.app.load_demo();
        h.settle(10, 60);
        let before = h.app.dock_rect.width();
        let w0 = h.drag_dock_edge(-140.0);
        assert!(w0 > before + 100.0, "the drag did not widen the dock: {before} -> {w0}");
        (h, w0)
    }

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
        h2.app.open_bench();
        h2.frames(5);
        assert!(h2.app.lab_tools(), "Lab tools come back too");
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

    #[test]
    fn dock_width_survives_workspace_switches() {
        let (mut h, w0) = dragged(Headless::new());
        for on in [false, true, false, true] {
            h.app.set_lab_tools(on);
            h.frames(4);
            let got = h.app.dock_rect.width();
            if on {
                assert!(near(got, w0), "Lab tools: dock {got}, dragged {w0}");
            } else {
                assert!(got <= 0.0, "learners see no dock while nothing is selected: {got}");
            }
        }
    }

    #[test]
    fn dock_width_survives_lessons() {
        for start in [Workspace::Research] {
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
        assert!(near(h.app.settings.dock_width.unwrap(), w0), "a narrow window must not change the choice");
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
            assert!(near(h.app.settings.dock_width.unwrap(), w0));
        }
    }

    /// A10: with the default dock width, narrow windows keep at least 40 % of their width for the canvas; at 1600
    /// the default is unchanged.
    #[test]
    fn narrow_windows_keep_the_canvas_wide() {
        for w in [1024.0f32, 1180.0] {
            for ws in [Workspace::Lab, Workspace::Learn, Workspace::Research] {
                let mut h = Headless::new();
                h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, 768.0));
                h.frames(3);
                h.app.load_demo();
                h.app.set_workspace(ws);
                h.settle(6, 40);
                assert_eq!(h.app.settings.dock_width, None);
                let c = h.app.canvas_rect.width();
                assert!(c >= 0.4 * w - 1.0, "{w} {ws:?}: canvas {c}, dock {}", h.app.dock_rect.width());
            }
        }
        let mut h = Headless::new();
        h.frames(3);
        h.app.set_lab_tools(true);
        h.app.load_demo();
        h.settle(6, 40);
        assert!(near(h.app.dock_rect.width(), DOCK_DEFAULT_W), "1600: {}", h.app.dock_rect.width());
    }
}
