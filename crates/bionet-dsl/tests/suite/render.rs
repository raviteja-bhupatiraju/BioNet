use super::common::*;
use bionet_core::ir::*;
use bionet_dsl::compile;
use bionet_dsl::render::*;

fn v(n: &str) -> Expr {
    Expr::Var(n.to_string())
}
fn num(x: f64) -> Expr {
    Expr::Num(x)
}
fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}
fn neg(a: Expr) -> Expr {
    Expr::Neg(Box::new(a))
}
fn call(f: &str, args: Vec<Expr>) -> Expr {
    Expr::Call(f.to_string(), args)
}
fn gt(a: Expr, b: Expr) -> Cond {
    Cond::Gt(a, b)
}
fn lt(a: Expr, b: Expr) -> Cond {
    Cond::Lt(a, b)
}
fn iff(c: Cond, a: Expr, b: Expr) -> Expr {
    Expr::If(Box::new(c), Box::new(a), Box::new(b))
}

#[test]
fn lif_equations_text() {
    let ir = compile(LIF).unwrap().ir;
    assert_eq!(
        equations(&ir).text,
        [
            "d(v)/dt = (v_rest - v) / tau_m + i_syn / c_m",
            "when v >= v_th: v = v_reset; emit spikes; refractory t_ref"
        ]
    );
}

#[test]
fn lif_equations_latex() {
    let ir = compile(LIF).unwrap().ir;
    assert_eq!(
        equations(&ir).latex,
        [
            r"\frac{\mathrm{d}v}{\mathrm{d}t} = \frac{v_{\mathrm{rest}} - v}{\tau_{m}} + \frac{i_{\mathrm{syn}}}{c_{m}}",
            r"\text{when}\ v \ge v_{\mathrm{th}}:\quad v \leftarrow v_{\mathrm{reset}};\ \text{emit}\ \mathrm{spikes};\ \text{refractory}\ t_{\mathrm{ref}}"
        ]
    );
}

#[test]
fn units_demo_equations_text() {
    let ir = compile(UNITS_DEMO).unwrap().ir;
    assert_eq!(
        equations(&ir).text,
        [
            "d(v)/dt = (g_l * (e_l - v) + i0) / c + drift",
            "d(r)/dt = (min(f_max, k * rate * sigmoid((v - e_l) / 1)) - r) / tau",
            "on spike drive: v += 2",
            "when v >= -50 and not r > f_max: v = if v > 0 then e_l else e_l - 5; emit spikes; refractory 2"
        ]
    );
}

#[test]
fn text_parens() {
    let (x, a, b, c) = (v("x"), v("a"), v("b"), v("c"));
    let cases: Vec<(Expr, &str)> = vec![
        (bin(BinOp::Pow, x.clone(), num(2.0)), "x^2"),
        (neg(bin(BinOp::Pow, x.clone(), num(2.0))), "-x^2"),
        (bin(BinOp::Pow, neg(x.clone()), num(2.0)), "(-x)^2"),
        (bin(BinOp::Pow, x.clone(), neg(num(2.0))), "x^-2"),
        (bin(BinOp::Pow, bin(BinOp::Pow, a.clone(), b.clone()), c.clone()), "(a^b)^c"),
        (bin(BinOp::Pow, a.clone(), bin(BinOp::Pow, b.clone(), c.clone())), "a^b^c"),
        (bin(BinOp::Sub, a.clone(), bin(BinOp::Sub, b.clone(), c.clone())), "a - (b - c)"),
        (bin(BinOp::Sub, bin(BinOp::Sub, a.clone(), b.clone()), c.clone()), "a - b - c"),
        (bin(BinOp::Mul, a.clone(), bin(BinOp::Div, b.clone(), c.clone())), "a * (b / c)"),
        (bin(BinOp::Div, bin(BinOp::Mul, a.clone(), b.clone()), c.clone()), "a * b / c"),
        (neg(neg(x.clone())), "-(-x)"),
        (neg(bin(BinOp::Add, a.clone(), b.clone())), "-(a + b)"),
        (bin(BinOp::Add, a.clone(), neg(b.clone())), "a + -b"),
        (call("max", vec![a.clone(), b.clone()]), "max(a, b)"),
        (iff(gt(x.clone(), num(0.0)), a.clone(), b.clone()), "if x > 0 then a else b"),
        (
            bin(BinOp::Add, iff(gt(x.clone(), num(0.0)), a.clone(), b.clone()), c.clone()),
            "(if x > 0 then a else b) + c",
        ),
        (num(-5.0), "-5"),
        (bin(BinOp::Pow, num(-5.0), num(2.0)), "(-5)^2"),
    ];
    for (e, want) in cases {
        assert_eq!(expr_text(&e), want);
    }
}

#[test]
fn cond_text_parens() {
    let (a, b, c, x) = (v("a"), v("b"), v("c"), v("x"));
    let c1 = Cond::And(
        Box::new(Cond::Or(Box::new(lt(a.clone(), b.clone())), Box::new(lt(c.clone(), x)))),
        Box::new(Cond::Not(Box::new(lt(a.clone(), c.clone())))),
    );
    assert_eq!(cond_text(&c1), "(a < b or c < x) and not a < c");
    let c2 = Cond::Not(Box::new(Cond::And(Box::new(lt(a, b.clone())), Box::new(lt(b, c)))));
    assert_eq!(cond_text(&c2), "not (a < b and b < c)");
}

#[test]
fn latex_cases() {
    let (x, a, b) = (v("x"), v("a"), v("b"));
    let cases: Vec<(Expr, &str)> = vec![
        (bin(BinOp::Div, a.clone(), b.clone()), r"\frac{a}{b}"),
        (bin(BinOp::Mul, a.clone(), b.clone()), r"a \cdot b"),
        (call("exp", vec![x.clone()]), r"\exp\left(x\right)"),
        (call("sqrt", vec![x.clone()]), r"\sqrt{x}"),
        (call("abs", vec![x.clone()]), r"\left|x\right|"),
        (call("sigmoid", vec![x.clone()]), r"\sigma\left(x\right)"),
        (call("heaviside", vec![x.clone()]), r"\Theta\left(x\right)"),
        (call("clamp", vec![x.clone(), a.clone(), b.clone()]), r"\operatorname{clamp}\left(x, a, b\right)"),
        (bin(BinOp::Pow, bin(BinOp::Div, a.clone(), b.clone()), num(2.0)), r"{\left(\frac{a}{b}\right)}^{2}"),
        (bin(BinOp::Pow, x.clone(), num(2.0)), r"{x}^{2}"),
        (call("pow", vec![x.clone(), num(2.0)]), r"{x}^{2}"),
        (neg(bin(BinOp::Add, a.clone(), b.clone())), r"-\left(a + b\right)"),
        (
            iff(gt(x.clone(), num(0.0)), a.clone(), b.clone()),
            r"\begin{cases} a & \text{if } x > 0 \\ b & \text{otherwise} \end{cases}",
        ),
        (bin(BinOp::Mul, a.clone(), neg(b.clone())), r"a \cdot \left(-b\right)"),
        (call("tan", vec![x.clone()]), r"\operatorname{tan}\left(x\right)"),
    ];
    for (e, want) in cases {
        assert_eq!(expr_latex(&e), want);
    }
}

#[test]
fn var_latex_cases() {
    let cases = [
        ("t", "t"),
        ("dt", r"\Delta t"),
        ("tau_m", r"\tau_{m}"),
        ("v", "v"),
        ("v_rest", r"v_{\mathrm{rest}}"),
        ("g_ampa_max", r"g_{\mathrm{ampa\_max}}"),
        ("alpha", r"\alpha"),
        ("gain", r"\mathrm{gain}"),
        ("x_", r"\mathrm{x\_}"),
        ("_x", r"\mathrm{\_x}"),
        ("tau_alpha", r"\tau_{\alpha}"),
        ("Delta", r"\Delta"),
        ("spikes", r"\mathrm{spikes}"),
    ];
    for (n, want) in cases {
        assert_eq!(var_latex(n), want, "{n}");
    }
}

#[test]
fn effect_and_trigger_latex() {
    assert_eq!(effect_latex(&Effect::AddTo { state: "g".into(), value: v("w") }), r"g \leftarrow g + w");
    assert_eq!(
        effect_latex(&Effect::AddTo { state: "g".into(), value: bin(BinOp::Sub, v("a"), v("b")) }),
        r"g \leftarrow g + \left(a - b\right)"
    );
    assert_eq!(trigger_latex(&Trigger::OnPre), r"\text{on pre}");
    assert_eq!(trigger_latex(&Trigger::OnInputSpike("s".into())), r"\text{on spike}\ s");
    assert_eq!(event_text(&EventRule { trigger: Trigger::OnPost, effects: vec![] }), "on post:");
}

#[test]
fn validate_ir_catches_foreign_ir() {
    use bionet_dsl::validate_ir;
    let base = compile(LIF).unwrap().ir;
    let mut ir = base.clone();
    ir.odes[0].rhs = call("tan", vec![v("v")]);
    assert_eq!(validate_ir(&ir), ["function 'tan' is not allowed"]);
    let mut ir = base.clone();
    ir.odes[0].rhs = v("zz");
    assert_eq!(validate_ir(&ir), ["unknown variable 'zz'"]);
    let mut ir = base;
    ir.events[0].effects.push(Effect::Emit { port: "i_syn".into() });
    assert!(validate_ir(&ir).contains(&"'i_syn' is not an output spike port".to_string()));
}
