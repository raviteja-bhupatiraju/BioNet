//! Book lessons (`lessons/1N_book_*` and every `engine: julia` lesson) on the Julia engine, graded
//! with `bionet_lesson::check_with` (LF1, docs/plans/l-lessonfmt.md §4).
//!
//! Per step: `Lesson::learner_solution(step)` -> `lesson.run_plan(step, &ov, None)` (and one plan
//! per sweep point), executed through the harness `Session` (Build, Probe for every
//! `lesson.probe_specs()` entry incl. projection probes, `Step` cut at every protocol stamp, the
//! stamp's `SetParam`s, chunked stepping, probe decimation per `plan.sampling` (PF6)), then
//! `SimResults` + `plan.stamp`; `plan.notes` (automatic sample cap) go into the notes. Grading:
//! `check_with(&lesson, &results, &CheckContext::load(&lesson, root)?)`.
use crate::checks::Status;
use crate::library::Library;
use crate::plan::{ProbeReq, RunPlan as BcPlan, Scheduled};
use crate::session::{RunData, Session};
use bionet_core::ir::ComponentIr;
use bionet_lesson::{
    check_with, Answer, CheckContext, Report, Lesson, LearnerAnswer, LessonResults, ProbeTrace, RunPlan, SimResults, Step, StepBody, SweepReport,
    SweepTarget,
};
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LessonStepResult {
    pub step: String,
    pub kind: String,
    pub outcome: String,
    pub failed: Vec<String>,
    /// Observed (ungraded) metrics of a prediction step: "description = value".
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub observed: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sweep: Option<SweepReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LessonResult {
    pub dir: String,
    pub id: String,
    pub status: Status,
    pub message: String,
    /// Appendix-A items of the lesson's `book` reference.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<String>,
    pub steps: Vec<LessonStepResult>,
    /// The full `check_with` report (every condition with its measured value), l-lessonfmt.md §4.5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<Report>,
}

/// The harness plan of one `Lesson::run_plan` plan: same network, every probe spec of the lesson
/// (population and projection probes) with the plan's decimation, the segment stamps as `SetParam`
/// schedule.
pub fn harness_plan(lesson: &Lesson, plan: &RunPlan, components: &[ComponentIr], label: String) -> BcPlan {
    let schedule = plan
        .segments
        .iter()
        .flat_map(|seg| seg.then.iter())
        .map(|s| Scheduled { after_steps: s.at_step, target: s.target().to_string(), name: s.name.clone(), value: s.value })
        .collect();
    BcPlan {
        label,
        spec: plan.network.clone(),
        components: components.to_vec(),
        probes: lesson
            .probe_specs()
            .into_iter()
            .map(|p| {
                let every = plan.every(&format!("{}.{}", p.pop, p.state));
                ProbeReq { pop: p.pop, state: p.state, neurons: p.neurons, every }
            })
            .collect(),
        schedule,
        steps: plan.total_steps,
        duration_ms: plan.duration_ms,
        sweep: None,
    }
}

/// `SimResults` of a finished run, stamped with what the plan ran. A probe without samples stays
/// empty (the condition then reports it) and is listed in `notes`.
pub fn sim_results(lesson: &Lesson, plan: &RunPlan, d: &RunData, notes: &mut Vec<String>) -> SimResults {
    let mut r = SimResults { duration_ms: plan.duration_ms, spikes: d.spikes.clone(), ..Default::default() };
    probe_traces(lesson, plan, d, notes, &mut r);
    r
}

/// As `sim_results`, consuming the run data (the spikes are moved, not copied).
pub fn into_sim_results(lesson: &Lesson, plan: &RunPlan, mut d: RunData, notes: &mut Vec<String>) -> SimResults {
    let mut r = SimResults { duration_ms: plan.duration_ms, spikes: std::mem::take(&mut d.spikes), ..Default::default() };
    probe_traces(lesson, plan, &d, notes, &mut r);
    r
}

fn probe_traces(lesson: &Lesson, plan: &RunPlan, d: &RunData, notes: &mut Vec<String>, r: &mut SimResults) {
    for p in lesson.probe_specs() {
        for &n in &p.neurons {
            let samples = match d.samples(&format!("{}.{}", p.pop, p.state), n) {
                Ok(s) => s,
                Err(e) => {
                    notes.push(format!("{}: {e}", d.label));
                    vec![]
                }
            };
            r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron: n, samples });
        }
    }
    plan.stamp(r);
}

/// True if the step needs an ordinary run: graded steps and predictions with observations, unless
/// the step is a sweep (its points are its runs).
pub fn needs_plain_run(s: &Step) -> bool {
    let observe = matches!(&s.body, StepBody::Prediction { observe, .. } if !observe.is_empty()) || !s.extra_observe.is_empty();
    s.sweep.is_none() && (s.body.needs_run() || observe)
}

fn run_one(lesson: &Lesson, plan: &RunPlan, comps: &[ComponentIr], label: String, session: &mut Session, notes: &mut Vec<String>) -> Result<Option<SimResults>, String> {
    let d = session.run(&harness_plan(lesson, plan, comps, label.clone()))?;
    if let Some((code, msg)) = &d.error {
        notes.push(format!("{label}: engine error {code}: {msg} (after {} of {} steps)", d.steps_done, d.steps_planned));
        return Ok(None);
    }
    for w in &d.warnings {
        notes.push(format!("{label}: {w}"));
    }
    notes.extend(plan.notes.iter().map(|n| format!("{label}: {n}")));
    Ok(Some(into_sim_results(lesson, plan, d, notes)))
}

/// The simulated correct learner: every run step with `Lesson::learner_solution`, every sweep
/// point, correct answers, a text for reflections. `Err` = the harness could not run (not an
/// engine error, which becomes a note and a missing run).
pub fn play(lesson: &Lesson, comps: &[ComponentIr], session: &mut Session, notes: &mut Vec<String>) -> Result<LessonResults, String> {
    let mut res = LessonResults::default();
    for s in &lesson.steps {
        let ov = Lesson::learner_solution(s);
        let is_challenge = matches!(&s.body, StepBody::Challenge { .. });
        if is_challenge && ov.pops.is_empty() && ov.projs.is_empty() {
            notes.push(format!("step {}: challenge without a solution, not run", s.id));
        } else {
            if needs_plain_run(s) {
                let plan = lesson.run_plan(s, &ov, None)?;
                if let Some(r) = run_one(lesson, &plan, comps, format!("{} step {}", lesson.id, s.id), session, notes)? {
                    res.runs.insert(s.id.clone(), r);
                }
            }
            if let Some(sw) = &s.sweep {
                let pts = sw.points();
                let mut runs = Vec::with_capacity(pts.len());
                for (i, x) in pts.iter().enumerate() {
                    let plan = lesson.run_plan(s, &ov, Some(i))?;
                    let target = match sw.target() {
                        SweepTarget::Pop(p) | SweepTarget::Proj(p) => format!("{p}."),
                        SweepTarget::Global => String::new(),
                    };
                    let label = format!("{} step {} sweep {target}{}={x}", lesson.id, s.id, sw.name);
                    match run_one(lesson, &plan, comps, label, session, notes)? {
                        Some(r) => runs.push(r),
                        None => break, // the sweep is then incomplete, which check_with reports
                    }
                }
                res.sweeps.insert(s.id.clone(), runs);
            }
        }
        match &s.body {
            StepBody::Prediction { answer, .. } => {
                let a = match answer {
                    Answer::Numeric { value, .. } => LearnerAnswer::Numeric(*value),
                    Answer::Choice { correct, .. } => LearnerAnswer::Choice(*correct),
                };
                res.answers.insert(s.id.clone(), a);
            }
            StepBody::Reflection { .. } => {
                res.answers.insert(s.id.clone(), LearnerAnswer::Text("checked by bionet-book-check".into()));
            }
            _ => {}
        }
    }
    Ok(res)
}

fn fail(dir: &str, id: &str, msg: String) -> LessonResult {
    LessonResult { dir: dir.into(), id: id.into(), status: Status::Error, message: msg, items: vec![], steps: vec![], report: None }
}

fn fmt_measured(m: Option<f64>) -> String {
    m.map(|x| format!("{x}")).unwrap_or_else(|| "none".into())
}

/// Validate, play and grade one parsed lesson. `root` is the repository root (reference CSVs).
pub fn grade_lesson(root: &Path, dir: &str, lesson: &Lesson, lib: &Library, session: &mut Session) -> LessonResult {
    let missing: Vec<String> = lesson.components.iter().filter(|c| !lib.components.contains_key(*c)).map(|c| lib.explain_missing(c)).collect();
    if !missing.is_empty() {
        return fail(dir, &lesson.id, format!("missing components: {}", missing.join(", ")));
    }
    let comps: Vec<ComponentIr> = lesson.components.iter().map(|c| lib.components[c].clone()).collect();
    let errs = bionet_lesson::validate_with_components(lesson, &comps);
    if !errs.is_empty() {
        return fail(dir, &lesson.id, errs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("; "));
    }
    let ctx = match CheckContext::load(lesson, root) {
        Ok(c) => c,
        Err(e) => return fail(dir, &lesson.id, format!("reference data: {e}")),
    };
    let mut notes = Vec::new();
    let res = match play(lesson, &comps, session, &mut notes) {
        Ok(r) => r,
        Err(e) => return fail(dir, &lesson.id, e),
    };
    let rep = check_with(lesson, &res, &ctx);
    let steps = rep
        .steps
        .iter()
        .map(|s| LessonStepResult {
            step: s.step_id.clone(),
            kind: s.kind.clone(),
            outcome: format!("{:?}", s.outcome).to_lowercase(),
            failed: s
                .conditions
                .iter()
                .filter(|c| !c.passed)
                .map(|c| format!("{}: measured {}{}", c.description, fmt_measured(c.measured), c.error.as_ref().map(|e| format!(" ({e})")).unwrap_or_default()))
                .collect(),
            observed: s.observed.iter().map(|c| format!("{} = {}", c.description, fmt_measured(c.measured))).collect(),
            sweep: s.sweep.clone(),
        })
        .collect();
    LessonResult {
        dir: dir.into(),
        id: lesson.id.clone(),
        status: if rep.passed { Status::Pass } else { Status::Fail },
        message: notes.join("; "),
        items: lesson.book.as_ref().map(|b| b.items.clone()).unwrap_or_default(),
        steps,
        report: Some(rep),
    }
}

/// Load `lessons/<dir>/lesson.json` and grade it.
pub fn run_lesson(root: &Path, dir: &str, lib: &Library, session: &mut Session) -> LessonResult {
    let path = root.join("lessons").join(dir).join("lesson.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => return fail(dir, "", format!("{}: {e}", path.display())),
    };
    match Lesson::from_json(&text) {
        Ok(l) => grade_lesson(root, dir, &l, lib, session),
        Err(e) => fail(dir, "", e.to_string()),
    }
}
