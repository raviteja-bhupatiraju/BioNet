//! A deterministic fake engine: neuron 0 of every population spikes every 10 ms while the
//! population's `i_e` exceeds 200; every probe reads `t` (or `2t` for state "u"). Step fails with
//! `nonfinite_state` once a population has `i_e >= 4000` or reaches its param `fail_at_ms`.
use bionet_host::{ConnState, EngineClient, HostError, HostEvent, ReadyInfo};
use bionet_proto::{Command, Event, NetworkSpec};
use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

#[derive(Default)]
pub struct Fake {
    pub spec: Option<NetworkSpec>,
    pub step: u64,
    pub params: BTreeMap<(String, String), f64>,
    pub probes: Vec<(String, Vec<u32>)>,
    pub queue: VecDeque<HostEvent>,
    /// (after step, command name) log
    pub log: Vec<(u64, String)>,
    pub loads: usize,
}

impl Fake {
    fn frame(&mut self) -> Result<Event, HostError> {
        let spec = self.spec.clone().expect("built");
        self.step += 1;
        let t = self.step as f64 * spec.dt_ms;
        let mut spikes = Vec::new();
        for p in &spec.pops {
            if let Some(&f) = self.params.get(&(p.id.clone(), "fail_at_ms".into())) {
                if t >= f - 1e-9 {
                    return Err(HostError::EngineError { code: "nonfinite_state".into(), message: format!("pop {} blew up", p.id) });
                }
            }
            let i_e = self.params.get(&(p.id.clone(), "i_e".into())).copied().unwrap_or(0.0);
            if i_e >= 4000.0 {
                return Err(HostError::EngineError { code: "nonfinite_state".into(), message: format!("pop {} blew up", p.id) });
            }
            let period = (10.0 / spec.dt_ms).round() as u64;
            if i_e > 200.0 && self.step.is_multiple_of(period) {
                spikes.push((p.id.clone(), vec![0u32]));
            }
        }
        let probes = self
            .probes
            .iter()
            .map(|(key, n)| {
                let v = if key.ends_with(".u") { 2.0 * t } else { t };
                (key.clone(), vec![v as f32; n.len()])
            })
            .collect();
        Ok(Event::Frame { step: self.step, t_ms: t, spikes, probes })
    }
}

impl EngineClient for Fake {
    fn wait_ready(&mut self, _: Duration) -> Result<ReadyInfo, HostError> {
        Ok(self.engine_info().unwrap())
    }
    fn send(&mut self, cmd: Command) -> Result<(), HostError> {
        self.log.push((self.step, format!("{cmd:?}").split([' ', '{', '(']).next().unwrap_or("").to_string()));
        match cmd {
            Command::Probe { pop, state, neurons } => {
                let known = self.spec.as_ref().is_some_and(|s| s.pops.iter().any(|p| p.id == pop) || s.projs.iter().any(|q| q.id == pop));
                if known {
                    // upsert by (pop, state); an empty list removes the probe (julia-engine D9)
                    let key = format!("{pop}.{state}");
                    self.probes.retain(|(k, _)| *k != key);
                    if !neurons.is_empty() {
                        self.probes.push((key, neurons));
                    }
                } else {
                    self.queue.push_back(HostEvent::Engine(Event::Error { code: "unknown_pop".into(), message: format!("no population {pop}") }));
                }
            }
            Command::SetParam { pop, name, value } => {
                self.params.insert((pop, name), value);
            }
            _ => {}
        }
        Ok(())
    }
    fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError> {
        match cmd {
            Command::LoadComponent(c) => {
                self.loads += 1;
                let ev = Event::ComponentLoaded { id: c.id, hash: "h".into(), compile_ms: 0.0 };
                self.queue.push_back(HostEvent::Engine(ev.clone()));
                Ok(Some(ev))
            }
            Command::Build(spec) => {
                self.params = spec.pops.iter().flat_map(|p| p.params.iter().map(move |(n, v)| ((p.id.clone(), n.clone()), *v))).collect();
                self.probes.clear();
                self.step = 0;
                self.spec = Some(spec);
                let ev = Event::Built { neurons: 1, synapses: 0, bytes: 0 };
                self.queue.push_back(HostEvent::Engine(ev.clone()));
                Ok(Some(ev))
            }
            Command::Step { steps } => {
                self.log.push((self.step, format!("Step{steps}")));
                let mut last = None;
                for _ in 0..steps {
                    let f = self.frame()?;
                    self.queue.push_back(HostEvent::Engine(f.clone()));
                    last = Some(f);
                }
                Ok(last)
            }
            other => self.send(other).map(|_| None),
        }
    }
    fn try_recv(&mut self) -> Option<HostEvent> {
        self.queue.pop_front()
    }
    fn recv_timeout(&mut self, _: Duration) -> Option<HostEvent> {
        self.queue.pop_front()
    }
    fn state(&self) -> ConnState {
        ConnState::Ready
    }
    fn engine_info(&self) -> Option<ReadyInfo> {
        Some(ReadyInfo { protocol: 1, engine: "fake".into(), engine_version: "0".into() })
    }
    fn shutdown(&mut self) -> Result<(), HostError> {
        Ok(())
    }
}
