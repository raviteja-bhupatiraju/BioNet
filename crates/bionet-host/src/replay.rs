//! Pure bookkeeping for restart replay: what must be re-sent to a fresh engine to get back to the
//! last checkpoint.
use bionet_core::ir::ComponentIr;
use bionet_proto::{Command, NetworkSpec};

#[derive(Clone, Debug, Default)]
pub struct ReplayLog {
    components: Vec<ComponentIr>,
    build: Option<NetworkSpec>,
    probes: Vec<(String, String, Vec<u32>)>,
    /// (step stamp, pop, name, value), in send order
    params: Vec<(u64, String, String, f64)>,
    checkpoint_step: u64,
}

impl ReplayLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call when LoadComponent succeeded (ComponentLoaded matched), never for replay traffic.
    pub fn on_component_loaded(&mut self, ir: &ComponentIr) {
        match self.components.iter_mut().find(|c| c.id == ir.id) {
            Some(slot) => *slot = ir.clone(),
            None => self.components.push(ir.clone()),
        }
    }

    /// Build succeeded: build = Some, probes.clear(), params.clear(), checkpoint_step = 0.
    pub fn on_built(&mut self, net: &NetworkSpec) {
        self.build = Some(net.clone());
        self.probes.clear();
        self.params.clear();
        self.checkpoint_step = 0;
    }

    /// Run, Step or SetParam written (mirror of julia maybe_branch!): params.retain(stamp <= current_step);
    /// checkpoint_step = min(checkpoint_step, current_step). Equivalent to "if current_step < furthest step reached,
    /// drop the future": when the engine is at its furthest step no entry can have a later stamp, so it is a no-op.
    pub fn on_branch(&mut self, current_step: u64) {
        self.params.retain(|p| p.0 <= current_step);
        self.checkpoint_step = self.checkpoint_step.min(current_step);
    }

    /// SetParam written (only if build.is_some()). The caller has already called `on_branch(current_step)`.
    pub fn on_set_param(&mut self, current_step: u64, pop: &str, name: &str, value: f64) {
        if self.build.is_some() {
            self.params.push((current_step, pop.to_string(), name.to_string(), value));
        }
    }

    /// Probe written (only if build.is_some()): upsert.
    pub fn on_probe(&mut self, pop: &str, state: &str, neurons: &[u32]) {
        if self.build.is_none() {
            return;
        }
        match self.probes.iter_mut().find(|(p, s, _)| p == pop && s == state) {
            Some(slot) => slot.2 = neurons.to_vec(),
            None => self.probes.push((pop.to_string(), state.to_string(), neurons.to_vec())),
        }
    }

    /// Checkpoint written: checkpoint_step = current_step.
    pub fn on_checkpoint(&mut self, current_step: u64) {
        self.checkpoint_step = current_step;
    }

    /// Seek{s} succeeded: checkpoint_step = s. Param stamps are NOT changed (the engine restores the params of the
    /// original timeline at s and keeps later entries pending until a Run/Step/SetParam branches).
    pub fn on_seek(&mut self, s: u64) {
        self.checkpoint_step = s;
    }

    pub fn checkpoint_step(&self) -> u64 {
        self.checkpoint_step
    }

    /// Commands that rebuild the engine's parameter log in a fresh engine and leave it at checkpoint_step.
    /// A fresh engine replaying this never branches (each SetParam is issued at its furthest step).
    pub fn restore_plan(&self) -> Vec<Command> {
        let mut plan: Vec<Command> = self.components.iter().map(|c| Command::LoadComponent(c.clone())).collect();
        if let Some(net) = &self.build {
            plan.push(Command::Build(net.clone()));
            for (pop, state, neurons) in &self.probes {
                plan.push(Command::Probe { pop: pop.clone(), state: state.clone(), neurons: neurons.clone() });
            }
            let mut at = 0u64;
            for (stamp, pop, name, value) in &self.params {
                if *stamp > at {
                    plan.push(Command::Seek { step: *stamp });
                    at = *stamp;
                }
                plan.push(Command::SetParam { pop: pop.clone(), name: name.clone(), value: *value });
            }
            if self.checkpoint_step != at {
                plan.push(Command::Seek { step: self.checkpoint_step });
            }
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use bionet_core::ir::Kind;

    fn sig(c: &Command) -> String {
        match c {
            Command::LoadComponent(ir) => format!("Load {}@{}", ir.id, ir.version),
            Command::Build(_) => "Build".into(),
            Command::Probe { pop, state, .. } => format!("Probe {pop}.{state}"),
            Command::Seek { step } => format!("Seek {step}"),
            Command::SetParam { name, value, .. } => format!("SetParam {name}={value}"),
            other => format!("{other:?}"),
        }
    }

    fn sigs(l: &ReplayLog) -> Vec<String> {
        l.restore_plan().iter().map(sig).collect()
    }

    fn base() -> ReplayLog {
        let mut l = ReplayLog::new();
        l.on_component_loaded(&minimal_component("A", Kind::Neuron));
        l
    }

    #[test]
    fn empty_plan() {
        let l = ReplayLog::new();
        assert!(l.restore_plan().is_empty());
        assert_eq!(l.checkpoint_step(), 0);
    }

    #[test]
    fn component_upsert_keeps_position() {
        let mut l = ReplayLog::new();
        l.on_component_loaded(&minimal_component("A", Kind::Neuron));
        l.on_component_loaded(&minimal_component("B", Kind::Neuron));
        let mut a2 = minimal_component("A", Kind::Neuron);
        a2.version = "0.2.0".into();
        l.on_component_loaded(&a2);
        assert_eq!(sigs(&l), ["Load A@0.2.0", "Load B@0.1.0"]);
    }

    #[test]
    fn build_probe_checkpoint() {
        let mut l = base();
        l.on_built(&sample_network(1));
        l.on_probe("exc", "v", &[0]);
        l.on_checkpoint(100);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Probe exc.v", "Seek 100"]);
    }

    /// `set_param at k`: on_branch then on_set_param, as the supervisor does.
    fn set_param(l: &mut ReplayLog, at: u64, v: f64) {
        l.on_branch(at);
        l.on_set_param(at, "exc", "p", v);
    }

    fn piecewise() -> ReplayLog {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 0, 1.0);
        set_param(&mut l, 40, 2.0);
        l.on_checkpoint(100);
        set_param(&mut l, 150, 3.0);
        l
    }

    #[test]
    fn params_piecewise() {
        assert_eq!(
            sigs(&piecewise()),
            ["Load A@0.1.0", "Build", "SetParam p=1", "Seek 40", "SetParam p=2", "Seek 150", "SetParam p=3", "Seek 100"]
        );
    }

    #[test]
    fn rebuild_clears() {
        let mut l = piecewise();
        l.on_built(&sample_network(1));
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build"]);
        assert_eq!(l.checkpoint_step(), 0);
    }

    #[test]
    fn seek_keeps_stamps() {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 40, 2.0);
        l.on_checkpoint(100);
        l.on_seek(30);
        assert_eq!(l.checkpoint_step(), 30);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Seek 40", "SetParam p=2", "Seek 30"]);
    }

    #[test]
    fn seek_forward_keeps_log() {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 40, 2.0);
        l.on_seek(200);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Seek 40", "SetParam p=2", "Seek 200"]);
    }

    #[test]
    fn branch_after_seek_drops_future() {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 10, 1.0);
        set_param(&mut l, 40, 2.0);
        l.on_checkpoint(100);
        l.on_seek(30);
        l.on_branch(30);
        assert_eq!(l.checkpoint_step(), 30);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Seek 10", "SetParam p=1", "Seek 30"]);
        set_param(&mut l, 30, 5.0);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Seek 10", "SetParam p=1", "Seek 30", "SetParam p=5"]);
    }

    #[test]
    fn branch_keeps_equal_stamp() {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 30, 1.0);
        l.on_seek(30);
        l.on_branch(30);
        assert_eq!(sigs(&l), ["Load A@0.1.0", "Build", "Seek 30", "SetParam p=1"]);
    }

    #[test]
    fn branch_at_head_is_noop() {
        let mut l = base();
        l.on_built(&sample_network(1));
        set_param(&mut l, 40, 2.0);
        l.on_checkpoint(60);
        let before = sigs(&l);
        l.on_branch(60);
        assert_eq!(sigs(&l), before);
        assert_eq!(before, ["Load A@0.1.0", "Build", "Seek 40", "SetParam p=2", "Seek 60"]);
    }

    #[test]
    fn no_build_no_params() {
        let mut l = base();
        l.on_set_param(0, "exc", "p", 1.0);
        l.on_probe("exc", "v", &[0]);
        assert_eq!(sigs(&l), ["Load A@0.1.0"]);
    }
}
