use crate::support::*;
use bionet_host::{EngineClient, HostError, HostEvent, LogStream, ProcessClient, ReadyInfo};
use std::time::{Duration, Instant};

fn start_err(cfg: bionet_host::HostConfig) -> HostError {
    match ProcessClient::start(cfg) {
        Ok(_) => panic!("expected startup failure"),
        Err(e) => e,
    }
}

#[test]
fn happy_path_handshake() {
    let dir = TestDir::new("happy");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    assert_eq!(c.engine_info(), Some(ReadyInfo { protocol: 1, engine: "fake".into(), engine_version: "0.0.1".into() }));
    assert!(is_ready(&c));
    let ev = wait_for(&mut c, EVENT_WAIT, |e| {
        matches!(e, HostEvent::Log { stream: LogStream::Stdout, line } if line == "fake engine starting")
    });
    assert!(ev.is_some());
    assert!(c.child_pid().is_some());
}

#[test]
fn program_not_found() {
    let dir = TestDir::new("nf");
    let mut cfg = fake_config("normal", &[], &dir);
    cfg.engine.program = "/nonexistent/bionet-engine-xyz".into();
    let t = Instant::now();
    let e = start_err(cfg);
    assert!(matches!(e, HostError::Spawn { ref program, .. } if program == "/nonexistent/bionet-engine-xyz"), "{e:?}");
    assert!(t.elapsed() < Duration::from_secs(10));
}

#[test]
fn startup_timeout() {
    let dir = TestDir::new("st");
    let mut cfg = fake_config("no-listen", &[], &dir);
    cfg.startup_timeout = Duration::from_secs(1);
    let t = Instant::now();
    let e = start_err(cfg);
    let el = t.elapsed();
    assert!(matches!(e, HostError::StartupTimeout { .. }), "{e:?}");
    assert!(el >= Duration::from_secs(1) && el < Duration::from_secs(15), "{el:?}");
    assert_eq!(launches(&dir), 1);
}

#[test]
fn exit_before_listen() {
    let dir = TestDir::new("ebl");
    match start_err(fake_config("exit-before-listen", &[], &dir)) {
        HostError::EngineExitedEarly { status, log_tail } => {
            assert_eq!(status, Some(3));
            assert!(log_tail.iter().any(|l| l.contains("boom")), "{log_tail:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn malformed_listen() {
    let dir = TestDir::new("ml");
    let t = Instant::now();
    match start_err(fake_config("malformed-listen", &[], &dir)) {
        HostError::StartupFailed { message, .. } => assert!(message.contains("LISTENING"), "{message}"),
        other => panic!("{other:?}"),
    }
    assert!(t.elapsed() < Duration::from_secs(15));
}

#[test]
fn version_mismatch() {
    let dir = TestDir::new("vm");
    let e = start_err(fake_config("version-mismatch", &[], &dir));
    assert!(matches!(e, HostError::VersionMismatch { host: 1, engine: 999, .. }), "{e:?}");
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(launches(&dir), 1);
}

#[test]
fn garbage_on_hello() {
    let dir = TestDir::new("gh");
    let e = start_err(fake_config("garbage-on-hello", &[], &dir));
    assert!(matches!(e, HostError::Handshake { .. }), "{e:?}");
    assert_eq!(launches(&dir), 1);
}
