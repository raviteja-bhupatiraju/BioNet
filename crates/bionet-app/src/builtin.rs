//! Built-in fallback components (until components load from `components/*.bn`). All have complete didactic halves.
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;

pub const LIF_ID: &str = "bionet.lif";
pub const POISSON_ID: &str = "bionet.poisson";
pub const EXP_COND_ID: &str = "bionet.exp_cond";

fn var(s: &str) -> Expr {
    Expr::Var(s.to_string())
}
fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}
fn param(name: &str, dim: Dim, unit: &str, default: f64, range: (f64, f64), doc: &str) -> ParamDecl {
    ParamDecl {
        name: name.to_string(),
        dim,
        unit_label: unit.to_string(),
        default,
        min: Some(range.0),
        max: Some(range.1),
        live: true,
        doc: doc.to_string(),
    }
}
fn port(name: &str, dir: PortDir, ty: PortType) -> PortDecl {
    PortDecl { name: name.to_string(), dir, ty }
}

fn state(name: &str, dim: Dim, unit: &str, init: Expr, doc: &str) -> StateDecl {
    StateDecl { name: name.to_string(), dim, unit_label: unit.to_string(), init, doc: doc.to_string() }
}

#[allow(clippy::too_many_arguments)]
fn didactic(
    one: &str,
    para: &str,
    deriv: &str,
    ground: &str,
    refs: &[&str],
    simplifies: &[&str],
    misc: &[&str],
    exps: &[&str],
) -> Didactic {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    Didactic {
        one_sentence: one.into(),
        paragraph: para.into(),
        derivation: deriv.into(),
        grounding: ground.into(),
        references: v(refs),
        simplifies: v(simplifies),
        elaborates: vec![],
        misconceptions: v(misc),
        experiments: v(exps),
        status: "useful abstraction".into(),
    }
}

fn lif() -> ComponentIr {
    ComponentIr {
        id: LIF_ID.into(),
        name: "lif".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 4,
        params: vec![
            param("tau_m", Dim::TIME, "ms", 20.0, (1.0, 200.0), "Membrane time constant: how fast the voltage relaxes to rest."),
            param("c_m", Dim::CAPACITANCE, "pF", 250.0, (1.0, 10000.0), "Membrane capacitance: converts input current to voltage change."),
            param("v_rest", Dim::VOLTAGE, "mV", -65.0, (-100.0, 0.0), "Resting potential the voltage decays towards without input."),
            param("v_reset", Dim::VOLTAGE, "mV", -70.0, (-100.0, 0.0), "Voltage right after a spike."),
            param("v_th", Dim::VOLTAGE, "mV", -50.0, (-100.0, 20.0), "Spike threshold: crossing it emits a spike."),
            param("t_ref", Dim::TIME, "ms", 2.0, (0.0, 50.0), "Refractory period: time during which the neuron cannot fire again."),
            param("i_e", Dim::CURRENT, "pA", 0.0, (-5000.0, 5000.0), "Constant external input current."),
        ],
        states: vec![state("v", Dim::VOLTAGE, "mV", var("v_rest"), "Membrane potential.")],
        ports: vec![port("i_syn", PortDir::In, PortType::Current), port("spikes", PortDir::Out, PortType::Spikes)],
        odes: vec![Ode {
            state: "v".into(),
            rhs: bin(
                BinOp::Add,
                bin(BinOp::Div, bin(BinOp::Sub, var("v_rest"), var("v")), var("tau_m")),
                bin(BinOp::Div, bin(BinOp::Add, var("i_syn"), var("i_e")), var("c_m")),
            ),
        }],
        solver: Solver::ExactLinear,
        max_dt_ms: 0.5,
        events: vec![EventRule {
            trigger: Trigger::When(Cond::Ge(var("v"), var("v_th"))),
            effects: vec![
                Effect::Assign { state: "v".into(), value: var("v_reset") },
                Effect::Emit { port: "spikes".into() },
                Effect::Refractory { duration: var("t_ref") },
            ],
        }],
        differentiable: Differentiable::None,
        didactic: didactic(
            "A leaky capacitor that fires a spike and resets when its voltage crosses a threshold.",
            "The membrane is an RC circuit: input current charges it, the leak pulls it back to rest. When v reaches v_th the model emits a spike, resets to v_reset and ignores input for t_ref.",
            "C dv/dt = -(C/tau_m)(v - v_rest) + I. For constant I over a step the solution is exact: v(t+dt) = v_inf + (v - v_inf) e^{-dt/tau_m}, v_inf = v_rest + I tau_m/C.",
            "Captures subthreshold integration and firing-rate vs current; omits spike shape, adaptation, dendrites.",
            &["Gerstner et al. 2014, Neuronal Dynamics, ch. 1"],
            &["bionet.adex"],
            &["A spike is the same as an activation"],
            &["f-I curve", "step response"],
        ),
    }
}

fn poisson() -> ComponentIr {
    ComponentIr {
        id: POISSON_ID.into(),
        name: "poisson".into(),
        kind: Kind::Input,
        version: "0.1.0".into(),
        rung: 1,
        params: vec![
            param("rate", Dim::RATE, "1/ms", 0.01, (0.0, 1.0), "Mean firing rate per neuron (0.01 per ms is 10 Hz)."),
            param("t_start", Dim::TIME, "ms", 0.0, (0.0, 1e7), "Time at which the source switches on."),
            param("t_stop", Dim::TIME, "ms", 1e7, (0.0, 1e7), "Time at which the source switches off."),
        ],
        states: vec![],
        ports: vec![port("spikes", PortDir::Out, PortType::Spikes)],
        odes: vec![],
        solver: Solver::ExactLinear,
        max_dt_ms: 1.0,
        events: vec![],
        differentiable: Differentiable::None,
        didactic: didactic(
            "A spike source whose spikes arrive independently at a fixed average rate.",
            "Each time step every unit spikes with probability 1 - exp(-rate dt), independently of the past.",
            "Poisson process: P(no spike in dt) = e^{-rate dt}.",
            "Stand-in for many unobserved background neurons; real spike trains have refractoriness and bursts.",
            &["Dayan & Abbott 2001, ch. 1"],
            &[],
            &["Poisson spikes are perfectly regular at the mean rate"],
            &["ISI histogram"],
        ),
    }
}

fn exp_cond() -> ComponentIr {
    ComponentIr {
        id: EXP_COND_ID.into(),
        name: "exp_cond".into(),
        kind: Kind::Synapse,
        version: "0.1.0".into(),
        rung: 3,
        params: vec![
            param("tau_syn", Dim::TIME, "ms", 5.0, (0.1, 100.0), "Decay time constant of the synaptic conductance."),
            param("e_rev", Dim::VOLTAGE, "mV", 0.0, (-100.0, 50.0), "Reversal potential: 0 mV excites, about -80 mV inhibits."),
        ],
        states: vec![
            state("g", Dim::CONDUCTANCE, "nS", Expr::Num(0.0), "Synaptic conductance."),
            state("w", Dim::CONDUCTANCE, "nS", Expr::Num(0.0), "per-synapse weight, initialised from ProjSpec.weight"),
        ],
        ports: vec![
            port("pre", PortDir::In, PortType::Spikes),
            port("v_post", PortDir::In, PortType::Voltage),
            port("i_syn", PortDir::Out, PortType::Current),
        ],
        odes: vec![Ode { state: "g".into(), rhs: bin(BinOp::Div, Expr::Neg(Box::new(var("g"))), var("tau_syn")) }],
        solver: Solver::ExactLinear,
        max_dt_ms: 0.5,
        events: vec![EventRule { trigger: Trigger::OnPre, effects: vec![Effect::AddTo { state: "g".into(), value: var("w") }] }],
        differentiable: Differentiable::None,
        didactic: didactic(
            "Each presynaptic spike opens channels whose conductance then decays exponentially.",
            "A spike adds w to the conductance g, which decays with tau_syn; the current g (E_rev - v) depends on the membrane voltage.",
            "dg/dt = -g/tau_syn; I = g (E_rev - v).",
            "Approximates AMPA/GABA_A kinetics with one time constant; ignores rise time and saturation.",
            &["Destexhe, Mainen & Sejnowski 1994"],
            &[],
            &["Inhibitory synapses always hyperpolarize"],
            &["PSP vs holding voltage"],
        ),
    }
}

pub fn builtin_components() -> Vec<ComponentIr> {
    vec![lif(), poisson(), exp_cond()]
}
