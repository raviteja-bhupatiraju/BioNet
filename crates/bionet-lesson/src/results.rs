//! Recorded simulation results and learner answers, the input of `check`.
use crate::build::Topology;
use crate::ext::ProjParamSet;
use crate::format::{ParamSet, ProbeSpec};
use crate::plan::ScheduledSet;
use bionet_proto::Event;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One probed state of one neuron: (t_ms, value) samples in recording order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeTrace {
    pub pop: String,
    pub state: String,
    pub neuron: u32,
    pub samples: Vec<(f64, f32)>,
}

/// Results of one run of one step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SimResults {
    pub duration_ms: f64,
    /// Effective parameter values used for the run. Must contain at least every `setup` entry and
    /// every changeable parameter of the step (use `Lesson::flatten_params` on the built network).
    pub params: Vec<ParamSet>,
    /// pop id -> (neuron index, spike time ms). Order not required.
    pub spikes: BTreeMap<String, Vec<(u32, f64)>>,
    pub probes: Vec<ProbeTrace>,
    /// Effective projection parameters (`weight` included); needed when the step sets or lets the
    /// learner change projection parameters (`RunPlan::stamp`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proj_params: Vec<ProjParamSet>,
    /// Protocol changes the runner applied (`RunPlan::stamp`); checked against the step's protocol.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applied: Vec<ScheduledSet>,
    /// dt of the run; required when the step overrides or sweeps dt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_ms: Option<f64>,
    /// Network seed of the run; required when the step sweeps the seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    /// Decimated probe keys (`"<pop or proj>.<state>"` -> k > 1, PF6): their traces hold only the
    /// kept steps (`crate::sampling`), and `trace_at` reads the sample at or before t.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sample_every: BTreeMap<String, u64>,
    /// Structure of the simulated network (`RunPlan::stamp`). Structure conditions and role matches read it;
    /// a condition on a lesson pop missing from it fails with "Add the ... first". `None` = the lesson network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topology: Option<Topology>,
}

impl SimResults {
    pub fn param(&self, pop: &str, name: &str) -> Option<f64> {
        self.params.iter().find(|p| p.pop == pop && p.name == name).map(|p| p.value)
    }

    /// Recording stride of probe key `"<pop or proj>.<state>"` (1 = every step).
    pub fn every(&self, key: &str) -> u64 {
        self.sample_every.get(key).copied().unwrap_or(1).max(1)
    }

    pub fn proj_param(&self, proj: &str, name: &str) -> Option<f64> {
        self.proj_params.iter().find(|p| p.proj == proj && p.name == name).map(|p| p.value)
    }

    /// Build results from engine frames (non-Frame events are ignored).
    ///
    /// Frame convention (host plan, julia-engine D6/D9, refengine 3.4): one `Event::Frame` per
    /// step; `Frame{step: k}` has `t_ms = k*dt` and lists (pop id, neuron indices) that spiked in
    /// that step (silent pops may be omitted); `probes` lists ("<pop>.<state>", values) with one value
    /// per neuron in the order of `ProbeSpec.neurons`, sampled at the end of the step.
    pub fn from_frames(
        events: &[Event],
        probes: &[ProbeSpec],
        params: Vec<ParamSet>,
        duration_ms: f64,
    ) -> Result<SimResults, ResultsError> {
        let mut out = SimResults { duration_ms, params, ..Default::default() };
        let mut index: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // key -> (first trace idx, n)
        for p in probes {
            let key = format!("{}.{}", p.pop, p.state);
            index.insert(key, (out.probes.len(), p.neurons.len()));
            for &n in &p.neurons {
                out.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron: n, samples: Vec::new() });
            }
        }
        for ev in events {
            if let Event::Frame { t_ms, spikes, probes: frame_probes, .. } = ev {
                for (pop, idx) in spikes {
                    let v = out.spikes.entry(pop.clone()).or_default();
                    v.extend(idx.iter().map(|&i| (i, *t_ms)));
                }
                for (key, values) in frame_probes {
                    let &(first, n) = index.get(key).ok_or_else(|| ResultsError::UnknownProbeKey(key.clone()))?;
                    if values.len() != n {
                        return Err(ResultsError::ProbeLength { key: key.clone(), expected: n, got: values.len() });
                    }
                    for (k, &x) in values.iter().enumerate() {
                        out.probes[first + k].samples.push((*t_ms, x));
                    }
                }
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ResultsError {
    UnknownProbeKey(String),
    ProbeLength { key: String, expected: usize, got: usize },
}

impl std::fmt::Display for ResultsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResultsError::UnknownProbeKey(k) => write!(f, "frame has probe '{k}' that the lesson did not request"),
            ResultsError::ProbeLength { key, expected, got } => {
                write!(f, "probe '{key}': expected {expected} values per frame, got {got}")
            }
        }
    }
}

impl std::error::Error for ResultsError {}

/// A learner's response to a prediction (numeric/choice) or reflection (text) step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum LearnerAnswer {
    Numeric(f64),
    Choice(usize),
    Text(String),
}

/// Everything `check` grades: one run per run step, one answer per prediction/reflection step.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LessonResults {
    pub runs: BTreeMap<String, SimResults>,
    pub answers: BTreeMap<String, LearnerAnswer>,
    /// Sweep steps: step id -> one run per sweep point, in point order (D-F10).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sweeps: BTreeMap<String, Vec<SimResults>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(step: u64, t: f64, spikes: Vec<(&str, Vec<u32>)>, probes: Vec<(&str, Vec<f32>)>) -> Event {
        Event::Frame {
            step,
            t_ms: t,
            spikes: spikes.into_iter().map(|(p, v)| (p.to_string(), v)).collect(),
            probes: probes.into_iter().map(|(p, v)| (p.to_string(), v)).collect(),
        }
    }

    #[test]
    fn frames_to_results() {
        let probes = vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0, 2], sample_every_ms: None }];
        let events = vec![
            Event::Ready { protocol: 1, engine: "x".into(), engine_version: "0".into() },
            frame(1, 0.1, vec![("a", vec![2])], vec![("a.v", vec![-65.0, -50.0])]),
            frame(2, 0.2, vec![("a", vec![0, 2])], vec![("a.v", vec![-64.0, -65.0])]),
        ];
        let r = SimResults::from_frames(&events, &probes, vec![], 0.2).unwrap();
        assert_eq!(r.spikes["a"], vec![(2, 0.1), (0, 0.2), (2, 0.2)]);
        assert_eq!(r.probes.len(), 2);
        assert_eq!(r.probes[0].neuron, 0);
        assert_eq!(r.probes[0].samples, vec![(0.1, -65.0), (0.2, -64.0)]);
        assert_eq!(r.probes[1].neuron, 2);
        assert_eq!(r.probes[1].samples, vec![(0.1, -50.0), (0.2, -65.0)]);
    }

    #[test]
    fn frames_errors() {
        let probes = vec![ProbeSpec { pop: "a".into(), state: "v".into(), neurons: vec![0], sample_every_ms: None }];
        let bad_key = vec![frame(1, 0.1, vec![], vec![("b.v", vec![1.0])])];
        assert_eq!(
            SimResults::from_frames(&bad_key, &probes, vec![], 1.0),
            Err(ResultsError::UnknownProbeKey("b.v".into()))
        );
        let bad_len = vec![frame(1, 0.1, vec![], vec![("a.v", vec![1.0, 2.0])])];
        assert_eq!(
            SimResults::from_frames(&bad_len, &probes, vec![], 1.0),
            Err(ResultsError::ProbeLength { key: "a.v".into(), expected: 1, got: 2 })
        );
    }

    #[test]
    fn answer_json() {
        let a: LearnerAnswer = serde_json::from_str(r#"{"kind":"numeric","value":-55.5}"#).unwrap();
        assert_eq!(a, LearnerAnswer::Numeric(-55.5));
        let a: LearnerAnswer = serde_json::from_str(r#"{"kind":"choice","value":1}"#).unwrap();
        assert_eq!(a, LearnerAnswer::Choice(1));
    }
}
