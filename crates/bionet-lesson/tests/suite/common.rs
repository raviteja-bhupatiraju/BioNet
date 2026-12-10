//! Shared helpers for the integration suite: file access, a BNSS-1 stand-in engine for single
//! bionet.lif populations, the simulated learner, and a hand-built copy of the bionet.lif IR.
use bionet_core::ir::{
    BinOp, ComponentIr, Cond, Didactic, Differentiable, Effect, EventRule, Expr, Kind, Ode, ParamDecl, PortDecl, Solver,
    StateDecl, Trigger,
};
use bionet_core::ports::{PortDir, PortType};
use bionet_core::units::Dim;
use bionet_lesson::*;
use bionet_proto::{Event, NetworkSpec};
use std::path::PathBuf;

/// Repository root (this file is crates/bionet-lesson/tests/suite/common.rs).
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

pub fn lesson1() -> Lesson {
    match Lesson::from_json(&read("lessons/01_lif/lesson.json")) {
        Ok(l) => l,
        Err(e) => panic!("{e}"),
    }
}

pub fn codes(errs: &[LessonError]) -> Vec<&'static str> {
    errs.iter().map(|e| e.code).collect()
}

pub fn q(pop: &str, metric: Metric, a: f64, b: f64) -> MetricQuery {
    MetricQuery { metric, pop: pop.into(), neurons: None, window: Window { t_start_ms: a, t_end_ms: b }, state: None }
}

/// BNSS-1 `round_ties_away` (docs/plans/refengine.md section 3.1).
pub fn round_ties_away(x: f64) -> i64 {
    let a = if x < 0.0 { -x } else { x };
    let mut t = a as i64;
    let fr = a - (t as f64);
    if fr >= 0.5 {
        t += 1;
    }
    if x < 0.0 {
        -t
    } else {
        t
    }
}

/// BNSS-1 `bn_exp` (docs/plans/refengine.md section 3.2), so the stand-in is bit-exact with the engines.
pub fn bn_exp(x: f64) -> f64 {
    assert!((-700.0..=700.0).contains(&x), "bn_exp argument {x} outside [-700, 700]");
    const C: [u64; 14] = [
        0x3FF0000000000000,
        0x3FF0000000000000,
        0x3FE0000000000000,
        0x3FC5555555555555,
        0x3FA5555555555555,
        0x3F81111111111111,
        0x3F56C16C16C16C17,
        0x3F2A01A01A01A01A,
        0x3EFA01A01A01A01A,
        0x3EC71DE3A556C734,
        0x3E927E4FB7789F5C,
        0x3E5AE64567F544E4,
        0x3E21EED8EFF8D898,
        0x3DE6124613A86D09,
    ];
    let log2e = f64::from_bits(0x3FF71547652B82FE);
    let ln2_hi = f64::from_bits(0x3FE62E42FEE00000);
    let ln2_lo = f64::from_bits(0x3DEA39EF35793C76);
    let k = round_ties_away(x * log2e);
    let kf = k as f64;
    let r = (x - kf * ln2_hi) - kf * ln2_lo;
    let mut p = f64::from_bits(C[13]);
    for c in C[..13].iter().rev() {
        p = p * r + f64::from_bits(*c);
    }
    p * f64::from_bits(((k + 1023) as u64) << 52)
}

/// Stand-in engine for Phase A: BNSS-1 step S2 (docs/plans/refengine.md section 3.8) for networks made
/// only of `bionet.lif` populations without projections, with probes on state `v`. It emits one
/// `Event::Frame` per step exactly as an engine does (step k = n + 1, t_ms = k*dt, silent populations
/// omitted, probe key "<pop>.<state>", values as f32 at the end of the step). `v_th_override`
/// simulates a broken engine.
pub fn standin_frames(net: &NetworkSpec, probes: &[ProbeSpec], steps: u64, v_th_override: Option<f64>) -> Vec<Event> {
    struct Lif {
        v: Vec<f64>,
        refr: Vec<u32>,
        p_m: f64,
        rm: f64,
        n_ref: u32,
        v_rest: f64,
        v_reset: f64,
        v_th: f64,
        i_e: f64,
    }
    assert!(net.projs.is_empty(), "the stand-in engine has no projections");
    let dt = net.dt_ms;
    let mut pops: Vec<Lif> = net
        .pops
        .iter()
        .map(|pop| {
            assert_eq!(pop.component, "bionet.lif", "the stand-in engine simulates bionet.lif only");
            let p = |name: &str, default: f64| pop.params.iter().find(|(k, _)| k == name).map_or(default, |(_, v)| *v);
            let (tau_m, c_m, t_ref, v_rest) = (p("tau_m", 20.0), p("c_m", 250.0), p("t_ref", 2.0), p("v_rest", -65.0));
            Lif {
                v: vec![v_rest; pop.size as usize],
                refr: vec![0; pop.size as usize],
                p_m: bn_exp(-(dt / tau_m)),
                rm: tau_m / c_m,
                n_ref: round_ties_away(t_ref / dt) as u32,
                v_rest,
                v_reset: p("v_reset", -70.0),
                v_th: v_th_override.unwrap_or(p("v_th", -50.0)),
                i_e: p("i_e", 0.0),
            }
        })
        .collect();
    let mut frames = Vec::with_capacity(steps as usize);
    for n in 0..steps {
        let mut spikes = Vec::new();
        for (spec, c) in net.pops.iter().zip(pops.iter_mut()) {
            let (p_m, rm, n_ref, v_rest, v_reset, v_th, i_e) = (c.p_m, c.rm, c.n_ref, c.v_rest, c.v_reset, c.v_th, c.i_e);
            let mut fired = Vec::new();
            for (j, (v, refr)) in c.v.iter_mut().zip(c.refr.iter_mut()).enumerate() {
                if *refr > 0 {
                    *refr -= 1;
                    *v = v_reset;
                } else {
                    // BNSS-1 computes i_tot = i_syn + i_e with i_syn = 0.0 here, which equals i_e exactly.
                    let v_inf = v_rest + i_e * rm;
                    *v = v_inf + (*v - v_inf) * p_m;
                    if *v >= v_th {
                        *v = v_reset;
                        *refr = n_ref;
                        fired.push(j as u32);
                    }
                }
            }
            if !fired.is_empty() {
                spikes.push((spec.id.clone(), fired));
            }
        }
        let values = probes
            .iter()
            .map(|pr| {
                assert_eq!(pr.state, "v", "the stand-in engine probes state v only");
                let k = net.pops.iter().position(|s| s.id == pr.pop).expect("probe population");
                (format!("{}.{}", pr.pop, pr.state), pr.neurons.iter().map(|&i| pops[k].v[i as usize] as f32).collect())
            })
            .collect();
        let step = n + 1;
        frames.push(Event::Frame { step, t_ms: step as f64 * dt, spikes, probes: values });
    }
    frames
}

/// One run of `step` on the stand-in engine, converted through `SimResults::from_frames`.
pub fn run_standin(lesson: &Lesson, step: &Step, overrides: &[ParamSet], v_th_override: Option<f64>) -> SimResults {
    let net = lesson.network_for_step(step, overrides);
    let frames = standin_frames(&net, &lesson.record.probes, lesson.run_steps(step), v_th_override);
    SimResults::from_frames(&frames, &lesson.record.probes, Lesson::flatten_params(&net), lesson.run_ms(step))
        .expect("frames match the probes")
}

/// The simulated learner's parameter changes: the guided values, and a correct challenge solution.
pub fn learner_overrides(step: &Step) -> Vec<ParamSet> {
    match &step.body {
        StepBody::Manipulation { expect_params, .. } => expect_params
            .iter()
            .map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value })
            .collect(),
        StepBody::Challenge { .. } if step.id == "hit_40hz" => {
            vec![ParamSet { pop: "cell_a".into(), name: "i_e".into(), value: 303.5 }]
        }
        StepBody::Challenge { .. } => panic!("no solution for challenge {}", step.id),
        _ => vec![],
    }
}

pub fn correct_answer(a: &Answer) -> LearnerAnswer {
    match a {
        Answer::Numeric { value, .. } => LearnerAnswer::Numeric(*value),
        Answer::Choice { correct, .. } => LearnerAnswer::Choice(*correct),
    }
}

/// A complete, correct learner: every run step (and every prediction with `observe`) is run with
/// `run`, every prediction gets the correct answer, every reflection a short text.
pub fn simulate_lesson(lesson: &Lesson, run: &dyn Fn(&Step, &[ParamSet]) -> SimResults) -> LessonResults {
    let mut res = LessonResults::default();
    for s in &lesson.steps {
        let has_observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty());
        if s.body.needs_run() || has_observe {
            res.runs.insert(s.id.clone(), run(s, &learner_overrides(s)));
        }
        match &s.body {
            StepBody::Prediction { answer, .. } => {
                res.answers.insert(s.id.clone(), correct_answer(answer));
            }
            StepBody::Reflection { .. } => {
                res.answers.insert(s.id.clone(), LearnerAnswer::Text("rate, not size".into()));
            }
            _ => {}
        }
    }
    res
}

/// Hand-built copy of the IR that components/lif.bn must compile to (docs/plans/library.md 3.6),
/// without doc strings and didactic text. Phase B checks it against the real compiler output.
pub fn lif_ir() -> ComponentIr {
    let p = |name: &str, dim: Dim, unit: &str, default: f64, min: f64, max: f64| ParamDecl {
        name: name.into(),
        dim,
        unit_label: unit.into(),
        default,
        min: Some(min),
        max: Some(max),
        live: true,
        doc: String::new(),
    };
    let var = |s: &str| Expr::Var(s.into());
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    ComponentIr {
        id: "bionet.lif".into(),
        name: "lif".into(),
        kind: Kind::Neuron,
        version: "0.1.0".into(),
        rung: 4,
        params: vec![
            p("tau_m", Dim::TIME, "ms", 20.0, 1.0, 200.0),
            p("c_m", Dim::CAPACITANCE, "pF", 250.0, 1.0, 10000.0),
            p("v_rest", Dim::VOLTAGE, "mV", -65.0, -100.0, 0.0),
            p("v_reset", Dim::VOLTAGE, "mV", -70.0, -100.0, 0.0),
            p("v_th", Dim::VOLTAGE, "mV", -50.0, -100.0, 20.0),
            p("t_ref", Dim::TIME, "ms", 2.0, 0.0, 50.0),
            p("i_e", Dim::CURRENT, "pA", 0.0, -5000.0, 5000.0),
        ],
        states: vec![StateDecl { name: "v".into(), dim: Dim::VOLTAGE, unit_label: "mV".into(), init: var("v_rest"), doc: String::new() }],
        ports: vec![
            PortDecl { name: "i_syn".into(), dir: PortDir::In, ty: PortType::Current },
            PortDecl { name: "spikes".into(), dir: PortDir::Out, ty: PortType::Spikes },
        ],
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
        didactic: Didactic::default(),
    }
}
