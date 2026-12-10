//! The one canvas callout of a lesson step (D9): a short line pointing at the object the step's next task is
//! about. Instructions themselves live in the guide only.
use super::run::LessonRun;
use crate::geom::ViewTransform;
use crate::model::NetworkModel;
use crate::theme;
use bionet_lesson::UiTask;
use egui::Rect;

/// The first unfinished task of the step that names a group: (group, callout text).
pub fn callout_target(run: &LessonRun) -> Option<(crate::ids::PopId, &'static str)> {
    let step = &run.lesson.steps[run.current];
    let st = &run.steps[run.current];
    step.tasks.iter().zip(&st.tasks_done).filter(|(_, done)| !**done).find_map(|(t, _)| {
        let (pop, text) = match t {
            UiTask::SelectPop { pop } => (pop, "Click this group"),
            UiTask::Probe { pop } | UiTask::SeeTrace { pop, .. } => (pop, "Click a neuron here"),
            _ => return None,
        };
        run.pop_map.get(pop).map(|id| (*id, text))
    })
}

/// Draw the callout above its group, clipped to the canvas.
pub fn callout(ctx: &egui::Context, canvas: Rect, run: &LessonRun, model: &NetworkModel, view: &ViewTransform) {
    let Some((pop, text)) = callout_target(run) else { return };
    let Some(body) = model.body(pop) else { return };
    let r = view.w2s_rect(canvas.min, body);
    if !canvas.intersects(r) {
        return;
    }
    let t = theme::tokens(ctx);
    let anchor = egui::pos2(r.center().x.clamp(canvas.left() + 60.0, canvas.right() - 60.0), (r.top() - 10.0).max(canvas.top() + 30.0));
    egui::Area::new(egui::Id::unique("lesson_callout"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(anchor)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new().fill(t.accent).corner_radius(theme::R_MD).inner_margin(egui::Margin::symmetric(10, 5)).show(ui, |ui| {
                ui.label(egui::RichText::new(text).size(theme::TYPE_SMALL).color(t.on_accent));
            });
            let tip = ui.min_rect().center_bottom();
            ui.painter().add(egui::Shape::convex_polygon(vec![tip + egui::vec2(-6.0, 0.0), tip + egui::vec2(6.0, 0.0), tip + egui::vec2(0.0, 7.0)], t.accent, egui::Stroke::NONE));
        });
}
