use super::common::*;
use bionet_core::ir::*;
use bionet_dsl::render::{expr_latex, expr_text};
use bionet_dsl::{compile_with, is_rng_function, units, Diagnostic, ALLOWED_FUNCTIONS};

fn gen_expr(r: &mut Rng, depth: u32) -> Expr {
    if depth == 0 || r.below(3) == 0 {
        if r.below(2) == 0 {
            return Expr::Var(["a", "b", "x", "y", "gain"][r.below(5)].to_string());
        }
        return Expr::Num([0.0, 1.0, 2.5, 0.001, 1e6, 123.456, 3.0][r.below(7)]);
    }
    match r.below(4) {
        0 => Expr::Neg(Box::new(gen_expr(r, depth - 1))),
        1 => {
            let op = [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div, BinOp::Pow][r.below(5)];
            Expr::Bin(op, Box::new(gen_expr(r, depth - 1)), Box::new(gen_expr(r, depth - 1)))
        }
        2 => {
            // rand_* need a parameter name as argument (E0303), which random expressions are not
            let pool: Vec<(&str, usize)> = ALLOWED_FUNCTIONS.iter().copied().filter(|f| !is_rng_function(f.0)).collect();
            let (name, n) = pool[r.below(pool.len())];
            Expr::Call(name.to_string(), (0..n).map(|_| gen_expr(r, depth - 1)).collect())
        }
        _ => Expr::If(Box::new(gen_cond(r, depth - 1)), Box::new(gen_expr(r, depth - 1)), Box::new(gen_expr(r, depth - 1))),
    }
}

fn gen_cond(r: &mut Rng, depth: u32) -> Cond {
    if depth == 0 || r.below(2) == 0 {
        let (l, rr) = (gen_expr(r, depth.saturating_sub(1)), gen_expr(r, depth.saturating_sub(1)));
        return match r.below(4) {
            0 => Cond::Lt(l, rr),
            1 => Cond::Le(l, rr),
            2 => Cond::Gt(l, rr),
            _ => Cond::Ge(l, rr),
        };
    }
    match r.below(3) {
        0 => Cond::And(Box::new(gen_cond(r, depth - 1)), Box::new(gen_cond(r, depth - 1))),
        1 => Cond::Or(Box::new(gen_cond(r, depth - 1)), Box::new(gen_cond(r, depth - 1))),
        _ => Cond::Not(Box::new(gen_cond(r, depth - 1))),
    }
}

fn exprs() -> Vec<Expr> {
    let mut r = Rng(0x5EED);
    (0..2000).map(|_| gen_expr(&mut r, 5)).collect()
}

#[test]
fn text_render_roundtrip() {
    let params: String = ["a", "b", "x", "y", "gain"].iter().map(|n| format!("  param {n} : dimensionless = 1 \"p\";\n")).collect();
    for (i, e) in exprs().iter().enumerate() {
        let text = expr_text(e);
        let src = skeleton(&format!("{params}  state sv : dimensionless = {text} \"s\";"));
        match compile_with(&src, draft()) {
            Ok(c) => assert_eq!(&c.ir.states[0].init, e, "iteration {i}: {text}"),
            Err(d) => panic!("iteration {i}: {text}\n{d:#?}"),
        }
    }
}

#[test]
fn latex_balanced() {
    for (i, e) in exprs().iter().enumerate() {
        let l = expr_latex(e);
        assert_eq!(l.matches('{').count(), l.matches('}').count(), "iteration {i}: {l}");
        assert_eq!(l.matches("\\left").count(), l.matches("\\right").count(), "iteration {i}: {l}");
    }
}

fn check_spans(src: &str, diags: &[Diagnostic]) {
    for d in diags {
        assert!(d.span.start <= d.span.end && d.span.end <= src.len(), "{d:?}");
        assert!(src.is_char_boundary(d.span.start) && src.is_char_boundary(d.span.end), "{d:?}");
        assert!(d.span.line >= 1 && d.span.col >= 1, "{d:?}");
    }
}

fn run(src: &str) {
    let diags = match compile_with(src, draft()) {
        Ok(c) => c.warnings,
        Err(d) => d,
    };
    check_spans(src, &diags);
}

#[test]
fn truncation_never_panics() {
    for i in (0..=LIF.len()).filter(|i| LIF.is_char_boundary(*i)) {
        run(&LIF[..i]);
    }
    for (i, c) in LIF.char_indices() {
        let mut s = String::with_capacity(LIF.len());
        s.push_str(&LIF[..i]);
        s.push_str(&LIF[i + c.len_utf8()..]);
        run(&s);
    }
}

#[test]
fn token_soup_never_panics() {
    let vocab = [
        "component", "x", ":", "neuron", "{", "}", "(", ")", "[", "]", ";", "param", "state", "port", "in", "out", "d",
        "dt", "=", "+=", "+", "-", "*", "/", "^", "<", ">=", "==", "..", "1", "2.5", "ms", "mV", "\"s\"", "if", "then",
        "else", "and", "not", "on", "when", "emit", "doc", "dynamics", "max_dt", "solver", "euler", "?", "//", "/*",
    ];
    let mut r = Rng(0xBEEF);
    for _ in 0..2000 {
        let n = r.below(60);
        let body: Vec<&str> = (0..n).map(|_| vocab[r.below(vocab.len())]).collect();
        let body = body.join(" ");
        run(&body);
        run(&format!("component x : neuron {{ {body} }}"));
    }
}

#[test]
fn unit_scaling() {
    for u in units::all() {
        for v in [0.0, 1.0, 2.5, -65.0, 0.001] {
            let src = skeleton(&format!("  param p : {} = {v} \"p\";", u.name));
            let c = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}"));
            let p = &c.ir.params[0];
            assert_close(p.default, units::to_internal(v, &u.name).unwrap());
            assert_eq!(p.dim, u.dim);
            assert_eq!(p.unit_label, u.name);
        }
    }
}
