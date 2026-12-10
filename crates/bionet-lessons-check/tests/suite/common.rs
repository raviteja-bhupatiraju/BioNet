//! Shared helpers: file access, running a lesson step on bionet-ref, the simulated learner.
use bionet_core::ir::ComponentIr;
use bionet_lesson::*;
use bionet_ref::{ProbeId, RefEngine};
use std::path::PathBuf;

/// The lessons this crate checks, by directory name under `lessons/`.
pub const LESSONS: [&str; 5] = ["02_synapses", "03_noise", "04_balance", "05_stdp", "06_wta"];
/// The labs held to the writing level (usability C12 adds 00 and 01).
pub const WRITING_LESSONS: [&str; 7] = ["00_basics", "01_lif", "02_synapses", "03_noise", "04_balance", "05_stdp", "06_wta"];

/// Repository root (this file is crates/bionet-lessons-check/tests/suite/common.rs).
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn read(rel: &str) -> String {
    std::fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

pub fn lesson(dir: &str) -> Lesson {
    match Lesson::from_json(&read(&format!("lessons/{dir}/lesson.json"))) {
        Ok(l) => l,
        Err(e) => panic!("{dir}: {e}"),
    }
}

/// The component IRs the engines intercept (bit-exact between bionet-ref and the Julia engine).
pub fn irs() -> Vec<ComponentIr> {
    bionet_ref::builtin::all()
}

/// The simulated learner's parameter changes: the step's `solution` from lesson.json, else the
/// guided values of a manipulation (a challenge must have a solution).
pub fn learner_overrides(step: &Step) -> Vec<ParamSet> {
    if !step.solution.is_empty() {
        return step.solution.clone();
    }
    match &step.body {
        StepBody::Manipulation { expect_params, .. } => expect_params
            .iter()
            .map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value })
            .collect(),
        StepBody::Challenge { .. } => panic!("challenge {} has no solution in lesson.json", step.id),
        _ => vec![],
    }
}

/// One run of `step` on bionet-ref with `overrides`, recorded the way engine frames would be.
/// `seed` replaces the lesson's network seed (another Poisson realisation) when given.
pub fn run_on_ref(lesson: &Lesson, step: &Step, overrides: &[ParamSet], seed: Option<u64>) -> SimResults {
    let mut net = lesson.network_for_step(step, overrides);
    if let Some(s) = seed {
        net.seed = s;
    }
    let mut eng = RefEngine::build(&net, &irs()).unwrap_or_else(|e| panic!("step {}: build failed: {e}", step.id));
    let ids: Vec<ProbeId> = lesson
        .record
        .probes
        .iter()
        .map(|p| eng.add_probe(&p.pop, &p.state, &p.neurons).expect("probe"))
        .collect();
    eng.run(lesson.run_steps(step));
    let dt = net.dt_ms;
    let mut r = SimResults { duration_ms: lesson.run_ms(step), params: Lesson::flatten_params(&net), ..Default::default() };
    for s in eng.spikes() {
        let pop = net.pops[s.pop as usize].id.clone();
        r.spikes.entry(pop).or_default().push((s.neuron, (s.step + 1) as f64 * dt));
    }
    for (p, id) in lesson.record.probes.iter().zip(&ids) {
        let samples = eng.probe_samples(*id);
        let k = p.neurons.len();
        for (col, &neuron) in p.neurons.iter().enumerate() {
            let trace = samples.chunks(k).enumerate().map(|(m, row)| ((m as u64 + 1) as f64 * dt, row[col] as f32)).collect();
            r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron, samples: trace });
        }
    }
    r
}

pub fn correct_answer(a: &Answer) -> LearnerAnswer {
    match a {
        Answer::Numeric { value, .. } => LearnerAnswer::Numeric(*value),
        Answer::Choice { correct, .. } => LearnerAnswer::Choice(*correct),
    }
}

/// A complete, correct learner on bionet-ref: every run step (and every prediction with
/// `observe`) is run with its learner overrides, every prediction gets the correct answer, every
/// reflection a short text.
pub fn simulate(l: &Lesson, seed: Option<u64>) -> LessonResults {
    let mut res = LessonResults::default();
    for s in &l.steps {
        let has_observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty());
        if s.body.needs_run() || has_observe {
            res.runs.insert(s.id.clone(), run_on_ref(l, s, &learner_overrides(s), seed));
        }
        match &s.body {
            StepBody::Prediction { answer, .. } => {
                res.answers.insert(s.id.clone(), correct_answer(answer));
            }
            StepBody::Reflection { .. } => {
                res.answers.insert(s.id.clone(), LearnerAnswer::Text("my own words".into()));
            }
            _ => {}
        }
    }
    res
}

/// Every failed condition of a report, one per line ("" when all passed).
pub fn failures(rep: &Report) -> String {
    let mut out = String::new();
    for s in &rep.steps {
        for c in s.conditions.iter().filter(|c| !c.passed) {
            out.push_str(&format!("  step {}: {} measured {:?} error {:?}\n", s.step_id, c.description, c.measured, c.error));
        }
    }
    out
}

/// One metric of a recorded run (used by ad-hoc explorations).
#[allow(dead_code)]
pub fn metric(l: &Lesson, run: &SimResults, pop: &str, m: Metric, a: f64, b: f64) -> Option<f64> {
    let size = l.network.pops.iter().find(|p| p.id == pop).expect("pop").size;
    let q = MetricQuery { metric: m, pop: pop.into(), neurons: None, window: Window { t_start_ms: a, t_end_ms: b }, state: None };
    evaluate(&q, run, size).expect("metric")
}
