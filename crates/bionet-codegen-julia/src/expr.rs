//! Expression helpers: simplifying constructors (used only by the linearity analysis),
//! pow normalization, dependency analysis.
use crate::analyze::VarKind;
use bionet_core::ir::{BinOp, Cond, Expr};
use std::collections::{BTreeSet, HashMap};

pub fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(c) if *c == 0.0)
}
pub fn is_one(e: &Expr) -> bool {
    matches!(e, Expr::Num(c) if *c == 1.0)
}
/// `Num(c)`, normalizing `-0.0` to `0.0`.
pub fn num(c: f64) -> Expr {
    if c == 0.0 {
        Expr::Num(0.0)
    } else {
        Expr::Num(c)
    }
}
fn bin(op: BinOp, x: Expr, y: Expr) -> Expr {
    Expr::Bin(op, Box::new(x), Box::new(y))
}
pub fn add(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        return num(a + b);
    }
    if is_zero(&x) {
        return y;
    }
    if is_zero(&y) {
        return x;
    }
    bin(BinOp::Add, x, y)
}
pub fn sub(x: Expr, y: Expr) -> Expr {
    if let (Expr::Num(a), Expr::Num(b)) = (&x, &y) {
        return num(a - b);
    }
    if is_zero(&y) {
        return x;
    }
    if is_zero(&x) {
        return neg(y);
    }
    bin(BinOp::Sub, x, y)
}
pub fn mul(x: Expr, y: Expr) -> Expr {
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
    bin(BinOp::Mul, x, y)
}
pub fn div(x: Expr, y: Expr) -> Expr {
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
    bin(BinOp::Div, x, y)
}
pub fn neg(x: Expr) -> Expr {
    match x {
        Expr::Num(c) => num(-c),
        Expr::Neg(y) => *y,
        other => Expr::Neg(Box::new(other)),
    }
}

/// Replace every `Call("pow",[a,b])` with `Bin(Pow,a,b)`, recursively.
pub fn normalize(e: &Expr) -> Expr {
    match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),
        Expr::Neg(u) => Expr::Neg(Box::new(normalize(u))),
        Expr::Bin(op, l, r) => bin(*op, normalize(l), normalize(r)),
        Expr::Call(f, args) => {
            if f == "pow" && args.len() == 2 {
                bin(BinOp::Pow, normalize(&args[0]), normalize(&args[1]))
            } else {
                Expr::Call(f.clone(), args.iter().map(normalize).collect())
            }
        }
        Expr::If(c, u, v) => Expr::If(Box::new(normalize_cond(c)), Box::new(normalize(u)), Box::new(normalize(v))),
    }
}
pub fn normalize_cond(c: &Cond) -> Cond {
    match c {
        Cond::Lt(a, b) => Cond::Lt(normalize(a), normalize(b)),
        Cond::Le(a, b) => Cond::Le(normalize(a), normalize(b)),
        Cond::Gt(a, b) => Cond::Gt(normalize(a), normalize(b)),
        Cond::Ge(a, b) => Cond::Ge(normalize(a), normalize(b)),
        Cond::And(x, y) => Cond::And(Box::new(normalize_cond(x)), Box::new(normalize_cond(y))),
        Cond::Or(x, y) => Cond::Or(Box::new(normalize_cond(x)), Box::new(normalize_cond(y))),
        Cond::Not(x) => Cond::Not(Box::new(normalize_cond(x))),
    }
}

/// Counter-based draws (CONTRACT A1).
pub const RNG_FUNCTIONS: [&str; 3] = ["rand_uniform", "rand_normal", "rand_shared"];
pub fn is_rng(f: &str) -> bool {
    RNG_FUNCTIONS.contains(&f)
}

/// Like `normalize`, and additionally rewrites every `Call(rand_*, [seed])` into the private form
/// `Call(rand_*, [seed, Num(site)])`, numbering call sites with `next` in pre-order, left to right
/// (the call before its arguments; `If`: condition, then, else). Loader contract 0.9.
pub fn normalize_sites(e: &Expr, next: &mut usize) -> Expr {
    match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),
        Expr::Neg(u) => Expr::Neg(Box::new(normalize_sites(u, next))),
        Expr::Bin(op, l, r) => {
            let l = normalize_sites(l, next);
            bin(*op, l, normalize_sites(r, next))
        }
        Expr::Call(f, args) => {
            if f == "pow" && args.len() == 2 {
                let a = normalize_sites(&args[0], next);
                bin(BinOp::Pow, a, normalize_sites(&args[1], next))
            } else if is_rng(f) {
                let site = *next;
                *next += 1;
                let mut a: Vec<Expr> = args.iter().map(|x| normalize_sites(x, next)).collect();
                a.push(Expr::Num(site as f64));
                Expr::Call(f.clone(), a)
            } else {
                Expr::Call(f.clone(), args.iter().map(|x| normalize_sites(x, next)).collect())
            }
        }
        Expr::If(c, u, v) => {
            let c = normalize_cond_sites(c, next);
            let u = normalize_sites(u, next);
            Expr::If(Box::new(c), Box::new(u), Box::new(normalize_sites(v, next)))
        }
    }
}
pub fn normalize_cond_sites(c: &Cond, next: &mut usize) -> Cond {
    let two = |a: &Expr, b: &Expr, next: &mut usize| {
        let a = normalize_sites(a, next);
        (a, normalize_sites(b, next))
    };
    match c {
        Cond::Lt(a, b) => {
            let (a, b) = two(a, b, next);
            Cond::Lt(a, b)
        }
        Cond::Le(a, b) => {
            let (a, b) = two(a, b, next);
            Cond::Le(a, b)
        }
        Cond::Gt(a, b) => {
            let (a, b) = two(a, b, next);
            Cond::Gt(a, b)
        }
        Cond::Ge(a, b) => {
            let (a, b) = two(a, b, next);
            Cond::Ge(a, b)
        }
        Cond::And(x, y) => {
            let x = normalize_cond_sites(x, next);
            Cond::And(Box::new(x), Box::new(normalize_cond_sites(y, next)))
        }
        Cond::Or(x, y) => {
            let x = normalize_cond_sites(x, next);
            Cond::Or(Box::new(x), Box::new(normalize_cond_sites(y, next)))
        }
        Cond::Not(x) => Cond::Not(Box::new(normalize_cond_sites(x, next))),
    }
}

/// True if `e` calls a function satisfying `f` (recurses into `If` conditions).
pub fn calls_any(e: &Expr, f: &dyn Fn(&str) -> bool) -> bool {
    match e {
        Expr::Num(_) | Expr::Var(_) => false,
        Expr::Neg(u) => calls_any(u, f),
        Expr::Bin(_, l, r) => calls_any(l, f) || calls_any(r, f),
        Expr::Call(g, args) => f(g) || args.iter().any(|a| calls_any(a, f)),
        Expr::If(c, u, v) => cond_calls_any(c, f) || calls_any(u, f) || calls_any(v, f),
    }
}
pub fn cond_calls_any(c: &Cond, f: &dyn Fn(&str) -> bool) -> bool {
    match c {
        Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => calls_any(a, f) || calls_any(b, f),
        Cond::And(x, y) | Cond::Or(x, y) => cond_calls_any(x, f) || cond_calls_any(y, f),
        Cond::Not(x) => cond_calls_any(x, f),
    }
}

/// Visit every variable name in traversal order (recurses into `If` conditions).
pub fn walk_vars(e: &Expr, f: &mut dyn FnMut(&str)) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(n) => f(n),
        Expr::Neg(u) => walk_vars(u, f),
        Expr::Bin(_, l, r) => {
            walk_vars(l, f);
            walk_vars(r, f);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| walk_vars(a, f)),
        Expr::If(c, u, v) => {
            walk_vars_cond(c, f);
            walk_vars(u, f);
            walk_vars(v, f);
        }
    }
}
pub fn walk_vars_cond(c: &Cond, f: &mut dyn FnMut(&str)) {
    match c {
        Cond::Lt(a, b) | Cond::Le(a, b) | Cond::Gt(a, b) | Cond::Ge(a, b) => {
            walk_vars(a, f);
            walk_vars(b, f);
        }
        Cond::And(x, y) | Cond::Or(x, y) => {
            walk_vars_cond(x, f);
            walk_vars_cond(y, f);
        }
        Cond::Not(x) => walk_vars_cond(x, f),
    }
}

pub fn contains_var(e: &Expr, name: &str) -> bool {
    let mut found = false;
    walk_vars(e, &mut |n| found |= n == name);
    found
}
pub fn cond_contains_var(c: &Cond, name: &str) -> bool {
    let mut found = false;
    walk_vars_cond(c, &mut |n| found |= n == name);
    found
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deps {
    pub states: BTreeSet<String>,
    pub inputs: bool,
    pub live: bool,
    pub baked: bool,
    pub time: bool,
    pub dt: bool,
    /// Depends on the instance: `idx`, `rand_uniform`, `rand_normal`.
    pub instance: bool,
}
impl Deps {
    pub fn hoistable(&self) -> bool {
        self.states.is_empty() && !self.inputs && !self.instance
    }
}

pub fn deps(e: &Expr, vars: &HashMap<String, VarKind>) -> Deps {
    let mut d = Deps::default();
    walk_vars(e, &mut |n| match vars.get(n) {
        Some(VarKind::State(_)) => {
            d.states.insert(n.to_string());
        }
        Some(VarKind::Live(_)) => d.live = true,
        Some(VarKind::Baked(_)) => d.baked = true,
        Some(VarKind::Input(_)) => d.inputs = true,
        Some(VarKind::Time) => d.time = true,
        Some(VarKind::Dt) => d.dt = true,
        Some(VarKind::Idx) => d.instance = true,
        Some(VarKind::PopSize) | None => {}
    });
    d.instance |= calls_any(e, &|f| f == "rand_uniform" || f == "rand_normal");
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures::lif;
    use crate::{analyze::analyze, GenOpts};

    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }

    #[test]
    fn add_sub_mul_div_neg_rules() {
        let n = Expr::Num;
        assert_eq!(add(n(1.0), n(2.0)), n(3.0));
        assert_eq!(add(n(0.0), v("y")), v("y"));
        assert_eq!(add(v("x"), n(-0.0)), v("x"));
        assert_eq!(add(v("x"), v("y")), bin(BinOp::Add, v("x"), v("y")));
        assert_eq!(sub(n(5.0), n(2.0)), n(3.0));
        assert_eq!(sub(v("x"), n(0.0)), v("x"));
        assert_eq!(sub(n(0.0), v("y")), Expr::Neg(Box::new(v("y"))));
        assert_eq!(sub(n(0.0), n(1.0)), n(-1.0));
        assert_eq!(sub(v("x"), v("y")), bin(BinOp::Sub, v("x"), v("y")));
        assert_eq!(mul(n(2.0), n(3.0)), n(6.0));
        assert_eq!(mul(n(0.0), v("y")), n(0.0));
        assert_eq!(mul(v("x"), n(0.0)), n(0.0));
        assert_eq!(mul(n(1.0), v("y")), v("y"));
        assert_eq!(mul(v("x"), n(1.0)), v("x"));
        assert_eq!(mul(v("x"), v("y")), bin(BinOp::Mul, v("x"), v("y")));
        assert_eq!(div(n(6.0), n(3.0)), n(2.0));
        assert_eq!(div(n(0.0), v("y")), n(0.0));
        assert_eq!(div(v("x"), n(1.0)), v("x"));
        assert_eq!(div(n(1.0), n(0.0)), bin(BinOp::Div, n(1.0), n(0.0)));
        assert_eq!(div(v("x"), v("y")), bin(BinOp::Div, v("x"), v("y")));
        assert_eq!(neg(n(2.0)), n(-2.0));
        assert_eq!(neg(Expr::Neg(Box::new(v("x")))), v("x"));
        assert_eq!(neg(v("x")), Expr::Neg(Box::new(v("x"))));
        match neg(n(0.0)) {
            Expr::Num(c) => assert!(c.is_sign_positive()),
            _ => panic!(),
        }
        match mul(n(-1.0), n(0.0)) {
            Expr::Num(c) => assert!(c.is_sign_positive()),
            _ => panic!(),
        }
    }

    #[test]
    fn normalize_pow() {
        let e = Expr::Call("pow".into(), vec![v("a"), Expr::Call("pow".into(), vec![v("b"), v("c")])]);
        let want = bin(BinOp::Pow, v("a"), bin(BinOp::Pow, v("b"), v("c")));
        assert_eq!(normalize(&e), want);
        let c = Cond::Gt(Expr::Call("pow".into(), vec![v("a"), v("b")]), Expr::Num(1.0));
        let e = Expr::If(Box::new(c), Box::new(v("a")), Box::new(v("b")));
        match normalize(&e) {
            Expr::If(c, _, _) => assert_eq!(*c, Cond::Gt(bin(BinOp::Pow, v("a"), v("b")), Expr::Num(1.0))),
            _ => panic!(),
        }
    }

    #[test]
    fn deps_classification() {
        let ir = lif();
        let m = analyze(&ir, &GenOpts::default()).ok().unwrap();
        let rhs = &m.odes[0].1;
        let d = deps(rhs, &m.vars);
        assert_eq!(d.states.iter().collect::<Vec<_>>(), vec!["v"]);
        assert!(d.inputs && d.live && d.baked && !d.time);
        let (a, b) = crate::linear::lin(rhs, "v").unwrap();
        assert!(deps(&a, &m.vars).hoistable());
        assert!(!deps(&b, &m.vars).hoistable());
    }
}
