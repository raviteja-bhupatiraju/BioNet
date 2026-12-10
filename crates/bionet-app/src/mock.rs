//! In-process deterministic mock engine with an injectable clock. No threads: frames are generated lazily in `try_recv`.
use crate::engine::EngineClient;
use crate::links::synapse_estimate;
use bionet_core::ir::{ComponentIr, Kind};
use bionet_proto::{Command, Connectivity, Event, NetworkSpec, PROTOCOL_VERSION};
use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

pub const MOCK_MAX_STEPS_PER_PUMP: u32 = 200;
const MAX_SEEK_WORK: u64 = 50_000_000;

pub trait MockClock {
    fn now_ms(&self) -> f64;
}

pub struct SystemClock {
    start: std::time::Instant,
}
impl SystemClock {
    pub fn new() -> Self {
        SystemClock { start: std::time::Instant::now() }
    }
}
impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}
impl MockClock for SystemClock {
    fn now_ms(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }
}

/// Tests and headless mode advance this explicitly.
#[derive(Clone)]
pub struct ManualClock(pub Rc<Cell<f64>>);
impl ManualClock {
    pub fn new() -> Self {
        ManualClock(Rc::new(Cell::new(0.0)))
    }
    pub fn advance(&self, ms: f64) {
        self.0.set(self.0.get() + ms);
    }
}
impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}
impl MockClock for ManualClock {
    fn now_ms(&self) -> f64 {
        self.0.get()
    }
}

pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn uniform(seed: u64, pop: u32, idx: u32, step: u64, stream: u64) -> f64 {
    let k = seed ^ (stream << 56) ^ ((pop as u64) << 40) ^ ((idx as u64) << 20) ^ step;
    splitmix64(k) as f64 / 18_446_744_073_709_551_616.0
}

fn fnv1a64(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

struct SimState {
    v: Vec<Vec<f64>>,
    refr: Vec<Vec<u32>>,
    last_spikes: Vec<Vec<u32>>,
}

pub struct MockEngine {
    clock: Box<dyn MockClock>,
    outbox: VecDeque<Event>,
    comps: BTreeMap<String, ComponentIr>,
    spec: Option<NetworkSpec>,
    state: Option<SimState>,
    running: bool,
    speed: f64,
    last_ms: f64,
    due: f64,
    step: u64,
    probes: BTreeMap<String, (String, Vec<u32>)>,
    shutdown: bool,
}

impl MockEngine {
    pub fn new(clock: Box<dyn MockClock>) -> Self {
        MockEngine {
            clock,
            outbox: VecDeque::new(),
            comps: BTreeMap::new(),
            spec: None,
            state: None,
            running: false,
            speed: 1.0,
            last_ms: 0.0,
            due: 0.0,
            step: 0,
            probes: BTreeMap::new(),
            shutdown: false,
        }
    }

    fn err(&mut self, code: &str, message: impl Into<String>) {
        self.outbox.push_back(Event::Error { code: code.into(), message: message.into() });
    }

    fn param_of(&self, pop_idx: usize, name: &str, default: f64) -> f64 {
        let Some(spec) = &self.spec else { return default };
        let p = &spec.pops[pop_idx];
        p.params.iter().find(|(n, _)| n == name).map(|(_, v)| *v).unwrap_or_else(|| {
            self.comps
                .get(&p.component)
                .and_then(|c| c.params.iter().find(|d| d.name == name))
                .map(|d| d.default)
                .unwrap_or(default)
        })
    }

    fn init_state(&mut self) {
        let Some(spec) = &self.spec else { return };
        let mut v = Vec::new();
        let mut refr = Vec::new();
        let mut last = Vec::new();
        for (i, p) in spec.pops.iter().enumerate() {
            let rest = self.param_of(i, "v_rest", -65.0);
            v.push(vec![rest; p.size as usize]);
            refr.push(vec![0u32; p.size as usize]);
            last.push(Vec::new());
        }
        self.state = Some(SimState { v, refr, last_spikes: last });
        self.step = 0;
    }

    /// One simulation step; returns the frame event when `emit`.
    fn sim_step(&mut self, emit: bool) -> Option<Event> {
        let spec = self.spec.clone()?;
        let mut st = self.state.take()?;
        self.step += 1;
        let s = self.step;
        let dt = spec.dt_ms;
        let npop = spec.pops.len();
        let id_to_idx: BTreeMap<&str, usize> = spec.pops.iter().enumerate().map(|(i, p)| (p.id.as_str(), i)).collect();
        // Crude conductance drive: inhibition comes from the projection's e_rev, never from the weight sign.
        let mut drive: Vec<Vec<(f64, f64)>> = vec![Vec::new(); npop];
        let mut drive_n: Vec<BTreeMap<u32, Vec<(f64, f64)>>> = vec![BTreeMap::new(); npop];
        for j in &spec.projs {
            let (Some(&pre), Some(&post)) = (id_to_idx.get(j.pre.as_str()), id_to_idx.get(j.post.as_str())) else { continue };
            let e_rev = j
                .params
                .iter()
                .find(|(n, _)| n == "e_rev")
                .map(|(_, v)| *v)
                .or_else(|| self.comps.get(&j.synapse).and_then(|c| c.params.iter().find(|d| d.name == "e_rev")).map(|d| d.default))
                .unwrap_or(0.0);
            let k = st.last_spikes[pre].len() as f64;
            match &j.conn {
                Connectivity::AllToAll => drive[post].push((j.weight * k, e_rev)),
                Connectivity::FixedProb(p) => drive[post].push((j.weight * k * p, e_rev)),
                Connectivity::FixedInDegree(m) => {
                    drive[post].push((j.weight * k * (*m as f64 / spec.pops[pre].size.max(1) as f64), e_rev))
                }
                Connectivity::OneToOne => {
                    for &i in &st.last_spikes[pre] {
                        drive_n[post].entry(i).or_default().push((j.weight, e_rev));
                    }
                }
            }
        }
        let mut new_spikes: Vec<Vec<u32>> = vec![Vec::new(); npop];
        for (pi, pop) in spec.pops.iter().enumerate() {
            let is_input = self.comps.get(&pop.component).map(|c| c.kind == Kind::Input).unwrap_or(false);
            if is_input {
                let rate = self.param_of(pi, "rate", 0.01);
                for i in 0..pop.size {
                    if uniform(spec.seed, pi as u32, i, s, 0) < rate * dt {
                        new_spikes[pi].push(i);
                    }
                }
            } else {
                let tau_m = self.param_of(pi, "tau_m", 20.0);
                let v_rest = self.param_of(pi, "v_rest", -65.0);
                let v_th = self.param_of(pi, "v_th", -50.0);
                let v_reset = self.param_of(pi, "v_reset", -70.0);
                let i_e = self.param_of(pi, "i_e", 0.0);
                let c_m = self.param_of(pi, "c_m", 250.0);
                let t_ref = self.param_of(pi, "t_ref", 2.0);
                let refr_steps = (t_ref / dt).round() as u32;
                for i in 0..pop.size as usize {
                    if st.refr[pi][i] > 0 {
                        st.refr[pi][i] -= 1;
                        continue;
                    }
                    let v = &mut st.v[pi][i];
                    let mut syn = 0.0;
                    for (g, e) in &drive[pi] {
                        syn += 0.8 * g * (e - *v);
                    }
                    if let Some(list) = drive_n[pi].get(&(i as u32)) {
                        for (g, e) in list {
                            syn += 0.8 * g * (e - *v);
                        }
                    }
                    let cur = 150.0 + 100.0 * uniform(spec.seed, pi as u32, i as u32, s, 1) + syn + i_e;
                    *v += dt * ((v_rest - *v) / tau_m + cur / c_m);
                    if *v >= v_th {
                        new_spikes[pi].push(i as u32);
                        *v = v_reset;
                        st.refr[pi][i] = refr_steps;
                    }
                }
            }
        }
        st.last_spikes = new_spikes;
        let ev = if emit {
            let spikes = spec
                .pops
                .iter()
                .zip(st.last_spikes.iter())
                .filter(|(_, sp)| !sp.is_empty())
                .map(|(p, sp)| (p.id.clone(), sp.clone()))
                .collect();
            let probes = self.probe_values(&spec, &st);
            Some(Event::Frame { step: s, t_ms: s as f64 * dt, spikes, probes })
        } else {
            None
        };
        self.state = Some(st);
        ev
    }

    fn probe_values(&self, spec: &NetworkSpec, st: &SimState) -> Vec<(String, Vec<f32>)> {
        let mut probes = Vec::new();
        for (pop_id, (state, neurons)) in &self.probes {
            let Some(pi) = spec.pops.iter().position(|p| &p.id == pop_id) else { continue };
            let is_input = self.comps.get(&spec.pops[pi].component).map(|c| c.kind == Kind::Input).unwrap_or(false);
            if is_input || state != "v" {
                continue;
            }
            let vals: Vec<f32> = neurons.iter().map(|&n| st.v[pi].get(n as usize).copied().unwrap_or(0.0) as f32).collect();
            probes.push((format!("{pop_id}.{state}"), vals));
        }
        probes
    }

    fn simulate(&mut self, n: u64) {
        for _ in 0..n {
            if let Some(f) = self.sim_step(true) {
                self.outbox.push_back(f);
            }
            if self.step.is_multiple_of(100) {
                self.outbox.push_back(Event::Stats { ns_per_neuron_step: 0.0, ns_per_syn_event: 0.0, realtime_factor: self.speed });
            }
        }
    }
}

impl EngineClient for MockEngine {
    fn send(&mut self, cmd: Command) {
        if self.shutdown {
            return;
        }
        match cmd {
            Command::Hello { .. } => self.outbox.push_back(Event::Ready {
                protocol: PROTOCOL_VERSION,
                engine: "mock".into(),
                engine_version: env!("CARGO_PKG_VERSION").into(),
            }),
            Command::LoadComponent(ir) => {
                let id = ir.id.clone();
                self.comps.insert(id.clone(), ir);
                self.outbox.push_back(Event::ComponentLoaded {
                    hash: format!("{:016x}", splitmix64(fnv1a64(&id))),
                    id,
                    compile_ms: 0.0,
                });
            }
            Command::Build(spec) => {
                let missing = spec
                    .pops
                    .iter()
                    .map(|p| &p.component)
                    .chain(spec.projs.iter().map(|j| &j.synapse))
                    .find(|id| !self.comps.contains_key(*id))
                    .cloned();
                if let Some(id) = missing {
                    self.err("unknown_component", id);
                    return;
                }
                if let Some(j) = spec.projs.iter().find(|j| !(j.weight.is_finite() && j.weight >= 0.0)) {
                    self.err("build_failed", format!("projection {}: weight must be >= 0", j.id));
                    return;
                }
                let sizes: BTreeMap<&str, u32> = spec.pops.iter().map(|p| (p.id.as_str(), p.size)).collect();
                let neurons: u64 = spec.pops.iter().map(|p| p.size as u64).sum();
                let synapses: u64 = spec
                    .projs
                    .iter()
                    .map(|j| synapse_estimate(&j.conn, *sizes.get(j.pre.as_str()).unwrap_or(&0), *sizes.get(j.post.as_str()).unwrap_or(&0)))
                    .sum();
                self.spec = Some(spec);
                self.probes.clear();
                self.init_state();
                self.running = false;
                self.due = 0.0;
                self.outbox.push_back(Event::Built { neurons, synapses, bytes: neurons * 16 });
            }
            Command::Run { speed } => {
                if self.state.is_none() {
                    self.err("not_built", "no network built");
                } else {
                    self.running = true;
                    self.speed = speed;
                    self.last_ms = self.clock.now_ms();
                    self.due = 0.0;
                }
            }
            Command::Pause => self.running = false,
            Command::Step { steps } => {
                if self.state.is_some() {
                    self.simulate(steps as u64);
                }
            }
            Command::SetParam { pop, name, value } => {
                let Some(spec) = self.spec.as_ref() else {
                    self.err("not_built", "no network built");
                    return;
                };
                let Some(pi) = spec.pops.iter().position(|p| p.id == pop) else {
                    self.err("unknown_pop", pop);
                    return;
                };
                let live = self
                    .comps
                    .get(&spec.pops[pi].component)
                    .and_then(|c| c.params.iter().find(|d| d.name == name))
                    .map(|d| d.live);
                match live {
                    None => self.err("unknown_param", name),
                    Some(false) => self.err("param_not_live", name),
                    Some(true) => {
                        if let Some(spec) = self.spec.as_mut() {
                            let params = &mut spec.pops[pi].params;
                            match params.iter_mut().find(|(n, _)| *n == name) {
                                Some(e) => e.1 = value,
                                None => params.push((name, value)),
                            }
                        }
                    }
                }
            }
            Command::Probe { pop, state, neurons } => {
                if neurons.is_empty() {
                    self.probes.remove(&pop);
                } else {
                    self.probes.insert(pop, (state, neurons));
                }
            }
            Command::Checkpoint => {}
            Command::Seek { step: target } => {
                let Some(spec) = &self.spec else {
                    self.err("not_built", "no network built");
                    return;
                };
                let total: u64 = spec.pops.iter().map(|p| p.size as u64).sum::<u64>().saturating_mul(target);
                if total > MAX_SEEK_WORK {
                    self.err("seek_failed", "seek too far");
                    return;
                }
                // The engine pauses on Seek and acknowledges with a Frame at the target step (empty spikes).
                self.running = false;
                self.init_state();
                for _ in 0..target {
                    self.sim_step(false);
                }
                if let (Some(spec), Some(st)) = (self.spec.as_ref(), self.state.as_ref()) {
                    let probes = self.probe_values(spec, st);
                    let ack = Event::Frame { step: target, t_ms: target as f64 * spec.dt_ms, spikes: vec![], probes };
                    self.outbox.push_back(ack);
                }
            }
            Command::Shutdown => {
                self.shutdown = true;
                self.running = false;
            }
        }
    }

    fn try_recv(&mut self) -> Option<Event> {
        if self.shutdown {
            return None;
        }
        if self.outbox.is_empty() && self.running {
            let now = self.clock.now_ms();
            let elapsed = now - self.last_ms;
            self.last_ms = now;
            let dt = self.spec.as_ref().map(|s| s.dt_ms).unwrap_or(0.1);
            self.due += if self.speed == 0.0 { MOCK_MAX_STEPS_PER_PUMP as f64 } else { elapsed * self.speed / dt };
            let n = (self.due + 1e-9).floor().min(MOCK_MAX_STEPS_PER_PUMP as f64).max(0.0);
            self.due -= n;
            if self.due < 0.0 {
                self.due = 0.0;
            }
            self.simulate(n as u64);
        }
        self.outbox.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::model::NetworkModel;

    fn engine() -> (MockEngine, ManualClock) {
        let clock = ManualClock::new();
        (MockEngine::new(Box::new(clock.clone())), clock)
    }
    fn drain(e: &mut MockEngine) -> Vec<Event> {
        let mut v = Vec::new();
        while let Some(ev) = e.try_recv() {
            v.push(ev);
        }
        v
    }
    fn built() -> (MockEngine, ManualClock) {
        let (mut e, c) = engine();
        let cat = Catalog::builtin();
        let m = NetworkModel::demo(&cat);
        for ir in cat.all() {
            e.send(Command::LoadComponent(ir.clone()));
        }
        e.send(Command::Build(m.to_spec()));
        drain(&mut e);
        (e, c)
    }
    type FrameSpikes = (u64, Vec<(String, Vec<u32>)>);
    fn frames(evs: &[Event]) -> Vec<FrameSpikes> {
        evs.iter()
            .filter_map(|e| if let Event::Frame { step, spikes, .. } = e { Some((*step, spikes.clone())) } else { None })
            .collect()
    }

    #[test]
    fn handshake() {
        let (mut e, _) = engine();
        e.send(Command::Hello { protocol: 1 });
        match e.try_recv() {
            Some(Event::Ready { protocol, engine, .. }) => {
                assert_eq!(protocol, 1);
                assert_eq!(engine, "mock");
            }
            other => panic!("{other:?}"),
        }
        assert!(e.try_recv().is_none());
    }

    #[test]
    fn build_requires_components() {
        let (mut e, _) = engine();
        let cat = Catalog::builtin();
        e.send(Command::Build(NetworkModel::demo(&cat).to_spec()));
        assert!(matches!(e.try_recv(), Some(Event::Error { code, .. }) if code == "unknown_component"));
    }

    #[test]
    fn run_paced_by_clock() {
        let (mut e, clock) = built();
        e.send(Command::Run { speed: 1.0 });
        clock.advance(10.0);
        let evs = drain(&mut e);
        let f = frames(&evs);
        assert_eq!(f.len(), 100);
        assert_eq!(f.first().unwrap().0, 1);
        assert_eq!(f.last().unwrap().0, 100);
        assert_eq!(evs.iter().filter(|e| matches!(e, Event::Stats { .. })).count(), 1);
        assert!(e.try_recv().is_none());
    }

    #[test]
    fn max_speed_caps() {
        let (mut e, _) = built();
        e.send(Command::Run { speed: 0.0 });
        // one pump generates at most MOCK_MAX_STEPS_PER_PUMP frames; the first pop triggers it
        let first = e.try_recv().expect("event");
        let is_frame = |ev: &Event| matches!(ev, Event::Frame { .. });
        let n = is_frame(&first) as usize + e.outbox.iter().filter(|ev| is_frame(ev)).count();
        assert_eq!(n, 200);
    }

    #[test]
    fn deterministic_and_seek() {
        let (mut e, _) = built();
        e.send(Command::Step { steps: 300 });
        let first: Vec<_> = frames(&drain(&mut e)).into_iter().filter(|(s, _)| (201..=300).contains(s)).collect();
        assert_eq!(first.len(), 100);
        e.send(Command::Seek { step: 200 });
        match drain(&mut e).as_slice() {
            [Event::Frame { step: 200, t_ms, spikes, .. }] => {
                assert!((t_ms - 20.0).abs() < 1e-9);
                assert!(spikes.is_empty());
            }
            other => panic!("{other:?}"),
        }
        e.send(Command::Step { steps: 100 });
        let second = frames(&drain(&mut e));
        assert_eq!(second.len(), 100);
        assert_eq!(first, second);
    }

    #[test]
    fn set_param_not_live() {
        let (mut e, _) = engine();
        let cat = Catalog::builtin();
        let mut comps = cat.all().to_vec();
        comps[0].params.iter_mut().find(|p| p.name == "c_m").unwrap().live = false;
        for ir in comps {
            e.send(Command::LoadComponent(ir));
        }
        e.send(Command::Build(NetworkModel::demo(&cat).to_spec()));
        drain(&mut e);
        e.send(Command::SetParam { pop: "p2".into(), name: "c_m".into(), value: 300.0 });
        assert!(matches!(e.try_recv(), Some(Event::Error { code, .. }) if code == "param_not_live"));
        e.send(Command::SetParam { pop: "p2".into(), name: "tau_m".into(), value: 30.0 });
        assert!(e.try_recv().is_none());
    }

    #[test]
    fn probe_values() {
        let (mut e, _) = built();
        e.send(Command::Probe { pop: "p2".into(), state: "v".into(), neurons: vec![3, 5] });
        e.send(Command::Step { steps: 1 });
        match drain(&mut e).into_iter().next() {
            Some(Event::Frame { probes, .. }) => {
                assert_eq!(probes.len(), 1);
                assert_eq!(probes[0].0, "p2.v");
                assert_eq!(probes[0].1.len(), 2);
                assert!(probes[0].1.iter().all(|v| (-80.0..=-40.0).contains(v)));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn lif_fires() {
        let (mut e, _) = built();
        e.send(Command::Step { steps: 1000 });
        let total: usize = frames(&drain(&mut e))
            .iter()
            .flat_map(|(_, sp)| sp.iter())
            .filter(|(id, _)| id == "p2")
            .map(|(_, v)| v.len())
            .sum();
        assert!(total > 0 && total < 1000 * 1000, "{total}");
    }

    #[test]
    fn splitmix_known() {
        assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn seek_pauses() {
        let (mut e, clock) = built();
        e.send(Command::Run { speed: 1.0 });
        clock.advance(1.0);
        drain(&mut e);
        e.send(Command::Seek { step: 5 });
        let evs = drain(&mut e);
        assert!(matches!(evs.as_slice(), [Event::Frame { step: 5, .. }]), "{evs:?}");
        clock.advance(10.0);
        assert!(e.try_recv().is_none());
    }

    #[test]
    fn seek_too_far() {
        let (mut e, _) = built();
        e.send(Command::Seek { step: 40_000 });
        let evs = drain(&mut e);
        assert!(matches!(evs.as_slice(), [Event::Error { code, .. }] if code == "seek_failed"), "{evs:?}");
    }

    #[test]
    fn negative_weight_rejected() {
        let (mut e, _) = engine();
        let cat = Catalog::builtin();
        for ir in cat.all() {
            e.send(Command::LoadComponent(ir.clone()));
        }
        drain(&mut e);
        let mut spec = NetworkModel::demo(&cat).to_spec();
        spec.projs[2].weight = -2.0;
        e.send(Command::Build(spec));
        assert!(matches!(e.try_recv(), Some(Event::Error { code, .. }) if code == "build_failed"));
    }
}
