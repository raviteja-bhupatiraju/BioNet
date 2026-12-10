//! The game section of learn's celebration card (plan sections 14.5 and 14.7): stars popping in, the
//! criteria, `+XP` count-up, the rank bar, new badges, the next level, and a Reference link. Reduce
//! motion draws the final state at once. Animations are time-boxed (`ANIM_TOTAL_S`).
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::session::LevelResult;
use crate::theme;
use egui::Ui;

pub const STAR_S: f64 = 0.45;
pub const STAR_GAP_S: f64 = 0.3;
pub const SPARK_S: f64 = 0.6;
pub const XP_S: f64 = 0.9;
pub const RANK_S: f64 = 0.6;
/// End of the last animation after the card opens (3 stars + sparks; all well under 4 s).
pub const ANIM_TOTAL_S: f64 = 2.0 * STAR_GAP_S + STAR_S + SPARK_S + 0.3;

/// PiSim's ease-out-back.
pub fn ease_out_back(x: f32) -> f32 {
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

/// (scale, alpha) of star `i` at `age` seconds.
pub fn star_phase(i: usize, age: f64, reduce_motion: bool) -> (f32, f32) {
    if reduce_motion {
        return (1.0, 1.0);
    }
    let k = ((age - 0.3 - i as f64 * STAR_GAP_S) / STAR_S).clamp(0.0, 1.0) as f32;
    (0.6 + 0.4 * ease_out_back(k), k)
}

pub fn xp_shown(r: &LevelResult, age: f64, reduce_motion: bool) -> u32 {
    if reduce_motion {
        return r.xp_gained();
    }
    (r.xp_gained() as f64 * (age / XP_S).clamp(0.0, 1.0)).round() as u32
}

pub fn title_of(r: Option<&LevelResult>) -> &'static str {
    match r {
        Some(r) if r.finale => copy::CELEBRATE_SUMMIT,
        Some(r) if r.is_boss() => copy::CELEBRATE_BOSS,
        Some(r) if r.kind == Some(crate::game::data::NodeKind::Lab) => copy::CELEBRATE_LAB,
        _ => copy::CELEBRATE_LESSON,
    }
}

/// Owned data the section draws (no borrow of the app while learn's card runs).
#[derive(Clone, Debug)]
pub struct SectionData {
    pub result: LevelResult,
    pub badge_titles: Vec<String>,
    pub rank_titles: (String, Option<String>),
    pub rank_frac: f32,
    pub to_next: Option<u32>,
    pub start_s: f64,
    pub reduce_motion: bool,
}

pub fn section(ui: &mut Ui, d: &SectionData, now_s: f64) -> bool {
    let t = theme::tokens(ui.ctx());
    let age = now_s - d.start_s;
    let mut reference = false;
    ui.separator();
    // stars
    let (rect, _) = ui.allocate_exact_size(egui::vec2(3.0 * 40.0, 40.0), egui::Sense::hover());
    let earned = d.result.stars.count();
    for i in 0..3usize {
        let c = egui::pos2(rect.min.x + 20.0 + i as f32 * 40.0, rect.center().y);
        let (scale, alpha) = star_phase(i, age, d.reduce_motion);
        if (i as u8) < earned {
            let col = theme::alpha(t.warning, (alpha * 255.0) as u8);
            ui.painter().add(crate::game::icons::star_outline(c, 30.0, t.text_faint));
            ui.painter().extend(crate::game::icons::star_filled(c, 30.0 * scale, col));
            let spark_k = ((age - 0.3 - i as f64 * STAR_GAP_S - STAR_S) / SPARK_S).clamp(0.0, 1.0) as f32;
            if !d.reduce_motion && spark_k > 0.0 && spark_k < 1.0 {
                for s in 0..10u64 {
                    let h = crate::game::profile::splitmix64(s + 17 * i as u64);
                    let a = (h % 628) as f32 / 100.0;
                    let r = 14.0 + 16.0 * spark_k;
                    ui.painter().circle_filled(c + egui::vec2(a.cos(), a.sin()) * r, 1.6, theme::alpha(t.warning, ((1.0 - spark_k) * 255.0) as u8));
                }
            }
        } else {
            ui.painter().add(crate::game::icons::star_outline(c, 30.0, t.text_faint));
        }
    }
    ui.horizontal_wrapped(|ui| {
        for (text, met) in &d.result.criteria {
            crate::widgets::status_mark(ui, if *met { crate::widgets::Status::Pass } else { crate::widgets::Status::Idle }, 0.0, true);
            ui.label(egui::RichText::new(text.split(':').next().unwrap_or(text)).size(13.0)).on_hover_text(text);
        }
    });
    ui.horizontal(|ui| {
        ui.label(theme::b(copy::fill(copy::XP_PLUS, &[("n", &xp_shown(&d.result, age, d.reduce_motion).to_string())])).color(t.info).size(18.0));
        ui.label(egui::RichText::new(&d.rank_titles.0).color(t.accent));
        if let Some(next) = &d.rank_titles.1 {
            ui.label(theme::muted(copy::fill(copy::RANK_TO_NEXT, &[("n", &d.to_next.unwrap_or(0).to_string()), ("next", next)]), &t));
        }
    });
    let k = if d.reduce_motion { 1.0 } else { ((age - XP_S * 0.5) / RANK_S).clamp(0.0, 1.0) as f32 };
    let k = 1.0 - (1.0 - k).powi(3);
    super::bar(ui, d.rank_frac * k, 300.0, t.accent, &t);
    if !d.badge_titles.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for b in d.badge_titles.iter().take(3) {
                crate::widgets::chip(ui, None, &copy::fill(copy::NEW_BADGE, &[("t", b)]), t.warning, theme::alpha(t.warning, 40));
            }
            if d.badge_titles.len() > 3 {
                ui.label(copy::fill(copy::MORE_BADGES, &[("n", &(d.badge_titles.len() - 3).to_string())]));
            }
        });
    }
    if let Some((_, title)) = &d.result.next {
        ui.label(theme::muted(copy::fill(copy::UNLOCKED, &[("t", title)]), &t));
    }
    if let Some((a, b)) = d.result.pages {
        if ui.link(copy::fill(copy::REFERENCE_PP, &[("a", &a.to_string()), ("b", &b.to_string())])).clicked() {
            reference = true;
        }
    }
    reference
}

impl BioNetApp {
    /// After "Back to the map" in the celebration: reopen the map when the level came from it.
    pub fn game_after_back(&mut self) {
        let from_map = self.game.core.last_result.as_ref().is_some_and(|r| r.from == crate::game::LaunchFrom::Map);
        if from_map && self.game.enabled() {
            self.game.map.opened_s = Some(self.now_s);
            self.game.screen = crate::game::GameScreen::Map;
        }
    }

    /// The "Game features" switch of Settings (profile setting, G-D7).
    pub fn game_set_features(&mut self, on: bool) {
        if self.game.core.profile.settings.game_features != on {
            self.game.core.profile.settings.game_features = on;
            let t = self.game.core.teacher.clone();
            self.game.core.set_teacher(t);
            self.game.core.dirty = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anim_bounded() {
        const { assert!(ANIM_TOTAL_S <= 4.0) };
        assert_eq!(star_phase(0, 0.0, true), (1.0, 1.0));
        let (s, a) = star_phase(2, ANIM_TOTAL_S, false);
        assert!((s - 1.0).abs() < 1e-5 && (a - 1.0).abs() < 1e-5);
        assert!((ease_out_back(1.0) - 1.0).abs() < 1e-6);
        assert!(ease_out_back(0.7) > 1.0, "overshoots");
    }
}
