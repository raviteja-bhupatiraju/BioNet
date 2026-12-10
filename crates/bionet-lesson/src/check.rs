//! Grade a lesson: run steps against recorded `SimResults`, predictions against learner answers.
//!
//! Lesson pass rule: every manipulation, challenge and checkpoint step is `Passed`. Predictions are
//! graded (correct -> Passed, wrong -> Failed) but never block completion: being wrong before
//! observing is the point of predict-then-observe. Narratives and reflections are `Ungraded`
//! (a reflection with no or empty text is `Missing`, still non-blocking).
//!
//! Extensions (docs/plans/l-lessonfmt.md): integrity also covers projection parameters, the step's
//! dt and the applied protocol; `expect_proj` follows `expect_params`; `extra_conditions` follow the
//! body conditions; a sweep step is graded on `LessonResults.sweeps` by its curve conditions.
//!
//! Building in lessons (redesign E1-E4): graded steps first report one "Add the ..." goal per build slot; every
//! condition reads the run's stamped topology, so a condition on a lesson pop the student has not built fails with
//! "Add the ... first", role-matched queries (`pop_any`) try every matching pop, and structure conditions are
//! graded on the topology alone.
use crate::build::Topology;
use crate::ext::*;
use crate::format::*;
use crate::metrics::evaluate;
use crate::plan::{Overrides, ScheduledSet};
use crate::refdata::CheckContext;
use crate::results::{LearnerAnswer, LessonResults, SimResults};
use crate::structure::{build_reports, missing_message, structure_report};
use crate::xmetrics::{evaluate_curve, evaluate_reference, evaluate_x};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
    Missing,
    Ungraded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConditionReport {
    pub description: String,
    pub measured: Option<f64>,
    pub passed: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepReport {
    pub step_id: String,
    pub kind: String,
    pub outcome: Outcome,
    /// Parameter-integrity checks, expected parameters, then conditions, in that order.
    pub conditions: Vec<ConditionReport>,
    /// Observed metrics of a prediction step (informational, never graded).
    pub observed: Vec<ConditionReport>,
    /// The curve of a sweep step (D-F10), for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep: Option<SweepReport>,
}

/// A sweep curve: x = swept values in point order, y = the sweep's `y` per point (None = undefined
/// or not measurable).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepReport {
    pub label: String,
    pub x: Vec<f64>,
    pub y: Vec<Option<f64>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub lesson_id: String,
    pub steps: Vec<StepReport>,
    pub passed: bool,
}

/// Absolute tolerance for "the run used the step's setup value".
pub const SETUP_TOL: f64 = 1e-9;

pub fn grade_answer(answer: &Answer, given: &LearnerAnswer) -> bool {
    match (answer, given) {
        (Answer::Numeric { value, tol, .. }, LearnerAnswer::Numeric(x)) => (x - value).abs() <= *tol,
        (Answer::Choice { correct, .. }, LearnerAnswer::Choice(k)) => k == correct,
        _ => false,
    }
}

/// Size of a pop in the run's network; a lesson pop the student has not built yet is an error that says so.
fn pop_size(lesson: &Lesson, t: &Topology, pop: &str) -> Result<u32, String> {
    match t.pop(pop) {
        Some(p) => Ok(p.size),
        None if lesson.network.pops.iter().any(|p| p.id == pop) => Err(missing_message(lesson, pop)),
        None => Err(format!("unknown population '{pop}'")),
    }
}

/// The network a run simulated: its stamped topology, else the lesson network.
fn topology_of(lesson: &Lesson, run: &SimResults) -> Topology {
    run.topology.clone().unwrap_or_else(|| Topology::of(&lesson.network))
}

fn measure(lesson: &Lesson, q: &MetricQuery, run: &SimResults, t: &Topology) -> Result<Option<f64>, String> {
    let size = pop_size(lesson, t, &q.pop)?;
    evaluate(q, run, size).map_err(|e| e.to_string())
}

fn eval_condition(lesson: &Lesson, c: &Condition, run: &SimResults, t: &Topology) -> ConditionReport {
    let description = format!("{} {}", c.query.describe(), c.test.describe());
    match measure(lesson, &c.query, run, t) {
        Ok(x) => ConditionReport { description, measured: x, passed: c.test.eval(x), error: None },
        Err(err) => ConditionReport { description, measured: None, passed: false, error: Some(err) },
    }
}

fn param_report(description: String, measured: Option<f64>, ok: bool) -> ConditionReport {
    let error = if measured.is_none() { Some("parameter not recorded in results".to_string()) } else { None };
    ConditionReport { description, measured, passed: ok && measured.is_some(), error }
}

/// Setup values not under learner control must be exactly those of the step; changeable values
/// must lie within their control range.
fn integrity(lesson: &Lesson, step: &Step, run: &SimResults, point: Option<usize>) -> Vec<ConditionReport> {
    let mut out = integrity_base(step, run);
    out.extend(integrity_ext(lesson, step, run, point));
    out
}

fn integrity_base(step: &Step, run: &SimResults) -> Vec<ConditionReport> {
    let mut out = Vec::new();
    for p in &step.setup {
        if step.controls.changeable.iter().any(|c| c.pop == p.pop && c.name == p.name) {
            continue;
        }
        let got = run.param(&p.pop, &p.name);
        let ok = got.is_some_and(|g| (g - p.value).abs() <= SETUP_TOL);
        out.push(param_report(format!("setup {}.{} = {}", p.pop, p.name, p.value), got, ok));
    }
    for c in &step.controls.changeable {
        let got = run.param(&c.pop, &c.name);
        let ok = got.is_some_and(|g| g >= c.min - SETUP_TOL && g <= c.max + SETUP_TOL);
        out.push(param_report(format!("control {}.{} in [{}, {}]", c.pop, c.name, c.min, c.max), got, ok));
    }
    out
}

fn proj_report(description: String, measured: Option<f64>, ok: bool) -> ConditionReport {
    let error = if measured.is_none() { Some("projection parameter not recorded in results".to_string()) } else { None };
    ConditionReport { description, measured, passed: ok && measured.is_some(), error }
}

fn plain(description: String, ok: bool, error: Option<String>) -> ConditionReport {
    ConditionReport { description, measured: None, passed: ok, error }
}

/// Projection setup/controls, dt, swept value and protocol (all empty for plain lessons).
fn integrity_ext(lesson: &Lesson, step: &Step, run: &SimResults, point: Option<usize>) -> Vec<ConditionReport> {
    let mut out = Vec::new();
    for p in &step.proj_setup {
        if step.controls.proj_changeable.iter().any(|c| c.proj == p.proj && c.name == p.name) {
            continue;
        }
        let got = run.proj_param(&p.proj, &p.name);
        let ok = got.is_some_and(|g| (g - p.value).abs() <= SETUP_TOL);
        out.push(proj_report(format!("setup {}.{} = {}", p.proj, p.name, p.value), got, ok));
    }
    for c in &step.controls.proj_changeable {
        let got = run.proj_param(&c.proj, &c.name);
        let ok = got.is_some_and(|g| g >= c.min - SETUP_TOL && g <= c.max + SETUP_TOL);
        out.push(proj_report(format!("control {}.{} in [{}, {}]", c.proj, c.name, c.min, c.max), got, ok));
    }
    let plan = match lesson.run_plan(step, &Overrides::default(), point) {
        Ok(p) => p,
        Err(e) => {
            out.push(plain("run plan".into(), false, Some(e)));
            return out;
        }
    };
    let dt_matters = step.dt_ms.is_some() || step.sweep.as_ref().is_some_and(|s| point.is_some() && s.target() == SweepTarget::Global && s.name == "dt_ms");
    if dt_matters {
        let want = plan.network.dt_ms;
        let ok = run.dt_ms.is_some_and(|g| (g - want).abs() <= 1e-12 * want.abs().max(1.0));
        let err = if run.dt_ms.is_none() { Some("dt_ms not recorded in results".to_string()) } else { None };
        out.push(ConditionReport { description: format!("dt_ms = {want}"), measured: run.dt_ms, passed: ok, error: err });
    }
    if let (Some(i), Some(sw)) = (point, &step.sweep) {
        let x = sw.points().get(i).copied().unwrap_or(f64::NAN);
        let (desc, got) = match sw.target() {
            SweepTarget::Pop(p) => (format!("sweep {p}.{} = {x}", sw.name), run.param(p, &sw.name)),
            SweepTarget::Proj(p) => (format!("sweep {p}.{} = {x}", sw.name), run.proj_param(p, &sw.name)),
            SweepTarget::Global if sw.name == "seed" => (format!("sweep seed = {x}"), run.seed.map(|s| s as f64)),
            SweepTarget::Global => (format!("sweep {} = {x}", sw.name), run.dt_ms),
        };
        let ok = got.is_some_and(|g| (g - x).abs() <= SETUP_TOL.max(1e-12 * x.abs()));
        let err = if got.is_none() { Some("swept value not recorded in results".to_string()) } else { None };
        out.push(ConditionReport { description: desc, measured: got, passed: ok, error: err });
    }
    for want in plan.scheduled() {
        let found: Option<&ScheduledSet> = run.applied.iter().find(|a| a.at_step == want.at_step && a.same_target(&want));
        let ok = found.is_some_and(|a| (a.value - want.value).abs() <= SETUP_TOL);
        let err = if found.is_none() { Some("protocol change not applied by the runner".to_string()) } else { None };
        out.push(ConditionReport {
            description: format!("protocol at step {}: {}.{} = {}", want.at_step, want.target(), want.name, want.value),
            measured: found.map(|a| a.value),
            passed: ok,
            error: err,
        });
    }
    out
}

fn eval_xquery(lesson: &Lesson, q: &XQuery, run: &SimResults, t: &Topology) -> Result<Option<f64>, String> {
    let size = match (&q.pop, &q.proj) {
        (Some(p), _) => pop_size(lesson, t, p)?,
        (None, Some(j)) if !t.has_proj(j) && lesson.network.projs.iter().any(|x| x.id == *j) => return Err(missing_message(lesson, j)),
        _ => 0,
    };
    evaluate_x(q, run, size).map_err(|e| e.to_string())
}

/// Most pop assignments a role-matched condition tries.
const MAX_ROLE_COMBOS: usize = 1000;

fn eval_xcondition(lesson: &Lesson, c: &XCondition, run: &SimResults, ctx: &CheckContext, t: &Topology) -> ConditionReport {
    if c.is_structure() {
        return structure_report(c, t);
    }
    if let XCondition::Behaviour { behaviour, neurons, .. } = c {
        let v = crate::behaviour::judge(*behaviour, neurons, t, run);
        return ConditionReport { description: c.describe(), measured: Some(if v.passed { 1.0 } else { 0.0 }), passed: v.passed, error: v.why };
    }
    let roles: Vec<Vec<&str>> = c
        .queries()
        .iter()
        .filter_map(|q| q.pop_any.as_ref())
        .map(|m| t.pops.iter().filter(|p| m.matches(p)).map(|p| p.id.as_str()).collect())
        .collect();
    if roles.is_empty() {
        return eval_concrete(lesson, c, run, ctx, t);
    }
    if roles.iter().any(Vec::is_empty) {
        let m = c.queries().into_iter().find_map(|q| q.pop_any.as_ref().filter(|m| !t.pops.iter().any(|p| m.matches(p)))).map_or("", |m| m.component.first());
        return ConditionReport { description: c.describe(), measured: None, passed: false, error: Some(format!("Add a {m} group first")) };
    }
    // every assignment of matching pops to the role-matched queries; pass on the first that passes
    let mut idx = vec![0usize; roles.len()];
    let mut first: Option<ConditionReport> = None;
    for _ in 0..MAX_ROLE_COMBOS {
        let k = std::cell::Cell::new(0usize);
        let concrete = c.map_queries(|q| match &q.pop_any {
            Some(_) => {
                let i = k.get();
                k.set(i + 1);
                q.on_pop(roles[i][idx[i]])
            }
            None => q.clone(),
        });
        let rep = eval_concrete(lesson, &concrete, run, ctx, t);
        if rep.passed {
            return rep;
        }
        first.get_or_insert(rep);
        // next assignment (odometer)
        let mut d = 0;
        while d < idx.len() {
            idx[d] += 1;
            if idx[d] < roles[d].len() {
                break;
            }
            idx[d] = 0;
            d += 1;
        }
        if d == idx.len() {
            break;
        }
    }
    first.expect("at least one assignment")
}

fn eval_concrete(lesson: &Lesson, c: &XCondition, run: &SimResults, ctx: &CheckContext, t: &Topology) -> ConditionReport {
    let description = c.describe();
    let measured: Result<Option<f64>, String> = match c {
        XCondition::Metric { query, .. } => eval_xquery(lesson, query, run, t),
        XCondition::Ratio { num, den, .. } => eval_xquery(lesson, num, run, t)
            .and_then(|n| eval_xquery(lesson, den, run, t).map(|d| (n, d)))
            .map(|(n, d)| match (n, d) {
                (Some(n), Some(d)) if d != 0.0 => Some(n / d),
                _ => None,
            }),
        XCondition::Difference { a, b, .. } => eval_xquery(lesson, a, run, t)
            .and_then(|x| eval_xquery(lesson, b, run, t).map(|y| (x, y)))
            .map(|(x, y)| x.zip(y).map(|(x, y)| x - y)),
        _ => evaluate_reference(c, run, ctx),
    };
    match measured {
        Ok(x) => ConditionReport { description, measured: x, passed: c.test().eval(x), error: None },
        Err(err) => ConditionReport { description, measured: None, passed: false, error: Some(err) },
    }
}

/// Grade a sweep step: per-point integrity (one aggregated report), then the curve conditions.
fn grade_sweep(lesson: &Lesson, s: &Step, sw: &Sweep, runs: &[SimResults], ctx: &CheckContext, rep: &mut StepReport) {
    let x = sw.points();
    let mut first_bad: Option<String> = None;
    if runs.len() != x.len() {
        first_bad = Some(format!("{} sweep runs recorded, {} points expected", runs.len(), x.len()));
    }
    let mut y = Vec::with_capacity(x.len());
    for (i, run) in runs.iter().enumerate().take(x.len()) {
        if first_bad.is_none() {
            let mut checks = integrity(lesson, s, run, Some(i));
            if let StepBody::Manipulation { expect_params, .. } = &s.body {
                checks.extend(expect_checks(expect_params, &s.expect_proj, run));
            }
            if let Some(bad) = checks.iter().find(|c| !c.passed) {
                first_bad = Some(format!("point {i}: {} (measured {:?})", bad.description, bad.measured));
            }
        }
        y.push(eval_xquery(lesson, &sw.y, run, &topology_of(lesson, run)).ok().flatten());
    }
    y.resize(x.len(), None);
    rep.conditions.push(plain(format!("sweep: {} points recorded with the right parameters", x.len()), first_bad.is_none(), first_bad));
    for c in &sw.conditions {
        let description = c.describe();
        rep.conditions.push(match evaluate_curve(c, &x, &y, ctx) {
            Ok(m) => ConditionReport { description, measured: m, passed: c.test().eval(m), error: None },
            Err(err) => ConditionReport { description, measured: None, passed: false, error: Some(err) },
        });
    }
    rep.sweep = Some(SweepReport { label: sw.label.clone().unwrap_or_else(|| sw.describe()), x, y });
}

fn expect_checks(expect_params: &[ParamExpect], expect_proj: &[ProjParamExpect], run: &SimResults) -> Vec<ConditionReport> {
    let mut out = Vec::new();
    for p in expect_params {
        let got = run.param(&p.pop, &p.name);
        let ok = got.is_some_and(|g| (g - p.value).abs() <= p.tol);
        out.push(param_report(format!("set {}.{} = {} +/- {}", p.pop, p.name, p.value, p.tol), got, ok));
    }
    for p in expect_proj {
        let got = run.proj_param(&p.proj, &p.name);
        let ok = got.is_some_and(|g| (g - p.value).abs() <= p.tol);
        out.push(proj_report(format!("set {}.{} = {} +/- {}", p.proj, p.name, p.value, p.tol), got, ok));
    }
    out
}

fn all_passed(v: &[ConditionReport]) -> Outcome {
    if v.iter().all(|c| c.passed) {
        Outcome::Passed
    } else {
        Outcome::Failed
    }
}

/// Grade without reference data (`reference` conditions then fail with "reference data not loaded").
pub fn check(lesson: &Lesson, results: &LessonResults) -> Report {
    check_with(lesson, results, &CheckContext::default())
}

/// Grade with reference data (`CheckContext::load`).
pub fn check_with(lesson: &Lesson, results: &LessonResults, ctx: &CheckContext) -> Report {
    let mut steps = Vec::with_capacity(lesson.steps.len());
    for s in &lesson.steps {
        let run = results.runs.get(&s.id);
        let answer = results.answers.get(&s.id);
        let mut rep = StepReport {
            step_id: s.id.clone(),
            kind: s.body.kind().to_string(),
            outcome: Outcome::Ungraded,
            conditions: Vec::new(),
            observed: Vec::new(),
            sweep: None,
        };
        if let Some(sw) = &s.sweep {
            if let StepBody::Prediction { answer: key, .. } = &s.body {
                rep.outcome = match answer {
                    None => Outcome::Missing,
                    Some(a) if grade_answer(key, a) => Outcome::Passed,
                    Some(_) => Outcome::Failed,
                };
                if let Some(runs) = results.sweeps.get(&s.id) {
                    let mut tmp = rep.clone();
                    grade_sweep(lesson, s, sw, runs, ctx, &mut tmp);
                    rep.sweep = tmp.sweep;
                }
            } else if s.body.needs_run() {
                match results.sweeps.get(&s.id) {
                    None => rep.outcome = Outcome::Missing,
                    Some(runs) => {
                        grade_sweep(lesson, s, sw, runs, ctx, &mut rep);
                        rep.outcome = all_passed(&rep.conditions);
                    }
                }
            }
            steps.push(rep);
            continue;
        }
        match &s.body {
            StepBody::Narrative { .. } => {}
            StepBody::Reflection { .. } => {
                rep.outcome = match answer {
                    Some(LearnerAnswer::Text(t)) if !t.trim().is_empty() => Outcome::Ungraded,
                    _ => Outcome::Missing,
                };
            }
            StepBody::Prediction { answer: key, observe, .. } => {
                rep.outcome = match answer {
                    None => Outcome::Missing,
                    Some(a) if grade_answer(key, a) => Outcome::Passed,
                    Some(_) => Outcome::Failed,
                };
                if let Some(run) = run {
                    let t = topology_of(lesson, run);
                    rep.observed = observe
                        .iter()
                        .map(|q| match measure(lesson, q, run, &t) {
                            Ok(x) => ConditionReport { description: q.describe(), measured: x, passed: true, error: None },
                            Err(err) => ConditionReport { description: q.describe(), measured: None, passed: false, error: Some(err) },
                        })
                        .collect();
                    rep.observed.extend(s.extra_observe.iter().map(|q| match eval_xquery(lesson, q, run, &t) {
                        Ok(x) => ConditionReport { description: q.describe(), measured: x, passed: true, error: None },
                        Err(err) => ConditionReport { description: q.describe(), measured: None, passed: false, error: Some(err) },
                    }));
                }
            }
            StepBody::Manipulation { expect_params, conditions, .. } => match run {
                None => rep.outcome = Outcome::Missing,
                Some(run) => {
                    let t = topology_of(lesson, run);
                    rep.conditions = build_reports(lesson, s, &t);
                    rep.conditions.extend(integrity(lesson, s, run, None));
                    rep.conditions.extend(expect_checks(expect_params, &s.expect_proj, run));
                    rep.conditions.extend(conditions.iter().map(|c| eval_condition(lesson, c, run, &t)));
                    rep.conditions.extend(s.extra_conditions.iter().map(|c| eval_xcondition(lesson, c, run, ctx, &t)));
                    rep.outcome = all_passed(&rep.conditions);
                }
            },
            StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => match run {
                None => rep.outcome = Outcome::Missing,
                Some(run) => {
                    let t = topology_of(lesson, run);
                    rep.conditions = build_reports(lesson, s, &t);
                    rep.conditions.extend(integrity(lesson, s, run, None));
                    rep.conditions.extend(conditions.iter().map(|c| eval_condition(lesson, c, run, &t)));
                    rep.conditions.extend(s.extra_conditions.iter().map(|c| eval_xcondition(lesson, c, run, ctx, &t)));
                    rep.outcome = all_passed(&rep.conditions);
                }
            },
        }
        steps.push(rep);
    }
    let passed = lesson
        .steps
        .iter()
        .zip(&steps)
        .filter(|(s, _)| s.body.needs_run())
        .all(|(_, r)| r.outcome == Outcome::Passed);
    Report { lesson_id: lesson.id.clone(), steps, passed }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::results::ProbeTrace;
    use crate::validate::tests::mini_lesson;

    /// A run of neuron "a": v rises to -55.0 mV and never spikes, with i_e recorded as `i_e`.
    fn quiet_run(i_e: f64) -> SimResults {
        SimResults {
            proj_params: vec![],
            applied: vec![],
            dt_ms: None,
            seed: None,
            sample_every: Default::default(),
            topology: None,
            duration_ms: 100.0,
            params: vec![ParamSet { pop: "a".into(), name: "i_e".into(), value: i_e }],
            spikes: Default::default(),
            probes: vec![ProbeTrace {
                pop: "a".into(),
                state: "v".into(),
                neuron: 0,
                samples: vec![(0.0, -65.0), (50.0, -55.1), (99.9, -55.0)],
            }],
        }
    }

    fn spiking_run(i_e: f64) -> SimResults {
        let mut r = quiet_run(i_e);
        r.spikes.insert("a".into(), vec![(0, 13.9), (0, 29.8)]);
        r
    }

    fn full_results() -> LessonResults {
        let mut res = LessonResults::default();
        res.answers.insert("p".into(), LearnerAnswer::Numeric(-55.8));
        res.runs.insert("p".into(), quiet_run(100.0));
        res.runs.insert("c".into(), quiet_run(100.0));
        res.runs.insert("m".into(), spiking_run(300.0));
        res.answers.insert("r".into(), LearnerAnswer::Text("because".into()));
        res
    }

    #[test]
    fn numeric_and_choice_grading() {
        let n = Answer::Numeric { value: -55.0, tol: 1.0, unit: "mV".into() };
        assert!(grade_answer(&n, &LearnerAnswer::Numeric(-55.8)));
        assert!(grade_answer(&n, &LearnerAnswer::Numeric(-54.0)));
        assert!(!grade_answer(&n, &LearnerAnswer::Numeric(-53.9)));
        assert!(!grade_answer(&n, &LearnerAnswer::Choice(0)));
        let c = Answer::Choice { options: vec!["taller".into(), "more often".into()], correct: 1 };
        assert!(grade_answer(&c, &LearnerAnswer::Choice(1)));
        assert!(!grade_answer(&c, &LearnerAnswer::Choice(0)));
    }

    #[test]
    fn all_good_passes() {
        let rep = check(&mini_lesson(), &full_results());
        assert!(rep.passed, "{rep:#?}");
        let out: Vec<Outcome> = rep.steps.iter().map(|s| s.outcome).collect();
        assert_eq!(out, vec![Outcome::Passed, Outcome::Passed, Outcome::Passed, Outcome::Ungraded]);
        let obs = &rep.steps[0].observed;
        assert_eq!(obs.len(), 1);
        assert_eq!(obs[0].measured, Some(-55.0));
    }

    #[test]
    fn wrong_prediction_does_not_block() {
        let mut res = full_results();
        res.answers.insert("p".into(), LearnerAnswer::Numeric(-40.0));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[0].outcome, Outcome::Failed);
        assert!(rep.passed);
    }

    #[test]
    fn missing_run_blocks() {
        let mut res = full_results();
        res.runs.remove("c");
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Missing);
        assert!(!rep.passed);
    }

    #[test]
    fn tampered_setup_fails_checkpoint() {
        let mut res = full_results();
        res.runs.insert("c".into(), quiet_run(120.0));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Failed);
        assert!(!rep.steps[1].conditions[0].passed);
        assert_eq!(rep.steps[1].conditions[0].measured, Some(120.0));
    }

    #[test]
    fn manipulation_checks_param_and_condition() {
        let mut res = full_results();
        res.runs.insert("m".into(), spiking_run(250.0)); // wrong value, in range
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
        let mut res = full_results();
        res.runs.insert("m".into(), quiet_run(300.0)); // right value, but no spikes
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
        let last = rep.steps[2].conditions.last().unwrap();
        assert_eq!(last.measured, Some(0.0));
        assert!(!last.passed);
    }

    #[test]
    fn out_of_range_control_fails() {
        let mut res = full_results();
        res.runs.insert("m".into(), spiking_run(600.0)); // control max is 500
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[2].outcome, Outcome::Failed);
    }

    #[test]
    fn checkpoint_failure_on_physics() {
        let mut res = full_results();
        let mut r = quiet_run(100.0);
        r.probes[0].samples = vec![(0.0, -65.0), (99.9, -60.0)]; // wrong steady state
        res.runs.insert("c".into(), r);
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[1].outcome, Outcome::Failed);
        assert!(!rep.passed);
    }

    #[test]
    fn empty_reflection_is_missing_but_not_blocking() {
        let mut res = full_results();
        res.answers.insert("r".into(), LearnerAnswer::Text("  ".into()));
        let rep = check(&mini_lesson(), &res);
        assert_eq!(rep.steps[3].outcome, Outcome::Missing);
        assert!(rep.passed);
    }
}
