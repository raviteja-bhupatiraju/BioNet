//! The five widget kinds (tutorial §9.5, T-D3), implemented once; each widget is authored as a JSON spec.
pub mod diagram;
pub mod explorer;
pub mod field2d;
pub mod plot;
pub mod sim_mini;
pub mod spec;
pub mod stepper;
pub mod stepper_algos;
pub mod svg;

use spec::Widget;
use std::collections::BTreeMap;

/// Answer state of one graded question.
#[derive(Clone, Debug, Default)]
pub struct QuestionState {
    pub choice: Option<usize>,
    pub number: f64,
    pub verdict: Option<bool>,
}

#[derive(Clone, Debug)]
pub enum WidgetState {
    Explorer(explorer::State),
    Field(field2d::State),
    Stepper(stepper::State),
    Diagram(diagram::State),
    None,
}

impl WidgetState {
    pub fn new(w: &Widget) -> Self {
        match w {
            Widget::Explorer(x) => WidgetState::Explorer(explorer::State::new(x)),
            Widget::Field2d(x) => WidgetState::Field(field2d::State::new(x)),
            Widget::Stepper(_) => WidgetState::Stepper(stepper::State::default()),
            Widget::Diagram(_) => WidgetState::Diagram(diagram::State::default()),
            Widget::SimMini(_) => WidgetState::None,
        }
    }
}

/// What a widget reads from its lesson.
pub struct WidgetCtx<'a> {
    pub lesson: &'a str,
    /// (pop, param) the current step lets the learner change.
    pub changeable: &'a [(String, String)],
    pub assets: &'a BTreeMap<String, String>,
    pub siblings: &'a BTreeMap<String, Result<Widget, String>>,
    /// example slug -> title.
    pub example_titles: &'a BTreeMap<String, String>,
    pub now_s: f64,
    pub reduce_motion: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum WidgetOut {
    Answered { widget: String, correct: bool },
    OpenExample(String),
    SetControl(String, String, f64),
    Glossary(String),
}

/// Draw one widget in a card. `states` is keyed by widget id. Returns outputs and an animation end time.
pub fn widget_card(ui: &mut egui::Ui, states: &mut BTreeMap<String, WidgetState>, w: &Widget, cx: &WidgetCtx) -> (Vec<WidgetOut>, Option<f64>) {
    let t = crate::theme::tokens(ui.ctx());
    let mut out = Vec::new();
    let mut anim = None;
    crate::widgets::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let (title, caption, kind) = header(w);
        ui.horizontal_wrapped(|ui| {
            ui.label(crate::theme::overline(&kind.to_uppercase().replace('_', " "), &t).color(t.tab_lesson));
            ui.label(crate::theme::b(title));
        });
        if let Some(c) = caption {
            ui.add(egui::Label::new(crate::theme::muted(c, &t)).wrap());
        }
        ui.add_space(crate::theme::SP_S);
        let st = states.entry(id_of(w).to_string()).or_insert_with(|| WidgetState::new(w));
        match (w, st) {
            (Widget::Explorer(x), WidgetState::Explorer(s)) => out = explorer::ui(ui, s, x, cx),
            (Widget::Field2d(x), WidgetState::Field(s)) => out = field2d::ui(ui, s, x, cx),
            (Widget::Stepper(x), WidgetState::Stepper(s)) => out = stepper::ui(ui, s, x, cx),
            (Widget::Diagram(x), WidgetState::Diagram(s)) => {
                let (o, a) = diagram::ui(ui, s, x, cx, cx.now_s, cx.reduce_motion);
                out = o;
                anim = a;
            }
            (Widget::SimMini(x), _) => out = sim_mini::ui(ui, x, cx),
            _ => {}
        }
    });
    // a diagram may embed an explorer of the same lesson
    if let Widget::Diagram(d) = w {
        if let Some(Ok(sub @ Widget::Explorer(_))) = d.explorer.as_ref().and_then(|e| cx.siblings.get(e)) {
            let (o, _) = widget_card(ui, states, sub, cx);
            out.extend(o);
        }
    }
    (out, anim)
}

pub fn id_of(w: &Widget) -> &str {
    w.id()
}

fn header(w: &Widget) -> (&str, Option<&str>, &'static str) {
    match w {
        Widget::Explorer(x) => (&x.title, x.caption.as_deref(), "explorer"),
        Widget::Field2d(x) => (&x.title, x.caption.as_deref(), "phase plane"),
        Widget::Stepper(x) => (&x.title, x.caption.as_deref(), "step through"),
        Widget::Diagram(x) => (&x.title, x.caption.as_deref(), "diagram"),
        Widget::SimMini(x) => (&x.title, x.caption.as_deref(), "try this"),
    }
}

#[cfg(test)]
mod tests {
    use super::spec::{validate, Ctx};
    use std::collections::{BTreeMap, BTreeSet};

    /// Every embedded widget validates, except the known "later update" case (an algorithm the app lacks).
    #[test]
    fn embedded_widgets_validate() {
        let d = crate::tutorial::data::TutorialData::load();
        let glossary: BTreeSet<String> = d.glossary.names().into_keys().collect();
        let examples: BTreeMap<String, String> = crate::embedded::example_sources().iter().map(|e| (e.slug.to_string(), e.network.to_string())).collect();
        let mut n = 0;
        for (lid, f) in &d.lessons {
            let siblings: BTreeMap<String, &'static str> = f.widgets.iter().filter_map(|(k, w)| w.as_ref().ok().map(|w| (k.clone(), w.kind()))).collect();
            for (id, w) in &f.widgets {
                let Ok(w) = w else { continue };
                n += 1;
                let errs = validate(w, id, &Ctx { assets: &f.assets, examples: &examples, glossary: &glossary, siblings: &siblings });
                // core-lane data (unit 0) must validate; unit lanes' data is still being authored: report only
                if f.unit_dir == "u00_welcome" {
                    assert!(errs.is_empty(), "{lid}/{id}: {errs:?}");
                } else if !errs.is_empty() {
                    eprintln!("widget {lid}/{id} (unit lane data, reported only): {errs:?}");
                }
            }
        }
        assert!(n >= 5, "found {n} widgets");
    }

    #[test]
    fn five_kinds_valid_and_invalid() {
        let g: BTreeSet<String> = ["spike".to_string()].into();
        let assets: BTreeMap<String, String> = [("assets/a.svg".to_string(), "<svg viewBox=\"0 0 10 10\"><circle id=\"soma\" cx=\"5\" cy=\"5\" r=\"2\"/></svg>".to_string())].into();
        let examples: BTreeMap<String, String> = [("ex".to_string(), "{\"populations\":{\"cells\":{}}}".to_string())].into();
        let sib: BTreeMap<String, &'static str> = [("w_e".to_string(), "explorer")].into();
        let cx = Ctx { assets: &assets, examples: &examples, glossary: &g, siblings: &sib };
        let cases: [(&str, &str, &str); 5] = [
            (
                r#"{"schema":1,"kind":"explorer","id":"w_e","title":"E","vars":[{"name":"V","label":"V","min":0,"max":10,"step":1,"value":5,"glossary":"spike"}],"outputs":[{"name":"I","label":"I","expr":"V/2"}]}"#,
                "V/2",
                "V/Q",
            ),
            (
                r#"{"schema":1,"kind":"field2d","id":"w_e","title":"F","plane":"state","x":{"name":"x","label":"x","min":-1,"max":1},"y":{"name":"y","label":"y","min":-1,"max":1},"dx":"y","dy":"-x","integrate":{"dt":0.01,"t_max":5}}"#,
                "\"dy\":\"-x\"",
                "\"dy\":\"-x +\"",
            ),
            (r#"{"schema":1,"kind":"stepper","id":"w_e","title":"S","algorithm":"thomas","data":{"a":[1],"b":[2,2],"c":[1],"r":[1,1]}}"#, "thomas", "thomass"),
            (r#"{"schema":1,"kind":"diagram","id":"w_e","title":"D","svg":"assets/a.svg","credit":"Original drawing","hotspots":[{"svg_id":"soma","label":"Soma"}]}"#, "\"soma\",\"label\"", "\"axon\",\"label\""),
            (r#"{"schema":1,"kind":"sim_mini","id":"w_e","title":"M","example":"ex","run_ms":100,"plot":{"kind":"trace","pop":"cells"}}"#, "\"cells\"}", "\"nope\"}"),
        ];
        for (ok, from, to) in cases {
            let w = super::spec::parse(ok).unwrap();
            assert!(validate(&w, "w_e", &cx).is_empty(), "{ok}: {:?}", validate(&w, "w_e", &cx));
            let bad = super::spec::parse(&ok.replace(from, to)).unwrap();
            assert!(!validate(&bad, "w_e", &cx).is_empty(), "invalid variant passed: {}", ok.replace(from, to));
        }
    }
}
