//! L-host book target: timed protocols, sweeps and export through real fake-engine processes.
use crate::support::*;
use bionet_host::export::{probes_from_csv, spikes_from_csv};
use bionet_host::sweep::{run_sweep, SweepAxis, SweepMode, SweepOptions, SweepResult, SweepSpec};
use bionet_host::testing::{expected_spikes_with_rates, sample_run_input};
use bionet_host::{
    run_headless, EngineClient, HostError, ProbeSpec, ProcessClient, ProtocolCursor, ProtocolStep, RunInput,
    RunOptions, RunResult,
};
use bionet_proto::Command;

fn rate_step(at: f64, target: &str, v: f64) -> ProtocolStep {
    ProtocolStep { at_ms: at, target: target.into(), name: "rate_hz".into(), value: v }
}

fn opts(steps: u64, chunk: u32, ck: u64) -> RunOptions {
    RunOptions { steps, chunk, checkpoint_every: ck, restart_wait: EVENT_WAIT }
}

fn launch_log(dir: &TestDir, launch: u32) -> Vec<String> {
    cmd_log(dir).into_iter().filter(|(l, _)| *l == launch).map(|(_, s)| s).collect()
}

/// Acceptance: a step change at 100 ms takes effect in step 1000 at dt 0.1, nothing applied early.
#[test]
fn protocol_step_change_at_100ms_dt_0_1() {
    let dir = TestDir::new("bpst");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    let mut input = sample_run_input(42);
    input.network.dt_ms = 0.1;
    input.protocol = vec![rate_step(0.0, "exc", 0.0), rate_step(100.0, "exc", 1e6)];
    input.probes = vec![ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0, 5] }];
    let r = run_headless(&mut c, &input, &opts(1500, 400, 1_000_000), &mut |_| {}).unwrap();
    c.shutdown().unwrap();
    assert_eq!(
        launch_log(&dir, 1).into_iter().filter(|s| s != "Shutdown").collect::<Vec<_>>(),
        [
            "Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "Probe", "SetParam", "Step 400",
            "Step 400", "Step 200", "SetParam", "Step 400", "Step 100"
        ]
    );
    assert_eq!(r.spikes, expected_spikes_with_rates(&input, 1500, 20.0));
    let exc = &r.spikes[0];
    assert!(exc.steps.iter().all(|&k| k >= 1001), "exc spike before step 1001");
    assert_eq!(exc.steps.first(), Some(&1001));
    assert_eq!(exc.steps.len(), 500 * 80);
    let tr = &r.probes[0];
    assert_eq!(tr.steps[999], 1000);
    assert_eq!(tr.values[999], vec![0.0, 0.0]);
    assert_eq!(tr.values[1000], vec![1e6, 1e6]);
    assert_eq!((r.restarts, r.replay_divergences), (0, 0));
}

/// A crash after a protocol step and before the next checkpoint: the restarted run equals a clean run.
#[test]
fn protocol_survives_crash_restart() {
    let dir = TestDir::new("bpcr");
    let mut input = sample_run_input(42);
    input.protocol = vec![rate_step(0.0, "exc", 0.0), rate_step(120.0, "exc", 1e6), rate_step(250.0, "exc", 10.0)];
    input.probes = vec![ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![1] }];
    let mut c = ProcessClient::start(fake_config("crash-on-step-once", &["--crash-at", "170"], &dir)).unwrap();
    let r = run_headless(&mut c, &input, &opts(300, 50, 100), &mut |_| {}).unwrap();
    c.shutdown().unwrap();
    assert_eq!(r.restarts, 1);
    assert_eq!(r.replay_divergences, 0);
    assert_eq!(r.spikes, expected_spikes_with_rates(&input, 300, 20.0));
    // the restore plan rebuilds the parameter log (stamp 0, stamp 120) and lands on the checkpoint at 100
    let l2 = launch_log(&dir, 2);
    assert_eq!(
        &l2[..9],
        [
            "Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "Probe", "SetParam", "Seek 120",
            "SetParam", "Seek 100"
        ]
    );
    // A Step the runner issued before it saw the restart may run first on the resumed engine (timing); then the
    // runner seeks back to the checkpoint, restores the parameter state there, re-steps to 120 and re-sends the
    // step change the branch dropped.
    let rest: Vec<&str> = l2[9..].iter().map(String::as_str).skip_while(|s| s.starts_with("Step")).take(5).collect();
    assert_eq!(rest, ["Seek 100", "SetParam", "Step 20", "SetParam", "Step 50"], "{l2:?}");
    let clean_dir = TestDir::new("bpcr2");
    let mut c2 = ProcessClient::start(fake_config("normal", &[], &clean_dir)).unwrap();
    let clean = run_headless(&mut c2, &input, &opts(300, 50, 100), &mut |_| {}).unwrap();
    c2.shutdown().unwrap();
    assert_eq!(clean.content_hash, r.content_hash);
    assert_eq!(clean.probes, r.probes);
}

fn drive(c: &mut dyn EngineClient, cursor: &mut ProtocolCursor, from: u64, to: u64) -> Vec<(u64, FrameSpikes)> {
    let mut cur = from;
    let mut frames = Vec::new();
    while cur < to {
        for cmd in cursor.due(cur) {
            c.send(cmd).unwrap();
        }
        let n = cursor.next_stamp().map_or(to - cur, |s| (s - cur).min(to - cur));
        c.request(Command::Step { steps: n as u32 }).unwrap();
        cur += n;
        frames.extend(drain_frames(c));
    }
    frames
}

/// Seek + cursor rewind replays the protocol exactly (the engine branches on the Step after a backward Seek).
#[test]
fn seek_with_cursor_rewind_reproduces_frames() {
    let dir = TestDir::new("bsrw");
    let mut c = ProcessClient::start(fake_config("normal", &[], &dir)).unwrap();
    load_and_build(&mut c);
    let mut cursor = ProtocolCursor::new(&[rate_step(30.0, "exc", 1e6), rate_step(60.0, "exc", 0.0)], 1.0);
    let a = drive(&mut c, &mut cursor, 0, 100);
    assert_eq!(a.len(), 100);
    let all: Vec<u32> = (0..80).collect();
    for (k, sp) in &a {
        let exc = sp.iter().find(|(p, _)| p == "exc").map(|(_, l)| l.clone()).unwrap_or_default();
        match *k {
            31..=60 => assert_eq!(exc, all, "frame {k}"),
            61.. => assert!(exc.is_empty(), "frame {k}"),
            _ => {}
        }
    }
    for seek in [20u64, 45] {
        c.request(Command::Seek { step: seek }).unwrap();
        drain_frames(&mut c);
        cursor.rewind(seek);
        let b = drive(&mut c, &mut cursor, seek, 100);
        assert_eq!(b, a[seek as usize..].to_vec(), "after seek {seek}");
    }
    c.shutdown().unwrap();
}

fn rate_sweep(input: RunInput) -> SweepSpec {
    SweepSpec {
        format: "bionet-sweep/1".into(),
        input,
        duration_ms: 100.0,
        axes: vec![SweepAxis { target: "exc".into(), param: "rate_hz".into(), values: vec![0.0, 50.0, 400.0, 1e6] }],
        mode: SweepMode::Grid,
        window_from_ms: 20.0,
    }
}

/// Parallel sweep over engine processes equals a sequential sweep over the in-process mock.
#[test]
fn sweep_parallel_processes_match_mock() {
    let dir = TestDir::new("bswp");
    let mut input = sample_run_input(9);
    input.probes = vec![ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0] }];
    let spec = rate_sweep(input);
    let factory = || -> Result<Box<dyn EngineClient>, HostError> {
        Ok(Box::new(ProcessClient::start(fake_config("normal", &[], &dir))?))
    };
    let mock = || -> Result<Box<dyn EngineClient>, HostError> {
        Ok(Box::new(bionet_host::MockEngine::new(bionet_host::MockConfig::default())))
    };
    let o = SweepOptions { run: RunOptions { chunk: 30, ..RunOptions::default() }, jobs: 2 };
    let par = run_sweep(&spec, &o, &factory, &|_, _| {}).unwrap();
    let seq = run_sweep(&spec, &SweepOptions { jobs: 1, ..o.clone() }, &mock, &|_, _| {}).unwrap();
    assert_eq!(par.failed_points(), 0, "{:?}", par.points.iter().map(|p| &p.error).collect::<Vec<_>>());
    for (p, q) in par.points.iter().zip(&seq.points) {
        assert_eq!(p.summary, q.summary);
        assert_eq!(p.result.as_ref().unwrap().engine, "fake");
    }
    let s = |i: usize| par.points[i].summary.as_ref().unwrap().pops[0].clone();
    assert_eq!(s(0).spikes, 0);
    // window steps 21..=100: every neuron in every step at 1e6 Hz (p clamps to 1)
    assert_eq!(s(3).spikes, 80 * 80);
    assert_eq!(s(3).isi_rate_hz, Some(1000.0));
    assert_eq!(s(3).first_spike_ms, Some(21.0));
    // at most 2 engine processes were started (each worker reuses its engine)
    assert!(launches(&dir) <= 2, "{}", launches(&dir));
}

fn cli(args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_bionet-cli")).args(args).output().unwrap()
}

#[test]
fn cli_sweep_and_export() {
    let dir = TestDir::new("bcli");
    let mut input = sample_run_input(4);
    input.probes = vec![ProbeSpec { pop: "inh".into(), state: "v".into(), neurons: vec![0, 2] }];
    input.protocol = vec![rate_step(50.0, "inh", 300.0)];
    let spec_path = dir.join("sweep.json");
    std::fs::write(&spec_path, serde_json::to_vec(&rate_sweep(input.clone())).unwrap()).unwrap();
    let (out, csv, res) = (dir.join("o.json"), dir.join("o.csv"), dir.join("res"));
    let o = cli(&[
        "sweep",
        spec_path.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--csv",
        csv.to_str().unwrap(),
        "--results-dir",
        res.to_str().unwrap(),
        "--jobs",
        "2",
        "--mock",
    ]);
    let stderr = String::from_utf8_lossy(&o.stderr);
    assert_eq!(o.status.code(), Some(0), "{stderr}");
    assert!(String::from_utf8_lossy(&o.stdout).starts_with("ok points=4 failed=0"));
    let sr: SweepResult = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(sr.points.len(), 4);
    assert!(sr.points.iter().all(|p| p.result.is_none() && p.summary.is_some()));
    let table = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(table.lines().count(), 5);
    assert!(table.starts_with("index,exc.rate_hz,error,exc.spikes,"));

    let point = res.join("point_0002.json");
    let r: RunResult = serde_json::from_slice(&std::fs::read(&point).unwrap()).unwrap();
    let mut expect_input = input.clone();
    expect_input.network.pops[0].params.push(("rate_hz".into(), 400.0));
    assert_eq!(r.spikes, expected_spikes_with_rates(&expect_input, 100, 20.0));
    let (sp, pr) = (dir.join("s.csv"), dir.join("p.csv"));
    let o = cli(&["export", point.to_str().unwrap(), "--spikes", sp.to_str().unwrap(), "--probes", pr.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let pops: Vec<(String, u32)> = r.spikes.iter().map(|p| (p.pop.clone(), p.size)).collect();
    assert_eq!(spikes_from_csv(&std::fs::read_to_string(&sp).unwrap(), &pops).unwrap(), r.spikes);
    assert_eq!(probes_from_csv(&std::fs::read_to_string(&pr).unwrap()).unwrap(), r.probes);

    // invalid sweep -> input error
    let bad = dir.join("bad.json");
    let mut bad_spec = rate_sweep(input);
    bad_spec.axes[0].target = "nope".into();
    std::fs::write(&bad, serde_json::to_vec(&bad_spec).unwrap()).unwrap();
    let o = cli(&["sweep", bad.to_str().unwrap(), "--out", out.to_str().unwrap(), "--mock"]);
    assert_eq!(o.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&o.stderr).contains("nope"));
}

/// `bionet-cli run` honours protocol and probes with a real engine process.
#[test]
fn cli_run_with_protocol_fake_engine() {
    let dir = TestDir::new("bcrp");
    let mut input = sample_run_input(42);
    input.protocol = vec![rate_step(40.0, "exc", 0.0), rate_step(80.0, "inh", 1e6)];
    input.probes = vec![ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0] }];
    let inp = dir.join("in.json");
    std::fs::write(&inp, serde_json::to_vec(&input).unwrap()).unwrap();
    let out = dir.join("r.json");
    let o = cli(&[
        "run",
        inp.to_str().unwrap(),
        "--steps",
        "120",
        "--out",
        out.to_str().unwrap(),
        "--chunk",
        "25",
        "--engine-program",
        fake_bin(),
        "--engine-arg",
        "normal",
    ]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    let r: RunResult = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(r.spikes, expected_spikes_with_rates(&input, 120, 20.0));
    assert_eq!(r.probes[0].values[39], vec![bionet_host::synth::synth_probe(40.0, 0)]);
    assert_eq!(r.probes[0].values[40], vec![0.0]);
}
