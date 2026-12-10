use crate::support::*;
use bionet_host::testing::{minimal_component, sample_run_input};
use bionet_host::{EngineClient, HostError, HostEvent, ProcessClient};
use bionet_core::ir::Kind;
use bionet_proto::{Command, Event};
use std::time::Duration;

#[test]
fn load_build_step() {
    let dir = TestDir::new("lbs");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let input = sample_run_input(42);
    let r = c.request(Command::LoadComponent(input.components[0].clone())).unwrap();
    assert!(matches!(r, Some(Event::ComponentLoaded { ref id, .. }) if id == "test.lif"));
    let r = c.request(Command::LoadComponent(input.components[1].clone())).unwrap();
    assert!(matches!(r, Some(Event::ComponentLoaded { ref id, .. }) if id == "test.syn"));
    let r = c.request(Command::Build(input.network.clone())).unwrap();
    assert!(matches!(r, Some(Event::Built { neurons: 100, synapses: 160, .. })), "{r:?}");
    let r = c.request(Command::Step { steps: 20 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 20, .. })));
    let frames = drain_frames(&mut c);
    let steps: Vec<u64> = frames.iter().map(|f| f.0).collect();
    assert_eq!(steps, (1..=20).collect::<Vec<u64>>());
    for (step, spikes) in frames {
        assert_eq!(spikes, synth_frame(step));
    }
}

#[test]
fn engine_error_not_fatal() {
    let dir = TestDir::new("een");
    let mut c = ProcessClient::start(fake_config("error-on-build", &[], &dir)).unwrap();
    let input = sample_run_input(42);
    for comp in &input.components {
        c.request(Command::LoadComponent(comp.clone())).unwrap();
    }
    let e = c.request(Command::Build(input.network.clone())).unwrap_err();
    assert!(matches!(e, HostError::EngineError { ref code, .. } if code == "build_failed"), "{e:?}");
    assert!(is_ready(&c));
    let evs = collect_for(&mut c, Duration::from_millis(500));
    assert!(evs.iter().any(|e| matches!(e, HostEvent::Engine(Event::Error { .. }))));
    assert!(!evs.iter().any(|e| matches!(e, HostEvent::EngineLost(_) | HostEvent::Restarted { .. })));
    assert!(c.request(Command::LoadComponent(minimal_component("x", Kind::Neuron))).is_ok());
}

#[test]
fn invalid_command_rejected() {
    let dir = TestDir::new("icr");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let e = c.request(Command::Step { steps: 0 }).unwrap_err();
    assert!(matches!(e, HostError::InvalidCommand { .. }));
    assert!(matches!(c.send(Command::Hello { protocol: 1 }), Err(HostError::InvalidCommand { .. })));
    c.shutdown().unwrap();
    assert!(!cmd_log(&dir).iter().any(|(_, l)| l.starts_with("Step")));
}

#[test]
fn fire_and_forget_returns_none() {
    let dir = TestDir::new("ffn");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    load_and_build(&mut c);
    assert!(c.request(Command::Checkpoint).unwrap().is_none());
    let r = c.request(Command::Probe { pop: "exc".into(), state: "v".into(), neurons: vec![0] }).unwrap();
    assert!(r.is_none());
    match c.request(Command::Step { steps: 1 }).unwrap() {
        Some(Event::Frame { probes, .. }) => {
            assert_eq!(probes.len(), 1);
            assert_eq!(probes[0].0, "exc.v");
            assert_eq!(probes[0].1.len(), 1);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn step_error_attributed() {
    let dir = TestDir::new("sea");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let input = sample_run_input(42);
    for comp in &input.components {
        c.request(Command::LoadComponent(comp.clone())).unwrap();
    }
    let e = c.request(Command::Step { steps: 5 }).unwrap_err();
    assert!(matches!(e, HostError::EngineError { ref code, .. } if code == "not_built"), "{e:?}");
    assert!(is_ready(&c));
}

#[test]
fn unattributed_error_forwarded() {
    let dir = TestDir::new("uef");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    load_and_build(&mut c);
    while c.try_recv().is_some() {}
    c.send(Command::SetParam { pop: "nope".into(), name: "x".into(), value: 1.0 }).unwrap();
    let r = c.request(Command::Step { steps: 5 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 5, .. })), "{r:?}");
    let mut evs = Vec::new();
    while let Some(e) = c.try_recv() {
        evs.push(e);
    }
    let err_at = evs
        .iter()
        .position(|e| matches!(e, HostEvent::Engine(Event::Error { code, .. }) if code == "unknown_pop"))
        .expect("unknown_pop error in stream");
    let frame1 = evs.iter().position(|e| matches!(e, HostEvent::Engine(Event::Frame { step: 1, .. }))).unwrap();
    assert!(err_at < frame1);
    let rest = collect_for(&mut c, Duration::from_millis(300));
    assert!(!rest.iter().any(|e| matches!(e, HostEvent::EngineLost(_))));
}

#[test]
fn step_while_running_resolves_on_stats() {
    let dir = TestDir::new("swr");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    load_and_build(&mut c);
    c.send(Command::Run { speed: 0.0 }).unwrap();
    assert!(wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Engine(Event::Frame { step, .. }) if *step >= 30)).is_some());
    let r = c.request(Command::Step { steps: 5 }).unwrap();
    let Some(Event::Frame { step: k, .. }) = r else { panic!("{r:?}") };
    assert!(k >= 35, "{k}");
    let mut evs = Vec::new();
    while let Some(e) = c.try_recv() {
        evs.push(e);
    }
    let last_frame = evs.iter().rposition(|e| matches!(e, HostEvent::Engine(Event::Frame { .. }))).unwrap();
    assert!(matches!(&evs[last_frame], HostEvent::Engine(Event::Frame { step, .. }) if *step == k));
    assert!(evs[last_frame + 1..].iter().any(|e| matches!(e, HostEvent::Engine(Event::Stats { .. }))));
    let rest = collect_for(&mut c, Duration::from_millis(300));
    assert!(!rest.iter().any(|e| matches!(e, HostEvent::Engine(Event::Frame { .. }))));
}

#[test]
fn pause_does_not_cut_step() {
    let dir = TestDir::new("pdcs");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    load_and_build(&mut c);
    while c.try_recv().is_some() {}
    c.send(Command::Step { steps: 200 }).unwrap();
    c.send(Command::Pause).unwrap();
    let r = c.request(Command::Step { steps: 10 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 210, .. })), "{r:?}");
    let frames = drain_frames(&mut c);
    let steps: Vec<u64> = frames.iter().map(|f| f.0).collect();
    assert_eq!(steps, (1..=210).collect::<Vec<u64>>());
}
