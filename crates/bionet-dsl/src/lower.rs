//! ComponentAst -> ComponentIr: symbol table, statement checks, value checks, warnings.
use crate::ast::*;
use crate::diag::{Code, Diagnostic};
use crate::dims::{synth_cond, synth_expr, unknown_unit, Ctx, Sym, SymKind};
use crate::format_dim;
use crate::span::Span;
use crate::units::{ddiv, dmul, scale_of, term, Scale};
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use std::collections::{HashMap, HashSet};

const STATUSES: [&str; 3] = ["established biology", "useful abstraction", "engineering trick"];

fn valid_id(s: &str) -> bool {
    let segs: Vec<&str> = s.split('.').collect();
    segs.len() >= 2
        && segs.iter().all(|g| {
            let mut ch = g.chars();
            matches!(ch.next(), Some('a'..='z')) && ch.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_'))
        })
}

fn valid_version(s: &str) -> bool {
    let segs: Vec<&str> = s.split('.').collect();
    segs.len() == 3 && segs.iter().all(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit()))
}

fn bad_id(v: &str, span: Span) -> Diagnostic {
    Diagnostic::new(Code::BadId, span, format!("component id must be lowercase and dotted like \"bionet.lif\", got \"{v}\""))
}

/// Resolve a unit expression to (dim, scale); reports E0207 per unknown atom. None = poisoned.
fn resolve_unit(u: &UnitExpr, diags: &mut Vec<Diagnostic>) -> Option<(Dim, Scale)> {
    let mut dim = Dim::NONE;
    let mut scale = Scale::ONE;
    let mut ok = true;
    for a in &u.atoms {
        let base = if a.name.name == "1" { Some((Dim::NONE, Scale::ONE)) } else { scale_of(&a.name.name) };
        let Some((d, s)) = base else {
            diags.push(unknown_unit(&a.name.name, a.name.span));
            ok = false;
            continue;
        };
        match term(d, s, a.exp).and_then(|(td, ts)| Some((dmul(dim, td)?, scale.mul(ts)))) {
            Some((nd, ns)) => {
                dim = nd;
                scale = ns;
            }
            None => {
                diags.push(Diagnostic::new(Code::DimOverflow, u.span, "dimension exponent overflow"));
                ok = false;
            }
        }
    }
    if ok {
        Some((dim, scale))
    } else {
        None
    }
}

fn describe(kind: SymKind) -> &'static str {
    match kind {
        SymKind::Param => "parameter",
        SymKind::State => "state",
        SymKind::InPort(_) => "input port",
        SymKind::OutPort(_) => "output port",
        SymKind::Builtin | SymKind::Instance => "builtin",
    }
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Neuron => "neuron",
        Kind::Synapse => "synapse",
        Kind::Input => "input",
        Kind::Plasticity => "plasticity",
        Kind::Adapter => "adapter",
        Kind::Instrument => "instrument",
    }
}

/// Resolve `id` as a state. Err = diagnostic already reported. Ok(None) = poisoned state dim.
fn state_target(cx: &mut Ctx, id: &Ident) -> Result<Option<Dim>, ()> {
    match cx.syms.get(&id.name).copied() {
        None => {
            cx.unknown_ident(&id.name, id.span);
            Err(())
        }
        Some(s) if s.kind == SymKind::State => Ok(s.dim),
        Some(s) => {
            cx.err(Code::NotAState, id.span, format!("'{}' is a {}, not a state", id.name, describe(s.kind)));
            Err(())
        }
    }
}

// ---- exact_linear admissibility: identical to codegen (plan 2.8) ----

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(c) if *c == 0.0)
}
fn is_one(e: &Expr) -> bool {
    matches!(e, Expr::Num(c) if *c == 1.0)
}
fn num(c: f64) -> Expr {
    if c == 0.0 {
        Expr::Num(0.0)
    } else {
        Expr::Num(c)
    }
}
fn bx(op: BinOp, x: Expr, y: Expr) -> Expr {
    Expr::Bin(op, Box::new(x), Box::new(y))
}
fn neg(x: Expr) -> Expr {
    match x {
        Expr::Num(c) => num(-c),
        Expr::Neg(y) => *y,
        x => Expr::Neg(Box::new(x)),
    }
}
fn add(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        return num(a + b);
    }
    if is_zero(&x) {
        return y;
    }
    if is_zero(&y) {
        return x;
    }
    bx(BinOp::Add, x, y)
}
fn sub(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        return num(a - b);
    }
    if is_zero(&y) {
        return x;
    }
    if is_zero(&x) {
        return neg(y);
    }
    bx(BinOp::Sub, x, y)
}
fn mul(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        return num(a * b);
    }
    if is_zero(&x) || is_zero(&y) {
        return Expr::Num(0.0);
    }
    if is_one(&x) {
        return y;
    }
    if is_one(&y) {
        return x;
    }
    bx(BinOp::Mul, x, y)
}
fn div(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        if *b != 0.0 {
            return num(a / b);
        }
    }
    if is_zero(&x) {
        return Expr::Num(0.0);
    }
    if is_one(&y) {
        return x;
    }
    bx(BinOp::Div, x, y)
}

fn cond_contains(c: &Cond, x: &str) -> bool {
    match c {
        Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => contains_var(a, x) || contains_var(b, x),
        Cond::And(a, b) | Cond::Or(a, b) => cond_contains(a, x) || cond_contains(b, x),
        Cond::Not(a) => cond_contains(a, x),
    }
}

fn contains_var(e: &Expr, x: &str) -> bool {
    match e {
        Expr::Num(_) => false,
        Expr::Var(n) => n == x,
        Expr::Neg(a) => contains_var(a, x),
        Expr::Bin(_, a, b) => contains_var(a, x) || contains_var(b, x),
        Expr::Call(_, args) => args.iter().any(|a| contains_var(a, x)),
        Expr::If(c, a, b) => cond_contains(c, x) || contains_var(a, x) || contains_var(b, x),
    }
}

/// `e == a*x + b` structurally, or None when not affine in `x`.
fn lin(e: &Expr, x: &str) -> Option<(Expr, Expr)> {
    Some(match e {
        Expr::Num(c) => (Expr::Num(0.0), num(*c)),
        Expr::Var(n) if n == x => (Expr::Num(1.0), Expr::Num(0.0)),
        Expr::Var(n) => (Expr::Num(0.0), Expr::Var(n.clone())),
        Expr::Neg(u) => {
            let (a, b) = lin(u, x)?;
            (neg(a), neg(b))
        }
        Expr::Bin(op, u, v) => match op {
            BinOp::Add => {
                let ((au, bu), (av, bv)) = (lin(u, x)?, lin(v, x)?);
                (add(au, av), add(bu, bv))
            }
            BinOp::Sub => {
                let ((au, bu), (av, bv)) = (lin(u, x)?, lin(v, x)?);
                (sub(au, av), sub(bu, bv))
            }
            BinOp::Mul => {
                let ((au, bu), (av, bv)) = (lin(u, x)?, lin(v, x)?);
                if is_zero(&au) {
                    (mul(bu.clone(), av), mul(bu, bv))
                } else if is_zero(&av) {
                    (mul(au, bv.clone()), mul(bu, bv))
                } else {
                    return None;
                }
            }
            BinOp::Div => {
                if contains_var(v, x) {
                    return None;
                }
                let (au, bu) = lin(u, x)?;
                ((div(au, (**v).clone())), div(bu, (**v).clone()))
            }
            BinOp::Pow => {
                if contains_var(u, x) || contains_var(v, x) {
                    return None;
                }
                (Expr::Num(0.0), e.clone())
            }
        },
        Expr::Call(_, args) => {
            if args.iter().any(|a| contains_var(a, x)) {
                return None;
            }
            (Expr::Num(0.0), e.clone())
        }
        Expr::If(c, u, v) => {
            if cond_contains(c, x) || contains_var(u, x) || contains_var(v, x) {
                return None;
            }
            (Expr::Num(0.0), e.clone())
        }
    })
}

fn cond_vars<'a>(c: &'a Cond, out: &mut Vec<&'a str>) {
    match c {
        Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
            expr_vars(a, out);
            expr_vars(b, out);
        }
        Cond::And(a, b) | Cond::Or(a, b) => {
            cond_vars(a, out);
            cond_vars(b, out);
        }
        Cond::Not(a) => cond_vars(a, out),
    }
}

fn expr_vars<'a>(e: &'a Expr, out: &mut Vec<&'a str>) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(n) => out.push(n.as_str()),
        Expr::Neg(a) => expr_vars(a, out),
        Expr::Bin(_, a, b) => {
            expr_vars(a, out);
            expr_vars(b, out);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| expr_vars(a, out)),
        Expr::If(c, a, b) => {
            cond_vars(c, out);
            expr_vars(a, out);
            expr_vars(b, out);
        }
    }
}

const LINEAR_HELP: &str = "exact_linear needs d(x)/dt = a*x + b where a and b use only parameters, inputs, dt and literals";

/// Verdict for `d(x)/dt = rhs` under `solver exact_linear`: Some((message, help)) when rejected.
fn exact_linear_verdict(rhs: &Expr, x: &str, cx: &Ctx) -> Option<(String, Option<&'static str>)> {
    let Some((a, b)) = lin(rhs, x) else {
        return Some((format!("solver exact_linear needs d({x})/dt to be affine in {x}"), None));
    };
    let mut vars = Vec::new();
    expr_vars(&a, &mut vars);
    expr_vars(&b, &mut vars);
    let state = vars
        .iter()
        .filter(|n| cx.syms.get(**n).is_some_and(|s| s.kind == SymKind::State))
        .min()
        .copied();
    if let Some(y) = state {
        return Some((
            format!("solver exact_linear: the coefficients of d({x})/dt depend on state '{y}'"),
            Some(LINEAR_HELP),
        ));
    }
    if vars.contains(&"t") {
        return Some((
            format!("solver exact_linear: the coefficients of d({x})/dt depend on time 't'"),
            Some(LINEAR_HELP),
        ));
    }
    None
}

/// CONTRACT A4 shape of a plasticity component (one instance per synapse): a state `w`, no spike
/// ports, at most one non-spike output port. In ports are post-neuron state reads bound by name.
fn plasticity_shape(ast: &ComponentAst, cx: &mut Ctx) {
    if !ast.states.iter().any(|s| s.name.name == "w") {
        cx.diags.push(
            Diagnostic::new(Code::PlasticityShape, ast.name.span, "plasticity component needs a state 'w' (the per-synapse weight)")
                .with_help("declare e.g. state w : nS = w0 \"Synaptic weight.\" with param w0 receiving the projection weight"),
        );
    }
    for p in ast.ports.iter().filter(|p| p.ty == PortType::Spikes) {
        cx.diags.push(
            Diagnostic::new(Code::PlasticityShape, p.name.span, format!("plasticity component cannot have spike port '{}'", p.name.name))
                .with_help("pre and post spikes arrive through 'on pre' and 'on post'"),
        );
    }
    let outs: Vec<&PortAst> = ast.ports.iter().filter(|p| p.dir == PortDir::Out && p.ty != PortType::Spikes).collect();
    for p in outs.iter().skip(1) {
        cx.diags.push(
            Diagnostic::new(Code::PlasticityShape, p.name.span, "plasticity component has more than one output port")
                .with_help("the single output port is summed into the post population's input port of the same name"),
        );
    }
}

fn convert_float(cx: &mut Ctx, v: f64, span: Span) -> f64 {
    if v.is_finite() {
        v
    } else {
        cx.err(Code::NonFinite, span, "number is too large");
        0.0
    }
}

pub(crate) fn lower(_src: &str, ast: &ComponentAst) -> (ComponentIr, Vec<Diagnostic>) {
    let mut cx = Ctx {
        syms: HashMap::new(),
        order: Vec::new(),
        used: HashSet::new(),
        diags: Vec::new(),
        init_state: None,
    };
    let name_span = ast.name.span;

    // ---- required items and simple value checks ----
    let missing = |cx: &mut Ctx, present: bool, field: &str| {
        if !present {
            cx.err(Code::MissingField, name_span, format!("missing required field '{field}'"));
        }
    };
    missing(&mut cx, ast.id.is_some(), "id");
    missing(&mut cx, ast.version.is_some(), "version");
    missing(&mut cx, ast.rung.is_some(), "rung");
    missing(&mut cx, ast.solver.is_some(), "solver");
    missing(&mut cx, ast.max_dt.is_some(), "max_dt");

    let id = match &ast.id {
        Some((s, sp)) => {
            if !valid_id(s) {
                cx.diags.push(bad_id(s, *sp));
            }
            s.clone()
        }
        None => String::new(),
    };
    let version = match &ast.version {
        Some((s, sp)) => {
            if !valid_version(s) {
                cx.err(Code::BadVersion, *sp, format!("version must look like MAJOR.MINOR.PATCH, got \"{s}\""));
            }
            s.clone()
        }
        None => String::new(),
    };
    let rung = match &ast.rung {
        Some((v, sp)) => {
            if v.fract() == 0.0 && (0.0..=255.0).contains(v) {
                *v as u8
            } else {
                cx.err(Code::BadRung, *sp, format!("rung must be an integer between 0 and 255, got {v}"));
                0
            }
        }
        None => 0,
    };
    let max_dt_ms = match &ast.max_dt {
        Some((v, sp, unit)) => {
            let mut d = Vec::new();
            let r = resolve_unit(unit, &mut d);
            cx.diags.extend(d);
            match r {
                Some((dim, scale)) => {
                    if dim != Dim::TIME {
                        cx.err(
                            Code::ExpectedDim,
                            unit.span,
                            format!("max_dt must have dimension time [ms], got {}", format_dim(dim)),
                        );
                        0.0
                    } else {
                        let scaled = scale.apply(*v);
                        if !scaled.is_finite() {
                            convert_float(&mut cx, scaled, *sp)
                        } else if scaled <= 0.0 {
                            cx.err(Code::BadMaxDt, *sp, format!("max_dt must be positive, got {v}"));
                            0.0
                        } else {
                            scaled
                        }
                    }
                }
                None => 0.0,
            }
        }
        None => 0.0,
    };

    // ---- unit resolution for params and states ----
    let mut tmp = Vec::new();
    let param_units: Vec<Option<(Dim, Scale)>> = ast.params.iter().map(|p| resolve_unit(&p.unit, &mut tmp)).collect();
    let state_units: Vec<Option<(Dim, Scale)>> = ast.states.iter().map(|s| resolve_unit(&s.unit, &mut tmp)).collect();
    cx.diags.extend(tmp);

    // ---- symbol table, true source order across kinds ----
    enum Decl<'a> {
        Param(usize, &'a ParamAst),
        State(usize, &'a StateAst),
        Port(&'a PortAst),
    }
    let mut decls: Vec<(usize, Decl)> = Vec::new();
    for (i, p) in ast.params.iter().enumerate() {
        decls.push((p.name.span.start, Decl::Param(i, p)));
    }
    for (i, s) in ast.states.iter().enumerate() {
        decls.push((s.name.span.start, Decl::State(i, s)));
    }
    for p in &ast.ports {
        decls.push((p.name.span.start, Decl::Port(p)));
    }
    decls.sort_by_key(|d| d.0);
    // Output-port binding: a non-Spikes `out` port may share its name with a state (plan 3.9).
    let mut bound_out: HashSet<String> = HashSet::new();
    let mut first_line: HashMap<String, u32> = HashMap::new();
    let bindable = |k: SymKind| matches!(k, SymKind::OutPort(t) if t != PortType::Spikes);
    for (_, d) in &decls {
        let (name, sym) = match d {
            Decl::Param(i, p) => (&p.name, Sym { kind: SymKind::Param, dim: param_units[*i].map(|u| u.0), span: p.name.span }),
            Decl::State(i, s) => (&s.name, Sym { kind: SymKind::State, dim: state_units[*i].map(|u| u.0), span: s.name.span }),
            Decl::Port(p) => {
                let kind = match p.dir {
                    PortDir::In => SymKind::InPort(p.ty),
                    PortDir::Out => SymKind::OutPort(p.ty),
                };
                (&p.name, Sym { kind, dim: Some(p.ty.dim()), span: p.name.span })
            }
        };
        if let Some(existing) = cx.syms.get(&name.name).copied() {
            let is_new_state = sym.kind == SymKind::State;
            let pair = !bound_out.contains(&name.name)
                && ((existing.kind == SymKind::State && bindable(sym.kind)) || (bindable(existing.kind) && is_new_state));
            if pair {
                let (port_ty, port_span, port_dim, state_dim, state_span) = if is_new_state {
                    let t = match existing.kind {
                        SymKind::OutPort(t) => t,
                        _ => PortType::Spikes,
                    };
                    (t, existing.span, existing.dim, sym.dim, sym.span)
                } else {
                    let t = match sym.kind {
                        SymKind::OutPort(t) => t,
                        _ => PortType::Spikes,
                    };
                    (t, sym.span, sym.dim, existing.dim, existing.span)
                };
                if let (Some(pd), Some(sd)) = (port_dim, state_dim) {
                    if pd != sd {
                        cx.diags.push(
                            Diagnostic::new(
                                Code::PortStateDimMismatch,
                                port_span,
                                format!(
                                    "output port '{}' of type {:?} has dimension {}, but state '{}' has dimension {}",
                                    name.name,
                                    port_ty,
                                    format_dim(pd),
                                    name.name,
                                    format_dim(sd)
                                ),
                            )
                            .with_help("an output port is bound to the state of the same name and must have its dimension"),
                        );
                    }
                }
                cx.syms.insert(name.name.clone(), Sym { kind: SymKind::State, dim: state_dim, span: state_span });
                bound_out.insert(name.name.clone());
            } else {
                let line = first_line.get(&name.name).copied().unwrap_or(existing.span.line);
                cx.diags.push(
                    Diagnostic::new(Code::DuplicateName, name.span, format!("duplicate name '{}'", name.name))
                        .with_help(format!("first declared at line {line}")),
                );
            }
        } else {
            first_line.insert(name.name.clone(), sym.span.line);
            cx.syms.insert(name.name.clone(), sym);
            cx.order.push(name.name.clone());
        }
    }
    for b in ["t", "dt"] {
        cx.syms.insert(b.to_string(), Sym { kind: SymKind::Builtin, dim: Some(Dim::TIME), span: Span::default() });
        cx.order.push(b.to_string());
    }
    for b in crate::names::INSTANCE_VARS {
        cx.syms.insert(b.to_string(), Sym { kind: SymKind::Instance, dim: Some(Dim::NONE), span: Span::default() });
        cx.order.push(b.to_string());
    }

    // ---- params ----
    let mut params = Vec::new();
    for (i, p) in ast.params.iter().enumerate() {
        let scale = param_units[i].map(|u| u.1).unwrap_or(Scale::ONE);
        let dim = param_units[i].map(|u| u.0).unwrap_or(Dim::NONE);
        let default = convert_float(&mut cx, scale.apply(p.default.value), p.default.span);
        let (mut min, mut max) = (None, None);
        if let Some(r) = &p.range {
            if let Some(m) = &r.min {
                min = Some(convert_float(&mut cx, scale.apply(m.value), m.span));
            }
            if let Some(m) = &r.max {
                max = Some(convert_float(&mut cx, scale.apply(m.value), m.span));
            }
            let (a, b) = (r.min.as_ref().map(|x| x.value), r.max.as_ref().map(|x| x.value));
            let mut empty = false;
            if let (Some(a), Some(b)) = (a, b) {
                if a >= b {
                    cx.err(Code::BadRange, r.span, format!("empty range: min {a} is not less than max {b}"));
                    empty = true;
                }
            }
            if !empty {
                let d = p.default.value;
                let below = a.is_some_and(|a| d < a);
                let above = b.is_some_and(|b| d > b);
                if below || above {
                    let fa = a.map(|x| x.to_string()).unwrap_or_default();
                    let fb = b.map(|x| x.to_string()).unwrap_or_default();
                    cx.err(Code::DefaultOutOfRange, p.default.span, format!("default {d} is outside [{fa} .. {fb}]"));
                }
            }
        }
        params.push(ParamDecl {
            name: p.name.name.clone(),
            dim,
            unit_label: p.unit.label.clone(),
            default,
            min,
            max,
            live: p.live,
            doc: p.doc.clone(),
        });
    }

    // ---- states ----
    let mut states = Vec::new();
    for (i, s) in ast.states.iter().enumerate() {
        cx.init_state = Some(s.name.name.clone());
        let (init, dim) = synth_expr(&s.init, &mut cx);
        cx.init_state = None;
        let sdim = state_units[i].map(|u| u.0);
        if let (Some(r), Some(sd)) = (dim, sdim) {
            if r != sd {
                cx.err(
                    Code::AssignDim,
                    s.init.span,
                    format!(
                        "initial value of state '{}' has dimension {}, expected {}",
                        s.name.name,
                        format_dim(r),
                        format_dim(sd)
                    ),
                );
            }
        }
        states.push(StateDecl {
            name: s.name.name.clone(),
            dim: sdim.unwrap_or(Dim::NONE),
            unit_label: s.unit.label.clone(),
            init,
            doc: s.doc.clone(),
        });
    }

    // ---- ports ----
    let ports: Vec<PortDecl> =
        ast.ports.iter().map(|p| PortDecl { name: p.name.name.clone(), dir: p.dir, ty: p.ty }).collect();

    // ---- odes ----
    let mut odes: Vec<Ode> = Vec::new();
    let mut ode_spans: Vec<Span> = Vec::new();
    let mut ode_ok: Vec<bool> = Vec::new();
    if let Some((list, _)) = &ast.dynamics {
        let mut first_eq: HashMap<&str, Span> = HashMap::new();
        for o in list {
            let target = state_target(&mut cx, &o.target);
            let (rhs, rdim) = synth_expr(&o.rhs, &mut cx);
            let Ok(sdim) = target else { continue };
            if let Some(first) = first_eq.get(o.target.name.as_str()) {
                let help = format!("first equation at line {}", first.line);
                cx.diags.push(
                    Diagnostic::new(Code::DuplicateOde, o.target.span, format!("state '{}' already has an equation", o.target.name))
                        .with_help(help),
                );
                continue;
            }
            first_eq.insert(o.target.name.as_str(), o.target.span);
            if let (Some(sd), Some(r)) = (sdim, rdim) {
                match ddiv(sd, Dim::TIME) {
                    Some(e) => {
                        if e != r {
                            cx.err(
                                Code::OdeDim,
                                o.rhs.span,
                                format!(
                                    "d({s})/dt must have dimension {} (dim({s})/time), but the right-hand side has {}",
                                    format_dim(e),
                                    format_dim(r),
                                    s = o.target.name
                                ),
                            );
                        }
                    }
                    None => cx.err(Code::DimOverflow, o.target.span, "dimension exponent overflow"),
                }
            }
            odes.push(Ode { state: o.target.name.clone(), rhs });
            ode_spans.push(o.rhs.span);
            ode_ok.push(rdim.is_some());
        }
    }

    // ---- events ----
    let mut events = Vec::new();
    for ev in &ast.events {
        let trigger = match &ev.trigger {
            TriggerAst::When(c) => Trigger::When(synth_cond(c, &mut cx)),
            TriggerAst::Pre(sp) | TriggerAst::Post(sp) => {
                let pre = matches!(ev.trigger, TriggerAst::Pre(_));
                let word = if pre { "on pre" } else { "on post" };
                if !matches!(ast.kind, Kind::Synapse | Kind::Plasticity) {
                    cx.diags.push(
                        Diagnostic::new(
                            Code::NotAllowedForKind,
                            *sp,
                            format!("'{word}' is not allowed in a {} component", kind_name(ast.kind)),
                        )
                        .with_help("on pre/on post are only allowed in synapse and plasticity components"),
                    );
                }
                if pre {
                    Trigger::OnPre
                } else {
                    Trigger::OnPost
                }
            }
            TriggerAst::Spike(p) => {
                match cx.syms.get(&p.name).copied() {
                    None => cx.unknown_ident(&p.name, p.span),
                    Some(s) if s.kind == SymKind::InPort(PortType::Spikes) => {
                        cx.used.insert(p.name.clone());
                    }
                    Some(_) => cx.err(
                        Code::BadPortUse,
                        p.span,
                        format!("'{0}' is not an input spike port; 'on spike' needs 'port in {0} : Spikes'", p.name),
                    ),
                }
                Trigger::OnInputSpike(p.name.clone())
            }
        };
        let mut effects = Vec::new();
        for ef in &ev.effects {
            match ef {
                EffectAst::Assign { target, value } | EffectAst::AddTo { target, value } => {
                    let add = matches!(ef, EffectAst::AddTo { .. });
                    let t = state_target(&mut cx, target);
                    let (v, vd) = synth_expr(value, &mut cx);
                    if let (Ok(Some(sd)), Some(r)) = (t, vd) {
                        if sd != r {
                            let msg = if add {
                                format!(
                                    "cannot add {} to state '{}' of dimension {}",
                                    format_dim(r),
                                    target.name,
                                    format_dim(sd)
                                )
                            } else {
                                format!(
                                    "cannot assign {} to state '{}' of dimension {}",
                                    format_dim(r),
                                    target.name,
                                    format_dim(sd)
                                )
                            };
                            cx.err(Code::AssignDim, value.span, msg);
                        }
                    }
                    if add {
                        effects.push(Effect::AddTo { state: target.name.clone(), value: v });
                    } else {
                        effects.push(Effect::Assign { state: target.name.clone(), value: v });
                    }
                }
                EffectAst::Emit { port } => {
                    match cx.syms.get(&port.name).copied() {
                        None => cx.unknown_ident(&port.name, port.span),
                        Some(s) if s.kind == SymKind::OutPort(PortType::Spikes) => {}
                        Some(_) => cx.err(
                            Code::BadPortUse,
                            port.span,
                            format!("'{0}' is not an output spike port; emit needs 'port out {0} : Spikes'", port.name),
                        ),
                    }
                    effects.push(Effect::Emit { port: port.name.clone() });
                }
                EffectAst::Refractory { duration, kw } => {
                    if ast.kind != Kind::Neuron {
                        cx.diags.push(
                            Diagnostic::new(
                                Code::NotAllowedForKind,
                                *kw,
                                format!("'refractory' is not allowed in a {} component", kind_name(ast.kind)),
                            )
                            .with_help("refractory is only allowed in neuron components"),
                        );
                    }
                    let (d, dd) = synth_expr(duration, &mut cx);
                    if let Some(r) = dd {
                        if r != Dim::TIME {
                            cx.err(
                                Code::ExpectedDim,
                                duration.span,
                                format!("refractory duration must have dimension time [ms], got {}", format_dim(r)),
                            );
                        }
                    }
                    effects.push(Effect::Refractory { duration: d });
                }
            }
        }
        events.push(EventRule { trigger, effects });
    }

    // ---- exact_linear ----
    let solver = ast.solver.map(|s| s.0).unwrap_or(Solver::Euler);
    if solver == Solver::ExactLinear {
        for ((o, sp), ok) in odes.iter().zip(&ode_spans).zip(&ode_ok) {
            if !*ok {
                continue;
            }
            if let Some((msg, help)) = exact_linear_verdict(&o.rhs, &o.state, &cx) {
                let mut d = Diagnostic::new(Code::NotLinear, *sp, msg);
                if let Some(h) = help {
                    d = d.with_help(h);
                }
                cx.diags.push(d);
            }
        }
    }

    // ---- doc ----
    let mut didactic = Didactic::default();
    if let Some(doc) = &ast.doc {
        let mut seen: HashMap<&str, Span> = HashMap::new();
        for f in &doc.fields {
            let key = f.key.name.as_str();
            let once = matches!(key, "one" | "paragraph" | "derivation" | "grounding" | "status");
            if once {
                if let Some(first) = seen.get(key) {
                    cx.diags.push(
                        Diagnostic::new(Code::DuplicateField, f.key.span, format!("duplicate '{key}'"))
                            .with_help(format!("first given at line {}", first.line)),
                    );
                    continue;
                }
                seen.insert(key, f.key.span);
            }
            let t = f.text.clone();
            match key {
                "one" => didactic.one_sentence = t,
                "paragraph" => didactic.paragraph = t,
                "derivation" => didactic.derivation = t,
                "grounding" => didactic.grounding = t,
                "ref" => didactic.references.push(t),
                "simplifies" | "elaborates" => {
                    if !valid_id(&t) {
                        cx.diags.push(bad_id(&t, f.span));
                    }
                    if key == "simplifies" {
                        didactic.simplifies.push(t);
                    } else {
                        didactic.elaborates.push(t);
                    }
                }
                "misconception" => didactic.misconceptions.push(t),
                "experiment" => didactic.experiments.push(t),
                "status" => {
                    if !STATUSES.contains(&t.as_str()) {
                        cx.err(
                            Code::BadStatus,
                            f.span,
                            format!("status must be one of \"established biology\", \"useful abstraction\", \"engineering trick\"; got \"{t}\""),
                        );
                    }
                    didactic.status = t;
                }
                _ => {}
            }
        }
    }

    if ast.kind == Kind::Plasticity {
        plasticity_shape(ast, &mut cx);
    }

    // ---- warnings ----
    for p in &ast.params {
        if !cx.used.contains(&p.name.name) {
            cx.diags.push(Diagnostic::new(Code::UnusedParam, p.name.span, format!("parameter '{}' is never used", p.name.name)));
        }
    }
    for p in &ast.ports {
        match p.dir {
            PortDir::In => {
                if !cx.used.contains(&p.name.name) {
                    cx.diags.push(Diagnostic::new(
                        Code::UnusedInput,
                        p.name.span,
                        format!("input port '{}' is never used", p.name.name),
                    ));
                }
            }
            PortDir::Out => {
                if p.ty != PortType::Spikes && !bound_out.contains(&p.name.name) {
                    cx.diags.push(
                        Diagnostic::new(
                            Code::UnboundOutput,
                            p.name.span,
                            format!("output port '{}' of type {:?} is not bound to a state", p.name.name, p.ty),
                        )
                        .with_help(format!(
                            "declare a state named '{}' with dimension {}; code generation rejects unbound output ports",
                            p.name.name,
                            format_dim(p.ty.dim())
                        )),
                    );
                }
            }
        }
    }

    let ir = ComponentIr {
        id,
        name: ast.name.name.clone(),
        kind: ast.kind,
        version,
        rung,
        params,
        states,
        ports,
        odes,
        solver,
        max_dt_ms,
        events,
        differentiable: ast.differentiable.map(|d| d.0).unwrap_or(Differentiable::None),
        didactic,
    };
    (ir, cx.diags)
}
