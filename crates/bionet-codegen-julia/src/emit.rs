//! Julia expression printer, number and tuple formatting.
use bionet_core::ir::{BinOp, Cond, Expr};
use std::collections::HashMap;

/// Maps IR variable names to Julia tokens.
#[derive(Clone, Debug, Default)]
pub struct Env {
    map: HashMap<String, String>,
}

impl Env {
    pub fn new() -> Self {
        Env::default()
    }
    pub fn set(&mut self, name: &str, token: &str) {
        self.map.insert(name.to_string(), token.to_string());
    }
    pub fn get(&self, name: &str) -> &str {
        match self.map.get(name) {
            Some(t) => t,
            None => panic!("codegen bug: variable `{name}` missing from emit env"),
        }
    }
}

/// Finite f64 as a Julia literal (shortest round-trip).
pub fn jl_f64(x: f64) -> String {
    if x == 0.0 {
        return "0.0".to_string();
    }
    let mut s = format!("{x:?}");
    if !s.contains('.') && !s.contains('e') {
        s.push_str(".0");
    }
    s
}

pub fn jl_tuple(items: &[String]) -> String {
    match items.len() {
        0 => "()".to_string(),
        1 => format!("({},)", items[0]),
        _ => format!("({})", items.join(", ")),
    }
}

fn prec(e: &Expr) -> u8 {
    match e {
        Expr::Num(_) | Expr::Var(_) | Expr::Call(..) | Expr::If(..) => 10,
        Expr::Neg(_) => 3,
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => 1,
        Expr::Bin(BinOp::Mul | BinOp::Div, ..) => 2,
        Expr::Bin(BinOp::Pow, ..) => 4,
    }
}

/// Print `e`, parenthesized if its precedence is below `ctx`.
pub fn emit(e: &Expr, env: &Env, ctx: u8) -> String {
    if prec(e) < ctx {
        format!("({})", raw(e, env))
    } else {
        raw(e, env)
    }
}

fn raw(e: &Expr, env: &Env) -> String {
    match e {
        Expr::Num(c) => {
            if *c >= 0.0 || *c == 0.0 {
                jl_f64(*c)
            } else {
                format!("({})", jl_f64(*c))
            }
        }
        Expr::Var(n) => env.get(n).to_string(),
        Expr::Bin(op, l, r) => match op {
            BinOp::Add => format!("{} + {}", emit(l, env, 1), emit(r, env, 2)),
            BinOp::Sub => format!("{} - {}", emit(l, env, 1), emit(r, env, 2)),
            BinOp::Mul => format!("{} * {}", emit(l, env, 2), emit(r, env, 3)),
            BinOp::Div => format!("{} / {}", emit(l, env, 2), emit(r, env, 3)),
            BinOp::Pow => {
                let exp_str = match &**r {
                    Expr::Num(k) if k.fract() == 0.0 && k.abs() <= 16.0 => {
                        if *k >= 0.0 {
                            format!("{}", *k as i64)
                        } else {
                            format!("({})", *k as i64)
                        }
                    }
                    other => emit(other, env, 4),
                };
                format!("{}^{}", emit(l, env, 5), exp_str)
            }
        },
        Expr::Neg(u) => format!("-{}", emit(u, env, 4)),
        Expr::Call(f, args) if crate::expr::is_rng(f) => {
            // private normalized form [seed, Num(site)] (analyze step 13, loader contract 0.9)
            let (seed, site) = match args.as_slice() {
                [seed, Expr::Num(k)] => (emit(seed, env, 0), *k as i64),
                _ => panic!("codegen bug: `{f}` call without a site number"),
            };
            if f == "rand_shared" {
                format!("_rand_shared({seed}, {site}, nstep)")
            } else {
                format!("_{f}({seed}, {site}, i0 + i - 1, nstep)")
            }
        }
        Expr::Call(f, args) => {
            let name = match f.as_str() {
                "ln" => "log",
                "sigmoid" => "_sigmoid",
                "heaviside" => "_heaviside",
                other => other,
            };
            let a: Vec<String> = args.iter().map(|a| emit(a, env, 0)).collect();
            format!("{}({})", name, a.join(", "))
        }
        Expr::If(c, u, v) => format!("({} ? {} : {})", cond(c, env), emit(u, env, 0), emit(v, env, 0)),
    }
}

/// Print a condition.
pub fn cond(c: &Cond, env: &Env) -> String {
    match c {
        Cond::Lt(a, b) => format!("{} < {}", emit(a, env, 0), emit(b, env, 0)),
        Cond::Le(a, b) => format!("{} <= {}", emit(a, env, 0), emit(b, env, 0)),
        Cond::Gt(a, b) => format!("{} > {}", emit(a, env, 0), emit(b, env, 0)),
        Cond::Ge(a, b) => format!("{} >= {}", emit(a, env, 0), emit(b, env, 0)),
        Cond::And(x, y) => format!("({} && {})", cond(x, env), cond(y, env)),
        Cond::Or(x, y) => format!("({} || {})", cond(x, env), cond(y, env)),
        Cond::Not(x) => format!("!({})", cond(x, env)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expr::normalize;

    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }
    fn n(c: f64) -> Expr {
        Expr::Num(c)
    }
    fn b(op: BinOp, l: Expr, r: Expr) -> Expr {
        Expr::Bin(op, Box::new(l), Box::new(r))
    }
    fn ng(e: Expr) -> Expr {
        Expr::Neg(Box::new(e))
    }
    fn call(f: &str, a: Vec<Expr>) -> Expr {
        Expr::Call(f.into(), a)
    }
    fn env() -> Env {
        let mut e = Env::new();
        for k in ["a", "b", "c"] {
            e.set(k, k);
        }
        e
    }

    #[test]
    fn f64_format() {
        assert_eq!(jl_f64(20.0), "20.0");
        assert_eq!(jl_f64(0.1), "0.1");
        assert_eq!(jl_f64(-65.0), "-65.0");
        assert_eq!(jl_f64(-0.0), "0.0");
        assert_eq!(jl_f64(1e-7), "1e-7");
        assert_eq!(jl_f64(0.04), "0.04");
        assert!(jl_f64(1e16).contains('e'));
        assert_eq!(jl_f64(250.0), "250.0");
    }

    #[test]
    fn tuple_format() {
        assert_eq!(jl_tuple(&[]), "()");
        assert_eq!(jl_tuple(&["x".into()]), "(x,)");
        assert_eq!(jl_tuple(&["a".into(), "b".into(), "c".into()]), "(a, b, c)");
    }

    #[test]
    fn precedence_table() {
        use BinOp::*;
        let cases: Vec<(Expr, &str)> = vec![
            (b(Add, v("a"), b(Add, v("b"), v("c"))), "a + (b + c)"),
            (b(Add, b(Add, v("a"), v("b")), v("c")), "a + b + c"),
            (b(Sub, v("a"), b(Sub, v("b"), v("c"))), "a - (b - c)"),
            (b(Mul, b(Add, v("a"), v("b")), v("c")), "(a + b) * c"),
            (b(Div, v("a"), b(Mul, v("b"), v("c"))), "a / (b * c)"),
            (b(Div, b(Mul, v("a"), v("b")), v("c")), "a * b / c"),
            (b(Pow, v("a"), b(Pow, v("b"), v("c"))), "a^b^c"),
            (b(Pow, b(Pow, v("a"), v("b")), v("c")), "(a^b)^c"),
            (ng(b(Pow, v("a"), n(2.0))), "-a^2"),
            (b(Pow, ng(v("a")), n(2.0)), "(-a)^2"),
            (ng(b(Add, v("a"), v("b"))), "-(a + b)"),
            (ng(ng(v("a"))), "-(-a)"),
            (b(Mul, v("a"), ng(v("b"))), "a * -b"),
            (b(Sub, v("a"), ng(v("b"))), "a - -b"),
            (n(-3.0), "(-3.0)"),
            (n(-0.0), "0.0"),
            (b(Pow, v("a"), n(0.5)), "a^0.5"),
            (b(Pow, v("a"), n(-2.0)), "a^(-2)"),
            (b(Pow, v("a"), n(17.0)), "a^17.0"),
            (b(Pow, n(-2.0), n(2.0)), "(-2.0)^2"),
            (b(Mul, n(2.0), v("a")), "2.0 * a"),
            (call("exp", vec![b(Add, v("a"), v("b"))]), "exp(a + b)"),
            (call("ln", vec![v("a")]), "log(a)"),
            (call("sigmoid", vec![v("a")]), "_sigmoid(a)"),
            (call("heaviside", vec![v("a")]), "_heaviside(a)"),
            (call("clamp", vec![v("a"), v("b"), v("c")]), "clamp(a, b, c)"),
            (normalize(&call("pow", vec![v("a"), v("b")])), "a^b"),
            (
                Expr::If(
                    Box::new(Cond::And(
                        Box::new(Cond::Lt(v("a"), v("b"))),
                        Box::new(Cond::Not(Box::new(Cond::Ge(v("a"), v("c"))))),
                    )),
                    Box::new(v("a")),
                    Box::new(ng(v("b"))),
                ),
                "((a < b && !(a >= c)) ? a : -b)",
            ),
            (n(1e-7), "1e-7"),
            (n(0.04), "0.04"),
            (call("sin", vec![b(Mul, v("a"), v("b"))]), "sin(a * b)"),
            (call("cos", vec![v("a")]), "cos(a)"),
            (call("rand_uniform", vec![v("a"), n(3.0)]), "_rand_uniform(a, 3, i0 + i - 1, nstep)"),
            (call("rand_normal", vec![v("b"), n(0.0)]), "_rand_normal(b, 0, i0 + i - 1, nstep)"),
            (call("rand_shared", vec![v("c"), n(12.0)]), "_rand_shared(c, 12, nstep)"),
            (b(Mul, n(2.0), call("rand_normal", vec![v("a"), n(1.0)])), "2.0 * _rand_normal(a, 1, i0 + i - 1, nstep)"),
        ];
        for (e, want) in cases {
            assert_eq!(emit(&e, &env(), 0), want, "{e:?}");
        }
    }
}
