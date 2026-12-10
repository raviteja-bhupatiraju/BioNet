//! LF1: lessons run through `Lesson::run_plan` (step dt, protocol cuts, sweeps, projection probes).
use crate::e2e::repo;
use crate::fake::Fake;
use bionet_book_check::lessons::{grade_lesson, play};
use bionet_book_check::library::Library;
use bionet_book_check::session::Session;
use bionet_lesson::Lesson;
use serde_json::{json, Value};

/// The tutorial shunting lesson (builtins only, one protocol step) with a step dt, a sweep and a
/// projection probe added.
fn lesson() -> Lesson {
    let text = std::fs::read_to_string(repo().join("tutorial/u03_idealized_synapses/t03_07_shunting/lesson.json")).unwrap();
    let mut v: Value = serde_json::from_str(&text).unwrap();
    v["record"]["proj_probes"] = json!([{"proj": "gaba_a_syn", "state": "g", "synapses": [0]}]);
    let steps = v["steps"].as_array_mut().unwrap();
    for s in steps.iter_mut() {
        if s["id"] == "gaba_a_b" {
            s["dt_ms"] = json!(0.5);
        }
    }
    let at = steps.len() - 1;
    steps.insert(
        at,
        json!({"id": "sweep_ie", "title": "Sweep", "body": {"type": "checkpoint", "conditions": [], "on_fail": "x", "explanation": "y"},
            "sweep": {"pop": "exc", "name": "i_e", "values": [100.0, 300.0, 500.0],
                "y": {"metric": "spike_count", "pop": "exc", "window": {"t_start_ms": 0.0, "t_end_ms": 60.0}}, "label": "count",
                "conditions": [{"kind": "max_dev", "expect": [[100.0, 0.0], [300.0, 5.0], [500.0, 5.0]], "test": {"op": "le", "value": 0.5}}]}}),
    );
    Lesson::from_json(&v.to_string()).unwrap()
}

#[test]
fn plans_carry_dt_protocol_sweep_and_proj_probes() {
    let l = lesson();
    let comps: Vec<_> = {
        let lib = Library::load(&repo()).unwrap();
        l.components.iter().map(|c| lib.components[c].clone()).collect()
    };
    let mut f = Fake::default();
    let mut notes = Vec::new();
    let res = {
        let mut s = Session::new(&mut f, 1000);
        play(&l, &comps, &mut s, &mut notes).unwrap()
    };
    // the protocol step ran at its own dt and was cut at 30 ms / 0.5 ms = 60 steps
    let r = &res.runs["gaba_a_b"];
    assert_eq!(r.dt_ms, Some(0.5));
    assert_eq!(r.applied.len(), 2);
    assert!(r.applied.iter().all(|a| a.at_step == 60));
    assert_eq!(f.log.iter().filter(|(k, c)| *k == 60 && c == "SetParam").count(), 2, "{:?}", f.log);
    // last frame of a 200 ms run at dt 0.5
    let g = r.probes.iter().find(|p| p.pop == "gaba_a_syn" && p.state == "g").expect("proj probe recorded");
    assert_eq!(g.samples.len(), 400);
    assert!((g.samples.last().unwrap().0 - 200.0).abs() < 1e-9);
    assert!(!r.proj_params.is_empty() && r.seed.is_some());
    // the sweep step has one stamped run per point and no plain run
    assert!(!res.runs.contains_key("sweep_ie"));
    let sw = &res.sweeps["sweep_ie"];
    assert_eq!(sw.len(), 3);
    let ie: Vec<f64> = sw.iter().map(|r| r.param("exc", "i_e").unwrap()).collect();
    assert_eq!(ie, vec![100.0, 300.0, 500.0]);
    // fake spikes every 10 ms while i_e > 200: 0 for the first point, 6 in 60 ms for the others
    assert_eq!(sw[0].spikes.get("exc").map(|v| v.len()).unwrap_or(0), 0);
    assert_eq!(sw[1].spikes["exc"].len(), 6);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn grading_reports_sweep_curve() {
    let l = lesson();
    let lib = Library::load(&repo()).unwrap();
    let mut f = Fake::default();
    let r = {
        let mut s = Session::new(&mut f, 1000);
        grade_lesson(&repo(), "t03_07", &l, &lib, &mut s)
    };
    assert_ne!(r.status, bionet_book_check::checks::Status::Error, "{}", r.message);
    let st = r.steps.iter().find(|s| s.step == "sweep_ie").unwrap();
    let c = st.sweep.as_ref().expect("sweep curve in the report");
    assert_eq!(c.x, vec![100.0, 300.0, 500.0]);
    assert_eq!(c.y, vec![Some(0.0), Some(5.0), Some(5.0)]); // half-open window: the 60 ms spike is out
    assert_eq!(st.outcome, "passed", "{:?}", st.failed);
}
