#![allow(dead_code)]
use bionet_host::testing::sample_run_input;
use bionet_host::{ConnState, EngineCommand, EngineClient, HostConfig, HostEvent, RestartPolicy};
use bionet_proto::{Command, Event};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub fn fake_bin() -> &'static str {
    env!("CARGO_BIN_EXE_bionet-fake-engine")
}

pub struct TestDir(pub PathBuf);

impl TestDir {
    pub fn new(name: &str) -> TestDir {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let p = std::env::temp_dir().join(format!("bionet-host-it-{}-{}-{}", name, std::process::id(), nanos));
        std::fs::create_dir_all(&p).unwrap();
        TestDir(p)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
    pub fn join(&self, f: &str) -> PathBuf {
        self.0.join(f)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub fn fake_config(scenario: &str, extra: &[&str], dir: &TestDir) -> HostConfig {
    let mut args = vec![scenario.to_string(), "--state-dir".to_string(), dir.path().to_string_lossy().into_owned()];
    args.extend(extra.iter().map(|s| s.to_string()));
    let mut c = HostConfig::new(EngineCommand { program: fake_bin().to_string(), args, cwd: None, env: Vec::new() });
    c.startup_timeout = Duration::from_secs(30);
    c.connect_timeout = Duration::from_secs(10);
    c.handshake_timeout = Duration::from_secs(10);
    c.load_component_timeout = Duration::from_secs(10);
    c.build_timeout = Duration::from_secs(10);
    c.step_base_timeout = Duration::from_secs(10);
    c.per_step_timeout = Duration::from_millis(1);
    c.heartbeat_timeout = Duration::from_secs(10);
    c.write_timeout = Duration::from_secs(5);
    c.shutdown_grace = Duration::from_secs(10);
    c.max_bad_lines = 3;
    c.restart = RestartPolicy {
        max_restarts: 3,
        window: Duration::from_secs(60),
        backoff: vec![Duration::ZERO, Duration::from_millis(100), Duration::from_millis(100)],
    };
    c
}

pub fn cmd_log(dir: &TestDir) -> Vec<(u32, String)> {
    let text = std::fs::read_to_string(dir.join("cmds.log")).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let (a, b) = l.split_once(' ')?;
            Some((a.parse().ok()?, b.to_string()))
        })
        .collect()
}

pub fn launches(dir: &TestDir) -> u32 {
    std::fs::read_to_string(dir.join("launches")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

/// Generous wait for events that must happen eventually; keep far above any realistic load stall.
pub const EVENT_WAIT: Duration = Duration::from_secs(30);

/// Drain via recv_timeout(50 ms) until `pred` matches or the timeout expires.
pub fn wait_for(c: &mut dyn EngineClient, timeout: Duration, mut pred: impl FnMut(&HostEvent) -> bool) -> Option<HostEvent> {
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        if let Some(ev) = c.recv_timeout(Duration::from_millis(50)) {
            if pred(&ev) {
                return Some(ev);
            }
        }
    }
    None
}

/// Like wait_for but returns every event seen up to and including the match.
pub fn events_until(
    c: &mut dyn EngineClient,
    timeout: Duration,
    mut pred: impl FnMut(&HostEvent) -> bool,
) -> (Vec<HostEvent>, bool) {
    let end = Instant::now() + timeout;
    let mut seen = Vec::new();
    while Instant::now() < end {
        if let Some(ev) = c.recv_timeout(Duration::from_millis(50)) {
            let hit = pred(&ev);
            seen.push(ev);
            if hit {
                return (seen, true);
            }
        }
    }
    (seen, false)
}

/// Collect all events arriving within `dur`.
pub fn collect_for(c: &mut dyn EngineClient, dur: Duration) -> Vec<HostEvent> {
    let end = Instant::now() + dur;
    let mut v = Vec::new();
    while Instant::now() < end {
        if let Some(ev) = c.recv_timeout(Duration::from_millis(50)) {
            v.push(ev);
        }
    }
    v
}

/// Frames currently queued (non-blocking), as (step, spikes).
pub type FrameSpikes = Vec<(String, Vec<u32>)>;

pub fn drain_frames(c: &mut dyn EngineClient) -> Vec<(u64, FrameSpikes)> {
    let mut v = Vec::new();
    while let Some(ev) = c.try_recv() {
        if let HostEvent::Engine(Event::Frame { step, spikes, .. }) = ev {
            v.push((step, spikes));
        }
    }
    v
}

/// Synthetic spikes the fake engine must produce for the sample network (seed 42) at `step`.
pub fn synth_frame(step: u64) -> Vec<(String, Vec<u32>)> {
    let input = sample_run_input(42);
    let mut v = Vec::new();
    for (j, p) in input.network.pops.iter().enumerate() {
        let l = bionet_host::synth::synth_spikes(42, j as u32, p.size, step, bionet_host::synth::SYNTH_RATE_HZ, 1.0);
        if !l.is_empty() {
            v.push((p.id.clone(), l));
        }
    }
    v
}

#[cfg(target_os = "linux")]
pub fn pid_alive(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/status")) {
        Ok(s) => !s.lines().any(|l| l.starts_with("State:") && l.contains('Z')),
        Err(_) => false,
    }
}

#[cfg(target_os = "linux")]
pub fn wait_pid_gone(pid: u32, timeout: Duration) -> bool {
    let end = Instant::now() + timeout;
    while Instant::now() < end {
        if !pid_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    !pid_alive(pid)
}

pub fn load_and_build(c: &mut dyn EngineClient) {
    let input = sample_run_input(42);
    for comp in input.components {
        c.request(Command::LoadComponent(comp)).unwrap();
    }
    c.request(Command::Build(input.network)).unwrap();
}

pub fn is_ready(c: &dyn EngineClient) -> bool {
    c.state() == ConnState::Ready
}
