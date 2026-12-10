//! Level card (plan section 14.5): what the level is, its star criteria, the best result, soft locks,
//! and the play buttons. Soft locks never block: "Play anyway" is always there.
use super::Action;
use crate::app::BioNetApp;
use crate::game::campaign::{CNode, CWorld, NodeState};
use crate::game::copy;
use crate::game::data::NodeKind;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::Ui;

pub fn overline(n: &CNode, w: &CWorld) -> String {
    match n.kind {
        NodeKind::Level => match crate::lesson::text::course_number(&n.id) {
            Some(k) => copy::fill(copy::LESSON_K, &[("k", &k), ("world", &w.title)]),
            None => copy::fill(copy::LEVEL_K, &[("k", &n.number.to_string()), ("world", &w.title)]),
        },
        NodeKind::Boss => copy::BOSS.to_string(),
        NodeKind::Lab => copy::LAB.to_string(),
        NodeKind::Minigame => copy::MINI_GAME.to_string(),
    }
}

/// The whole card: body, then the play buttons.
pub fn card_ui(ui: &mut Ui, app: &BioNetApp, w: &CWorld, n: &CNode, state: NodeState, acts: &mut Vec<Action>) {
    card_body(ui, app, w, n, state, acts);
    play_row(ui, app, n, state, acts);
}

/// The label of the main button: `Play`, `Play again` or (soft lock) `Play anyway`.
pub fn play_label(app: &BioNetApp, n: &CNode, state: NodeState) -> &'static str {
    let g = &app.game.core;
    if state == NodeState::Later && g.campaign.missing_prereq(n, &g.profile).is_some() {
        copy::PLAY_ANYWAY
    } else if g.profile.levels.get(&n.id).is_some_and(|r| r.done()) {
        copy::PLAY_AGAIN
    } else {
        copy::PLAY_BTN
    }
}

/// The card's action buttons (the map pins them under the card so they never scroll away, usability P1-4).
pub fn play_row(ui: &mut Ui, app: &BioNetApp, n: &CNode, state: NodeState, acts: &mut Vec<Action>) {
    let pages = n.info.as_ref().and_then(|i| i.pages);
    match state {
        NodeState::ComingSoon => {}
        NodeState::NeedsJulia => {
            if widgets::button(ui, Kind::Primary, Some(crate::icons::Icon::Book), copy::OPEN_REFERENCE, true).clicked() {
                acts.push(Action::Reference { lesson: n.id.clone(), page: pages.map(|p| p.0) });
            }
        }
        _ if n.kind == NodeKind::Minigame => {
            if widgets::button(ui, Kind::Primary, Some(crate::icons::Icon::Play), copy::PLAY_BTN, true).clicked() {
                acts.push(Action::MiniGame(n.id.clone()));
            }
        }
        _ => {
            let label = play_label(app, n, state);
            ui.horizontal_wrapped(|ui| {
                let kind = if label == copy::PLAY_ANYWAY { Kind::Secondary } else { Kind::Primary };
                if widgets::button(ui, kind, Some(crate::icons::Icon::Play), label, true).clicked() {
                    acts.push(Action::Play { id: n.id.clone(), step: None });
                }
                if let Some((a, _)) = pages {
                    if widgets::button(ui, Kind::Ghost, Some(crate::icons::Icon::Book), copy::REFERENCE, true).clicked() {
                        acts.push(Action::Reference { lesson: n.id.clone(), page: Some(a) });
                    }
                }
            });
        }
    }
}

/// "1 try" / "3 tries" and "under a minute" / "4 min" (usability P3-25).
pub fn best_line(stars: u8, attempts: u32, seconds: f64) -> String {
    let tries = copy::plural(attempts.max(1), copy::TRY_ONE, copy::TRIES_N);
    let mins = (seconds / 60.0).round() as u32;
    let time = if mins == 0 { copy::UNDER_A_MINUTE.to_string() } else { copy::fill(copy::MINUTES_N, &[("n", &mins.to_string())]) };
    copy::fill(copy::BEST_LINE, &[("s", &stars.to_string()), ("tries", &tries), ("time", &time)])
}

/// Everything of the card except the action buttons.
pub fn card_body(ui: &mut Ui, app: &BioNetApp, w: &CWorld, n: &CNode, state: NodeState, acts: &mut Vec<Action>) {
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let col = crate::game::icons::world_color(&w.color, &t);
    ui.label(theme::overline(&overline(n, w), &t).color(col));
    ui.label(theme::b(&n.title).size(17.0));
    let pages = n.info.as_ref().and_then(|i| i.pages);
    ui.horizontal_wrapped(|ui| {
        if let Some((a, b)) = pages {
            let txt = if a == b { copy::fill(copy::REFERENCE_P, &[("a", &a.to_string())]) } else { copy::fill(copy::REFERENCE_PP, &[("a", &a.to_string()), ("b", &b.to_string())]) };
            if ui.link(txt).clicked() {
                acts.push(Action::Reference { lesson: n.id.clone(), page: Some(a) });
            }
        }
        if let Some(i) = &n.info {
            ui.label(theme::muted(copy::fill(copy::ABOUT_MIN, &[("n", &i.minutes_or_estimate().to_string())]), &t));
        }
    });
    match state {
        NodeState::ComingSoon => {
            crate::widgets::callout(ui, crate::widgets::Status::Info, copy::COMING_SOON_CARD);
            return;
        }
        NodeState::NeedsJulia => {
            crate::widgets::callout(ui, crate::widgets::Status::Info, copy::NEEDS_JULIA_CARD);
            return;
        }
        _ => {}
    }
    if n.kind == NodeKind::Minigame {
        return;
    }
    if let Some(i) = &n.info {
        if !i.learning_goals.is_empty() {
            ui.label(theme::b(copy::YOU_WILL_LEARN));
            for goal in i.learning_goals.iter().take(3) {
                ui.label(format!("\u{2022} {goal}"));
            }
        }
    }
    ui.add_space(theme::SP_S);
    let rec = g.profile.levels.get(&n.id);
    let best = rec.and_then(|r| r.best.clone());
    let met = [best.as_ref().is_some_and(|b| b.finished), best.as_ref().is_some_and(|b| b.scientist), best.as_ref().is_some_and(|b| b.master)];
    for (k, c) in g.criteria(&n.id).iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
            crate::game::icons::paint_star(ui.painter(), r.center(), 13.0, met[k.min(2)], t.warning, t.text_faint);
            let txt = egui::RichText::new(c).size(13.0);
            ui.label(if met[k.min(2)] { txt.color(t.success) } else { txt });
        });
    }
    if !n.spec.bonus.is_empty() {
        ui.label(theme::overline(copy::BONUS_MEDALS, &t));
        for b in &n.spec.bonus {
            ui.horizontal(|ui| {
                let won = rec.and_then(|r| r.medals.get(&b.id)).copied();
                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                let mc = crate::game::icons::medal_color(b.medal, &t);
                if won.is_some() {
                    ui.painter().circle_filled(r.center(), 6.0, mc);
                } else {
                    ui.painter().circle_stroke(r.center(), 6.0, egui::Stroke::new(1.5, mc));
                }
                ui.label(egui::RichText::new(format!("{} \u{b7} {}", b.medal.name(), b.text)).size(12.5));
            });
        }
    }
    if g.teacher.timed_modes && !n.spec.time_trial.is_empty() {
        ui.label(theme::overline(copy::TIME_TRIAL, &t));
        for (line, best) in time_trial_lines(app, n) {
            ui.label(egui::RichText::new(line).size(12.5));
            if let Some(b) = best {
                ui.label(theme::muted(b, &t));
            }
        }
        ui.label(theme::muted(copy::TIME_TRIAL_NOTE, &t));
    }
    match rec.filter(|r| r.done()) {
        Some(r) => {
            ui.label(theme::muted(best_line(r.best_stars, r.attempts, r.seconds_total), &t));
        }
        None => {
            ui.label(theme::muted(copy::NOT_PLAYED, &t));
        }
    }
    ui.add_space(theme::SP_S);
    if state == NodeState::Later {
        if let Some(m) = g.campaign.missing_prereq(n, &g.profile) {
            ui.label(copy::fill(copy::SUGGEST_FIRST, &[("x", &m.title)]));
            ui.horizontal(|ui| {
                if widgets::button(ui, Kind::Primary, None, &copy::fill(copy::GO_TO, &[("x", &truncate(&m.title, 22))]), true).clicked() {
                    acts.push(Action::SelectNode(Some(m.id.clone())));
                }
            });
        }
    }
    // mini-games attached to this level (slips appear after the level is done)
    let done = rec.is_some_and(|r| r.done());
    let attached: Vec<&CNode> = w.nodes.iter().filter(|m| m.kind == NodeKind::Minigame && m.attach_to.as_deref() == Some(n.id.as_str())).collect();
    if !attached.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for m in attached {
                let slip = matches!(g.data.minigames.get(&m.id), Some(crate::game::data::MiniGameFile::SpotTheSlip(_)));
                if slip && !done {
                    continue;
                }
                let label = copy::fill(copy::MG_PREFIX, &[("t", &(if slip { copy::SPOT_THE_SLIP.to_string() } else { truncate(&m.title, 24) }))]);
                if widgets::button_small(ui, Kind::Secondary, None, &label, true).clicked() {
                    acts.push(Action::MiniGame(m.id.clone()));
                }
            }
        });
    }
}

/// One line per Time Trial of the level ("Press Run: gold 40 s, silver 80 s, bronze 160 s.") and the best time with
/// its medal when there is one. Steps are named by their title.
pub fn time_trial_lines(app: &BioNetApp, n: &CNode) -> Vec<(String, Option<String>)> {
    let rec = app.game.core.profile.levels.get(&n.id);
    n.spec
        .time_trial
        .iter()
        .map(|tt| {
            let step = app.game_step_title(&n.id, &tt.step);
            let line = copy::fill(copy::TIME_TRIAL_TARGETS, &[("step", &step), ("g", &secs(tt.gold_s)), ("s", &secs(tt.silver_s)), ("b", &secs(tt.bronze_s))]);
            let best = rec.and_then(|r| r.trial_best_s.get(&tt.step)).map(|b| {
                let mut s = copy::fill(copy::TIME_TRIAL_BEST, &[("t", &secs(*b))]);
                if let Some(m) = rec.and_then(|r| r.trial_medals.get(&tt.step)) {
                    s.push_str(&format!(" \u{b7} {}", m.name()));
                }
                s
            });
            (line, best)
        })
        .collect()
}

fn secs(x: f64) -> String {
    format!("{}", x.round() as i64)
}

pub fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        format!("{}\u{2026}", s.chars().take(n.saturating_sub(1)).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn best_line_plurals() {
        assert_eq!(super::best_line(3, 1, 10.0), "Best: 3 of 3 stars \u{b7} 1 try \u{b7} under a minute");
        assert_eq!(super::best_line(2, 4, 600.0), "Best: 2 of 3 stars \u{b7} 4 tries \u{b7} 10 min");
        assert!(!super::best_line(1, 0, 0.0).contains("(s)"));
    }

    #[test]
    fn truncation() {
        assert_eq!(super::truncate("short", 17), "short");
        assert_eq!(super::truncate("The integrate-and-fire neuron", 17).chars().count(), 17);
    }
}
