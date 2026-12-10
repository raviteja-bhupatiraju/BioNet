use crate::support::*;
use bionet_host::testing::minimal_component;
use bionet_host::{ConnState, EngineClient, HostError, HostEvent, ProcessClient};
use bionet_core::ir::Kind;
use bionet_proto::{Command, Event};

#[test]
fn crash_mid_step_restart_and_replay() {
    let dir = TestDir::new("cmsr");
    let mut c = ProcessClient::start(fake_config("crash-on-step-once", &[], &dir)).unwrap();
    load_and_build(&mut c);
    let r = c.request(Command::Step { steps: 100 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 100, .. })));
    c.send(Command::Checkpoint).unwrap();
    let e = c.request(Command::Step { steps: 100 }).unwrap_err();
    assert!(matches!(e, HostError::Crashed { status: Some(101), .. }), "{e:?}");
    let (evs, hit) = events_until(&mut c, EVENT_WAIT, |e| {
        matches!(e, HostEvent::Restarted { attempt: 1, resumed_step: 100, lost_steps: 50 })
    });
    assert!(hit, "no Restarted: {evs:?}");
    let lost = evs.iter().position(|e| matches!(e, HostEvent::EngineLost(HostError::Crashed { .. })));
    assert!(lost.is_some());
    assert_eq!(c.state(), ConnState::Ready);
    let l2: Vec<String> = cmd_log(&dir).into_iter().filter(|(l, _)| *l == 2).map(|(_, s)| s).collect();
    assert_eq!(l2, ["Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "Seek 100"]);
    let r = c.request(Command::Step { steps: 10 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 110, .. })), "{r:?}");
    let frames = drain_frames(&mut c);
    let steps: Vec<u64> = frames.iter().map(|f| f.0).collect();
    assert_eq!(steps, (101..=110).collect::<Vec<u64>>());
    for (s, sp) in frames {
        assert_eq!(sp, synth_frame(s));
    }
}

#[test]
fn crash_while_idle_detected() {
    let dir = TestDir::new("cwid");
    let mut c = ProcessClient::start(fake_config("idle-exit-once", &[], &dir)).unwrap();
    let (evs, hit) = events_until(&mut c, EVENT_WAIT, |e| {
        matches!(e, HostEvent::EngineLost(HostError::Crashed { status: Some(102), .. }))
    });
    assert!(hit, "{evs:?}");
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Restarted { attempt: 1, resumed_step: 0, .. }));
    assert!(ev.is_some());
    assert_eq!(launches(&dir), 2);
}

#[test]
fn commands_during_restart_are_deferred() {
    let dir = TestDir::new("cdrd");
    let mut c = ProcessClient::start(fake_config("crash-on-step-once", &[], &dir)).unwrap();
    load_and_build(&mut c);
    c.request(Command::Step { steps: 100 }).unwrap();
    c.send(Command::Checkpoint).unwrap();
    let e = c.request(Command::Step { steps: 100 }).unwrap_err();
    assert!(matches!(e, HostError::Crashed { .. }));
    let r = c.request(Command::Step { steps: 1 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 101, .. })), "{r:?}");
}

#[test]
fn restart_limit() {
    let dir = TestDir::new("rl");
    let mut cfg = fake_config("always-crash", &[], &dir);
    cfg.restart.max_restarts = 2;
    let mut c = ProcessClient::start(cfg).unwrap();
    for _ in 0..3 {
        let e = c.request(Command::LoadComponent(minimal_component("test.lif", Kind::Neuron))).unwrap_err();
        assert!(matches!(e, HostError::Crashed { status: Some(101), .. }), "{e:?}");
    }
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Failed(HostError::RestartLimit { restarts: 2, .. })));
    assert!(ev.is_some());
    assert_eq!(c.state(), ConnState::Failed);
    let e = c.request(Command::Pause).unwrap_err();
    assert!(matches!(e, HostError::RestartLimit { .. }), "{e:?}");
    assert_eq!(launches(&dir), 3);
}

#[test]
fn unattributed_error_during_replay_is_warning() {
    let dir = TestDir::new("uedr");
    let mut c = ProcessClient::start(fake_config("crash-on-step-once", &[], &dir)).unwrap();
    load_and_build(&mut c);
    c.send(Command::SetParam { pop: "nope".into(), name: "x".into(), value: 1.0 }).unwrap();
    let r = c.request(Command::Step { steps: 100 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 100, .. })), "{r:?}");
    c.send(Command::Checkpoint).unwrap();
    let e = c.request(Command::Step { steps: 100 }).unwrap_err();
    assert!(matches!(e, HostError::Crashed { .. }), "{e:?}");
    let (evs, hit) = events_until(&mut c, EVENT_WAIT, |e| {
        matches!(e, HostEvent::Restarted { attempt: 1, resumed_step: 100, .. })
    });
    assert!(hit, "{evs:?}");
    let lost = evs.iter().position(|e| matches!(e, HostEvent::EngineLost(_))).expect("EngineLost");
    let warn = evs.iter().position(|e| matches!(e, HostEvent::Warning(w) if w.contains("unknown_pop"))).expect("warning");
    assert!(lost < warn);
    assert_eq!(launches(&dir), 2);
    let l2: Vec<String> = cmd_log(&dir).into_iter().filter(|(l, _)| *l == 2).map(|(_, s)| s).collect();
    assert_eq!(l2, ["Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "SetParam", "Seek 100"]);
}
