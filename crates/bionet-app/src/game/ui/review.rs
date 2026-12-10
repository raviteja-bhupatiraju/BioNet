//! Daily practice (plan section 10.3): up to 5 due items, one at a time; the first answer decides the
//! box; then the end card and the optional daily experiment.
use super::Action;
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::{GameEvent, GameScreen};
use crate::theme;
use crate::widgets::{self, Kind, Status};

#[derive(Clone, Debug, PartialEq)]
pub struct ReviewSession {
    pub day: i64,
    pub items: Vec<String>,
    pub index: usize,
    /// First answer of the current question (right?), and the option clicked last.
    pub first: Option<bool>,
    pub last_click: Option<(usize, bool)>,
    pub right_first: u32,
    pub answered: u32,
    pub xp_before: u32,
    pub ended: bool,
    /// Wrong tries on the current question (C19: the idea is shown after two).
    pub wrong: u32,
}

impl ReviewSession {
    pub fn start(app: &BioNetApp, day: i64) -> ReviewSession {
        ReviewSession {
            day,
            items: app.game.core.due_review(day),
            index: 0,
            first: None,
            last_click: None,
            right_first: 0,
            answered: 0,
            xp_before: app.game.core.xp(),
            ended: false,
            wrong: 0,
        }
    }
}

pub fn review_modal(ctx: &egui::Context, app: &BioNetApp, s: &mut ReviewSession, acts: &mut Vec<Action>) {
    super::modal(ctx, "review", 440.0, |ui| {
        let t = theme::tokens(ui.ctx());
        let g = &app.game.core;
        let n = s.items.len();
        if s.index >= n || s.ended {
            if !s.ended {
                s.ended = true;
                acts.push(Action::Emit(GameEvent::ReviewSessionEnded { answered: s.answered }));
            }
            ui.label(theme::b(copy::fill(copy::END_RIGHT, &[("r", &s.right_first.to_string()), ("n", &n.to_string())])).size(17.0));
            ui.label(copy::END_NOTE);
            let gained = g.xp().saturating_sub(s.xp_before);
            ui.label(egui::RichText::new(copy::fill(copy::XP_PLUS, &[("n", &gained.to_string())])).color(t.info).size(16.0));
            if !g.daily_done(s.day) {
                if let Some((lesson, step)) = g.daily_experiment(s.day) {
                    let goal = g.lessons.get(&lesson).and_then(|l| l.step(&step)).map(|st| match &st.body {
                        bionet_lesson::StepBody::Challenge { goal, .. } => goal.clone(),
                        _ => st.title.clone(),
                    });
                    if let Some(goal) = goal {
                        ui.separator();
                        ui.label(copy::fill(copy::DAILY_EXPERIMENT, &[("goal", &goal)]));
                        if widgets::button(ui, Kind::Secondary, None, copy::TRY_IT, true).clicked() {
                            let idx = g.lessons.get(&lesson).and_then(|l| l.steps.iter().position(|x| x.id == step));
                            acts.push(Action::Open(GameScreen::Closed));
                            acts.push(Action::DailyExperiment { id: lesson.clone(), step: step.clone(), index: idx });
                        }
                    }
                }
            }
            if widgets::button(ui, Kind::Primary, None, copy::DONE, true).clicked() {
                acts.push(Action::Open(GameScreen::Map));
            }
            return;
        }
        let item = s.items[s.index].clone();
        let Some(q) = g.review_question(&item, s.day) else {
            s.index += 1;
            return;
        };
        let from = q.lesson.as_ref().map(|l| g.campaign.node(l).map(|(_, n)| n.title.clone()).or_else(|| g.lessons.get(l).map(|x| x.title.clone())).unwrap_or_else(|| l.clone())).unwrap_or_default();
        ui.label(theme::overline(&copy::fill(copy::QUESTION_I_OF_N, &[("i", &(s.index + 1).to_string()), ("n", &n.to_string()), ("t", &from)]), &t));
        ui.label(theme::b(&q.prompt).size(15.0));
        let solved = s.last_click.is_some_and(|(_, ok)| ok);
        for (k, o) in q.options.iter().enumerate() {
            if widgets::button_wide_enabled(ui, Kind::Secondary, o, !solved).clicked() {
                let ok = k == q.correct;
                if s.first.is_none() {
                    s.first = Some(ok);
                    s.answered += 1;
                    if ok {
                        s.right_first += 1;
                    }
                    acts.push(Action::Emit(GameEvent::ReviewAnswered { item: item.clone(), correct: ok }));
                }
                s.last_click = Some((k, ok));
                if !ok {
                    s.wrong += 1;
                }
            }
        }
        match s.last_click {
            Some((_, true)) => widgets::callout(ui, Status::Pass, &copy::fill(copy::RIGHT_YES, &[("why", &q.why)])),
            Some((k, false)) => widgets::callout(ui, Status::Info, &wrong_text(&q, k, s.wrong)),
            None => {}
        }
        if let (Some(p), Some(l)) = (q.page, q.lesson.as_ref()) {
            if s.last_click.is_some() && ui.link(copy::fill(copy::REFERENCE_P, &[("a", &p.to_string())])).clicked() {
                acts.push(Action::Reference { lesson: l.clone(), page: Some(p) });
            }
        }
        if (solved || s.wrong >= 2) && widgets::button_trailing(ui, Kind::Primary, copy::NEXT_QUESTION, crate::icons::Icon::ArrowRight, true).clicked() {
            s.index += 1;
            s.first = None;
            s.last_click = None;
            s.wrong = 0;
        }
        if widgets::button_small(ui, Kind::Ghost, None, copy::CLOSE, true).clicked() {
            s.ended = true;
            acts.push(Action::Emit(GameEvent::ReviewSessionEnded { answered: s.answered }));
            acts.push(Action::Open(GameScreen::Map));
        }
    });
}

/// Feedback after a wrong pick: the misconception behind the picked option when the lesson has one (backlog 3), and
/// from the second wrong try the idea of the right answer (C19). Scoring is unchanged (first answer).
pub fn wrong_text(q: &crate::game::review::ReviewQuestion, k: usize, wrong: u32) -> String {
    let why = q.option_why.get(k).map(|w| w.trim()).filter(|w| !w.is_empty());
    match (why, wrong >= 2) {
        (Some(w), true) => format!("{} {}", copy::fill(copy::NOT_QUITE_WHY, &[("why", w)]), copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)])),
        (Some(w), false) => format!("{} {}", copy::fill(copy::NOT_QUITE_WHY, &[("why", w)]), copy::TRY_ANOTHER),
        (None, true) => copy::fill(copy::HERE_IS_WHY, &[("why", &q.why)]),
        (None, false) => copy::NOT_QUITE.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrong_text_names_the_misconception() {
        let q = crate::game::review::ReviewQuestion {
            item: "quiz:x:0".into(),
            prompt: "p".into(),
            options: vec!["a".into(), "b".into(), "c".into()],
            correct: 1,
            why: "the idea".into(),
            option_why: vec!["why a".into(), String::new(), String::new()],
            lesson: None,
            page: None,
        };
        assert_eq!(wrong_text(&q, 0, 1), "Not quite. why a Try another answer.");
        assert_eq!(wrong_text(&q, 0, 2), "Not quite. why a Here is the idea: the idea");
        assert_eq!(wrong_text(&q, 2, 1), copy::NOT_QUITE);
        assert_eq!(wrong_text(&q, 2, 2), "Here is the idea: the idea");
    }
}
