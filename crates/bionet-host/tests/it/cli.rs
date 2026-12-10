use crate::support::*;
use bionet_host::testing::{expected_spikes, sample_run_input};
use bionet_host::RunResult;
use std::path::Path;
use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bionet-cli")).args(args).output().unwrap()
}

fn write_input(dir: &TestDir) -> String {
    let p = dir.join("in.json");
    std::fs::write(&p, serde_json::to_vec(&sample_run_input(42)).unwrap()).unwrap();
    p.to_string_lossy().into_owned()
}

fn read_result(p: &Path) -> RunResult {
    serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
}

fn s(o: &Output) -> (String, String) {
    (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

fn fake_run(dir: &TestDir, out: &str, scenario_args: &[&str], extra: &[&str]) -> Output {
    let input = write_input(dir);
    let outp = dir.join(out).to_string_lossy().into_owned();
    let mut a: Vec<&str> = vec!["run", &input, "--steps", "300", "--out", &outp, "--engine-program", fake_bin()];
    for x in scenario_args {
        a.push("--engine-arg");
        a.push(x);
    }
    a.extend_from_slice(extra);
    cli(&a)
}

#[test]
fn cli_mock_run() {
    let dir = TestDir::new("cm");
    let input = write_input(&dir);
    let out = dir.join("r.json");
    let o = cli(&["run", &input, "--steps", "300", "--out", out.to_str().unwrap(), "--mock"]);
    let (so, se) = s(&o);
    assert_eq!(o.status.code(), Some(0), "{se}");
    assert!(so.starts_with("ok steps=300"), "{so}");
    let r = read_result(&out);
    assert_eq!(r.engine, "mock");
    assert_eq!((r.protocol, r.steps, r.seed, r.dt_ms), (1, 300, 42, 1.0));
    let inp = sample_run_input(42);
    assert_eq!(r.spikes, expected_spikes(&inp, 300, 20.0));
    assert_eq!(r.input_hash, inp.input_hash());
}

#[test]
fn cli_fake_deterministic() {
    let dir = TestDir::new("cfd");
    let a = fake_run(&dir, "a.json", &["normal"], &["--chunk", "50"]);
    let b = fake_run(&dir, "b.json", &["normal"], &["--chunk", "50"]);
    assert_eq!(a.status.code(), Some(0), "{}", s(&a).1);
    assert_eq!(b.status.code(), Some(0), "{}", s(&b).1);
    assert_eq!(std::fs::read(dir.join("a.json")).unwrap(), std::fs::read(dir.join("b.json")).unwrap());
}

#[test]
fn cli_fake_equals_mock_hash() {
    let dir = TestDir::new("cfem");
    let f = fake_run(&dir, "f.json", &["normal"], &["--chunk", "50"]);
    assert_eq!(f.status.code(), Some(0), "{}", s(&f).1);
    let input = write_input(&dir);
    let mo = dir.join("m.json");
    let m = cli(&["run", &input, "--steps", "300", "--out", mo.to_str().unwrap(), "--mock"]);
    assert_eq!(m.status.code(), Some(0));
    let (rf, rm) = (read_result(&dir.join("f.json")), read_result(&mo));
    assert_eq!(rf.content_hash, rm.content_hash);
    assert_eq!(rf.engine, "fake");
    assert_eq!(rm.engine, "mock");
}

#[test]
fn cli_survives_crash() {
    let dir = TestDir::new("csc");
    let sd = dir.join("state");
    std::fs::create_dir_all(&sd).unwrap();
    let sds = sd.to_string_lossy().into_owned();
    let base = fake_run(&dir, "base.json", &["normal"], &["--chunk", "50", "--checkpoint-every", "100"]);
    assert_eq!(base.status.code(), Some(0));
    let o = fake_run(
        &dir,
        "crash.json",
        &["crash-on-step-once", "--state-dir", &sds],
        &["--chunk", "50", "--checkpoint-every", "100"],
    );
    let (_, se) = s(&o);
    assert_eq!(o.status.code(), Some(0), "{se}");
    let (rc, rb) = (read_result(&dir.join("crash.json")), read_result(&dir.join("base.json")));
    assert_eq!(rc.restarts, 1);
    assert_eq!(rc.replay_divergences, 0);
    assert_eq!(rc.content_hash, rb.content_hash);
    assert!(se.contains("engine restarted"), "{se}");
}

#[test]
fn cli_version_mismatch() {
    let dir = TestDir::new("cvm");
    let o = fake_run(&dir, "r.json", &["version-mismatch"], &[]);
    let (_, se) = s(&o);
    assert_eq!(o.status.code(), Some(4), "{se}");
    assert!(se.contains("protocol"), "{se}");
    assert!(!dir.join("r.json").exists());
    assert!(!dir.join("r.json.tmp").exists());
}

#[test]
fn cli_usage_and_input_errors() {
    let o = cli(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(s(&o).1.contains("USAGE"));
    let dir = TestDir::new("cue");
    let out = dir.join("r.json");
    let o = cli(&["run", dir.join("missing.json").to_str().unwrap(), "--steps", "1", "--out", out.to_str().unwrap(), "--mock"]);
    assert_eq!(o.status.code(), Some(3));
    let bad = dir.join("bad.json");
    std::fs::write(&bad, "{}").unwrap();
    let o = cli(&["run", bad.to_str().unwrap(), "--steps", "1", "--out", out.to_str().unwrap(), "--mock"]);
    assert_eq!(o.status.code(), Some(3));
}

#[test]
fn cli_engine_error() {
    let dir = TestDir::new("cee");
    let o = fake_run(&dir, "r.json", &["error-on-build"], &[]);
    let (_, se) = s(&o);
    assert_eq!(o.status.code(), Some(5), "{se}");
    assert!(se.contains("build_failed"), "{se}");
}

#[test]
fn cli_restart_limit() {
    let dir = TestDir::new("crl");
    let o = fake_run(&dir, "r.json", &["always-crash"], &["--max-restarts", "1"]);
    let (_, se) = s(&o);
    assert_eq!(o.status.code(), Some(5), "{se}");
    assert!(se.contains("restart"), "{se}");
}

#[test]
fn cli_no_partial_output() {
    let dir = TestDir::new("cnpo");
    let o = fake_run(&dir, "r.json", &["version-mismatch"], &[]);
    assert_eq!(o.status.code(), Some(4));
    assert!(!dir.join("r.json").exists());
    assert!(!dir.join("r.json.tmp").exists());
}

#[test]
fn cli_codegen_flag_passed() {
    let dir = TestDir::new("ccfp");
    let sd = dir.join("state");
    std::fs::create_dir_all(&sd).unwrap();
    let sds = sd.to_string_lossy().into_owned();
    let o = fake_run(
        &dir,
        "r.json",
        &["normal", "--state-dir", &sds],
        &["--codegen", "/opt/cg/bionet-codegen-julia", "--steps", "10"],
    );
    assert_eq!(o.status.code(), Some(0), "{}", s(&o).1);
    assert_eq!(std::fs::read_to_string(sd.join("codegen_env")).unwrap(), "/opt/cg/bionet-codegen-julia");
}

#[test]
fn cli_codegen_default_discovery() {
    let dir = TestDir::new("ccdd");
    let sd = dir.join("state");
    std::fs::create_dir_all(&sd).unwrap();
    let sds = sd.to_string_lossy().into_owned();
    let o = fake_run(&dir, "r.json", &["normal", "--state-dir", &sds], &["--steps", "10"]);
    assert_eq!(o.status.code(), Some(0), "{}", s(&o).1);
    let want = bionet_host::config::resolve_codegen(
        std::env::var("BIONET_CODEGEN_JULIA").ok().as_deref(),
        Some(Path::new(env!("CARGO_BIN_EXE_bionet-cli"))),
    )
    .map(|p| p.to_string_lossy().into_owned())
    .unwrap_or_default();
    assert_eq!(std::fs::read_to_string(sd.join("codegen_env")).unwrap(), want);
}
