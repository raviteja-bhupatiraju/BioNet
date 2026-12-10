//! "Explain this equation" (tutorial §10.5): a card under an equation with one slider per variable, the live result,
//! a mini plot over the first variable and "Show me in the simulation".
use super::widgets::plot::{MiniPlot, Series, Style};
use super::TutAction;
use crate::theme;
use crate::widgets::{self, Kind};
use bionet_core::ir::{ComponentIr, Expr, Ode};
use egui::Ui;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct ExplainState {
    pub values: BTreeMap<String, f64>,
    pub open: bool,
}

/// A variable of the equation with its slider range.
#[derive(Clone, Debug, PartialEq)]
pub struct Var {
    pub name: String,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    pub value: f64,
    /// Lesson parameter (pop, name) when the current step lets the learner change it.
    pub bind: Option<(String, String)>,
}

fn vars_of(e: &Expr, out: &mut Vec<String>) {
    super::expr::vars(e, out);
}

fn range_around(v: f64) -> (f64, f64) {
    if v == 0.0 {
        (-1.0, 1.0)
    } else if v > 0.0 {
        (0.0, v * 3.0)
    } else {
        (v * 3.0, -v)
    }
}

/// Variables of a component ODE: its parameters (declared ranges, values from the lesson network) and states.
pub fn ode_vars(ir: &ComponentIr, ode: &Ode, params: &BTreeMap<String, f64>, changeable: &[(String, String)], pop: Option<&str>) -> Vec<Var> {
    let mut names = Vec::new();
    vars_of(&ode.rhs, &mut names);
    names.sort();
    names.dedup();
    // the ODE's own state first (plot variable)
    if let Some(i) = names.iter().position(|n| *n == ode.state) {
        let s = names.remove(i);
        names.insert(0, s);
    }
    let mut out = Vec::new();
    for n in names {
        if let Some(p) = ir.params.iter().find(|p| p.name == n) {
            let value = params.get(&n).copied().unwrap_or(p.default);
            let (lo, hi) = range_around(value);
            let bind = pop.filter(|pp| changeable.iter().any(|(a, b)| a == pp && *b == n)).map(|pp| (pp.to_string(), n.clone()));
            out.push(Var { name: n.clone(), unit: p.unit_label.clone(), min: p.min.unwrap_or(lo).min(value), max: p.max.unwrap_or(hi).max(value), value, bind });
        } else if let Some(s) = ir.states.iter().find(|s| s.name == n) {
            let init = bionet_analysis::eval(&s.init, &params.clone()).unwrap_or(0.0);
            let (lo, hi) = if s.unit_label == "mV" { (-100.0, 50.0) } else { range_around(if init == 0.0 { 1.0 } else { init }) };
            out.push(Var { name: n.clone(), unit: s.unit_label.clone(), min: lo.min(init), max: hi.max(init), value: init, bind: None });
        } else if n != "t" && n != "dt" {
            out.push(Var { name: n.clone(), unit: String::new(), min: -1.0, max: 1.0, value: 0.0, bind: None });
        }
    }
    out
}

/// Value of the right-hand side at the given variable values.
pub fn rhs_value(ode: &Ode, values: &BTreeMap<String, f64>) -> Option<f64> {
    let mut sc = values.clone();
    sc.entry("t".into()).or_insert(0.0);
    sc.entry("dt".into()).or_insert(0.1);
    bionet_analysis::eval(&ode.rhs, &sc).ok().filter(|v| v.is_finite())
}

/// The Explain card of a component ODE. `key` identifies the card in `states`.
#[allow(clippy::too_many_arguments)]
pub fn ode_card(ui: &mut Ui, st: &mut ExplainState, ir: &ComponentIr, ode: &Ode, params: &BTreeMap<String, f64>, changeable: &[(String, String)], pop: Option<&str>, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let vars = ode_vars(ir, ode, params, changeable, pop);
    for v in &vars {
        st.values.entry(v.name.clone()).or_insert(v.value);
    }
    widgets::card_accent(ui, t.info, |ui| {
        ui.label(theme::overline("EXPLAIN", &t).color(t.info));
        ui.label(theme::muted(format!("How fast {} changes, from the values below. Move a slider to see the effect.", ode.state), &t));
        for v in &vars {
            let mut x = st.values[&v.name];
            let changed = ui
                .horizontal(|ui| {
                    super::math::math_ui(ui, &bionet_dsl::render::var_latex(&v.name), 14.0, t.text);
                    let r = ui.add(egui::Slider::new(&mut x, v.min..=v.max).suffix(if v.unit.is_empty() || v.unit == "1" { String::new() } else { format!(" {}", v.unit) }));
                    if v.bind.is_some() {
                        ui.label(theme::muted("(your control)", &t));
                    }
                    r.changed()
                })
                .inner;
            if changed {
                st.values.insert(v.name.clone(), x);
                if let Some((p, n)) = &v.bind {
                    out.push(TutAction::SetControl(p.clone(), n.clone(), x));
                }
            }
        }
        let result = rhs_value(ode, &st.values);
        let unit = ir.states.iter().find(|s| s.name == ode.state).map(|s| s.unit_label.clone()).unwrap_or_default();
        ui.horizontal(|ui| {
            super::math::math_ui(ui, &format!("\\frac{{\\mathrm{{d}}{0}}}{{\\mathrm{{d}}t}} =", bionet_dsl::render::var_latex(&ode.state)), 15.0, t.text);
            ui.label(theme::b(match result {
                Some(r) => format!("{} {}/ms", super::widgets::explorer::fmt_num(r, None), unit),
                None => "\u{2014}".to_string(),
            }));
        });
        if let Some(first) = vars.first() {
            let n = 101;
            let pts: Vec<(f64, f64)> = (0..n)
                .map(|k| {
                    let x = first.min + (first.max - first.min) * k as f64 / (n - 1) as f64;
                    let mut sc = st.values.clone();
                    sc.insert(first.name.clone(), x);
                    (x, rhs_value(ode, &sc).unwrap_or(f64::NAN))
                })
                .collect();
            let mp = MiniPlot {
                series: vec![Series { label: format!("rate of change of {}", ode.state), points: pts, style: Style::Line, color: None }],
                x_label: format!("{} ({})", first.name, first.unit),
                y_label: String::new(),
                y_range: None,
                x_range: Some((first.min, first.max)),
                marker_x: st.values.get(&first.name).copied(),
            };
            mp.ui(ui, 150.0);
        }
        if let Some(p) = pop {
            if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::Target), "Show me in the simulation", true).clicked() {
                out.push(TutAction::Highlight(p.to_string()));
            }
        }
    });
}

/// A reader equation turned into something the widget expression evaluator understands.
#[derive(Clone, Debug, PartialEq)]
pub struct TexExpr {
    /// Left-hand side as written (TeX) and as a name.
    pub lhs: String,
    pub expr: String,
    /// (variable name, TeX form) in order of first use.
    pub vars: Vec<(String, String)>,
}

const GREEK: [&str; 30] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "theta", "vartheta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho", "sigma", "tau",
    "upsilon", "phi", "varphi", "chi", "psi", "omega", "Gamma", "Delta", "Theta", "Lambda", "Omega",
];

struct TexP<'a> {
    c: Vec<char>,
    i: usize,
    vars: &'a mut Vec<(String, String)>,
}

impl TexP<'_> {
    fn skip_ws(&mut self) {
        while self.i < self.c.len() && (self.c[self.i].is_whitespace() || self.c[self.i] == '~') {
            self.i += 1;
        }
        // thin spaces
        while self.c[self.i..].starts_with(&['\\', ',']) || self.c[self.i..].starts_with(&['\\', ';']) || self.c[self.i..].starts_with(&['\\', '!']) {
            self.i += 2;
            while self.i < self.c.len() && self.c[self.i].is_whitespace() {
                self.i += 1;
            }
        }
    }
    fn cmd(&mut self) -> String {
        let st = self.i;
        while self.i < self.c.len() && self.c[self.i].is_ascii_alphabetic() {
            self.i += 1;
        }
        self.c[st..self.i].iter().collect()
    }
    fn group(&mut self) -> Option<String> {
        self.skip_ws();
        if self.c.get(self.i) == Some(&'{') {
            self.i += 1;
            let e = self.sum(Some('}'))?;
            self.i += 1;
            Some(format!("({e})"))
        } else {
            self.atom()
        }
    }
    /// Raw text of a {...} group (for subscripts and \mathrm).
    fn raw_group(&mut self) -> Option<String> {
        self.skip_ws();
        if self.c.get(self.i) == Some(&'{') {
            let mut depth = 0;
            let st = self.i + 1;
            while self.i < self.c.len() {
                match self.c[self.i] {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            let s: String = self.c[st..self.i].iter().collect();
                            self.i += 1;
                            return Some(s);
                        }
                    }
                    _ => {}
                }
                self.i += 1;
            }
            None
        } else {
            let ch = *self.c.get(self.i)?;
            self.i += 1;
            Some(ch.to_string())
        }
    }
    fn var(&mut self, base: String, tex: String) -> String {
        let mut name = base;
        let mut tex = tex;
        if self.c.get(self.i) == Some(&'_') {
            self.i += 1;
            let sub = self.raw_group().unwrap_or_default();
            let clean: String = sub.replace("\\mathrm", "").replace("\\text", "").chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            name = format!("{name}_{clean}");
            tex = format!("{tex}_{{{sub}}}");
        }
        if !self.vars.iter().any(|(n, _)| *n == name) {
            self.vars.push((name.clone(), tex));
        }
        name
    }
    fn atom(&mut self) -> Option<String> {
        self.skip_ws();
        let ch = *self.c.get(self.i)?;
        let mut base = if ch.is_ascii_digit() || ch == '.' {
            let st = self.i;
            while self.i < self.c.len() && (self.c[self.i].is_ascii_digit() || self.c[self.i] == '.') {
                self.i += 1;
            }
            self.c[st..self.i].iter().collect::<String>()
        } else if ch.is_ascii_alphabetic() {
            self.i += 1;
            self.var(ch.to_string(), ch.to_string())
        } else if ch == '(' || ch == '[' {
            self.i += 1;
            let close = if ch == '(' { ')' } else { ']' };
            let e = self.sum(Some(close))?;
            self.i += 1;
            format!("({e})")
        } else if ch == '{' {
            self.group()?
        } else if ch == '\\' {
            self.i += 1;
            let name = self.cmd();
            match name.as_str() {
                "frac" | "dfrac" | "tfrac" => {
                    let a = self.group()?;
                    let b = self.group()?;
                    format!("({a}/{b})")
                }
                "sqrt" => format!("sqrt({})", self.group()?),
                "ln" | "exp" | "sin" | "cos" | "tanh" | "log" => {
                    let f = if name == "log" { "ln" } else { name.as_str() };
                    let arg = self.factor()?;
                    format!("{f}({arg})")
                }
                "left" => {
                    self.skip_ws();
                    let open = *self.c.get(self.i)?;
                    self.i += 1;
                    if open == '|' {
                        let e = self.sum(None)?;
                        // expects \right|
                        self.i += 1;
                        let _ = self.cmd();
                        self.i += 1;
                        format!("abs({e})")
                    } else {
                        let e = self.sum(None)?;
                        self.i += 1;
                        let _ = self.cmd();
                        self.i += 1;
                        format!("({e})")
                    }
                }
                "mathrm" | "text" | "mathit" => {
                    let raw = self.raw_group()?;
                    let clean: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
                    if clean.is_empty() {
                        return None;
                    }
                    self.var(clean.clone(), format!("\\mathrm{{{raw}}}"))
                }
                "pi" => "pi".into(),
                g if GREEK.contains(&g) => self.var(g.to_string(), format!("\\{g}")),
                _ => return None,
            }
        } else {
            return None;
        };
        self.skip_ws();
        if self.c.get(self.i) == Some(&'^') {
            self.i += 1;
            let e = self.group()?;
            base = format!("({base})^({e})");
        }
        Some(base)
    }
    /// A product of atoms (implicit multiplication), \cdot, \times and /.
    fn factor(&mut self) -> Option<String> {
        self.atom()
    }
    fn term(&mut self, stop: Option<char>) -> Option<String> {
        let mut out = self.atom()?;
        loop {
            self.skip_ws();
            let Some(&ch) = self.c.get(self.i) else { break };
            if Some(ch) == stop || ch == '+' || ch == '-' || ch == '=' || ch == ')' || ch == ']' || ch == '}' {
                break;
            }
            if ch == '/' {
                self.i += 1;
                out = format!("{out}/{}", self.atom()?);
                continue;
            }
            if ch == '\\' {
                let save = self.i;
                self.i += 1;
                let name = self.cmd();
                match name.as_str() {
                    "cdot" | "times" => {
                        out = format!("{out}*{}", self.atom()?);
                        continue;
                    }
                    "right" => {
                        self.i = save;
                        break;
                    }
                    "approx" | "le" | "ge" | "quad" | "qquad" => {
                        self.i = save;
                        break;
                    }
                    _ => self.i = save,
                }
            }
            out = format!("{out}*{}", self.atom()?);
        }
        Some(out)
    }
    fn sum(&mut self, stop: Option<char>) -> Option<String> {
        self.skip_ws();
        let mut out = String::new();
        if self.c.get(self.i) == Some(&'-') {
            self.i += 1;
            out.push('-');
        }
        out.push_str(&self.term(stop)?);
        loop {
            self.skip_ws();
            match self.c.get(self.i) {
                Some('+') => {
                    self.i += 1;
                    out = format!("{out} + {}", self.term(stop)?);
                }
                Some('-') => {
                    self.i += 1;
                    out = format!("{out} - {}", self.term(stop)?);
                }
                _ => break,
            }
        }
        Some(out)
    }
}

/// `lhs = rhs` in TeX -> an evaluable expression of the right-hand side (None when the TeX is beyond this subset).
pub fn tex_to_expr(tex: &str) -> Option<TexExpr> {
    let t = tex.replace('\u{2212}', "-");
    let (lhs, rhs) = t.split_once('=')?;
    // drop "\approx …" tails and second equalities
    let rhs = rhs.split("\\approx").next()?.split('=').next()?.trim();
    let mut vars = Vec::new();
    let mut p = TexP { c: rhs.chars().chain(std::iter::once(' ')).collect(), i: 0, vars: &mut vars };
    let e = p.sum(None)?;
    p.skip_ws();
    if p.i + 1 < p.c.len() {
        return None;
    }
    super::expr::parse(&e).ok()?;
    Some(TexExpr { lhs: lhs.trim().to_string(), expr: e, vars })
}

/// Follows the rendered left side of the equation in the Explain card.
pub const EXPLAIN_PROMPT: &str = ": move the sliders and watch the result.";

/// Explain card with sliders for a reader equation that `tex_to_expr` understands.
pub fn tex_card(ui: &mut Ui, st: &mut ExplainState, te: &TexExpr, glossary: &super::data::Glossary) {
    let t = theme::tokens(ui.ctx());
    let Ok(expr) = super::expr::parse(&te.expr) else { return };
    for (n, _) in &te.vars {
        st.values.entry(n.clone()).or_insert(1.0);
    }
    widgets::card_accent(ui, t.info, |ui| {
        ui.label(theme::overline("EXPLAIN", &t).color(t.info));
        // the formula's left side rendered as math ("x₂"), not read out ("x sub 2"; polish item 7)
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            super::math::math_ui(ui, &te.lhs, 13.0, t.text_muted);
            ui.label(theme::muted(EXPLAIN_PROMPT, &t));
        });
        for (n, tex) in &te.vars {
            let mut x = st.values[n];
            let g = super::explain::symbols_in(tex, glossary).into_iter().next();
            let changed = ui
                .horizontal(|ui| {
                    super::math::math_ui(ui, tex, 14.0, t.text);
                    let span = (x.abs() * 4.0).max(10.0);
                    let r = ui.add(egui::Slider::new(&mut x, -span..=span).clamping(egui::SliderClamping::Never));
                    if let Some(g) = g {
                        ui.label(theme::muted(&g.term, &t));
                    }
                    r.changed()
                })
                .inner;
            if changed {
                st.values.insert(n.clone(), x);
            }
        }
        let mut sc = st.values.clone();
        sc.insert("pi".into(), std::f64::consts::PI);
        let v = bionet_analysis::eval(&expr, &sc).ok().filter(|v| v.is_finite());
        ui.horizontal(|ui| {
            super::math::math_ui(ui, &format!("{} =", te.lhs), 15.0, t.text);
            ui.label(theme::b(v.map(|x| super::widgets::explorer::fmt_num(x, None)).unwrap_or_else(|| "\u{2014}".into())));
        });
        if let Some((first, _)) = te.vars.first() {
            let x0 = st.values[first];
            let span = (x0.abs() * 2.0).max(2.0);
            let pts: Vec<(f64, f64)> = (0..=100)
                .map(|k| {
                    let x = x0 - span + 2.0 * span * k as f64 / 100.0;
                    let mut s2 = sc.clone();
                    s2.insert(first.clone(), x);
                    (x, bionet_analysis::eval(&expr, &s2).unwrap_or(f64::NAN))
                })
                .collect();
            MiniPlot { series: vec![Series { label: String::new(), points: pts, style: Style::Line, color: None }], x_label: te.vars.first().map_or_else(|| first.clone(), |(_, tex)| super::math::pretty(tex)), y_label: String::new(), y_range: None, x_range: None, marker_x: Some(x0) }.ui(ui, 140.0);
        }
    });
}

/// The Explain card of a reader equation: the symbols with their meaning (glossary) and, when the lesson has one,
/// its explorer widget for live numbers.
pub fn symbols_card(ui: &mut Ui, tex: &str, glossary: &super::data::Glossary) -> usize {
    let t = theme::tokens(ui.ctx());
    let syms = symbols_in(tex, glossary);
    widgets::card_accent(ui, t.info, |ui| {
        ui.label(theme::overline("EXPLAIN", &t).color(t.info));
        ui.add(egui::Label::new(theme::muted(super::math::pretty(tex), &t)).wrap()).on_hover_text(super::math::spoken(tex));
        if syms.is_empty() {
            ui.label(theme::muted("This equation has no live sliders yet.", &t));
        }
        for g in &syms {
            ui.horizontal_wrapped(|ui| {
                if let Some(s) = &g.symbol {
                    super::math::math_ui(ui, s, 14.0, t.text);
                }
                ui.label(theme::b(&g.term));
                if let Some(u) = &g.unit {
                    ui.label(theme::muted(format!("({u})"), &t));
                }
                ui.add(egui::Label::new(theme::muted(&g.short, &t)).wrap());
            });
        }
    });
    syms.len()
}

/// Glossary entries whose `symbol` occurs in `tex`.
pub fn symbols_in<'a>(tex: &str, glossary: &'a super::data::Glossary) -> Vec<&'a super::data::GlossaryEntry> {
    let compact: String = tex.chars().filter(|c| !c.is_whitespace()).collect();
    glossary
        .terms
        .iter()
        .filter(|g| {
            g.symbol.as_ref().is_some_and(|s| {
                let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
                !s.is_empty() && (s.len() > 1 || s.chars().all(|c| c.is_alphabetic())) && contains_symbol(&compact, &s)
            })
        })
        .collect()
}

fn contains_symbol(tex: &str, sym: &str) -> bool {
    let mut from = 0;
    while let Some(i) = tex[from..].find(sym) {
        let at = from + i;
        let end = at + sym.len();
        let before_ok = at == 0 || !tex[..at].ends_with(|c: char| c.is_alphanumeric()) || sym.starts_with('\\');
        let single_upper = sym.len() == 1 && sym.chars().all(|c| c.is_ascii_uppercase());
        let after_ok = end >= tex.len() || !tex[end..].starts_with(|c: char| c.is_alphabetic()) || sym.ends_with('}') || (single_upper && tex[end..].starts_with(|c: char| c.is_ascii_uppercase()));
        if before_ok && after_ok {
            return true;
        }
        from = end;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lif_ode_vars_and_value() {
        let (cat, _) = crate::library::load_catalog();
        let ir = cat.get("bionet.lif").unwrap();
        let ode = ir.odes.iter().find(|o| o.state == "v").unwrap();
        let vars = ode_vars(ir, ode, &BTreeMap::new(), &[("cell".into(), "i_e".into())], Some("cell"));
        assert_eq!(vars[0].name, "v", "the state comes first");
        let mut vals: BTreeMap<String, f64> = vars.iter().map(|v| (v.name.clone(), v.value)).collect();
        assert!(rhs_value(ode, &vals).is_some());
        if let Some(ie) = vars.iter().find(|v| v.name == "i_e") {
            assert_eq!(ie.bind, Some(("cell".into(), "i_e".into())));
            let a = rhs_value(ode, &vals).unwrap();
            vals.insert("i_e".into(), ie.value + 100.0);
            assert!(rhs_value(ode, &vals).unwrap() > a, "more current charges faster");
        }
    }

    #[test]
    fn tex_equations_become_expressions() {
        let te = tex_to_expr("x_2 = -1.25 x_1 + 0.875").unwrap();
        assert_eq!(te.vars.iter().map(|v| v.0.as_str()).collect::<Vec<_>>(), vec!["x_1"]);
        let e = super::super::expr::parse(&te.expr).unwrap();
        let v = bionet_analysis::eval(&e, &BTreeMap::from([("x_1".to_string(), 2.0)])).unwrap();
        assert!((v - (-1.625)).abs() < 1e-12);
        let te = tex_to_expr("T = \\tau \\ln\\frac{RI}{RI - V_{th}}").unwrap();
        let names: Vec<&str> = te.vars.iter().map(|v| v.0.as_str()).collect();
        assert_eq!(names, vec!["tau", "R", "I", "V_th"]);
        let e = super::super::expr::parse(&te.expr).unwrap();
        let sc = BTreeMap::from([("tau".to_string(), 20.0), ("R".to_string(), 0.08), ("I".to_string(), 300.0), ("V_th".to_string(), 15.0)]);
        let v = bionet_analysis::eval(&e, &sc).unwrap();
        assert!((v - 20.0 * (24.0f64 / 9.0).ln()).abs() < 1e-9, "{v}");
        assert!(tex_to_expr("M = \\begin{bmatrix} a \\end{bmatrix}").is_none());
        assert!(tex_to_expr("no equals sign").is_none());
    }

    #[test]
    fn symbols_found() {
        let g = super::super::data::Glossary {
            schema: 1,
            terms: vec![
                super::super::data::GlossaryEntry { term: "time constant".into(), symbol: Some("\\tau".into()), short: "s".into(), ..Default::default() },
                super::super::data::GlossaryEntry { term: "resistance".into(), symbol: Some("R".into()), short: "s".into(), ..Default::default() },
                super::super::data::GlossaryEntry { term: "rate".into(), symbol: Some("r".into()), short: "s".into(), ..Default::default() },
            ],
        };
        let s: Vec<&str> = symbols_in("T = \\tau \\ln\\frac{RI}{RI - V}", &g).iter().map(|e| e.term.as_str()).collect();
        assert_eq!(s, vec!["time constant", "resistance"]);
    }
}
