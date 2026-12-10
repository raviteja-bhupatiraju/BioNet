//! Data an instrument reads: spikes and traces of one run, the equations of populations, and sweeps.
use crate::catalog::Catalog;
use crate::ids::PopId;
use crate::model::NetworkModel;
use crate::recording::SimHistory;
use bionet_analysis::Trace;
use bionet_core::ir::ComponentIr;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopData {
    pub size: u32,
    /// (neuron, t_ms), ascending in time.
    pub spikes: Vec<(u32, f64)>,
}

/// One run: spikes per population and traces per (target, state) and neuron. Targets are population ids
/// (or projection ids for D2 projection probes, state `w`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InstrumentData {
    pub dt_ms: f64,
    pub t_end_ms: f64,
    pub pops: BTreeMap<String, PopData>,
    pub traces: BTreeMap<(String, String), BTreeMap<u32, Trace>>,
}

impl InstrumentData {
    pub fn new(dt_ms: f64) -> Self {
        InstrumentData { dt_ms, ..Default::default() }
    }

    pub fn add_pop(&mut self, pop: &str, size: u32, mut spikes: Vec<(u32, f64)>) {
        spikes.sort_by(|a, b| a.1.total_cmp(&b.1));
        if let Some(t) = spikes.last() {
            self.t_end_ms = self.t_end_ms.max(t.1);
        }
        self.pops.insert(pop.to_string(), PopData { size, spikes });
    }

    pub fn add_trace(&mut self, target: &str, state: &str, neuron: u32, t: Vec<f64>, y: Vec<f64>) {
        if let Some(l) = t.last() {
            self.t_end_ms = self.t_end_ms.max(*l);
        }
        self.traces.entry((target.to_string(), state.to_string())).or_default().insert(neuron, Trace::new(t, y));
    }

    pub fn trace(&self, target: &str, state: &str, neuron: u32) -> Option<&Trace> {
        self.traces.get(&(target.to_string(), state.to_string()))?.get(&neuron)
    }

    pub fn traces_of(&self, target: &str, state: &str) -> Option<&BTreeMap<u32, Trace>> {
        self.traces.get(&(target.to_string(), state.to_string()))
    }

    pub fn spikes(&self, pop: &str) -> &[(u32, f64)] {
        self.pops.get(pop).map(|p| p.spikes.as_slice()).unwrap_or(&[])
    }

    /// Live model + history. Populations and traces are keyed by population name; only `pops` are read
    /// (all populations when `pops` is empty).
    pub fn from_live(model: &NetworkModel, history: &SimHistory, catalog: &Catalog, pops: &[PopId]) -> Self {
        let mut d = InstrumentData::new(history.dt_ms);
        let want = |p: &PopId| pops.is_empty() || pops.contains(p);
        let mut by: BTreeMap<PopId, Vec<(u32, f64)>> = BTreeMap::new();
        for s in history.spikes.iter() {
            if want(&s.pop) {
                by.entry(s.pop).or_default().push((s.idx, s.step as f64 * history.dt_ms));
            }
        }
        for (id, p) in &model.pops {
            if want(id) {
                d.pops.insert(p.name.clone(), PopData { size: p.size, spikes: by.remove(id).unwrap_or_default() });
            }
        }
        for (n, tr) in &history.traces {
            if !want(&n.pop) {
                continue;
            }
            let Some(p) = model.pops.get(&n.pop) else { continue };
            let Some(state) = catalog.first_probe_state(&p.component) else { continue };
            let t: Vec<f64> = tr.steps.iter().map(|s| *s as f64 * history.dt_ms).collect();
            let y: Vec<f64> = tr.values.iter().map(|v| *v as f64).collect();
            d.add_trace(&p.name, state, n.index, t, y);
        }
        d.t_end_ms = d.t_end_ms.max(history.t_ms());
        d
    }

    /// A finished host run; `names` maps engine pop ids to display names (missing: the engine id).
    #[cfg(feature = "julia")]
    pub fn from_run_result(r: &bionet_host::RunResult, names: &BTreeMap<String, String>) -> Self {
        let name = |id: &str| names.get(id).cloned().unwrap_or_else(|| id.to_string());
        let mut d = InstrumentData::new(r.dt_ms);
        for p in &r.spikes {
            let sp = p.steps.iter().zip(&p.neurons).map(|(s, n)| (*n, *s as f64 * r.dt_ms)).collect();
            d.add_pop(&name(&p.pop), p.size, sp);
        }
        for pr in &r.probes {
            let t: Vec<f64> = pr.steps.iter().map(|s| *s as f64 * r.dt_ms).collect();
            for (k, n) in pr.neurons.iter().enumerate() {
                let y = pr.values.iter().map(|row| row.get(k).copied().unwrap_or(f32::NAN) as f64).collect();
                d.add_trace(&name(&pr.pop), &pr.state, *n, t.clone(), y);
            }
        }
        d.t_end_ms = d.t_end_ms.max(r.steps as f64 * r.dt_ms);
        d
    }
}

/// The equations of one population: its component and the parameter values that differ from the defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct PopModel {
    pub component: ComponentIr,
    pub params: Vec<(String, f64)>,
}

impl PopModel {
    pub fn new(component: ComponentIr) -> Self {
        PopModel { component, params: Vec::new() }
    }
    pub fn with(mut self, name: &str, v: f64) -> Self {
        self.params.retain(|(n, _)| n != name);
        self.params.push((name.to_string(), v));
        self
    }
    pub fn param(&self, name: &str) -> Option<f64> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, v)| *v).or_else(|| self.component.params.iter().find(|p| p.name == name).map(|p| p.default))
    }
    /// `bionet_analysis::OdeModel` with the parameter values applied (unknown names ignored).
    pub fn ode(&self) -> bionet_analysis::OdeModel {
        let mut m = bionet_analysis::OdeModel::new(&self.component);
        for (n, v) in &self.params {
            let _ = m.set_param(n, *v);
        }
        m
    }
    pub fn states(&self) -> Vec<String> {
        self.component.states.iter().map(|s| s.name.clone()).collect()
    }
    /// States with an ODE, in declaration order.
    pub fn ode_states(&self) -> Vec<String> {
        self.component.states.iter().filter(|s| self.component.odes.iter().any(|o| o.state == s.name)).map(|s| s.name.clone()).collect()
    }
    pub fn from_live(model: &NetworkModel, catalog: &Catalog, pop: PopId) -> Option<Self> {
        let p = model.pops.get(&pop)?;
        let c = catalog.get(&p.component)?.clone();
        Some(PopModel { component: c, params: p.params.iter().map(|(k, v)| (k.clone(), *v)).collect() })
    }
}

/// A parameter sweep: one run per value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SweepData {
    /// "pop.param", for the axis label.
    pub param: String,
    pub points: Vec<(f64, InstrumentData)>,
    /// Failed points (value, message).
    pub errors: Vec<(f64, String)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::NeuronRef;
    use crate::recording::ProbeLayout;

    #[test]
    fn live_conversion() {
        let c = crate::catalog::Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let (pid, name) = m.pops.iter().find(|(_, p)| c.first_probe_state(&p.component).is_some()).map(|(i, p)| (*i, p.name.clone())).unwrap();
        let mut h = SimHistory::new(0.1);
        let sizes: Vec<(PopId, u32)> = m.pops.iter().map(|(i, p)| (*i, p.size)).collect();
        h.reset(0.1, &sizes);
        let mut layout = ProbeLayout::new();
        layout.insert(crate::engine::probe_key(pid, "v"), (pid, vec![0]));
        for s in 1..=5u64 {
            h.ingest_frame(s, &[(pid.engine_id(), vec![0])], &[(crate::engine::probe_key(pid, "v"), vec![-60.0 + s as f32])], &layout);
        }
        let d = InstrumentData::from_live(&m, &h, &c, &[pid]);
        assert_eq!(d.spikes(&name).len(), 5);
        assert!((d.spikes(&name)[4].1 - 0.5).abs() < 1e-12);
        let tr = d.trace(&name, "v", 0).unwrap();
        assert_eq!(tr.y, vec![-59.0, -58.0, -57.0, -56.0, -55.0]);
        assert_eq!(d.pops.len(), 1);
        let _ = NeuronRef { pop: pid, index: 0 };
    }

    #[test]
    fn pop_model_params() {
        let c = crate::library::load_catalog().0;
        let pm = PopModel::new(c.get("book.fhn").unwrap().clone()).with("I", -0.4);
        assert_eq!(pm.param("I"), Some(-0.4));
        assert_eq!(pm.param("a"), Some(0.7));
        assert_eq!(pm.ode_states(), vec!["x1".to_string(), "x2".to_string()]);
        assert_eq!(pm.ode().param("I"), Some(-0.4));
    }
}
