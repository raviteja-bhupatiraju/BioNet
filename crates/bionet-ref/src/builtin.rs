//! Built-in component ids and fixture `ComponentIr` builders (plan section 5).
use bionet_core::ir::*;
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;

pub const LIF_ID: &str = "bionet.lif";
pub const POISSON_ID: &str = "bionet.poisson";
pub const EXP_COND_ID: &str = "bionet.exp_cond";
pub const EXP_COND_STDP_ID: &str = "bionet.exp_cond_stdp";
pub const SINGLE_SPIKE_ID: &str = "bionet.single_spike";
pub const REGULAR_INPUT_ID: &str = "bionet.regular_input";
pub const ADAPTIVE_LIF_ID: &str = "bionet.adaptive_lif";
pub const EXP_CURR_ID: &str = "bionet.exp_curr";
pub const EXP_CURR_INH_ID: &str = "bionet.exp_curr_inh";

fn num(x: f64) -> Expr {
    Expr::Num(x)
}
fn var(s: &str) -> Expr {
    Expr::Var(s.to_string())
}
fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}
fn neg(a: Expr) -> Expr {
    Expr::Neg(Box::new(a))
}
fn param(name: &str, dim: Dim, unit: &str, default: f64, min: f64, max: f64, doc: &str) -> ParamDecl {
    ParamDecl {
        name: name.to_string(),
        dim,
        unit_label: unit.to_string(),
        default,
        min: Some(min),
        max: Some(max),
        live: true,
        doc: doc.to_string(),
    }
}
fn state(name: &str, dim: Dim, unit: &str, init: Expr, doc: &str) -> StateDecl {
    StateDecl { name: name.to_string(), dim, unit_label: unit.to_string(), init, doc: doc.to_string() }
}
fn port(name: &str, dir: PortDir, ty: PortType) -> PortDecl {
    PortDecl { name: name.to_string(), dir, ty }
}
fn ode(s: &str, rhs: Expr) -> Ode {
    Ode { state: s.to_string(), rhs }
}
fn assign(s: &str, value: Expr) -> Effect {
    Effect::Assign { state: s.to_string(), value }
}
fn add_to(s: &str, value: Expr) -> Effect {
    Effect::AddTo { state: s.to_string(), value }
}
fn strs(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}
fn clamp_w(w_expr: Expr) -> Expr {
    Expr::Call("clamp".to_string(), vec![w_expr, var("w_min"), var("w_max")])
}

fn base(id: &str, kind: Kind, rung: u8, max_dt_ms: f64) -> ComponentIr {
    let name = id.rsplit('.').next().unwrap_or(id).to_string();
    ComponentIr {
        id: id.to_string(),
        name,
        kind,
        version: "0.1.0".to_string(),
        rung,
        params: vec![],
        states: vec![],
        ports: vec![],
        odes: vec![],
        solver: Solver::ExactLinear,
        max_dt_ms,
        events: vec![],
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}

pub fn lif() -> ComponentIr {
    let mut c = base(LIF_ID, Kind::Neuron, 4, 0.5);
    c.params = vec![
        param("tau_m", Dim::TIME, "ms", 20.0, 1.0, 200.0, "membrane time constant"),
        param("c_m", Dim::CAPACITANCE, "pF", 250.0, 1.0, 10000.0, "membrane capacitance"),
        param("v_rest", Dim::VOLTAGE, "mV", -65.0, -100.0, 0.0, "resting potential"),
        param("v_reset", Dim::VOLTAGE, "mV", -70.0, -100.0, 0.0, "reset potential after a spike"),
        param("v_th", Dim::VOLTAGE, "mV", -50.0, -100.0, 20.0, "spike threshold"),
        param("t_ref", Dim::TIME, "ms", 2.0, 0.0, 50.0, "absolute refractory period"),
        param("i_e", Dim::CURRENT, "pA", 0.0, -5000.0, 5000.0, "constant external current"),
    ];
    c.states = vec![state("v", Dim::VOLTAGE, "mV", var("v_rest"), "membrane potential")];
    c.ports = vec![port("i_syn", PortDir::In, PortType::Current), port("spikes", PortDir::Out, PortType::Spikes)];
    let lhs = bin(BinOp::Div, bin(BinOp::Sub, var("v_rest"), var("v")), var("tau_m"));
    let rhs = bin(BinOp::Div, bin(BinOp::Add, var("i_syn"), var("i_e")), var("c_m"));
    c.odes = vec![ode("v", bin(BinOp::Add, lhs, rhs))];
    c.events = vec![EventRule {
        trigger: Trigger::When(Cond::Ge(var("v"), var("v_th"))),
        effects: vec![assign("v", var("v_reset")), Effect::Emit { port: "spikes".to_string() }, Effect::Refractory { duration: var("t_ref") }],
    }];
    c.didactic = Didactic {
        one_sentence: "A leaky capacitor that fires a spike and resets when its voltage crosses a threshold.".into(),
        paragraph: "The membrane is an RC circuit: input current charges it, the leak pulls it back to rest. When v reaches v_th the model emits a spike, resets to v_reset and ignores input for t_ref.".into(),
        derivation: "C dv/dt = -(C/tau_m)(v - v_rest) + I. For constant I over a step the solution is exact: v(t+dt) = v_inf + (v - v_inf) e^{-dt/tau_m}, v_inf = v_rest + I tau_m/C.".into(),
        grounding: "Captures subthreshold integration and firing-rate vs current; omits spike shape, adaptation, dendrites.".into(),
        references: strs(&["Gerstner et al. 2014, Neuronal Dynamics, ch. 1"]),
        simplifies: strs(&["bionet.adex"]),
        elaborates: vec![],
        misconceptions: strs(&["A spike is the same as an activation"]),
        experiments: strs(&["f-I curve", "step response"]),
        status: "useful abstraction".into(),
    };
    c
}

pub fn poisson() -> ComponentIr {
    let mut c = base(POISSON_ID, Kind::Input, 1, 1.0);
    c.params = vec![
        param("rate", Dim::RATE, "1/ms", 0.01, 0.0, 1.0, "mean spike rate"),
        param("t_start", Dim::TIME, "ms", 0.0, 0.0, 1e7, "time at which the source switches on"),
        param("t_stop", Dim::TIME, "ms", 1e7, 0.0, 1e7, "time at which the source switches off"),
    ];
    c.ports = vec![port("spikes", PortDir::Out, PortType::Spikes)];
    c.didactic = Didactic {
        one_sentence: "A spike source whose spikes arrive independently at a fixed average rate.".into(),
        paragraph: "Each time step every unit spikes with probability 1 - exp(-rate dt), independently of the past.".into(),
        derivation: "Poisson process: P(no spike in dt) = e^{-rate dt}.".into(),
        grounding: "Stand-in for many unobserved background neurons; real spike trains have refractoriness and bursts.".into(),
        references: strs(&["Dayan & Abbott 2001, ch. 1"]),
        simplifies: vec![],
        elaborates: vec![],
        misconceptions: strs(&["Poisson spikes are perfectly regular at the mean rate"]),
        experiments: strs(&["ISI histogram"]),
        status: "useful abstraction".into(),
    };
    c
}

fn syn_ports() -> Vec<PortDecl> {
    vec![
        port("pre", PortDir::In, PortType::Spikes),
        port("v_post", PortDir::In, PortType::Voltage),
        port("i_syn", PortDir::Out, PortType::Current),
    ]
}
fn g_ode() -> Ode {
    ode("g", bin(BinOp::Div, neg(var("g")), var("tau_syn")))
}

pub fn exp_cond() -> ComponentIr {
    let mut c = base(EXP_COND_ID, Kind::Synapse, 3, 0.5);
    c.params = vec![
        param("tau_syn", Dim::TIME, "ms", 5.0, 0.1, 100.0, "synaptic decay time constant"),
        param("e_rev", Dim::VOLTAGE, "mV", 0.0, -100.0, 50.0, "reversal potential"),
    ];
    c.states = vec![
        state("g", Dim::CONDUCTANCE, "nS", num(0.0), "synaptic conductance"),
        state("w", Dim::CONDUCTANCE, "nS", num(0.0), "per-synapse weight, initialised from ProjSpec.weight"),
    ];
    c.ports = syn_ports();
    c.odes = vec![g_ode()];
    c.events = vec![EventRule { trigger: Trigger::OnPre, effects: vec![add_to("g", var("w"))] }];
    c.didactic = Didactic {
        one_sentence: "Each presynaptic spike opens channels whose conductance then decays exponentially.".into(),
        paragraph: "A spike adds w to the conductance g, which decays with tau_syn; the current g (E_rev - v) depends on the membrane voltage.".into(),
        derivation: "dg/dt = -g/tau_syn; I = g (E_rev - v).".into(),
        grounding: "Approximates AMPA/GABA_A kinetics with one time constant; ignores rise time and saturation.".into(),
        references: strs(&["Destexhe, Mainen & Sejnowski 1994"]),
        simplifies: vec![],
        elaborates: vec![],
        misconceptions: strs(&["Inhibitory synapses always hyperpolarize"]),
        experiments: strs(&["PSP vs holding voltage"]),
        status: "useful abstraction".into(),
    };
    c
}

pub fn exp_cond_stdp() -> ComponentIr {
    let mut c = base(EXP_COND_STDP_ID, Kind::Synapse, 4, 0.5);
    c.params = vec![
        param("tau_syn", Dim::TIME, "ms", 5.0, 0.1, 100.0, "synaptic decay time constant"),
        param("e_rev", Dim::VOLTAGE, "mV", 0.0, -100.0, 50.0, "reversal potential"),
        param("tau_plus", Dim::TIME, "ms", 20.0, 1.0, 200.0, "pre trace time constant"),
        param("tau_minus", Dim::TIME, "ms", 20.0, 1.0, 200.0, "post trace time constant"),
        param("a_plus", Dim::CONDUCTANCE, "nS", 0.01, 0.0, 1.0, "potentiation amplitude"),
        param("a_minus", Dim::CONDUCTANCE, "nS", 0.012, 0.0, 1.0, "depression amplitude"),
        param("w_min", Dim::CONDUCTANCE, "nS", 0.0, 0.0, 100.0, "lower weight bound"),
        param("w_max", Dim::CONDUCTANCE, "nS", 5.0, 0.0, 100.0, "upper weight bound"),
    ];
    c.states = vec![
        state("g", Dim::CONDUCTANCE, "nS", num(0.0), "synaptic conductance"),
        state("w", Dim::CONDUCTANCE, "nS", num(0.0), "per-synapse weight, initialised from ProjSpec.weight"),
        state("x_pre", Dim::NONE, "1", num(0.0), "presynaptic trace"),
        state("y_post", Dim::NONE, "1", num(0.0), "postsynaptic trace"),
    ];
    c.ports = syn_ports();
    c.odes = vec![
        g_ode(),
        ode("x_pre", bin(BinOp::Div, neg(var("x_pre")), var("tau_plus"))),
        ode("y_post", bin(BinOp::Div, neg(var("y_post")), var("tau_minus"))),
    ];
    let dep = clamp_w(bin(BinOp::Sub, var("w"), bin(BinOp::Mul, var("a_minus"), var("y_post"))));
    let pot = clamp_w(bin(BinOp::Add, var("w"), bin(BinOp::Mul, var("a_plus"), var("x_pre"))));
    c.events = vec![
        EventRule { trigger: Trigger::OnPre, effects: vec![add_to("g", var("w")), assign("w", dep), add_to("x_pre", num(1.0))] },
        EventRule { trigger: Trigger::OnPost, effects: vec![assign("w", pot), add_to("y_post", num(1.0))] },
    ];
    c.didactic = Didactic {
        one_sentence: "A conductance synapse whose weight grows when pre fires before post and shrinks when post fires before pre.".into(),
        paragraph: "Traces of recent pre and post spikes decay with tau_plus and tau_minus; at each post spike the weight increases by a_plus x_pre, at each pre spike it decreases by a_minus y_post, within [w_min, w_max].".into(),
        derivation: "Pair-based all-to-all STDP: dw = a_plus e^{-dt/tau_plus} for pre-before-post, -a_minus e^{-dt/tau_minus} for post-before-pre.".into(),
        grounding: "Matches the classic STDP window (Bi & Poo 1998); ignores rate and voltage dependence, triplets.".into(),
        references: strs(&["Bi & Poo 1998", "Morrison, Diesmann & Gerstner 2008"]),
        simplifies: vec![],
        elaborates: strs(&["bionet.exp_cond"]),
        misconceptions: strs(&["STDP alone implements supervised learning"]),
        experiments: strs(&["pairing protocol"]),
        status: "useful abstraction".into(),
    };
    c
}

fn and(a: Cond, b: Cond) -> Cond {
    Cond::And(Box::new(a), Box::new(b))
}

fn input_didactic(one: &str) -> Didactic {
    Didactic { one_sentence: one.into(), status: "engineering trick".into(), ..Didactic::default() }
}

/// One spike per neuron at `t_spike` (components/single_spike.bn): the spike is emitted in the step whose end time
/// t + dt reaches t_spike.
pub fn single_spike() -> ComponentIr {
    let mut c = base(SINGLE_SPIKE_ID, Kind::Input, 1, 1.0);
    c.params = vec![param("t_spike", Dim::TIME, "ms", 10.0, 0.0, 1e7, "time of the single spike")];
    c.states = vec![state("done", Dim::NONE, "1", num(0.0), "0 before the spike, 1 after it")];
    c.ports = vec![port("spikes", PortDir::Out, PortType::Spikes)];
    c.events = vec![EventRule {
        trigger: Trigger::When(and(Cond::Ge(var("t"), var("t_spike")), Cond::Lt(var("done"), num(0.5)))),
        effects: vec![assign("done", num(1.0)), Effect::Emit { port: "spikes".to_string() }],
    }];
    c.didactic = input_didactic("A source that fires one single spike at a chosen time.");
    c
}

/// A clock (components/regular_input.bn): the phase grows by rate dt per step while t_start <= t < t_stop (t at the
/// start of the step) and a spike is emitted, keeping the remainder, each time it reaches 1.
pub fn regular_input() -> ComponentIr {
    let mut c = base(REGULAR_INPUT_ID, Kind::Input, 1, 1.0);
    c.solver = Solver::ExpEuler;
    c.params = vec![
        param("rate", Dim::RATE, "Hz", 0.01, 0.0, 1.0, "firing rate while the source is on"),
        param("phase0", Dim::NONE, "1", 0.0, 0.0, 1.0, "initial phase"),
        param("t_start", Dim::TIME, "ms", 0.0, 0.0, 1e7, "time at which the source switches on"),
        param("t_stop", Dim::TIME, "ms", 1e7, 0.0, 1e7, "time at which the source switches off"),
    ];
    c.states = vec![state("phase", Dim::NONE, "1", var("phase0"), "phase of the clock")];
    c.ports = vec![port("spikes", PortDir::Out, PortType::Spikes)];
    let on = and(Cond::Ge(var("t"), var("t_start")), Cond::Lt(var("t"), var("t_stop")));
    c.odes = vec![ode("phase", Expr::If(Box::new(on), Box::new(var("rate")), Box::new(num(0.0))))];
    c.events = vec![EventRule {
        trigger: Trigger::When(Cond::Ge(var("phase"), num(1.0))),
        effects: vec![assign("phase", bin(BinOp::Sub, var("phase"), num(1.0))), Effect::Emit { port: "spikes".to_string() }],
    }];
    c.didactic = input_didactic("A metronome for spikes: a steady rate with no randomness while switched on.");
    c
}

/// LIF with a spike-triggered adaptation current (components/adaptive_lif.bn): exp_euler, so v and a each take an
/// exponential step with the other held at its start-of-step value; a keeps decaying during the refractory period.
pub fn adaptive_lif() -> ComponentIr {
    let mut c = lif();
    c.id = ADAPTIVE_LIF_ID.to_string();
    c.name = "adaptive_lif".to_string();
    c.solver = Solver::ExpEuler;
    c.params.push(param("tau_a", Dim::TIME, "ms", 100.0, 1.0, 5000.0, "decay time constant of the adaptation current"));
    c.params.push(param("b_a", Dim::CURRENT, "pA", 20.0, 0.0, 1000.0, "jump of the adaptation current at every spike"));
    c.states.push(state("a", Dim::CURRENT, "pA", num(0.0), "adaptation current"));
    let leak = bin(BinOp::Div, bin(BinOp::Sub, var("v_rest"), var("v")), var("tau_m"));
    let drive = bin(BinOp::Div, bin(BinOp::Sub, bin(BinOp::Add, var("i_syn"), var("i_e")), var("a")), var("c_m"));
    c.odes = vec![ode("v", bin(BinOp::Add, leak, drive)), ode("a", bin(BinOp::Div, neg(var("a")), var("tau_a")))];
    c.events = vec![EventRule {
        trigger: Trigger::When(Cond::Ge(var("v"), var("v_th"))),
        effects: vec![
            assign("v", var("v_reset")),
            add_to("a", var("b_a")),
            Effect::Emit { port: "spikes".to_string() },
            Effect::Refractory { duration: var("t_ref") },
        ],
    }];
    c.didactic = Didactic {
        one_sentence: "A leaky integrate-and-fire neuron that gets tired: every spike adds a slowly fading outward current.".into(),
        status: "useful abstraction".into(),
        ..Didactic::default()
    };
    c
}

/// Current synapse (components/exp_curr.bn, exp_curr_inh.bn): each presynaptic spike adds `sign * w` (w = the
/// projection's weight) to a current per postsynaptic neuron that decays with tau_syn.
fn exp_curr_like(id: &str, tau: f64, w_min: f64, sign: f64) -> ComponentIr {
    let mut c = base(id, Kind::Synapse, 2, 0.5);
    c.params = vec![
        param("tau_syn", Dim::TIME, "ms", tau, 0.1, 100.0, "decay time constant of the synaptic current"),
        param("w", Dim::CURRENT, "pA", 100.0, w_min, 10000.0, "current jump per presynaptic spike (the link's weight)"),
    ];
    c.states = vec![state("i_syn", Dim::CURRENT, "pA", num(0.0), "summed synaptic current into one postsynaptic neuron")];
    c.ports = vec![port("i_syn", PortDir::Out, PortType::Current)];
    c.odes = vec![ode("i_syn", bin(BinOp::Div, neg(var("i_syn")), var("tau_syn")))];
    let jump = if sign < 0.0 { neg(var("w")) } else { var("w") };
    c.events = vec![EventRule { trigger: Trigger::OnPre, effects: vec![add_to("i_syn", jump)] }];
    c.didactic = Didactic {
        one_sentence: "Each presynaptic spike adds a current jump that then decays exponentially.".into(),
        status: "useful abstraction".into(),
        ..Didactic::default()
    };
    c
}

pub fn exp_curr() -> ComponentIr {
    exp_curr_like(EXP_CURR_ID, 5.0, -10000.0, 1.0)
}

pub fn exp_curr_inh() -> ComponentIr {
    exp_curr_like(EXP_CURR_INH_ID, 10.0, 0.0, -1.0)
}

/// Every built-in: lif, poisson, exp_cond, exp_cond_stdp, single_spike, regular_input, adaptive_lif, exp_curr,
/// exp_curr_inh.
pub fn all() -> Vec<ComponentIr> {
    vec![lif(), poisson(), exp_cond(), exp_cond_stdp(), single_spike(), regular_input(), adaptive_lif(), exp_curr(), exp_curr_inh()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::canonical_names;

    #[test]
    fn all_fixtures_are_consistent() {
        let v = all();
        assert_eq!(v.len(), 9);
        for (i, a) in v.iter().enumerate() {
            for b in &v[i + 1..] {
                assert_ne!(a.id, b.id);
            }
            let names = canonical_names(&a.id).expect("canonical");
            for n in names {
                let p = a.params.iter().find(|p| p.name == *n).expect("param present");
                assert!(p.min.unwrap() <= p.default && p.default <= p.max.unwrap(), "{} {}", a.id, n);
                assert!(p.live);
            }
            // a current synapse's `w` is the projection weight, not a canonical parameter
            assert_eq!(a.params.iter().filter(|p| p.name != "w").count(), names.len());
        }
    }
}
