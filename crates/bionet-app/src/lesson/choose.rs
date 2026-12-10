//! A pick from a short list on a step (`Step.choose`, the Open project's behaviour menu): the picked option's checks
//! join the graded goals of a later step, so the capstone checks the behaviour the student designed.
use super::panel::LessonEvent;
use super::run::StepState;
use crate::app::BioNetApp;
use bionet_lesson::Step;
use egui::Ui;

/// Done (and the toast) on a choose step before a pick.
pub const PICK_FIRST: &str = "Pick what your circuit will do first.";

/// The prompt and one radio button per option, above the step's own question.
pub fn choose_ui(ui: &mut Ui, step: &Step, st: &StepState, ev: &mut Vec<LessonEvent>) {
    let Some(c) = &step.choose else { return };
    ui.label(crate::theme::b(&c.prompt));
    for (k, o) in c.options.iter().enumerate() {
        if ui.radio(st.pick == Some(k), &o.label).clicked() && st.pick != Some(k) {
            ev.push(LessonEvent::Pick(k));
        }
    }
    ui.add_space(6.0);
}

impl BioNetApp {
    /// Pick option `k` of the current step's list: the target step now checks that option. A new pick after the
    /// target step was passed makes it to be tested again.
    pub fn pick_option(&mut self, k: usize) {
        if let Some(i) = self.lesson.as_ref().map(|r| r.current) {
            self.pick_option_at(i, k);
        }
    }

    /// `pick_option` for step `i` (also used when saved work is put back).
    pub(crate) fn pick_option_at(&mut self, i: usize, k: usize) {
        let Some(run) = self.lesson.as_mut() else { return };
        let Some(c) = run.lesson.steps.get(i).and_then(|s| s.choose.as_ref()) else { return };
        if k >= c.options.len() || run.steps[i].pick == Some(k) {
            return;
        }
        let target = run.lesson.steps.iter().position(|s| s.id == c.for_step);
        let changed = run.steps[i].pick.is_some();
        run.steps[i].pick = Some(k);
        run.lesson = run.lesson.with_choice(i, Some(k));
        if let Some(t) = target.filter(|_| changed) {
            let id = run.lesson.steps[t].id.clone();
            let st = &mut run.steps[t];
            st.done = false;
            st.report = None;
            run.results.runs.remove(&id);
            run.completed = false;
        }
    }
}
