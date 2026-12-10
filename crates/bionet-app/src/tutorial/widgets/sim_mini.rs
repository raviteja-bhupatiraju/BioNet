//! Widget kind `sim_mini`: a "Try this" card for an `examples/*` network (deviation D4: the example opens in the
//! lab instead of a second embedded engine; ungraded side experiment).
use super::spec::{MiniKind, SimMini};
use super::{WidgetCtx, WidgetOut};
use crate::theme;
use crate::widgets::{self, Kind};
use egui::Ui;

pub fn ui(ui: &mut Ui, w: &SimMini, cx: &WidgetCtx) -> Vec<WidgetOut> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    let title = cx.example_titles.get(&w.example).cloned().unwrap_or_else(|| w.example.replace('_', " "));
    ui.horizontal_wrapped(|ui| {
        ui.label(theme::overline("TRY THIS", &t).color(t.tab_lesson));
        ui.label(theme::b(&title));
    });
    let what = match w.plot.kind {
        MiniKind::Trace => format!("Watch the {} of {} for {} ms.", w.plot.state.clone().unwrap_or_else(|| "v".into()), w.plot.pop, w.run_ms),
        MiniKind::Raster => format!("Watch the spikes of {} for {} ms.", w.plot.pop, w.run_ms),
    };
    ui.label(theme::muted(what, &t));
    if !w.changeable.is_empty() {
        let names: Vec<String> = w.changeable.iter().map(|c| format!("{}.{} ({} to {})", c.pop, c.name, c.min, c.max)).collect();
        ui.add(egui::Label::new(theme::muted(format!("You may change: {}", names.join(", ")), &t)).wrap());
    }
    let known = cx.example_titles.contains_key(&w.example);
    if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::ArrowRight), "Open on the canvas", known).on_disabled_hover_text("This example arrives in a later update.").clicked() {
        out.push(WidgetOut::OpenExample(w.example.clone()));
    }
    out
}
