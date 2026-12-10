//! Inspector: pure helpers (parameter edit outcome, drag speed, expression text) and the inspector UI.
use crate::catalog::Catalog;
use crate::colors;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, Kind};
use crate::ids::{PopId, ProjId, SelItem};
use crate::model::{NetworkModel, Population, Projection};
use crate::recording::SimHistory;
use crate::selection::Selection;
use bionet_core::ir::{BinOp, Cond, ComponentIr, Effect, EventRule, Expr, ParamDecl, PortDecl, Trigger};
use bionet_core::ports::PortDir;
use bionet_proto::{Command, Connectivity};
use egui::Ui;

#[derive(Clone, Debug)]
pub enum ProjEdit {
    Conn(Connectivity),
    /// Clamped to [0, 100] by the applier.
    Weight(f64),
    Delay(f64),
    Param(String, f64),
    /// The Excite | Inhibit | Learn switch.
    Kind(crate::palette::LinkKind),
}

/// Applies a link edit from Details or the link chip.
pub fn apply_proj_edit(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, edit: ProjEdit) {
    let Some(proj) = model.projs.get_mut(&j) else { return };
    match edit {
        ProjEdit::Conn(c) => proj.conn = c,
        ProjEdit::Weight(w) => proj.weight = w.clamp(0.0, 100.0),
        ProjEdit::Delay(d) => proj.delay_ms = d,
        ProjEdit::Kind(kind) => {
            crate::defaults::set_kind(model, catalog, j, kind);
        }
        ProjEdit::Param(name, v) => {
            let decl = catalog.get(&proj.synapse).and_then(|ir| ir.params.iter().find(|d| d.name == name));
            let v = decl.map_or(v, |d| v.clamp(d.min.unwrap_or(f64::MIN), d.max.unwrap_or(f64::MAX)));
            model.set_proj_param(j, &name, v);
        }
    }
}

#[derive(Clone, Debug)]
pub enum InspectorEdit {
    Select(SelItem),
    Rename(PopId, String),
    Size(PopId, u32),
    Param(PopId, String, f64),
    Proj(ProjId, ProjEdit),
    DeleteSelection,
    /// Lesson mode: (lesson population id, parameter name, value in internal units).
    LessonControl(String, String, f64),
    Flip,
    Docs(crate::docs_panel::DocsTarget),
    /// "Edit source" for this component id (WP-D).
    OpenSource(String),
}

/// Lesson lock: everything except the listed parameters is read-only.
#[derive(Clone, Debug, Default)]
pub struct InspectLock {
    /// (population, lesson population id, parameter name) the current step lets the learner change.
    pub changeable: Vec<(PopId, String, String)>,
    /// The selected link is one the student drew with the other kind: its kind switch stays open (R7, M1).
    pub kind_open: bool,
}

#[derive(Clone, Debug)]
pub enum ParamOutcome {
    SendLive(Box<Command>),
    MarkDirty,
}

/// Clamp to [min, max] when present; live and built -> SetParam; otherwise the model is only marked dirty
/// (live params are excluded from the structure hash, so the next Build carries the new value in `PopSpec.params`).
pub fn param_outcome(pop: PopId, decl: &ParamDecl, new_value: f64, built: bool) -> (f64, ParamOutcome) {
    let mut v = new_value;
    if let Some(lo) = decl.min {
        v = v.max(lo);
    }
    if let Some(hi) = decl.max {
        v = v.min(hi);
    }
    if decl.live && built {
        (v, ParamOutcome::SendLive(Box::new(Command::SetParam { pop: pop.engine_id(), name: decl.name.clone(), value: v })))
    } else {
        (v, ParamOutcome::MarkDirty)
    }
}

pub fn drag_speed(decl: &ParamDecl) -> f64 {
    match (decl.min, decl.max) {
        // a start or stop time may be up to hours away: drag it in steps a student can follow
        (Some(lo), Some(hi)) if decl.unit_label == "ms" && hi - lo > 1e5 => 5.0,
        (Some(lo), Some(hi)) => (hi - lo) / 200.0,
        _ => (decl.default.abs() * 0.01).max(0.01),
    }
}

/// Factor between the stored (internal) value and the displayed value: rates are stored per ms and shown in Hz.
pub fn display_scale(decl: &ParamDecl) -> f64 {
    if decl.unit_label == "Hz" {
        1000.0
    } else {
        1.0
    }
}

/// A random source's rate stored per ms (`rate` in "1/ms").
fn is_rate_per_ms(decl: &ParamDecl) -> bool {
    decl.name == "rate" && decl.unit_label == "1/ms"
}

/// Factor between the stored value and the value people see: like `display_scale`, and a rate stored per ms is
/// shown in Hz (B10: 0.01 per ms is 10 Hz). Izhikevich's `a`/`b` (also 1/ms) are not rates and stay as they are.
pub fn ui_scale(decl: &ParamDecl) -> f64 {
    if is_rate_per_ms(decl) {
        1000.0
    } else {
        display_scale(decl)
    }
}

/// The unit people see next to a parameter (see `ui_scale`).
pub fn ui_unit(decl: &ParamDecl) -> String {
    if is_rate_per_ms(decl) {
        "Hz".to_string()
    } else {
        decl.unit_label.clone()
    }
}

/// True when a component has both instant and restart-only parameters; only then do the chips carry information (B8).
pub fn has_mixed_liveness(params: &[ParamDecl]) -> bool {
    params.iter().any(|p| p.live) && params.iter().any(|p| !p.live)
}

const INSTANT_TIP: &str = "Takes effect immediately, even while the simulation runs.";
const RESTARTS_TIP: &str = "Requires a rebuild: the next Run, Step or Build restarts at 0 ms and clears recorded results.";

/// "1 neuron" / "100 neurons".
pub fn count_text(n: u32) -> String {
    if n == 1 {
        "1 neuron".to_string()
    } else {
        format!("{n} neurons")
    }
}

/// The line under a group's name: display name and size (B7, E C4).
pub fn pop_subtitle(ir: &ComponentIr, size: u32) -> String {
    format!("{} \u{b7} {}", crate::palette::display_name(&ir.name), count_text(size))
}

/// A port in plain words: "Input: current (i_syn)", "Output: spikes" (B7).
pub fn port_text(p: &PortDecl) -> String {
    let dir = if p.dir == PortDir::In { "Input" } else { "Output" };
    let words = crate::snap::port_type_words(p.ty);
    if p.name == words {
        format!("{dir}: {words}")
    } else {
        format!("{dir}: {words} ({})", p.name)
    }
}

/// The synapse parameters the link card lists: all but the one that is the link's Strength (B2).
pub fn link_grid_params<'a>(ir: &'a ComponentIr, s: &crate::links::Strength) -> Vec<&'a ParamDecl> {
    ir.params.iter().filter(|d| Some(d.name.as_str()) != s.param.as_deref()).collect()
}

/// What the Strength of a link of synapse `ir` does (B2).
pub fn strength_effect(ir: Option<&ComponentIr>, inh: bool, s: &crate::links::Strength) -> &'static str {
    let Some(ir) = ir else { return if inh { "inhibitory" } else { "excitatory" } };
    if crate::palette::is_electrode(&ir.name) {
        "the current it injects; negative pulls the voltage down"
    } else if ir.params.iter().any(|p| p.name == "e_rev") {
        if inh {
            "inhibitory (set by its reversal potential)"
        } else {
            "excitatory (set by its reversal potential)"
        }
    } else if ir.id.contains("_inh") {
        "always inhibits"
    } else if s.min < 0.0 {
        "positive excites, negative inhibits"
    } else {
        "excitatory"
    }
}

fn prec(e: &Expr) -> u8 {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => 1,
        Expr::Bin(BinOp::Mul | BinOp::Div, ..) => 2,
        Expr::Bin(BinOp::Pow, ..) => 3,
        Expr::Neg(_) => 4,
        _ => 5,
    }
}

fn paren(s: String, yes: bool) -> String {
    if yes {
        format!("({s})")
    } else {
        s
    }
}

pub fn expr_to_text(e: &Expr) -> String {
    match e {
        Expr::Num(f) => format!("{f}"),
        Expr::Var(v) => v.clone(),
        Expr::Neg(c) => format!("-{}", paren(expr_to_text(c), prec(c) < 4)),
        Expr::Bin(op, l, r) => {
            let p = prec(e);
            let (sep, right_strict) = match op {
                BinOp::Add => (" + ", false),
                BinOp::Sub => (" - ", true),
                BinOp::Mul => (" * ", false),
                BinOp::Div => (" / ", true),
                BinOp::Pow => ("^", true),
            };
            let ls = paren(expr_to_text(l), prec(l) < p);
            let rs = paren(expr_to_text(r), prec(r) < p || (prec(r) == p && right_strict));
            format!("{ls}{sep}{rs}")
        }
        Expr::Call(name, args) => format!("{name}({})", args.iter().map(expr_to_text).collect::<Vec<_>>().join(", ")),
        Expr::If(c, a, b) => format!("({} ? {} : {})", cond_to_text(c), expr_to_text(a), expr_to_text(b)),
    }
}

pub fn cond_to_text(c: &Cond) -> String {
    let cmp = |a: &Expr, op: &str, b: &Expr| format!("{} {op} {}", expr_to_text(a), expr_to_text(b));
    let logic = |a: &Cond, op: &str, b: &Cond| {
        let wrap = |x: &Cond| paren(cond_to_text(x), matches!(x, Cond::And(..) | Cond::Or(..)) && std::mem::discriminant(x) != std::mem::discriminant(c));
        format!("{}{op}{}", wrap(a), wrap(b))
    };
    match c {
        Cond::Lt(a, b) => cmp(a, "<", b),
        Cond::Le(a, b) => cmp(a, "<=", b),
        Cond::Gt(a, b) => cmp(a, ">", b),
        Cond::Ge(a, b) => cmp(a, ">=", b),
        Cond::And(a, b) => logic(a, " && ", b),
        Cond::Or(a, b) => logic(a, " || ", b),
        Cond::Not(x) => format!("!({})", cond_to_text(x)),
    }
}

pub fn effect_to_text(e: &Effect) -> String {
    match e {
        Effect::Assign { state, value } => format!("{state} = {}", expr_to_text(value)),
        Effect::AddTo { state, value } => format!("{state} += {}", expr_to_text(value)),
        Effect::Emit { port } => format!("emit {port}"),
        Effect::Refractory { duration } => format!("refractory {}", expr_to_text(duration)),
    }
}

pub fn rule_to_text(r: &EventRule) -> String {
    let trig = match &r.trigger {
        Trigger::When(c) => cond_to_text(c),
        Trigger::OnPre => "pre".to_string(),
        Trigger::OnPost => "post".to_string(),
        Trigger::OnInputSpike(p) => format!("spike on {p}"),
    };
    format!("on {trig}: {}", r.effects.iter().map(effect_to_text).collect::<Vec<_>>().join("; "))
}

/// Read-only data the inspector draws from.
pub struct InspectorCtx<'a> {
    pub catalog: &'a Catalog,
    pub model: &'a NetworkModel,
    pub selection: &'a Selection,
    pub history: &'a SimHistory,
    pub lock: Option<&'a InspectLock>,
    pub pop_colors: &'a std::collections::BTreeMap<PopId, egui::Color32>,
    /// The link kind switch offers Learn (the free bench, or a lesson that allows Learn links).
    pub offer_learn: bool,
}

fn conn_name(c: &Connectivity) -> &'static str {
    match c {
        Connectivity::AllToAll => "all-to-all",
        Connectivity::FixedProb(_) => "fixed probability",
        Connectivity::OneToOne => "one-to-one",
        Connectivity::FixedInDegree(_) => "fixed in-degree",
    }
}

/// `v` rounded to `digits` significant digits (half away from zero on the decimal string), trailing zeros trimmed.
pub fn format_sig(v: f64, digits: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if !v.is_finite() {
        return format!("{v}");
    }
    let neg = v < 0.0;
    let s = format!("{}", v.abs());
    let (ip, fp) = s.split_once('.').unwrap_or((&s, ""));
    let mut d: Vec<u8> = ip.bytes().chain(fp.bytes()).map(|b| b - b'0').collect();
    let mut p = ip.len();
    let first = d.iter().position(|x| *x != 0).unwrap_or(0);
    let keep = first + digits.max(1);
    if d.len() > keep {
        let up = d[keep] >= 5;
        d.truncate(keep);
        if up {
            let mut k = keep;
            loop {
                if k == 0 {
                    d.insert(0, 1);
                    p += 1;
                    d.truncate(keep);
                    break;
                }
                k -= 1;
                if d[k] == 9 {
                    d[k] = 0;
                } else {
                    d[k] += 1;
                    break;
                }
            }
        }
    }
    while d.len() < p {
        d.push(0);
    }
    let int: String = d[..p].iter().map(|x| (x + b'0') as char).collect();
    let frac: String = d[p..].iter().map(|x| (x + b'0') as char).collect::<String>().trim_end_matches('0').to_string();
    let int = if int.is_empty() { "0".to_string() } else { int };
    let body = if frac.is_empty() { int } else { format!("{int}.{frac}") };
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

/// "Neuron 1 → Neuron 2".
fn link_name(model: &NetworkModel, j: &Projection) -> String {
    let name = |id| model.pops.get(&id).map_or("?", |p| p.name.as_str());
    format!("{} \u{2192} {}", name(j.pre), name(j.post))
}

pub fn inspector_ui(ui: &mut Ui, cx: &InspectorCtx) -> Vec<InspectorEdit> {
    let mut edits = Vec::new();
    let sel = cx.selection;
    let selected = match (sel.single_pop(), sel.single_proj()) {
        (Some(id), _) => cx.model.pops.get(&id).map(|p| p.name.clone()),
        (_, Some(id)) => cx.model.projs.get(&id).map(|j| link_name(cx.model, j)),
        _ => None,
    };
    egui::ComboBox::from_id_salt("properties_object")
        .width((ui.available_width() - 8.0).max(80.0))
        .selected_text(selected.as_deref().unwrap_or(if sel.items.is_empty() { "Select an object..." } else { "Multiple objects" }))
        .show_ui(ui, |ui| {
            for p in cx.model.pops.values() {
                if ui.selectable_label(sel.single_pop() == Some(p.id), p.name.as_str()).clicked() {
                    edits.push(InspectorEdit::Select(SelItem::Pop(p.id)));
                }
            }
            for j in cx.model.projs.values() {
                if ui.selectable_label(sel.single_proj() == Some(j.id), link_name(cx.model, j)).clicked() {
                    edits.push(InspectorEdit::Select(SelItem::Proj(j.id)));
                }
            }
        });
    ui.separator();
    if let Some(pop) = sel.single_pop().and_then(|p| cx.model.pops.get(&p)) {
        pop_ui(ui, cx, pop, &mut edits);
    } else if let Some(proj) = sel.single_proj().and_then(|j| cx.model.projs.get(&j)) {
        proj_ui(ui, cx, proj, &mut edits);
    } else if sel.items.len() > 1 {
        ui.label(format!("{} groups, {} links selected", sel.pops().len(), sel.projs().len()));
        if widgets::button(ui, Kind::Danger, None, "Delete selected", cx.lock.is_none()).on_disabled_hover_text(LOCKED).clicked() {
            edits.push(InspectorEdit::DeleteSelection);
        }
    } else {
        crate::onboarding::nothing_selected_ui(ui);
    }
    edits
}

/// The 1-2 parameters that matter most for a part, with their plain names (Designer §7): (parameter, name, tooltip).
pub fn key_params(component_name: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    const PUSH: (&str, &str, &str) = ("i_e", "Push", "A steady current pushed into the neuron. Push harder and it fires sooner and more often.");
    const START: (&str, &str, &str) = ("t_start", "Starts at", "When this input switches on (ms from the start of the run).");
    const STOP: (&str, &str, &str) = ("t_stop", "Stops at", "When this input switches off (ms from the start of the run).");
    match component_name {
        "adaptive_lif" => &[PUSH, ("b_a", "Tiring per spike", "How much each spike tires the neuron: more makes it slow down sooner.")],
        "poisson" => &[("rate", "Rate", "How many spikes each cell sends per second, on average, at random moments."), START, STOP],
        "poisson_ref" => &[("rate", "Rate", "How many spikes each cell sends per second, on average, at random moments.")],
        "regular_input" => &[("rate", "Beat", "How many spikes per second, exactly evenly spaced."), START, STOP],
        "single_spike" => &[("t_spike", "When", "The moment of the one spike.")],
        _ => &[PUSH],
    }
}

/// The value editor of one group parameter (shown in its display unit), respecting the lesson lock.
fn param_value(ui: &mut Ui, cx: &InspectorCtx, pop: &Population, ir: &ComponentIr, decl: &ParamDecl, edits: &mut Vec<InspectorEdit>) {
    let scale = ui_scale(decl);
    let cur = cx.model.param(pop.id, &decl.name).unwrap_or(decl.default);
    ui.push_id(("param", pop.id.0, &decl.name), |ui| {
        let mut v = cur * scale;
        // an input that never switches off says so rather than "10000000 ms"
        let never = decl.name == "t_stop" && decl.max.is_some_and(|m| cur >= m);
        let dv = egui::DragValue::new(&mut v)
            .speed(drag_speed(decl) * scale)
            .range(decl.min.unwrap_or(f64::NEG_INFINITY) * scale..=decl.max.unwrap_or(f64::INFINITY) * scale)
            .custom_formatter(move |x, _| if never { "never".to_string() } else { format_sig(x, 4) })
            .suffix(if never { String::new() } else { format!(" {}", ui_unit(decl)) });
        let lesson_ctl = cx.lock.and_then(|l| l.changeable.iter().find(|(p, _, n)| *p == pop.id && *n == decl.name));
        let enabled = cx.lock.is_none() || lesson_ctl.is_some();
        let r = ui.add_enabled(enabled, dv).on_hover_text(format!("{} ({})\n{}\n{}", crate::docs_panel::param_label(&ir.id, decl), decl.name, decl.doc, if decl.live { INSTANT_TIP } else { RESTARTS_TIP })).on_disabled_hover_text(LOCKED);
        if r.changed() {
            match lesson_ctl {
                Some((_, lp, n)) => edits.push(InspectorEdit::LessonControl(lp.clone(), n.clone(), v / scale)),
                None => edits.push(InspectorEdit::Param(pop.id, decl.name.clone(), v / scale)),
            }
        }
    });
}

/// A plain name with its unit as quiet secondary text.
fn plain_label(ui: &mut Ui, name: &str, unit: &str, tip: &str) {
    let t = theme::tokens(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(theme::b(name)).on_hover_text(tip);
        if !unit.is_empty() {
            ui.label(theme::muted(unit, &t).size(12.0));
        }
    });
}

fn pop_ui(ui: &mut Ui, cx: &InspectorCtx, pop: &Population, edits: &mut Vec<InspectorEdit>) {
    let t = theme::tokens(ui.ctx());
    let ir = cx.catalog.get(&pop.component);
    ui.push_id(pop.id, |ui| {
        egui::Grid::new("identity").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label("Name");
            let mut name = pop.name.clone();
            let te = egui::TextEdit::singleline(&mut name).desired_width((ui.available_width() - 8.0).max(70.0));
            if ui.add(te).changed() {
                edits.push(InspectorEdit::Rename(pop.id, name));
            }
            ui.end_row();
            ui.label("Part");
            let sub = match ir {
                Some(ir) => crate::palette::short_label(&ir.name),
                None => format!("unknown component {}", pop.component),
            };
            ui.add(egui::Label::new(theme::muted(sub, &t)).wrap()).on_hover_text(ir.map(|ir| crate::palette::display_name(&ir.name)).unwrap_or_default());
            ui.end_row();
        });
    });
    let Some(ir) = ir else {
        ui.colored_label(t.danger, format!("unknown component {}", pop.component));
        return;
    };
    let locked = cx.lock.is_some();
    ui.add_space(theme::SP_M);
    ui.label(theme::muted("WHAT MATTERS", &t).size(12.0).strong());
    egui::Grid::new(("matters", pop.id.0)).num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
        for (name, label, tip) in key_params(&ir.name) {
            if let Some(decl) = ir.params.iter().find(|d| d.name == *name) {
                // the tiredness is a current, but "Tiring pA" reads as nonsense (Critic N11): the box keeps the unit
                plain_label(ui, label, &if *name == "b_a" { String::new() } else { ui_unit(decl) }, tip);
                param_value(ui, cx, pop, ir, decl, edits);
                ui.end_row();
            }
        }
        plain_label(ui, "How many", "cells", "How many cells this group has. One neuron is drawn as a cell, more as a group of dots.");
        let mut n = pop.size;
        if ui.add_enabled(!locked, egui::DragValue::new(&mut n).range(1..=100_000)).on_hover_text("Changing it restarts the run.").on_disabled_hover_text(LOCKED).changed() {
            edits.push(InspectorEdit::Size(pop.id, n));
        }
        ui.end_row();
    });
    ui.add_space(theme::SP_S);
    egui::CollapsingHeader::new("More settings").id_salt(("more", pop.id)).default_open(false).show(ui, |ui| more_pop_settings(ui, cx, pop, ir, edits));
    ui.add_space(theme::SP_M);
    if widgets::button(ui, Kind::Danger, None, "Delete", !locked).on_disabled_hover_text(LOCKED).clicked() {
        edits.push(InspectorEdit::DeleteSelection);
    }
}

/// Everything else about a group: all its parameters, activity, ports, appearance and equations.
fn more_pop_settings(ui: &mut Ui, cx: &InspectorCtx, pop: &Population, ir: &ComponentIr, edits: &mut Vec<InspectorEdit>) {
    let t = theme::tokens(ui.ctx());
    ui.label(theme::b("Parameters"));
    let mixed = has_mixed_liveness(&ir.params);
    if !ir.params.is_empty() && !mixed {
        let live = ir.params.iter().all(|p| p.live);
        ui.label(theme::muted(if live { "Changes apply immediately." } else { "Changes restart the next run." }, &t).size(12.0)).on_hover_text(if live { INSTANT_TIP } else { RESTARTS_TIP });
    }
    let label_width = (ui.available_width() * 0.43).max(70.0);
    egui::Grid::new(("params", pop.id.0)).num_columns(2).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
        for decl in &ir.params {
            ui.vertical(|ui| {
                ui.set_width(label_width);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(crate::docs_panel::param_label(&ir.id, decl)).on_hover_text(&decl.doc);
            });
            param_value(ui, cx, pop, ir, decl, edits);
            ui.end_row();
            if mixed || lock_badge(cx, pop.id, &decl.name) { ui.horizontal(|ui| {
                if lock_badge(cx, pop.id, &decl.name) {
                    widgets::chip(ui, None, "lesson", t.accent, t.accent_soft).on_hover_text("This lesson step lets you change it.");
                } else if mixed && decl.live {
                    widgets::chip(ui, None, "instant", t.success, t.success_soft).on_hover_text(INSTANT_TIP);
                } else if mixed {
                    widgets::chip(ui, None, "restarts", t.warning, t.warning_soft).on_hover_text(RESTARTS_TIP);
                }
            }); ui.label(""); ui.end_row(); }
        }
    });
    egui::CollapsingHeader::new("Activity and state").id_salt(("state", pop.id)).default_open(true).show(ui, |ui| {
    if let (Some(f), Some(state)) = (cx.selection.focus, ir.states.first()) {
        if f.pop == pop.id {
            match cx.history.traces.get(&f).and_then(|t| t.values.back()) {
                Some(v) => ui.label(theme::mono(format!("Neuron {}: {} = {:.1} {}", f.index + 1, state.name, v, state.unit_label))),
                None => ui.label(format!("Neuron {}: no samples yet. Press Run or Step.", f.index + 1)),
            };
        }
    }
    let counts = cx.history.recent_counts(100.0);
    let hz = counts.get(&pop.id).copied().unwrap_or(0) as f64 / (pop.size.max(1) as f64 * 0.1);
    ui.label(theme::mono(format!("rate {hz:.1} Hz (last 100 ms)")));
    });
    egui::CollapsingHeader::new("Ports").id_salt(("ports", pop.id)).show(ui, |ui| {
    for p in &ir.ports {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
            let col = colors::port_type_color(p.ty);
            if p.dir == PortDir::Out {
                ui.painter().circle_filled(rect.center(), 5.0, col);
            } else {
                ui.painter().circle_stroke(rect.center(), 4.0, egui::Stroke::new(2.0, col));
            }
            ui.label(port_text(p));
        });
    }
    });
    egui::CollapsingHeader::new("Appearance and source").id_salt(("appearance", pop.id)).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if widgets::button_small(ui, Kind::Secondary, Some(Icon::Flip), "Flip", true).on_hover_text("Swap the sides used by inputs and outputs.").clicked() {
                edits.push(InspectorEdit::Flip);
            }
            if cx.lock.is_none() && ui.button(if crate::editor::copy_blocked(ir) { "View source" } else { "Edit source" }).on_hover_text("Open in VS Code. Editable built-ins are copied to your own folder first.").clicked() {
                edits.push(InspectorEdit::OpenSource(pop.component.clone()));
            }
        });
    });
    egui::CollapsingHeader::new("Equations and model details").id_salt(("equations", pop.id)).show(ui, |ui| {
    ui.label(theme::muted(format!("Model status: {}", ir.didactic.status), &t)).on_hover_text(&ir.id);
    ui.label(&ir.didactic.one_sentence);
    egui::Frame::new().fill(t.bg_sunken).corner_radius(egui::CornerRadius::same(theme::R_MD)).inner_margin(egui::Margin::same(8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for ode in &ir.odes {
            ui.label(theme::mono(format!("d({})/dt = {}", ode.state, expr_to_text(&ode.rhs))).size(12.0));
        }
        for rule in &ir.events {
            ui.label(theme::mono(rule_to_text(rule)).size(12.0));
        }
    });
    });
    if ui.button("Component help").clicked() {
        edits.push(InspectorEdit::Docs(crate::docs_panel::DocsTarget::Component(ir.id.clone())));
    }
}

fn lock_badge(cx: &InspectorCtx, pop: PopId, name: &str) -> bool {
    cx.lock.is_some_and(|l| l.changeable.iter().any(|(p, _, n)| *p == pop && n == name))
}

const LOCKED: &str = "Locked during the lesson.";

fn proj_ui(ui: &mut Ui, cx: &InspectorCtx, proj: &Projection, edits: &mut Vec<InspectorEdit>) {
    let locked = cx.lock.is_some();
    let kind_open = cx.lock.is_none_or(|l| l.kind_open);
    let head = ui.add_enabled_ui(kind_open, |ui| proj_kind_ui(ui, cx, proj, edits)).response;
    let rest = ui.add_enabled_ui(!locked, |ui| proj_settings_ui(ui, cx, proj, edits)).response;
    if locked {
        rest.on_hover_text(LOCKED);
        if !kind_open {
            head.on_hover_text(LOCKED);
        }
    }
}

/// The link's name and its kind switch with what the kind does.
fn proj_kind_ui(ui: &mut Ui, cx: &InspectorCtx, proj: &Projection, edits: &mut Vec<InspectorEdit>) {
    let t = theme::tokens(ui.ctx());
    let nm = |id: PopId| cx.model.pops.get(&id).map(|p| p.name.clone()).unwrap_or_else(|| id.engine_id());
    ui.add(egui::Label::new(theme::b(format!("{} \u{2192} {}", nm(proj.pre), nm(proj.post)))).wrap());
    ui.add_space(theme::SP_M);
    ui.label(theme::muted("WHAT MATTERS", &t).size(12.0).strong());
    ui.horizontal(|ui| crate::coach::kind_switch(ui, cx.model, cx.catalog, proj.id, cx.offer_learn, edits));
    if crate::links::is_inhibitory(proj, cx.model) {
        ui.label(theme::muted("Inhibit is a brake: each spike makes the next cell less likely to fire.", &t).size(12.0));
    } else if crate::defaults::is_learn(cx.model, proj.id) {
        ui.label(theme::muted("A Learn link starts weak and grows when its spikes help the next cell fire.", &t).size(12.0));
    }
}

fn proj_settings_ui(ui: &mut Ui, cx: &InspectorCtx, proj: &Projection, edits: &mut Vec<InspectorEdit>) {
    let strength = crate::links::strength(cx.catalog, &proj.synapse);
    ui.horizontal(|ui| {
        plain_label(ui, "Strength", &strength.unit, "How strongly each spike on this link acts on the next cell (the link's weight).");
        let mut w = proj.weight;
        let speed = if strength.param.is_some() { ((strength.max - strength.min) / 2000.0).max(0.01) } else { 0.05 };
        let dv = egui::DragValue::new(&mut w).range(strength.min..=strength.max).speed(speed).custom_formatter(|x, _| format_sig(x, 4)).suffix(format!(" {}", strength.unit));
        if ui.add(dv).changed() {
            // a synapse with a weight parameter goes through it, so the range and unit are the synapse's own (B2)
            let edit = match &strength.param {
                Some(name) => ProjEdit::Param(name.clone(), w),
                None => ProjEdit::Weight(w),
            };
            edits.push(InspectorEdit::Proj(proj.id, edit));
        }
    });
    ui.add_space(theme::SP_S);
    egui::CollapsingHeader::new("More settings").id_salt(("more_link", proj.id)).default_open(false).show(ui, |ui| more_link_settings(ui, cx, proj, edits));
    ui.add_space(theme::SP_M);
    if widgets::button(ui, Kind::Danger, None, "Delete", true).clicked() {
        edits.push(InspectorEdit::DeleteSelection);
    }
}

/// Everything else about a link: its synapse, pattern, delay and the synapse's parameters (raw target voltage too).
fn more_link_settings(ui: &mut Ui, cx: &InspectorCtx, proj: &Projection, edits: &mut Vec<InspectorEdit>) {
    let t = theme::tokens(ui.ctx());
    let inh = crate::links::is_inhibitory(proj, cx.model);
    let syn_ir = cx.catalog.get(&proj.synapse);
    let strength = crate::links::strength(cx.catalog, &proj.synapse);
    let syn = syn_ir.map(|c| crate::palette::display_name(&c.name)).unwrap_or_else(|| proj.synapse.clone());
    ui.label(theme::muted(format!("{syn} \u{b7} {}", strength_effect(syn_ir, inh, &strength)), &t).size(12.0));
    egui::Grid::new(("connection", proj.id)).num_columns(2).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label("Pattern");
        let mut conn = proj.conn.clone();
        egui::ComboBox::from_id_salt(("conn", proj.id.0)).width(140.0).selected_text(conn_name(&conn)).show_ui(ui, |ui| {
            let opts = [Connectivity::AllToAll, Connectivity::FixedProb(0.1), Connectivity::OneToOne, Connectivity::FixedInDegree(10)];
            for o in opts {
                let same = std::mem::discriminant(&o) == std::mem::discriminant(&proj.conn);
                if ui.selectable_label(same, conn_name(&o)).clicked() && !same {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(o)));
                }
            }
        });
        ui.end_row();
        match &mut conn {
            Connectivity::FixedProb(p) => {
                ui.label("Probability");
                if ui.add(egui::DragValue::new(p).range(0.0..=1.0).speed(0.001)).changed() {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(conn.clone())));
                }
                ui.end_row();
            }
            Connectivity::FixedInDegree(k) => {
                ui.label("Inputs per neuron");
                if ui.add(egui::DragValue::new(k).range(1..=10_000)).changed() {
                    edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Conn(conn.clone())));
                }
                ui.end_row();
            }
            _ => {}
        }
    });
    ui.horizontal(|ui| {
        ui.label("Delay").on_hover_text("How long each spike takes to travel along the link.");
        let mut d = proj.delay_ms;
        if ui.add(egui::DragValue::new(&mut d).range(0.1..=100.0).speed(0.05).suffix(" ms")).changed() {
            edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Delay(d)));
        }
    });
    ui.label(theme::muted(RESTARTS_TIP, &t).size(12.0));
    if let Some(ir) = syn_ir {
        let shown = link_grid_params(ir, &strength);
        if !shown.is_empty() {
            ui.separator();
            ui.label(theme::b("Parameters"));
            let label_width = (ui.available_width() * 0.43).max(70.0);
            egui::Grid::new(("proj_params", proj.id.0)).num_columns(2).striped(true).spacing([10.0, 6.0]).show(ui, |ui| {
                for decl in shown {
                    let scale = ui_scale(decl);
                    let cur = cx.model.proj_param(proj.id, &decl.name).unwrap_or(decl.default);
                    ui.vertical(|ui| {
                        ui.set_width(label_width);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(crate::docs_panel::param_label(&ir.id, decl)).on_hover_text(&decl.doc);
                    });
                    ui.push_id(("proj_param", proj.id.0, &decl.name), |ui| {
                        let mut v = cur * scale;
                        let dv = egui::DragValue::new(&mut v).speed(drag_speed(decl) * scale).range(decl.min.unwrap_or(f64::NEG_INFINITY) * scale..=decl.max.unwrap_or(f64::INFINITY) * scale).custom_formatter(|x, _| format_sig(x, 4)).suffix(format!(" {}", ui_unit(decl)));
                        if ui.add(dv).on_hover_text(format!("{}\n{}", decl.name, decl.doc)).changed() {
                            edits.push(InspectorEdit::Proj(proj.id, ProjEdit::Param(decl.name.clone(), v / scale)));
                        }
                    });
                    ui.end_row();
                }
            });
        }
        if ir.params.iter().any(|p| p.name == "e_rev") {
            ui.label(theme::muted("Inhibitory when the reversal potential (e_rev) is below the firing threshold (v_th), for example \u{2212}80 mV.", &t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::builtin_components;
    use bionet_core::units::Dim;

    fn var(s: &str) -> Box<Expr> {
        Box::new(Expr::Var(s.into()))
    }
    fn decl(name: &str, default: f64, min: Option<f64>, max: Option<f64>, live: bool) -> ParamDecl {
        ParamDecl { name: name.into(), dim: Dim::NONE, unit_label: "".into(), default, min, max, live, doc: "".into() }
    }
    fn comp(id: &str) -> bionet_core::ir::ComponentIr {
        builtin_components().into_iter().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn format_sig_cases() {
        assert_eq!(format_sig(20.0, 4), "20");
        assert_eq!(format_sig(0.012345, 4), "0.01235");
        assert_eq!(format_sig(-59.9412, 4), "-59.94");
        assert_eq!(format_sig(250.0, 4), "250");
        assert_eq!(format_sig(1234.56, 4), "1235");
        assert_eq!(format_sig(0.0, 4), "0");
        assert_eq!(format_sig(9.9996, 4), "10");
    }

    #[test]
    fn expr_lif() {
        assert_eq!(expr_to_text(&comp("bionet.lif").odes[0].rhs), "(v_rest - v) / tau_m + (i_syn + i_e) / c_m");
    }

    #[test]
    fn expr_sub_right() {
        let e = Expr::Bin(BinOp::Sub, var("a"), Box::new(Expr::Bin(BinOp::Sub, var("b"), var("c"))));
        assert_eq!(expr_to_text(&e), "a - (b - c)");
    }

    #[test]
    fn expr_neg_div() {
        assert_eq!(expr_to_text(&comp("bionet.exp_cond").odes[0].rhs), "-g / tau_syn");
    }

    #[test]
    fn expr_call() {
        let e = Expr::Call("exp".into(), vec![Expr::Neg(var("x"))]);
        assert_eq!(expr_to_text(&e), "exp(-x)");
    }

    #[test]
    fn cond_ge() {
        let c = Cond::Ge(Expr::Var("v".into()), Expr::Var("v_th".into()));
        assert_eq!(cond_to_text(&c), "v >= v_th");
    }

    fn lif_decl(name: &str) -> ParamDecl {
        comp("bionet.lif").params.into_iter().find(|p| p.name == name).unwrap()
    }

    #[test]
    fn param_live_built() {
        let (v, o) = param_outcome(PopId(2), &lif_decl("tau_m"), 30.0, true);
        assert_eq!(v, 30.0);
        match o {
            ParamOutcome::SendLive(cmd) => match *cmd {
                Command::SetParam { pop, name, value } => assert_eq!((pop.as_str(), name.as_str(), value), ("p2", "tau_m", 30.0)),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn param_clamp() {
        let (v, _) = param_outcome(PopId(2), &lif_decl("tau_m"), 500.0, true);
        assert_eq!(v, 200.0);
    }

    #[test]
    fn param_recompile() {
        let mut d = lif_decl("c_m");
        d.live = false;
        let (_, o) = param_outcome(PopId(2), &d, 300.0, true);
        assert!(matches!(o, ParamOutcome::MarkDirty));
        assert!(comp("bionet.lif").params.iter().all(|p| p.live));
    }

    #[test]
    fn param_c_m_live() {
        let (_, o) = param_outcome(PopId(2), &lif_decl("c_m"), 300.0, true);
        match o {
            ParamOutcome::SendLive(cmd) => match *cmd {
                Command::SetParam { pop, name, value } => assert_eq!((pop.as_str(), name.as_str(), value), ("p2", "c_m", 300.0)),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn param_unbuilt() {
        let (_, o) = param_outcome(PopId(2), &lif_decl("tau_m"), 30.0, false);
        assert!(matches!(o, ParamOutcome::MarkDirty));
    }

    #[test]
    fn drag_speed_values() {
        assert!((drag_speed(&lif_decl("tau_m")) - 0.995).abs() < 1e-12);
        assert!((drag_speed(&decl("x", -50.0, None, None, true)) - 0.5).abs() < 1e-12);
    }

    fn lib() -> crate::catalog::Catalog {
        crate::library::load_catalog().0
    }

    /// R4c: Random spikes and Steady beat show when they start and stop under What matters, dragged in 5 ms steps.
    #[test]
    fn inputs_show_their_start_and_stop_times() {
        for name in ["poisson", "regular_input"] {
            let names: Vec<&str> = key_params(name).iter().map(|k| k.1).collect();
            assert_eq!(&names[1..], ["Starts at", "Stops at"], "{name}");
        }
        let stop = comp("bionet.poisson").params.into_iter().find(|p| p.name == "t_stop").unwrap();
        assert_eq!((stop.default, drag_speed(&stop)), (1e7, 5.0));
    }

    #[test]
    fn poisson_rate_shown_in_hz() {
        let p = comp("bionet.poisson").params.into_iter().find(|p| p.name == "rate").unwrap();
        assert_eq!((ui_scale(&p), ui_unit(&p).as_str()), (1000.0, "Hz"));
        assert_eq!(format_sig(p.default * ui_scale(&p), 4), "10");
        let c = lib();
        let a = c.get("bionet.izhikevich").unwrap().params.iter().find(|p| p.name == "a").unwrap().clone();
        assert_eq!((ui_scale(&a), ui_unit(&a).as_str()), (1.0, "1/ms"));
    }

    #[test]
    fn weight_unit_follows_synapse() {
        let c = lib();
        let s = crate::links::strength(&c, "bionet.exp_cond");
        assert_eq!((s.param.as_deref(), s.unit.as_str(), s.min, s.max), (None, "nS", 0.0, 100.0));
        let s = crate::links::strength(&c, "bionet.exp_curr");
        assert_eq!((s.param.as_deref(), s.unit.as_str()), (Some("w"), "pA"));
        assert!(s.min <= -100.0);
        assert!(crate::links::strength(&c, "bionet.delta_curr").unit.starts_with("pA"));
        let s = crate::links::strength(&c, "book.stim_step");
        assert_eq!((s.unit.as_str(), s.min, s.max), ("pA", -10000.0, 10000.0));
        assert_eq!(crate::links::strength(&c, "book.stdp_mult_alpha").param.as_deref(), Some("w0"));
    }

    #[test]
    fn weight_param_hidden_from_link_grid() {
        let c = lib();
        let ir = c.get("bionet.exp_curr").unwrap();
        let s = crate::links::strength(&c, &ir.id);
        let names: Vec<&str> = link_grid_params(ir, &s).iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["tau_syn"]);
    }

    #[test]
    fn chips_only_when_mixed() {
        assert!(!has_mixed_liveness(&comp("bionet.lif").params));
        assert!(has_mixed_liveness(&lib().get("bionet.cable_hh").unwrap().params));
    }

    #[test]
    fn strength_effect_words() {
        let c = lib();
        let e = |id: &str, inh: bool| strength_effect(c.get(id), inh, &crate::links::strength(&c, id));
        assert_eq!(e("bionet.exp_cond", false), "excitatory (set by its reversal potential)");
        assert_eq!(e("bionet.exp_cond", true), "inhibitory (set by its reversal potential)");
        assert_eq!(e("bionet.exp_curr", false), "positive excites, negative inhibits");
        assert_eq!(e("bionet.exp_curr_inh", true), "always inhibits");
        assert_eq!(e("book.stim_step", false), "the current it injects; negative pulls the voltage down");
    }

    #[test]
    fn subtitle_uses_display_name() {
        assert_eq!(pop_subtitle(&comp("bionet.lif"), 100), "Neuron (leaky integrate-and-fire) \u{b7} 100 neurons");
        assert_eq!(count_text(1), "1 neuron");
    }

    #[test]
    fn port_words() {
        let lif = comp("bionet.lif");
        let txt: Vec<String> = lif.ports.iter().map(port_text).collect();
        assert!(txt.contains(&"Input: current (i_syn)".to_string()), "{txt:?}");
        assert!(txt.contains(&"Output: spikes".to_string()), "{txt:?}");
    }
}
