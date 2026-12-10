//! In-process engine for app tests and `--mock` runs.
use crate::client::{ConnState, EngineClient, HostEvent, ReadyInfo};
use crate::error::HostError;
use crate::synth::{SynthCore, SYNTH_RATE_HZ};
use crate::wire::validate_command;
use bionet_proto::{Command, Event, PROTOCOL_VERSION};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct MockConfig {
    pub rate_hz: f64,
    pub max_frames_per_poll: usize,
    pub engine_version: String,
}

impl Default for MockConfig {
    fn default() -> Self {
        MockConfig { rate_hz: SYNTH_RATE_HZ, max_frames_per_poll: 64, engine_version: env!("CARGO_PKG_VERSION").to_string() }
    }
}

pub struct MockEngine {
    cfg: MockConfig,
    core: SynthCore,
    queue: VecDeque<HostEvent>,
    state: ConnState,
    /// (speed, started, frames emitted since Run)
    run: Option<(f64, Instant, u64)>,
}

impl MockEngine {
    /// State Ready immediately; queue starts with [State(Ready)].
    pub fn new(cfg: MockConfig) -> Self {
        let core = SynthCore::new("mock", &cfg.engine_version, cfg.rate_hz);
        let mut queue = VecDeque::new();
        queue.push_back(HostEvent::State(ConnState::Ready));
        MockEngine { cfg, core, queue, state: ConnState::Ready, run: None }
    }

    /// Push an arbitrary event (for app tests of restart/failure UI).
    pub fn inject(&mut self, ev: HostEvent) {
        self.queue.push_back(ev);
    }

    /// Current simulated step (test helper).
    pub fn current_step(&self) -> u64 {
        self.core.step()
    }

    fn pump(&mut self) {
        let Some((speed, started, emitted)) = self.run else { return };
        let cap = self.cfg.max_frames_per_poll;
        let due = if speed == 0.0 {
            cap
        } else {
            let dt = self.core.dt_ms().unwrap_or(1.0);
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            (((elapsed_ms * speed / dt).floor() as u64).saturating_sub(emitted) as usize).min(cap)
        };
        if due == 0 {
            return;
        }
        let events = self.core.tick(due);
        let frames = events.iter().filter(|e| matches!(e, Event::Frame { .. })).count() as u64;
        for e in events {
            self.queue.push_back(HostEvent::Engine(e));
        }
        if let Some(r) = self.run.as_mut() {
            r.2 = emitted + frames;
        }
    }

    fn apply(&mut self, cmd: &Command) -> Result<Vec<Event>, HostError> {
        if self.state == ConnState::Stopped {
            return Err(HostError::Closed);
        }
        validate_command(cmd)?;
        let events = self.core.handle(cmd);
        for e in &events {
            self.queue.push_back(HostEvent::Engine(e.clone()));
        }
        match cmd {
            Command::Run { speed } => {
                if !events.iter().any(|e| matches!(e, Event::Error { .. })) {
                    self.run = Some((*speed, Instant::now(), 0));
                }
            }
            Command::Pause | Command::Step { .. } | Command::Seek { .. } | Command::Build(_) => self.run = None,
            _ => {}
        }
        Ok(events)
    }
}

impl EngineClient for MockEngine {
    fn wait_ready(&mut self, _timeout: Duration) -> Result<ReadyInfo, HostError> {
        if self.state == ConnState::Stopped {
            return Err(HostError::Closed);
        }
        Ok(ReadyInfo {
            protocol: PROTOCOL_VERSION,
            engine: "mock".to_string(),
            engine_version: self.cfg.engine_version.clone(),
        })
    }

    fn send(&mut self, cmd: Command) -> Result<(), HostError> {
        if matches!(cmd, Command::Shutdown) {
            return self.shutdown();
        }
        self.apply(&cmd).map(|_| ())
    }

    fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError> {
        if matches!(cmd, Command::Shutdown) {
            return self.shutdown().map(|_| None);
        }
        let events = self.apply(&cmd)?;
        if let Some(Event::Error { code, message }) = events.iter().find(|e| matches!(e, Event::Error { .. })) {
            if matches!(cmd, Command::LoadComponent(_) | Command::Build(_) | Command::Step { .. } | Command::Seek { .. }) {
                return Err(HostError::EngineError { code: code.clone(), message: message.clone() });
            }
        }
        let want = |e: &&Event| match cmd {
            Command::LoadComponent(_) => matches!(e, Event::ComponentLoaded { .. }),
            Command::Build(_) => matches!(e, Event::Built { .. }),
            Command::Step { .. } | Command::Seek { .. } => matches!(e, Event::Frame { .. }),
            _ => false,
        };
        Ok(events.iter().rev().find(want).cloned())
    }

    fn try_recv(&mut self) -> Option<HostEvent> {
        self.pump();
        self.queue.pop_front()
    }

    fn recv_timeout(&mut self, timeout: Duration) -> Option<HostEvent> {
        self.pump();
        if self.queue.is_empty() {
            if matches!(self.run, Some((speed, _, _)) if speed > 0.0) {
                std::thread::sleep(timeout.min(Duration::from_millis(5)));
                self.pump();
            } else {
                return None;
            }
        }
        self.queue.pop_front()
    }

    fn state(&self) -> ConnState {
        self.state.clone()
    }

    fn engine_info(&self) -> Option<ReadyInfo> {
        if self.state == ConnState::Stopped {
            None
        } else {
            Some(ReadyInfo {
                protocol: PROTOCOL_VERSION,
                engine: "mock".to_string(),
                engine_version: self.cfg.engine_version.clone(),
            })
        }
    }

    fn shutdown(&mut self) -> Result<(), HostError> {
        if self.state != ConnState::Stopped {
            self.state = ConnState::Stopped;
            self.run = None;
            self.queue.push_back(HostEvent::State(ConnState::Stopped));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::synth_spikes;
    use crate::testing::*;
    use bionet_core::ir::Kind;

    fn load_build(m: &mut MockEngine) {
        m.request(Command::LoadComponent(minimal_component("test.lif", Kind::Neuron))).unwrap();
        m.request(Command::LoadComponent(minimal_component("test.syn", Kind::Synapse))).unwrap();
        m.request(Command::Build(sample_network(42))).unwrap();
        while EngineClient::try_recv(m).is_some() {}
    }

    fn frame_spikes(step: u64) -> Vec<(String, Vec<u32>)> {
        let mut v = Vec::new();
        for (j, (id, size)) in [("exc", 80u32), ("inh", 20)].iter().enumerate() {
            let l = synth_spikes(42, j as u32, *size, step, SYNTH_RATE_HZ, 1.0);
            if !l.is_empty() {
                v.push((id.to_string(), l));
            }
        }
        v
    }

    #[test]
    fn mock_ready() {
        let mut m = MockEngine::new(MockConfig::default());
        let info = m.wait_ready(Duration::from_secs(1)).unwrap();
        assert_eq!(info.engine, "mock");
        assert_eq!(info.protocol, 1);
        assert!(matches!(EngineClient::try_recv(&mut m), Some(HostEvent::State(ConnState::Ready))));
        assert_eq!(m.state(), ConnState::Ready);
    }

    #[test]
    fn mock_request_flow() {
        let mut m = MockEngine::new(MockConfig::default());
        let r = m.request(Command::LoadComponent(minimal_component("test.lif", Kind::Neuron))).unwrap();
        assert!(matches!(r, Some(Event::ComponentLoaded { ref id, .. }) if id == "test.lif"));
        m.request(Command::LoadComponent(minimal_component("test.syn", Kind::Synapse))).unwrap();
        let r = m.request(Command::Build(sample_network(42))).unwrap();
        assert!(matches!(r, Some(Event::Built { neurons: 100, .. })));
        while EngineClient::try_recv(&mut m).is_some() {}
        let r = m.request(Command::Step { steps: 10 }).unwrap();
        assert!(matches!(r, Some(Event::Frame { step: 10, .. })));
        let mut steps = Vec::new();
        while let Some(ev) = EngineClient::try_recv(&mut m) {
            if let HostEvent::Engine(Event::Frame { step, spikes, .. }) = ev {
                assert_eq!(spikes, frame_spikes(step));
                steps.push(step);
            }
        }
        assert_eq!(steps, (1..=10).collect::<Vec<u64>>());
    }

    #[test]
    fn mock_errors() {
        let mut m = MockEngine::new(MockConfig::default());
        let e = m.request(Command::Step { steps: 1 }).unwrap_err();
        assert!(matches!(e, HostError::EngineError { ref code, .. } if code == "not_built"));
        let e = m.request(Command::Build(sample_network(1))).unwrap_err();
        assert!(matches!(e, HostError::EngineError { ref code, .. } if code == "unknown_component"));
    }

    #[test]
    fn mock_run_pause() {
        let mut m = MockEngine::new(MockConfig::default());
        load_build(&mut m);
        m.send(Command::Run { speed: 0.0 }).unwrap();
        let mut frames = 0;
        match EngineClient::try_recv(&mut m) {
            Some(HostEvent::Engine(Event::Frame { step: 1, .. })) => frames += 1,
            other => panic!("{other:?}"),
        }
        m.send(Command::Pause).unwrap();
        while let Some(ev) = EngineClient::try_recv(&mut m) {
            if matches!(ev, HostEvent::Engine(Event::Frame { .. })) {
                frames += 1;
            }
        }
        assert!((1..=64).contains(&frames), "{frames}");
        assert!(EngineClient::try_recv(&mut m).is_none());
        let s = m.current_step();
        assert!(EngineClient::try_recv(&mut m).is_none());
        assert_eq!(m.current_step(), s);

        let mut m = MockEngine::new(MockConfig::default());
        load_build(&mut m);
        m.send(Command::Run { speed: 0.0 }).unwrap();
        let mut steps = Vec::new();
        for _ in 0..200 {
            if let Some(HostEvent::Engine(Event::Frame { step, .. })) = EngineClient::try_recv(&mut m) {
                steps.push(step);
            }
        }
        assert!(steps.len() >= 64, "{}", steps.len());
        assert!(steps.iter().enumerate().all(|(i, s)| *s == i as u64 + 1));
    }

    #[test]
    fn mock_seek() {
        let mut m = MockEngine::new(MockConfig::default());
        load_build(&mut m);
        m.request(Command::Step { steps: 10 }).unwrap();
        let r = m.request(Command::Seek { step: 5 }).unwrap();
        assert!(matches!(r, Some(Event::Frame { step: 5, ref spikes, .. }) if spikes.is_empty()));
        match m.request(Command::Step { steps: 1 }).unwrap() {
            Some(Event::Frame { step: 6, spikes, .. }) => assert_eq!(spikes, frame_spikes(6)),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn mock_shutdown() {
        let mut m = MockEngine::new(MockConfig::default());
        m.shutdown().unwrap();
        assert_eq!(m.state(), ConnState::Stopped);
        assert!(matches!(m.send(Command::Pause), Err(HostError::Closed)));
        m.shutdown().unwrap();
    }

    #[test]
    fn mock_inject() {
        let mut m = MockEngine::new(MockConfig::default());
        m.inject(HostEvent::Restarted { attempt: 1, resumed_step: 3, lost_steps: 2 });
        assert!(matches!(EngineClient::try_recv(&mut m), Some(HostEvent::State(ConnState::Ready))));
        assert!(matches!(
            EngineClient::try_recv(&mut m),
            Some(HostEvent::Restarted { attempt: 1, resumed_step: 3, lost_steps: 2 })
        ));
    }

    #[test]
    fn mock_is_object_safe() {
        let mut c: Box<dyn EngineClient> = Box::new(MockEngine::new(Default::default()));
        assert!(c.wait_ready(Duration::from_secs(1)).is_ok());
    }
}
