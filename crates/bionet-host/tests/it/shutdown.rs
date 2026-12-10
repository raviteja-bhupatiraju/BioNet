use crate::support::*;
use bionet_host::{ConnState, EngineClient, HostError, ProcessClient};
use bionet_proto::Command;
use std::time::{Duration, Instant};

#[test]
fn clean_shutdown() {
    let dir = TestDir::new("cs");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let pid = c.child_pid().unwrap();
    let t = Instant::now();
    c.shutdown().unwrap();
    assert!(t.elapsed() < Duration::from_secs(8), "{:?}", t.elapsed());
    assert_eq!(c.state(), ConnState::Stopped);
    assert_eq!(cmd_log(&dir).last().cloned(), Some((1, "Shutdown".to_string())));
    #[cfg(target_os = "linux")]
    assert!(wait_pid_gone(pid, Duration::from_secs(10)));
    let _ = pid;
    assert!(matches!(c.send(Command::Pause), Err(HostError::Closed)));
    c.shutdown().unwrap();
}

#[test]
fn shutdown_kill_if_ignored() {
    let dir = TestDir::new("ski");
    let mut cfg = fake_config("ignore-shutdown", &[], &dir);
    cfg.shutdown_grace = Duration::from_millis(500);
    let mut c = ProcessClient::start(cfg).unwrap();
    let pid = c.child_pid().unwrap();
    let t = Instant::now();
    c.shutdown().unwrap();
    let el = t.elapsed();
    assert!(el >= Duration::from_millis(500) && el < Duration::from_secs(8), "{el:?}");
    #[cfg(target_os = "linux")]
    assert!(wait_pid_gone(pid, Duration::from_secs(10)));
    let _ = pid;
}

#[test]
fn drop_kills_child() {
    let dir = TestDir::new("dkc");
    let c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let pid = c.child_pid().unwrap();
    drop(c);
    #[cfg(target_os = "linux")]
    assert!(wait_pid_gone(pid, Duration::from_secs(10)));
    let _ = pid;
}
