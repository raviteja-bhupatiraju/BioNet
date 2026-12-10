//! Widget kind `explorer`: sliders, computed outputs, an optional line/bar plot, graded questions (tutorial §9.5).
use super::plot::{MiniPlot, Series, Style as PStyle};
use super::spec::{ChoiceAnswer, Explorer, NumOrExpr, PlotType, QAnswer, Question, Slider, Style};
use super::{QuestionState, WidgetCtx, WidgetOut};
use crate::theme;
use crate::tutorial::expr;
use bionet_core::ir::Expr;
use egui::Ui;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct State {
    pub values: BTreeMap<String, f64>,
    pub questions: BTreeMap<String, QuestionState>,
    parsed: BTreeMap<String, Result<Expr, String>>,
}

impl State {
    pub fn new(w: &Explorer) -> Self {
        State { values: w.vars.iter().map(|v| (v.name.clone(), v.value)).collect(), ..Default::default() }
    }
    fn expr(&mut self, s: &str) -> Result<Expr, String> {
        self.parsed.entry(s.to_string()).or_insert_with(|| expr::parse(s)).clone()
    }
}

/// Base scope: pi, consts, sliders (current values).
pub fn scope(w: &Explorer, st: &State) -> BTreeMap<String, f64> {
    let mut sc: BTreeMap<String, f64> = BTreeMap::new();
    sc.insert("pi".into(), std::f64::consts::PI);
    for c in &w.consts {
        sc.insert(c.name.clone(), c.value);
    }
    for v in &w.vars {
        sc.insert(v.name.clone(), st.values.get(&v.name).copied().unwrap_or(v.value));
    }
    sc
}

/// Scope with every output evaluated in order (undefined outputs are left out).
pub fn eval_outputs(w: &Explorer, st: &mut State) -> (BTreeMap<String, f64>, Vec<Option<f64>>) {
    let mut sc = scope(w, st);
    let mut vals = Vec::new();
    for o in &w.outputs {
        let v = st.expr(&o.expr).ok().and_then(|e| bionet_analysis::eval(&e, &sc).ok()).filter(|v| v.is_finite());
        if let Some(x) = v {
            sc.insert(o.name.clone(), x);
        }
        vals.push(v);
    }
    (sc, vals)
}

pub fn fmt_num(v: f64, digits: Option<u32>) -> String {
    match digits {
        Some(d) => format!("{v:.*}", d as usize),
        None => {
            let a = v.abs();
            if a == 0.0 {
                "0".into()
            } else if !(1e-3..1e5).contains(&a) {
                format!("{v:.3e}")
            } else if a >= 100.0 {
                format!("{v:.1}")
            } else if a >= 1.0 {
                format!("{v:.3}")
            } else {
                format!("{v:.4}")
            }
        }
    }
}

/// Slider with optional log scale and step snapping. Returns true when changed.
pub fn slider(ui: &mut Ui, s: &Slider, value: &mut f64) -> bool {
    let unit = s.unit.clone().unwrap_or_default();
    let mut v = *value;
    let changed = ui
        .horizontal(|ui| {
            ui.add_sized([130.0, 20.0], egui::Label::new(s.label.as_str()).truncate());
            let r = ui.add(egui::Slider::new(&mut v, s.min..=s.max).logarithmic(s.log).step_by(if s.log { 0.0 } else { s.step }).suffix(if unit.is_empty() { String::new() } else { format!(" {unit}") }));
            r.changed()
        })
        .inner;
    if changed {
        *value = v.clamp(s.min, s.max);
    }
    changed
}

/// Graded question UI shared by explorer and field2d. `expr_scope` evaluates expression answers.
pub fn question_ui(ui: &mut Ui, q: &Question, st: &mut QuestionState, expr_scope: &BTreeMap<String, f64>) -> Option<bool> {
    let t = theme::tokens(ui.ctx());
    let mut graded = None;
    ui.add(egui::Label::new(theme::b(&q.prompt)).wrap());
    match &q.answer {
        QAnswer::Choice(ChoiceAnswer { options, correct }) => {
            for (k, o) in options.iter().enumerate() {
                if ui.radio(st.choice == Some(k), o).clicked() {
                    st.choice = Some(k);
                }
            }
            if crate::widgets::button_small(ui, crate::widgets::Kind::Secondary, None, "Check", st.choice.is_some()).clicked() {
                let ok = st.choice == Some(*correct);
                st.verdict = Some(ok);
                graded = Some(ok);
            }
        }
        QAnswer::Value(_) | QAnswer::Expr(_) => {
            let (want, tol, unit) = match &q.answer {
                QAnswer::Value(v) => (Some(v.value), v.tol, v.unit.clone()),
                QAnswer::Expr(x) => (expr::parse(&x.expr).ok().and_then(|e| bionet_analysis::eval(&e, expr_scope).ok()), x.tol, x.unit.clone()),
                _ => unreachable!(),
            };
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut st.number).speed(0.1).suffix(unit.map(|u| format!(" {u}")).unwrap_or_default()));
                if crate::widgets::button_small(ui, crate::widgets::Kind::Secondary, None, "Check", true).clicked() {
                    let ok = want.is_some_and(|w| (st.number - w).abs() <= tol);
                    st.verdict = Some(ok);
                    graded = Some(ok);
                }
            });
        }
    }
    if let Some(ok) = st.verdict {
        if ok {
            crate::widgets::callout(ui, crate::widgets::Status::Pass, "You got it!");
        } else {
            crate::widgets::callout(ui, crate::widgets::Status::Info, "Not quite. Move the sliders and try again.");
        }
        if let Some(e) = &q.explanation {
            ui.add(egui::Label::new(theme::muted(e, &t)).wrap());
        }
    }
    graded
}

pub fn ui(ui: &mut Ui, st: &mut State, w: &Explorer, cx: &WidgetCtx) -> Vec<WidgetOut> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    for s in &w.vars {
        let mut v = st.values.get(&s.name).copied().unwrap_or(s.value);
        if slider(ui, s, &mut v) {
            st.values.insert(s.name.clone(), v);
            if let Some(b) = &s.bind {
                if cx.changeable.iter().any(|(p, n)| *p == b.pop && *n == b.name) {
                    out.push(WidgetOut::SetControl(b.pop.clone(), b.name.clone(), v));
                }
            }
        }
    }
    let (sc, vals) = eval_outputs(w, st);
    if !w.outputs.is_empty() {
        egui::Grid::new(("explorer_out", &w.id)).num_columns(2).spacing([12.0, 4.0]).show(ui, |ui| {
            for (o, v) in w.outputs.iter().zip(&vals) {
                ui.label(theme::muted(&o.label, &t));
                let text = match v {
                    Some(x) => format!("{} {}", fmt_num(*x, o.digits), o.unit.clone().unwrap_or_default()),
                    None => "\u{2014}".to_string(),
                };
                ui.label(theme::b(text.trim_end()));
                ui.end_row();
            }
        });
    }
    if let Some(p) = &w.plot {
        let bound = |b: &NumOrExpr, st: &mut State| match b {
            NumOrExpr::Num(v) => Some(*v),
            NumOrExpr::Expr(s) => st.expr(s).ok().and_then(|e| bionet_analysis::eval(&e, &sc).ok()),
        };
        if let (Some(a), Some(b)) = (bound(&p.x.from, st), bound(&p.x.to, st)) {
            let n = p.x.n.clamp(2, 2001) as usize;
            let mut series = Vec::new();
            for s in &p.series {
                let Ok(e) = st.expr(&s.expr) else { continue };
                let mut sc2 = sc.clone();
                let pts: Vec<(f64, f64)> = (0..n)
                    .map(|k| {
                        let x = if p.kind == PlotType::Bar && (b - a) >= 1.0 && (b - a).fract() == 0.0 && n as f64 > b - a { a + k as f64 } else { a + (b - a) * k as f64 / (n - 1) as f64 };
                        sc2.insert(p.x.var.clone(), x);
                        (x, bionet_analysis::eval(&e, &sc2).unwrap_or(f64::NAN))
                    })
                    .filter(|(x, _)| *x <= b + 1e-9)
                    .collect();
                let style = match (s.style, p.kind) {
                    (Some(Style::Dashed), _) => PStyle::Dashed,
                    (Some(Style::Points), _) => PStyle::Points,
                    (Some(Style::Bars), _) | (None, PlotType::Bar) => PStyle::Bars,
                    _ => PStyle::Line,
                };
                series.push(Series { label: s.label.clone(), points: pts, style, color: None });
            }
            let marker = w.vars.iter().find(|v| v.name == p.x.var).and_then(|v| st.values.get(&v.name).copied());
            let mp = MiniPlot { series, x_label: p.x_label.clone().unwrap_or_else(|| p.x.var.clone()), y_label: p.y_label.clone().unwrap_or_default(), y_range: p.y_range.map(|r| (r[0], r[1])), x_range: Some((a, b)), marker_x: marker };
            mp.ui(ui, 180.0);
        }
    }
    for q in &w.questions {
        ui.add_space(theme::SP_S);
        let qs = st.questions.entry(q.id.clone()).or_default();
        if let Some(ok) = question_ui(ui, q, qs, &sc) {
            out.push(WidgetOut::Answered { widget: w.id.clone(), correct: ok });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs_evaluate_in_order() {
        let src = r#"{"schema":1,"kind":"explorer","id":"w_ohm","title":"Ohm","vars":[{"name":"V","label":"V","min":0,"max":10,"step":1,"value":6}],
            "consts":[{"name":"R","value":2}],"outputs":[{"name":"I","label":"I","expr":"V/R"},{"name":"P","label":"P","expr":"V*I"}]}"#;
        let super::super::spec::Widget::Explorer(w) = super::super::spec::parse(src).unwrap() else { panic!() };
        let mut st = State::new(&w);
        let (_, vals) = eval_outputs(&w, &mut st);
        assert_eq!(vals, vec![Some(3.0), Some(18.0)]);
        st.values.insert("V".into(), 4.0);
        assert_eq!(eval_outputs(&w, &mut st).1, vec![Some(2.0), Some(8.0)]);
        assert_eq!(fmt_num(1.23456, Some(2)), "1.23");
    }
}
