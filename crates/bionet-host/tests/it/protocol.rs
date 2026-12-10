use crate::support::*;
use bionet_host::{EngineClient, HostError, HostEvent, ProcessClient};
use bionet_proto::{Command, Event};
use std::time::Duration;

#[test]
fn bad_json_tolerated() {
    let dir = TestDir::new("bjt");
    let mut c = ProcessClient::start(fake_config("bad-json-once", &["--bad-lines", "1"], &dir)).unwrap();
    load_and_build(&mut c);
    let r = c.request(Command::Step { steps: 5 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 5, .. })));
    let evs = collect_for(&mut c, Duration::from_millis(300));
    let warns = evs.iter().filter(|e| matches!(e, HostEvent::Warning(w) if w.contains("unparsable"))).count();
    assert_eq!(warns, 1);
    assert!(!evs.iter().any(|e| matches!(e, HostEvent::Restarted { .. })));
}

#[test]
fn bad_json_exceeds_limit() {
    let dir = TestDir::new("bjel");
    let mut c = ProcessClient::start(fake_config("bad-json-once", &["--bad-lines", "4"], &dir)).unwrap();
    load_and_build(&mut c);
    let e = c.request(Command::Step { steps: 5 }).unwrap_err();
    assert!(matches!(e, HostError::Protocol { .. }), "{e:?}");
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Restarted { attempt: 1, .. }));
    assert!(ev.is_some());
    let r = c.request(Command::Step { steps: 5 }).unwrap();
    assert!(matches!(r, Some(Event::Frame { step: 5, .. })));
}

#[test]
fn huge_line() {
    let dir = TestDir::new("hl");
    let mut cfg = fake_config("huge-line-once", &[], &dir);
    cfg.max_line_bytes = 4096;
    let mut c = ProcessClient::start(cfg).unwrap();
    load_and_build(&mut c);
    match c.request(Command::Step { steps: 5 }).unwrap_err() {
        HostError::Protocol { message } => assert!(message.contains("too long"), "{message}"),
        other => panic!("{other:?}"),
    }
    let ev = wait_for(&mut c, EVENT_WAIT, |e| matches!(e, HostEvent::Restarted { .. }));
    assert!(ev.is_some());
}
