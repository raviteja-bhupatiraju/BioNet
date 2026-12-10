//! Startup splash screen and the engine status pill.
use crate::anim::easing;
use crate::engine::EngineStatus;
use crate::icons::{self, Icon};
use crate::settings::Look;
use crate::theme::{self, alpha, mix};
use crate::widgets;
use egui::{pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke, Ui};

pub const SPLASH_MIN_S: f64 = 0.8;
pub const SPLASH_HINT_S: f64 = 1.5;
pub const SPLASH_CONTINUE_S: f64 = 3.0;
pub const SPLASH_MAX_S: f64 = 20.0;
pub const SPLASH_FADE_S: f64 = 0.25;
/// Splash hint under the spinner (A11, E-B13).
pub const SPLASH_HINT: &str = "The first start can take up to a minute while the full engine loads.";
pub const SPLASH_CONTINUE: &str = "Continue without waiting";
/// Caption under "Use the built-in engine now" (splash and engine window).
pub const SPLASH_BUILTIN_CAPTION: &str = "Starts right away. Simple neurons only; restart BioNet to use the full engine.";

/// What the splash's buttons asked for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashOut {
    None,
    Continue,
    UseBuiltIn,
}

#[derive(Clone, Debug)]
pub struct SplashState {
    pub start_s: Option<f64>,
    pub dismissed_at: Option<f64>,
    pub fact: usize,
}

impl SplashState {
    pub fn new(fact: usize) -> Self {
        SplashState { start_s: None, dismissed_at: None, fact }
    }

    /// Engine "settled" = status is Ready, Built, Building or Failed.
    pub fn update(&mut self, now_s: f64, settled: bool) {
        let start = *self.start_s.get_or_insert(now_s);
        if self.dismissed_at.is_none() {
            let el = now_s - start;
            if (settled && el >= SPLASH_MIN_S) || el >= SPLASH_MAX_S {
                self.dismissed_at = Some(now_s);
            }
        }
    }

    pub fn dismiss(&mut self, now_s: f64) {
        if self.dismissed_at.is_none() {
            self.dismissed_at = Some(now_s);
        }
    }

    pub fn opacity(&self, now_s: f64, reduce_motion: bool) -> f32 {
        match self.dismissed_at {
            None => 1.0,
            Some(_) if reduce_motion => 0.0,
            Some(d) => 1.0 - easing::quadratic_in(((now_s - d) / SPLASH_FADE_S).clamp(0.0, 1.0) as f32),
        }
    }

    pub fn visible(&self, now_s: f64, reduce_motion: bool) -> bool {
        self.opacity(now_s, reduce_motion) > 0.0
    }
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

/// Membrane-trace sawtooth points for a strip of `w` x `h`, scrolled by `offset` px. Pure.
pub fn trace_points(w: f32, h: f32, offset: f32) -> Vec<Pos2> {
    let period = 132.0f32; // 1.1 s at 120 px/s
    let n = 24;
    let mut pts = Vec::new();
    let start = -(offset.rem_euclid(period));
    let mut x0 = start;
    while x0 < w + period {
        let top = h * 0.25;
        let rest = h * 0.85;
        for i in 0..=n {
            let f = i as f32 / n as f32;
            let v = (1.0 - (-f * 1.0 / 0.35).exp()) / (1.0 - (-1.0f32 / 0.35).exp());
            let x = x0 + f * period * 0.8;
            pts.push(pos2(x, rest + (top - rest) * v));
        }
        pts.push(pos2(x0 + period * 0.82, 0.0));
        pts.push(pos2(x0 + period * 0.86, h * 0.95));
        pts.push(pos2(x0 + period * 0.92, rest));
        x0 += period;
    }
    pts.into_iter().filter(|p| p.x >= 0.0 && p.x <= w).collect()
}

/// Draws the splash over the whole screen. `offer_builtin`: the engine is still starting after
/// `hostclient::FALLBACK_OFFER_S` and can fall back, so "Use the built-in engine now" is shown too (A11).
pub fn splash_ui(ctx: &egui::Context, s: &mut SplashState, now_s: f64, look: Look, offer_builtin: bool) -> SplashOut {
    let t = theme::tokens(ctx);
    let b = theme::bench(ctx);
    let rm = look.reduce_motion;
    let opacity = s.opacity(now_s, rm);
    let el = now_s - s.start_s.unwrap_or(now_s);
    let screen = ctx.content_rect();
    let mut out = SplashOut::None;
    egui::Area::new(egui::Id::unique("splash")).order(egui::Order::Foreground).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        ui.set_opacity(opacity);
        let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0.0, b.canvas_bg);
        let mut y = rect.min.y;
        while y < rect.max.y {
            let mut x = rect.min.x;
            while x < rect.max.x {
                p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(1.0, 1.0)), 0.0, b.grid_minor);
                x += 28.0;
            }
            y += 28.0;
        }
        let c = rect.center() - vec2(0.0, 60.0);
        let pulse = if rm { 1.0 } else { 0.7 + 0.3 * (std::f64::consts::TAU * 0.35 * now_s).sin() as f32 };
        for k in 0..4 {
            p.circle_filled(c, 60.0 + 10.0 * k as f32, alpha(t.accent, ((14 - 3 * k) as f32 * pulse) as u8));
        }
        p.circle(c, 52.0, mix(b.canvas_bg, t.accent, 0.18), Stroke::new(3.0, t.accent));
        icons::paint(&p, c, 64.0, Icon::Neuron, t.accent);
        p.text(c + vec2(0.0, 96.0), Align2::CENTER_CENTER, "BioNet", FontId::new(40.0, theme::bold()), b.card_title);
        p.text(c + vec2(0.0, 132.0), Align2::CENTER_CENTER, "A simulator for learning how real neurons work.", FontId::proportional(15.0), b.card_sub);
        // membrane trace
        let strip = Rect::from_center_size(c + vec2(0.0, 196.0), vec2(360.0, 64.0));
        let offset = if rm { 0.0 } else { (now_s * 120.0) as f32 };
        let pts: Vec<Pos2> = trace_points(strip.width(), strip.height(), offset).into_iter().map(|q| strip.min + q.to_vec2()).collect();
        let thr_y = strip.min.y + strip.height() * 0.25;
        for seg in crate::paint::dashed_polyline(&[pos2(strip.min.x, thr_y), pos2(strip.max.x, thr_y)], 6.0, 4.0) {
            p.line_segment(seg, Stroke::new(1.0, alpha(b.highlight, 150)));
        }
        p.add(Shape::line(pts, Stroke::new(2.0, t.accent)));
        // status
        let sy = c.y + 250.0;
        let msg = "Starting the simulation engine\u{2026}";
        let g = p.layout_no_wrap(msg.to_string(), FontId::proportional(14.0), b.card_title);
        let total = g.size().x + 14.0 + 8.0;
        let x0 = c.x - total / 2.0;
        if rm {
            icons::paint(&p, pos2(x0 + 7.0, sy), 14.0, Icon::Hourglass, t.info);
        } else {
            icons::paint_spinner(&p, pos2(x0 + 7.0, sy), 14.0, t.info, now_s);
        }
        p.galley(pos2(x0 + 22.0, sy - g.size().y / 2.0), g, b.card_title);
        if el >= SPLASH_HINT_S {
            p.text(pos2(c.x, sy + 26.0), Align2::CENTER_CENTER, SPLASH_HINT, FontId::proportional(13.0), b.card_sub);
        }
        let show_continue = el >= SPLASH_CONTINUE_S && s.dismissed_at.is_none();
        let show_builtin = offer_builtin && s.dismissed_at.is_none();
        let button = |ui: &mut Ui, center: Pos2, label: &str| -> bool {
            let r = Rect::from_center_size(center, vec2(220.0, 30.0));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
            widgets::button(&mut child, widgets::Kind::Secondary, None, label, true).clicked()
        };
        match (show_continue, show_builtin) {
            (true, true) => {
                if button(ui, pos2(c.x - 116.0, sy + 64.0), SPLASH_CONTINUE) {
                    out = SplashOut::Continue;
                }
                if button(ui, pos2(c.x + 116.0, sy + 64.0), crate::hostclient::USE_PRACTICE_NOW) {
                    out = SplashOut::UseBuiltIn;
                }
            }
            (true, false) => {
                if button(ui, pos2(c.x, sy + 64.0), SPLASH_CONTINUE) {
                    out = SplashOut::Continue;
                }
            }
            (false, true) => {
                if button(ui, pos2(c.x, sy + 64.0), crate::hostclient::USE_PRACTICE_NOW) {
                    out = SplashOut::UseBuiltIn;
                }
            }
            (false, false) => {}
        }
        if show_builtin {
            p.text(pos2(c.x, sy + 96.0), Align2::CENTER_CENTER, SPLASH_BUILTIN_CAPTION, FontId::proportional(12.0), b.card_sub);
        }
        let fact = format!("Did you know? {}", FACTS[s.fact % FACTS.len()]);
        let fg = p.layout(fact, FontId::proportional(14.0), b.card_sub, 520.0);
        let size = fg.size();
        p.galley(pos2(rect.center().x - size.x / 2.0, rect.max.y - 48.0 - size.y), fg, b.card_sub);
    });
    out
}

pub const FULL_NAME: &str = "Full engine";
pub const BUILTIN_NAME: &str = "Built-in engine";
pub const MOCK_NAME: &str = "Mock engine";
pub const PILL_TIP_STARTING: &str = "The full engine is starting. The first start can take up to a minute. Click for details.";
pub const PILL_TIP_BUILTIN: &str = "BioNet is using its built-in engine: simple neurons only. Click for details.";
pub const PILL_TIP_FULL: &str = "Full engine (Julia): every component can run. Click for details.";
pub const PILL_TIP_MOCK: &str = "Test engine with made-up neurons. Lessons need a real engine. Click for details.";
pub const PILL_TIP_STOPPED: &str = "The engine stopped. Click for details.";
pub const ENGINE_INFO_TITLE: &str = "Engine";
pub const BUILTIN_WHY_MISSING: &str = "BioNet is running on its built-in engine because the full engine (Julia) is not running on this computer.";
pub const BUILTIN_WHY_ASKED: &str = "BioNet is running on its built-in engine because you chose it while the full engine was starting.";
pub const BUILTIN_WHAT: &str = "Leaky integrate-and-fire neurons, random spike inputs and the standard synapses work exactly as in the full engine. The other components are greyed out, and many course lessons open in reading mode, because they need the full engine.";
pub const BUILTIN_HOW_INSTALL: &str = "To get the full engine, install BioNet with the standard installer, which includes Julia, then restart BioNet. Help > Student guide explains the details.";
pub const BUILTIN_HOW_ASKED: &str = "Restart BioNet to use the full engine again.";
pub const FULL_INFO_HEAD: &str = "Full engine (Julia)";
pub const FULL_INFO_TEXT: &str = "BioNet's complete simulator is running. Every component and every lesson experiment can run.";
pub const STARTING_INFO_HEAD: &str = "The engine is starting";
pub const STARTING_INFO_TEXT: &str = "The full engine (Julia) is loading. The first start can take up to a minute. You can already build a network; Run turns on when the engine is ready.";
pub const STOPPED_INFO_HEAD: &str = "The engine stopped";
pub const STOPPED_INFO_TEXT: &str = "Restart BioNet to try again. If it keeps happening, Help > Student guide lists common fixes.";
pub const MOCK_INFO_TEXT: &str = "A test engine with made-up neurons. Lessons need a real engine: start BioNet without --engine mock.";
pub const NO_ENGINE_TEXT: &str = "No engine is connected.";

/// What runs the simulation, as the student sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Starting,
    Building,
    Full,
    BuiltIn,
    Mock,
    Stopped,
    NoEngine,
}

/// The kind of a ready engine from its `Ready` name.
fn named_kind(engine_name: Option<&str>) -> EngineKind {
    match engine_name.map(str::to_lowercase).as_deref() {
        Some("bionet-ref") => EngineKind::BuiltIn,
        Some("mock") => EngineKind::Mock,
        _ => EngineKind::Full,
    }
}

pub fn engine_kind(status: &EngineStatus, engine_name: Option<&str>) -> EngineKind {
    match status {
        EngineStatus::Handshaking => EngineKind::Starting,
        EngineStatus::Building { .. } => EngineKind::Building,
        EngineStatus::Failed(_) => EngineKind::Stopped,
        EngineStatus::Disconnected => EngineKind::NoEngine,
        EngineStatus::Ready | EngineStatus::Built { .. } => named_kind(engine_name),
    }
}

/// The one name of an engine everywhere in the shell (pill, Simulation > Engine, engine window).
pub fn engine_display_name(engine_name: Option<&str>) -> &'static str {
    match engine_name.map(str::to_lowercase).as_deref() {
        None => "Engine",
        Some("bionet-ref") => BUILTIN_NAME,
        Some("mock") => MOCK_NAME,
        Some(_) => FULL_NAME,
    }
}

/// The engine state in plain words (Simulation > Engine row).
pub fn status_words(status: &EngineStatus) -> String {
    match status {
        EngineStatus::Handshaking => "starting".into(),
        EngineStatus::Ready => "ready".into(),
        EngineStatus::Building { .. } => "preparing the network".into(),
        EngineStatus::Built { neurons, synapses } => format!("ready ({neurons} neurons, {synapses} synapses built)"),
        EngineStatus::Failed(_) => "stopped".into(),
        EngineStatus::Disconnected => "not connected".into(),
    }
}

/// The raw reason the built-in engine took over (the engine window's Details).
pub fn fallback_details(reason: Option<&str>) -> String {
    reason.unwrap_or(crate::hostclient::FALLBACK_TEXT).to_string()
}

/// Engine status pill (menu row). Returns true when it was clicked (opens the engine window).
pub fn engine_pill(ui: &mut Ui, status: &EngineStatus, engine_name: Option<&str>, now_s: f64, look: Look) -> bool {
    engine_pill_sized(ui, status, engine_name, now_s, look, false)
}

/// `compact`: icon only (the text moves into the tooltip); used by the custom title bar on narrow windows.
pub fn engine_pill_sized(ui: &mut Ui, status: &EngineStatus, engine_name: Option<&str>, now_s: f64, look: Look, compact: bool) -> bool {
    let t = theme::tokens(ui.ctx());
    let spin = if look.reduce_motion { Icon::Hourglass } else { Icon::Spinner };
    let (icon, text, fg, bg, tip): (Icon, &str, Color32, Color32, &str) = match engine_kind(status, engine_name) {
        EngineKind::Starting => (spin, "Starting engine\u{2026}", t.info, t.info_soft, PILL_TIP_STARTING),
        EngineKind::Building => (spin, "Building\u{2026}", t.info, t.info_soft, "Preparing your network for the engine."),
        EngineKind::BuiltIn => (Icon::Dot, BUILTIN_NAME, t.info, t.info_soft, PILL_TIP_BUILTIN),
        EngineKind::Mock => (Icon::Dot, MOCK_NAME, t.text_muted, t.bg_sunken, PILL_TIP_MOCK),
        EngineKind::Full => (Icon::Dot, FULL_NAME, t.success, t.success_soft, PILL_TIP_FULL),
        EngineKind::Stopped => (Icon::Error, "Engine stopped", t.danger, t.danger_soft, PILL_TIP_STOPPED),
        EngineKind::NoEngine => (Icon::Ring, "No engine", t.text_muted, t.bg_sunken, NO_ENGINE_TEXT),
    };
    let font = FontId::new(12.0, theme::bold());
    let tw = ui.painter().layout_no_wrap(text.to_string(), font.clone(), fg).size().x;
    let w = if compact { 30.0 } else { 18.0 + tw + 14.0 + 4.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 22.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(rect, 11.0, bg);
    let c = pos2(rect.min.x + 9.0 + 6.0, rect.center().y);
    if icon == Icon::Spinner {
        icons::paint_spinner(p, c, 12.0, fg, now_s);
    } else if icon == Icon::Error {
        icons::paint2(p, c, 12.0, icon, fg, bg);
    } else {
        icons::paint(p, c, 12.0, icon, fg);
    }
    if compact {
        return resp.on_hover_text(format!("{text}. {tip}")).clicked();
    }
    p.text(pos2(rect.min.x + 9.0 + 12.0 + 5.0, rect.center().y), Align2::LEFT_CENTER, text, font, fg);
    resp.on_hover_text(tip).clicked()
}

/// Inputs of the engine window (opened by the pill, Simulation > Engine > About the engines, and the notice's Details).
pub struct EngineInfoCtx<'a> {
    pub status: &'a EngineStatus,
    pub engine_name: Option<&'a str>,
    pub engine_version: Option<&'a str>,
    pub fallback_reason: Option<&'a str>,
    /// "Use the built-in engine now" is possible (still starting and the client can fall back).
    pub can_fall_back: bool,
    pub backend: crate::settings::Backend,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineInfoOut {
    None,
    UseBuiltIn,
}

fn info_details(ui: &mut Ui, text: &str) {
    egui::CollapsingHeader::new("Details").id_salt("engine_info_details").default_open(false).show(ui, |ui| {
        ui.add(egui::Label::new(text).selectable(true).wrap());
    });
}

/// The engine window: which engine runs, what that means for the student, and what to do (A1).
pub fn engine_info_window(ctx: &egui::Context, open: &mut bool, cx: &EngineInfoCtx) -> EngineInfoOut {
    let t = theme::tokens(ctx);
    let mut out = EngineInfoOut::None;
    let kind = match engine_kind(cx.status, cx.engine_name) {
        EngineKind::Building => named_kind(cx.engine_name),
        k => k,
    };
    egui::Window::new(theme::b(ENGINE_INFO_TITLE).size(18.0)).open(open).collapsible(false).resizable(false).default_width(420.0).anchor(Align2::RIGHT_TOP, [-16.0, crate::settings::SETTINGS_TOP]).show(ctx, |ui| {
        ui.set_max_width(420.0);
        let para = |ui: &mut Ui, s: &str| {
            ui.add(egui::Label::new(s).wrap());
        };
        match kind {
            EngineKind::BuiltIn => {
                ui.label(theme::b(BUILTIN_NAME).size(15.0));
                let asked = cx.fallback_reason.is_some_and(|r| r.contains("as you asked"));
                para(ui, if asked { BUILTIN_WHY_ASKED } else { BUILTIN_WHY_MISSING });
                para(ui, BUILTIN_WHAT);
                para(ui, if asked { BUILTIN_HOW_ASKED } else { BUILTIN_HOW_INSTALL });
                info_details(ui, &fallback_details(cx.fallback_reason));
            }
            EngineKind::Full => {
                ui.label(theme::b(FULL_INFO_HEAD).size(15.0));
                para(ui, FULL_INFO_TEXT);
                if let Some(v) = cx.engine_version {
                    ui.label(theme::muted(format!("Version {v}"), &t).size(12.0));
                }
                para(ui, &format!("Compute device: {}. You can change it in Settings > Advanced; it applies the next time BioNet starts.", cx.backend.label()));
            }
            EngineKind::Starting | EngineKind::Building => {
                ui.label(theme::b(STARTING_INFO_HEAD).size(15.0));
                para(ui, STARTING_INFO_TEXT);
                if cx.can_fall_back {
                    if widgets::button(ui, widgets::Kind::Secondary, None, crate::hostclient::USE_PRACTICE_NOW, true).clicked() {
                        out = EngineInfoOut::UseBuiltIn;
                    }
                    ui.label(theme::muted(SPLASH_BUILTIN_CAPTION, &t).size(12.0));
                }
            }
            EngineKind::Stopped => {
                ui.label(theme::b(STOPPED_INFO_HEAD).size(15.0));
                para(ui, STOPPED_INFO_TEXT);
                if let EngineStatus::Failed(m) = cx.status {
                    info_details(ui, m);
                }
            }
            EngineKind::Mock => {
                ui.label(theme::b(MOCK_NAME).size(15.0));
                para(ui, MOCK_INFO_TEXT);
            }
            EngineKind::NoEngine => para(ui, NO_ENGINE_TEXT),
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_rules() {
        let mut s = SplashState::new(0);
        s.update(0.0, false);
        s.update(0.5, false);
        assert!(s.visible(0.5, false));
        s.update(0.5, true);
        assert!(s.dismissed_at.is_none(), "min duration");
        s.update(0.9, true);
        assert_eq!(s.dismissed_at, Some(0.9));
        assert!((s.opacity(1.025, false) - 0.75).abs() < 1e-3);
        assert_eq!(s.opacity(1.2, false), 0.0);
        assert!(!s.visible(1.2, false));
        assert_eq!(s.opacity(0.91, true), 0.0);
        let mut s2 = SplashState::new(0);
        s2.update(0.0, false);
        s2.update(19.9, false);
        assert!(s2.dismissed_at.is_none());
        s2.update(20.0, false);
        assert_eq!(s2.dismissed_at, Some(20.0));
    }

    #[test]
    fn trace_in_bounds() {
        for off in [0.0, 50.0, 300.5] {
            for p in trace_points(360.0, 64.0, off) {
                assert!(p.x >= 0.0 && p.x <= 360.0 && p.y >= 0.0 && p.y <= 64.0, "{p:?}");
            }
        }
    }

    #[test]
    fn engine_names_are_one_pair() {
        assert_eq!(engine_display_name(Some("bionet-ref")), "Built-in engine");
        assert_eq!(engine_display_name(Some("bionet-julia")), "Full engine");
        assert_eq!(engine_display_name(Some("mock")), "Mock engine");
        assert_eq!(engine_display_name(None), "Engine");
        assert_eq!(engine_kind(&EngineStatus::Ready, Some("bionet-ref")), EngineKind::BuiltIn);
        assert_eq!(engine_kind(&EngineStatus::Built { neurons: 1, synapses: 0 }, Some("bionet-julia")), EngineKind::Full);
        assert_eq!(engine_kind(&EngineStatus::Handshaking, None), EngineKind::Starting);
        assert_eq!(status_words(&EngineStatus::Built { neurons: 10, synapses: 2 }), "ready (10 neurons, 2 synapses built)");
        for s in [PILL_TIP_STARTING, PILL_TIP_BUILTIN, PILL_TIP_FULL, BUILTIN_WHAT, SPLASH_HINT, SPLASH_BUILTIN_CAPTION] {
            assert!(!s.contains("practice"), "{s}");
        }
        // one name for the built-in engine everywhere: status bar and log, Problems, sweeps, lessons (integration pass)
        assert_eq!(crate::research::status::engine_display_name("bionet-ref"), BUILTIN_NAME);
        assert_eq!(crate::research::status::engine_display_name("bionet-julia"), FULL_NAME);
        assert!(!crate::hostclient::is_fallback_text(crate::problems::PRACTICE_WHY), "the Problems text is not a fallback notice");
        for s in [crate::problems::PRACTICE_WHY, crate::tutorial::avail::PRACTICE_CALLOUT, crate::tutorial::avail::READ_ONLY_CALLOUT, crate::tutorial::avail::READ_ONLY_TOAST] {
            assert!(!s.to_lowercase().contains("practice engine"), "{s}");
        }
        for parts in [vec![], vec!["A".to_string()], vec!["A".to_string(), "B".to_string()]] {
            let t = crate::instruments::no_engine_text(&parts);
            assert!(!t.to_lowercase().contains("practice engine"), "{t}");
        }
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use super::*;

    #[test]
    fn splash_offers_the_built_in_engine_after_a_wait() {
        let clock = crate::mock::ManualClock::new();
        let c2 = clock.clone();
        let make_ref: Box<dyn FnOnce() -> Box<dyn crate::engine::EngineClient>> = Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(c2))));
        let fb = crate::hostclient::FallbackClient::new(Some(Box::new(crate::headless::SilentEngine)), make_ref);
        let mut h = crate::headless::Headless::with_engine(Box::new(fb), clock);
        h.app.workspace = crate::workspace::Workspace::Research;
        h.app.splash = Some(SplashState::new(0));
        h.frames(2);
        assert!(!crate::shot::collect_texts(&h.last_shapes).iter().any(|t| t == crate::hostclient::USE_PRACTICE_NOW), "not before 8 s");
        h.time += 9.0;
        h.frames(3);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == SPLASH_BUILTIN_CAPTION), "{texts:?}");
        assert!(texts.iter().any(|t| t == SPLASH_HINT), "{texts:?}");
        let (_, r) = crate::shot::visible_texts(&h.last_shapes, h.screen)
            .into_iter()
            .find(|(t, r)| t == crate::hostclient::USE_PRACTICE_NOW && r.min.y > crate::theme::TOPBAR_MENU_H + crate::theme::TOPBAR_TRANSPORT_H)
            .expect("the offer on the splash");
        h.click(r.center());
        h.frames(6);
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
        assert!(h.app.splash.as_ref().is_none_or(|s| s.dismissed_at.is_some()), "the splash closes");
    }
}
