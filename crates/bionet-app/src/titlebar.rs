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

/// Between the lesson title and its step in the bar: "Textbook 1.3 · title · Step 3 of 7".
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

/// The logo mark: a soft rounded square with the neuron glyph.
pub fn paint_logo(p: &egui::Painter, c: Pos2, t: &Tokens) {
    p.rect_filled(Rect::from_center_size(c, vec2(LOGO_W, LOGO_W)), CornerRadius::same(theme::R_SM), t.accent_soft);
    icons::paint(p, c, 13.0, Icon::Neuron, t.accent);
}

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

    #[test]
    fn step_is_dropped_first() {
        let (nw, pw, sw) = (50.0f32, 200.0f32, 290.0f32);
        let fixed = DIVIDER_W + LOGO_W + GAP + nw + GAP;
        let all = theme::TITLE_DRAG_MIN + fixed + sw;
        let (p, shown) = plan_with_step(all, nw, pw, Some(sw));
        assert_eq!((p, shown), (plan(all, nw, sw), true));
        assert_eq!(p.project_w, Some(sw));
        let (p, shown) = plan_with_step(all - 1.0, nw, pw, Some(sw));
        assert!(!shown);
        assert_eq!(p.project_w, Some(pw));
        assert!(!p.truncated);
        let (p, shown) = plan_with_step(theme::TITLE_DRAG_MIN + fixed + 100.0, nw, pw, Some(sw));
        assert!(!shown && p.truncated);
        assert!((p.project_w.unwrap() - 100.0).abs() < 1e-3);
        for avail in 0..900 {
            let avail = avail as f32;
            assert_eq!(plan_with_step(avail, nw, pw, None), (plan(avail, nw, pw), false), "avail {avail}");
        }
        let mut last = 0.0f32;
        for avail in 0..1200 {
            let avail = avail as f32;
            let (p, shown) = plan_with_step(avail, nw, pw, Some(sw));
            let w = p.width(nw);
            assert!(w >= last, "width shrank at {avail}");
            last = w;
            if p != TitlePlan::NONE {
                assert!(w + theme::TITLE_DRAG_MIN <= avail, "block {w} leaves no drag room at {avail}");
            }
            if shown {
                assert_eq!(p.project_w, Some(sw));
            }
        }
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use super::*;
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};
    use egui::Event;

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
        let proj = r.iter().find(|(t, _)| t.starts_with("My network")).expect("project text").1;
        let right = r.iter().filter(|(_, x)| x.min.x > proj.max.x).map(|(_, x)| x.min.x).fold(W - 3.0 * theme::TITLEBAR_BTN_W - 60.0, f32::min);
        pos2((proj.max.x + right) / 2.0, theme::TOPBAR_MENU_H / 2.0)
    }
    // tests below

    #[test]
    fn menus_come_first_then_the_title() {
        let h = bar(TitlebarMode::Custom);
        let r = row(&h);
        let names: Vec<&str> = r.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(&names[..4], &["File", "Edit", "View", "Help"], "learners see four menus: {names:?}");
        let x = |n: &str| r.iter().find(|(t, _)| t == n).unwrap_or_else(|| panic!("{n} missing: {names:?}")).1;
        let min_x = r.iter().map(|(_, x)| x.min.x).fold(f32::INFINITY, f32::min);
        assert_eq!(x("File").min.x, min_x);
        let proj = r.iter().find(|(t, _)| t.starts_with("My network")).expect("project text");
        assert!(!proj.0.ends_with(" \u{2022}"), "learners autosave: no unsaved marker {:?}", proj.0);
        assert!(x("Help").max.x < x("BioNet").min.x && x("BioNet").min.x < proj.1.min.x, "{names:?}");
        assert!(!names.contains(&"Analyze") && !names.contains(&"Sandbox"), "no workspace switcher: {names:?}");
    }

    #[test]
    fn project_name_is_painted_in_the_bar() {
        let mut h = bar(TitlebarMode::Custom);
        h.app.doc.title = "Rhythm maker".into();
        h.settle(3, 20);
        assert!(row(&h).iter().any(|(t, _)| t.starts_with("Rhythm maker")), "{:?}", row(&h));
        let last = h.commands.iter().rev().find_map(|c| if let ViewportCommand::Title(t) = c { Some(t.clone()) } else { None });
        assert_eq!(last.as_deref(), Some(h.app.window_title().as_str()));
    }

    #[test]
    fn lesson_title_in_the_bar() {
        let mut h = Headless::with_ref();
        h.app.titlebar = TitlebarMode::Custom;
        h.frames(5);
        h.app.start_lesson(0).unwrap();
        h.settle(6, 40);
        let run = h.app.lesson.as_ref().unwrap();
        let want = format!("{} \u{b7} {}", crate::lesson::text::place_label(&run.lesson.id, h.app.lessons[run.entry].number), run.lesson.title);
        assert!(want.starts_with("Extra lab \u{b7} "), "lesson 0 is an extra lab: {want}");
        assert_eq!(h.app.window_title(), format!("BioNet \u{2014} {want}"));
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| t.starts_with("Extra lab \u{b7} ")), "{r:?}");
        assert!(!r.iter().any(|(t, _)| t.starts_with("Untitled")), "{r:?}");
    }

    #[test]
    fn window_buttons_send_commands() {
        let mut h = bar(TitlebarMode::Custom);
        h.click(btn_center(2));
        assert!(has(&h, &ViewportCommand::Minimized(true)));
        h.click(btn_center(1));
        assert!(has(&h, &ViewportCommand::Maximized(true)));
        h.commands.clear();
        h.viewport_info.maximized = Some(true);
        h.frames(2);
        h.click(btn_center(1));
        assert!(has(&h, &ViewportCommand::Maximized(false)));
        h.click(btn_center(0));
        assert!(has(&h, &ViewportCommand::Close));
        h.frames(3);
    }

    #[test]
    fn maximize_button_names_its_state() {
        let mut h = bar(TitlebarMode::Custom);
        h.hover(btn_center(1));
        h.frames(45);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == "Maximize"));
        h.hover(pos2(800.0, 500.0));
        h.viewport_info.maximized = Some(true);
        h.frames(2);
        h.hover(btn_center(1));
        h.frames(45);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == "Restore"));
    }

    #[test]
    fn double_click_toggles_maximize() {
        let mut h = bar(TitlebarMode::Custom);
        let p = empty_spot(&h);
        h.click(p);
        h.click(p);
        assert!(has(&h, &ViewportCommand::Maximized(true)));
        assert!(!has(&h, &ViewportCommand::StartDrag));
        h.commands.clear();
        h.viewport_info.maximized = Some(true);
        h.frames(20);
        h.click(p);
        h.click(p);
        assert!(has(&h, &ViewportCommand::Maximized(false)));
    }

    fn drag_from(h: &mut Headless, p: Pos2) {
        h.press(p);
        for k in 1..=10 {
            h.frame(vec![Event::PointerMoved(p + vec2(3.0 * k as f32, 0.0))]);
        }
        h.release(p + vec2(30.0, 0.0));
    }

    #[test]
    fn drag_moves_the_window() {
        let mut h = bar(TitlebarMode::Custom);
        let p = empty_spot(&h);
        drag_from(&mut h, p);
        assert!(has(&h, &ViewportCommand::StartDrag));
        assert!(!has(&h, &ViewportCommand::Maximized(true)));
    }

    #[test]
    fn drag_on_the_title_text_moves_too() {
        let mut h = bar(TitlebarMode::Custom);
        let p = row(&h).iter().find(|(t, _)| t == "BioNet").unwrap().1.center();
        drag_from(&mut h, p);
        assert!(has(&h, &ViewportCommand::StartDrag));
    }

    #[test]
    fn menus_still_open() {
        let mut h = bar(TitlebarMode::Custom);
        let p = row(&h).iter().find(|(t, _)| t == "File").unwrap().1.center();
        h.click(p);
        h.frames(2);
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "New") && texts.iter().any(|t| t == "Ctrl+N"), "{texts:?}");
        assert!(!has(&h, &ViewportCommand::StartDrag));
    }

    fn is_resize(c: CursorIcon) -> bool {
        matches!(c, CursorIcon::ResizeHorizontal | CursorIcon::ResizeVertical | CursorIcon::ResizeNwSe | CursorIcon::ResizeNeSw)
    }

    #[test]
    fn resize_edges() {
        let mut h = bar(TitlebarMode::Custom);
        h.hover(pos2(3.0, 500.0));
        assert_eq!(h.last_cursor, CursorIcon::ResizeHorizontal);
        h.press(pos2(3.0, 500.0));
        assert!(has(&h, &ViewportCommand::BeginResize(ResizeDirection::West)));
        h.release(pos2(3.0, 500.0));
        h.hover(pos2(W - 3.0, 997.0));
        assert_eq!(h.last_cursor, CursorIcon::ResizeNwSe);
        h.press(pos2(W - 3.0, 997.0));
        assert!(has(&h, &ViewportCommand::BeginResize(ResizeDirection::SouthEast)));
        h.release(pos2(W - 3.0, 997.0));
        h.hover(pos2(800.0, 2.0));
        assert_eq!(h.last_cursor, CursorIcon::ResizeVertical);
        h.hover(pos2(theme::RESIZE_EDGE + 6.0, 500.0));
        assert!(!is_resize(h.last_cursor), "{:?}", h.last_cursor);
        h.commands.clear();
        h.viewport_info.maximized = Some(true);
        h.frames(2);
        h.hover(pos2(3.0, 500.0));
        assert!(!is_resize(h.last_cursor), "{:?}", h.last_cursor);
        h.press(pos2(3.0, 500.0));
        assert!(!h.commands.iter().any(|c| matches!(c, ViewportCommand::BeginResize(_))));
    }

    #[test]
    fn system_mode_is_todays_bar() {
        let mut h = bar(TitlebarMode::System);
        let r = row(&h);
        assert!(!r.iter().any(|(t, _)| t == "BioNet" || t.starts_with("Untitled")), "{r:?}");
        // only the menus are text: gear (icon), no switcher, no window buttons
        assert_eq!(r.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), ["File", "Edit", "View", "Help"], "{r:?}");
        h.hover(pos2(3.0, 500.0));
        assert!(!is_resize(h.last_cursor));
        h.click(pos2(W / 2.0, 18.0));
        h.click(pos2(W / 2.0, 18.0));
        assert!(!h.commands.iter().any(|c| matches!(c, ViewportCommand::Maximized(_) | ViewportCommand::StartDrag)), "{:?}", h.commands);
    }

    #[test]
    fn narrow_900_fits() {
        let mut h = bar(TitlebarMode::Custom);
        h.set_width(900.0);
        h.settle(6, 40);
        let r = row(&h);
        let names: Vec<&str> = r.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(&names[..4], &["File", "Edit", "View", "Help"], "{names:?}");
        assert!(!names[..4].iter().any(|n| n.ends_with('\u{2026}')));
        for (t, x) in &r {
            assert!(x.min.x >= 0.0 && x.max.x <= 900.5, "{t:?} outside: {x:?}");
        }
        for i in 0..r.len() {
            for j in i + 1..r.len() {
                assert!(!r[i].1.shrink(0.5).intersects(r[j].1.shrink(0.5)), "{:?} overlaps {:?}", r[i], r[j]);
            }
        }
        h.click(pos2(900.0 - 23.0, 18.0));
        assert!(has(&h, &ViewportCommand::Close));
    }

    #[test]
    fn narrow_with_practice_offer_fits() {
        let mut h = crate::polish_shots::build("pb_engine_hung", crate::theme::ThemeChoice::Dark).unwrap();
        h.set_width(900.0);
        h.settle(4, 20);
        let r = row(&h);
        let names: Vec<&str> = r.iter().map(|(t, _)| t.as_str()).collect();
        assert!(!names.contains(&crate::hostclient::USE_PRACTICE_NOW), "{names:?}");
        assert_eq!(&names[..7], &["File", "Edit", "View", "Simulation", "Tools", "Learn", "Help"], "Lab tools menus: {names:?}");
        for i in 0..r.len() {
            for j in i + 1..r.len() {
                assert!(!r[i].1.shrink(0.5).intersects(r[j].1.shrink(0.5)), "{:?} overlaps {:?}", r[i], r[j]);
            }
        }
    }

    #[test]
    fn close_hover_is_red_with_reduce_motion() {
        let mut h = Headless::new();
        h.app.titlebar = TitlebarMode::Custom;
        h.app.settings.reduce_motion = true;
        h.app.apply_settings_pending = true;
        h.frames(5);
        h.app.load_demo();
        h.settle(6, 40);
        h.hover(btn_center(0));
        h.frames(1);
        let img = crate::shot::render(&h);
        let (x, y) = (W as usize - 4, 30);
        assert_eq!(img.px[y * img.w + x], [0xC4, 0x2B, 0x1C, 255]);
    }


    /// Backlog-1 T: the bar's tooltip names the unit and the step; the step suffix is the first thing a narrow bar drops.
    #[test]
    fn lesson_tooltip_names_unit_and_step() {
        let mut h = Headless::with_ref();
        h.app.titlebar = TitlebarMode::Custom;
        h.set_width(2000.0);
        h.frames(5);
        crate::tutorial::debug_open_tutorial(&mut h.app);
        h.frames(2);
        crate::tutorial::debug_open_lesson(&mut h.app, "t01_01_computing_element");
        h.settle(6, 40);
        let run = h.app.lesson.as_ref().expect("lesson running");
        assert_eq!(run.lesson.id, "bionet.tutorial.t01_01_computing_element");
        let n = run.steps.len();
        assert!(n >= 3, "{n}");
        h.app.debug_mark_done_until(2);
        h.app.lesson_goto(2);
        h.settle(3, 20);
        let run = h.app.lesson.as_ref().unwrap();
        let step_title = run.lesson.steps[2].title.clone();
        let step = format!("Step 3 of {n}");
        assert_eq!(h.app.title_step(), Some(step.clone()));
        assert_eq!(h.app.title_unit().as_deref(), Some("Unit 1: The Brain as Computer"));
        let tip = h.app.title_tooltip();
        let lines: Vec<&str> = tip.lines().collect();
        assert_eq!(lines, [h.app.window_title().as_str(), "Unit 1: The Brain as Computer", format!("{step}: {step_title}").as_str()]);
        assert!(!h.app.window_title().contains("Step "));
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| t.starts_with("Textbook 1.1 \u{b7} ") && t.ends_with(&format!("\u{b7} {step}"))), "{r:?}");
        let name = r.iter().find(|(t, _)| t == "BioNet").expect("BioNet text").1;
        h.hover(name.center());
        h.frames(45);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t.contains("Unit 1: The Brain as Computer")), "no tooltip");
        h.hover(pos2(800.0, 500.0));
        h.set_width(1180.0);
        h.settle(6, 40);
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| t.starts_with("Textbook 1.1")), "{r:?}");
    }

    #[test]
    fn extra_lab_tooltip_has_no_unit() {
        let mut h = Headless::with_ref();
        h.app.titlebar = TitlebarMode::Custom;
        h.frames(5);
        h.app.start_lesson(0).unwrap();
        h.settle(6, 40);
        let run = h.app.lesson.as_ref().unwrap();
        let n = run.steps.len();
        let first = run.lesson.steps[0].title.clone();
        assert_eq!(h.app.title_unit(), None);
        let tip = h.app.title_tooltip();
        assert_eq!(tip.lines().collect::<Vec<_>>(), [h.app.window_title().as_str(), format!("Step 1 of {n}: {first}").as_str()]);
        let r = row(&h);
        assert!(r.iter().any(|(t, _)| t.starts_with("Extra lab \u{b7} ") && t.ends_with(&format!("\u{b7} Step 1 of {n}"))), "{r:?}");
    }
}
