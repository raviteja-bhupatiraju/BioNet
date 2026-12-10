//! Live goals (`Step.live`): while the simulation runs freely, the step's spike conditions are graded on the last
//! `window_ms` of the recorded history, so a goal ticks while the student turns a dial and the step passes with the
//! same report as a "Run to test" capture. Only a full window recorded since the last build and the last control
//! change counts, so the result never mixes old settings with new ones.
use super::run::LessonRun;
use crate::app::BioNetApp;
use crate::recording::SimHistory;
use bionet_lesson::{check_with, Lesson, Outcome, SimResults, Step, StepBody, StepReport};
use std::collections::BTreeMap;

/// The live window `(t_end - window, t_end]` of the history as results of a run of `window` ms (times from 0).
pub fn window_results(history: &SimHistory, names: &BTreeMap<crate::ids::PopId, String>, t_end: f64, window: f64) -> SimResults {
    let lo = t_end - window;
    let mut r = SimResults { duration_ms: window, ..Default::default() };
    for s in history.spikes_in_window(t_end, window) {
        let t = s.step as f64 * history.dt_ms - lo;
        if t <= 1e-9 {
            continue; // belongs to the window before
        }
        if let Some(name) = names.get(&s.pop) {
            r.spikes.entry(name.clone()).or_default().push((s.idx, t));
        }
    }
    r
}

/// A story or a question with nothing to build, in a path lesson of single neurons (DN9): it keeps the pushes the
/// student set and runs, so the neuron they tuned keeps firing behind the words and the end card.
pub fn ambient_step(lesson: &Lesson, step: &Step) -> bool {
    matches!(step.body, StepBody::Narrative { .. } | StepBody::Reflection { .. })
        && step.build.is_empty()
        && step.free_build.is_none()
        && lesson.id.starts_with(crate::tutorial::data::PATH_PREFIX)
        && !lesson.network.pops.is_empty()
        && lesson.network.pops.iter().all(|p| p.size == 1)
}

impl BioNetApp {
    /// True while the model's own network runs freely (built, not stale, no capture).
    fn live_running(&self) -> bool {
        self.transport.running
            && self.status.is_built()
            && self.built_hash == Some(self.model.structure_hash(&self.catalog))
            && self.lesson.as_ref().is_some_and(|r| r.capture.is_none())
    }

    /// Grade the current live step on the latest window (once per new history step).
    pub(crate) fn update_live_goal(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        let i = run.current;
        let step = &run.lesson.steps[i];
        let Some(window) = step.live.as_ref().map(|l| l.window_ms) else { return };
        let t_end = self.history.t_ms();
        // a rebuild restarts the history at 0: the window then starts with it
        let since = if run.live_since_ms > t_end { 0.0 } else { run.live_since_ms };
        if !self.live_running() || run.live_checked == self.history.latest_step || t_end - since < window - 1e-9 {
            return;
        }
        let sim = self.live_sim(run, t_end, window);
        let mut results = run.results.clone();
        results.runs.insert(step.id.clone(), sim.clone());
        let report = check_with(&run.lesson, &results, &run.ctx).steps.into_iter().find(|s| s.step_id == step.id);
        let latest = self.history.latest_step;
        let Some(run) = self.lesson.as_mut() else { return };
        run.live_checked = latest;
        match report {
            Some(r) if r.outcome == Outcome::Passed => {
                run.results.runs.insert(run.lesson.steps[i].id.clone(), sim);
                run.steps[i].report = Some(r);
                run.live_report = None;
            }
            // after the step is done the card keeps showing what the neuron does now (N5): no stale tick or number
            Some(r) if run.steps[i].done => run.steps[i].report = Some(r),
            r => run.live_report = r,
        }
    }

    /// The live window with the model's parameters and structure under the ids the checker uses.
    fn live_sim(&self, run: &LessonRun, t_end: f64, window: f64) -> SimResults {
        let spec = super::structure::lesson_spec(&self.model, &run.ids);
        let mut names: BTreeMap<crate::ids::PopId, String> = self.model.pops.keys().map(|id| (*id, id.engine_id())).collect();
        names.extend(run.pop_map.iter().map(|(k, v)| (*v, k.clone())));
        let mut sim = window_results(&self.history, &names, t_end, window);
        sim.params = Lesson::flatten_params(&spec);
        sim.proj_params = Lesson::flatten_proj_params(&spec);
        sim.dt_ms = Some(spec.dt_ms);
        sim.seed = Some(spec.seed);
        sim.topology = Some(bionet_lesson::Topology::of(&spec));
        sim
    }

    /// The current step is graded live (and no experiment plays): Run means free running here, not a capture.
    pub(crate) fn on_live_step(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.capture.is_none() && r.lesson.steps[r.current].live.is_some())
    }

    /// Entering a live step starts the free-running simulation once the engine can take it, so the dial acts at
    /// once and the goal ticks while it runs.
    pub(crate) fn autostart_live(&mut self) {
        let pending = self.lesson.as_ref().is_some_and(|r| r.live_autostart && r.demo.is_none());
        if !pending || !self.status.can_command() || !self.lesson_experiments_allowed() || !crate::tutorial::experiments_allowed(self) || self.lesson_engine_refusal().is_some() {
            return;
        }
        if let Some(run) = self.lesson.as_mut() {
            run.live_autostart = false;
        }
        let ambient = self.lesson.as_ref().is_some_and(|r| r.capture.is_none() && ambient_step(&r.lesson, &r.lesson.steps[r.current]));
        if (self.on_live_step() || ambient) && !self.transport.running {
            self.run_transport(crate::transport::TransportCmd::Run);
        }
    }

    /// A control changed: the live window starts again from now.
    pub(crate) fn restart_live_window(&mut self) {
        let t = self.history.t_ms();
        if let Some(run) = self.lesson.as_mut() {
            run.live_since_ms = t;
            run.live_checked = None;
        }
    }
}

/// Live marks of a step graded live: met conditions tick, the others wait (never a red mark while the dial moves).
pub fn live_marks(report: &StepReport, n: usize) -> Vec<Option<bool>> {
    let c = &report.conditions;
    c[c.len().saturating_sub(n)..].iter().map(|c| c.passed.then_some(true)).collect()
}
