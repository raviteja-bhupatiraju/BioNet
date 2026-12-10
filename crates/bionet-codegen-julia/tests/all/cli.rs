use crate::fixtures::{izh, lif};
use bionet_codegen_julia::{generate, GenOpts, GeneratedModule};
use bionet_core::ir::Solver;
use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], stdin: &str) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bionet-codegen-julia"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn");
    // The CLI may reject bad input and exit before it has read all of stdin; that is a BrokenPipe here, not a
    // failure (it made this helper flaky under load). Any other write error is still a failure.
    if let Err(e) = child.stdin.take().unwrap().write_all(stdin.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "writing stdin: {e}");
    }
    let out = child.wait_with_output().unwrap();
    (out.status.code().unwrap_or(-1), String::from_utf8(out.stdout).unwrap())
}

fn err_code(stdout: &str) -> String {
    let j: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
    j["error"]["code"].as_str().unwrap().to_string()
}

#[test]
fn cli_ok() {
    let (code, out) = run(&[], &serde_json::to_string(&lif()).unwrap());
    assert_eq!(code, 0);
    assert!(out.ends_with('\n') && out.trim_end().lines().count() == 1);
    let gm: GeneratedModule = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(gm, generate(&lif(), &GenOpts::default()).unwrap());
}

#[test]
fn cli_solver_and_override() {
    let (code, out) = run(&["--solver", "euler", "--override", "c_m=300"], &serde_json::to_string(&lif()).unwrap());
    assert_eq!(code, 0);
    let gm: GeneratedModule = serde_json::from_str(out.trim()).unwrap();
    let want = generate(&lif(), &GenOpts { solver_override: Some(Solver::Euler), param_overrides: vec![("c_m".into(), 300.0)] }).unwrap();
    assert_eq!(gm, want);
}

#[test]
fn cli_codegen_error() {
    let (code, out) = run(&["--solver", "exact_linear"], &serde_json::to_string(&izh()).unwrap());
    assert_eq!(code, 1);
    assert_eq!(err_code(&out), "NotExactLinear");
}

#[test]
fn cli_bad_input() {
    let (code, out) = run(&[], "not json");
    assert_eq!(code, 3);
    assert_eq!(err_code(&out), "BadInput");
    let (code, out) = run(&["--solver", "bogus"], &serde_json::to_string(&lif()).unwrap());
    assert_eq!(code, 3);
    assert_eq!(err_code(&out), "BadInput");
}
