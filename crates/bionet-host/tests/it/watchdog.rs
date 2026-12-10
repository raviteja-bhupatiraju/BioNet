use crate::support::*;
use bionet_host::{ConnState, EngineClient, HostError, HostEvent, ProcessClient};
use bionet_proto::{Command, Event};
use std::time::{Duration, Instant};

#[test]
fn hang_on_step() {
    let dir = TestDir::new("hos");
    let mut cfg = fake_config("hang-on-step-once", &[], &dir);
    cfg.step_base_timeout = Duration::from_secs(1);
    let mut c = ProcessClient::start(cfg).unwrap();
    let pid1 = c.child_pid().unwrap();
    load_and_build(&mut c);
    let t = Instant::now();
    let e = c.request(Command::Step { steps: 10 }).unwrap_err();
    let el = t.elapsed();
    assert!(matches!(e, HostError::Timeout { ref command, .. } if command == "Step"), "{e:?}");
    assert!(el >= Duration::from_secs(1) && el < Duration::from_secs(9), "{el:?}");
    #[cfg(target_os = "linux")]
    assert!(wait_pid_gone(pid1, Duration::from_secs(10)));
    let _ = pid1;
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Restarted { attempt: 1, resumed_step: 0, .. }));
    assert!(ev.is_some());
    let r = c.request(Command::Step { steps: 10 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 10, .. })));
}

#[test]
fn heartbeat_during_run() {
    let dir = TestDir::new("hdr");
    let mut cfg = fake_config("hang-during-run-once", &[], &dir);
    cfg.heartbeat_timeout = Duration::from_secs(1); // under test; waits below are generous
    let mut c = ProcessClient::start(cfg).unwrap();
    load_and_build(&mut c);
    c.send(Command::Run { speed: 0.0 }).unwrap();
    let ev = wait_for(&mut c, EVENT_WAIT, |e| {
        matches!(e, HostEvent::EngineLost(HostError::Timeout { command, .. }) if command == "heartbeat")
    });
    assert!(ev.is_some());
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Restarted { attempt: 1, .. }));
    assert!(ev.is_some());
    assert_eq!(c.state(), ConnState::Ready);
    let evs = collect_for(&mut c, Duration::from_millis(300));
    assert!(!evs.iter().any(|e| matches!(e, HostEvent::Engine(Event::Frame { .. }))));
}

#[test]
fn normal_run_keeps_alive() {
    let dir = TestDir::new("nrka");
    let mut cfg = fake_config("normal", &[], &dir);
    cfg.heartbeat_timeout = Duration::from_secs(1); // under test
    let mut c = ProcessClient::start(cfg).unwrap();
    load_and_build(&mut c);
    c.send(Command::Run { speed: 0.0 }).unwrap();
    let evs = collect_for(&mut c, Duration::from_millis(2500));
    assert!(!evs.iter().any(|e| matches!(e, HostEvent::EngineLost(_))), "{evs:?}");
    // frame count is load dependent: wait for it instead of asserting it within a fixed window
    let mut frames = evs.iter().filter(|e| matches!(e, HostEvent::Engine(Event::Frame { .. }))).count();
    let (more, _) = events_until(&mut c, EVENT_WAIT, |e| {
        if matches!(e, HostEvent::Engine(Event::Frame { .. })) {
            frames += 1;
        }
        frames >= 50
    });
    assert!(frames >= 50 && !more.iter().any(|e| matches!(e, HostEvent::EngineLost(_))), "{frames}");
    c.send(Command::Pause).unwrap();
}
