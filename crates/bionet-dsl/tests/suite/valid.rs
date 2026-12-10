use super::common::*;
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use bionet_dsl::{check, compile, compile_with, incomplete_fields, units, validate_ir, Code, Span};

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
#[allow(clippy::too_many_arguments)]
fn param(name: &str, dim: Dim, label: &str, default: f64, min: Option<f64>, max: Option<f64>, live: bool, doc: &str) -> ParamDecl {
    ParamDecl { name: name.into(), dim, unit_label: label.into(), default, min, max, live, doc: doc.into() }
}

#[test]
fn lif_compiles_to_expected_ir() {
    let got = compile(LIF).unwrap().ir;
    let expected = ComponentIr {
        id: "test.lif".into(),
        name: "lif".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 4,
        params: vec![
            param("tau_m", Dim::TIME, "ms", 20.0, Some(1.0), Some(200.0), true, "Membrane time constant (tau_m = R_m C_m)."),
            param("c_m", Dim::CAPACITANCE, "pF", 250.0, Some(10.0), Some(1000.0), true, "Membrane capacitance."),
            param("v_rest", Dim::VOLTAGE, "mV", -65.0, Some(-90.0), Some(-40.0), true, "Resting potential (leak reversal)."),
            param("v_reset", Dim::VOLTAGE, "mV", -65.0, Some(-90.0), Some(-40.0), true, "Voltage the membrane is reset to after a spike."),
            param("v_th", Dim::VOLTAGE, "mV", -50.0, Some(-70.0), Some(0.0), true, "Spike threshold."),
            param("t_ref", Dim::TIME, "ms", 2.0, Some(0.0), Some(50.0), false, "Absolute refractory period."),
        ],
        states: vec![StateDecl {
            name: "v".into(),
            dim: Dim::VOLTAGE,
            unit_label: "mV".into(),
            init: v("v_rest"),
            doc: "Membrane potential.".into(),
        }],
        ports: vec![
            PortDecl { name: "i_syn".into(), dir: PortDir::In, ty: PortType::Current },
            PortDecl { name: "spikes".into(), dir: PortDir::Out, ty: PortType::Spikes },
        ],
        odes: vec![Ode {
            state: "v".into(),
            rhs: bin(
                BinOp::Add,
                bin(BinOp::Div, bin(BinOp::Sub, v("v_rest"), v("v")), v("tau_m")),
                bin(BinOp::Div, v("i_syn"), v("c_m")),
            ),
        }],
        solver: Solver::ExpEuler,
        max_dt_ms: 0.5,
        events: vec![EventRule {
            trigger: Trigger::When(Cond::Ge(v("v"), v("v_th"))),
            effects: vec![
                Effect::Assign { state: "v".into(), value: v("v_reset") },
                Effect::Emit { port: "spikes".into() },
                Effect::Refractory { duration: v("t_ref") },
            ],
        }],
        differentiable: Differentiable::None,
        didactic: Didactic {
            one_sentence: "A leaky capacitor that emits a spike and resets whenever its voltage crosses a threshold.".into(),
            paragraph: "The membrane is modelled as a capacitor C_m in parallel with a leak resistance R_m. Input current charges the capacitor while the leak pulls the voltage back to rest. Spike generation is not modelled biophysically: crossing v_th is declared a spike, the voltage is reset and held for a refractory period.".into(),
            derivation: "Kirchhoff's current law for the membrane: C_m dv/dt = -(v - v_rest)/R_m + I. Divide by C_m and use tau_m = R_m C_m to get dv/dt = (v_rest - v)/tau_m + I/C_m.".into(),
            grounding: "Captures subthreshold integration and leak of real neurons; omits spike shape, adaptation, dendrites and ion-channel dynamics. Threshold and reset are phenomenological.".into(),
            references: vec!["Lapicque 1907".into(), "Gerstner, Kistler, Naud, Paninski 2014, Neuronal Dynamics, ch. 1".into()],
            simplifies: vec!["bionet.adex".into()],
            elaborates: vec![],
            misconceptions: vec!["A spike is the same as an activation value in an artificial neural network.".into()],
            experiments: vec!["Inject a constant current step and find the smallest current that makes the neuron fire (rheobase).".into()],
            status: "useful abstraction".into(),
        },
    };
    assert_eq!(got, expected);
}

#[test]
fn lif_has_no_warnings() {
    assert!(compile(LIF).unwrap().warnings.is_empty());
}

#[test]
fn lif_incomplete_fields_empty() {
    let ir = compile(LIF).unwrap().ir;
    assert!(incomplete_fields(&ir).is_empty());
}

#[test]
fn lif_validate_ir_clean() {
    let ir = compile(LIF).unwrap().ir;
    assert!(validate_ir(&ir).is_empty());
}

#[test]
fn lif_json_roundtrip() {
    let ir = compile(LIF).unwrap().ir;
    let s = serde_json::to_string(&ir).unwrap();
    let back: ComponentIr = serde_json::from_str(&s).unwrap();
    assert_eq!(back, ir);
}

#[test]
fn lif_deterministic() {
    assert_eq!(compile(LIF).unwrap(), compile(LIF).unwrap());
}

#[test]
fn units_demo_values() {
    let ir = compile(UNITS_DEMO).unwrap().ir;
    assert_eq!(ir.rung, 0);
    assert_eq!(ir.solver, Solver::Rk4);
    assert_eq!(ir.differentiable, Differentiable::Surrogate);
    assert_close(ir.max_dt_ms, 0.1);
    // (name, dim, label, default, min, max, live)
    type Row<'a> = (&'a str, Dim, &'a str, f64, Option<f64>, Option<f64>, bool);
    let expect: Vec<Row> = vec![
        ("tau", Dim::TIME, "s", 20.0, Some(1.0), Some(1000.0), false),
        ("i0", Dim::CURRENT, "nA", 500.0, None, None, false),
        ("g_l", Dim::CONDUCTANCE, "uS", 10.0, None, None, false),
        ("c", Dim::CAPACITANCE, "nF", 200.0, None, None, false),
        ("rate", Dim::RATE, "Hz", 0.01, Some(0.0), None, true),
        ("f_max", Dim::RATE, "kHz", 0.2, None, None, false),
        ("e_l", Dim::VOLTAGE, "V", -70.0, None, None, false),
        ("k", Dim::NONE, "dimensionless", 2.0, None, None, false),
        ("drift", Dim([-1, 1, 0]), "mV/ms", 0.0, None, None, false),
    ];
    assert_eq!(ir.params.len(), expect.len());
    for (p, e) in ir.params.iter().zip(&expect) {
        assert_eq!(p.name, e.0);
        assert_eq!(p.dim, e.1, "{}", p.name);
        assert_eq!(p.unit_label, e.2);
        assert_close(p.default, e.3);
        assert_eq!(p.min.is_some(), e.4.is_some(), "{}", p.name);
        if let (Some(a), Some(b)) = (p.min, e.4) {
            assert_close(a, b);
        }
        assert_eq!(p.max.is_some(), e.5.is_some(), "{}", p.name);
        if let (Some(a), Some(b)) = (p.max, e.5) {
            assert_close(a, b);
        }
        assert_eq!(p.live, e.6, "{}", p.name);
    }
    assert_eq!(ir.states[0].name, "v");
    assert_eq!(ir.states[0].dim, Dim::VOLTAGE);
    assert_eq!(ir.states[0].unit_label, "mV");
    assert_eq!(ir.states[0].init, v("e_l"));
    assert_eq!(ir.states[1].name, "r");
    assert_eq!(ir.states[1].dim, Dim::RATE);
    assert_eq!(ir.states[1].unit_label, "Hz");
    assert_eq!(ir.states[1].init, num(0.0));
}

#[test]
fn units_demo_shapes() {
    let ir = compile(UNITS_DEMO).unwrap().ir;
    assert_eq!(
        ir.odes[0].rhs,
        bin(
            BinOp::Add,
            bin(
                BinOp::Div,
                bin(BinOp::Add, bin(BinOp::Mul, v("g_l"), bin(BinOp::Sub, v("e_l"), v("v"))), v("i0")),
                v("c")
            ),
            v("drift")
        )
    );
    let inner = bin(
        BinOp::Mul,
        bin(BinOp::Mul, v("k"), v("rate")),
        call("sigmoid", vec![bin(BinOp::Div, bin(BinOp::Sub, v("v"), v("e_l")), num(1.0))]),
    );
    assert_eq!(
        ir.odes[1].rhs,
        bin(BinOp::Div, bin(BinOp::Sub, call("min", vec![v("f_max"), inner]), v("r")), v("tau"))
    );
    assert_eq!(
        ir.events[0],
        EventRule {
            trigger: Trigger::OnInputSpike("drive".into()),
            effects: vec![Effect::AddTo { state: "v".into(), value: num(2.0) }]
        }
    );
    assert_eq!(
        ir.events[1],
        EventRule {
            trigger: Trigger::When(Cond::And(
                Box::new(Cond::Ge(v("v"), neg(num(50.0)))),
                Box::new(Cond::Not(Box::new(Cond::Gt(v("r"), v("f_max")))))
            )),
            effects: vec![
                Effect::Assign {
                    state: "v".into(),
                    value: Expr::If(
                        Box::new(Cond::Gt(v("v"), num(0.0))),
                        Box::new(v("e_l")),
                        Box::new(bin(BinOp::Sub, v("e_l"), num(5.0)))
                    )
                },
                Effect::Emit { port: "spikes".into() },
                Effect::Refractory { duration: num(2.0) },
            ]
        }
    );
}

#[test]
fn units_demo_no_warnings() {
    assert!(compile(UNITS_DEMO).unwrap().warnings.is_empty());
}

#[test]
fn draft_mode_accepts_missing_docs() {
    let src = skeleton("  param a : ms = 1;\n  state v : mV = 0 mV;\n  dynamics { d(v)/dt = 0 mV / a; }");
    compile_with(&src, draft()).unwrap();
    let diags = compile(&src).unwrap_err();
    let errs = errors(&diags);
    assert_eq!(errs.len(), 9, "{diags:#?}");
    assert_eq!(errs.iter().filter(|e| e.code == Code::MissingDidactic).count(), 7);
    for e in errs.iter().filter(|e| e.code == Code::MissingDidactic) {
        assert_eq!((e.span.line, e.span.col), (1, 11));
    }
    let keys: Vec<&str> = errs
        .iter()
        .filter(|e| e.code == Code::MissingDidactic)
        .map(|e| e.message.rsplit('\'').nth(1).unwrap())
        .collect();
    assert_eq!(keys, ["one", "paragraph", "derivation", "grounding", "ref", "misconception", "status"]);
    let pd: Vec<_> = errs.iter().filter(|e| e.code == Code::MissingParamDoc).collect();
    assert_eq!((pd.len(), pd[0].span.line, pd[0].span.col), (1, 4, 9));
    let sd: Vec<_> = errs.iter().filter(|e| e.code == Code::MissingStateDoc).collect();
    assert_eq!((sd.len(), sd[0].span.line, sd[0].span.col), (1, 5, 9));
}

#[test]
fn unused_param_warning() {
    let c = compile_with(&skeleton("  param a : ms = 1 \"a\";"), draft()).unwrap();
    assert_eq!(c.warnings.len(), 1);
    assert_eq!((c.warnings[0].code, c.warnings[0].span.line, c.warnings[0].span.col), (Code::UnusedParam, 4, 9));
}

#[test]
fn unused_input_warning() {
    let c = compile_with(&skeleton("  port in x : Current;"), draft()).unwrap();
    assert_eq!(c.warnings.len(), 1);
    assert_eq!((c.warnings[0].code, c.warnings[0].span.line, c.warnings[0].span.col), (Code::UnusedInput, 4, 11));
}

#[test]
fn unbound_output_warning() {
    let c = compile_with(&skeleton("  port out o : Current;"), draft()).unwrap();
    assert_eq!(c.warnings.len(), 1);
    assert_eq!(c.warnings[0].code, Code::UnboundOutput);
    assert_eq!(
        c.warnings[0].message,
        "output port 'o' of type Current is not bound to a state"
    );
    assert_eq!(
        c.warnings[0].help.as_deref(),
        Some("declare a state named 'o' with dimension current [pA]; code generation rejects unbound output ports")
    );
    assert_eq!((c.warnings[0].span.line, c.warnings[0].span.col), (4, 12));
}

// 75
#[test]
fn bound_output_port_compiles_clean() {
    let a = skeleton(
        "  param tau : ms = 5 \"Decay.\";\n  state i_out : pA = 0 pA \"Output current.\";\n  port out i_out : Current;\n  dynamics { d(i_out)/dt = -i_out / tau; }",
    );
    let b = skeleton(
        "  param tau : ms = 5 \"Decay.\";\n  port out i_out : Current;\n  state i_out : pA = 0 pA \"Output current.\";\n  dynamics { d(i_out)/dt = -i_out / tau; }",
    );
    let mut irs = Vec::new();
    for src in [&a, &b] {
        let c = compile_with(src, draft()).unwrap();
        assert!(c.warnings.is_empty(), "{:?}", c.warnings);
        assert_eq!(
            c.ir.states,
            vec![StateDecl {
                name: "i_out".into(),
                dim: Dim::CURRENT,
                unit_label: "pA".into(),
                init: Expr::Num(0.0),
                doc: "Output current.".into()
            }]
        );
        assert_eq!(c.ir.ports, vec![PortDecl { name: "i_out".into(), dir: PortDir::Out, ty: PortType::Current }]);
        assert!(validate_ir(&c.ir).is_empty());
        irs.push(c.ir);
    }
    assert_eq!(irs[0], irs[1]);
}

// 76
#[test]
fn name_length_64_ok() {
    let src = skeleton(&format!("  param {} : ms = 1 \"x\";", "a".repeat(64)));
    let c = compile_with(&src, draft()).unwrap();
    assert_eq!(c.warnings.len(), 1, "{:?}", c.warnings);
    assert_eq!(c.warnings[0].code, Code::UnusedParam);
}

// 82
#[test]
fn exact_linear_allows_params_inputs_dt() {
    let src = skeleton(
        "  param tau : ms = 10 \"tau\";\n  param c : pF = 100 \"c\";\n  port in i_in : Current;\n  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = -v / tau + i_in / c + v * dt / (tau * tau); }",
    )
    .replace("solver euler;", "solver exact_linear;");
    let c = compile_with(&src, draft()).unwrap();
    assert!(c.warnings.is_empty(), "{:?}", c.warnings);
}

const SYNAPSE: &str = "component syn : synapse {
  id \"bionet.test.syn\"; version \"0.0.1\"; rung 1;
  solver exact_linear; max_dt 0.1 ms;
  param tau : ms = 5 \"Decay.\";
  param w : nS = 1 [0 ..] live \"Weight.\";
  state g : nS = 0 nS \"Conductance.\";
  port in pre_spk : Spikes;
  dynamics { d(g)/dt = -g/tau; }
  on pre { g += w; }
  on spike pre_spk { g += w; }
}
";

#[test]
fn synapse_on_pre_ok() {
    let ir = compile_with(SYNAPSE, draft()).unwrap().ir;
    assert_eq!(ir.events[0].trigger, Trigger::OnPre);
    assert_eq!(ir.events[1].trigger, Trigger::OnInputSpike("pre_spk".into()));
    assert_eq!(ir.events[0].effects, vec![Effect::AddTo { state: "g".into(), value: v("w") }]);
    assert_eq!(ir.events[1].effects, vec![Effect::AddTo { state: "g".into(), value: v("w") }]);
    assert_eq!(ir.solver, Solver::ExactLinear);
}

#[test]
fn builtins_t_dt() {
    let src = skeleton("  state v : mV = 0 mV \"v\";\n  dynamics { d(v)/dt = (1 mV) * heaviside(t - 5 ms) / dt; }");
    compile_with(&src, draft()).unwrap();
}

#[test]
fn pow_rules_ok() {
    let src = skeleton(
        "  param a : mV = 1 \"a\";\n  state v : dimensionless = (a / (1 mV))^2.5 + pow(a, 2) / (1 mV)^2 + sqrt(a^2) / a \"v\";",
    );
    compile_with(&src, draft()).unwrap();
}

#[test]
fn check_fn_matches_compile() {
    assert!(check(LIF).is_empty());
    let bad = include_str!("../fixtures/invalid/dim_mismatch.bn");
    let d = check(bad);
    assert_eq!(errors(&d).len(), 1);
}

#[test]
fn parse_unit_for_gui() {
    let ir = compile(UNITS_DEMO).unwrap().ir;
    let src = [0.02, 0.5, 0.01, 0.2, 10.0, 0.2, -0.07, 2.0, 0.0];
    assert_eq!(ir.params.len(), src.len());
    for (p, s) in ir.params.iter().zip(src) {
        assert_close(units::from_internal(p.default, &p.unit_label).unwrap(), s);
    }
}

#[test]
fn spans_are_plain_data() {
    let _ = Span::default();
}
