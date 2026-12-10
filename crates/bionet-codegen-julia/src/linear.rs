//! Symbolic affine decomposition `f = a*x + b` of an ODE right-hand side.
use crate::expr::*;
use bionet_core::ir::{BinOp, Expr};

/// Returns `(a, b)` with `rhs == a*x + b`, `a` and `b` free of `x`, or `None` if not affine in `x`.
pub fn lin(e: &Expr, x: &str) -> Option<(Expr, Expr)> {
    match e {
        Expr::Num(c) => Some((Expr::Num(0.0), num(*c))),
        Expr::Var(n) => {
            if n == x {
                Some((Expr::Num(1.0), Expr::Num(0.0)))
            } else {
                Some((Expr::Num(0.0), e.clone()))
            }
        }
        Expr::Neg(u) => {
            let (a, b) = lin(u, x)?;
            Some((neg(a), neg(b)))
        }
        Expr::Bin(op, u, v) => match op {
            BinOp::Add => {
                let (au, bu) = lin(u, x)?;
                let (av, bv) = lin(v, x)?;
                Some((add(au, av), add(bu, bv)))
            }
            BinOp::Sub => {
                let (au, bu) = lin(u, x)?;
                let (av, bv) = lin(v, x)?;
                Some((sub(au, av), sub(bu, bv)))
            }
            BinOp::Mul => {
                let (au, bu) = lin(u, x)?;
                let (av, bv) = lin(v, x)?;
                if is_zero(&au) {
                    Some((mul(bu.clone(), av), mul(bu, bv)))
                } else if is_zero(&av) {
                    Some((mul(au, bv.clone()), mul(bu, bv)))
                } else {
                    None
                }
            }
            BinOp::Div => {
                if contains_var(v, x) {
                    return None;
                }
                let (au, bu) = lin(u, x)?;
                Some((div(au, (**v).clone()), div(bu, (**v).clone())))
            }
            BinOp::Pow => {
                if contains_var(u, x) || contains_var(v, x) {
                    None
                } else {
                    Some((Expr::Num(0.0), e.clone()))
                }
            }
        },
        Expr::Call(_, args) => {
            if args.iter().any(|a| contains_var(a, x)) {
                None
            } else {
                Some((Expr::Num(0.0), e.clone()))
            }
        }
        Expr::If(c, u, v) => {
            if cond_contains_var(c, x) || contains_var(u, x) || contains_var(v, x) {
                None
            } else {
                Some((Expr::Num(0.0), e.clone()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::ir::Cond;

    fn v(n: &str) -> Expr {
        Expr::Var(n.into())
    }
    fn n(c: f64) -> Expr {
        Expr::Num(c)
    }
    fn b(op: BinOp, l: Expr, r: Expr) -> Expr {
        Expr::Bin(op, Box::new(l), Box::new(r))
    }

    #[test]
    fn lin_lif() {
        let rhs = b(
            BinOp::Add,
            b(BinOp::Div, b(BinOp::Sub, v("v_rest"), v("v")), v("tau_m")),
            b(BinOp::Div, v("i_syn"), v("c_m")),
        );
        let (a, bb) = lin(&rhs, "v").unwrap();
        assert_eq!(a, b(BinOp::Div, n(-1.0), v("tau_m")));
        assert_eq!(bb, b(BinOp::Add, b(BinOp::Div, v("v_rest"), v("tau_m")), b(BinOp::Div, v("i_syn"), v("c_m"))));
    }

    #[test]
    fn lin_exp_syn() {
        let rhs = b(BinOp::Div, Expr::Neg(Box::new(v("g"))), v("tau_syn"));
        let (a, bb) = lin(&rhs, "g").unwrap();
        assert_eq!(a, b(BinOp::Div, n(-1.0), v("tau_syn")));
        assert_eq!(bb, n(0.0));
    }

    #[test]
    fn lin_gating() {
        let rhs = b(BinOp::Div, b(BinOp::Sub, v("m_inf"), v("m")), v("tau"));
        let (a, bb) = lin(&rhs, "m").unwrap();
        assert_eq!(a, b(BinOp::Div, n(-1.0), v("tau")));
        assert_eq!(bb, b(BinOp::Div, v("m_inf"), v("tau")));
    }

    #[test]
    fn lin_rate_form() {
        let rhs = b(
            BinOp::Sub,
            b(BinOp::Mul, v("alpha"), b(BinOp::Sub, n(1.0), v("m"))),
            b(BinOp::Mul, v("beta"), v("m")),
        );
        let (a, bb) = lin(&rhs, "m").unwrap();
        assert_eq!(a, b(BinOp::Sub, b(BinOp::Mul, v("alpha"), n(-1.0)), v("beta")));
        assert_eq!(bb, v("alpha"));
    }

    #[test]
    fn lin_izh_u() {
        let rhs = b(BinOp::Mul, v("a"), b(BinOp::Sub, b(BinOp::Mul, v("b"), v("v")), v("u")));
        let (a, bb) = lin(&rhs, "u").unwrap();
        assert_eq!(a, b(BinOp::Mul, v("a"), n(-1.0)));
        assert_eq!(bb, b(BinOp::Mul, v("a"), b(BinOp::Mul, v("b"), v("v"))));
    }

    #[test]
    fn lin_nonlinear_cases() {
        assert!(lin(&b(BinOp::Mul, v("v"), v("v")), "v").is_none());
        assert!(lin(&Expr::Call("exp".into(), vec![v("v")]), "v").is_none());
        assert!(lin(&b(BinOp::Div, v("v"), v("v")), "v").is_none());
        assert!(lin(&b(BinOp::Pow, v("v"), n(2.0)), "v").is_none());
        let c = Cond::Gt(v("v"), n(0.0));
        assert!(lin(&Expr::If(Box::new(c), Box::new(n(1.0)), Box::new(n(0.0))), "v").is_none());
        let rhs = b(
            BinOp::Add,
            b(BinOp::Mul, n(0.04), b(BinOp::Pow, v("v"), n(2.0))),
            b(BinOp::Mul, n(5.0), v("v")),
        );
        assert!(lin(&rhs, "v").is_none());
    }
}
