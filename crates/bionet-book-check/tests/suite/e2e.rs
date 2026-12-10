//! A whole book example through `run_example` on the fake engine: runs, protocol, sweeps, every
//! metric family, the v1 expected block, missing components and schema errors.
use crate::fake::Fake;
use bionet_book_check::checks::Status;
use bionet_book_check::cli::run_example;
use bionet_book_check::library::Library;
use bionet_book_check::report::Report;
use bionet_book_check::session::Session;
use std::path::{Path, PathBuf};

pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn temp_root(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bionet-book-check-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("components")).unwrap();
    std::fs::create_dir_all(d.join("examples")).unwrap();
    for f in ["lif.bn", "lif_curr.bn"] {
        std::fs::copy(repo().join("components").join(f), d.join("components").join(f)).unwrap();
    }
    d
}

/// lif_fi_curve's network with a protocol step: cell_150pa gets 1000 pA at 500 ms.
fn write_example(root: &Path, slug: &str, example_json: &str, extra_component: Option<&str>) {
    let dir = root.join("examples").join(slug);
    std::fs::create_dir_all(&dir).unwrap();
    let mut net: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(repo().join("examples/lif_fi_curve/network.json")).unwrap()).unwrap();
    net["protocol"]["steps"] = serde_json::json!([{"at_ms": 500.0, "action": {"type": "set_param", "node": "cell_150pa", "name": "i_e", "value": 1000.0}}]);
    if let Some(c) = extra_component {
        net["populations"]["cell_150pa"]["component"] = serde_json::Value::String(c.into());
    }
    std::fs::write(dir.join("network.json"), serde_json::to_string_pretty(&net).unwrap()).unwrap();
    std::fs::write(dir.join("example.json"), example_json).unwrap();
}

const EXAMPLE: &str = r#"{
  "schema": 1, "title": "t", "tags": ["book", "ch2"],
  "expected": {"engines": "julia", "duration_ms": 1000.0,
               "pops": [{"pop": "cell_1000pa", "count_min": 100, "count_max": 100}, {"pop": "cell_150pa", "count_min": 50, "count_max": 50}],
               "relations": [{"more": "cell_1000pa", "less": "cell_150pa", "factor": 2.0}],
               "weights": [{"proj": "p", "mean_min": 0, "mean_max": 1}]},
  "book": {"items": ["2.7", "2.8"], "figures": ["2.7"], "pages": [57],
           "runs": [{"label": "dt=0.1"}, {"label": "dt=0.2", "dt_ms": 0.2}],
           "sweeps": [{"id": "fI", "node": "cell_150pa", "name": "i_e", "values": [100.0, 300.0]}]},
  "book_checks": [
    {"metric": "spike_count", "pop": "cell_150pa", "between": [50, 50]},
    {"metric": "first_spike_ms", "pop": "cell_150pa", "approx": 510.0, "tol": 1e-9},
    {"metric": "first_spike_ms", "pop": "cell_150pa", "window_ms": [0, 500], "undefined": true},
    {"metric": "rate_hz", "pop": "cell_1000pa", "window_ms": [0, 1000], "approx": 100.0, "tol": 1e-9},
    {"metric": "rate_hz", "pop": "cell_1000pa", "window_ms": [0, 500], "approx": 98.0, "tol": 1e-9},
    {"metric": "rate_hz", "pop": "cell_1000pa", "approx": 100.0, "tol": 1e-9},
    {"metric": "spike_times", "pop": "cell_150pa", "neuron": 0, "window_ms": [500, 540], "expect": [510, 520, 530], "tol_ms": 1e-6, "items": ["2.16"]},
    {"metric": "isi_mean", "pop": "cell_1000pa", "approx": 10.0, "tol": 1e-9},
    {"metric": "isi_cv", "pop": "cell_1000pa", "le": 1e-9},
    {"metric": "spike_count", "run": 1, "pop": "cell_1000pa", "between": [100, 100]},
    {"metric": "probe_at", "probe": "cell_1000pa.v", "t_ms": 250.05, "approx": 250.05, "tol": 1e-3},
    {"metric": "probe_max", "probe": "cell_1000pa.v", "window_ms": [0, 100], "approx": 99.9, "tol": 1e-3},
    {"metric": "crossing_time", "probe": "cell_1000pa.v", "level": 42.0, "approx": 42.0, "tol": 1e-3},
    {"metric": "crossing_count", "probe": "cell_1000pa.v", "level": 42.0, "between": [1, 1]},
    {"metric": "crossing_velocity", "probes": ["cell_1000pa.v", "cell_150pa.u"], "level": 100.0, "distance_mm": 1.0, "approx": 0.02, "tol": 1e-4},
    {"metric": "trace_diff", "probes": ["cell_1000pa.v", "cell_150pa.v"], "max_abs": 1e-9},
    {"metric": "ratio", "a": {"metric": "spike_count", "pop": "cell_1000pa"}, "b": {"metric": "spike_count", "pop": "cell_150pa"}, "approx": 2.0, "tol": 1e-9},
    {"metric": "difference", "a": {"metric": "spike_count", "pop": "cell_1000pa"}, "b": {"metric": "spike_count", "pop": "cell_150pa"}, "gt": 49},
    {"metric": "reference_trace", "probe": "cell_1000pa.v", "csv": "ref.csv", "max_abs": 1e-3},
    {"metric": "sweep", "sweep": "fI", "of": {"metric": "spike_count", "pop": "cell_150pa"}, "expect": [50, 100], "tol": 0},
    {"metric": "sweep", "sweep": "fI", "of": {"metric": "spike_count", "pop": "cell_150pa"}, "monotone": "increasing"},
    {"metric": "sweep", "sweep": "fI", "of": {"metric": "spike_count", "pop": "cell_150pa", "window_ms": [0, 500]}, "first_above": {"level": 0.5, "between": [250, 350]}},
    {"metric": "weight_mean", "proj": "p", "approx": 1, "tol": 1},
    {"metric": "spike_count", "pop": "cell_150pa", "between": [0, 1], "items": ["9.9"]},
    {"metric": "spike_count", "pop": "missing_pop", "ge": 0}
  ]
}"#;

#[test]
fn full_example_on_fake_engine() {
    let root = temp_root("full");
    write_example(&root, "book_ch02_test", EXAMPLE, None);
    std::fs::write(root.join("ref.csv"), "t_ms,v\n100.0,100.0\n200.0,200.0\n2000.0,0.0\n").unwrap();
    let lib = Library::load(&root).unwrap();
    let mut f = Fake::default();
    let r = run_example(&root, "book_ch02_test", &lib, &mut Session::new(&mut f, 1000), false).unwrap();
    assert_eq!(r.runs.len(), 4, "{:?}", r.runs);
    let st: Vec<(usize, Status, String)> = r.checks.iter().map(|c| (c.index, c.status, format!("{} {} {}", c.measured, c.expected, c.message))).collect();
    for (i, s, m) in &st[..22] {
        assert_eq!(*s, Status::Pass, "check {i}: {m}");
    }
    assert_eq!(st[22].1, Status::Skipped, "{}", st[22].2);
    assert_eq!(st[23].1, Status::Fail);
    assert_eq!(st[24].1, Status::Error);
    let exp: Vec<Status> = r.expected.iter().map(|e| e.status).collect();
    assert_eq!(exp, [Status::Pass, Status::Pass, Status::Pass, Status::Skipped], "{:?}", r.expected);
    assert_eq!(r.status, Status::Fail);

    let rep = Report::new("fake".into(), "0".into(), root.display().to_string(), vec![r], vec![], 1.0);
    assert_eq!(rep.items["2.7"].status, Status::Fail); // the missing_pop check counts for the default items
    assert_eq!(rep.items["2.16"].status, Status::Pass);
    assert_eq!(rep.items["9.9"].status, Status::Fail);
    assert!(rep.human().contains("FAIL  example book_ch02_test"));
    let json = serde_json::to_value(&rep).unwrap();
    assert_eq!(json["format"], "bionet-book-report/0");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn expected_engine_error_and_missing_components() {
    let root = temp_root("err");
    let ex = r#"{"book": {"items": ["3.16"]},
      "book_checks": [{"metric": "run_error", "code": "nonfinite_state"},
                      {"metric": "spike_count", "pop": "cell_1000pa", "between": [9, 9]}]}"#;
    write_example(&root, "book_err", ex, None);
    // the fake blows up once i_e >= 4000: raise cell_1000pa at 95 ms
    let p = root.join("examples/book_err/network.json");
    let mut net: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    net["protocol"]["steps"] = serde_json::json!([{"at_ms": 95.0, "action": {"type": "set_param", "node": "cell_1000pa", "name": "i_e", "value": 4000.0}}]);
    std::fs::write(&p, net.to_string()).unwrap();
    let lib = Library::load(&root).unwrap();
    let mut f = Fake::default();
    let r = run_example(&root, "book_err", &lib, &mut Session::new(&mut f, 1000), false).unwrap();
    assert!(r.checks.iter().all(|c| c.status == Status::Pass), "{:?}", r.checks);
    assert_eq!(r.status, Status::Pass);

    // undeclared error fails the other checks
    write_example(&root, "book_err2", r#"{"book": {"items": ["3.16"]}, "book_checks": [{"metric": "spike_count", "pop": "cell_1000pa", "ge": 0}]}"#, None);
    std::fs::copy(&p, root.join("examples/book_err2/network.json")).unwrap();
    let r = run_example(&root, "book_err2", &lib, &mut Session::new(&mut f, 1000), false).unwrap();
    assert_eq!(r.checks[0].status, Status::Fail);
    assert!(r.checks[0].message.contains("nonfinite_state"));

    write_example(&root, "book_missing", r#"{"book": {"items": ["2.14"]}, "book_checks": []}"#, Some("book.izhikevich2007"));
    std::fs::write(root.join("components/izhikevich2007.bn"), "component broken : neuron {").unwrap();
    let lib = Library::load(&root).unwrap();
    let r = run_example(&root, "book_missing", &lib, &mut Session::new(&mut f, 1000), false).unwrap();
    assert_eq!(r.status, Status::Error);
    assert!(r.message.contains("book.izhikevich2007 (components/izhikevich2007.bn failed to compile"), "{}", r.message);

    write_example(&root, "book_typo", r#"{"book": {"items": ["2.14"]}, "book_checks": [{"metric": "spike_count", "popp": "x"}]}"#, None);
    let r = run_example(&root, "book_typo", &lib, &mut Session::new(&mut f, 1000), false).unwrap();
    assert_eq!(r.status, Status::Error);
    assert!(r.message.contains("popp"), "{}", r.message);

    // legacy examples only with include_legacy
    write_example(&root, "legacy", r#"{"schema": 1, "expected": {"engines": "julia", "duration_ms": 1000.0, "pops": []}}"#, None);
    assert!(run_example(&root, "legacy", &lib, &mut Session::new(&mut f, 1000), false).is_none());
    assert!(run_example(&root, "legacy", &lib, &mut Session::new(&mut f, 1000), true).is_some());
    let _ = std::fs::remove_dir_all(&root);
}

/// The JSON Schema lists exactly the checker's metrics, and every committed example with book
/// fields parses with the checker's typed schema.
#[test]
fn schema_file_matches_checker() {
    let s: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(repo().join("book/schema/book_checks.v0.json")).unwrap()).unwrap();
    let mut listed: Vec<String> =
        s["$defs"]["check"]["properties"]["metric"]["enum"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let mut known: Vec<String> = bionet_book_check::checks::METRICS.iter().map(|m| m.to_string()).collect();
    listed.sort();
    known.sort();
    assert_eq!(listed, known);
    let props: Vec<&String> = s["$defs"]["check"]["properties"].as_object().unwrap().keys().collect();
    let full = serde_json::to_value(bionet_book_check::schema::BookCheck::default()).unwrap();
    assert!(full.as_object().unwrap().keys().all(|k| props.contains(&k)));
    for slug in bionet_book_check::library::example_dirs(&repo()).unwrap() {
        let text = std::fs::read_to_string(repo().join("examples").join(&slug).join("example.json")).unwrap();
        bionet_book_check::schema::ExampleJson::parse(&text).unwrap_or_else(|e| panic!("{slug}: {e}"));
    }
}
