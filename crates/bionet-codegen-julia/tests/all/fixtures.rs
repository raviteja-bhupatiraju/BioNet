//! Fixture components shared by unit tests (a copy lives in tests/all/fixtures.rs).
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;

fn v(n: &str) -> Expr {
    Expr::Var(n.into())
}
fn num(c: f64) -> Expr {
    Expr::Num(c)
}
fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::Bin(op, Box::new(l), Box::new(r))
}
#[allow(clippy::too_many_arguments)]
fn param(name: &str, dim: Dim, unit: &str, default: f64, min: Option<f64>, max: Option<f64>, live: bool) -> ParamDecl {
    ParamDecl { name: name.into(), dim, unit_label: unit.into(), default, min, max, live, doc: String::new() }
}
fn state(name: &str, dim: Dim, unit: &str, init: Expr) -> StateDecl {
    StateDecl { name: name.into(), dim, unit_label: unit.into(), init, doc: String::new() }
}
fn port(name: &str, dir: PortDir, ty: PortType) -> PortDecl {
    PortDecl { name: name.into(), dir, ty }
}

pub fn lif() -> ComponentIr {
    ComponentIr {
        id: "bionet.test.lif".into(),
        name: "lif".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 4,
        params: vec![
            param("tau_m", Dim::TIME, "ms", 20.0, Some(1.0), Some(200.0), true),
            param("v_rest", Dim::VOLTAGE, "mV", -70.0, Some(-90.0), Some(-40.0), true),
            param("v_reset", Dim::VOLTAGE, "mV", -65.0, Some(-90.0), Some(-40.0), true),
            param("v_th", Dim::VOLTAGE, "mV", -50.0, Some(-70.0), Some(-20.0), true),
            param("c_m", Dim::CAPACITANCE, "pF", 250.0, Some(10.0), Some(1000.0), false),
            param("t_ref", Dim::TIME, "ms", 2.0, Some(0.0), Some(20.0), true),
        ],
        states: vec![state("v", Dim::VOLTAGE, "mV", v("v_rest"))],
        ports: vec![port("i_syn", PortDir::In, PortType::Current), port("spikes", PortDir::Out, PortType::Spikes)],
        odes: vec![Ode {
            state: "v".into(),
            rhs: bin(
                BinOp::Add,
                bin(BinOp::Div, bin(BinOp::Sub, v("v_rest"), v("v")), v("tau_m")),
                bin(BinOp::Div, v("i_syn"), v("c_m")),
            ),
        }],
        solver: Solver::ExactLinear,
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
        didactic: Didactic { one_sentence: "Leaky integrate-and-fire neuron.".into(), ..Default::default() },
    }
}

pub fn exp_cond() -> ComponentIr {
    ComponentIr {
        id: "bionet.syn.exp_cond".into(),
        name: "exp_cond".into(),
        kind: Kind::Synapse,
        version: "0.1.0".into(),
        rung: 3,
        params: vec![
            param("tau_syn", Dim::TIME, "ms", 5.0, Some(0.1), Some(100.0), true),
            param("w", Dim::CONDUCTANCE, "nS", 1.0, Some(0.0), Some(100.0), true),
        ],
        states: vec![state("g", Dim::CONDUCTANCE, "nS", num(0.0))],
        ports: vec![port("g", PortDir::Out, PortType::Conductance)],
        odes: vec![Ode { state: "g".into(), rhs: bin(BinOp::Div, Expr::Neg(Box::new(v("g"))), v("tau_syn")) }],
        solver: Solver::ExactLinear,
        max_dt_ms: 1.0,
        events: vec![EventRule { trigger: Trigger::OnPre, effects: vec![Effect::AddTo { state: "g".into(), value: v("w") }] }],
        differentiable: Differentiable::None,
        didactic: Didactic { one_sentence: "Exponentially decaying synaptic conductance.".into(), ..Default::default() },
    }
}

pub fn izh() -> ComponentIr {
    let v_rhs = bin(
        BinOp::Add,
        bin(
            BinOp::Sub,
            bin(
                BinOp::Add,
                bin(
                    BinOp::Add,
                    bin(BinOp::Mul, num(0.04), bin(BinOp::Pow, v("v"), num(2.0))),
                    bin(BinOp::Mul, num(5.0), v("v")),
                ),
                num(140.0),
            ),
            v("u"),
        ),
        v("i_in"),
    );
    let u_rhs = bin(BinOp::Mul, v("a"), bin(BinOp::Sub, bin(BinOp::Mul, v("b"), v("v")), v("u")));
    ComponentIr {
        id: "bionet.test.izh".into(),
        name: "izh".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 2,
        params: vec![
            param("a", Dim::RATE, "1/ms", 0.02, None, None, true),
            param("b", Dim::NONE, "", 0.2, None, None, true),
            param("c", Dim::VOLTAGE, "mV", -65.0, None, None, false),
            param("d", Dim::VOLTAGE, "mV", 8.0, None, None, false),
            param("v_peak", Dim::VOLTAGE, "mV", 30.0, None, None, true),
        ],
        states: vec![
            state("v", Dim::VOLTAGE, "mV", num(-65.0)),
            state("u", Dim::VOLTAGE, "mV", bin(BinOp::Mul, v("b"), v("v"))),
        ],
        ports: vec![port("i_in", PortDir::In, PortType::Current), port("spikes", PortDir::Out, PortType::Spikes)],
        odes: vec![Ode { state: "v".into(), rhs: v_rhs }, Ode { state: "u".into(), rhs: u_rhs }],
        solver: Solver::Rk4,
        max_dt_ms: 0.1,
        events: vec![EventRule {
            trigger: Trigger::When(Cond::Ge(v("v"), v("v_peak"))),
            effects: vec![
                Effect::Assign { state: "v".into(), value: v("c") },
                Effect::AddTo { state: "u".into(), value: v("d") },
                Effect::Emit { port: "spikes".into() },
            ],
        }],
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}

/// CONTRACT A1 fixtures, compiled from `.bn` by `bionet-dsl` (end-to-end).
fn from_bn(file: &str) -> ComponentIr {
    let path = format!("{}/tests/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    let src = std::fs::read_to_string(&path).expect("read fixture").replace("\r\n", "\n");
    match bionet_dsl::compile_with(&src, bionet_dsl::Options { require_complete: false }) {
        Ok(c) => {
            assert!(c.warnings.is_empty(), "{file}: {:?}", c.warnings);
            c.ir
        }
        Err(d) => panic!("{file}:\n{}", bionet_dsl::render_diagnostics(&src, file, &d)),
    }
}

pub fn rng_events() -> ComponentIr {
    from_bn("rng_events.bn")
}

pub fn noisy_lif() -> ComponentIr {
    from_bn("noisy_lif.bn")
}

/// CONTRACT A4 fixtures (plasticity, one instance per synapse).
pub fn stdp_add() -> ComponentIr {
    from_bn("stdp_add.bn")
}

pub fn stdp_curr() -> ComponentIr {
    from_bn("stdp_curr.bn")
}
