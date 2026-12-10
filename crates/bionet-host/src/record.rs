//! Run input/result files and the spike recorder.
use crate::sha256::hash_string;
use bionet_core::ir::ComponentIr;
use bionet_proto::NetworkSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunInput {
    /// "bionet-run/1"
    pub format: String,
    pub components: Vec<ComponentIr>,
    pub network: NetworkSpec,
    /// Timed `SetParam` steps applied host-side by slicing `Step` (book-gap D5). Optional; omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protocol: Vec<ProtocolStep>,
    /// State probes sent right after Build and recorded into `RunResult::probes`. Optional; omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<ProbeSpec>,
}

/// One timed parameter change. Sent as `SetParam{pop: target, name, value}` while the engine sits at step
/// `step_at(at_ms, dt_ms)`: that frame still shows the old value, the next frame is the first computed with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProtocolStep {
    pub at_ms: f64,
    /// Population or projection id.
    pub target: String,
    pub name: String,
    pub value: f64,
}

/// A state probe; frame key `"{pop}.{state}"` (projection ids work for D2 projection probes).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeSpec {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
}

/// Recorded probe values: one row of `neurons.len()` values per recorded step, steps ascending.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProbeTrace {
    pub pop: String,
    pub state: String,
    pub neurons: Vec<u32>,
    pub steps: Vec<u64>,
    pub values: Vec<Vec<f32>>,
}

impl ProbeTrace {
    /// `"{pop}.{state}"`, the frame key.
    pub fn key(&self) -> String {
        format!("{}.{}", self.pop, self.state)
    }
}

/// Step index of a time: `(at_ms / dt_ms).round()` in f64 (ties away from zero); negative or NaN -> 0.
pub fn step_at(at_ms: f64, dt_ms: f64) -> u64 {
    let k = (at_ms / dt_ms).round();
    if k.is_finite() && k > 0.0 {
        k as u64
    } else {
        0
    }
}

impl RunInput {
    /// format must equal "bionet-run/1"; component ids unique; every pop.component and proj.synapse
    /// is a component id; every proj.pre/post is a pop id; dt_ms finite and > 0; pop ids unique.
    pub fn validate(&self) -> Result<(), String> {
        if self.format != "bionet-run/1" {
            return Err(format!("unsupported input format {:?} (expected \"bionet-run/1\")", self.format));
        }
        let mut comp_ids: Vec<&str> = Vec::new();
        for c in &self.components {
            if comp_ids.contains(&c.id.as_str()) {
                return Err(format!("duplicate component id {}", c.id));
            }
            comp_ids.push(&c.id);
        }
        let net = &self.network;
        if !net.dt_ms.is_finite() || net.dt_ms <= 0.0 {
            return Err(format!("network dt_ms must be finite and > 0, got {}", net.dt_ms));
        }
        let mut pop_ids: Vec<&str> = Vec::new();
        for p in &net.pops {
            if pop_ids.contains(&p.id.as_str()) {
                return Err(format!("duplicate population id {}", p.id));
            }
            pop_ids.push(&p.id);
            if !comp_ids.contains(&p.component.as_str()) {
                return Err(format!("population {} uses unknown component {}", p.id, p.component));
            }
        }
        for pr in &net.projs {
            if !comp_ids.contains(&pr.synapse.as_str()) {
                return Err(format!("projection {} uses unknown synapse component {}", pr.id, pr.synapse));
            }
            if !pop_ids.contains(&pr.pre.as_str()) {
                return Err(format!("projection {} has unknown pre population {}", pr.id, pr.pre));
            }
            if !pop_ids.contains(&pr.post.as_str()) {
                return Err(format!("projection {} has unknown post population {}", pr.id, pr.post));
            }
        }
        let is_target = |id: &str| pop_ids.contains(&id) || net.projs.iter().any(|p| p.id == id);
        for (i, st) in self.protocol.iter().enumerate() {
            if !st.at_ms.is_finite() || st.at_ms < 0.0 {
                return Err(format!("protocol[{i}].at_ms must be finite and >= 0, got {}", st.at_ms));
            }
            if !st.value.is_finite() {
                return Err(format!("protocol[{i}].value must be finite, got {}", st.value));
            }
            if st.name.is_empty() {
                return Err(format!("protocol[{i}].name is empty"));
            }
            if !is_target(&st.target) {
                return Err(format!("protocol[{i}] targets unknown population or projection {}", st.target));
            }
        }
        for (i, p) in self.probes.iter().enumerate() {
            if p.state.is_empty() {
                return Err(format!("probes[{i}].state is empty"));
            }
            if !is_target(&p.pop) {
                return Err(format!("probes[{i}] targets unknown population or projection {}", p.pop));
            }
        }
        Ok(())
    }

    /// hash_string(serde_json::to_vec(self)); canonical because struct field order is fixed.
    pub fn input_hash(&self) -> String {
        hash_string(&serde_json::to_vec(self).unwrap_or_default())
    }
}

/// Parallel arrays, sorted by (step, neuron).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopSpikes {
    pub pop: String,
    pub size: u32,
    pub steps: Vec<u64>,
    pub neurons: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    /// "bionet-result/1"
    pub format: String,
    pub engine: String,
    pub engine_version: String,
    pub protocol: u32,
    pub host_version: String,
    pub seed: u64,
    pub dt_ms: f64,
    pub steps: u64,
    /// "sha256:<64 hex>"
    pub input_hash: String,
    /// "sha256:<64 hex>"
    pub content_hash: String,
    pub restarts: u32,
    pub replay_divergences: u64,
    pub total_spikes: u64,
    pub spikes: Vec<PopSpikes>,
    /// Probe traces in `RunInput::probes` order. Optional; omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<ProbeTrace>,
}

#[derive(Serialize)]
struct HashedContent<'a> {
    format: &'a str,
    input_hash: &'a str,
    seed: u64,
    dt_ms: f64,
    steps: u64,
    spikes: &'a [PopSpikes],
    #[serde(skip_serializing_if = "no_probes")]
    probes: &'a [ProbeTrace],
}

fn no_probes(p: &&[ProbeTrace]) -> bool {
    p.is_empty()
}

impl RunResult {
    /// Excludes engine/version/host_version/restarts so that a restarted run and a mock run with the
    /// same spikes hash identically.
    pub fn compute_content_hash(input_hash: &str, seed: u64, dt_ms: f64, steps: u64, spikes: &[PopSpikes]) -> String {
        Self::compute_content_hash_full(input_hash, seed, dt_ms, steps, spikes, &[])
    }

    /// Like `compute_content_hash`, plus probe traces (left out of the hash when empty, so runs without probes
    /// hash exactly as before).
    pub fn compute_content_hash_full(
        input_hash: &str,
        seed: u64,
        dt_ms: f64,
        steps: u64,
        spikes: &[PopSpikes],
        probes: &[ProbeTrace],
    ) -> String {
        let c = HashedContent { format: "bionet-content/1", input_hash, seed, dt_ms, steps, spikes, probes };
        hash_string(&serde_json::to_vec(&c).unwrap_or_default())
    }

    pub fn to_json_bytes(&self) -> Vec<u8> {
        let mut v = serde_json::to_vec_pretty(self).unwrap_or_default();
        v.push(b'\n');
        v
    }
}

pub struct SpikeRecorder {
    pops: Vec<(String, u32)>,
    frames: BTreeMap<u64, Vec<Vec<u32>>>,
    steps: u64,
    divergences: u64,
    ignored: u64,
}

impl SpikeRecorder {
    pub fn new(net: &NetworkSpec, steps: u64) -> Self {
        SpikeRecorder {
            pops: net.pops.iter().map(|p| (p.id.clone(), p.size)).collect(),
            frames: BTreeMap::new(),
            steps,
            divergences: 0,
            ignored: 0,
        }
    }

    /// Ignore (ignored += 1) if step == 0 or step > steps. Build per-pop sorted vectors (unknown pop names:
    /// ignored += 1, skip that entry; duplicate pop entries in one frame are merged). If the step is already
    /// present: identical -> nothing; different -> divergences += 1 and keep the FIRST version.
    pub fn record_frame(&mut self, step: u64, spikes: &[(String, Vec<u32>)]) {
        if step == 0 || step > self.steps {
            self.ignored += 1;
            return;
        }
        let mut per_pop: Vec<Vec<u32>> = vec![Vec::new(); self.pops.len()];
        for (name, list) in spikes {
            match self.pops.iter().position(|(n, _)| n == name) {
                Some(i) => per_pop[i].extend_from_slice(list),
                None => self.ignored += 1,
            }
        }
        for v in &mut per_pop {
            v.sort_unstable();
        }
        match self.frames.get(&step) {
            Some(existing) => {
                if *existing != per_pop {
                    self.divergences += 1;
                }
            }
            None => {
                self.frames.insert(step, per_pop);
            }
        }
    }

    /// Highest recorded step, 0 if none.
    pub fn max_step(&self) -> u64 {
        self.frames.keys().next_back().copied().unwrap_or(0)
    }

    pub fn divergences(&self) -> u64 {
        self.divergences
    }

    pub fn ignored(&self) -> u64 {
        self.ignored
    }

    /// Vec<PopSpikes> in network pop order (pops with no spikes included with empty vectors).
    pub fn finish(self) -> (Vec<PopSpikes>, u64) {
        let mut out: Vec<PopSpikes> = self
            .pops
            .iter()
            .map(|(n, s)| PopSpikes { pop: n.clone(), size: *s, steps: Vec::new(), neurons: Vec::new() })
            .collect();
        for (step, per_pop) in &self.frames {
            for (j, list) in per_pop.iter().enumerate() {
                for &n in list {
                    out[j].steps.push(*step);
                    out[j].neurons.push(n);
                }
            }
        }
        (out, self.divergences)
    }
}

/// Records probe values from frames, keyed by `"{pop}.{state}"`; same dedupe rules as `SpikeRecorder`
/// (steps 1..=steps, first copy kept, a different copy counts as a divergence; values compared bitwise).
pub struct ProbeRecorder {
    specs: Vec<ProbeSpec>,
    keys: Vec<String>,
    rows: Vec<BTreeMap<u64, Vec<f32>>>,
    steps: u64,
    divergences: u64,
}

impl ProbeRecorder {
    pub fn new(specs: &[ProbeSpec], steps: u64) -> Self {
        ProbeRecorder {
            specs: specs.to_vec(),
            keys: specs.iter().map(|p| format!("{}.{}", p.pop, p.state)).collect(),
            rows: vec![BTreeMap::new(); specs.len()],
            steps,
            divergences: 0,
        }
    }

    pub fn record_frame(&mut self, step: u64, probes: &[(String, Vec<f32>)]) {
        if step == 0 || step > self.steps {
            return;
        }
        for (key, vals) in probes {
            let Some(i) = self.keys.iter().position(|k| k == key) else { continue };
            match self.rows[i].get(&step) {
                Some(old) => {
                    let same = old.len() == vals.len() && old.iter().zip(vals).all(|(a, b)| a.to_bits() == b.to_bits());
                    if !same {
                        self.divergences += 1;
                    }
                }
                None => {
                    self.rows[i].insert(step, vals.clone());
                }
            }
        }
    }

    pub fn divergences(&self) -> u64 {
        self.divergences
    }

    /// Traces in spec order.
    pub fn finish(self) -> (Vec<ProbeTrace>, u64) {
        let traces = self
            .specs
            .into_iter()
            .zip(self.rows)
            .map(|(s, rows)| {
                let (steps, values): (Vec<u64>, Vec<Vec<f32>>) = rows.into_iter().unzip();
                ProbeTrace { pop: s.pop, state: s.state, neurons: s.neurons, steps, values }
            })
            .collect();
        (traces, self.divergences)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn rec(steps: u64) -> SpikeRecorder {
        SpikeRecorder::new(&sample_network(1), steps)
    }

    #[test]
    fn sorts_within_step() {
        let mut r = rec(10);
        r.record_frame(1, &[("exc".into(), vec![5, 2])]);
        let (s, _) = r.finish();
        assert_eq!(s[0].steps, vec![1, 1]);
        assert_eq!(s[0].neurons, vec![2, 5]);
    }

    #[test]
    fn out_of_order_frames() {
        let mut r = rec(10);
        r.record_frame(2, &[("exc".into(), vec![1])]);
        r.record_frame(1, &[("exc".into(), vec![2])]);
        assert_eq!(r.max_step(), 2);
        let (s, _) = r.finish();
        assert_eq!(s[0].steps, vec![1, 2]);
        assert_eq!(s[0].neurons, vec![2, 1]);
    }

    #[test]
    fn duplicates() {
        let mut r = rec(10);
        r.record_frame(1, &[("exc".into(), vec![1])]);
        r.record_frame(1, &[("exc".into(), vec![1])]);
        assert_eq!(r.divergences(), 0);
        r.record_frame(1, &[("exc".into(), vec![2])]);
        assert_eq!(r.divergences(), 1);
        let (s, d) = r.finish();
        assert_eq!(d, 1);
        assert_eq!(s[0].neurons, vec![1]);
    }

    #[test]
    fn ignored_frames() {
        let mut r = rec(10);
        r.record_frame(0, &[("exc".into(), vec![1])]);
        r.record_frame(11, &[("exc".into(), vec![1])]);
        r.record_frame(1, &[("nope".into(), vec![1])]);
        assert_eq!(r.ignored(), 3);
        let (s, _) = r.finish();
        assert!(s.iter().all(|p| p.steps.is_empty() && p.neurons.is_empty()));
    }

    #[test]
    fn empty_pops_present() {
        let (s, _) = rec(10).finish();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].pop, "exc");
        assert_eq!(s[1].pop, "inh");
        assert_eq!(s[1].size, 20);
    }

    fn result(engine: &str, restarts: u32, spikes: Vec<PopSpikes>, seed: u64) -> RunResult {
        let ih = sample_run_input(1).input_hash();
        RunResult {
            format: "bionet-result/1".into(),
            engine: engine.into(),
            engine_version: "x".into(),
            protocol: 1,
            host_version: "0".into(),
            seed,
            dt_ms: 1.0,
            steps: 10,
            content_hash: RunResult::compute_content_hash(&ih, seed, 1.0, 10, &spikes),
            input_hash: ih,
            restarts,
            replay_divergences: 0,
            total_spikes: 0,
            spikes,
            probes: Vec::new(),
        }
    }

    #[test]
    fn content_hash_scope() {
        let sp = vec![PopSpikes { pop: "exc".into(), size: 80, steps: vec![1], neurons: vec![3] }];
        let a = result("a", 0, sp.clone(), 1);
        let b = result("b", 2, sp.clone(), 1);
        assert_eq!(a.content_hash, b.content_hash);
        let mut sp2 = sp.clone();
        sp2[0].neurons[0] = 4;
        assert_ne!(a.content_hash, result("a", 0, sp2, 1).content_hash);
        assert_ne!(a.content_hash, result("a", 0, sp, 2).content_hash);
    }

    #[test]
    fn input_hash_canonical() {
        let input = sample_run_input(1);
        let h = input.input_hash();
        let compact = serde_json::to_string(&input).unwrap();
        let pretty = serde_json::to_string_pretty(&input).unwrap();
        for text in [compact, pretty] {
            let back: RunInput = serde_json::from_str(&text).unwrap();
            assert_eq!(back.input_hash(), h);
        }
        let swapped = format!(
            r#"{{"network": {}, "components": {}, "format": "bionet-run/1"}}"#,
            serde_json::to_string(&input.network).unwrap(),
            serde_json::to_string(&input.components).unwrap()
        );
        let back: RunInput = serde_json::from_str(&swapped).unwrap();
        assert_eq!(back.input_hash(), h);
        assert_ne!(sample_run_input(2).input_hash(), h);
    }

    #[test]
    fn result_roundtrip() {
        let r = result("a", 0, vec![PopSpikes { pop: "exc".into(), size: 80, steps: vec![1], neurons: vec![3] }], 1);
        let bytes = r.to_json_bytes();
        assert_eq!(*bytes.last().unwrap(), b'\n');
        let back: RunResult = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(back, r);
    }

    #[test]
    fn validate_input() {
        assert!(sample_run_input(1).validate().is_ok());
        let mut i = sample_run_input(1);
        i.format = "bionet-run/2".into();
        assert!(i.validate().unwrap_err().contains("bionet-run/2"));
        let mut i = sample_run_input(1);
        i.network.pops[0].component = "zzz".into();
        assert!(i.validate().unwrap_err().contains("zzz"));
        let mut i = sample_run_input(1);
        i.network.projs[0].pre = "qqq".into();
        assert!(i.validate().unwrap_err().contains("qqq"));
        let mut i = sample_run_input(1);
        i.network.dt_ms = 0.0;
        assert!(i.validate().unwrap_err().contains("dt_ms"));
        let mut i = sample_run_input(1);
        i.network.pops[1].id = "exc".into();
        assert!(i.validate().unwrap_err().contains("exc"));
    }

    #[test]
    fn step_at_rounding() {
        assert_eq!(step_at(100.0, 0.1), 1000);
        assert_eq!(step_at(0.3, 0.1), 3);
        assert_eq!(step_at(0.05, 0.1), 1); // tie rounds away from zero
        assert_eq!(step_at(1.5, 1.0), 2);
        assert_eq!(step_at(0.0, 0.1), 0);
        assert_eq!(step_at(-3.0, 1.0), 0);
        assert_eq!(step_at(f64::NAN, 1.0), 0);
    }

    #[test]
    fn old_input_hash_unchanged_and_new_fields_optional() {
        let input = sample_run_input(1);
        let text = serde_json::to_string(&input).unwrap();
        assert!(!text.contains("protocol") && !text.contains("probes"));
        let mut with = input.clone();
        with.protocol.push(ProtocolStep { at_ms: 1.0, target: "exc".into(), name: "x".into(), value: 1.0 });
        assert_ne!(with.input_hash(), input.input_hash());
        let back: RunInput = serde_json::from_str(&serde_json::to_string(&with).unwrap()).unwrap();
        assert_eq!(back.protocol, with.protocol);
        assert_eq!(back.input_hash(), with.input_hash());
    }

    #[test]
    fn content_hash_probes_only_when_present() {
        let ih = sample_run_input(1).input_hash();
        let a = RunResult::compute_content_hash(&ih, 1, 1.0, 10, &[]);
        assert_eq!(a, RunResult::compute_content_hash_full(&ih, 1, 1.0, 10, &[], &[]));
        let tr = ProbeTrace { pop: "exc".into(), state: "v".into(), neurons: vec![0], steps: vec![1], values: vec![vec![1.0]] };
        assert_ne!(a, RunResult::compute_content_hash_full(&ih, 1, 1.0, 10, &[], &[tr]));
    }

    #[test]
    fn validate_protocol_and_probes() {
        let ok = |f: &dyn Fn(&mut RunInput)| {
            let mut i = sample_run_input(1);
            f(&mut i);
            i.validate()
        };
        let step = |t: &str, at: f64, v: f64| ProtocolStep { at_ms: at, target: t.into(), name: "p".into(), value: v };
        assert!(ok(&|i| i.protocol.push(step("exc", 5.0, 1.0))).is_ok());
        assert!(ok(&|i| i.protocol.push(step("e2i", 5.0, 1.0))).is_ok());
        assert!(ok(&|i| i.protocol.push(step("zz", 5.0, 1.0))).unwrap_err().contains("zz"));
        assert!(ok(&|i| i.protocol.push(step("exc", -1.0, 1.0))).unwrap_err().contains("at_ms"));
        assert!(ok(&|i| i.protocol.push(step("exc", 1.0, f64::INFINITY))).unwrap_err().contains("value"));
        let probe = |p: &str, s: &str| ProbeSpec { pop: p.into(), state: s.into(), neurons: vec![0] };
        assert!(ok(&|i| i.probes.push(probe("exc", "v"))).is_ok());
        assert!(ok(&|i| i.probes.push(probe("e2i", "w"))).is_ok());
        assert!(ok(&|i| i.probes.push(probe("nope", "v"))).unwrap_err().contains("nope"));
        assert!(ok(&|i| i.probes.push(probe("exc", ""))).unwrap_err().contains("state"));
    }

    #[test]
    fn probe_recorder() {
        let specs = vec![ProbeSpec { pop: "exc".into(), state: "v".into(), neurons: vec![0, 1] }];
        let mut r = ProbeRecorder::new(&specs, 5);
        r.record_frame(2, &[("exc.v".into(), vec![2.0, 2.5])]);
        r.record_frame(1, &[("exc.v".into(), vec![1.0, 1.5]), ("other.v".into(), vec![9.0])]);
        r.record_frame(1, &[("exc.v".into(), vec![1.0, 1.5])]);
        r.record_frame(0, &[("exc.v".into(), vec![0.0, 0.0])]);
        r.record_frame(6, &[("exc.v".into(), vec![0.0, 0.0])]);
        assert_eq!(r.divergences(), 0);
        r.record_frame(2, &[("exc.v".into(), vec![2.0, 2.6])]);
        let (t, d) = r.finish();
        assert_eq!(d, 1);
        assert_eq!(t[0].steps, vec![1, 2]);
        assert_eq!(t[0].values, vec![vec![1.0, 1.5], vec![2.0, 2.5]]);
        assert_eq!(t[0].key(), "exc.v");
    }
}
