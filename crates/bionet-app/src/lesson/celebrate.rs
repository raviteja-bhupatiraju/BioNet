//! The end card of a lesson, in the guide column (D3, D9): "Lesson done", what you learned, Next lesson ▶ (the one
//! accent), Remix this ✎, the quick check. No modal, no stars, no confetti.
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, Kind, Status};
use bionet_lesson::Lesson;

pub struct Celebration {
    pub start_s: f64,
    pub quiz_index: usize,
    pub quiz_feedback: Option<(bool, String)>,
    pub quiz_correct: Vec<bool>,
    /// Wrong tries on the current quick-check question (C19: the idea is shown after two).
    pub quiz_wrong: u32,
}

impl Celebration {
    pub fn new(start_s: f64, n_quiz: usize) -> Self {
        Celebration { start_s, quiz_index: 0, quiz_feedback: None, quiz_correct: vec![false; n_quiz], quiz_wrong: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CelebrateEvent {
    NextLesson,
    Replay,
    BackToLessons,
    /// Copy the lesson's network to a free bench (or My networks).
    Remix,
    /// "Hand in my work" (challenges and the open project): a file for the teacher.
    HandIn,
    /// "Keep your progress? Add a name": the name card on Home.
    AskName,
}

/// The end card of a challenge or project the app completed (owner request: honest, and an invitation).
pub const BY_APP: &str = "The app completed this circuit for you, and your work says so. Now build it yourself: start again with an empty bench.";
pub const TRY_IT: &str = "Now try it yourself";

/// Recap bullets shown before "Read more".
pub const RECAP_SHOWN: usize = 3;

/// ((first `RECAP_SHOWN` bullets, first sentence of `remember`), (other bullets, rest of `remember`)).
pub fn recap_parts(recap: &[String], remember: &str) -> ((Vec<String>, String), (Vec<String>, String)) {
    let n = recap.len().min(RECAP_SHOWN);
    let cut = remember.find(". ").map_or(remember.len(), |i| i + 1);
    ((recap[..n].to_vec(), remember[..cut].trim().to_string()), (recap[n..].to_vec(), remember[cut..].trim().to_string()))
}

/// The end card's recap split as `recap_parts` does, with the lesson's own `remember` line kept whole (R6) and the
/// first sentence of the teacher's `correct_view` as the fallback.
pub fn end_card_parts(lesson: &Lesson) -> ((Vec<String>, String), (Vec<String>, String)) {
    let recap = if lesson.recap.is_empty() { &lesson.learning_goals } else { &lesson.recap };
    match &lesson.remember {
        Some(r) => {
            let ((head, _), (more, _)) = recap_parts(recap, "");
            ((head, r.clone()), (more, String::new()))
        }
        None => recap_parts(recap, &lesson.misconception.correct_view),
    }
}

/// Feedback after a wrong quick-check pick: the misconception behind option `k` when the lesson has one (backlog 3),
/// and from the second wrong try the idea of the right answer (C19).
pub fn quiz_wrong_text(q: &bionet_lesson::QuizQuestion, k: usize, wrong: u32) -> String {
    match (bionet_lesson::option_why::why_for(&q.option_why, k), wrong >= 2) {
        (Some(w), true) => format!("Not quite. {w} Here is the idea: {}", q.why),
        (Some(w), false) => format!("Not quite. {w} Try another answer."),
        (None, true) => format!("Here is the idea: {}", q.why),
        (None, false) => "Not quite. Try another answer.".to_string(),
    }
}

/// Card title of an extra lab (learn and game use the same words; backlog 3).
pub const EXTRA_LAB_DONE: &str = "EXTRA LAB COMPLETE!";

/// Card title without the game layer: "EXTRA LAB COMPLETE!" for an extra lab, "LESSON COMPLETE!" otherwise.
pub fn card_title(lesson_id: &str) -> &'static str {
    if super::text::is_extra_lab(lesson_id) {
        EXTRA_LAB_DONE
    } else {
        "LESSON COMPLETE!"
    }
}

/// The line under the title: "Textbook 1.3: title", "Extra lab: title", or the title (bosses).
pub fn place_line(lesson: &Lesson) -> String {
    match super::text::course_number(&lesson.id) {
        Some(n) => format!("Textbook {n}: {}", lesson.title),
        None if super::text::is_extra_lab(&lesson.id) => format!("Extra lab: {}", lesson.title),
        None => lesson.title.clone(),
    }
}

/// For an extra lab: which course lesson it goes with, and that the course map counts it apart (backlog 3).
pub fn lab_link_line(lesson_id: &str) -> Option<String> {
    let link = super::text::extra_lab_link(lesson_id)?;
    Some(format!("{link}. The course map counts it under Extra labs, apart from the course lessons."))
}

/// A quiet text link: muted, underlined while hovered (the accent stays on the one next action).
fn quiet_link(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let tk = theme::tokens(ui.ctx());
    let id = ui.next_auto_id();
    let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let mut rt = egui::RichText::new(text).color(tk.text_muted);
    if hovered {
        rt = rt.underline();
    }
    let r = ui.add(egui::Label::new(rt).sense(egui::Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.ctx().data_mut(|d| d.insert_temp(id, r.hovered()));
    r
}

/// The end card's overline: "Lab done", "Project done", "Challenge done" or "Lesson done".
fn done_eyebrow(lesson_id: &str) -> &'static str {
    if super::text::is_extra_lab(lesson_id) {
        "Lab done"
    } else if lesson_id == "bionet.path.project_open" {
        "Project done"
    } else if crate::handin::hands_in(lesson_id) {
        "Challenge done"
    } else {
        "Lesson done"
    }
}

/// The end card in the guide column. `has_next` offers Next lesson (the accent); `ask_name` adds "Keep your
/// progress? Add a name" when the student has no name yet. `by_app`: the app completed the circuit, so the card says
/// so and "Now try it yourself" (Do it again) takes the accent.
pub fn end_card_ui(ui: &mut egui::Ui, lesson: &Lesson, has_next: bool, ask_name: bool, by_app: bool, c: &mut Celebration) -> Option<CelebrateEvent> {
    let tk = theme::tokens(ui.ctx());
    let mut ev = None;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
        widgets::paint_status(ui.painter(), r.center(), 18.0, Status::Pass, &tk, 0.0, true);
        ui.label(theme::eyebrow(done_eyebrow(&lesson.id), &tk).color(tk.success));
    });
    ui.label(theme::title(&lesson.title));
    ui.add_space(theme::SP_S);
    egui::ScrollArea::vertical().id_salt(("end_card", &lesson.id)).max_height((ui.available_height() - 8.0).max(120.0)).auto_shrink([false, true]).show(ui, |ui| {
        if by_app {
            widgets::callout(ui, Status::Info, BY_APP);
            if widgets::button(ui, Kind::Primary, Some(Icon::Pencil), TRY_IT, true).on_hover_text("Start again with an empty bench and build it on your own").clicked() {
                ev = Some(CelebrateEvent::Replay);
            }
            ui.add_space(theme::SP_M);
        }
        let (head, more) = end_card_parts(lesson);
        if !head.0.is_empty() {
            ui.label(theme::b("You learned:"));
            for r in &head.0 {
                ui.label(format!("\u{2022} {r}"));
            }
        }
        if !head.1.is_empty() {
            ui.add_space(theme::SP_S);
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::b("Remember:"));
                ui.label(&head.1);
            });
        }
        if !more.0.is_empty() || !more.1.is_empty() {
            egui::CollapsingHeader::new("Read more").id_salt(("end_more", &lesson.id)).default_open(false).show(ui, |ui| {
                for r in &more.0 {
                    ui.label(format!("\u{2022} {r}"));
                }
                if !more.1.is_empty() {
                    ui.label(&more.1);
                }
            });
        }
        ui.add_space(theme::SP_L);
        ui.horizontal_wrapped(|ui| {
            let next_kind = if by_app { Kind::Secondary } else { Kind::Primary };
            if has_next && widgets::button_trailing(ui, next_kind, "Next lesson", Icon::ArrowRight, true).clicked() {
                ev = Some(CelebrateEvent::NextLesson);
            }
            if widgets::button(ui, if has_next || by_app { Kind::Secondary } else { Kind::Primary }, Some(Icon::Pencil), "Remix this", true)
                .on_hover_text("Keep this network and change it any way you like")
                .clicked()
            {
                ev = Some(CelebrateEvent::Remix);
            }
        });
        // on a line of its own: beside the other two it ran past the card's edge (R8)
        if crate::handin::hands_in(&lesson.id) {
            ui.add_space(theme::SP_S);
            if widgets::button(ui, Kind::Secondary, Some(Icon::ArrowRight), "Hand in my work", true).on_hover_text("Write a file with your circuit and your answers for your teacher").clicked() {
                ev = Some(CelebrateEvent::HandIn);
            }
        }
        if ask_name {
            ui.add_space(theme::SP_M);
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::muted("Keep your progress?", &tk));
                if quiet_link(ui, "Add a name \u{2192}").clicked() {
                    ev = Some(CelebrateEvent::AskName);
                }
            });
        }
        quick_check(ui, lesson, c);
        ui.add_space(theme::SP_L);
        ui.horizontal(|ui| {
            if quiet_link(ui, "Do it again").clicked() {
                ev = Some(CelebrateEvent::Replay);
            }
            ui.label(theme::muted("\u{b7}", &tk));
            if quiet_link(ui, "Home").clicked() {
                ev = Some(CelebrateEvent::BackToLessons);
            }
        });
    });
    ev
}

/// The lesson's quick check, one question at a time; never scored.
fn quick_check(ui: &mut egui::Ui, lesson: &Lesson, c: &mut Celebration) {
    let n = lesson.quiz.len();
    if n == 0 {
        return;
    }
    ui.add_space(theme::SP_L);
    ui.label(theme::eyebrow("Quick check", &theme::tokens(ui.ctx())));
    let q = &lesson.quiz[c.quiz_index.min(n - 1)];
    ui.label(format!("{}/{}: {}", c.quiz_index + 1, n, q.question));
    let solved = matches!(c.quiz_feedback, Some((true, _)));
    for (k, o) in q.options.iter().enumerate() {
        if widgets::button_wide_enabled(ui, Kind::Secondary, o, !solved).clicked() {
            if k == q.correct {
                c.quiz_feedback = Some((true, format!("Yes! {}", q.why)));
                c.quiz_correct[c.quiz_index.min(n - 1)] = true;
            } else {
                c.quiz_wrong += 1;
                c.quiz_feedback = Some((false, quiz_wrong_text(q, k, c.quiz_wrong)));
            }
        }
    }
    let next_allowed = match &c.quiz_feedback {
        Some((true, msg)) => {
            widgets::callout(ui, Status::Pass, msg);
            true
        }
        Some((false, msg)) => {
            widgets::callout(ui, Status::Warning, msg);
            c.quiz_wrong >= 2
        }
        None => false,
    };
    if next_allowed && c.quiz_index + 1 < n && widgets::button_trailing(ui, Kind::Secondary, "Next question", Icon::ArrowRight, true).clicked() {
        c.quiz_index += 1;
        c.quiz_feedback = None;
        c.quiz_wrong = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recap_is_three_bullets_and_one_sentence() {
        let recap: Vec<String> = (1..=5).map(|i| format!("point {i}")).collect();
        let ((head, first), (rest, tail)) = recap_parts(&recap, "Big from small. More detail here. And more.");
        assert_eq!(head.len(), 3);
        assert_eq!(rest, vec!["point 4".to_string(), "point 5".to_string()]);
        assert_eq!(first, "Big from small.");
        assert_eq!(tail, "More detail here. And more.");
        let ((h, f), (r, t)) = recap_parts(&recap[..2], "One sentence only.");
        assert_eq!((h.len(), f.as_str(), r.len(), t.as_str()), (2, "One sentence only.", 0, ""));
    }

    /// Backlog 3: the card names what was completed in the course's words, and the quick check names the
    /// misconception of a wrong pick.
    #[test]
    fn extra_lab_card_names_what_was_completed() {
        assert_eq!(card_title("bionet.lesson.00_basics"), "EXTRA LAB COMPLETE!");
        assert_eq!(card_title("bionet.tutorial.t01_03_speed_limits"), "LESSON COMPLETE!");
        assert_eq!(EXTRA_LAB_DONE, crate::game::copy::CELEBRATE_LAB);
        let lab = bionet_lesson::Lesson::from_json(include_str!("../../../../lessons/00_basics/lesson.json")).unwrap();
        assert_eq!(place_line(&lab), format!("Extra lab: {}", lab.title));
        assert_eq!(lab_link_line("bionet.lesson.01_lif").as_deref(), Some("Goes with Textbook lesson 2.5 (Unit 2). The course map counts it under Extra labs, apart from the course lessons."));
        assert_eq!(lab_link_line("bionet.tutorial.t02_05_if_neuron"), None);
        let q = bionet_lesson::QuizQuestion { question: "q".into(), options: vec!["a".into(), "b".into(), "c".into()], correct: 1, why: "the idea".into(), option_why: vec!["why a".into(), String::new(), String::new()] };
        assert_eq!(quiz_wrong_text(&q, 0, 1), "Not quite. why a Try another answer.");
        assert_eq!(quiz_wrong_text(&q, 0, 2), "Not quite. why a Here is the idea: the idea");
        assert_eq!(quiz_wrong_text(&q, 2, 1), "Not quite. Try another answer.");
        assert_eq!(quiz_wrong_text(&q, 2, 2), "Here is the idea: the idea");
    }
}
