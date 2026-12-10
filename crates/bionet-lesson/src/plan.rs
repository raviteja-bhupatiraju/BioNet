//! How to run a lesson step (D-F5, D-F6, D-F10, D-F14): the single definition shared by the app,
//! `bionet-book-check` (L-harness) and the tests.
//!
//! Runner loop for a `RunPlan`: send `Build(plan.network)`, then `plan.probes`; then for every
//! segment send `Step{steps}` (skip when 0) followed by `then[i].command()` for each scheduled
//! change. Build `SimResults` with `SimResults::from_frames(events, &lesson.probe_specs(),
//! plan.params(), plan.duration_ms)` and call `plan.stamp(&mut results)` once every command
//! succeeded. Probe decimation (PF6, `crate::sampling`): keep a frame's probe values only where
//! `plan.sampling` keeps them (`plan.decimate(&mut frame)` before storing it); show `plan.notes`.
use crate::build::Topology;
use crate::ext::*;
use crate::format::*;
use crate::results::SimResults;
use crate::sampling::{decimate_frame, ProbeSampling};
use bionet_proto::{Command, NetworkSpec};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The learner's parameter changes for one run (already clamped to the step's controls).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overrides {
    #[serde(default)]
    pub pops: Vec<ParamSet>,
    #[serde(default)]
    pub projs: Vec<ProjParamSet>,
}

/// A parameter change scheduled after `at_step` completed engine steps; also what a runner records
/// in `SimResults.applied`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduledSet {
    pub at_step: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    pub name: String,
    pub value: f64,
}

impl ScheduledSet {
    /// The pop or proj id.
    pub fn target(&self) -> &str {
        self.pop.as_deref().or(self.proj.as_deref()).unwrap_or("")
    }
    /// `Command::SetParam` with the pop or projection id in `pop` (engine-julia resolves both).
    pub fn command(&self) -> Command {
        Command::SetParam { pop: self.target().to_string(), name: self.name.clone(), value: self.value }
    }
    pub(crate) fn same_target(&self, other: &ScheduledSet) -> bool {
        self.pop == other.pop && self.proj == other.proj && self.name == other.name
    }
}

/// Run `steps` engine steps, then send the `then` changes in order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub steps: u64,
    pub then: Vec<ScheduledSet>,
}

/// Everything needed to execute one run of a step.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunPlan {
    pub network: NetworkSpec,
    /// `Command::Probe` messages to send after `Build`.
    pub probes: Vec<Command>,
    pub segments: Vec<Segment>,
    pub total_steps: u64,
    pub duration_ms: f64,
    /// Recording rule per `lesson.probe_specs()` entry, same order (PF6). Empty = every step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sampling: Vec<ProbeSampling>,
    /// Messages for the learner or the report (the automatic sample cap applied).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl RunPlan {
    /// Keep every `every()`-th step of probe key `"<pop or proj>.<state>"` (1 = every step).
    pub fn every(&self, key: &str) -> u64 {
        self.sampling.iter().find(|s| s.key == key).map_or(1, |s| s.every.max(1))
    }
    /// True if the runner keeps the values of probe `key` in frame `step` (1-based).
    pub fn keeps(&self, key: &str, step: u64) -> bool {
        crate::sampling::keeps(step, self.every(key), self.total_steps)
    }
    /// Drop the probe values of a Frame this plan does not keep; false if the frame then carries
    /// neither spikes nor probe values (a runner may drop it).
    pub fn decimate(&self, ev: &mut bionet_proto::Event) -> bool {
        decimate_frame(ev, &self.sampling, self.total_steps)
    }
    /// Population parameters of the built network (`SimResults.params`).
    pub fn params(&self) -> Vec<ParamSet> {
        Lesson::flatten_params(&self.network)
    }
    /// Projection parameters of the built network, `weight` first (`SimResults.proj_params`).
    pub fn proj_params(&self) -> Vec<ProjParamSet> {
        Lesson::flatten_proj_params(&self.network)
    }
    /// Every scheduled change in order.
    pub fn scheduled(&self) -> Vec<ScheduledSet> {
        self.segments.iter().flat_map(|s| s.then.iter().cloned()).collect()
    }
    /// Record what this plan ran: params, proj_params, applied changes, dt, seed and topology (a runner that
    /// builds another network overwrites `topology` with its own).
    pub fn stamp(&self, r: &mut SimResults) {
        r.params = self.params();
        r.proj_params = self.proj_params();
        r.applied = self.scheduled();
        r.dt_ms = Some(self.network.dt_ms);
        r.seed = Some(self.network.seed);
        r.topology = Some(Topology::of(&self.network));
        r.sample_every = self.sampling.iter().filter(|s| s.every > 1).map(|s| (s.key.clone(), s.every)).collect();
    }
}

fn set_pop(net: &mut NetworkSpec, pop: &str, name: &str, value: f64) {
    if let Some(p) = net.pops.iter_mut().find(|q| q.id == pop) {
        match p.params.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = value,
            None => p.params.push((name.to_string(), value)),
        }
    }
}

fn set_proj(net: &mut NetworkSpec, proj: &str, name: &str, value: f64) {
    if let Some(q) = net.projs.iter_mut().find(|q| q.id == proj) {
        if name == WEIGHT {
            q.weight = value;
            return;
        }
        match q.params.iter_mut().find(|(n, _)| n == name) {
            Some(slot) => slot.1 = value,
            None => q.params.push((name.to_string(), value)),
        }
    }
}

impl Lesson {
    /// The network for a run of `step`: base network, `step.dt_ms`, `setup`, `proj_setup`, then the
    /// learner's pop and proj overrides (replace in place, else append; `weight` = `ProjSpec.weight`).
    pub fn network_for_run(&self, step: &Step, pops: &[ParamSet], projs: &[ProjParamSet]) -> NetworkSpec {
        Self::network_from(&self.network, step, pops, projs)
    }

    /// As `network_for_run`, starting from `base` instead of the lesson network (a student's or the solution
    /// network that contains the lesson's pops and projections under their lesson ids).
    pub fn network_from(base: &NetworkSpec, step: &Step, pops: &[ParamSet], projs: &[ProjParamSet]) -> NetworkSpec {
        let mut net = base.clone();
        if let Some(dt) = step.dt_ms {
            net.dt_ms = dt;
        }
        for p in &step.setup {
            set_pop(&mut net, &p.pop, &p.name, p.value);
        }
        for p in &step.proj_setup {
            set_proj(&mut net, &p.proj, &p.name, p.value);
        }
        for p in pops {
            set_pop(&mut net, &p.pop, &p.name, p.value);
        }
        for p in projs {
            set_proj(&mut net, &p.proj, &p.name, p.value);
        }
        net
    }

    /// The plan of one run of `step`. `point` = index into `step.sweep.points()` for a sweep point
    /// (the swept value is applied last); `None` for an ordinary run. Errors on a bad point index.
    pub fn run_plan(&self, step: &Step, ov: &Overrides, point: Option<usize>) -> Result<RunPlan, String> {
        self.run_plan_from(&self.network, step, ov, point)
    }

    /// The plan of a reference playthrough of `step`: `run_plan` on `playthrough_network(step)`, so build slots
    /// are present and a free-build step runs the solution network.
    pub fn playthrough_plan(&self, step: &Step, ov: &Overrides, point: Option<usize>) -> Result<RunPlan, String> {
        self.run_plan_from(self.playthrough_network(step), step, ov, point)
    }

    /// `run_plan` on `base` (see `network_from`).
    pub fn run_plan_from(&self, base: &NetworkSpec, step: &Step, ov: &Overrides, point: Option<usize>) -> Result<RunPlan, String> {
        let mut net = Self::network_from(base, step, &ov.pops, &ov.projs);
        if let Some(i) = point {
            let sw = step.sweep.as_ref().ok_or_else(|| format!("step {} has no sweep", step.id))?;
            let pts = sw.points();
            let x = *pts.get(i).ok_or_else(|| format!("step {}: sweep point {i} out of range ({} points)", step.id, pts.len()))?;
            match sw.target() {
                SweepTarget::Pop(p) => set_pop(&mut net, p, &sw.name, x),
                SweepTarget::Proj(p) => set_proj(&mut net, p, &sw.name, x),
                SweepTarget::Global => match sw.name.as_str() {
                    "dt_ms" => net.dt_ms = x,
                    "seed" => net.seed = x as u64,
                    other => return Err(format!("step {}: unknown sweep global '{other}'", step.id)),
                },
            }
        }
        let duration_ms = self.run_ms(step);
        let total_steps = steps_for(duration_ms, net.dt_ms);
        let mut sched: Vec<ScheduledSet> = step
            .protocol
            .iter()
            .map(|e| ScheduledSet {
                at_step: steps_for_at(e.at_ms, net.dt_ms),
                pop: e.pop.clone(),
                proj: e.proj.clone(),
                name: e.name.clone(),
                value: e.value,
            })
            .filter(|s| s.at_step < total_steps)
            .collect();
        sched.sort_by_key(|s| s.at_step); // stable: equal steps keep file order
        let mut segments = Vec::new();
        let mut done = 0u64;
        for s in sched {
            match segments.last_mut() {
                Some(Segment { then, .. }) if done == s.at_step && !then.is_empty() => then.push(s),
                _ => {
                    segments.push(Segment { steps: s.at_step - done, then: vec![] });
                    done = s.at_step;
                    segments.last_mut().unwrap().then.push(s);
                }
            }
        }
        segments.push(Segment { steps: total_steps - done, then: vec![] });
        let (sampling, note) = self.probe_sampling(step, net.dt_ms, total_steps);
        Ok(RunPlan { network: net, probes: self.probe_commands(), segments, total_steps, duration_ms, sampling, notes: note.into_iter().collect() })
    }

    /// The reference learner of a step: pop values from `solution` (else a manipulation's
    /// `expect_params` values), proj values from `proj_solution` (else `expect_proj` values).
    pub fn learner_solution(step: &Step) -> Overrides {
        let pops = if !step.solution.is_empty() {
            step.solution.clone()
        } else if let StepBody::Manipulation { expect_params, .. } = &step.body {
            expect_params.iter().map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value }).collect()
        } else {
            vec![]
        };
        let projs = if !step.proj_solution.is_empty() {
            step.proj_solution.clone()
        } else {
            step.expect_proj.iter().map(|p| ProjParamSet { proj: p.proj.clone(), name: p.name.clone(), value: p.value }).collect()
        };
        Overrides { pops, projs }
    }

    /// Every projection parameter of a network: (`weight`, ProjSpec.weight), then `params`.
    pub fn flatten_proj_params(net: &NetworkSpec) -> Vec<ProjParamSet> {
        net.projs
            .iter()
            .flat_map(|q| {
                std::iter::once(ProjParamSet { proj: q.id.clone(), name: WEIGHT.to_string(), value: q.weight })
                    .chain(q.params.iter().map(move |(n, v)| ProjParamSet { proj: q.id.clone(), name: n.clone(), value: *v }))
            })
            .collect()
    }

    /// The extensions this lesson uses (D-F3). Empty for a plain schema-1 lesson.
    pub fn features(&self) -> BTreeSet<Feature> {
        let mut f = BTreeSet::new();
        if self.engine == Engine::Julia {
            f.insert(Feature::EngineJulia);
        }
        if self.book.is_some() || self.steps.iter().any(|s| s.book.is_some()) {
            f.insert(Feature::Book);
        }
        if !self.instruments.is_empty() || self.steps.iter().any(|s| !s.instruments.is_empty()) {
            f.insert(Feature::Instruments);
        }
        if !self.record.proj_probes.is_empty() {
            f.insert(Feature::ProjProbes);
        }
        for s in &self.steps {
            if s.dt_ms.is_some() {
                f.insert(Feature::StepDt);
            }
            if !(s.proj_setup.is_empty()
                && s.expect_proj.is_empty()
                && s.proj_solution.is_empty()
                && s.controls.proj_visible.is_empty()
                && s.controls.proj_changeable.is_empty())
            {
                f.insert(Feature::ProjParams);
            }
            if !s.protocol.is_empty() {
                f.insert(Feature::Protocol);
            }
            if !s.extra_conditions.is_empty() || !s.extra_observe.is_empty() {
                f.insert(Feature::ExtraConditions);
            }
            if s.sweep.is_some() {
                f.insert(Feature::Sweep);
            }
            if !s.equations.is_empty() {
                f.insert(Feature::Equations);
            }
        }
        f
    }

    /// Semantic features this lesson uses that are not in `supported` (empty = the runner can run it).
    pub fn unsupported(&self, supported: &[Feature]) -> Vec<Feature> {
        self.features().into_iter().filter(|f| f.is_semantic() && !supported.contains(f)).collect()
    }

    /// The instruments shown in `step`: its own, else the lesson default.
    pub fn instruments_for<'a>(&'a self, step: &'a Step) -> &'a [Instrument] {
        if step.instruments.is_empty() {
            &self.instruments
        } else {
            &step.instruments
        }
    }
}

/// round_ties_away(at_ms / dt) for a protocol time (0 for non-positive or non-finite values).
pub(crate) fn steps_for_at(at_ms: f64, dt_ms: f64) -> u64 {
    let n = (at_ms / dt_ms).round();
    if n.is_finite() && n > 0.0 {
        n as u64
    } else {
        0
    }
}
