//! Badge cabinet (plan section 14.5): Badges, Discoveries, Codex and the Figure Album.
use super::Action;
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::data::{BadgeCategory, BadgeSpec};
use crate::game::icons;
use crate::game::profile::FigureState;
use crate::game::GameScreen;
use crate::theme;
use egui::Ui;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CabinetTab {
    #[default]
    Badges,
    Discoveries,
    Codex,
    Figures,
}

fn badge_tile(ui: &mut Ui, b: &BadgeSpec, earned: Option<i64>) {
    let t = theme::tokens(ui.ctx());
    let hidden = b.hidden && earned.is_none();
    let col = match (earned.is_some(), b.category) {
        (false, _) => t.text_faint,
        (true, BadgeCategory::Campaign) => t.warning,
        (true, BadgeCategory::Practice) => t.tab_lesson,
        (true, BadgeCategory::Codex) => t.info,
        (true, BadgeCategory::Discovery) => t.accent,
    };
    let resp = egui::Frame::new()
        .fill(t.bg_raised)
        .stroke(egui::Stroke::new(1.0, t.line))
        .corner_radius(egui::CornerRadius::same(theme::R_MD))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(168.0);
            ui.set_height(68.0);
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                icons::paint(ui.painter(), r.center(), 28.0, icons::badge_icon(b.category), col);
                if hidden {
                    // a painted "?" (a hook and a dot), never a glyph
                    let c = r.center();
                    let p = ui.painter();
                    let s = egui::Stroke::new(2.0, col);
                    p.add(egui::Shape::line(vec![c + egui::vec2(-3.5, -4.0), c + egui::vec2(-2.0, -6.5), c + egui::vec2(2.0, -6.5), c + egui::vec2(3.5, -4.0), c + egui::vec2(0.0, -0.5), c + egui::vec2(0.0, 2.0)], s));
                    p.circle_filled(c + egui::vec2(0.0, 5.5), 1.4, col);
                }
                ui.vertical(|ui| {
                    let title = if hidden { copy::HIDDEN_BADGE.to_string() } else { b.title.clone() };
                    ui.label(theme::b(title).size(13.5));
                    let desc = if hidden { b.riddle.clone().unwrap_or_default() } else { b.desc.clone() };
                    ui.label(egui::RichText::new(desc).size(11.5).color(t.text_muted));
                    if let Some(d) = earned {
                        ui.label(egui::RichText::new(copy::fill(copy::EARNED_ON, &[("d", &crate::game::review::iso_date(d))])).size(11.0).color(t.text_faint));
                    }
                });
            });
        })
        .response;
    let state = if earned.is_some() { "earned" } else if hidden { "hidden" } else { "not yet" };
    let name = if hidden { copy::HIDDEN_BADGE } else { b.title.as_str() };
    super::label_widget(&resp, &format!("Badge {name}, {state}"));
}

/// A short title for a Figure Album card: the caption summary up to its colon (polish item 7: "Figure 2.8" with
/// what it shows, not a bare "2.8").
pub fn figure_title(caption_summary: &str) -> String {
    let head = caption_summary.split([':', ';']).next().unwrap_or(caption_summary).trim().trim_end_matches('.');
    super::card::truncate(head, 70)
}

pub fn cabinet_screen(ui: &mut Ui, app: &BioNetApp, tab: CabinetTab, acts: &mut Vec<Action>) {
    super::header(ui, app, acts);
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let (e, n) = crate::game::badges::earned_of(&g.profile, &g.catalog);
    let mut sel = tab;
    let badges_label = copy::fill(copy::BADGES_N, &[("n", &e.to_string()), ("m", &n.to_string())]);
    if crate::widgets::segmented(ui, &mut sel, &[(CabinetTab::Badges, badges_label.as_str()), (CabinetTab::Discoveries, copy::DISCOVERIES), (CabinetTab::Codex, copy::CODEX), (CabinetTab::Figures, copy::FIGURE_ALBUM)]) {
        acts.push(Action::Open(GameScreen::Cabinet(sel)));
    }
    ui.add_space(theme::SP_M);
    let cols = ((ui.available_width() / 192.0).floor() as usize).max(1);
    egui::ScrollArea::vertical().id_salt("cabinet").show(ui, |ui| match tab {
        CabinetTab::Badges | CabinetTab::Discoveries => {
            let disc = tab == CabinetTab::Discoveries;
            ui.vertical(|ui| {
                // Badges: every badge (hidden ones as riddles); Discoveries: the sandbox ones only.
                // earned first, then the riddles of hidden badges, then the rest
                let mut list: Vec<&BadgeSpec> = g.catalog.badges.iter().filter(|b| !disc || b.category == BadgeCategory::Discovery).collect();
                list.sort_by_key(|b| (!g.profile.badges.contains_key(&b.id), !b.hidden));
                for row in list.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        for b in row {
                            badge_tile(ui, b, g.profile.badges.get(&b.id).map(|r| r.day));
                        }
                    });
                }
            });
        }
        CabinetTab::Codex => {
            let c = &g.profile.codex;
            ui.label(copy::fill(
                copy::CODEX_COUNTS,
                &[("g", &c.glossary.len().to_string()), ("e", &c.equations.len().to_string()), ("t", &c.tables.len().to_string()), ("s", &c.errata.len().to_string()), ("r", &c.reading.len().to_string())],
            ));
            ui.horizontal_wrapped(|ui| {
                for w in &c.glossary {
                    crate::widgets::tag_chip(ui, w);
                }
            });
            for wid in &c.reading {
                if let Some(rc) = g.campaign.world(wid).and_then(|w| w.reading_card.as_ref()) {
                    crate::widgets::card(ui, |ui| {
                        ui.label(theme::b(&rc.title));
                        for en in &rc.entries {
                            ui.label(format!("{} ({}) {}", en.author, en.year, en.title));
                        }
                    });
                }
            }
        }
        CabinetTab::Figures => {
            let figs = &g.profile.codex.figures;
            if figs.is_empty() {
                ui.label(theme::muted(copy::FIGURES_EMPTY, &t));
            }
            ui.horizontal_wrapped(|ui| {
                for (id, f) in figs {
                    let entry = app.tutorial.data.figures.figures.iter().find(|e| e.figure == *id);
                    // a fixed-width tile (widgets::card fills the row); title under the figure number
                    let tt = theme::tokens(ui.ctx());
                    let r = egui::Frame::new().fill(tt.bg_raised).stroke(egui::Stroke::new(1.0, tt.line)).corner_radius(8.0).inner_margin(10.0).show(ui, |ui| {
                        ui.set_width(200.0);
                        ui.vertical(|ui| {
                        let head = copy::fill(copy::FIGURE_HEAD, &[("id", id)]);
                        ui.label(theme::b(head));
                        if let Some(e) = entry {
                            ui.add(egui::Label::new(egui::RichText::new(figure_title(&e.caption_summary)).size(12.0)).wrap());
                        }
                        let state = match (f.state, f.rmse) {
                            (FigureState::Reproduced, _) => copy::FIG_MATCHED.to_string(),
                            (FigureState::Viewed, _) => copy::FIG_VIEWED.to_string(),
                        };
                        ui.label(egui::RichText::new(state).size(11.5).color(t.text_muted));
                        });
                        ui.interact(ui.min_rect(), egui::Id::unique(("fig", id)), egui::Sense::click()).clicked()
                    })
                    .inner;
                    if r {
                        acts.push(Action::Figure(id.clone()));
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn figure_titles_short() {
        assert_eq!(super::figure_title("Voltage of an integrate-and-fire neuron under constant current: a saw-tooth that climbs."), "Voltage of an integrate-and-fire neuron under constant current");
        assert_eq!(super::figure_title("A phase plane."), "A phase plane");
        assert!(super::figure_title(&"x".repeat(200)).chars().count() <= 70);
    }
}
