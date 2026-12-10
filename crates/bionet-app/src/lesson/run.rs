//! The lesson runner: lessons on the app's normal model. Every experiment is built from `Lesson::run_plan`, played
//! with exact `Step` chunks cut at the protocol stamps, sweeps run point by point, and the results are stamped and
//! graded with `bionet_lesson::check_with` (docs/plans/l-runplan.md; learn §12 for the step rules).
use super::celebrate::Celebration;
use super::demo::DemoRun;
use super::plan::{self, max_chunk, PlayCmd, Player, ProbeRoute};
use super::tasks::{task_done, TaskObs, UiCounters};
use crate::app::BioNetApp;
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::inspector::param_outcome;
use crate::model::NetworkModel;
use crate::recording::SimHistory;
use crate::selection::ProbeSet;
use crate::selection::Selection;
use crate::transport::{speed_from_slider, TransportCmd};
use crate::undo::UndoKey;
use bionet_lesson::{
    check_with, evaluate, CheckContext, ConditionReport, LearnerAnswer, Lesson, LessonLoadError, LessonResults, Outcome, Overrides, ParamSet, ProjParamSet,
    RunPlan, SimResults, Step, StepBody, StepReport, SweepTarget, Topology,
};
use bionet_proto::{Command, Event};
use std::collections::{BTreeMap, BTreeSet};

pub struct LessonEntry {
    pub dir: String,
    /// 1-based, list order.
    pub number: usize,
    pub lesson: Result<Lesson, String>,
}

pub fn load_lessons(catalog: &Catalog) -> Vec<LessonEntry> {
    crate::embedded::lesson_sources()
        .into_iter()
        .enumerate()
        .map(|(i, (dir, src))| {
            let lesson = match Lesson::from_json(&src) {
                Err(LessonLoadError::Json(e)) => Err(format!("The lesson file could not be read ({e}).")),
                Err(LessonLoadError::Invalid(errs)) => Err(errs.first().map(|e| e.to_string()).unwrap_or_else(|| "invalid lesson".into())),
                Ok(l) => match bionet_lesson::validate_with_components(&l, catalog.all()).first() {
                    Some(e) => Err(e.to_string()),
                    None => Ok(l),
                },
            };
            LessonEntry { dir, number: i + 1, lesson }
        })
        .collect()
}

#[derive(Clone, Debug, Default)]
pub struct StepState {
    /// Latched, len = step.tasks.len().
    pub tasks_done: Vec<bool>,
    /// Prediction (locked) or reflection text.
    pub answer: Option<LearnerAnswer>,
    pub draft_numeric: f64,
    pub numeric_touched: bool,
    pub draft_choice: Option<usize>,
    pub draft_text: String,
    /// From `bionet_lesson::check_with` after the last finished run (or sweep) of this step.
    pub report: Option<StepReport>,
    pub hints_shown: usize,
    /// "Show the answer" or "Complete the circuit" used (on a step that builds: the app completed the circuit).
    pub answer_shown: bool,
    pub done: bool,
    /// The option picked on a step with `choose`.
    pub pick: Option<usize>,
}

/// What a sweep changes in the model, restored when the sweep ends (plan R4).
#[derive(Clone, Debug)]
pub struct SavedTarget {
    pub dt_ms: f64,
    pub seed: u64,
    pub pop: Option<(PopId, String, Option<f64>)>,
    pub proj: Option<(ProjId, String, Option<f64>)>,
}

/// An in-lesson sweep in progress: one run per point, in point order.
#[derive(Clone, Debug)]
pub struct SweepRun {
    pub points: Vec<f64>,
    pub runs: Vec<SimResults>,
    pub saved: SavedTarget,
}

impl SweepRun {
    /// Index of the point being run.
    pub fn index(&self) -> usize {
        self.runs.len()
    }
}

pub struct Capture {
    pub step: usize,
    /// Engine steps of the current run (`plan.total_steps`).
    pub run_steps: u64,
    /// True after the Built event of this run.
    pub armed: bool,
    /// Remapped Frame events (lesson ids), steps 1..=run_steps of the current run.
    pub frames: Vec<Event>,
    pub overrides: Overrides,
    /// Per live condition (prediction: per observe query): None = waiting.
    pub live: Vec<Option<bool>>,
    pub from_demo: bool,
    /// The plan of the current run (sweep: of the current point).
    pub plan: RunPlan,
    pub player: Player,
    pub routes: Vec<ProbeRoute>,
    /// Largest Step chunk (max speed); at most two chunks are in flight.
    pub chunk: u64,
    /// Transport Pause while the experiment runs.
    pub paused: bool,
    pub sweep: Option<SweepRun>,
    /// The network this run simulates (lesson ids; student parts by engine id), stamped into its results.
    pub topology: Topology,
    /// Engine pop -> id in the results: lesson pops by lesson id, student-made pops by their engine id.
    pub inverse: BTreeMap<PopId, String>,
}

impl Capture {
    /// Step of the last frame of the current run.
    pub fn received(&self) -> u64 {
        match self.frames.last() {
            Some(Event::Frame { step, .. }) => *step,
            _ => 0,
        }
    }
    /// The speed this run plays at for the bar's `bar` speed: a short single run plays in slow motion (DN2).
    pub fn speed(&self, bar: f64) -> f64 {
        if self.sweep.is_some() || self.from_demo { bar } else { super::plan::capture_speed(bar, self.plan.duration_ms) }
    }
    /// 0..=1 over the whole experiment (all sweep points).
    pub fn progress(&self) -> f64 {
        let one = self.received() as f64 / self.run_steps.max(1) as f64;
        match &self.sweep {
            Some(s) => (s.index() as f64 + one.min(1.0)) / s.points.len().max(1) as f64,
            None => one.min(1.0),
        }
    }
}

pub struct LessonRun {
    pub entry: usize,
    pub lesson: Lesson,
    pub current: usize,
    pub steps: Vec<StepState>,
    pub pop_map: BTreeMap<String, PopId>,
    /// lesson projection id -> model projection.
    pub proj_map: BTreeMap<String, ProjId>,
    /// Reference tables of the lesson's `reference` / `reference_curve` conditions.
    pub ctx: CheckContext,
    /// The engine sees lesson ids while the lesson runs (plan R12).
    pub ids: plan::IdMap,
    pub results: LessonResults,
    pub capture: Option<Capture>,
    pub obs_base: UiCounters,
    pub hud_collapsed: bool,
    pub demo: Option<DemoRun>,
    pub celebrate: Option<Celebration>,
    pub completed: bool,
    /// Templates of the elements the lesson's steps build (E1).
    pub ghosts: super::ghost::Ghosts,
    /// Parts the student added (kept as they are; graded through role matches and structure conditions).
    pub student_pops: BTreeSet<PopId>,
    pub student_projs: BTreeSet<ProjId>,
    /// Build-slot links the student drew with the other kind (R7): they stay as drawn until the student switches them,
    /// then take the lesson's link.
    pub wrong_kind: BTreeSet<ProjId>,
    /// Structure goals of the current step graded on the live model (build slots, then structure conditions).
    pub live_goals: Vec<ConditionReport>,
    /// Live goals (`Step.live`): sim time the current window may start at (last control change or step entry),
    /// the history step last graded, and the last report that did not pass yet.
    pub live_since_ms: f64,
    pub live_checked: Option<u64>,
    pub live_report: Option<StepReport>,
    /// The current step is live: start free running as soon as the engine can (D1).
    pub live_autostart: bool,
    /// Controls (pop, name) whose value the step changed on entry, until the student moves one (D18).
    pub reset_controls: Vec<(String, String)>,
}

/// A prediction that is followed by a run: it observes queries, extended queries or a sweep.
/// A written step with a run of its own (`run_ms`): the project's Test a prediction runs the student's circuit for
/// a fixed time, so the numbers before and after a change come from the same experiment (M4).
pub fn reflection_runs(step: &Step) -> bool {
    matches!(step.body, StepBody::Reflection { .. }) && step.run_ms.is_some()
}

pub fn prediction_observes(step: &Step) -> bool {
    match &step.body {
        StepBody::Prediction { observe, .. } => !observe.is_empty() || !step.extra_observe.is_empty() || step.sweep.is_some(),
        _ => false,
    }
}

/// Number of marks a step shows: body + extended conditions, observe + extended queries, or curve conditions.
pub fn n_live_of(step: &Step) -> usize {
    match (&step.body, &step.sweep) {
        (StepBody::Prediction { .. }, Some(_)) => 0,
        (StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. }, Some(sw)) => sw.conditions.len(),
        (StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. }, None) => {
            conditions.len() + step.extra_conditions.len()
        }
        (StepBody::Prediction { observe, .. }, None) => observe.len() + step.extra_observe.len(),
        _ => 0,
    }
}

/// What a step checks: its conditions, or the observations of its question.
fn step_queries(step: &bionet_lesson::Step) -> Vec<&bionet_lesson::MetricQuery> {
    match &step.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => conditions.iter().map(|c| &c.query).collect(),
        StepBody::Prediction { observe, .. } => observe.iter().collect(),
        _ => Vec::new(),
    }
}

impl LessonRun {
    /// Where the current step's checks look, once its run finished: (group, from, to) in ms of the run, for the
    /// Scope to highlight (D2). A check over the whole run, a live step and a run not yet finished highlight nothing.
    pub fn evidence(&self) -> Vec<(PopId, f64, f64)> {
        let step = &self.lesson.steps[self.current];
        if step.live.is_some() || self.capture.is_some() || self.steps[self.current].report.is_none() {
            return Vec::new();
        }
        let run_ms = self.lesson.run_ms(step);
        let mut out: Vec<(PopId, f64, f64)> = Vec::new();
        for q in step_queries(step) {
            let (t0, t1) = (q.window.t_start_ms.max(0.0), q.window.t_end_ms.min(run_ms));
            let whole = t0 <= 0.0 && t1 >= run_ms;
            if let (Some(&pop), false) = (self.pop_map.get(&q.pop), whole) {
                if !out.contains(&(pop, t0, t1)) {
                    out.push((pop, t0, t1));
                }
            }
        }
        out
    }

    /// The group whose voltage the current step checks (M2).
    pub fn watched(&self) -> Option<PopId> {
        let q = step_queries(&self.lesson.steps[self.current]).into_iter().find(|q| matches!(q.metric, bionet_lesson::Metric::VMax))?;
        self.pop_map.get(&q.pop).copied()
    }

    pub fn done_count(&self) -> usize {
        self.steps.iter().filter(|s| s.done).count()
    }
    pub fn first_not_done(&self) -> usize {
        self.steps.iter().position(|s| !s.done).unwrap_or(self.steps.len().saturating_sub(1))
    }
    /// Number of graded things the current step shows (see `n_live_of`).
    pub fn n_live(&self, step: usize) -> usize {
        n_live_of(&self.lesson.steps[step])
    }
}

impl BioNetApp {
    pub fn lesson_experiments_allowed(&self) -> bool {
        self.engine_name.as_deref() != Some("mock") && self.status.can_command()
    }

    pub fn start_lesson(&mut self, entry: usize) -> Result<(), String> {
        let lesson = self
            .lessons
            .get(entry)
            .ok_or_else(|| "there is no such lesson".to_string())?
            .lesson
            .clone()?;
        self.stop_demo();
        // what the last attempt passed belongs to it, not to this one (saved work comes back through `restore_work`)
        (self.home.passing_controls, self.home.passing_design, self.home.restored_checks) = (None, None, None);
        if self.lesson.as_ref().is_some_and(|r| r.capture.is_some()) {
            self.stop_experiment();
        }
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        let (mut model, pop_map) = NetworkModel::from_spec(&lesson.network, &self.catalog, &lesson.layout)?;
        for (lid, id) in &pop_map {
            if let (Some(l), Some(p)) = (lesson.label(lid), model.pops.get_mut(id)) {
                p.name = l.text.clone();
            }
        }
        let proj_map = plan::proj_map_of(&model, &lesson.network);
        let ids = plan::IdMap::new(&pop_map, &proj_map);
        self.finish_tidy();
        self.model = model;
        self.reset_link_kind();
        self.selection = Selection::default();
        self.probes = ProbeSet::default();
        self.probe_layout.clear();
        self.interaction = crate::interaction::InteractionState::Idle;
        self.history = SimHistory::new(self.model.dt_ms);
        self.window_ms = crate::app::DEFAULT_WINDOW_MS;
        for p in &lesson.record.probes {
            if let Some(id) = pop_map.get(&p.pop) {
                self.probes.pinned.entry(*id).or_default().extend(p.neurons.iter().copied());
            }
        }
        if lesson.network.pops.iter().any(|p| !lesson.layout.contains_key(&p.id)) {
            self.tidy_now(false);
        }
        let ghosts = super::ghost::Ghosts::extract(&lesson, &mut self.model, &pop_map, &proj_map);
        self.probes.prune(&self.model);
        self.pending_fit = true;
        self.built_hash = None;
        self.undo.clear();
        self.dock_tab = crate::sidedock::DockTab::Lesson;
        self.current_example = None;
        self.doc = Default::default();
        let (ctx, ctx_errors) = plan::load_check_context(&lesson, crate::instruments::overlay::locate_repo_root().as_deref());
        for e in ctx_errors {
            eprintln!("bionet: lesson {}: reference data: {e}", lesson.id);
        }
        let steps = lesson.steps.iter().map(|s| StepState { tasks_done: vec![false; s.tasks.len()], ..Default::default() }).collect();
        self.lesson = Some(LessonRun {
            entry,
            lesson,
            current: 0,
            steps,
            pop_map,
            proj_map,
            ctx,
            ids,
            results: LessonResults::default(),
            capture: None,
            obs_base: self.counters.clone(),
            hud_collapsed: false,
            demo: None,
            celebrate: None,
            completed: false,
            ghosts,
            student_pops: BTreeSet::new(),
            student_projs: BTreeSet::new(),
            wrong_kind: BTreeSet::new(),
            live_goals: Vec::new(),
            live_since_ms: 0.0,
            live_checked: None,
            live_report: None,
            live_autostart: false,
            reset_controls: Vec::new(),
        });
        self.route_engine();
        self.enter_step(0);
        Ok(())
    }

    pub fn leave_lesson(&mut self) {
        self.stop_demo();
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        self.transport.running = false;
        self.probes.pinned.clear();
        self.lesson = None;
        self.model = NetworkModel::new();
        self.selection = Selection::default();
        self.probe_layout.clear();
        self.history = SimHistory::new(self.model.dt_ms);
        self.built_hash = None;
        self.doc = Default::default();
        self.doc.saved_rev = self.undo.rev;
        self.undo.clear();
        self.dock_tab = crate::sidedock::DockTab::Inspector;
        self.pending_fit = true;
        self.window_ms = crate::app::DEFAULT_WINDOW_MS;
    }

    /// A lesson opened from the UI starts at 1x: a live step left at 1/10x would look dead.
    pub(crate) fn reset_speed(&mut self) {
        self.transport.speed_slider = crate::transport::TransportState::default().speed_slider;
    }

    pub fn restart_lesson(&mut self) {
        self.archive_work();
        if let Some(e) = self.lesson.as_ref().map(|r| r.entry) {
            let _ = self.start_lesson(e);
        }
    }

    pub fn enter_step(&mut self, i: usize) {
        self.stop_demo();
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        self.transport.running = false;
        let Some(run) = self.lesson.as_mut() else { return };
        run.capture = None;
        if i > 0 {
            // a later step needs what earlier steps built
            self.materialize_pending(i - 1);
        }
        let Some(run) = self.lesson.as_mut() else { return };
        let lesson = run.lesson.clone();
        let (pop_map, proj_map) = (run.pop_map.clone(), run.proj_map.clone());
        let step = &lesson.steps[i];
        let control_value = |m: &NetworkModel, c: &bionet_lesson::ParamControl| pop_map.get(&c.pop).and_then(|id| m.param(*id, &c.name));
        let before: Vec<Option<f64>> = step.controls.changeable.iter().map(|c| control_value(&self.model, c)).collect();
        // a story step keeps the pushes the student set (unless it sets them itself) and runs with them (DN9)
        let ambient = super::live::ambient_step(&lesson, step);
        let carried: Vec<(PopId, f64)> = if ambient {
            pop_map.iter().filter(|(lp, _)| !step.setup.iter().any(|s| &s.pop == *lp && s.name == crate::dial::PARAM)).filter_map(|(_, id)| self.model.param(*id, crate::dial::PARAM).map(|v| (*id, v))).collect()
        } else {
            Vec::new()
        };
        // base network, step dt, setup and proj_setup (D-F5 order without learner overrides)
        let net = lesson.network_for_run(step, &[], &[]);
        plan::apply_network(&mut self.model, &net, &pop_map, &proj_map);
        for c in &step.controls.changeable {
            if let Some(id) = pop_map.get(&c.pop) {
                if let Some(v) = self.model.param(*id, &c.name) {
                    self.model.set_param(*id, &c.name, v.clamp(c.min, c.max));
                }
            }
        }
        for c in &step.controls.proj_changeable {
            if let Some(&id) = proj_map.get(&c.proj) {
                if let Some(v) = plan::proj_value(&self.model, id, &c.name) {
                    plan::set_proj_value(&mut self.model, id, &c.name, v.clamp(c.min, c.max));
                }
            }
        }
        for (id, v) in &carried {
            self.model.set_param(*id, crate::dial::PARAM, *v);
        }
        let reset_controls = step
            .controls
            .changeable
            .iter()
            .zip(before)
            .filter(|(c, b)| b.zip(control_value(&self.model, c)).is_some_and(|(b, a)| (a - b).abs() > 1e-9))
            .map(|(c, _)| (c.pop.clone(), c.name.clone()))
            .collect();
        self.built_hash = None;
        // the link chip of the step before closes (Designer later 5)
        self.selection.items.retain(|it| !matches!(it, crate::ids::SelItem::Proj(_)));
        // a new step starts from a clean slate: no fill, flash or traces left from the step before (D18)
        self.history = SimHistory::new(self.model.dt_ms);
        let counters = self.counters.clone();
        self.restart_live_window();
        if let Some(run) = self.lesson.as_mut() {
            run.reset_controls = reset_controls;
            run.live_report = None;
            run.live_autostart = run.lesson.steps[i].live.is_some() || carried.iter().any(|(_, v)| *v > 0.0);
            run.current = i;
            run.obs_base = counters;
            run.hud_collapsed = false;
        }
        // a step that builds frames the lesson's parts and the ghosts to fill (F4)
        if !step.build.is_empty() || step.free_build.is_some() {
            self.pending_fit = true;
        }
        self.undo.clear();
    }

    /// Daily experiment (game plan section 10.3): mark the steps before `i` done for this run only (no progress
    /// write) and enter step `i`.
    pub fn fast_forward_lesson(&mut self, i: usize) {
        let Some(run) = self.lesson.as_mut() else { return };
        if i >= run.steps.len() {
            return;
        }
        for s in run.steps.iter_mut().take(i) {
            s.done = true;
        }
        self.enter_step(i);
    }

    pub fn lesson_goto(&mut self, i: usize) {
        let Some(run) = self.lesson.as_ref() else { return };
        if i < run.steps.len() && i <= run.first_not_done() {
            self.enter_step(i);
        }
    }

    pub fn lesson_back(&mut self) {
        if let Some(c) = self.lesson.as_ref().map(|r| r.current) {
            if c > 0 {
                self.enter_step(c - 1);
            }
        }
    }

    pub fn lesson_next(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let cur = run.current;
        let narrative = matches!(run.lesson.steps[cur].body, StepBody::Narrative { .. });
        let built = run.live_goals.iter().all(|g| g.passed);
        if narrative && built && run.steps[cur].tasks_done.iter().all(|d| *d) {
            run.steps[cur].done = true;
        }
        let last = cur + 1 == run.steps.len();
        let done = run.steps[cur].done;
        if last {
            if let Some(c) = run.celebrate.as_mut() {
                let _ = c;
            } else if run.completed && run.done_count() == run.steps.len() {
                let now = self.now_s;
                if let Some(run) = self.lesson.as_mut() {
                    run.celebrate = Some(Celebration::new(now, run.lesson.quiz.len()));
                }
            }
            self.note_progress();
            return;
        }
        self.note_progress();
        if done {
            self.enter_step(cur + 1);
        }
    }

    /// Writes progress after a step became done and detects completion.
    pub(crate) fn note_progress(&mut self) {
        let now = self.now_s;
        let Some(run) = self.lesson.as_mut() else { return };
        let done = run.done_count() as u32;
        let total = run.steps.len() as u32;
        let id = run.lesson.id.clone();
        let all = done == total;
        let newly_complete = all && !run.completed;
        if newly_complete {
            run.completed = true;
            if run.lesson.steps[run.current].transfer.is_none() {
                run.celebrate = Some(Celebration::new(now, run.lesson.quiz.len()));
            }
        }
        let before = self.progress.lessons.get(&id).cloned();
        self.progress.record(&id, done, total, newly_complete || (all && run.completed));
        if before.as_ref() != self.progress.lessons.get(&id) {
            crate::storage::write_json(self.paths.progress().as_deref(), &self.progress);
        }
    }

    pub fn set_lesson_control(&mut self, pop: &str, name: &str, value: f64) {
        self.set_control_inner(pop, name, value, true);
    }

    fn set_control_inner(&mut self, pop: &str, name: &str, value: f64, user: bool) {
        let Some(run) = self.lesson.as_ref() else { return };
        let step = &run.lesson.steps[run.current];
        let Some(ctl) = step.controls.changeable.iter().find(|c| c.pop == pop && c.name == name).cloned() else { return };
        let Some(&id) = run.pop_map.get(pop) else { return };
        let mut v = value.clamp(ctl.min, ctl.max);
        if ctl.step > 0.0 {
            v = (ctl.min + ((v - ctl.min) / ctl.step).round() * ctl.step).clamp(ctl.min, ctl.max);
        }
        if user {
            let word = run.lesson.label(&format!("{pop}.{name}")).map_or_else(|| name.replace('_', " "), |l| l.text.clone());
            self.undo.record(&format!("Change {word}"), Some(UndoKey::LessonControl(pop.to_string(), name.to_string())), &self.model);
        }
        self.model.set_param(id, name, v);
        if user {
            self.restart_live_window();
            if let Some(run) = self.lesson.as_mut() {
                run.reset_controls.clear();
            }
        }
        let decl = self.model.pops.get(&id).and_then(|p| self.catalog.get(&p.component)).and_then(|ir| ir.params.iter().find(|d| d.name == name)).cloned();
        if let Some(decl) = decl {
            // live only into a network this lesson built (another lesson's network may still be loaded)
            let (_, outcome) = param_outcome(id, &decl, v, self.engine_has_model());
            if let crate::inspector::ParamOutcome::SendLive(cmd) = outcome {
                self.outbox.push(*cmd);
            }
        }
        if user {
            self.stale_capture();
        }
    }

    /// A projection knob of the current step (`controls.proj_changeable`; `weight` = the projection weight).
    pub fn set_lesson_proj_control(&mut self, proj: &str, name: &str, value: f64) {
        self.set_proj_control_inner(proj, name, value, true);
    }

    fn set_proj_control_inner(&mut self, proj: &str, name: &str, value: f64, user: bool) {
        let Some(run) = self.lesson.as_ref() else { return };
        let step = &run.lesson.steps[run.current];
        let Some(ctl) = step.controls.proj_changeable.iter().find(|c| c.proj == proj && c.name == name).cloned() else { return };
        let Some(&id) = run.proj_map.get(proj) else { return };
        let mut v = value.clamp(ctl.min, ctl.max);
        if ctl.step > 0.0 {
            v = (ctl.min + ((v - ctl.min) / ctl.step).round() * ctl.step).clamp(ctl.min, ctl.max);
        }
        if user {
            let word = run.lesson.label(&format!("{proj}.{name}")).map_or_else(|| name.replace('_', " "), |l| l.text.clone());
            self.undo.record(&format!("Change {word}"), Some(UndoKey::LessonControl(format!("proj:{proj}"), name.to_string())), &self.model);
        }
        plan::set_proj_value(&mut self.model, id, name, v);
        if user {
            self.restart_live_window();
            self.stale_capture();
        }
    }

    /// The learner changed a setting while their experiment ran: it no longer shows their settings.
    fn stale_capture(&mut self) {
        if self.lesson.as_ref().is_some_and(|r| r.capture.as_ref().is_some_and(|c| !c.from_demo)) {
            self.stop_experiment();
            self.toast("You changed a setting. Run the experiment again to check.");
        }
    }

    fn step_needs_run(&self) -> bool {
        let Some(run) = self.lesson.as_ref() else { return false };
        let i = run.current;
        let step = &run.lesson.steps[i];
        match &step.body {
            b if b.needs_run() => true,
            StepBody::Prediction { .. } => prediction_observes(step) && run.steps[i].answer.is_some(),
            _ => reflection_runs(step),
        }
    }

    /// The learner's values of the current step's controls (pop and projection knobs).
    pub fn current_overrides(&self) -> Overrides {
        let Some(run) = self.lesson.as_ref() else { return Overrides::default() };
        let step = &run.lesson.steps[run.current];
        let pops = step
            .controls
            .changeable
            .iter()
            .filter_map(|c| {
                let id = run.pop_map.get(&c.pop)?;
                Some(ParamSet { pop: c.pop.clone(), name: c.name.clone(), value: self.model.param(*id, &c.name)? })
            })
            .collect();
        let projs = step
            .controls
            .proj_changeable
            .iter()
            .filter_map(|c| {
                let id = run.proj_map.get(&c.proj)?;
                Some(ProjParamSet { proj: c.proj.clone(), name: c.name.clone(), value: plan::proj_value(&self.model, *id, &c.name)? })
            })
            .collect();
        Overrides { pops, projs }
    }

    /// Firing-rate badges on the canvas (R4b): on the free bench, and in a challenge or the project from its free
    /// build on. Guided lessons keep them off, so a guess is never answered on the canvas.
    pub fn rate_badges_shown(&self) -> bool {
        self.lesson.as_ref().is_none_or(|r| r.lesson.steps[..=r.current.min(r.lesson.steps.len().saturating_sub(1))].iter().any(|s| s.free_build.is_some()))
    }

    /// Why the current step cannot run on this engine (plan R8), or None.
    pub fn lesson_engine_refusal(&self) -> Option<String> {
        let run = self.lesson.as_ref()?;
        if self.engine_name.as_deref() != Some(crate::refclient::REF_ENGINE_NAME) {
            return None;
        }
        let needs = crate::tutorial::avail::full_engine_needs_step(&run.lesson, &run.lesson.steps[run.current]);
        let first = needs.first()?;
        Some(format!("This experiment needs the full engine: the built-in engine cannot {first}. You can still read the lesson and use the widgets."))
    }

    pub fn start_experiment(&mut self, from_demo: bool) {
        if !self.lesson_experiments_allowed() || !self.step_needs_run() {
            return;
        }
        if let Some(msg) = self.lesson_engine_refusal() {
            self.toast(msg);
            return;
        }
        if self.lesson.as_ref().is_some_and(|r| r.capture.is_some()) {
            self.stop_experiment();
        }
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        if let Some(run) = self.lesson.as_mut() {
            run.live_autostart = false;
        }
        let Some(run) = self.lesson.as_ref() else { return };
        let i = run.current;
        let step = run.lesson.steps[i].clone();
        let run_ms = run.lesson.run_ms(&step);
        let ov = self.current_overrides();
        let points = step.sweep.as_ref().map(|s| s.points());
        let plan = match run.lesson.run_plan(&step, &ov, points.as_ref().map(|_| 0)) {
            Ok(p) => p,
            Err(e) => {
                self.toast(format!("This step cannot run: {e}. Choose Start over to reload the lesson."));
                return;
            }
        };
        let saved = points.as_ref().map(|_| self.saved_target(&step));
        // the Scope shows the whole run, from 0 to its end (D2)
        self.window_ms = run_ms;
        if let Some(n) = plan.notes.first() {
            self.toast(format!("Long run: {n}"));
        }
        let (routes, topology, inverse) = self.begin_run(&plan);
        let neurons: u64 = self.model.pops.values().map(|p| p.size as u64).sum();
        let n_live = n_live_of(&step);
        if let Some(run) = self.lesson.as_mut() {
            run.capture = Some(Capture {
                step: i,
                run_steps: plan.total_steps,
                armed: false,
                frames: Vec::new(),
                overrides: ov,
                live: vec![None; n_live],
                from_demo,
                player: Player::new(&plan),
                plan,
                routes,
                chunk: max_chunk(neurons),
                paused: false,
                sweep: points.zip(saved).map(|(points, saved)| SweepRun { points, runs: Vec::new(), saved }),
                topology,
                inverse,
            });
        }
        self.transport.running = true;
    }

    /// Write the plan's network into the model and queue LoadComponent/Build, the app's probes and the lesson's
    /// extra probes. The model is the student's network: lesson parts not built yet are absent and the student's
    /// own parts are in it (E1, E2). Returns the probe routes, the simulated topology and the results' pop ids.
    fn begin_run(&mut self, p: &RunPlan) -> (Vec<ProbeRoute>, Topology, BTreeMap<PopId, String>) {
        let Some(run) = self.lesson.as_ref() else { return (vec![], Topology::default(), BTreeMap::new()) };
        // only what the model has: a ghost's probes would ask the engine for a missing pop
        let pop_map: BTreeMap<String, PopId> = run.pop_map.iter().filter(|(_, id)| self.model.pops.contains_key(id)).map(|(k, v)| (k.clone(), *v)).collect();
        let proj_map: BTreeMap<String, ProjId> = run.proj_map.iter().filter(|(_, id)| self.model.projs.contains_key(id)).map(|(k, v)| (k.clone(), *v)).collect();
        let lesson = run.lesson.clone();
        plan::apply_network(&mut self.model, &p.network, &pop_map, &proj_map);
        let topology = super::structure::lesson_topology(&self.model, &run.ids);
        let mut inverse: BTreeMap<PopId, String> = self.model.pops.keys().map(|id| (*id, id.engine_id())).collect();
        inverse.extend(pop_map.iter().map(|(k, v)| (*v, k.clone())));
        self.built_hash = None;
        let mut cmds = self.do_build();
        let model = &self.model;
        let catalog = &self.catalog;
        let pp = plan::probe_routes(&lesson, &self.probe_layout, &pop_map, &proj_map, |pid| {
            model.pops.get(&pid).and_then(|q| catalog.first_probe_state(&q.component)).map(String::from)
        });
        cmds.extend(pp.extra);
        self.outbox.extend(cmds);
        (pp.routes, topology, inverse)
    }

    fn saved_target(&self, step: &Step) -> SavedTarget {
        let mut s = SavedTarget { dt_ms: self.model.dt_ms, seed: self.model.seed, pop: None, proj: None };
        let (Some(run), Some(sw)) = (self.lesson.as_ref(), step.sweep.as_ref()) else { return s };
        match sw.target() {
            SweepTarget::Pop(p) => {
                if let Some(&id) = run.pop_map.get(p) {
                    s.pop = Some((id, sw.name.clone(), self.model.param(id, &sw.name)));
                }
            }
            SweepTarget::Proj(p) => {
                if let Some(&id) = run.proj_map.get(p) {
                    s.proj = Some((id, sw.name.clone(), plan::proj_value(&self.model, id, &sw.name)));
                }
            }
            SweepTarget::Global => {}
        }
        s
    }

    fn restore_target(&mut self, s: &SavedTarget) {
        self.model.dt_ms = s.dt_ms;
        self.model.seed = s.seed;
        if let Some((id, name, Some(v))) = &s.pop {
            self.model.set_param(*id, name, *v);
        }
        if let Some((id, name, Some(v))) = &s.proj {
            plan::set_proj_value(&mut self.model, *id, name, *v);
        }
    }

    /// End the experiment without a result (Stop, a changed setting, an error).
    fn abort_capture(&mut self, toast: Option<String>) {
        let cap = self.lesson.as_mut().and_then(|r| r.capture.take());
        if let Some(sw) = cap.as_ref().and_then(|c| c.sweep.as_ref()) {
            let saved = sw.saved.clone();
            self.restore_target(&saved);
        }
        if let Some(t) = toast {
            self.toast(t);
        }
    }

    pub fn stop_experiment(&mut self) {
        self.abort_capture(None);
        if self.transport.running {
            self.run_transport(TransportCmd::Pause);
        }
        self.transport.running = false;
    }

    /// Transport commands while an experiment plays (plan R3): Pause/Run pause and resume the player, speed changes
    /// only change its pacing, Step/Seek/Build end the experiment first. Returns true when the command was handled.
    pub(crate) fn lesson_transport_intercept(&mut self, cmd: TransportCmd) -> bool {
        let Some(cap) = self.lesson.as_mut().and_then(|r| r.capture.as_mut()) else { return false };
        match cmd {
            TransportCmd::SpeedChanged => true,
            TransportCmd::Pause => {
                cap.paused = true;
                self.transport.running = false;
                true
            }
            TransportCmd::Run => {
                cap.paused = false;
                self.transport.running = true;
                true
            }
            TransportCmd::Toggle => {
                cap.paused = !cap.paused;
                self.transport.running = !cap.paused;
                true
            }
            TransportCmd::InspectAt(_) => false,
            TransportCmd::Step | TransportCmd::SeekTo(_) | TransportCmd::ConfirmRewind(_) | TransportCmd::Build => {
                self.stop_experiment();
                false
            }
        }
    }

    /// A command on its way to the engine: lesson ids while a lesson runs (plan R12).
    pub(crate) fn lesson_command_out(&self, cmd: Command) -> Command {
        match self.lesson.as_ref() {
            Some(r) => r.ids.command(cmd),
            None => cmd,
        }
    }

    /// An event from the engine: back to the app's ids while a lesson runs (plan R12).
    pub(crate) fn lesson_event_in(&self, ev: Event) -> Event {
        match self.lesson.as_ref() {
            Some(r) => r.ids.event(ev),
            None => ev,
        }
    }

    /// Called by pump_engine for every event, before the history ingests it.
    pub(crate) fn capture_event(&mut self, ev: &Event) {
        let Some(cap) = self.lesson.as_mut().and_then(|r| r.capture.as_mut()) else { return };
        match ev {
            Event::Built { .. } => cap.armed = true,
            Event::Error { code, message } => {
                let msg = if cap.armed { format!("The run stopped: {message} (code {code}). Press Run the experiment to try again.") } else { format!("The run did not start: {message} (code {code}). Press Run the experiment to try again, or choose Start over.") };
                self.abort_capture(Some(msg));
                self.transport.running = false;
            }
            Event::Frame { step, .. } if cap.armed && *step <= cap.run_steps => {
                if let Some(mut f) = plan::remap_frame(ev, &cap.routes, &cap.inverse) {
                    // probe decimation (PF6): drop the probe values the plan does not keep; a frame left
                    // empty only replaces a trailing empty one, so `frames.last()` stays the latest step
                    cap.plan.decimate(&mut f);
                    if cap.frames.last().is_some_and(|l| !plan::frame_carries(l)) {
                        cap.frames.pop();
                    }
                    cap.frames.push(f);
                }
            }
            _ => {}
        }
    }

    pub fn lesson_tick(&mut self) {
        if self.lesson.is_none() {
            return;
        }
        let finish = self.lesson.as_ref().and_then(|r| r.capture.as_ref()).is_some_and(|c| c.armed && c.player.finished_sending() && c.received() >= c.run_steps);
        if finish {
            self.finalize_capture();
        } else {
            self.update_live();
        }
        self.drive_capture();
        self.reconcile_lesson_edits();
        self.autostart_live();
        self.update_live_goal();
        if let Some(run) = self.lesson.as_ref() {
            let goals = super::structure::live_goals(run, &self.model);
            if let Some(run) = self.lesson.as_mut() {
                run.live_goals = goals;
            }
        }
        self.observe_tasks();
        self.update_done();
        self.demo_tick();
    }

    /// Send the next Step chunks and protocol changes of the running experiment.
    fn drive_capture(&mut self) {
        let bar = speed_from_slider(self.transport.speed_slider);
        let now_s = self.now_s;
        let Some(run) = self.lesson.as_mut() else { return };
        let (pop_map, proj_map) = (&run.pop_map, &run.proj_map);
        let Some(cap) = run.capture.as_mut() else { return };
        if !cap.armed || cap.paused {
            return;
        }
        let received = cap.received();
        let speed = cap.speed(bar);
        let budget = cap.player.budget(speed, cap.plan.network.dt_ms, cap.chunk, now_s);
        for c in cap.player.next(budget, received, 2 * cap.chunk) {
            match c {
                PlayCmd::Step(n) => self.outbox.push(Command::Step { steps: n }),
                PlayCmd::Set(s) => {
                    let target = match (&s.pop, &s.proj) {
                        (Some(p), _) => pop_map.get(p).map(|id| id.engine_id()),
                        (None, Some(j)) => proj_map.get(j).map(|id| id.engine_id()),
                        _ => None,
                    };
                    if let Some(pop) = target {
                        self.outbox.push(Command::SetParam { pop, name: s.name.clone(), value: s.value });
                    }
                }
            }
        }
    }

    fn update_live(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let lesson = &run.lesson;
        let Some(cap) = run.capture.as_mut() else { return };
        if cap.sweep.is_some() {
            return;
        }
        let Some(Event::Frame { t_ms, .. }) = cap.frames.last() else { return };
        let t = *t_ms;
        let step = &lesson.steps[cap.step];
        let queries: Vec<(&bionet_lesson::MetricQuery, Option<&bionet_lesson::Test>)> = match &step.body {
            StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => {
                conditions.iter().map(|c| (&c.query, Some(&c.test))).collect()
            }
            StepBody::Prediction { observe, .. } => observe.iter().map(|q| (q, None)).collect(),
            _ => return,
        };
        let ready: Vec<usize> = queries.iter().enumerate().filter(|(k, (q, _))| cap.live.get(*k) == Some(&None) && q.window.t_end_ms <= t + 1e-9).map(|(k, _)| k).collect();
        if ready.is_empty() {
            return;
        }
        let Ok(sim) = SimResults::from_frames(&cap.frames, &lesson.probe_specs(), cap.plan.params(), t) else { return };
        for k in ready {
            let (q, test) = queries[k];
            let Some(size) = cap.topology.pop(&q.pop).map(|p| p.size) else {
                cap.live[k] = Some(false); // a lesson pop the student has not built yet
                continue;
            };
            let ok = match evaluate(q, &sim, size) {
                Ok(x) => test.is_none_or(|tst| tst.eval(x)),
                Err(_) => false,
            };
            cap.live[k] = Some(ok);
        }
    }

    fn finalize_capture(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let Some(mut cap) = run.capture.take() else { return };
        let step = run.lesson.steps[cap.step].clone();
        let sim = SimResults::from_frames(&cap.frames, &run.lesson.probe_specs(), cap.plan.params(), cap.plan.duration_ms);
        let mut sim = match sim {
            Ok(s) => s,
            Err(e) => {
                let msg = if matches!(e, bionet_lesson::ResultsError::UnknownProbeKey(_)) {
                    "The voltage recording failed. Run again.".to_string()
                } else {
                    format!("The recording failed: {e}. Run again.")
                };
                run.capture = Some(cap);
                self.abort_capture(Some(msg));
                self.transport.running = false;
                return;
            }
        };
        cap.plan.stamp(&mut sim);
        sim.topology = Some(cap.topology.clone());
        // the student's own parts ran with their own settings: behaviour checks read them (a push of its own)
        let own = Lesson::flatten_params(&super::structure::lesson_spec(&self.model, &run.ids));
        let known: std::collections::BTreeSet<String> = sim.params.iter().map(|p| p.pop.clone()).collect();
        sim.params.extend(own.into_iter().filter(|p| !known.contains(&p.pop)));
        let single = match cap.sweep.as_mut() {
            None => Some(sim),
            Some(sw) => {
                sw.runs.push(sim);
                let k = sw.runs.len();
                if k < sw.points.len() {
                    // next sweep point: fresh plan, fresh build, same player rules
                    match run.lesson.run_plan(&step, &cap.overrides, Some(k)) {
                        Ok(p) => {
                            cap.run_steps = p.total_steps;
                            cap.armed = false;
                            cap.frames.clear();
                            cap.player = Player::new(&p);
                            cap.plan = p.clone();
                            run.capture = Some(cap);
                            let (routes, topology, inverse) = self.begin_run(&p);
                            if let Some(c) = self.lesson.as_mut().and_then(|r| r.capture.as_mut()) {
                                (c.routes, c.topology, c.inverse) = (routes, topology, inverse);
                            }
                        }
                        Err(e) => {
                            run.capture = Some(cap);
                            self.abort_capture(Some(format!("The sweep stopped: {e}. Press Run the experiment to try again.")));
                            self.transport.running = false;
                        }
                    }
                    return;
                }
                None
            }
        };
        // the experiment is complete
        self.transport.running = false;
        if let Some(sw) = cap.sweep.as_ref() {
            let saved = sw.saved.clone();
            self.restore_target(&saved);
        }
        if cap.from_demo {
            return;
        }
        let Some(run) = self.lesson.as_mut() else { return };
        match (single, cap.sweep) {
            (Some(sim), _) => {
                run.results.runs.insert(step.id.clone(), sim);
            }
            (None, Some(sw)) => {
                run.results.sweeps.insert(step.id.clone(), sw.runs);
            }
            (None, None) => {}
        }
        let report = check_with(&run.lesson, &run.results, &run.ctx);
        if let Some(sr) = report.steps.iter().find(|s| s.step_id == step.id) {
            run.steps[cap.step].report = Some(sr.clone());
        }
        if step.sweep.is_some() {
            self.install_sweep_instruments(cap.step);
        }
        self.sync_probes();
    }

    /// Hand a finished lesson sweep to the step's `sweep_curve` / `bifurcation` instruments (plan R10).
    fn install_sweep_instruments(&mut self, i: usize) {
        use crate::instruments::{Instrument, SweepData};
        let Some(run) = self.lesson.as_ref() else { return };
        let step = &run.lesson.steps[i];
        let (Some(sw), Some(runs)) = (step.sweep.as_ref(), run.results.sweeps.get(&step.id)) else { return };
        let specs: Vec<Instrument> = run
            .lesson
            .instruments_for(step)
            .iter()
            .filter_map(|x| serde_json::to_value(x).ok().and_then(|v| serde_json::from_value::<Instrument>(v).ok()))
            .filter(|x| matches!(x, Instrument::SweepCurve { .. } | Instrument::Bifurcation { .. }))
            .collect();
        if specs.is_empty() {
            return;
        }
        let param = match sw.target() {
            SweepTarget::Pop(p) | SweepTarget::Proj(p) => format!("{p}.{}", sw.name),
            SweepTarget::Global => sw.name.clone(),
        };
        let dt = run.lesson.dt_ms(step);
        let mut by_kind: Vec<(Instrument, SweepData)> = Vec::new();
        for spec in specs {
            let only = match spec {
                Instrument::SweepCurve { .. } => sw.y.pop.as_deref(),
                _ => None,
            };
            let points = sw.points().into_iter().zip(runs).map(|(x, r)| (x, plan::sim_to_instrument_data(r, &run.lesson, r.dt_ms.unwrap_or(dt), only))).collect();
            by_kind.push((spec, SweepData { param: param.clone(), points, errors: vec![] }));
        }
        for (spec, data) in by_kind {
            let k = match self.instruments.panels.iter().position(|p| p.spec == spec) {
                Some(k) => k,
                None => self.instruments.open(spec) - 1,
            };
            self.instruments.panels[k].set_sweep(data);
            self.instruments.tab = k + 1;
        }
    }

    /// Live marks of the current step: from the running capture, else from the stored report.
    pub fn live_marks(run: &LessonRun) -> Vec<Option<bool>> {
        let i = run.current;
        let n = run.n_live(i);
        if let Some(c) = run.capture.as_ref().filter(|c| c.step == i) {
            return c.live.clone();
        }
        if let (None, Some(r)) = (&run.steps[i].report, &run.live_report) {
            return super::live::live_marks(r, n);
        }
        match &run.steps[i].report {
            Some(r) if run.lesson.steps[i].live.is_some() => super::live::live_marks(r, n),
            Some(r) if !r.observed.is_empty() => r.observed.iter().map(|c| Some(c.passed)).collect(),
            Some(r) if r.conditions.len() >= n => r.conditions[r.conditions.len() - n..].iter().map(|c| Some(c.passed)).collect(),
            _ => vec![None; n],
        }
    }

    fn observe_tasks(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        if run.demo.is_some() {
            return;
        }
        let step = &run.lesson.steps[run.current];
        let now = self.counters.clone();
        let latch: Vec<usize> = step
            .tasks
            .iter()
            .enumerate()
            .filter(|(k, t)| {
                !run.steps[run.current].tasks_done[*k]
                    && task_done(
                        t,
                        &TaskObs {
                            base: &run.obs_base,
                            now: &now,
                            zoom: self.view.zoom,
                            selection: &self.selection,
                            probes: &self.probes,
                            history: &self.history,
                            pop_map: &run.pop_map,
                        },
                    )
            })
            .map(|(k, _)| k)
            .collect();
        if latch.is_empty() {
            return;
        }
        if let Some(run) = self.lesson.as_mut() {
            let cur = run.current;
            for k in latch {
                run.steps[cur].tasks_done[k] = true;
            }
        }
    }

    fn update_done(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let cur = run.current;
        if run.steps[cur].done {
            return;
        }
        let st = &run.steps[cur];
        let step = &run.lesson.steps[cur];
        let done = match &step.body {
            StepBody::Narrative { .. } => false,
            StepBody::Prediction { .. } => st.answer.is_some() && (!prediction_observes(step) || st.report.is_some()),
            StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. } => {
                st.report.as_ref().is_some_and(|r| r.outcome == Outcome::Passed)
            }
            StepBody::Reflection { .. } => matches!(&st.answer, Some(LearnerAnswer::Text(t)) if !t.trim().is_empty()),
        };
        if done {
            run.steps[cur].done = true;
            self.note_progress();
        }
    }

    pub fn lock_guess(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let cur = run.current;
        let StepBody::Prediction { .. } = run.lesson.steps[cur].body else { return };
        let st = &mut run.steps[cur];
        let ans = match (&run.lesson.steps[cur].body, st.draft_choice) {
            (StepBody::Prediction { answer: bionet_lesson::Answer::Choice { .. }, .. }, Some(c)) => LearnerAnswer::Choice(c),
            (StepBody::Prediction { answer: bionet_lesson::Answer::Numeric { .. }, .. }, _) if st.numeric_touched => LearnerAnswer::Numeric(st.draft_numeric),
            _ => return,
        };
        st.answer = Some(ans.clone());
        let id = run.lesson.steps[cur].id.clone();
        run.results.answers.insert(id, ans);
        self.update_done();
    }

    pub fn submit_reflection(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let cur = run.current;
        let text = run.steps[cur].draft_text.trim().to_string();
        if text.is_empty() || !matches!(run.lesson.steps[cur].body, StepBody::Reflection { .. }) {
            return;
        }
        if run.lesson.steps[cur].choose.is_some() && run.steps[cur].pick.is_none() {
            self.toast(super::choose::PICK_FIRST);
            return;
        }
        let id = run.lesson.steps[cur].id.clone();
        run.steps[cur].answer = Some(LearnerAnswer::Text(text.clone()));
        run.results.answers.insert(id, LearnerAnswer::Text(text));
        self.update_done();
    }

    /// Values of the reference solution of the current step (pops and projections).
    pub(super) fn answer_values(&self) -> Overrides {
        let Some(run) = self.lesson.as_ref() else { return Overrides::default() };
        Lesson::learner_solution(&run.lesson.steps[run.current])
    }

    /// The step has values to show as its answer. A step that builds has "Complete the circuit" instead.
    pub fn has_answer(&self) -> bool {
        let v = self.answer_values();
        (!v.pops.is_empty() || !v.projs.is_empty()) && !self.step_builds()
    }

    /// "Show the answer" is offered: on a challenge only once the student has run a try and seen every hint (fix
    /// round 1, ruling 7); elsewhere whenever there is an answer.
    pub fn answer_offered(&self) -> bool {
        let Some(run) = self.lesson.as_ref() else { return false };
        let (c, st) = (run.current, &run.steps[run.current]);
        let earned = match &run.lesson.steps[c].body {
            StepBody::Challenge { hints, .. } => st.hints_shown >= hints.len() && st.report.is_some(),
            _ => true,
        };
        earned && self.has_answer()
    }

    pub(super) fn apply_answer(&mut self, vals: &Overrides) {
        for v in &vals.pops {
            self.set_control_inner(&v.pop, &v.name, v.value, false);
        }
        for v in &vals.projs {
            self.set_proj_control_inner(&v.proj, &v.name, v.value, false);
        }
    }

    /// Set the step's answer values; on a step that builds, complete the circuit.
    pub fn show_answer(&mut self) {
        if self.step_builds() {
            self.complete_circuit();
            return;
        }
        let vals = self.answer_values();
        if vals.pops.is_empty() && vals.projs.is_empty() {
            return;
        }
        self.undo.record("Show the answer", None, &self.model);
        self.apply_answer(&vals);
        if let Some(run) = self.lesson.as_mut() {
            let c = run.current;
            run.steps[c].answer_shown = true;
        }
        self.toast("Here is one answer. Press Run the experiment to see it work.");
    }

    pub fn show_finished(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        let Some(target) = run.lesson.steps.iter().rposition(|s| s.body.needs_run()) else { return };
        self.enter_step(target);
        let vals = self.answer_values();
        self.apply_answer(&vals);
        self.start_experiment(false);
    }

    pub fn more_hint(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let c = run.current;
        if let StepBody::Challenge { hints, .. } = &run.lesson.steps[c].body {
            if run.steps[c].hints_shown < hints.len() {
                run.steps[c].hints_shown += 1;
            }
        }
    }

    /// Test-only helpers.
    #[doc(hidden)]
    pub fn debug_complete_tasks(&mut self) {
        if let Some(run) = self.lesson.as_mut() {
            let c = run.current;
            for d in run.steps[c].tasks_done.iter_mut() {
                *d = true;
            }
        }
    }
    #[doc(hidden)]
    pub fn debug_mark_done_until(&mut self, i: usize) {
        if let Some(run) = self.lesson.as_mut() {
            for s in run.steps.iter_mut().take(i) {
                s.done = true;
            }
        }
    }
    #[doc(hidden)]
    pub fn debug_mark_all_done(&mut self) {
        if let Some(run) = self.lesson.as_mut() {
            for s in run.steps.iter_mut() {
                s.done = true;
            }
        }
        self.note_progress();
    }
}
