//! Evaluator and symbolic derivative for IR expressions.
//!
//! Semantics are those of the Julia code generator (`bionet-codegen-julia`, `emit.rs` and the module
//! prelude): `heaviside(x) = x >= 0 ? 1 : 0`, `sigmoid(x) = 1/(1+exp(-x))`, `ln` is the natural log,
//! `clamp(x, lo, hi)` is Julia's `clamp`, `min`/`max` propagate NaN, and a power whose exponent is a
//! literal integer with |k| <= 16 is an integer power. Domain errors (`ln(-1)`, `sqrt(-1)`) give NaN
//! where Julia would throw. `sin` and `cos` (ruling D1) are supported; the counter-based `rand_*`
//! functions are not (they report `UnknownFunction`).
use bionet_core::ir::{BinOp, Cond, Expr};
use std::collections::{BTreeMap, HashMap};

/// Variable lookup for `eval`.
pub trait Scope {
    fn get(&self, name: &str) -> Option<f64>;
}

impl Scope for HashMap<String, f64> {
    fn get(&self, name: &str) -> Option<f64> {
        HashMap::get(self, name).copied()
    }
}

impl Scope for BTreeMap<String, f64> {
    fn get(&self, name: &str) -> Option<f64> {
        BTreeMap::get(self, name).copied()
    }
}

impl Scope for [(&str, f64)] {
    fn get(&self, name: &str) -> Option<f64> {
        self.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
    }
}

/// A scope backed by a closure.
pub struct FnScope<F: Fn(&str) -> Option<f64>>(pub F);

impl<F: Fn(&str) -> Option<f64>> Scope for FnScope<F> {
    fn get(&self, name: &str) -> Option<f64> {
        (self.0)(name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum EvalError {
    UnknownVar(String),
    UnknownFunction(String),
    Arity { name: String, expected: usize, got: usize },
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EvalError::UnknownVar(n) => write!(f, "unknown variable `{n}`"),
            EvalError::UnknownFunction(n) => write!(f, "unknown function `{n}`"),
            EvalError::Arity { name, expected, got } => write!(f, "`{name}` takes {expected} arguments, got {got}"),
        }
    }
}

impl std::error::Error for EvalError {}

/// Number of arguments of a whitelisted function, None if unknown.
pub fn arity(name: &str) -> Option<usize> {
    match name {
        "exp" | "ln" | "sqrt" | "abs" | "tanh" | "sigmoid" | "heaviside" | "sin" | "cos" => Some(1),
        "min" | "max" | "pow" => Some(2),
        "clamp" => Some(3),
        _ => None,
    }
}

/// The literal integral exponent codegen prints as an integer power, if any.
fn int_exponent(e: &Expr) -> Option<i32> {
    match e {
        Expr::Num(k) if k.fract() == 0.0 && k.abs() <= 16.0 => Some(*k as i32),
        _ => None,
    }
}

fn power(base: f64, exp_expr: &Expr, exp_val: f64) -> f64 {
    match int_exponent(exp_expr) {
        Some(k) => base.powi(k),
        None => base.powf(exp_val),
    }
}

fn jl_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b {
        a
    } else {
        b
    }
}

fn jl_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        a
    } else {
        b
    }
}

fn jl_clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x > hi {
        hi
    } else if x < lo {
        lo
    } else {
        x
    }
}

fn call(name: &str, args: &[Expr], s: &dyn Scope) -> Result<f64, EvalError> {
    let n = arity(name).ok_or_else(|| EvalError::UnknownFunction(name.to_string()))?;
    if args.len() != n {
        return Err(EvalError::Arity { name: name.to_string(), expected: n, got: args.len() });
    }
    let a = |i: usize| eval(&args[i], s);
    Ok(match name {
        "exp" => a(0)?.exp(),
        "ln" => a(0)?.ln(),
        "sqrt" => a(0)?.sqrt(),
        "abs" => a(0)?.abs(),
        "tanh" => a(0)?.tanh(),
        "sin" => a(0)?.sin(),
        "cos" => a(0)?.cos(),
        "sigmoid" => 1.0 / (1.0 + (-a(0)?).exp()),
        "heaviside" => {
            if a(0)? >= 0.0 {
                1.0
            } else {
                0.0
            }
        }
        "min" => jl_min(a(0)?, a(1)?),
        "max" => jl_max(a(0)?, a(1)?),
        "pow" => power(a(0)?, &args[1], a(1)?),
        "clamp" => jl_clamp(a(0)?, a(1)?, a(2)?),
        _ => unreachable!(),
    })
}

/// Evaluate an expression.
pub fn eval(e: &Expr, s: &dyn Scope) -> Result<f64, EvalError> {
    match e {
        Expr::Num(c) => Ok(*c),
        Expr::Var(n) => s.get(n).ok_or_else(|| EvalError::UnknownVar(n.clone())),
        Expr::Neg(u) => Ok(-eval(u, s)?),
        Expr::Bin(op, l, r) => {
            let x = eval(l, s)?;
            let y = eval(r, s)?;
            Ok(match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => x / y,
                BinOp::Pow => power(x, r, y),
            })
        }
        Expr::Call(f, args) => call(f, args, s),
        Expr::If(c, a, b) => {
            if eval_cond(c, s)? {
                eval(a, s)
            } else {
                eval(b, s)
            }
        }
    }
}

/// Evaluate a condition (`and`/`or` short-circuit like Julia `&&`/`||`).
pub fn eval_cond(c: &Cond, s: &dyn Scope) -> Result<bool, EvalError> {
    Ok(match c {
        Cond::Lt(a, b) => eval(a, s)? < eval(b, s)?,
        Cond::Le(a, b) => eval(a, s)? <= eval(b, s)?,
        Cond::Gt(a, b) => eval(a, s)? > eval(b, s)?,
        Cond::Ge(a, b) => eval(a, s)? >= eval(b, s)?,
        Cond::And(x, y) => eval_cond(x, s)? && eval_cond(y, s)?,
        Cond::Or(x, y) => eval_cond(x, s)? || eval_cond(y, s)?,
        Cond::Not(x) => !eval_cond(x, s)?,
    })
}

/// Every variable name used by an expression, sorted and unique.
pub fn vars(e: &Expr) -> Vec<String> {
    fn go(e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::Num(_) => {}
            Expr::Var(n) => out.push(n.clone()),
            Expr::Neg(u) => go(u, out),
            Expr::Bin(_, l, r) => {
                go(l, out);
                go(r, out);
            }
            Expr::Call(_, a) => a.iter().for_each(|x| go(x, out)),
            Expr::If(c, a, b) => {
                go_cond(c, out);
                go(a, out);
                go(b, out);
            }
        }
    }
    fn go_cond(c: &Cond, out: &mut Vec<String>) {
        match c {
            Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
                go(a, out);
                go(b, out);
            }
            Cond::And(x, y) | Cond::Or(x, y) => {
                go_cond(x, out);
                go_cond(y, out);
            }
            Cond::Not(x) => go_cond(x, out),
        }
    }
    let mut out = Vec::new();
    go(e, &mut out);
    out.sort();
    out.dedup();
    out
}

/// Variables of a condition, sorted and unique.
pub fn cond_vars(c: &Cond) -> Vec<String> {
    let probe = Expr::If(Box::new(c.clone()), Box::new(Expr::Num(0.0)), Box::new(Expr::Num(0.0)));
    vars(&probe)
}

// ------------------------------------------------------------------ simplifying constructors

fn num(c: f64) -> Expr {
    Expr::Num(if c == 0.0 { 0.0 } else { c })
}
fn is_num(e: &Expr, c: f64) -> bool {
    matches!(e, Expr::Num(x) if *x == c)
}
fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::Bin(op, Box::new(l), Box::new(r))
}
fn add(l: Expr, r: Expr) -> Expr {
    match (&l, &r) {
        (Expr::Num(a), Expr::Num(b)) => num(a + b),
        _ if is_num(&l, 0.0) => r,
        _ if is_num(&r, 0.0) => l,
        _ => bin(BinOp::Add, l, r),
    }
}
fn sub(l: Expr, r: Expr) -> Expr {
    match (&l, &r) {
        (Expr::Num(a), Expr::Num(b)) => num(a - b),
        _ if is_num(&r, 0.0) => l,
        _ if is_num(&l, 0.0) => neg(r),
        _ => bin(BinOp::Sub, l, r),
    }
}
fn mul(l: Expr, r: Expr) -> Expr {
    match (&l, &r) {
        (Expr::Num(a), Expr::Num(b)) => num(a * b),
        _ if is_num(&l, 0.0) || is_num(&r, 0.0) => num(0.0),
        _ if is_num(&l, 1.0) => r,
        _ if is_num(&r, 1.0) => l,
        _ => bin(BinOp::Mul, l, r),
    }
}
fn div(l: Expr, r: Expr) -> Expr {
    match (&l, &r) {
        (Expr::Num(a), Expr::Num(b)) if *b != 0.0 => num(a / b),
        _ if is_num(&l, 0.0) => num(0.0),
        _ if is_num(&r, 1.0) => l,
        _ => bin(BinOp::Div, l, r),
    }
}
fn neg(e: Expr) -> Expr {
    match e {
        Expr::Num(c) => num(-c),
        Expr::Neg(u) => *u,
        other => Expr::Neg(Box::new(other)),
    }
}
fn call1(f: &str, a: Expr) -> Expr {
    Expr::Call(f.to_string(), vec![a])
}
fn if_(c: Cond, a: Expr, b: Expr) -> Expr {
    if a == b {
        a
    } else {
        Expr::If(Box::new(c), Box::new(a), Box::new(b))
    }
}

/// Constant folding and 0/1 identities (bottom-up). Never changes the value where both are defined.
pub fn simplify(e: &Expr) -> Expr {
    match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),
        Expr::Neg(u) => neg(simplify(u)),
        Expr::Bin(op, l, r) => {
            let (l, r) = (simplify(l), simplify(r));
            match op {
                BinOp::Add => add(l, r),
                BinOp::Sub => sub(l, r),
                BinOp::Mul => mul(l, r),
                BinOp::Div => div(l, r),
                BinOp::Pow => match (&l, &r) {
                    (Expr::Num(a), Expr::Num(b)) => num(power(*a, &r, *b)),
                    _ if is_num(&r, 1.0) => l,
                    _ if is_num(&r, 0.0) => num(1.0),
                    _ => bin(BinOp::Pow, l, r),
                },
            }
        }
        Expr::Call(f, args) => {
            let args: Vec<Expr> = args.iter().map(simplify).collect();
            if args.iter().all(|a| matches!(a, Expr::Num(_))) && arity(f) == Some(args.len()) {
                if let Ok(v) = call(f, &args, &FnScope(|_| None)) {
                    return num(v);
                }
            }
            Expr::Call(f.clone(), args)
        }
        Expr::If(c, a, b) => if_((**c).clone(), simplify(a), simplify(b)),
    }
}

/// Symbolic derivative d e / d var. Piecewise functions (`if`, `min`, `max`, `clamp`, `abs`,
/// `heaviside`) are differentiated branch by branch; the derivative at a kink takes the branch
/// that `eval` would take (`heaviside' = 0`). The result is simplified.
pub fn diff(e: &Expr, var: &str) -> Expr {
    simplify(&d(e, var))
}

fn d(e: &Expr, v: &str) -> Expr {
    match e {
        Expr::Num(_) => num(0.0),
        Expr::Var(n) => num(if n == v { 1.0 } else { 0.0 }),
        Expr::Neg(u) => neg(d(u, v)),
        Expr::Bin(op, l, r) => {
            let (a, b) = ((**l).clone(), (**r).clone());
            let (da, db) = (d(l, v), d(r, v));
            match op {
                BinOp::Add => add(da, db),
                BinOp::Sub => sub(da, db),
                BinOp::Mul => add(mul(da, b), mul(a, db)),
                BinOp::Div => sub(div(da, b.clone()), div(mul(a, db), mul(b.clone(), b))),
                BinOp::Pow => d_pow(&a, &b, da, db),
            }
        }
        Expr::Call(f, args) => d_call(f, args, v),
        Expr::If(c, a, b) => if_((**c).clone(), d(a, v), d(b, v)),
    }
}

fn d_pow(a: &Expr, b: &Expr, da: Expr, db: Expr) -> Expr {
    let base_term = match b {
        // d(a^k) = k a^(k-1) da for a literal exponent
        Expr::Num(k) => mul(mul(num(*k), bin(BinOp::Pow, a.clone(), num(k - 1.0))), da),
        _ => mul(mul(b.clone(), bin(BinOp::Pow, a.clone(), sub(b.clone(), num(1.0)))), da),
    };
    if is_num(&db, 0.0) {
        base_term
    } else {
        // + a^b ln(a) db
        add(base_term, mul(mul(bin(BinOp::Pow, a.clone(), b.clone()), call1("ln", a.clone())), db))
    }
}

fn d_call(f: &str, args: &[Expr], v: &str) -> Expr {
    let a0 = || args[0].clone();
    let da = || d(&args[0], v);
    match (f, args.len()) {
        ("exp", 1) => mul(call1("exp", a0()), da()),
        ("ln", 1) => div(da(), a0()),
        ("sqrt", 1) => div(da(), mul(num(2.0), call1("sqrt", a0()))),
        ("abs", 1) => if_(Cond::Ge(a0(), num(0.0)), da(), neg(da())),
        ("tanh", 1) => {
            let t = call1("tanh", a0());
            mul(sub(num(1.0), mul(t.clone(), t)), da())
        }
        ("sigmoid", 1) => {
            let s = call1("sigmoid", a0());
            mul(mul(s.clone(), sub(num(1.0), s)), da())
        }
        ("heaviside", 1) => num(0.0),
        ("sin", 1) => mul(call1("cos", a0()), da()),
        ("cos", 1) => neg(mul(call1("sin", a0()), da())),
        ("min", 2) => if_(Cond::Lt(args[0].clone(), args[1].clone()), da(), d(&args[1], v)),
        ("max", 2) => if_(Cond::Gt(args[0].clone(), args[1].clone()), da(), d(&args[1], v)),
        ("pow", 2) => d_pow(&args[0], &args[1], da(), d(&args[1], v)),
        ("clamp", 3) => if_(
            Cond::Gt(args[0].clone(), args[2].clone()),
            d(&args[2], v),
            if_(Cond::Lt(args[0].clone(), args[1].clone()), d(&args[1], v), da()),
        ),
        // unknown function: keep it visible to eval (which reports UnknownFunction)
        _ => Expr::Call(format!("d_{f}"), args.to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }
    fn n(c: f64) -> Expr {
        Expr::Num(c)
    }
    fn c(f: &str, a: Vec<Expr>) -> Expr {
        Expr::Call(f.into(), a)
    }
    fn sc(x: f64) -> BTreeMap<String, f64> {
        [("x".to_string(), x), ("y".to_string(), 2.0)].into_iter().collect()
    }

    #[test]
    fn whitelist_semantics() {
        let s = sc(0.0);
        assert_eq!(eval(&c("heaviside", vec![v("x")]), &s).unwrap(), 1.0);
        assert_eq!(eval(&c("heaviside", vec![n(-1e-300)]), &s).unwrap(), 0.0);
        assert_eq!(eval(&c("sigmoid", vec![v("x")]), &s).unwrap(), 0.5);
        assert_eq!(eval(&c("clamp", vec![n(5.0), n(0.0), n(1.0)]), &s).unwrap(), 1.0);
        assert_eq!(eval(&c("clamp", vec![n(-5.0), n(0.0), n(1.0)]), &s).unwrap(), 0.0);
        assert!(eval(&c("min", vec![n(f64::NAN), n(1.0)]), &s).unwrap().is_nan());
        assert!(eval(&c("ln", vec![n(-1.0)]), &s).unwrap().is_nan());
        assert_eq!(eval(&bin(BinOp::Pow, n(3.0), n(2.0)), &s).unwrap(), 9.0);
        assert_eq!(eval(&c("pow", vec![n(2.0), n(0.5)]), &s).unwrap(), 2f64.sqrt());
        assert_eq!(eval(&v("q"), &s), Err(EvalError::UnknownVar("q".into())));
        assert!(matches!(eval(&c("rand_uniform", vec![v("x")]), &s), Err(EvalError::UnknownFunction(_))));
        assert_eq!(eval(&c("sin", vec![n(0.0)]), &s).unwrap(), 0.0);
        assert!(matches!(eval(&c("exp", vec![]), &s), Err(EvalError::Arity { .. })));
    }

    #[test]
    fn if_takes_only_one_branch() {
        // the untaken branch has an unknown variable; it must not be evaluated
        let e = Expr::If(Box::new(Cond::Gt(v("x"), n(0.0))), Box::new(n(1.0)), Box::new(v("missing")));
        assert_eq!(eval(&e, &sc(1.0)).unwrap(), 1.0);
        assert!(eval(&e, &sc(-1.0)).is_err());
    }

    #[test]
    fn derivatives_match_finite_differences() {
        let x = || v("x");
        let cases = vec![
            bin(BinOp::Mul, bin(BinOp::Pow, x(), n(3.0)), n(-1.0 / 3.0)),
            c("exp", vec![bin(BinOp::Div, x(), v("y"))]),
            c("sigmoid", vec![bin(BinOp::Mul, n(2.0), x())]),
            c("tanh", vec![x()]),
            bin(BinOp::Div, bin(BinOp::Sub, n(25.0), x()), bin(BinOp::Sub, c("exp", vec![bin(BinOp::Div, bin(BinOp::Sub, n(25.0), x()), n(10.0))]), n(1.0))),
            c("pow", vec![x(), v("y")]),
            c("pow", vec![v("y"), x()]),
            c("sqrt", vec![bin(BinOp::Add, x(), n(4.0))]),
            c("ln", vec![bin(BinOp::Add, x(), n(4.0))]),
            c("max", vec![x(), n(0.3)]),
            c("clamp", vec![x(), n(-0.5), n(0.5)]),
            c("abs", vec![x()]),
        ];
        for e in cases {
            let de = diff(&e, "x");
            for &x0 in &[-0.9, 0.17, 0.83, 1.7] {
                let h = 1e-6;
                let fd = (eval(&e, &sc(x0 + h)).unwrap() - eval(&e, &sc(x0 - h)).unwrap()) / (2.0 * h);
                let an = eval(&de, &sc(x0)).unwrap();
                assert!((fd - an).abs() <= 1e-5 * (1.0 + an.abs()), "{e:?} at {x0}: fd {fd} vs {an}");
            }
        }
    }

    #[test]
    fn simplify_folds() {
        let e = bin(BinOp::Add, bin(BinOp::Mul, n(0.0), v("x")), bin(BinOp::Mul, n(1.0), v("y")));
        assert_eq!(simplify(&e), v("y"));
        assert_eq!(simplify(&c("exp", vec![n(0.0)])), n(1.0));
        assert_eq!(vars(&e), vec!["x".to_string(), "y".to_string()]);
    }
}
