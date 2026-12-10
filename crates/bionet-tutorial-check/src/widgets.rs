//! The five widget kinds (T-D3; schemas in tutorial/schema/widgets/) and their validation.
use crate::expr;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub const KINDS: [&str; 5] = ["explorer", "field2d", "stepper", "diagram", "sim_mini"];

pub const ALGORITHMS: &[(&str, &[&str])] = &[
    ("euler_geometry", &["rhs", "y0", "t0", "dt", "n"]),
    ("izh_step_through", &["params", "v0", "u0", "i_inj", "dt", "n"]),
    ("stencil", &["nx", "eta", "u0", "n"]),
    ("matrix_fd", &["nx", "eta", "theta"]),
    ("stability_modes", &["nx", "eta", "n"]),
    ("ghost_point", &["nx", "eta", "n"]),
    ("thomas", &["a", "b", "c", "r"]),
    ("hines_numbering", &["nodes", "edges", "root"]),
    ("hines_eliminate", &["parent", "diag", "off", "rhs"]),
    ("leapfrog", &["dt", "n", "v0", "gate0"]),
    ("interp_crossing", &["t", "v", "level"]),
    ("trace_vs_list", &["spikes", "tau", "dt", "t_end"]),
    ("coin_poisson", &["rate_hz", "dt_ms", "n_bins", "seed"]),
    ("outer_product_memory", &["patterns"]),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    pub pop: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slider {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub unit: Option<String>,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub value: f64,
    #[serde(default)]
    pub log: bool,
    #[serde(default)]
    pub glossary: Option<String>,
    #[serde(default)]
    pub bind: Option<Bind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Const {
    pub name: String,
    pub value: f64,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QAnswer {
    Value(ValueAnswer),
    Expr(ExprAnswer),
    Choice(ChoiceAnswer),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueAnswer {
    pub value: f64,
    pub tol: f64,
    #[serde(default)]
    pub unit: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExprAnswer {
    pub expr: String,
    pub tol: f64,
    #[serde(default)]
    pub unit: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceAnswer {
    pub options: Vec<String>,
    pub correct: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub id: String,
    pub prompt: String,
    pub answer: QAnswer,
    #[serde(default)]
    pub explanation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub unit: Option<String>,
    pub expr: String,
    #[serde(default)]
    pub digits: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NumOrExpr {
    Num(f64),
    Expr(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlotType {
    Line,
    Bar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    Solid,
    Dashed,
    Points,
    Bars,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlotX {
    pub var: String,
    pub from: NumOrExpr,
    pub to: NumOrExpr,
    pub n: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub label: String,
    pub expr: String,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub style: Option<Style>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plot {
    #[serde(rename = "type")]
    pub kind: PlotType,
    pub x: PlotX,
    pub series: Vec<Series>,
    #[serde(default)]
    pub x_label: Option<String>,
    #[serde(default)]
    pub y_label: Option<String>,
    #[serde(default)]
    pub y_range: Option<[f64; 2]>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explorer {
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    pub vars: Vec<Slider>,
    #[serde(default)]
    pub consts: Vec<Const>,
    pub outputs: Vec<Output>,
    #[serde(default)]
    pub plot: Option<Plot>,
    #[serde(default)]
    pub questions: Vec<Question>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plane {
    State,
    TraceDet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Axis {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub unit: Option<String>,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Integrate {
    pub dt: f64,
    pub t_max: f64,
    #[serde(default)]
    pub backward: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Region {
    pub x: [f64; 2],
    pub y: [f64; 2],
    #[serde(default)]
    pub draggable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field2d {
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    pub plane: Plane,
    pub x: Axis,
    pub y: Axis,
    #[serde(default)]
    pub params: Vec<Slider>,
    #[serde(default)]
    pub consts: Vec<Const>,
    pub dx: String,
    pub dy: String,
    #[serde(default)]
    pub vector_field: bool,
    #[serde(default)]
    pub nullclines: bool,
    #[serde(default)]
    pub fixed_points: bool,
    #[serde(default)]
    pub starts: Vec<Pt>,
    #[serde(default)]
    pub draggable_starts: bool,
    pub integrate: Integrate,
    #[serde(default)]
    pub region: Option<Region>,
    #[serde(default)]
    pub questions: Vec<Question>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prediction {
    pub at_step: u32,
    pub prompt: String,
    pub answer: QAnswer,
    #[serde(default)]
    pub explanation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stepper {
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    pub algorithm: String,
    pub data: serde_json::Map<String, Value>,
    #[serde(default)]
    pub max_steps: Option<u32>,
    #[serde(default)]
    pub predictions: Vec<Prediction>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hotspot {
    pub svg_id: String,
    pub label: String,
    #[serde(default)]
    pub glossary: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    pub t_s: f64,
    #[serde(default)]
    pub show: Vec<String>,
    #[serde(default)]
    pub hide: Vec<String>,
    #[serde(default)]
    pub caption: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub duration_s: f64,
    #[serde(default, rename = "loop")]
    pub looped: bool,
    #[serde(default)]
    pub scrub: bool,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub label: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub edges: Vec<[String; 2]>,
    #[serde(default)]
    pub editable: bool,
    #[serde(default)]
    pub show_matrix: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diagram {
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    pub svg: String,
    pub credit: String,
    #[serde(default)]
    pub hotspots: Vec<Hotspot>,
    #[serde(default)]
    pub animation: Option<Animation>,
    #[serde(default)]
    pub graph: Option<Graph>,
    #[serde(default)]
    pub explorer: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniKind {
    Trace,
    Raster,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MiniPlot {
    pub kind: MiniKind,
    pub pop: String,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub neuron: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changeable {
    pub pop: String,
    pub name: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimMini {
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub caption: Option<String>,
    pub example: String,
    pub run_ms: f64,
    pub plot: MiniPlot,
    #[serde(default)]
    pub changeable: Vec<Changeable>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Widget {
    Explorer(Explorer),
    Field2d(Field2d),
    Stepper(Stepper),
    Diagram(Diagram),
    SimMini(SimMini),
}

impl Widget {
    pub fn id(&self) -> &str {
        match self {
            Widget::Explorer(w) => &w.id,
            Widget::Field2d(w) => &w.id,
            Widget::Stepper(w) => &w.id,
            Widget::Diagram(w) => &w.id,
            Widget::SimMini(w) => &w.id,
        }
    }
    pub fn kind(&self) -> &'static str {
        match self {
            Widget::Explorer(_) => "explorer",
            Widget::Field2d(_) => "field2d",
            Widget::Stepper(_) => "stepper",
            Widget::Diagram(_) => "diagram",
            Widget::SimMini(_) => "sim_mini",
        }
    }
    /// Learner-facing texts (caption, labels are short and exempt).
    pub fn texts(&self) -> Vec<String> {
        let mut v = Vec::new();
        let qs = |q: &[Question], v: &mut Vec<String>| {
            for q in q {
                v.push(q.prompt.clone());
                v.extend(q.explanation.clone());
            }
        };
        match self {
            Widget::Explorer(w) => {
                v.extend(w.caption.clone());
                qs(&w.questions, &mut v);
            }
            Widget::Field2d(w) => {
                v.extend(w.caption.clone());
                qs(&w.questions, &mut v);
            }
            Widget::Stepper(w) => {
                v.extend(w.caption.clone());
                for p in &w.predictions {
                    v.push(p.prompt.clone());
                    v.extend(p.explanation.clone());
                }
            }
            Widget::Diagram(w) => {
                v.extend(w.caption.clone());
                v.extend(w.hotspots.iter().filter_map(|h| h.text.clone()));
            }
            Widget::SimMini(w) => v.extend(w.caption.clone()),
        }
        v
    }
}

fn typed<T: DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}

/// Parse a widget file: read `kind`, then the kind's struct with `deny_unknown_fields`.
pub fn parse(text: &str) -> Result<Widget, String> {
    let mut v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let obj = v.as_object_mut().ok_or("a widget is a JSON object")?;
    let kind = obj.remove("kind").and_then(|k| k.as_str().map(String::from)).ok_or("missing \"kind\"")?;
    Ok(match kind.as_str() {
        "explorer" => Widget::Explorer(typed(v)?),
        "field2d" => Widget::Field2d(typed(v)?),
        "stepper" => Widget::Stepper(typed(v)?),
        "diagram" => Widget::Diagram(typed(v)?),
        "sim_mini" => Widget::SimMini(typed(v)?),
        other => return Err(format!("unknown widget kind '{other}' (want one of {KINDS:?})")),
    })
}

/// Context for validation.
pub struct Ctx<'a> {
    pub repo: &'a Path,
    pub lesson_dir: &'a Path,
    /// Lower-case glossary names.
    pub glossary: &'a BTreeSet<String>,
    /// Widget ids of the same lesson with their kinds.
    pub siblings: &'a BTreeMap<String, &'static str>,
}

fn name_ok(n: &str) -> bool {
    let mut c = n.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && n.chars().all(|x| x.is_ascii_alphanumeric() || x == '_') && !matches!(n, "pi" | "t" | "dt")
}

fn sliders(s: &[Slider], cs: &[Const], g: &BTreeSet<String>, e: &mut Vec<String>) -> BTreeMap<String, f64> {
    let mut scope = BTreeMap::new();
    for c in cs {
        if !name_ok(&c.name) {
            e.push(format!("bad name '{}'", c.name));
        }
        if !c.value.is_finite() {
            e.push(format!("const {} not finite", c.name));
        }
        if scope.insert(c.name.clone(), c.value).is_some() {
            e.push(format!("duplicate name '{}'", c.name));
        }
    }
    for v in s {
        if !name_ok(&v.name) {
            e.push(format!("bad name '{}'", v.name));
        }
        let ok = v.min.is_finite() && v.max.is_finite() && v.min < v.max && v.step > 0.0 && v.value >= v.min && v.value <= v.max && (!v.log || v.min > 0.0);
        if !ok {
            e.push(format!("slider {}: need min < max, step > 0, min <= value <= max (log: min > 0)", v.name));
        }
        if let Some(t) = &v.glossary {
            if !g.contains(&t.to_lowercase()) {
                e.push(format!("slider {}: glossary term '{t}' not in glossary.json", v.name));
            }
        }
        if scope.insert(v.name.clone(), v.value).is_some() {
            e.push(format!("duplicate name '{}'", v.name));
        }
    }
    scope
}

fn check_expr(what: &str, s: &str, scope: &BTreeMap<String, f64>, e: &mut Vec<String>) -> Option<f64> {
    match expr::parse(s) {
        Err(err) => {
            e.push(format!("{what}: '{s}': {err}"));
            None
        }
        Ok(x) => match bionet_analysis::eval(&x, scope) {
            Err(err) => {
                e.push(format!("{what}: '{s}': {err}"));
                None
            }
            Ok(v) => Some(v),
        },
    }
}

fn questions(qs: &[Question], scope: &BTreeMap<String, f64>, e: &mut Vec<String>) {
    let mut ids = BTreeSet::new();
    for q in qs {
        if !ids.insert(q.id.clone()) {
            e.push(format!("duplicate question id '{}'", q.id));
        }
        answer(&format!("question {}", q.id), &q.answer, scope, e);
    }
}

fn answer(what: &str, a: &QAnswer, scope: &BTreeMap<String, f64>, e: &mut Vec<String>) {
    match a {
        QAnswer::Value(v) if !(v.value.is_finite() && v.tol >= 0.0) => e.push(format!("{what}: value/tol")),
        QAnswer::Expr(x) => {
            if !(x.tol >= 0.0) {
                e.push(format!("{what}: tol"));
            }
            if let Some(v) = check_expr(what, &x.expr, scope, e) {
                if !v.is_finite() {
                    e.push(format!("{what}: answer not finite at the defaults"));
                }
            }
        }
        QAnswer::Choice(c) if c.options.len() < 2 || c.correct >= c.options.len() => e.push(format!("{what}: choice needs >= 2 options and a valid correct index")),
        _ => {}
    }
}

fn all_finite(v: &Value) -> bool {
    match v {
        Value::Number(n) => n.as_f64().is_some_and(f64::is_finite),
        Value::Array(a) => a.iter().all(all_finite),
        Value::Object(o) => o.values().all(all_finite),
        _ => true,
    }
}

/// Every problem of a widget (empty = valid). `file_stem` is the widget file name.
pub fn validate(w: &Widget, file_stem: &str, ctx: &Ctx) -> Vec<String> {
    let mut e = Vec::new();
    let (schema, id, title) = match w {
        Widget::Explorer(x) => (x.schema, &x.id, &x.title),
        Widget::Field2d(x) => (x.schema, &x.id, &x.title),
        Widget::Stepper(x) => (x.schema, &x.id, &x.title),
        Widget::Diagram(x) => (x.schema, &x.id, &x.title),
        Widget::SimMini(x) => (x.schema, &x.id, &x.title),
    };
    if schema != 1 {
        e.push("schema must be 1".into());
    }
    if id != file_stem || !id.starts_with("w_") || !id[2..].chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') || id.len() < 3 {
        e.push(format!("id '{id}' must equal the file stem and match w_[a-z0-9_]+"));
    }
    if title.trim().is_empty() {
        e.push("empty title".into());
    }
    match w {
        Widget::Explorer(x) => {
            let mut scope = sliders(&x.vars, &x.consts, ctx.glossary, &mut e);
            scope.insert("pi".into(), std::f64::consts::PI);
            for o in &x.outputs {
                if !name_ok(&o.name) {
                    e.push(format!("bad name '{}'", o.name));
                }
                let v = check_expr(&format!("output {}", o.name), &o.expr, &scope, &mut e);
                if let Some(v) = v {
                    if !v.is_finite() {
                        e.push(format!("output {}: not finite at the default values", o.name));
                    }
                }
                if scope.insert(o.name.clone(), v.unwrap_or(0.0)).is_some() {
                    e.push(format!("duplicate name '{}'", o.name));
                }
            }
            if let Some(p) = &x.plot {
                if !name_ok(&p.x.var) {
                    e.push(format!("plot var '{}'", p.x.var));
                }
                let bound = |b: &NumOrExpr, e: &mut Vec<String>| match b {
                    NumOrExpr::Num(v) => Some(*v),
                    NumOrExpr::Expr(s) => check_expr("plot range", s, &scope, e),
                };
                let (from, to) = (bound(&p.x.from, &mut e), bound(&p.x.to, &mut e));
                if p.x.n < 2 || p.x.n > 2001 || (p.kind == PlotType::Bar && p.x.n > 201) {
                    e.push("plot n: 2..=2001 (bar: <= 201)".into());
                }
                if let (Some(a), Some(b)) = (from, to) {
                    if !(a.is_finite() && b.is_finite() && a < b) {
                        e.push(format!("plot range [{a}, {b}] must be finite and increasing"));
                    } else {
                        for s in &p.series {
                            let mut sc = scope.clone();
                            let mut finite = 0;
                            let parsed = match expr::parse(&s.expr) {
                                Ok(px) => px,
                                Err(err) => {
                                    e.push(format!("series {}: {err}", s.label));
                                    continue;
                                }
                            };
                            let n = p.x.n.max(2);
                            for k in 0..n {
                                let xv = a + (b - a) * k as f64 / (n - 1) as f64;
                                sc.insert(p.x.var.clone(), xv);
                                match bionet_analysis::eval(&parsed, &sc) {
                                    Ok(v) if v.is_finite() => finite += 1,
                                    Ok(_) => {}
                                    Err(err) => {
                                        e.push(format!("series {}: {err}", s.label));
                                        break;
                                    }
                                }
                            }
                            if finite == 0 {
                                e.push(format!("series {}: no finite point", s.label));
                            }
                        }
                    }
                }
                if let Some([lo, hi]) = p.y_range {
                    if !(lo < hi) {
                        e.push("y_range must be increasing".into());
                    }
                }
            }
            questions(&x.questions, &scope, &mut e);
        }
        Widget::Field2d(x) => {
            let mut scope = sliders(&x.params, &x.consts, ctx.glossary, &mut e);
            scope.insert("pi".into(), std::f64::consts::PI);
            for a in [&x.x, &x.y] {
                if !name_ok(&a.name) || scope.contains_key(&a.name) {
                    e.push(format!("axis name '{}' bad or clashes with a param", a.name));
                }
                if !(a.min < a.max) {
                    e.push(format!("axis {}: min < max", a.name));
                }
            }
            if x.x.name == x.y.name {
                e.push("x and y need different names".into());
            }
            if x.plane == Plane::TraceDet {
                for p in ["a", "b", "c", "d"] {
                    if !x.params.iter().any(|s| s.name == p) {
                        e.push(format!("plane trace_det needs a param named {p}"));
                    }
                }
            }
            for (what, src) in [("dx", &x.dx), ("dy", &x.dy)] {
                let mut finite = 0;
                for i in 0..5 {
                    for j in 0..5 {
                        let mut sc = scope.clone();
                        sc.insert(x.x.name.clone(), x.x.min + (x.x.max - x.x.min) * i as f64 / 4.0);
                        sc.insert(x.y.name.clone(), x.y.min + (x.y.max - x.y.min) * j as f64 / 4.0);
                        let mut errs = Vec::new();
                        if let Some(v) = check_expr(what, src, &sc, &mut errs) {
                            finite += v.is_finite() as u32;
                        }
                        if !errs.is_empty() {
                            e.extend(errs);
                            break;
                        }
                    }
                }
                if finite == 0 {
                    e.push(format!("{what}: no finite value on the 5x5 grid"));
                }
            }
            if !(x.integrate.dt > 0.0 && x.integrate.t_max > x.integrate.dt) {
                e.push("integrate: need 0 < dt < t_max".into());
            }
            for s in &x.starts {
                if s.x < x.x.min || s.x > x.x.max || s.y < x.y.min || s.y > x.y.max {
                    e.push(format!("start ({}, {}) outside the window", s.x, s.y));
                }
            }
            if let Some(r) = &x.region {
                if !(r.x[0] < r.x[1] && r.y[0] < r.y[1]) {
                    e.push("region ranges must be increasing".into());
                }
            }
            questions(&x.questions, &scope, &mut e);
        }
        Widget::Stepper(x) => match ALGORITHMS.iter().find(|(a, _)| *a == x.algorithm) {
            None => e.push(format!("unknown algorithm '{}'", x.algorithm)),
            Some((_, keys)) => {
                for k in *keys {
                    if !x.data.contains_key(*k) {
                        e.push(format!("algorithm {} needs data key '{k}'", x.algorithm));
                    }
                }
                if !all_finite(&Value::Object(x.data.clone())) {
                    e.push("data numbers must be finite".into());
                }
                if x.algorithm == "euler_geometry" {
                    if let Some(rhs) = x.data.get("rhs").and_then(Value::as_str) {
                        let sc: BTreeMap<String, f64> = [("t".to_string(), 0.0), ("y".to_string(), 1.0)].into();
                        check_expr("rhs", rhs, &sc, &mut e);
                    } else {
                        e.push("euler_geometry: rhs must be an expression string".into());
                    }
                }
                if x.algorithm == "thomas" {
                    let len = |k: &str| x.data.get(k).and_then(Value::as_array).map(|a| a.len());
                    match (len("a"), len("b"), len("c"), len("r")) {
                        (Some(a), Some(b), Some(c), Some(r)) if b >= 2 && a + 1 == b && c + 1 == b && r == b => {}
                        _ => e.push("thomas: a, c have n-1 entries, b, r have n (n >= 2)".into()),
                    }
                }
                let empty = BTreeMap::new();
                for p in &x.predictions {
                    if x.max_steps.is_some_and(|m| p.at_step > m) {
                        e.push(format!("prediction at step {} beyond max_steps", p.at_step));
                    }
                    answer(&format!("prediction at step {}", p.at_step), &p.answer, &empty, &mut e);
                }
            }
        },
        Widget::Diagram(x) => {
            if !x.credit.contains("Original") {
                e.push("credit must say 'Original ...' (only original drawings are shipped)".into());
            }
            let ok_path = x.svg.starts_with("assets/") && x.svg.ends_with(".svg") && !x.svg.contains("..");
            if !ok_path {
                e.push(format!("svg '{}' must be assets/<name>.svg", x.svg));
            }
            match std::fs::read_to_string(ctx.lesson_dir.join(&x.svg)) {
                Err(err) => e.push(format!("svg {}: {err}", x.svg)),
                Ok(svg) => {
                    if svg.contains("<image") || svg.contains("xlink:href=\"http") || svg.contains("href=\"http") {
                        e.push("svg must not embed images or external references".into());
                    }
                    let has = |id: &str| svg.contains(&format!("id=\"{id}\""));
                    for h in &x.hotspots {
                        if !has(&h.svg_id) {
                            e.push(format!("hotspot svg_id '{}' not in the SVG", h.svg_id));
                        }
                        if let Some(t) = &h.glossary {
                            if !ctx.glossary.contains(&t.to_lowercase()) {
                                e.push(format!("hotspot glossary term '{t}' not in glossary.json"));
                            }
                        }
                    }
                    if let Some(a) = &x.animation {
                        if !(a.duration_s > 0.0) || a.keyframes.is_empty() {
                            e.push("animation: duration_s > 0 and >= 1 keyframe".into());
                        }
                        let mut last = -1.0;
                        for k in &a.keyframes {
                            if k.t_s < last || k.t_s > a.duration_s {
                                e.push("animation keyframes must be in order within duration_s".into());
                            }
                            last = k.t_s;
                            for id in k.show.iter().chain(&k.hide) {
                                if !has(id) {
                                    e.push(format!("keyframe id '{id}' not in the SVG"));
                                }
                            }
                        }
                    }
                }
            }
            if let Some(g) = &x.graph {
                let ids: BTreeSet<&str> = g.nodes.iter().map(|n| n.id.as_str()).collect();
                if ids.len() != g.nodes.len() {
                    e.push("graph node ids must be unique".into());
                }
                for [a, b] in &g.edges {
                    if !ids.contains(a.as_str()) || !ids.contains(b.as_str()) {
                        e.push(format!("graph edge {a} -> {b} names an unknown node"));
                    }
                }
            }
            if let Some(ex) = &x.explorer {
                if ctx.siblings.get(ex) != Some(&"explorer") {
                    e.push(format!("explorer '{ex}' is not an explorer widget of this lesson"));
                }
            }
        }
        Widget::SimMini(x) => {
            if !(x.run_ms > 0.0 && x.run_ms <= 100_000.0) {
                e.push("run_ms in (0, 100000]".into());
            }
            let net = ctx.repo.join("examples").join(&x.example).join("network.json");
            match std::fs::read_to_string(&net).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
                None => e.push(format!("example '{}' has no readable network.json", x.example)),
                Some(doc) => {
                    let pops = doc.get("populations").and_then(Value::as_object);
                    let has = |p: &str| pops.is_some_and(|m| m.contains_key(p));
                    if !has(&x.plot.pop) {
                        e.push(format!("plot pop '{}' not in example {}", x.plot.pop, x.example));
                    }
                    for c in &x.changeable {
                        if !has(&c.pop) {
                            e.push(format!("changeable pop '{}' not in example {}", c.pop, x.example));
                        }
                        if !(c.min < c.max && c.step > 0.0) {
                            e.push(format!("changeable {}.{}: min < max, step > 0", c.pop, c.name));
                        }
                    }
                }
            }
            if x.plot.kind == MiniKind::Raster && (x.plot.state.is_some() || x.plot.neuron.is_some()) {
                e.push("raster plot takes no state or neuron".into());
            }
        }
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explorer_roundtrip_and_errors() {
        let g = BTreeSet::new();
        let sib = BTreeMap::new();
        let ctx = Ctx { repo: Path::new("."), lesson_dir: Path::new("."), glossary: &g, siblings: &sib };
        let ok = r#"{"schema":1,"kind":"explorer","id":"w_a","title":"A","vars":[{"name":"V","label":"V","min":0,"max":10,"step":1,"value":5}],
                    "consts":[{"name":"R","value":2}],"outputs":[{"name":"I","label":"I","expr":"V/R"}],
                    "plot":{"type":"line","x":{"var":"V","from":0,"to":"2*R","n":11},"series":[{"label":"I","expr":"V/R"}]}}"#;
        let w = parse(ok).unwrap();
        assert!(validate(&w, "w_a", &ctx).is_empty(), "{:?}", validate(&w, "w_a", &ctx));
        assert!(!validate(&w, "w_b", &ctx).is_empty());
        let bad = ok.replace("V/R", "V/Q");
        assert!(!validate(&parse(&bad).unwrap(), "w_a", &ctx).is_empty());
        assert!(parse(&ok.replace("\"title\":\"A\"", "\"title\":\"A\",\"typo\":1")).is_err());
        assert!(parse(&ok.replace("explorer", "chart")).is_err());
    }
    #[test]
    fn stepper_and_field() {
        let g = BTreeSet::new();
        let sib = BTreeMap::new();
        let ctx = Ctx { repo: Path::new("."), lesson_dir: Path::new("."), glossary: &g, siblings: &sib };
        let s = r#"{"schema":1,"kind":"stepper","id":"w_t","title":"T","algorithm":"thomas","data":{"a":[1],"b":[2,2],"c":[1],"r":[1,1]}}"#;
        assert!(validate(&parse(s).unwrap(), "w_t", &ctx).is_empty());
        let s2 = s.replace("\"r\":[1,1]", "\"r\":[1]");
        assert!(!validate(&parse(&s2).unwrap(), "w_t", &ctx).is_empty());
        let f = r#"{"schema":1,"kind":"field2d","id":"w_f","title":"F","plane":"trace_det","x":{"name":"x","label":"x","min":-2,"max":2},
                   "y":{"name":"y","label":"y","min":-2,"max":2},
                   "params":[{"name":"a","label":"a","min":-2,"max":2,"step":0.1,"value":0},{"name":"b","label":"b","min":-2,"max":2,"step":0.1,"value":1},
                             {"name":"c","label":"c","min":-2,"max":2,"step":0.1,"value":-1},{"name":"d","label":"d","min":-2,"max":2,"step":0.1,"value":0}],
                   "dx":"a*x + b*y","dy":"c*x + d*y","integrate":{"dt":0.01,"t_max":10},"starts":[{"x":1,"y":0}]}"#;
        assert!(validate(&parse(f).unwrap(), "w_f", &ctx).is_empty(), "{:?}", validate(&parse(f).unwrap(), "w_f", &ctx));
        let f2 = f.replace("\"name\":\"d\"", "\"name\":\"q\"");
        assert!(!validate(&parse(&f2).unwrap(), "w_f", &ctx).is_empty());
    }
}
