//! Widget kind `stepper`: a scripted algorithm on small data with "Next step" and graded predictions.
use super::plot::{MiniPlot, Series, Style};
use super::spec::{QAnswer, Stepper};
use super::stepper_algos::{self as algos, Frame, SeriesStyle};
use super::{QuestionState, WidgetCtx, WidgetOut};
use crate::theme;
use crate::widgets::{self, Kind, Status};
use egui::Ui;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct State {
    pub frame: usize,
    pub frames: Option<Result<Vec<Frame>, String>>,
    /// at_step -> answer state.
    pub predictions: BTreeMap<u32, QuestionState>,
}

impl State {
    pub fn frames(&mut self, w: &Stepper) -> &Result<Vec<Frame>, String> {
        self.frames.get_or_insert_with(|| algos::frames(&w.algorithm, &w.data, w.max_steps))
    }
}

fn plot_of(fp: &algos::FramePlot) -> MiniPlot {
    MiniPlot {
        series: fp
            .series
            .iter()
            .map(|s| Series {
                label: s.label.clone(),
                points: s.points.clone(),
                style: match s.style {
                    SeriesStyle::Line => Style::Line,
                    SeriesStyle::Dashed => Style::Dashed,
                    SeriesStyle::Points => Style::Points,
                    SeriesStyle::Bars => Style::Bars,
                },
                color: None,
            })
            .collect(),
        x_label: fp.x_label.clone(),
        y_label: fp.y_label.clone(),
        y_range: fp.y_range,
        x_range: None,
        marker_x: None,
    }
}

fn num(v: f64) -> String {
    super::explorer::fmt_num(v, None)
}

pub fn frame_ui(ui: &mut Ui, f: &Frame) {
    let t = theme::tokens(ui.ctx());
    ui.add(egui::Label::new(&f.caption).wrap());
    for m in &f.matrices {
        if !m.label.is_empty() {
            ui.label(theme::muted(&m.label, &t));
        }
        egui::Grid::new(("stepper_m", m.label.as_str(), m.cells.len())).spacing([10.0, 2.0]).show(ui, |ui| {
            for (i, row) in m.cells.iter().enumerate() {
                if let Some(l) = m.row_labels.get(i) {
                    ui.label(theme::muted(l, &t));
                }
                for (j, v) in row.iter().enumerate() {
                    let txt = egui::RichText::new(num(*v)).monospace();
                    if m.highlight.contains(&(i, j)) {
                        ui.label(txt.color(t.accent).strong());
                    } else {
                        ui.label(txt);
                    }
                }
                if let Some(r) = &m.rhs {
                    ui.label(theme::muted("|", &t));
                    ui.label(egui::RichText::new(r.get(i).map(|v| num(*v)).unwrap_or_default()).monospace());
                }
                ui.end_row();
            }
        });
    }
    if let Some(tb) = &f.table {
        egui::Grid::new(("stepper_t", tb.header.join(","))).striped(true).spacing([12.0, 2.0]).show(ui, |ui| {
            for h in &tb.header {
                ui.label(theme::b(h));
            }
            ui.end_row();
            for (k, row) in tb.rows.iter().enumerate() {
                for c in row {
                    let txt = egui::RichText::new(c).monospace();
                    ui.label(if tb.highlight_row == Some(k) { txt.color(t.accent) } else { txt });
                }
                ui.end_row();
            }
        });
    }
    if let Some(p) = &f.plot {
        plot_of(p).ui(ui, 170.0);
    }
}

pub fn ui(ui: &mut Ui, st: &mut State, w: &Stepper, _cx: &WidgetCtx) -> Vec<WidgetOut> {
    let mut out = Vec::new();
    let frames = match st.frames(w) {
        Ok(f) => f.clone(),
        Err(e) => {
            if !algos::ALGORITHMS.contains(&w.algorithm.as_str()) {
                widgets::callout(ui, Status::Info, "This widget arrives in a later update.");
            } else {
                widgets::callout(ui, Status::Warning, &format!("This interactive figure could not start: {e}."));
            }
            return out;
        }
    };
    if frames.is_empty() {
        return out;
    }
    let n = frames.len();
    st.frame = st.frame.min(n - 1);
    let k = st.frame;
    let shown = w.predictions.iter().find(|p| p.at_step as usize == k + 1);
    let pending = shown.filter(|p| st.predictions.get(&p.at_step).is_none_or(|q| q.verdict.is_none()));
    ui.horizontal(|ui| {
        ui.label(theme::b(format!("Step {k} of {}", n - 1)));
        if widgets::button_small(ui, Kind::Ghost, None, "Previous", k > 0).clicked() {
            st.frame -= 1;
        }
        if widgets::button_small(ui, Kind::Primary, Some(crate::icons::Icon::Step), "Next step", k + 1 < n && pending.is_none()).clicked() {
            st.frame += 1;
        }
        if widgets::button_small(ui, Kind::Ghost, None, "Reset", k > 0).clicked() {
            st.frame = 0;
        }
    });
    frame_ui(ui, &frames[st.frame.min(n - 1)]);
    if let Some(p) = shown {
        ui.add_space(theme::SP_S);
        widgets::card_accent(ui, theme::tokens(ui.ctx()).accent, |ui| {
            ui.label(theme::overline("PREDICT", &theme::tokens(ui.ctx())));
            let q = super::spec::Question { id: format!("at_{}", p.at_step), prompt: p.prompt.clone(), answer: p.answer.clone(), explanation: p.explanation.clone() };
            // expression answers may use the next frame's key value as `value`
            let mut sc = BTreeMap::new();
            if let Some(v) = frames.get(p.at_step as usize).and_then(|f| f.value) {
                sc.insert("value".to_string(), v);
            }
            let qs = st.predictions.entry(p.at_step).or_default();
            if let Some(ok) = super::explorer::question_ui(ui, &q, qs, &sc) {
                out.push(WidgetOut::Answered { widget: w.id.clone(), correct: ok });
            }
            let _ = matches!(p.answer, QAnswer::Choice(_));
        });
    }
    out
}
