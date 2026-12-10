//! Banner queue (plan section 14.5): one at a time, top-centre *below the two top bars* (never over the menu or
//! the transport bar, usability P2-15), 380 px, never during a capture, a demo or a celebration. Fade and slide
//! 20 px in 0.35 s, dwell 3.5 s, out 0.35 s; reduce motion: static for 4 s.
use crate::app::BioNetApp;
use crate::game::icons::{self, GameIcon};
use crate::game::session::{Banner, BannerKind};
use crate::theme;
use crate::widgets;

pub const IN_S: f64 = 0.35;
pub const DWELL_S: f64 = 3.5;
pub const OUT_S: f64 = 0.35;
pub const TOTAL_S: f64 = IN_S + DWELL_S + OUT_S;
pub const WIDTH: f32 = 380.0;

/// Gap between the transport bar and the banner at rest.
pub const REST_Y: f32 = 10.0;
/// How far the banner slides while it fades in or out (it starts below the bars, never over them).
pub const SLIDE: f32 = 20.0;

/// (y offset px below the top bars, opacity) at `age` seconds. Never negative: the banner stays below the bars.
pub fn phase(age: f64, reduce_motion: bool) -> (f32, f32) {
    if reduce_motion {
        return (REST_Y, 1.0);
    }
    let cubic_out = |k: f64| 1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3);
        if age < IN_S {
        let e = cubic_out(age / IN_S);
        (REST_Y + SLIDE * (1.0 - e as f32), e as f32)
    } else if age < IN_S + DWELL_S {
        (REST_Y, 1.0)
    } else {
        let k = ((age - IN_S - DWELL_S) / OUT_S).clamp(0.0, 1.0);
        (REST_Y + SLIDE * cubic_out(k) as f32, (1.0 - k) as f32)
    }
}

/// Top edge of the banner on `screen`: below the menu and transport bars.
pub fn top_y(screen: egui::Rect, age: f64, reduce_motion: bool) -> f32 {
    screen.min.y + theme::TOPBAR_MENU_H + theme::TOPBAR_TRANSPORT_H + phase(age, reduce_motion).0
}

pub fn duration(reduce_motion: bool) -> f64 {
    if reduce_motion {
        4.0
    } else {
        TOTAL_S
    }
}

fn blocked(app: &BioNetApp) -> bool {
    app.lesson.as_ref().is_some_and(|r| r.capture.is_some() || r.demo.is_some() || r.celebrate.is_some())
}

fn icon_of(b: &Banner) -> GameIcon {
    match b.kind {
        BannerKind::Badge(c) => icons::badge_icon(c),
        BannerKind::Discovery => GameIcon::Hexagon,
        BannerKind::Rank => GameIcon::Chevron,
        BannerKind::Streak => GameIcon::Flame,
    }
}

pub fn banner_ui(app: &mut BioNetApp, ctx: &egui::Context) {
    let rm = app.settings.reduce_motion;
    let now = app.now_s;
    if app.game.banner.as_ref().is_some_and(|(_, s)| now - s >= duration(rm)) {
        app.game.banner = None;
    }
    if app.game.banner.is_none() && !blocked(app) {
        if let Some(b) = app.game.core.banners.pop_front() {
            if let Some(id) = &b.badge {
                if let Some(r) = app.game.core.profile.badges.get_mut(id) {
                    r.seen = true;
                    app.game.core.dirty = true;
                }
            }
            app.game.banner = Some((b, now));
        }
    }
    let Some((b, start)) = app.game.banner.clone() else { return };
    let age = now - start;
    let (_, a) = phase(age, rm);
    app.anim_until.extend(start + duration(rm));
    let t = theme::tokens(ctx);
    let stripe = match b.kind {
        BannerKind::Rank => t.accent,
        BannerKind::Streak => t.tab_lesson,
        _ => t.warning,
    };
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("game_banner"))
        .order(egui::Order::Tooltip)
        .pivot(egui::Align2::CENTER_TOP)
        .fixed_pos(egui::pos2(screen.center().x, top_y(screen, age, rm)))
        .interactable(false)
        .show(ctx, |ui| {
            ui.set_opacity(a);
            widgets::overlay_frame(&t).show(ui, |ui| {
                ui.set_width(WIDTH);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(4.0, 40.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 2.0, stripe);
                    super::game_icon(ui, icon_of(&b), 26.0, stripe);
                    ui.vertical(|ui| {
                        ui.label(theme::b(&b.title).size(15.0));
                        ui.label(egui::RichText::new(&b.text).size(13.0));
                    });
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phases() {
        assert_eq!(phase(0.0, false), (REST_Y + SLIDE, 0.0));
        assert_eq!(phase(1.0, false), (REST_Y, 1.0));
        let (_, a) = phase(TOTAL_S, false);
        assert!(a.abs() < 1e-6);
        assert_eq!(phase(0.0, true), (REST_Y, 1.0));
        assert_eq!(duration(true), 4.0);
    }

    /// Usability P2-15: at no time does the banner cover the menu bar or the transport bar.
    #[test]
    fn banner_never_covers_the_top_bars() {
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let bars = theme::TOPBAR_MENU_H + theme::TOPBAR_TRANSPORT_H;
        for rm in [false, true] {
            for i in 0..=100 {
                let age = TOTAL_S * i as f64 / 100.0;
                assert!(top_y(screen, age, rm) >= bars, "age {age}: banner at {} over the bars ({bars})", top_y(screen, age, rm));
            }
        }
    }
}
