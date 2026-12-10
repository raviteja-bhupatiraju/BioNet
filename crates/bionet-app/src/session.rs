//! Portable experiments contain the editable network and every retained recording.
use crate::app::BioNetApp;
use crate::docio::document_to_model;
use crate::export::{RunResultOut, TraceOut};
use crate::ids::NeuronRef;
use crate::recording::{SimHistory, SpikeRec, Trace};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Serialize, Deserialize)]
pub struct ExperimentDraft {
    network: bionet_doc::Document,
    view: bionet_doc::ViewState,
}

/// Immutable inputs and engine identity of the recording, captured when building.
#[derive(Clone)]
pub struct RecordingOrigin {
    pub(crate) model: crate::model::NetworkModel,
    pub(crate) network: bionet_doc::Document,
    pub(crate) view: bionet_doc::ViewState,
    pub(crate) states: std::collections::BTreeMap<crate::ids::PopId, String>,
    pub(crate) metadata: RunResultOut,
    pub(crate) backend: String,
}

impl RecordingOrigin {
    pub fn capture(app: &BioNetApp) -> Self {
        let (network, view, ids, _) = crate::docio::model_to_document(
            &app.model, &app.catalog, &app.view, &app.doc.title, &app.doc.extras,
        );
        let mut model = app.model.clone();
        for (pop, id) in ids {
            if let Some(p) = model.pops.get_mut(&pop) { p.doc_id = Some(id); }
        }
        Self {
            model, network, view,
            states: app.model.pops.keys().map(|p| (*p, app.probed_state(*p))).collect(),
            backend: app.settings.backend.env_value().unwrap_or("auto").into(),
            metadata: RunResultOut {
                format: "bionet-result/1".into(),
                engine: app.engine_name.clone().unwrap_or_else(|| "unknown".into()),
                engine_version: app.engine_version.clone().unwrap_or_default(),
                protocol: bionet_proto::PROTOCOL_VERSION,
                host_version: format!("bionet-app {}", env!("CARGO_PKG_VERSION")),
                seed: app.model.seed, dt_ms: app.model.dt_ms, steps: 0,
                input_hash: app.recording_input_hash(), content_hash: String::new(),
                restarts: 0, replay_divergences: 0, total_spikes: 0,
                spikes: Vec::new(), probes: Vec::new(),
            },
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Experiment {
    format: String,
    network: bionet_doc::Document,
    view: bionet_doc::ViewState,
    result: RunResultOut,
    #[serde(default)]
    backend: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    draft: Option<ExperimentDraft>,
    max_step_seen: u64,
    spikes_dropped: u64,
    samples_dropped: u64,
}

pub fn file_name(name: &str) -> String {
    crate::docio::slug_file_name(name).replace(".bionet.json", ".experiment.json")
}

impl BioNetApp {
    pub fn save_experiment_as(&mut self, name: &str) -> bool {
        let Some(dir) = self.paths.docs.clone() else {
            self.toast("Could not save: there is no folder for experiments");
            return false;
        };
        let path = dir.join(file_name(name));
        match self.save_experiment(&path) {
            Ok(()) => {
                self.toast(format!("Saved experiment {}", path.display()));
                true
            }
            Err(error) => {
                self.toast(format!("Could not save experiment: {error}"));
                false
            }
        }
    }

    pub fn save_experiment(&mut self, path: &Path) -> Result<(), String> {
        let origin = match &self.recording_origin {
            Some(origin) => origin.clone(),
            None if self.history.latest_step.is_none() => RecordingOrigin::capture(self),
            None => return Err("The recording's original inputs are unavailable. Export its traces or spikes before rebuilding; an experiment cannot safely label these results.".into()),
        };
        if self.history.latest_step.is_some() && self.history.dt_ms != origin.model.dt_ms {
            return Err("The recording time step does not match its saved origin".into());
        }
        if self.history.spikes.iter().any(|s| origin.model.pops.get(&s.pop).is_none_or(|p| s.idx >= p.size))
            || self.history.traces.keys().any(|n| origin.model.pops.get(&n.pop).is_none_or(|p| n.index >= p.size)) {
            return Err("The recording contains neurons absent from its original network".into());
        }
        let (current, current_view) = self.build_doc();
        let recorded_view = if current == origin.network { current_view.clone() } else { origin.view.clone() };
        let draft = if current != origin.network {
            Some(ExperimentDraft { network: current, view: current_view })
        } else {
            self.experiment_draft.clone()
        };
        let pops: Vec<_> = origin.model.pops.values().map(|p| {
            (p.id, p.doc_id.clone().unwrap_or_else(|| p.id.engine_id()), p.size)
        }).collect();
        let mut result = origin.metadata.clone();
        result.steps = self.history.latest_step.unwrap_or(0);
        result.spikes = crate::export::pop_spikes(&self.history, &pops);
        result.total_spikes = result.spikes.iter().map(|p| u64::try_from(p.steps.len()).unwrap_or(u64::MAX)).sum();
        // A trace per neuron preserves differing sample windows after probe changes.
        result.probes = self
            .history
            .traces
            .iter()
            .map(|(neuron, trace)| {
                let pop = origin
                    .model
                    .pops
                    .get(&neuron.pop)
                    .and_then(|p| p.doc_id.clone())
                    .ok_or_else(|| {
                        "A recorded population is no longer in the network".to_string()
                    })?;
                Ok(TraceOut {
                    pop,
                    state: self.probe_layout.iter().find(|(_, (pop, _))| *pop == neuron.pop)
                        .and_then(|(key, _)| key.split_once('.').map(|(_, state)| state.to_string()))
                        .or_else(|| origin.states.get(&neuron.pop).cloned()).unwrap_or_else(|| "v".into()),
                    neurons: vec![neuron.index],
                    steps: trace.steps.iter().copied().collect(),
                    values: trace.values.iter().map(|v| vec![*v]).collect(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        result.spikes.sort_by(|a, b| a.pop.cmp(&b.pop));
        result.probes.sort_by(|a, b| (&a.pop, &a.state, &a.neurons).cmp(&(&b.pop, &b.state, &b.neurons)));
        result.content_hash = crate::export::content_hash(
            &result.input_hash,
            result.seed,
            result.dt_ms,
            result.steps,
            &result.spikes,
            &result.probes,
        );
        let experiment = Experiment {
            format: "bionet-experiment/1".into(),
            network: origin.network,
            view: recorded_view,
            backend: origin.backend,
            draft,
            result,
            max_step_seen: self.history.max_step_seen,
            spikes_dropped: self.history.spikes_dropped,
            samples_dropped: self.history.samples_dropped,
        };
        let bytes = serde_json::to_vec_pretty(&experiment).map_err(|e| e.to_string())?;
        crate::storage::write_atomic(path, &bytes).map_err(|e| e.to_string())?;
        self.doc.recordings_dirty = false;
        self.doc.saved_rev = self.undo.rev;
        self.recent.push(&path.to_string_lossy());
        crate::storage::write_json(self.paths.recent().as_deref(), &self.recent);
        Ok(())
    }

    pub fn open_experiment(&mut self, path: &Path) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let experiment: Experiment = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if experiment.format != "bionet-experiment/1"
            || experiment.result.format != "bionet-result/1"
        {
            return Err("Unsupported experiment format".into());
        }
        let loaded = document_to_model(&experiment.network, Some(&experiment.view), &self.catalog)?;
        let result = &experiment.result;
        if experiment.max_step_seen < result.steps {
            return Err("Recording position exceeds the experiment time range".into());
        }
        if result.seed != loaded.model.seed {
            return Err("Recording seed does not match the recorded network".into());
        }
        if !result.dt_ms.is_finite() || result.dt_ms <= 0.0 || result.dt_ms != loaded.model.dt_ms {
            return Err("Invalid recording time step".into());
        }
        let mut history = SimHistory::new(result.dt_ms);
        let sizes: Vec<_> = loaded.model.pops.values().map(|p| (p.id, p.size)).collect();
        history.reset(result.dt_ms, &sizes);
        for spikes in &result.spikes {
            let pop = loaded
                .model
                .pops
                .values()
                .find(|p| p.doc_id.as_deref() == Some(&spikes.pop))
                .ok_or_else(|| format!("Unknown recorded population: {}", spikes.pop))?;
            if spikes.steps.len() != spikes.neurons.len() || spikes.size != pop.size {
                return Err("Invalid spike recording dimensions".into());
            }
            for (&step, &index) in spikes.steps.iter().zip(&spikes.neurons) {
                if index >= pop.size || step > result.steps {
                    return Err("Spike recording is outside the experiment".into());
                }
                history.spikes.push_back(SpikeRec {
                    step,
                    pop: pop.id,
                    idx: index,
                });
                if let Some(last) = history
                    .last_spike
                    .get_mut(&pop.id)
                    .and_then(|v| usize::try_from(index).ok().and_then(|i| v.get_mut(i)))
                {
                    *last = if *last == u64::MAX {
                        step
                    } else {
                        (*last).max(step)
                    };
                }
            }
        }
        history
            .spikes
            .make_contiguous()
            .sort_by_key(|s| (s.step, s.pop, s.idx));
        for probe in &result.probes {
            let pop = loaded
                .model
                .pops
                .values()
                .find(|p| p.doc_id.as_deref() == Some(&probe.pop))
                .ok_or_else(|| format!("Unknown probe population: {}", probe.pop))?;
            if probe.steps.len() != probe.values.len()
                || probe.values.iter().any(|row| {
                    row.len() != probe.neurons.len() || row.iter().any(|v| !v.is_finite())
                })
                || probe.steps.iter().any(|s| *s > result.steps)
                || probe.steps.windows(2).any(|s| s[0] >= s[1])
            {
                return Err("Invalid probe recording dimensions or samples".into());
            }
            for (column, &index) in probe.neurons.iter().enumerate() {
                if index >= pop.size {
                    return Err("Probe neuron is outside the population".into());
                }
                let key = NeuronRef { pop: pop.id, index };
                let trace = Trace {
                    steps: probe.steps.iter().copied().collect(),
                    values: probe.values.iter().map(|v| v[column]).collect(),
                };
                if history.traces.insert(key, trace).is_some() {
                    return Err("Duplicate probe neuron".into());
                }
            }
        }
        history.latest_step = Some(result.steps);
        history.max_step_seen = experiment.max_step_seen;
        history.spikes_dropped = experiment.spikes_dropped;
        history.samples_dropped = experiment.samples_dropped;
        let title = loaded.extras.meta.title.clone();
        self.install_loaded(loaded, None, title);
        self.history = history;
        for probe in &result.probes {
            if let Some(pop) = self.model.pops.values().find(|p| p.doc_id.as_deref() == Some(&probe.pop)) {
                let layout = self.probe_layout.entry(format!("{}.{}", pop.id.engine_id(), probe.state))
                    .or_insert_with(|| (pop.id, Vec::new()));
                layout.1.extend(&probe.neurons);
            }
        }
        let mut origin = RecordingOrigin::capture(self);
        origin.network = experiment.network;
        origin.view = experiment.view;
        origin.metadata = experiment.result;
        origin.metadata.spikes.clear();
        origin.metadata.probes.clear();
        origin.backend = experiment.backend;
        self.recording_origin = Some(origin);
        self.experiment_draft = experiment.draft;
        if self.experiment_draft.is_some() {
            self.toast("Opened the recorded network and results. A later edited network is also saved: choose Restore saved draft from File to recover it.");
        }
        self.recent.push(&path.to_string_lossy());
        crate::storage::write_json(self.paths.recent().as_deref(), &self.recent);
        Ok(())
    }

    /// Call only after the normal unsaved-work guard; replaces displayed results.
    pub fn restore_experiment_draft(&mut self) -> Result<(), String> {
        let draft = self.experiment_draft.as_ref().ok_or("No saved draft is available")?;
        let loaded = document_to_model(&draft.network, Some(&draft.view), &self.catalog)?;
        let title = loaded.extras.meta.title.clone();
        self.install_loaded(loaded, None, title);
        self.experiment_draft = None;
        self.recording_origin = None;
        Ok(())
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;

    #[test]
    fn saved_recording_keeps_original_seed_and_engine_after_edits_and_reopen() {
        let mut app = crate::headless::Headless::new().app;
        app.load_demo();
        app.model.seed = 7;
        app.engine_name = Some("original-engine".into());
        app.engine_version = Some("original-version".into());
        app.do_build();
        app.history.latest_step = Some(1);
        app.history.max_step_seen = 1;
        app.history.spikes.push_back(SpikeRec { step: 1, pop: crate::ids::PopId(1), idx: 0 });
        app.model.seed = 8;
        app.model.pops.clear();
        app.model.projs.clear();
        let dir = std::env::temp_dir().join(format!("bionet-session-origin-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("origin.experiment.json");
        app.save_experiment(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["result"]["seed"], 7);
        assert_eq!(app.model.seed, 8, "saving must retain current edits");
        app.open_experiment(&path).unwrap();
        assert_eq!(app.model.seed, 7);
        app.engine_name = Some("different-engine".into());
        app.engine_version = Some("different-version".into());
        app.save_experiment(&path).unwrap();
        let resaved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(resaved["result"]["engine"], "original-engine");
        assert_eq!(resaved["result"]["engine_version"], "original-version");
        assert_eq!(resaved["result"]["input_hash"], saved["result"]["input_hash"]);
        assert_eq!(resaved["result"]["spikes"], saved["result"]["spikes"]);
        assert_eq!(resaved["backend"], saved["backend"]);
        app.restore_experiment_draft().unwrap();
        assert_eq!(app.model.seed, 8);
        assert!(app.model.pops.is_empty(), "deleted draft populations remain deleted");
        assert!(app.history.latest_step.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
