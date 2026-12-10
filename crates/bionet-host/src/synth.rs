//! Deterministic synthetic engine core, shared by `MockEngine` and the fake engine process.
use bionet_core::ir::ComponentIr;
use bionet_proto::{Command, Connectivity, Event, NetworkSpec, PROTOCOL_VERSION};

pub const SYNTH_RATE_HZ: f64 = 20.0;

pub fn splitmix64(z: u64) -> u64 {
    let mut z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Sorted ascending. Neuron i spikes at `step` iff (h >> 11) < threshold, where
/// p = (rate_hz * dt_ms / 1000.0).clamp(0.0, 1.0), threshold = (p * 2^53) as u64,
/// h = splitmix64(seed ^ splitmix64(((pop_index as u64) << 32) ^ (i as u64)) ^ step.wrapping_mul(0xD1B54A32D192ED03)).
pub fn synth_spikes(seed: u64, pop_index: u32, size: u32, step: u64, rate_hz: f64, dt_ms: f64) -> Vec<u32> {
    let p = (rate_hz * dt_ms / 1000.0).clamp(0.0, 1.0);
    let threshold = (p * 9_007_199_254_740_992.0) as u64;
    let step_mix = step.wrapping_mul(0xD1B5_4A32_D192_ED03);
    let mut out = Vec::new();
    for i in 0..size {
        let h = splitmix64(seed ^ splitmix64(((pop_index as u64) << 32) ^ (i as u64)) ^ step_mix);
        if (h >> 11) < threshold {
            out.push(i);
        }
    }
    out
}

/// (-65.0 + 5.0 * (2π * t_ms / 50.0 + neuron as f64 * 0.3).sin()) as f32
pub fn synth_probe(t_ms: f64, neuron: u32) -> f32 {
    (-65.0 + 5.0 * (2.0 * std::f64::consts::PI * t_ms / 50.0 + neuron as f64 * 0.3).sin()) as f32
}

/// Sum over projections: AllToAll pre*post; FixedProb(p) (p*pre*post).round(); OneToOne min(pre,post);
/// FixedInDegree(k) k*post. Unknown pop ids count as size 0.
pub fn estimate_synapses(net: &NetworkSpec) -> u64 {
    let size = |id: &str| net.pops.iter().find(|p| p.id == id).map(|p| p.size as u64).unwrap_or(0);
    net.projs
        .iter()
        .map(|pr| {
            let (pre, post) = (size(&pr.pre), size(&pr.post));
            match pr.conn {
                Connectivity::AllToAll => pre * post,
                Connectivity::FixedProb(p) => (p * pre as f64 * post as f64).round() as u64,
                Connectivity::OneToOne => pre.min(post),
                Connectivity::FixedInDegree(k) => k as u64 * post,
            }
        })
        .sum()
}

/// FNV-1a 64: h = 0xcbf29ce484222325; for each byte: h ^= byte; h = h.wrapping_mul(0x100000001b3).
pub fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

pub struct SynthCore {
    engine: String,
    engine_version: String,
    rate_hz: f64,
    components: Vec<ComponentIr>,
    net: Option<NetworkSpec>,
    step: u64,
    probes: Vec<(String, String, Vec<u32>)>,
    checkpoints: Vec<u64>,
    running: bool,
    frames_since_stats: u32,
    /// Parameter log (stamp, target, name, value), stamps non-decreasing; julia branch rule.
    plog: Vec<(u64, String, String, f64)>,
    /// Furthest step reached on the current timeline.
    horizon: u64,
}

impl SynthCore {
    pub fn new(engine: &str, engine_version: &str, rate_hz: f64) -> Self {
        SynthCore {
            engine: engine.to_string(),
            engine_version: engine_version.to_string(),
            rate_hz,
            components: Vec::new(),
            net: None,
            step: 0,
            probes: Vec::new(),
            checkpoints: Vec::new(),
            running: false,
            frames_since_stats: 0,
            plog: Vec::new(),
            horizon: 0,
        }
    }

    /// Mirror of julia maybe_branch!: behind the horizon (or with later entries), drop entries stamped after
    /// the current step and move the horizon back.
    fn branch(&mut self) {
        let step = self.step;
        if step < self.horizon || self.plog.last().map(|e| e.0 > step).unwrap_or(false) {
            self.plog.retain(|e| e.0 <= step);
            self.horizon = step;
        }
    }

    fn advance(&mut self) {
        self.step += 1;
        self.horizon = self.horizon.max(self.step);
    }

    /// Value of parameter `name` of `target` that drives the update into frame `k`: the latest log entry stamped
    /// <= k - 1, else the PopSpec/ProjSpec param, else None.
    pub fn param_at(&self, target: &str, name: &str, k: u64) -> Option<f64> {
        let limit = k.saturating_sub(1);
        if let Some(e) = self.plog.iter().rev().find(|e| e.0 <= limit && e.1 == target && e.2 == name) {
            return Some(e.3);
        }
        let net = self.net.as_ref()?;
        let from_spec = |params: &[(String, f64)]| params.iter().find(|(n, _)| n == name).map(|(_, v)| *v);
        if let Some(p) = net.pops.iter().find(|p| p.id == target) {
            return from_spec(&p.params);
        }
        net.projs.iter().find(|p| p.id == target).and_then(|p| from_spec(&p.params))
    }

    fn err(code: &str, message: String) -> Vec<Event> {
        vec![Event::Error { code: code.to_string(), message }]
    }

    fn stats() -> Event {
        Event::Stats { ns_per_neuron_step: 1.0, ns_per_syn_event: 1.0, realtime_factor: 1.0 }
    }

    /// A probed state whose name is a parameter of the target (set by SetParam or PopSpec params) reports that
    /// parameter's value; any other state reports `synth_probe`.
    fn probe_values(&self, k: u64, t_ms: f64) -> Vec<(String, Vec<f32>)> {
        self.probes
            .iter()
            .map(|(pop, state, neurons)| {
                let vals = match self.param_at(pop, state, k) {
                    Some(v) => vec![v as f32; neurons.len()],
                    None => neurons.iter().map(|&n| synth_probe(t_ms, n)).collect(),
                };
                (format!("{pop}.{state}"), vals)
            })
            .collect()
    }

    fn make_frame(&self, k: u64) -> Event {
        let net = self.net.as_ref().expect("make_frame requires a built network");
        let t_ms = k as f64 * net.dt_ms;
        let mut spikes = Vec::new();
        for (j, pop) in net.pops.iter().enumerate() {
            let rate = self.param_at(&pop.id, "rate_hz", k).unwrap_or(self.rate_hz);
            let list = synth_spikes(net.seed, j as u32, pop.size, k, rate, net.dt_ms);
            if !list.is_empty() {
                spikes.push((pop.id.clone(), list));
            }
        }
        Event::Frame { step: k, t_ms, spikes, probes: self.probe_values(k, t_ms) }
    }

    pub fn handle(&mut self, cmd: &Command) -> Vec<Event> {
        match cmd {
            Command::Hello { .. } => vec![Event::Ready {
                protocol: PROTOCOL_VERSION,
                engine: self.engine.clone(),
                engine_version: self.engine_version.clone(),
            }],
            Command::LoadComponent(ir) => {
                match self.components.iter_mut().find(|c| c.id == ir.id) {
                    Some(slot) => *slot = ir.clone(),
                    None => self.components.push(ir.clone()),
                }
                let hash = format!("{:016x}", fnv1a64(&serde_json::to_vec(ir).unwrap_or_default()));
                vec![Event::ComponentLoaded { id: ir.id.clone(), hash, compile_ms: 0.0 }]
            }
            Command::Build(net) => {
                let known = |id: &str| self.components.iter().any(|c| c.id == id);
                for p in &net.pops {
                    if !known(&p.component) {
                        return Self::err("unknown_component", format!("component {} is not loaded", p.component));
                    }
                }
                for pr in &net.projs {
                    if !known(&pr.synapse) {
                        return Self::err("unknown_component", format!("component {} is not loaded", pr.synapse));
                    }
                }
                let neurons: u64 = net.pops.iter().map(|p| p.size as u64).sum();
                let synapses = estimate_synapses(net);
                self.net = Some(net.clone());
                self.step = 0;
                self.probes.clear();
                self.checkpoints = vec![0];
                self.running = false;
                self.plog.clear();
                self.horizon = 0;
                vec![Event::Built { neurons, synapses, bytes: neurons * 64 + synapses * 16 }]
            }
            Command::Step { steps } => {
                if self.net.is_none() {
                    return Self::err("not_built", "no network built".to_string());
                }
                self.running = false;
                self.branch();
                let mut out = Vec::with_capacity(*steps as usize + 1);
                for _ in 0..*steps {
                    self.advance();
                    out.push(self.make_frame(self.step));
                }
                out.push(Self::stats());
                out
            }
            Command::Seek { step } => {
                let Some(net) = self.net.as_ref() else {
                    return Self::err("not_built", "no network built".to_string());
                };
                let t_ms = *step as f64 * net.dt_ms;
                self.step = *step;
                self.horizon = self.horizon.max(*step);
                self.running = false;
                vec![Event::Frame { step: *step, t_ms, spikes: Vec::new(), probes: self.probe_values(*step, t_ms) }]
            }
            Command::Run { .. } => {
                if self.net.is_none() {
                    return Self::err("not_built", "no network built".to_string());
                }
                self.branch();
                self.running = true;
                self.frames_since_stats = 0;
                Vec::new()
            }
            Command::Pause => {
                self.running = false;
                Vec::new()
            }
            Command::SetParam { pop, name, value } => {
                let known = self
                    .net
                    .as_ref()
                    .map(|n| n.pops.iter().any(|p| &p.id == pop) || n.projs.iter().any(|p| &p.id == pop))
                    .unwrap_or(false);
                if known {
                    self.branch();
                    self.plog.push((self.step, pop.clone(), name.clone(), *value));
                    Vec::new()
                } else {
                    Self::err("unknown_pop", format!("unknown population {pop}"))
                }
            }
            Command::Probe { pop, state, neurons } => {
                let known = self.net.as_ref().map(|n| n.pops.iter().any(|p| &p.id == pop)).unwrap_or(false);
                if !known {
                    return Self::err("unknown_pop", format!("unknown population {pop}"));
                }
                match self.probes.iter_mut().find(|(p, s, _)| p == pop && s == state) {
                    Some(slot) => slot.2 = neurons.clone(),
                    None => self.probes.push((pop.clone(), state.clone(), neurons.clone())),
                }
                Vec::new()
            }
            Command::Checkpoint => {
                self.checkpoints.push(self.step);
                Vec::new()
            }
            Command::Shutdown => Vec::new(),
        }
    }

    /// If running: up to `max_frames` frames (advancing step), plus a Stats after every 10th frame. Else [].
    pub fn tick(&mut self, max_frames: usize) -> Vec<Event> {
        let mut out = Vec::new();
        if !self.running || self.net.is_none() {
            return out;
        }
        for _ in 0..max_frames {
            self.advance();
            out.push(self.make_frame(self.step));
            self.frames_since_stats += 1;
            if self.frames_since_stats >= 10 {
                self.frames_since_stats = 0;
                out.push(Self::stats());
            }
        }
        out
    }

    pub fn step(&self) -> u64 {
        self.step
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn dt_ms(&self) -> Option<f64> {
        self.net.as_ref().map(|n| n.dt_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::SpikeRecorder;
    use crate::testing::*;
    use bionet_core::ir::Kind;

    fn built_core() -> SynthCore {
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        c.handle(&Command::LoadComponent(minimal_component("test.lif", Kind::Neuron)));
        c.handle(&Command::LoadComponent(minimal_component("test.syn", Kind::Synapse)));
        let ev = c.handle(&Command::Build(sample_network(7)));
        assert!(matches!(ev[0], Event::Built { .. }), "{ev:?}");
        c
    }

    #[test]
    fn synth_deterministic() {
        let a = synth_spikes(1, 0, 1000, 5, 100.0, 1.0);
        assert_eq!(a, synth_spikes(1, 0, 1000, 5, 100.0, 1.0));
        assert!(a.windows(2).all(|w| w[0] < w[1]));
        assert_ne!(a, synth_spikes(2, 0, 1000, 5, 100.0, 1.0));
    }

    #[test]
    fn synth_rate() {
        let n = synth_spikes(3, 0, 10_000, 1, 20.0, 1.0).len();
        assert!((150..=250).contains(&n), "{n}");
    }

    #[test]
    fn synth_zero_rate() {
        assert!(synth_spikes(3, 0, 100, 1, 0.0, 1.0).is_empty());
        assert_eq!(synth_spikes(3, 0, 100, 1, 1e6, 1.0).len(), 100);
    }

    #[test]
    fn fnv1a64_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn component_loaded_hash_format() {
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        let ir = minimal_component("test.lif", Kind::Neuron);
        let r = c.handle(&Command::LoadComponent(ir.clone()));
        let Event::ComponentLoaded { hash, .. } = &r[0] else { panic!("{r:?}") };
        assert_eq!(hash.len(), 16);
        assert!(hash.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')));
        assert_eq!(*hash, format!("{:016x}", fnv1a64(&serde_json::to_vec(&ir).unwrap())));
        let mut ir2 = ir;
        ir2.version = "0.2.0".into();
        let r2 = c.handle(&Command::LoadComponent(ir2));
        let Event::ComponentLoaded { hash: h2, .. } = &r2[0] else { panic!("{r2:?}") };
        assert_ne!(hash, h2);
    }

    #[test]
    fn core_pause_after_step() {
        let mut c = built_core();
        let ev = c.handle(&Command::Step { steps: 50 });
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Frame { .. })).count(), 50);
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Stats { .. })).count(), 1);
        assert_eq!(ev.len(), 51);
        assert!(c.handle(&Command::Pause).is_empty());
    }

    #[test]
    fn estimate_synapses_sample() {
        assert_eq!(estimate_synapses(&sample_network(1)), 160);
    }

    #[test]
    fn core_build_and_step() {
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        let r = c.handle(&Command::Hello { protocol: 1 });
        assert!(matches!(&r[0], Event::Ready { protocol: 1, engine, .. } if engine == "fake"));
        c.handle(&Command::LoadComponent(minimal_component("test.lif", Kind::Neuron)));
        c.handle(&Command::LoadComponent(minimal_component("test.syn", Kind::Synapse)));
        let r = c.handle(&Command::Build(sample_network(7)));
        assert!(matches!(r[0], Event::Built { neurons: 100, synapses: 160, bytes: 8960 }), "{r:?}");
        let ev = c.handle(&Command::Step { steps: 3 });
        assert_eq!(ev.len(), 4);
        for (i, e) in ev[..3].iter().enumerate() {
            match e {
                Event::Frame { step, t_ms, spikes, .. } => {
                    let k = i as u64 + 1;
                    assert_eq!(*step, k);
                    assert_eq!(*t_ms, k as f64);
                    let mut expect = Vec::new();
                    for (j, (id, size)) in [("exc", 80u32), ("inh", 20u32)].iter().enumerate() {
                        let l = synth_spikes(7, j as u32, *size, k, SYNTH_RATE_HZ, 1.0);
                        if !l.is_empty() {
                            expect.push((id.to_string(), l));
                        }
                    }
                    assert_eq!(*spikes, expect);
                }
                other => panic!("{other:?}"),
            }
        }
        assert!(matches!(ev[3], Event::Stats { .. }));
    }

    #[test]
    fn core_errors() {
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        let r = c.handle(&Command::Step { steps: 1 });
        assert!(matches!(&r[0], Event::Error { code, .. } if code == "not_built"));
        c.handle(&Command::LoadComponent(minimal_component("test.lif", Kind::Neuron)));
        let r = c.handle(&Command::Build(sample_network(1)));
        assert!(matches!(&r[0], Event::Error { code, .. } if code == "unknown_component"));
        let mut c = built_core();
        let r = c.handle(&Command::SetParam { pop: "nope".into(), name: "x".into(), value: 1.0 });
        assert!(matches!(&r[0], Event::Error { code, .. } if code == "unknown_pop"));
    }

    #[test]
    fn core_seek_and_probe() {
        let mut c = built_core();
        c.handle(&Command::Step { steps: 10 });
        assert!(c.handle(&Command::Probe { pop: "exc".into(), state: "v".into(), neurons: vec![0, 3] }).is_empty());
        let r = c.handle(&Command::Seek { step: 4 });
        assert_eq!(r.len(), 1);
        match &r[0] {
            Event::Frame { step, spikes, probes, .. } => {
                assert_eq!(*step, 4);
                assert!(spikes.is_empty());
                assert_eq!(*probes, vec![("exc.v".to_string(), vec![synth_probe(4.0, 0), synth_probe(4.0, 3)])]);
            }
            other => panic!("{other:?}"),
        }
        let r = c.handle(&Command::Step { steps: 1 });
        assert!(matches!(r[0], Event::Frame { step: 5, .. }));
    }

    #[test]
    fn core_run_tick() {
        let mut c = built_core();
        c.handle(&Command::Run { speed: 0.0 });
        let ev = c.tick(25);
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Frame { .. })).count(), 25);
        assert_eq!(ev.iter().filter(|e| matches!(e, Event::Stats { .. })).count(), 2);
        c.handle(&Command::Pause);
        assert!(c.tick(5).is_empty());
    }

    #[test]
    fn expected_spikes_matches_core() {
        let input = sample_run_input(7);
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        for comp in &input.components {
            c.handle(&Command::LoadComponent(comp.clone()));
        }
        c.handle(&Command::Build(input.network.clone()));
        let mut rec = SpikeRecorder::new(&input.network, 50);
        for e in c.handle(&Command::Step { steps: 50 }) {
            if let Event::Frame { step, spikes, .. } = e {
                rec.record_frame(step, &spikes);
            }
        }
        let (got, div) = rec.finish();
        assert_eq!(div, 0);
        assert_eq!(got, expected_spikes(&input, 50, 20.0));
    }

    fn set(c: &mut SynthCore, pop: &str, name: &str, value: f64) {
        assert!(c.handle(&Command::SetParam { pop: pop.into(), name: name.into(), value }).is_empty());
    }

    type FrameParts = (Vec<(String, Vec<u32>)>, Vec<(String, Vec<f32>)>);

    fn frame_of(ev: &[Event], k: u64) -> FrameParts {
        for e in ev {
            if let Event::Frame { step, spikes, probes, .. } = e {
                if *step == k {
                    return (spikes.clone(), probes.clone());
                }
            }
        }
        panic!("no frame {k}");
    }

    #[test]
    fn param_takes_effect_from_next_frame() {
        let mut c = built_core();
        c.handle(&Command::Probe { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0, 1] });
        set(&mut c, "exc", "rate_hz", 0.0);
        let ev = c.handle(&Command::Step { steps: 10 });
        set(&mut c, "exc", "rate_hz", 1e9);
        let ev2 = c.handle(&Command::Step { steps: 2 });
        // frame 10 used the value stamped 0; frame 11 is the first with the value stamped 10
        let (sp10, pr10) = frame_of(&ev, 10);
        assert!(sp10.iter().all(|(p, _)| p != "exc"));
        assert_eq!(pr10, vec![("exc.rate_hz".to_string(), vec![0.0, 0.0])]);
        let (sp11, pr11) = frame_of(&ev2, 11);
        assert_eq!(sp11[0], ("exc".to_string(), (0..80).collect::<Vec<u32>>()));
        assert_eq!(pr11, vec![("exc.rate_hz".to_string(), vec![1e9, 1e9])]);
        assert_eq!(c.param_at("exc", "rate_hz", 10), Some(0.0));
        assert_eq!(c.param_at("exc", "rate_hz", 11), Some(1e9));
        assert_eq!(c.param_at("inh", "rate_hz", 11), None);
    }

    #[test]
    fn param_log_branches_like_julia() {
        let mut c = built_core();
        c.handle(&Command::Step { steps: 20 });
        set(&mut c, "exc", "rate_hz", 5.0); // stamp 20
        c.handle(&Command::Step { steps: 20 });
        // seek back: the original timeline keeps the entry until something branches
        c.handle(&Command::Seek { step: 30 });
        assert_eq!(c.param_at("exc", "rate_hz", 31), Some(5.0));
        c.handle(&Command::Seek { step: 10 });
        assert_eq!(c.param_at("exc", "rate_hz", 25), Some(5.0));
        c.handle(&Command::Step { steps: 1 }); // branch at 10 drops the entry stamped 20
        assert_eq!(c.param_at("exc", "rate_hz", 25), None);
        set(&mut c, "e2i", "w", 2.0);
        assert_eq!(c.param_at("e2i", "w", 12), Some(2.0));
    }

    #[test]
    fn spec_params_seed_values() {
        let mut c = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ);
        c.handle(&Command::LoadComponent(minimal_component("test.lif", Kind::Neuron)));
        c.handle(&Command::LoadComponent(minimal_component("test.syn", Kind::Synapse)));
        let mut net = sample_network(7);
        net.pops[1].params.push(("rate_hz".into(), 1e9));
        c.handle(&Command::Build(net));
        let ev = c.handle(&Command::Step { steps: 1 });
        let (sp, _) = frame_of(&ev, 1);
        assert_eq!(sp.last().unwrap(), &("inh".to_string(), (0..20).collect::<Vec<u32>>()));
    }
}
