//! CONTRACT Amendment A1: sin, cos, counter-based rand_*, reserved idx and pop_size.
use super::common::*;
use bionet_core::ir::*;
use bionet_core::units::Dim;
use bionet_dsl::render::{equations, expr_latex, expr_text, var_latex};
use bionet_dsl::{compile_with, validate_ir, Code};

fn v(n: &str) -> Expr {
    Expr::Var(n.to_string())
}
fn call(f: &str, args: Vec<Expr>) -> Expr {
    Expr::Call(f.to_string(), args)
}

const SEED: &str = "  param seed : 1 = 7 [0 .. 1e9] live \"Random seed.\";\n";

fn body(rest: &str) -> String {
    skeleton(&format!("{SEED}{rest}"))
}

#[test]
fn all_new_names_compile() {
    let src = body(concat!(
        "  param freq : Hz = 25 \"Frequency.\";\n",
        "  state u : 1 = rand_uniform(seed) \"Uniform draw.\";\n",
        "  state z : 1 = idx / pop_size \"Instance fraction.\";\n",
        "  dynamics { d(z)/dt = (sin(freq * t) + cos(freq * t) + rand_normal(seed)) / (1 ms); }\n",
        "  on when rand_shared(seed) < 0.5 { u = rand_uniform(seed); }",
    ));
    let c = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}"));
    let ir = c.ir;
    assert!(c.warnings.is_empty(), "{:#?}", c.warnings);
    assert_eq!(ir.states[0].init, call("rand_uniform", vec![v("seed")]));
    assert_eq!(ir.states[1].init, Expr::Bin(BinOp::Div, Box::new(v("idx")), Box::new(v("pop_size"))));
    let Expr::Bin(BinOp::Div, num, _) = &ir.odes[0].rhs else { panic!("{:?}", ir.odes[0].rhs) };
    assert_eq!(
        expr_text(num),
        "sin(freq * t) + cos(freq * t) + rand_normal(seed)",
        "the text renderer prints the calls as written"
    );
    let Trigger::When(Cond::Lt(l, _)) = &ir.events[0].trigger else { panic!() };
    assert_eq!(*l, call("rand_shared", vec![v("seed")]));
    assert!(validate_ir(&ir).is_empty(), "{:?}", validate_ir(&ir));
    // round trip through the text renderer
    let eq = equations(&ir);
    assert_eq!(eq.text.len(), 2);
}

#[test]
fn seed_must_be_a_dimensionless_parameter() {
    let cases: [(&str, &str); 6] = [
        ("rand_uniform(3)", "a literal"),
        ("rand_normal(2 ms) / (1 ms)", "a literal"),
        ("rand_shared(seed + 1)", "an expression"),
        ("rand_uniform(tau) ", "parameter 'tau' of dimension time [ms]"),
        ("rand_uniform(x)", "state 'x'"),
        ("rand_uniform(idx)", "builtin 'idx'"),
    ];
    for (e, what) in cases {
        let src = body(&format!(
            "  param tau : ms = 1 \"t\";\n  state x : 1 = 0 \"x\";\n  dynamics {{ d(x)/dt = ({e} + 0 * tau / (1 ms)) / (1 ms); }}"
        ));
        let d = expect_one_error(&src, draft(), Code::BadSeed, 7, None);
        let f = e.split('(').next().unwrap();
        assert_eq!(d.message, format!("the seed of '{f}' must be a dimensionless parameter name, got {what}"), "{e}");
        assert_eq!(
            d.help.as_deref(),
            Some(format!("declare e.g. param seed : 1 = 1 \"Random seed.\"; and write {f}(seed)").as_str())
        );
        assert_eq!(Code::BadSeed.as_str(), "E0303");
    }
}

#[test]
fn seed_unknown_name_is_unknown_identifier() {
    let src = body("  state x : 1 = 0 \"x\";\n  on when rand_uniform(sed) < 0.5 { x = 1; }");
    let d = expect_one_error(&src, draft(), Code::UnknownIdentifier, 6, None);
    assert_eq!(d.help.as_deref(), Some("did you mean 'seed'?"));
}

#[test]
fn sin_needs_dimensionless_argument() {
    let src = body("  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = sin(v) * (1 mV) / (1 ms) + 0 * rand_uniform(seed) * (1 mV) / (1 ms); }");
    let d = expect_one_error(&src, draft(), Code::NeedDimensionless, 6, None);
    assert_eq!(d.message, "argument of 'sin' must be dimensionless, got voltage [mV]");
    let src = body("  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = cos(t) * (1 mV) / (1 ms) + 0 * rand_uniform(seed) * (1 mV) / (1 ms); }");
    let d = expect_one_error(&src, draft(), Code::NeedDimensionless, 6, None);
    assert_eq!(d.message, "argument of 'cos' must be dimensionless, got time [ms]");
}

#[test]
fn wrong_arity_of_new_functions() {
    let src = body("  state x : 1 = 0 \"x\";\n  on when rand_uniform(seed, seed) < 0.5 { x = sin(1, 2); }");
    let diags = compile_with(&src, draft()).unwrap_err();
    let codes: Vec<Code> = errors(&diags).iter().map(|d| d.code).collect();
    assert_eq!(codes, [Code::WrongArity, Code::WrongArity], "{diags:#?}");
}

#[test]
fn idx_and_pop_size_are_reserved() {
    for n in ["idx", "pop_size", "sin", "cos", "rand_uniform", "rand_normal", "rand_shared"] {
        let src = body(&format!("  param {n} : 1 = 1 \"p\";\n  state x : 1 = rand_uniform(seed) \"x\";"));
        let diags = compile_with(&src, draft()).unwrap_err();
        assert!(diags.iter().any(|d| d.code == Code::ReservedName && d.span.line == 5), "{n}: {diags:#?}");
    }
}

#[test]
fn idx_allowed_in_init_but_t_is_not() {
    let src = body("  state x : mV = 0.5 mV * idx + 1 mV * rand_normal(seed) + 0 mV * pop_size \"x\";");
    let ir = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}")).ir;
    assert_eq!(ir.states[0].dim, Dim::VOLTAGE);
    let src = body("  state x : 1 = 0 * rand_shared(seed) + t / (1 ms) \"x\";");
    let d = expect_one_error(&src, draft(), Code::InitNotConstant, 5, None);
    assert_eq!(d.message, "initial value of state 'x' may only use parameters and literals; 't' is a builtin");
}

#[test]
fn idx_is_dimensionless() {
    let src = body("  state x : mV = 0 mV \"x\";\n  on when idx < 3 ms { x = 0 mV * rand_uniform(seed); }");
    let d = expect_one_error(&src, draft(), Code::DimMismatch, 6, None);
    assert_eq!(d.message, "dimension mismatch in '<': left is dimensionless, right is time [ms]");
}

#[test]
fn seed_only_used_by_rand_is_not_unused() {
    let src = body("  state x : 1 = 0 \"x\";\n  on when rand_uniform(seed) < 0.5 { x = 1; }");
    let c = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}"));
    assert!(c.warnings.is_empty(), "{:#?}", c.warnings);
}

#[test]
fn rand_in_exact_linear_coefficient_is_admissible() {
    let src = skeleton(&format!(
        "{SEED}  param tau : ms = 10 \"t\";\n  state v : mV = 0 mV \"v\";\n  dynamics {{ d(v)/dt = (1 mV * rand_normal(seed) + 1 mV * idx - v) / tau; }}"
    ))
    .replace("solver euler;", "solver exact_linear;");
    let c = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}"));
    assert_eq!(c.ir.solver, Solver::ExactLinear);
}

#[test]
fn latex_of_new_names() {
    let s = v("seed");
    let cases = [
        (call("sin", vec![v("x")]), r"\sin\left(x\right)"),
        (call("cos", vec![v("x")]), r"\cos\left(x\right)"),
        (call("rand_uniform", vec![s.clone()]), r"\mathcal{U}_{[0,1)}\left(\mathrm{seed}\right)"),
        (call("rand_normal", vec![s.clone()]), r"\mathcal{N}_{(0,1)}\left(\mathrm{seed}\right)"),
        (call("rand_shared", vec![s]), r"\mathcal{U}^{\mathrm{shared}}_{[0,1)}\left(\mathrm{seed}\right)"),
        (Expr::Bin(BinOp::Pow, Box::new(call("sin", vec![v("x")])), Box::new(Expr::Num(2.0))), r"{\sin\left(x\right)}^{2}"),
    ];
    for (e, want) in cases {
        assert_eq!(expr_latex(&e), want);
    }
    assert_eq!(var_latex("idx"), r"\mathrm{idx}");
    assert_eq!(var_latex("pop_size"), r"N_{\mathrm{pop}}");
}

#[test]
fn validate_ir_checks_seeds_and_knows_instance_vars() {
    let src = body("  param tau : ms = 1 \"t\";\n  state x : 1 = idx \"x\";\n  on when rand_uniform(seed) < pop_size { x = tau / (1 ms); }");
    let base = compile_with(&src, draft()).unwrap_or_else(|d| panic!("{d:#?}")).ir;
    assert!(validate_ir(&base).is_empty(), "{:?}", validate_ir(&base));
    let mut ir = base.clone();
    ir.states[0].init = call("rand_normal", vec![Expr::Num(3.0)]);
    assert_eq!(validate_ir(&ir), ["seed of 'rand_normal' must be a dimensionless parameter name"]);
    let mut ir = base.clone();
    ir.states[0].init = call("rand_shared", vec![v("tau")]);
    assert_eq!(validate_ir(&ir), ["seed of 'rand_shared' must be a dimensionless parameter name"]);
    let mut ir = base;
    ir.states[0].init = call("rand_uniform", vec![v("x")]);
    assert_eq!(validate_ir(&ir), ["seed of 'rand_uniform' must be a dimensionless parameter name"]);
}
