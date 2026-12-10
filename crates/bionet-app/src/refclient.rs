//! In-process BNSS-1 engine: `EngineClient` over `bionet_ref::RefEngine` (feature `mock`).
use crate::engine::EngineClient;
use crate::mock::MockClock;
use bionet_core::ir::ComponentIr;
use bionet_proto::{Command, Event, NetworkSpec, PROTOCOL_VERSION};
use bionet_ref::RefEngine;
use std::collections::{BTreeMap, VecDeque};

pub const REF_ENGINE_NAME: &str = "bionet-ref";
pub const REF_MAX_STEPS_PER_PUMP: u64 = 500;
/// neuron-steps, same rule as MockEngine
pub const REF_SEEK_LIMIT: u64 = 50_000_000;
pub use crate::problems::REF_SUPPORTED;

pub struct RefClient {
    clock: Box<dyn MockClock>,
    outbox: VecDeque<Event>,
    comps: BTreeMap<String, ComponentIr>,
    /// With live SetParam values written back into PopSpec.params.
    spec: Option<NetworkSpec>,
    irs: Vec<ComponentIr>,
    eng: Option<RefEngine>,
    /// (pop id, state) -> neurons
    probes: BTreeMap<(String, String), Vec<u32>>,
    running: bool,
    speed: f64,
    last_ms: f64,
    due: f64,
    shutdown: bool,
}

impl RefClient {
    pub fn new(clock: Box<dyn MockClock>) -> Self {
        RefClient {
            clock,
            outbox: VecDeque::new(),
            comps: BTreeMap::new(),
            spec: None,
            irs: Vec::new(),
            eng: None,
            probes: BTreeMap::new(),
            running: false,
            speed: 1.0,
            last_ms: 0.0,
            due: 0.0,
            shutdown: false,
        }
    }

    fn err(&mut self, code: &str, message: impl Into<String>) {
        self.outbox.push_back(Event::Error { code: code.into(), message: message.into() });
    }

    fn current_probes(&self) -> Vec<(String, Vec<f32>)> {
        let Some(eng) = &self.eng else { return Vec::new() };
        self.probes
            .iter()
            .filter_map(|((pop, state), neurons)| {
                // a Learn link's weights are read in place: copying every synapse each step would be slow
                let vals = match (eng.pop_index(pop), state.as_str()) {
                    (None, "w") => std::borrow::Cow::Borrowed(eng.weights(pop).ok()?),
                    _ => std::borrow::Cow::Owned(eng.state(pop, state).ok()?),
                };
                Some((format!("{pop}.{state}"), neurons.iter().map(|&i| vals.get(i as usize).copied().unwrap_or(0.0) as f32).collect()))
            })
            .collect()
    }

    fn step_once(&mut self) {
        let Some(spec) = &self.spec else { return };
        let pop_ids: Vec<String> = spec.pops.iter().map(|p| p.id.clone()).collect();
        let Some(eng) = self.eng.as_mut() else { return };
        eng.step();
        let k = eng.step_index();
        let dt = eng.dt_ms();
        let mut spikes: Vec<(String, Vec<u32>)> = pop_ids.iter().map(|id| (id.clone(), Vec::new())).collect();
        for s in eng.take_spikes() {
            if let Some(slot) = spikes.get_mut(s.pop as usize) {
                slot.1.push(s.neuron);
            }
        }
        for (_, v) in spikes.iter_mut() {
            v.sort_unstable();
        }
        let probes = self.current_probes();
        self.outbox.push_back(Event::Frame { step: k, t_ms: k as f64 * dt, spikes, probes });
        if k % 100 == 0 {
            self.outbox.push_back(Event::Stats { ns_per_neuron_step: 0.0, ns_per_syn_event: 0.0, realtime_factor: self.speed });
        }
    }

    fn used_irs(&self, spec: &NetworkSpec) -> Result<Vec<ComponentIr>, String> {
        let mut ids: Vec<&str> = spec.pops.iter().map(|p| p.component.as_str()).chain(spec.projs.iter().map(|j| j.synapse.as_str())).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|id| self.comps.get(id).cloned().ok_or_else(|| id.to_string())).collect()
    }
}

impl EngineClient for RefClient {
    fn send(&mut self, cmd: Command) {
        match cmd {
            Command::Hello { .. } => self.outbox.push_back(Event::Ready {
                protocol: PROTOCOL_VERSION,
                engine: REF_ENGINE_NAME.into(),
                engine_version: env!("CARGO_PKG_VERSION").into(),
            }),
            Command::LoadComponent(ir) => {
                let id = ir.id.clone();
                self.comps.insert(id.clone(), ir);
                self.outbox.push_back(Event::ComponentLoaded { id, hash: "ref".into(), compile_ms: 0.0 });
            }
            Command::Build(spec) => {
                self.running = false;
                let irs = match self.used_irs(&spec) {
                    Ok(v) => v,
                    Err(id) => {
                        self.err("unknown_component", id);
                        return;
                    }
                };
                match RefEngine::build(&spec, &irs) {
                    Err(e) => self.err("build_failed", e.to_string()),
                    Ok(mut eng) => {
                        eng.set_record_spikes(true);
                        let (n, s, b) = (eng.neurons(), eng.synapses(), eng.bytes());
                        self.eng = Some(eng);
                        self.spec = Some(spec);
                        self.irs = irs;
                        self.probes.clear();
                        self.outbox.push_back(Event::Built { neurons: n, synapses: s, bytes: b });
                    }
                }
            }
            Command::Run { speed } => {
                if self.eng.is_none() {
                    self.err("not_built", "build first");
                } else {
                    self.running = true;
                    self.speed = speed;
                    self.last_ms = self.clock.now_ms();
                    self.due = 0.0;
                }
            }
            Command::Pause => self.running = false,
            Command::Step { steps } => {
                if self.eng.is_some() {
                    for _ in 0..steps {
                        self.step_once();
                    }
                } else {
                    self.err("not_built", "build first");
                }
            }
            Command::SetParam { pop, name, value } => {
                let Some(eng) = self.eng.as_mut() else { return };
                match eng.set_param(&pop, &name, value) {
                    Err(e) => self.err("param_rejected", e.to_string()),
                    Ok(()) => {
                        if let Some(p) = self.spec.as_mut().and_then(|s| s.pops.iter_mut().find(|p| p.id == pop)) {
                            match p.params.iter_mut().find(|(n, _)| *n == name) {
                                Some(slot) => slot.1 = value,
                                None => p.params.push((name, value)),
                            }
                        }
                    }
                }
            }
            Command::Probe { pop, state, neurons } => {
                let Some(eng) = self.eng.as_ref() else { return };
                if neurons.is_empty() {
                    self.probes.remove(&(pop, state));
                    return;
                }
                match eng.state(&pop, &state) {
                    Err(e) => self.err("probe_failed", e.to_string()),
                    Ok(vals) => {
                        if neurons.iter().any(|&i| i as usize >= vals.len()) {
                            self.err("probe_failed", format!("neuron index out of range for {pop}.{state}"));
                        } else {
                            self.probes.insert((pop, state), neurons);
                        }
                    }
                }
            }
            Command::Seek { step: t } => {
                let (Some(eng), Some(spec)) = (self.eng.as_ref(), self.spec.as_ref()) else {
                    self.err("not_built", "build first");
                    return;
                };
                if eng.neurons().saturating_mul(t) > REF_SEEK_LIMIT {
                    self.err("seek_failed", "seek too far");
                    return;
                }
                self.running = false;
                match RefEngine::build(spec, &self.irs) {
                    Ok(mut fresh) => {
                        fresh.set_record_spikes(true);
                        fresh.run(t);
                        let _ = fresh.take_spikes();
                        let dt = fresh.dt_ms();
                        self.eng = Some(fresh);
                        let probes = self.current_probes();
                        self.outbox.push_back(Event::Frame { step: t, t_ms: t as f64 * dt, spikes: vec![], probes });
                    }
                    Err(e) => self.err("seek_failed", e.to_string()),
                }
            }
            Command::Checkpoint => {}
            Command::Shutdown => self.shutdown = true,
        }
    }

    fn try_recv(&mut self) -> Option<Event> {
        if self.shutdown {
            return None;
        }
        if self.outbox.is_empty() && self.running {
            let now = self.clock.now_ms();
            let dt = self.eng.as_ref().map_or(0.1, |e| e.dt_ms());
            let max = REF_MAX_STEPS_PER_PUMP as f64;
            self.due += if self.speed == 0.0 { max } else { (now - self.last_ms) * self.speed / dt };
            self.last_ms = now;
            let n = self.due.floor().min(max);
            self.due = (self.due - n).min(max);
            for _ in 0..n as u64 {
                self.step_once();
            }
        }
        self.outbox.pop_front()
    }
}

/// Events the worker of `ThreadedRefClient` may queue before it waits for the UI to take them.
pub const THREAD_MAX_QUEUED: usize = 4 * REF_MAX_STEPS_PER_PUMP as usize;

/// The practice engine on its own thread, so stepping and seeking never take UI frame time. The GUI uses this;
/// tests and headless scenes keep the synchronous `RefClient` on a manual clock, which is deterministic.
/// The worker owns a `RefClient` on the system clock, blocks while idle, and stops stepping while
/// `THREAD_MAX_QUEUED` events wait for the UI (the same back-pressure as the synchronous client, which only
/// steps when its queue is empty).
pub struct ThreadedRefClient {
    tx: std::sync::mpsc::Sender<Command>,
    rx: std::sync::mpsc::Receiver<Event>,
    queued: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl ThreadedRefClient {
    pub fn spawn() -> Self {
        use std::sync::atomic::Ordering;
        use std::sync::mpsc::{channel, TryRecvError};
        let (tx, crx) = channel::<Command>();
        let (etx, rx) = channel::<Event>();
        let queued = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let q = queued.clone();
        let worker = move || {
            let mut c = RefClient::new(Box::new(crate::mock::SystemClock::new()));
            loop {
                if !c.running && c.outbox.is_empty() {
                    match crx.recv() {
                        Ok(cmd) => c.send(cmd),
                        Err(_) => return,
                    }
                }
                loop {
                    match crx.try_recv() {
                        Ok(cmd) => c.send(cmd),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => return,
                    }
                }
                if c.shutdown {
                    return;
                }
                let mut produced = false;
                if q.load(Ordering::Acquire) < THREAD_MAX_QUEUED {
                    if let Some(ev) = c.try_recv() {
                        q.fetch_add(1, Ordering::AcqRel);
                        if etx.send(ev).is_err() {
                            return;
                        }
                        produced = true;
                    }
                }
                if !produced {
                    // paced run between steps, or the UI is behind
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
        };
        if let Err(e) = std::thread::Builder::new().name("bionet-ref".into()).spawn(worker) {
            eprintln!("bionet: could not start the built-in engine thread: {e}");
        }
        ThreadedRefClient { tx, rx, queued }
    }
}

impl EngineClient for ThreadedRefClient {
    fn send(&mut self, cmd: Command) {
        if self.tx.send(cmd).is_err() {
            // the worker is gone; try_recv reports nothing more
        }
    }

    fn try_recv(&mut self) -> Option<Event> {
        let ev = self.rx.try_recv().ok()?;
        self.queued.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        Some(ev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::ManualClock;
    use bionet_proto::PopSpec;

    fn client() -> (RefClient, ManualClock) {
        let clock = ManualClock::new();
        (RefClient::new(Box::new(clock.clone())), clock)
    }
    fn drain(c: &mut RefClient) -> Vec<Event> {
        let mut v = Vec::new();
        while let Some(e) = c.try_recv() {
            v.push(e);
        }
        v
    }
    fn load_all(c: &mut RefClient) {
        for ir in bionet_ref::builtin::all() {
            c.send(Command::LoadComponent(ir));
        }
        drain(c);
    }
    fn cell_spec(i_e: f64) -> NetworkSpec {
        let names = ["tau_m", "c_m", "v_rest", "v_reset", "v_th", "t_ref", "i_e"];
        let vals = [20.0, 250.0, -65.0, -70.0, -50.0, 2.0, i_e];
        NetworkSpec {
            dt_ms: 0.1,
            seed: 1,
            pops: vec![PopSpec {
                id: "cell".into(),
                size: 1,
                component: "bionet.lif".into(),
                params: names.iter().zip(vals).map(|(n, v)| (n.to_string(), v)).collect(),
            }],
            projs: vec![],
        }
    }
    type FrameRef<'a> = (u64, f64, &'a Vec<(String, Vec<u32>)>, &'a Vec<(String, Vec<f32>)>);
    fn frames(v: &[Event]) -> Vec<FrameRef<'_>> {
        v.iter()
            .filter_map(|e| if let Event::Frame { step, t_ms, spikes, probes } = e { Some((*step, *t_ms, spikes, probes)) } else { None })
            .collect()
    }

    #[test]
    fn handshake() {
        let (mut c, _) = client();
        c.send(Command::Hello { protocol: PROTOCOL_VERSION });
        assert!(matches!(c.try_recv(), Some(Event::Ready { engine, .. }) if engine == "bionet-ref"));
    }

    #[test]
    fn lesson1_rc_curve_exact() {
        let (mut c, _) = client();
        load_all(&mut c);
        c.send(Command::Build(cell_spec(100.0)));
        c.send(Command::Probe { pop: "cell".into(), state: "v".into(), neurons: vec![0] });
        c.send(Command::Step { steps: 2000 });
        let ev = drain(&mut c);
        let fr = frames(&ev);
        assert_eq!(fr.len(), 2000);
        assert_eq!(fr.iter().map(|f| f.0).collect::<Vec<_>>(), (1..=2000).collect::<Vec<_>>());
        let v_at = |f: &FrameRef| f.3[0].1[0] as f64;
        let max = fr.iter().filter(|f| f.1 >= 100.0 && f.1 < 200.0).map(v_at).fold(f64::MIN, f64::max);
        assert!((max + 57.0).abs() < 0.1, "{max}");
        assert!((v_at(&fr[199]) + 59.94).abs() < 0.1, "{}", v_at(&fr[199]));
        assert!(fr.iter().all(|f| f.2.iter().all(|(_, v)| v.is_empty())));
    }

    #[test]
    fn every_pop_listed() {
        let (mut c, _) = client();
        load_all(&mut c);
        let mut spec = cell_spec(100.0);
        let mut second = spec.pops[0].clone();
        second.id = "other".into();
        spec.pops.push(second);
        c.send(Command::Build(spec));
        c.send(Command::Step { steps: 1 });
        let ev = drain(&mut c);
        let fr = frames(&ev);
        assert_eq!(fr[0].2.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>(), vec!["cell", "other"]);
    }

    #[test]
    fn set_param_live() {
        let (mut c, _) = client();
        load_all(&mut c);
        c.send(Command::Build(cell_spec(0.0)));
        c.send(Command::SetParam { pop: "cell".into(), name: "i_e".into(), value: 300.0 });
        c.send(Command::Step { steps: 300 });
        let ev = drain(&mut c);
        assert!(!ev.iter().any(|e| matches!(e, Event::Error { .. })), "{ev:?}");
        let n: usize = frames(&ev).iter().map(|f| f.2.iter().map(|(_, v)| v.len()).sum::<usize>()).sum();
        assert!(n >= 1);
    }

    #[test]
    fn seek_ack() {
        let (mut c, _) = client();
        load_all(&mut c);
        c.send(Command::Build(cell_spec(300.0)));
        c.send(Command::Step { steps: 50 });
        drain(&mut c);
        c.send(Command::Seek { step: 20 });
        let ev = drain(&mut c);
        assert_eq!(ev.len(), 1, "{ev:?}");
        assert!(matches!(&ev[0], Event::Frame { step: 20, spikes, .. } if spikes.is_empty()));
    }

    #[test]
    fn unsupported_component() {
        let (mut c, _) = client();
        let (cat, _) = crate::library::load_catalog();
        c.send(Command::LoadComponent(cat.get("bionet.surrogate_lif").unwrap().clone()));
        let mut spec = cell_spec(0.0);
        spec.pops[0].component = "bionet.surrogate_lif".into();
        spec.pops[0].params.clear();
        c.send(Command::Build(spec));
        let ev = drain(&mut c);
        assert!(ev.iter().any(|e| matches!(e, Event::Error { code, .. } if code == "build_failed")), "{ev:?}");
    }

    #[test]
    fn run_paced() {
        let (mut c, clock) = client();
        load_all(&mut c);
        c.send(Command::Build(cell_spec(100.0)));
        drain(&mut c);
        c.send(Command::Run { speed: 1.0 });
        clock.advance(10.0);
        let ev = drain(&mut c);
        assert_eq!(frames(&ev).len(), 100);
    }

    #[test]
    fn threaded_pause_is_processed_while_frames_are_continuously_consumed() {
        use std::time::{Duration, Instant};
        let mut c = ThreadedRefClient::spawn();
        for ir in bionet_ref::builtin::all() {
            c.send(Command::LoadComponent(ir));
        }
        let mut spec = cell_spec(100.0);
        spec.pops[0].size = 5000;
        c.send(Command::Build(spec));
        c.send(Command::Run { speed: 0.0 });
        let deadline = Instant::now() + Duration::from_secs(10);
        let first = loop {
            match c.try_recv() {
                Some(Event::Frame { step, .. }) => break step,
                Some(Event::Error { code, message }) => panic!("{code}: {message}"),
                _ => {}
            }
            assert!(Instant::now() < deadline, "reference engine did not start");
            std::thread::yield_now();
        };
        c.send(Command::Pause);
        c.send(Command::Hello { protocol: PROTOCOL_VERSION });
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut last = first;
        loop {
            match c.try_recv() {
                Some(Event::Ready { .. }) => break,
                Some(Event::Frame { step, .. }) => last = step,
                Some(Event::Error { code, message }) => panic!("{code}: {message}"),
                _ => {}
            }
            assert!(Instant::now() < deadline, "Pause was starved while the UI consumed frames: simulation advanced from {first} to {last} without processing the command barrier");
            std::thread::yield_now();
        }
        let deadline = Instant::now() + Duration::from_millis(100);
        while Instant::now() < deadline {
            assert!(!matches!(c.try_recv(), Some(Event::Frame { .. })), "simulation kept advancing after Pause was processed");
            std::thread::yield_now();
        }
    }

    #[test]
    fn threaded_client_matches_sync_steps() {
        let mut c = ThreadedRefClient::spawn();
        c.send(Command::Hello { protocol: PROTOCOL_VERSION });
        for ir in bionet_ref::builtin::all() {
            c.send(Command::LoadComponent(ir));
        }
        c.send(Command::Build(cell_spec(100.0)));
        c.send(Command::Probe { pop: "cell".into(), state: "v".into(), neurons: vec![0] });
        c.send(Command::Step { steps: 2000 });
        let mut ev = Vec::new();
        let t0 = std::time::Instant::now();
        while frames(&ev).len() < 2000 && t0.elapsed().as_secs() < 30 {
            match c.try_recv() {
                Some(e) => ev.push(e),
                None => std::thread::sleep(std::time::Duration::from_millis(1)),
            }
        }
        let (mut s, _) = client();
        load_all(&mut s);
        s.send(Command::Build(cell_spec(100.0)));
        s.send(Command::Probe { pop: "cell".into(), state: "v".into(), neurons: vec![0] });
        s.send(Command::Step { steps: 2000 });
        let want = drain(&mut s);
        let got: Vec<_> = frames(&ev).iter().map(|f| (f.0, f.3.clone())).collect();
        let exp: Vec<_> = frames(&want).iter().map(|f| (f.0, f.3.clone())).collect();
        assert_eq!(got.len(), 2000);
        assert_eq!(got, exp);
    }
}
