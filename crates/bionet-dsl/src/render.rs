//! Text and LaTeX rendering of IR expressions, ODEs and events (the "show the equations" half).
//! IR stores internal-unit numbers only, so rendered literals carry no units.
use bionet_core::ir::{BinOp, ComponentIr, Cond, Effect, EventRule, Expr, Ode, Trigger};

fn num(x: f64) -> String {
    format!("{x}")
}

fn is_neg_num(x: f64) -> bool {
    x.is_sign_negative()
}

fn paren(s: String, yes: bool) -> String {
    if yes {
        format!("({s})")
    } else {
        s
    }
}

fn lparen(s: String, yes: bool) -> String {
    if yes {
        format!("\\left({s}\\right)")
    } else {
        s
    }
}

// ---------- text ----------

fn prec_text(e: &Expr) -> u8 {
    match e {
        Expr::If(..) => 0,
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => 1,
        Expr::Bin(BinOp::Mul | BinOp::Div, ..) => 2,
        Expr::Neg(_) => 3,
        Expr::Num(x) if is_neg_num(*x) => 3,
        Expr::Bin(BinOp::Pow, ..) => 4,
        Expr::Var(_) | Expr::Num(_) | Expr::Call(..) => 5,
    }
}

fn cprec(c: &Cond) -> u8 {
    match c {
        Cond::Or(..) => 1,
        Cond::And(..) => 2,
        Cond::Not(_) => 3,
        _ => 4,
    }
}

pub fn expr_text(e: &Expr) -> String {
    match e {
        Expr::Num(x) => num(*x),
        Expr::Var(n) => n.clone(),
        Expr::Neg(a) => format!("-{}", paren(expr_text(a), prec_text(a) <= 3)),
        Expr::Bin(op, l, r) => {
            let (ls, rs) = (expr_text(l), expr_text(r));
            match op {
                BinOp::Add => format!("{} + {}", paren(ls, prec_text(l) < 1), paren(rs, prec_text(r) <= 1)),
                BinOp::Sub => format!("{} - {}", paren(ls, prec_text(l) < 1), paren(rs, prec_text(r) <= 1)),
                BinOp::Mul => format!("{} * {}", paren(ls, prec_text(l) < 2), paren(rs, prec_text(r) <= 2)),
                BinOp::Div => format!("{} / {}", paren(ls, prec_text(l) < 2), paren(rs, prec_text(r) <= 2)),
                BinOp::Pow => format!("{}^{}", paren(ls, prec_text(l) < 5), paren(rs, prec_text(r) < 3)),
            }
        }
        Expr::Call(f, args) => format!("{f}({})", args.iter().map(expr_text).collect::<Vec<_>>().join(", ")),
        Expr::If(c, a, b) => format!("if {} then {} else {}", cond_text(c), expr_text(a), expr_text(b)),
    }
}

fn cmp_text(op: &str, l: &Expr, r: &Expr) -> String {
    format!("{} {op} {}", paren(expr_text(l), prec_text(l) < 1), paren(expr_text(r), prec_text(r) < 1))
}

pub fn cond_text(c: &Cond) -> String {
    match c {
        Cond::Lt(l, r) => cmp_text("<", l, r),
        Cond::Le(l, r) => cmp_text("<=", l, r),
        Cond::Gt(l, r) => cmp_text(">", l, r),
        Cond::Ge(l, r) => cmp_text(">=", l, r),
        Cond::And(l, r) => format!("{} and {}", paren(cond_text(l), cprec(l) < 2), paren(cond_text(r), cprec(r) <= 2)),
        Cond::Or(l, r) => format!("{} or {}", paren(cond_text(l), cprec(l) < 1), paren(cond_text(r), cprec(r) <= 1)),
        Cond::Not(a) => format!("not {}", paren(cond_text(a), cprec(a) < 3)),
    }
}

pub fn ode_text(o: &Ode) -> String {
    format!("d({})/dt = {}", o.state, expr_text(&o.rhs))
}

pub fn effect_text(e: &Effect) -> String {
    match e {
        Effect::Assign { state, value } => format!("{state} = {}", expr_text(value)),
        Effect::AddTo { state, value } => format!("{state} += {}", expr_text(value)),
        Effect::Emit { port } => format!("emit {port}"),
        Effect::Refractory { duration } => format!("refractory {}", expr_text(duration)),
    }
}

pub fn trigger_text(t: &Trigger) -> String {
    match t {
        Trigger::When(c) => format!("when {}", cond_text(c)),
        Trigger::OnPre => "on pre".to_string(),
        Trigger::OnPost => "on post".to_string(),
        Trigger::OnInputSpike(p) => format!("on spike {p}"),
    }
}

pub fn event_text(r: &EventRule) -> String {
    let effects: Vec<String> = r.effects.iter().map(effect_text).collect();
    if effects.is_empty() {
        format!("{}:", trigger_text(&r.trigger))
    } else {
        format!("{}: {}", trigger_text(&r.trigger), effects.join("; "))
    }
}

// ---------- LaTeX ----------

const GREEK: &[&str] = &[
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi",
    "pi", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega", "Gamma", "Delta", "Theta", "Lambda", "Xi",
    "Pi", "Sigma", "Phi", "Psi", "Omega",
];

fn latex_part(p: &str) -> String {
    if GREEK.contains(&p) {
        format!("\\{p}")
    } else if p.chars().count() == 1 {
        p.to_string()
    } else {
        format!("\\mathrm{{{}}}", p.replace('_', "\\_"))
    }
}

pub fn var_latex(name: &str) -> String {
    if name == "t" {
        return "t".to_string();
    }
    if name == "dt" {
        return "\\Delta t".to_string();
    }
    if name == "idx" {
        return "\\mathrm{idx}".to_string();
    }
    if name == "pop_size" {
        return "N_{\\mathrm{pop}}".to_string();
    }
    let split = name.char_indices().find(|(i, c)| *i > 0 && *c == '_').map(|(i, _)| i);
    match split {
        Some(i) if i + 1 < name.len() => {
            format!("{}_{{{}}}", latex_part(&name[..i]), latex_part(&name[i + 1..]))
        }
        _ => latex_part(name),
    }
}

fn prec_latex(e: &Expr) -> u8 {
    match e {
        Expr::If(..) => 0,
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => 1,
        Expr::Bin(BinOp::Mul, ..) => 2,
        Expr::Neg(_) => 3,
        Expr::Num(x) if is_neg_num(*x) => 3,
        Expr::Bin(BinOp::Pow, ..) => 4,
        Expr::Bin(BinOp::Div, ..) | Expr::Var(_) | Expr::Num(_) | Expr::Call(..) => 5,
    }
}

fn pow_latex(l: &Expr, r: &Expr) -> String {
    let atomic = matches!(l, Expr::Var(_) | Expr::Call(..)) || matches!(l, Expr::Num(x) if !is_neg_num(*x));
    format!("{{{}}}^{{{}}}", lparen(expr_latex(l), !atomic), expr_latex(r))
}

pub fn expr_latex(e: &Expr) -> String {
    match e {
        Expr::Num(x) => num(*x),
        Expr::Var(n) => var_latex(n),
        Expr::Neg(a) => format!("-{}", lparen(expr_latex(a), prec_latex(a) <= 3)),
        Expr::Bin(op, l, r) => match op {
            BinOp::Add | BinOp::Sub => {
                let sym = if *op == BinOp::Add { "+" } else { "-" };
                let rp = matches!(prec_latex(r), 0 | 1 | 3);
                format!("{} {sym} {}", lparen(expr_latex(l), prec_latex(l) < 1), lparen(expr_latex(r), rp))
            }
            BinOp::Mul => format!(
                "{} \\cdot {}",
                lparen(expr_latex(l), prec_latex(l) < 2),
                lparen(expr_latex(r), prec_latex(r) <= 3)
            ),
            BinOp::Div => format!("\\frac{{{}}}{{{}}}", expr_latex(l), expr_latex(r)),
            BinOp::Pow => pow_latex(l, r),
        },
        Expr::Call(f, args) => {
            let a: Vec<String> = args.iter().map(expr_latex).collect();
            match (f.as_str(), args.len()) {
                ("exp", 1) => format!("\\exp\\left({}\\right)", a[0]),
                ("ln", 1) => format!("\\ln\\left({}\\right)", a[0]),
                ("tanh", 1) => format!("\\tanh\\left({}\\right)", a[0]),
                ("sqrt", 1) => format!("\\sqrt{{{}}}", a[0]),
                ("abs", 1) => format!("\\left|{}\\right|", a[0]),
                ("min", 2) => format!("\\min\\left({}, {}\\right)", a[0], a[1]),
                ("max", 2) => format!("\\max\\left({}, {}\\right)", a[0], a[1]),
                ("pow", 2) => pow_latex(&args[0], &args[1]),
                ("sigmoid", 1) => format!("\\sigma\\left({}\\right)", a[0]),
                ("heaviside", 1) => format!("\\Theta\\left({}\\right)", a[0]),
                ("clamp", 3) => format!("\\operatorname{{clamp}}\\left({}, {}, {}\\right)", a[0], a[1], a[2]),
                ("sin", 1) => format!("\\sin\\left({}\\right)", a[0]),
                ("cos", 1) => format!("\\cos\\left({}\\right)", a[0]),
                ("rand_uniform", 1) => format!("\\mathcal{{U}}_{{[0,1)}}\\left({}\\right)", a[0]),
                ("rand_normal", 1) => format!("\\mathcal{{N}}_{{(0,1)}}\\left({}\\right)", a[0]),
                ("rand_shared", 1) => format!("\\mathcal{{U}}^{{\\mathrm{{shared}}}}_{{[0,1)}}\\left({}\\right)", a[0]),
                _ => format!("\\operatorname{{{f}}}\\left({}\\right)", a.join(", ")),
            }
        }
        Expr::If(c, a, b) => format!(
            "\\begin{{cases}} {} & \\text{{if }} {} \\\\ {} & \\text{{otherwise}} \\end{{cases}}",
            expr_latex(a),
            cond_latex(c),
            expr_latex(b)
        ),
    }
}

fn cmp_latex(op: &str, l: &Expr, r: &Expr) -> String {
    format!("{} {op} {}", lparen(expr_latex(l), prec_latex(l) < 1), lparen(expr_latex(r), prec_latex(r) < 1))
}

pub fn cond_latex(c: &Cond) -> String {
    match c {
        Cond::Lt(l, r) => cmp_latex("<", l, r),
        Cond::Le(l, r) => cmp_latex("\\le", l, r),
        Cond::Gt(l, r) => cmp_latex(">", l, r),
        Cond::Ge(l, r) => cmp_latex("\\ge", l, r),
        Cond::And(l, r) => {
            format!("{} \\land {}", lparen(cond_latex(l), cprec(l) < 2), lparen(cond_latex(r), cprec(r) <= 2))
        }
        Cond::Or(l, r) => {
            format!("{} \\lor {}", lparen(cond_latex(l), cprec(l) < 1), lparen(cond_latex(r), cprec(r) <= 1))
        }
        Cond::Not(a) => format!("\\lnot {}", lparen(cond_latex(a), cprec(a) < 3)),
    }
}

pub fn ode_latex(o: &Ode) -> String {
    format!("\\frac{{\\mathrm{{d}}{0}}}{{\\mathrm{{d}}t}} = {1}", var_latex(&o.state), expr_latex(&o.rhs))
}

pub fn effect_latex(e: &Effect) -> String {
    match e {
        Effect::Assign { state, value } => format!("{} \\leftarrow {}", var_latex(state), expr_latex(value)),
        Effect::AddTo { state, value } => {
            let x = var_latex(state);
            let wrap = matches!(prec_latex(value), 0 | 1 | 3);
            format!("{x} \\leftarrow {x} + {}", lparen(expr_latex(value), wrap))
        }
        Effect::Emit { port } => format!("\\text{{emit}}\\ {}", var_latex(port)),
        Effect::Refractory { duration } => format!("\\text{{refractory}}\\ {}", expr_latex(duration)),
    }
}

pub fn trigger_latex(t: &Trigger) -> String {
    match t {
        Trigger::When(c) => format!("\\text{{when}}\\ {}", cond_latex(c)),
        Trigger::OnPre => "\\text{on pre}".to_string(),
        Trigger::OnPost => "\\text{on post}".to_string(),
        Trigger::OnInputSpike(p) => format!("\\text{{on spike}}\\ {}", var_latex(p)),
    }
}

pub fn event_latex(r: &EventRule) -> String {
    let effects: Vec<String> = r.effects.iter().map(effect_latex).collect();
    format!("{}:\\quad {}", trigger_latex(&r.trigger), effects.join(";\\ "))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Equations {
    pub text: Vec<String>,
    pub latex: Vec<String>,
}

/// One entry per ODE (source order), then one per event.
pub fn equations(ir: &ComponentIr) -> Equations {
    let mut text: Vec<String> = ir.odes.iter().map(ode_text).collect();
    let mut latex: Vec<String> = ir.odes.iter().map(ode_latex).collect();
    text.extend(ir.events.iter().map(event_text));
    latex.extend(ir.events.iter().map(event_latex));
    Equations { text, latex }
}
