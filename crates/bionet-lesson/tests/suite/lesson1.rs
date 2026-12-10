//! Lesson 1: parsing, validation, IR checks, and grading against the BNSS-1 stand-in engine.
use crate::common::*;
use bionet_lesson::*;
use bionet_proto::{Command, Event, NetworkSpec, PopSpec};
use serde_json::{json, Value};

fn standin(lesson: &Lesson, v_th_override: Option<f64>) -> LessonResults {
    simulate_lesson(lesson, &|s: &Step, o: &[ParamSet]| run_standin(lesson, s, o, v_th_override))
}

fn one_lif(i_e: f64, v_th: f64) -> NetworkSpec {
    NetworkSpec {
        dt_ms: 0.1,
        seed: 1,
        pops: vec![PopSpec {
            id: "n".into(),
            size: 1,
            component: "bionet.lif".into(),
            params: vec![("i_e".into(), i_e), ("v_th".into(), v_th)],
        }],
        projs: vec![],
    }
}

/// 0-based BNSS step indices of the steps in which population "n" spiked.
fn spike_steps(frames: &[Event]) -> Vec<u64> {
    frames
        .iter()
        .filter_map(|f| match f {
            Event::Frame { step, spikes, .. } if !spikes.is_empty() => Some(step - 1),
            _ => None,
        })
        .collect()
}

#[test]
fn bnss_primitives_match_vectors() {
    assert_eq!(bn_exp(0.0).to_bits(), 0x3FF0000000000000);
    assert_eq!(bn_exp(-0.005).to_bits(), 0x3FEFD7246927D28B);
    assert_eq!(bn_exp(-1.0).to_bits(), 0x3FD78B56362CEF38);
    assert_eq!(bn_exp(1.0).to_bits(), 0x4005BF0A8B14576A);
    assert_eq!(bn_exp(-10.0).to_bits(), 0x3F07CD79B5647C9A);
    for (x, want) in [(0.0, 0), (0.49999999999999994, 0), (0.5, 1), (1.5, 2), (2.5, 3), (-0.5, -1), (-2.5, -3), (19.999999999999996, 20)] {
        assert_eq!(round_ties_away(x), want, "round_ties_away({x})");
    }
}

#[test]
fn standin_matches_refengine_lif_goldens() {
    let probes = vec![ProbeSpec { pop: "n".into(), state: "v".into(), neurons: vec![0], sample_every_ms: None }];
    // refengine test A2: subthreshold step response at 100 pA (threshold moved out of reach).
    let frames = standin_frames(&one_lif(100.0, 0.0), &probes, 2000, None);
    let v = |k: usize| match &frames[k] {
        Event::Frame { probes, .. } => probes[0].1[0],
        _ => unreachable!(),
    };
    assert_eq!(v(0), -64.96009983354146_f64 as f32);
    assert_eq!(v(199), -59.943035529371535_f64 as f32);
    assert_eq!(v(1999), -57.00036319943809_f64 as f32);
    // refengine test A4: (current pA, spikes in 1 s, first spike step, interspike interval in steps).
    for (i_e, count, first, isi) in [(190.0, 10usize, 866u64, 944u64), (250.0, 29, 277, 342), (1000.0, 135, 41, 74)] {
        let steps = spike_steps(&standin_frames(&one_lif(i_e, -50.0), &probes, 10000, None));
        assert_eq!(steps.len(), count, "I = {i_e}");
        assert_eq!(steps[0], first, "I = {i_e}");
        assert!(steps.windows(2).all(|w| w[1] - w[0] == isi), "I = {i_e}: {steps:?}");
    }
    for i_e in [150.0, 187.5] {
        assert!(spike_steps(&standin_frames(&one_lif(i_e, -50.0), &probes, 10000, None)).is_empty(), "I = {i_e}");
    }
}

#[test]
fn lesson1_parses_and_validates() {
    let l = lesson1();
    assert_eq!(l.id, "bionet.lesson.01_lif");
    assert_eq!(l.components, ["bionet.lif"]);
    let ids: Vec<&str> = l.steps.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "intro",
            "predict_steady",
            "observe_rc",
            "bigger_cell",
            "threshold",
            "predict_rheobase",
            "rheobase_test",
            "predict_double",
            "amplitude_vs_rate",
            "predict_first_spike",
            "fi_points",
            "hit_40hz",
            "reflect"
        ]
    );
    let kinds: Vec<&str> = l.steps.iter().map(|s| s.body.kind()).collect();
    assert_eq!(
        kinds,
        [
            "narrative",
            "prediction",
            "checkpoint",
            "manipulation",
            "narrative",
            "prediction",
            "manipulation",
            "prediction",
            "checkpoint",
            "prediction",
            "checkpoint",
            "challenge",
            "reflection"
        ]
    );
}

#[test]
fn lesson1_validates_against_handbuilt_lif_ir() {
    let errs = validate_with_components(&lesson1(), &[lif_ir()]);
    assert!(errs.is_empty(), "{errs:#?}");
}

#[test]
fn lesson1_ir_check_catches_errors() {
    let mut l = lesson1();
    l.steps[3].controls.changeable[0].name = "capacitance".into();
    assert!(codes(&validate_with_components(&l, &[lif_ir()])).contains(&"L402"));
    let mut l = lesson1();
    for (k, v) in &mut l.network.pops[0].params {
        if k.as_str() == "c_m" {
            *v = 20000.0;
        }
    }
    assert!(codes(&validate_with_components(&l, &[lif_ir()])).contains(&"L403"));
    let mut ir = lif_ir();
    for p in &mut ir.params {
        if p.name == "i_e" {
            p.live = false;
        }
    }
    assert!(codes(&validate_with_components(&lesson1(), &[ir])).contains(&"L404"));
}

#[test]
fn lesson1_passes_with_standin() {
    let l = lesson1();
    let rep = check(&l, &standin(&l, None));
    for s in &rep.steps {
        for c in &s.conditions {
            assert!(c.passed, "step {}: {} measured {:?} error {:?}", s.step_id, c.description, c.measured, c.error);
        }
    }
    assert!(rep.passed);
    for s in rep.steps.iter().filter(|s| s.kind == "prediction") {
        assert_eq!(s.outcome, Outcome::Passed, "prediction {}", s.step_id);
    }
}

#[test]
fn lesson1_expected_values() {
    // Pins the BNSS-1 grid values of docs/plans/library.md section 8.2 (dt = 0.1 ms).
    let l = lesson1();
    let res = standin(&l, None);
    let get = |step: &str, pop: &str, m: Metric, a: f64, b: f64| evaluate(&q(pop, m, a, b), &res.runs[step], 1).unwrap();
    let near = |x: Option<f64>, want: f64, tol: f64| {
        let x = x.expect("metric undefined");
        assert!((x - want).abs() <= tol, "got {x}, want {want} +/- {tol}");
    };
    near(get("observe_rc", "cell_a", Metric::VMax, 0.0, 20.05), -59.94304, 1e-4);
    near(get("observe_rc", "cell_a", Metric::VMax, 100.0, 200.0), -57.00037, 1e-4);
    near(get("bigger_cell", "cell_a", Metric::VMax, 100.0, 200.0), -61.00018, 1e-4);
    near(get("bigger_cell", "cell_a", Metric::VMax, 0.0, 20.05), -62.47152, 1e-4);
    near(get("rheobase_test", "cell_a", Metric::VMax, 500.0, 1000.0), -51.0, 1e-4);
    near(get("rheobase_test", "cell_a", Metric::SpikeCount, 0.0, 1000.0), 0.0, 0.0);
    near(get("rheobase_test", "cell_b", Metric::FirstSpikeTime, 0.0, 1000.0), 55.5, 1e-9);
    near(get("rheobase_test", "cell_b", Metric::SpikeCount, 0.0, 1000.0), 16.0, 0.0);
    near(get("amplitude_vs_rate", "cell_a", Metric::MeanRate, 200.0, 1000.0), 57.5, 1e-9);
    near(get("amplitude_vs_rate", "cell_b", Metric::MeanRate, 200.0, 1000.0), 112.5, 1e-9);
    near(get("amplitude_vs_rate", "cell_a", Metric::VMax, 200.0, 1000.0), -50.04604, 1e-4);
    near(get("amplitude_vs_rate", "cell_b", Metric::VMax, 200.0, 1000.0), -50.11215, 1e-4);
    near(get("fi_points", "cell_a", Metric::FirstSpikeTime, 0.0, 1000.0), 27.8, 1e-9);
    near(get("fi_points", "cell_b", Metric::FirstSpikeTime, 0.0, 1000.0), 7.5, 1e-9);
    near(get("fi_points", "cell_a", Metric::MeanRate, 200.0, 1000.0), 28.75, 1e-9);
    near(get("fi_points", "cell_b", Metric::MeanRate, 200.0, 1000.0), 87.5, 1e-9);
    near(get("hit_40hz", "cell_a", Metric::MeanRate, 200.0, 2000.0), 40.0, 1e-9);
}

#[test]
fn lesson1_fails_with_wrong_threshold() {
    // An engine with the wrong threshold (-45 mV) must fail the spike checkpoints.
    let l = lesson1();
    let rep = check(&l, &standin(&l, Some(-45.0)));
    assert!(!rep.passed);
    let failed: Vec<&str> = rep.steps.iter().filter(|s| s.outcome == Outcome::Failed).map(|s| s.step_id.as_str()).collect();
    assert!(failed.contains(&"amplitude_vs_rate"), "{failed:?}");
    assert!(failed.contains(&"fi_points"), "{failed:?}");
}

#[test]
fn lesson1_challenge_bounds() {
    // 290 pA (37.2 Hz) must fail, 303.5 pA (40.0 Hz) must pass, 315 pA (42.2 Hz) must fail.
    let l = lesson1();
    let step = l.step("hit_40hz").unwrap();
    for (i_e, ok) in [(290.0, false), (303.5, true), (315.0, false)] {
        let overrides = [ParamSet { pop: "cell_a".into(), name: "i_e".into(), value: i_e }];
        let mut res = LessonResults::default();
        res.runs.insert("hit_40hz".into(), run_standin(&l, step, &overrides, None));
        let rep = check(&l, &res);
        let s = rep.steps.iter().find(|s| s.step_id == "hit_40hz").unwrap();
        assert_eq!(s.outcome == Outcome::Passed, ok, "i_e = {i_e}: {:?}", s.conditions);
    }
}

#[test]
fn lesson_roundtrip_json() {
    let l = lesson1();
    let text = serde_json::to_string_pretty(&l).unwrap();
    let back = Lesson::from_json(&text).unwrap();
    assert_eq!(back.steps, l.steps);
    assert_eq!(back.misconception, l.misconception);
    assert_eq!(back.record, l.record);
}

#[test]
fn lesson1_run_plan() {
    let l = lesson1();
    assert_eq!(l.run_steps(l.step("observe_rc").unwrap()), 2000);
    assert_eq!(l.run_steps(l.step("rheobase_test").unwrap()), 10000);
    assert_eq!(l.run_steps(l.step("hit_40hz").unwrap()), 20000);
    let cmds = l.probe_commands();
    assert_eq!(cmds.len(), 2);
    assert!(matches!(&cmds[1], Command::Probe { pop, state, neurons } if pop == "cell_b" && state == "v" && neurons.as_slice() == [0]));
}

type Mutation = fn(&mut Value);

#[test]
fn lesson1_malformed_variants() {
    let base: Value = serde_json::from_str(&read("lessons/01_lif/lesson.json")).unwrap();
    assert!(Lesson::from_json(&base.to_string()).is_ok());
    // (what, mutation, expected code; None = JSON parse error)
    let cases: [(&str, Mutation, Option<&str>); 12] = [
        ("unknown top-level field", |v: &mut Value| v["extra"] = json!(1), None),
        ("unknown step type", |v: &mut Value| v["steps"][0]["body"]["type"] = json!("lecture"), None),
        ("misspelled condition field", |v: &mut Value| v["steps"][2]["body"]["conditions"][0]["tset"] = json!({"op": "le", "value": 0.0}), None),
        ("schema 2", |v: &mut Value| v["schema"] = json!(2), Some("L001")),
        (
            "no reflection",
            |v: &mut Value| {
                v["steps"].as_array_mut().unwrap().pop();
            },
            Some("L007"),
        ),
        ("duplicate step id", |v: &mut Value| v["steps"][2]["id"] = json!("predict_steady"), Some("L302")),
        (
            "checkpoint with a changeable parameter",
            |v: &mut Value| {
                v["steps"][2]["controls"]["changeable"] = json!([{"pop": "cell_a", "name": "i_e", "min": 0.0, "max": 500.0, "step": 10.0}])
            },
            Some("L330"),
        ),
        ("window past the run end", |v: &mut Value| v["steps"][2]["body"]["conditions"][1]["query"]["window"]["t_end_ms"] = json!(300.0), Some("L315")),
        ("probe on an unknown population", |v: &mut Value| v["record"]["probes"][0]["pop"] = json!("cell_c"), Some("L202")),
        (
            "prediction as the last step",
            |v: &mut Value| {
                let steps = v["steps"].as_array_mut().unwrap();
                let p = steps.remove(9);
                steps.push(p);
            },
            Some("L322"),
        ),
        ("expected value outside the control range", |v: &mut Value| v["steps"][6]["body"]["expect_params"][0]["value"] = json!(600.0), Some("L326")),
        ("choice index out of range", |v: &mut Value| v["steps"][7]["body"]["answer"]["correct"] = json!(4), Some("L321")),
    ];
    for (what, mutate, want) in cases {
        let mut v = base.clone();
        mutate(&mut v);
        match (Lesson::from_json(&v.to_string()), want) {
            (Err(LessonLoadError::Json(_)), None) => {}
            (Err(LessonLoadError::Invalid(errs)), Some(code)) => {
                assert!(errs.iter().any(|e| e.code == code), "{what}: want {code}, got {errs:#?}");
            }
            (Ok(_), _) => panic!("{what}: accepted"),
            (Err(e), want) => panic!("{what}: want {want:?}, got {e}"),
        }
    }
}
