//! Notes view of the course map (tutorial §10.7): every lesson note and "I found this hard" flag; export per unit.
use super::{TutAction, TutorialState};
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{RichText, Ui};

/// Titles of the lesson's steps `ids` ("Press Run", not the internal id "first_run"); an unknown id is shown with
/// spaces instead of underscores.
pub fn step_titles(data: &super::data::TutorialData, lesson_id: &str, ids: &[String]) -> Vec<String> {
    let lesson = data.lessons.get(super::data::short_id(lesson_id)).and_then(|f| f.lesson_json.as_deref()).and_then(|s| bionet_lesson::Lesson::from_json(s).ok());
    ids.iter().map(|id| lesson.as_ref().and_then(|l| l.step(id)).map_or_else(|| id.replace('_', " "), |s| s.title.clone())).collect()
}

/// "Steps you found hard: Press Run, Your goal".
pub fn hard_line(data: &super::data::TutorialData, lesson_id: &str, ids: &[String], prefix: &str) -> String {
    format!("{prefix}: {}", step_titles(data, lesson_id, ids).join(", "))
}

pub fn notes_view(ui: &mut Ui, st: &mut TutorialState, now_s: f64) -> Vec<TutAction> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    if widgets::button_small(ui, Kind::Secondary, None, "Export my notes", true).on_hover_text("One Markdown file per unit in your BioNet documents folder").clicked() {
        out.push(TutAction::ExportNotes);
    }
    ui.add_space(theme::SP_S);
    let mut any = false;
    for u in st.data.manifest.units.clone() {
        let lessons: Vec<_> = u
            .lessons
            .iter()
            .filter(|l| st.store.notes.get(&l.id).is_some_and(|n| !n.trim().is_empty()) || st.store.lesson(&l.id).is_some_and(|r| !r.hard_steps.is_empty()))
            .cloned()
            .collect();
        if lessons.is_empty() {
            continue;
        }
        any = true;
        widgets::section(ui, &format!("UNIT {} \u{00B7} {}", u.unit, u.title.to_uppercase()));
        for l in lessons {
            widgets::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(theme::b(&l.title));
                    ui.label(theme::muted(l.pages_text(), &t));
                });
                let note = st.store.notes.entry(l.id.clone()).or_default();
                if ui.add(egui::TextEdit::multiline(note).desired_rows(2).desired_width(f32::INFINITY)).changed() {
                    st.debounce.touch(now_s);
                }
                if let Some(r) = st.store.lesson(&l.id).filter(|r| !r.hard_steps.is_empty()) {
                    ui.label(RichText::new(hard_line(&st.data, &l.id, &r.hard_steps, "Steps you found hard")).size(12.0).color(t.warning));
                }
                if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::ArrowRight), "Open the lesson", true).clicked() {
                    out.push(TutAction::OpenLesson { id: l.id.clone(), step: None, from_map: true });
                }
            });
            ui.add_space(theme::SP_S);
        }
    }
    if !any {
        ui.label(theme::muted("No notes yet. Write them at the bottom of each lesson's Reference page, or mark a step as hard.", &t));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Polish item 7: the Notes tab names steps by their title.
    #[test]
    fn hard_steps_show_titles() {
        let data = crate::tutorial::data::TutorialData::load();
        let line = hard_line(&data, "t00_01_welcome", &["first_run".to_string(), "no_such_step".to_string()], "Steps you found hard");
        assert_eq!(line, "Steps you found hard: Press Run, no such step");
    }
}
