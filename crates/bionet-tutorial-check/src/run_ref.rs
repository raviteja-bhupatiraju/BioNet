//! The simulated correct learner and the bionet-ref runner (`run_plan` contract,
//! docs/plans/l-lessonfmt.md §4).
use bionet_lesson::*;
use bionet_ref::{ProbeId, RefEngine};

/// Executes one run plan of a lesson and returns stamped results.
pub trait Executor {
    fn run(&mut self, lesson: &Lesson, plan: &RunPlan) -> Result<SimResults, String>;
}

/// True if the step needs ordinary runs (graded steps, predictions with observations) and has no sweep.
pub fn needs_plain_run(s: &Step) -> bool {
    let observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty()) || !s.extra_observe.is_empty();
    s.sweep.is_none() && (s.body.needs_run() || observe)
}

pub fn correct_answer(a: &Answer) -> LearnerAnswer {
    match a {
        Answer::Numeric { value, .. } => LearnerAnswer::Numeric(*value),
        Answer::Choice { correct, .. } => LearnerAnswer::Choice(*correct),
    }
}

/// A complete, correct learner: every run step with `Lesson::learner_solution`, every sweep point,
/// the correct answer for every prediction and a short text for every reflection. `seed` replaces
/// the network seed of every run (unless the step sweeps the seed).
pub fn playthrough(lesson: &Lesson, seed: Option<u64>, exec: &mut dyn Executor) -> Result<LessonResults, String> {
    let mut res = LessonResults::default();
    for s in &lesson.steps {
        let ov = Lesson::learner_solution(s);
        if let StepBody::Challenge { .. } = &s.body {
            if ov.pops.is_empty() && ov.projs.is_empty() && s.free_build.is_none() {
                return Err(format!("challenge {} has no solution / proj_solution (or free_build with a solution_network)", s.id));
            }
        }
        let seeded = |mut p: RunPlan| {
            if let Some(x) = seed {
                p.network.seed = x;
            }
            p
        };
        if needs_plain_run(s) {
            let plan = seeded(lesson.playthrough_plan(s, &ov, None)?);
            res.runs.insert(s.id.clone(), exec.run(lesson, &plan).map_err(|e| format!("step {}: {e}", s.id))?);
        }
        if let Some(sw) = &s.sweep {
            let mut runs = Vec::new();
            for i in 0..sw.points().len() {
                let mut plan = lesson.playthrough_plan(s, &ov, Some(i))?;
                let sweeps_seed = sw.target() == SweepTarget::Global && sw.name == "seed";
                if !sweeps_seed {
                    plan = seeded(plan);
                }
                runs.push(exec.run(lesson, &plan).map_err(|e| format!("step {} point {i}: {e}", s.id))?);
            }
            res.sweeps.insert(s.id.clone(), runs);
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
    Ok(res)
}

/// Steps per `RefEngine::run` call of `RefExecutor` (probe samples are decimated and cleared after each).
pub const REF_CHUNK: u64 = 10_000;

/// bionet-ref (BNSS-1 builtins only).
pub struct RefExecutor;

impl Executor for RefExecutor {
    fn run(&mut self, lesson: &Lesson, plan: &RunPlan) -> Result<SimResults, String> {
        let net = &plan.network;
        let mut eng = RefEngine::build(net, &bionet_ref::builtin::all()).map_err(|e| format!("build failed: {e}"))?;
        let specs = lesson.probe_specs();
        let mut ids: Vec<ProbeId> = Vec::new();
        for p in &specs {
            ids.push(eng.add_probe(&p.pop, &p.state, &p.neurons).map_err(|e| format!("probe {}.{}: {e:?}", p.pop, p.state))?);
        }
        let dt = net.dt_ms;
        let keys: Vec<String> = specs.iter().map(|p| format!("{}.{}", p.pop, p.state)).collect();
        // traces[probe][neuron]; filled chunk by chunk so a long run never holds more than one
        // chunk of undecimated samples (PF6)
        let mut traces: Vec<Vec<Vec<(f64, f32)>>> = specs.iter().map(|p| vec![Vec::new(); p.neurons.len()]).collect();
        let mut done = 0u64;
        for seg in &plan.segments {
            let mut left = seg.steps;
            while left > 0 {
                let n = left.min(REF_CHUNK);
                eng.run(n);
                for (i, id) in ids.iter().enumerate() {
                    let k = specs[i].neurons.len().max(1);
                    for (m, row) in eng.probe_samples(*id).chunks(k).enumerate() {
                        let step = done + m as u64 + 1;
                        if plan.keeps(&keys[i], step) {
                            for (col, x) in row.iter().enumerate() {
                                traces[i][col].push((step as f64 * dt, *x as f32));
                            }
                        }
                    }
                }
                eng.clear_probe_samples();
                done += n;
                left -= n;
            }
            for s in &seg.then {
                match (&s.pop, &s.proj) {
                    (Some(pop), None) => eng.set_param(pop, &s.name, s.value).map_err(|e| format!("protocol {}.{}: {e:?}", pop, s.name))?,
                    _ => return Err(format!("bionet-ref cannot apply a protocol to projection '{}' (NEEDS LF4); use engine julia", s.target())),
                }
            }
        }
        let mut r = SimResults { duration_ms: plan.duration_ms, ..Default::default() };
        for s in eng.spikes() {
            let pop = net.pops[s.pop as usize].id.clone();
            r.spikes.entry(pop).or_default().push((s.neuron, (s.step + 1) as f64 * dt));
        }
        for n in &plan.notes {
            eprintln!("{}: {n}", lesson.id);
        }
        for (p, tr) in specs.iter().zip(traces) {
            for (&neuron, samples) in p.neurons.iter().zip(tr) {
                r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron, samples });
            }
        }
        plan.stamp(&mut r);
        Ok(r)
    }
}

/// Every failed condition of a report, one per line ("" when all passed).
pub fn failures(rep: &Report) -> String {
    let mut out = String::new();
    for s in &rep.steps {
        if s.outcome == Outcome::Passed || s.outcome == Outcome::Ungraded {
            continue;
        }
        out.push_str(&format!("  step {} ({}): {:?}\n", s.step_id, s.kind, s.outcome));
        for c in s.conditions.iter().filter(|c| !c.passed) {
            out.push_str(&format!("    {} measured {:?} error {:?}\n", c.description, c.measured, c.error));
        }
    }
    out
}

/// Steps the checker must skip (T-D5): `component:` requirements not in the library and `lane:`
/// requirements (content not merged). Returns the lesson without those steps.
pub fn without_skipped(lesson: &Lesson, meta: &crate::data::Meta, has_component: &dyn Fn(&str) -> bool) -> (Lesson, Vec<String>) {
    let mut skipped = Vec::new();
    let mut l = lesson.clone();
    l.steps.retain(|s| {
        let reqs = meta.steps.get(&s.id).map(|m| m.requires.clone()).unwrap_or_default();
        let unmet = reqs.iter().any(|r| match crate::data::parse_requirement(r) {
            Ok(("component", c)) => !has_component(c),
            Ok(("lane", _)) => true,
            _ => false,
        });
        if unmet {
            skipped.push(s.id.clone());
        }
        !unmet
    });
    (l, skipped)
}

/// True if any population of the lesson draws random numbers.
pub fn uses_poisson(lesson: &Lesson) -> bool {
    lesson.network.pops.iter().any(|p| p.component.contains("poisson"))
}

/// Measured value of the first condition or observation of `step` whose description starts
/// with `prefix`.
pub fn measured(rep: &Report, step: &str, prefix: &str) -> Result<Option<f64>, String> {
    let s = rep.steps.iter().find(|s| s.step_id == step).ok_or_else(|| format!("no step '{step}' in the report"))?;
    let c = s.conditions.iter().chain(&s.observed).find(|c| c.description.starts_with(prefix));
    let c = c.ok_or_else(|| {
        let all: Vec<&str> = s.conditions.iter().chain(&s.observed).map(|c| c.description.as_str()).collect();
        format!("step {step}: no condition starting with '{prefix}' (have: {all:?})")
    })?;
    Ok(c.measured)
}
