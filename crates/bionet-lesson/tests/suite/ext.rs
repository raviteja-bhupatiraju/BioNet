//! Lane L-lessonfmt: the optional schema-1 extensions (docs/plans/l-lessonfmt.md).
//! Backward compatibility of the existing lessons, the fixture with every extension, one test per
//! new validation code, run plans, grading with extensions, and playthroughs on bionet-ref.
use crate::common::*;
use bionet_core::ir::{
    BinOp, ComponentIr, Cond, Didactic, Differentiable, Effect, EventRule, Expr, Kind, Ode, ParamDecl, Solver, StateDecl, Trigger,
};
use bionet_core::units::Dim;
use bionet_lesson::*;
use bionet_proto::Command;
use bionet_ref::{ProbeId, RefEngine};

const FIXTURE: &str = "crates/bionet-lesson/tests/fixtures/book_ext.json";

fn fixture() -> Lesson {
    Lesson::from_json(&read(FIXTURE)).unwrap_or_else(|e| panic!("{e}"))
}

fn fixture_value() -> serde_json::Value {
    serde_json::from_str(&read(FIXTURE)).unwrap()
}

/// Mutate the fixture as JSON and return the structural error codes.
fn codes_after(f: impl FnOnce(&mut serde_json::Value)) -> Vec<&'static str> {
    let mut v = fixture_value();
    f(&mut v);
    let l: Lesson = serde_json::from_value(v).expect("still parses");
    codes(&validate(&l))
}

fn codes_ir_after(f: impl FnOnce(&mut serde_json::Value), irs: &[ComponentIr]) -> Vec<&'static str> {
    let mut v = fixture_value();
    f(&mut v);
    let l: Lesson = serde_json::from_value(v).expect("still parses");
    codes(&validate_with_components(&l, irs))
}

fn step_mut<'a>(v: &'a mut serde_json::Value, id: &str) -> &'a mut serde_json::Value {
    v["steps"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == id).unwrap()
}

fn param(name: &str, min: f64, max: f64, live: bool) -> ParamDecl {
    ParamDecl { name: name.into(), dim: Dim::NONE, unit_label: "1".into(), default: 0.0, min: Some(min), max: Some(max), live, doc: String::new() }
}

fn state(name: &str) -> StateDecl {
    StateDecl { name: name.into(), dim: Dim::NONE, unit_label: "1".into(), init: Expr::Num(0.0), doc: String::new() }
}

fn ir(id: &str, kind: Kind, params: Vec<ParamDecl>, states: Vec<StateDecl>, odes: Vec<Ode>, events: Vec<EventRule>, max_dt_ms: f64) -> ComponentIr {
    ComponentIr {
        id: id.into(),
        name: id.into(),
        kind,
        version: "0.1.0".into(),
        rung: 3,
        params,
        states,
        ports: vec![],
        odes,
        solver: Solver::Rk4,
        max_dt_ms,
        events,
        differentiable: Differentiable::None,
        didactic: Didactic::default(),
    }
}

/// Hand-built IRs for the fixture's components.
fn fixture_irs() -> Vec<ComponentIr> {
    let v = Expr::Var("v".into());
    vec![
        ir(
            "book.hh",
            Kind::Neuron,
            vec![param("i_e", -1e4, 1e4, true), param("phi", 0.1, 10.0, true)],
            vec![state("v"), state("m")],
            vec![
                Ode { state: "v".into(), rhs: Expr::Neg(Box::new(v.clone())) },
                Ode { state: "m".into(), rhs: Expr::Bin(BinOp::Sub, Box::new(v.clone()), Box::new(Expr::Var("m".into()))) },
            ],
            vec![EventRule {
                trigger: Trigger::When(Cond::Ge(v, Expr::Num(0.0))),
                effects: vec![Effect::Assign { state: "v".into(), value: Expr::Num(-65.0) }],
            }],
            0.05,
        ),
        ir("book.single_spike", Kind::Input, vec![param("t_spike", 0.0, 1e8, true)], vec![], vec![], vec![], 1.0),
        ir("book.stim_step", Kind::Synapse, vec![param("t_on", 0.0, 1e6, true), param("gain", 0.0, 10.0, true)], vec![], vec![], vec![], 1.0),
        ir("book.stdp", Kind::Synapse, vec![param("a_plus", 0.0, 1.0, true)], vec![state("x_pre")], vec![], vec![], 1.0),
    ]
}

// ---------------------------------------------------------------- compatibility

const NEW_LESSON_KEYS: [&str; 3] = ["engine", "book", "instruments"];
const NEW_STEP_KEYS: [&str; 12] = [
    "dt_ms",
    "proj_setup",
    "expect_proj",
    "proj_solution",
    "protocol",
    "extra_conditions",
    "extra_observe",
    "sweep",
    "instruments",
    "equations",
    "book",
    "proj_changeable",
];

/// Every key and value of `a` is present in `b` (numbers compared as f64).
fn subset(a: &serde_json::Value, b: &serde_json::Value, at: &str) {
    use serde_json::Value::*;
    match (a, b) {
        (Object(x), Object(y)) => {
            for (k, v) in x {
                let w = y.get(k).unwrap_or_else(|| panic!("{at}.{k} lost on serialisation"));
                subset(v, w, &format!("{at}.{k}"));
            }
        }
        (Array(x), Array(y)) => {
            assert_eq!(x.len(), y.len(), "{at}");
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                subset(v, w, &format!("{at}[{i}]"));
            }
        }
        (Number(x), Number(y)) => assert_eq!(x.as_f64(), y.as_f64(), "{at}"),
        _ => assert_eq!(a, b, "{at}"),
    }
}

fn lesson_dirs() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(repo().join("lessons"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("lesson.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.contains("_book_")) // book lessons are checked by bionet-book-check (L-harness)
        .collect();
    v.sort();
    v
}

#[test]
fn existing_lessons_unchanged() {
    let dirs = lesson_dirs();
    for want in ["00_basics", "01_lif", "02_synapses", "03_noise", "04_balance", "05_stdp", "06_wta"] {
        assert!(dirs.iter().any(|d| d == want), "{want} missing");
    }
    let irs = bionet_ref::builtin::all();
    for d in dirs {
        let text = read(&format!("lessons/{d}/lesson.json"));
        let l = Lesson::from_json(&text).unwrap_or_else(|e| panic!("{d}: {e}"));
        assert_eq!(validate_with_components(&l, &irs), vec![], "{d}");
        assert!(l.features().is_empty(), "{d}: {:?}", l.features());
        assert!(l.unsupported(&[]).is_empty());
        // Serialising adds no new key anywhere, and re-parsing gives the same value.
        let v = serde_json::to_value(&l).unwrap();
        for k in NEW_LESSON_KEYS {
            assert!(v.get(k).is_none(), "{d}: lesson key {k}");
        }
        assert!(v["record"].get("proj_probes").is_none(), "{d}");
        for s in v["steps"].as_array().unwrap() {
            for k in NEW_STEP_KEYS {
                assert!(s.get(k).is_none(), "{d}: step key {k}");
            }
            assert!(s["controls"].get("proj_visible").is_none() && s["controls"].get("proj_changeable").is_none(), "{d}");
        }
        let back = Lesson::from_json(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(serde_json::to_value(&back).unwrap(), v, "{d}");
        // Run plans of plain lessons: one segment of run_steps, the old probe commands.
        for s in &l.steps {
            let plan = l.run_plan(s, &Overrides::default(), None).unwrap();
            assert_eq!(plan.segments.len(), 1);
            assert_eq!(plan.segments[0].steps, l.run_steps(s));
            assert_eq!(plan.probes.len(), l.record.probes.len());
            assert_eq!(serde_json::to_value(&plan.network).unwrap(), serde_json::to_value(l.network_for_step(s, &[])).unwrap());
        }
    }
}

// ---------------------------------------------------------------- fixture

#[test]
fn fixture_is_valid_and_round_trips() {
    let l = fixture();
    assert_eq!(validate(&l), vec![]);
    assert_eq!(validate_with_components(&l, &fixture_irs()), vec![]);
    let feats: Vec<Feature> = l.features().into_iter().collect();
    assert_eq!(feats, Feature::ALL.to_vec());
    assert_eq!(
        l.unsupported(&[Feature::EngineJulia, Feature::Sweep]),
        vec![Feature::StepDt, Feature::ProjParams, Feature::ProjProbes, Feature::Protocol, Feature::ExtraConditions]
    );
    assert!(l.unsupported(&Feature::ALL).is_empty());
    let text = serde_json::to_string_pretty(&l).unwrap();
    let back = Lesson::from_json(&text).unwrap();
    assert_eq!(serde_json::to_value(&back).unwrap(), serde_json::to_value(&l).unwrap());
    // Nothing in the file is lost: every value written in the file is in the serialised form.
    subset(&fixture_value(), &serde_json::to_value(&l).unwrap(), "$");
    // Accessors.
    assert_eq!(l.instruments_for(l.step("reflect").unwrap()).len(), 1);
    assert_eq!(l.instruments_for(l.step("intro").unwrap()).len(), 3);
    let eq = &l.step("intro").unwrap().equations;
    let irs = fixture_irs();
    assert!(matches!(eq[0].resolve(&irs), Some(EquationTarget::Ode(o)) if o.state == "v"));
    assert!(matches!(eq[1].resolve(&irs), Some(EquationTarget::Event(_))));
    assert_eq!(CheckContext::reference_paths(&l), vec!["book/reference/out/fig4_10.csv", "book/reference/out/fig4_11.csv"]);
    let pts = l.step("rheobase").unwrap().sweep.as_ref().unwrap().points();
    assert_eq!(pts, vec![200.0, 210.0, 220.0, 230.0, 240.0, 250.0, 260.0]);
}

#[test]
fn unknown_fields_rejected_in_new_types() {
    let bad = [
        r#"{"proj":"q","name":"weight","value":1,"unit":"nS"}"#,
        r#"{"at_ms":1,"pop":"a","name":"i_e","value":1,"when":2}"#,
        r#"{"metric":"trace_min","pop":"a","windw":{"t_start_ms":0,"t_end_ms":1}}"#,
        r#"{"kind":"ratio","num":{"metric":"spike_count","pop":"a"},"den":{"metric":"spike_count","pop":"a"},"test":{"op":"undefined"},"x":1}"#,
        r#"{"kind":"crossing_x","level":1,"test":{"op":"undefined"},"interp":true}"#,
        r#"{"kind":"trace","traces":[],"colour":"red"}"#,
        r#"{"kind":"oscilloscope"}"#,
        r#"{"component":"c","ode":0,"latex":"x"}"#,
        r#"{"items":["1.1"],"chapter":1}"#,
        r#"{"pop":"a","name":"i_e","values":[1,2],"y":{"metric":"spike_count","pop":"a"},"steps":3}"#,
    ];
    assert!(serde_json::from_str::<ProjParamSet>(bad[0]).is_err());
    assert!(serde_json::from_str::<ProtocolEvent>(bad[1]).is_err());
    assert!(serde_json::from_str::<XQuery>(bad[2]).is_err());
    assert!(serde_json::from_str::<XCondition>(bad[3]).is_err());
    assert!(serde_json::from_str::<CurveCondition>(bad[4]).is_err());
    assert!(serde_json::from_str::<Instrument>(bad[5]).is_err());
    assert!(serde_json::from_str::<Instrument>(bad[6]).is_err());
    assert!(serde_json::from_str::<EquationRef>(bad[7]).is_err());
    assert!(serde_json::from_str::<BookRef>(bad[8]).is_err());
    assert!(serde_json::from_str::<Sweep>(bad[9]).is_err());
    // A typo in a new step or lesson field is still rejected.
    let mut v = fixture_value();
    step_mut(&mut v, "learn")["protocoll"] = serde_json::json!([]);
    assert!(serde_json::from_value::<Lesson>(v).is_err());
    let mut v = fixture_value();
    v["engine"] = serde_json::json!("gpu");
    assert!(serde_json::from_value::<Lesson>(v).is_err());
}

// ---------------------------------------------------------------- validation codes

type Mutation = Box<dyn FnOnce(&mut serde_json::Value)>;

#[test]
fn structural_codes() {
    use serde_json::json;
    let cases: Vec<(&str, Mutation)> = vec![
        ("L013", Box::new(|v| v["engine"] = json!("any"))),
        ("L014", Box::new(|v| v["book"]["items"] = json!(["4"]))),
        ("L014", Box::new(|v| v["book"]["pages"] = json!([0]))),
        ("L206", Box::new(|v| v["record"]["proj_probes"][0]["proj"] = json!("nope"))),
        ("L207", Box::new(|v| v["record"]["proj_probes"][0]["synapses"] = json!([]))),
        ("L208", Box::new(|v| v["record"]["proj_probes"][0]["state"] = json!(" "))),
        ("L209", Box::new(|v| v["network"]["projs"][1]["id"] = json!("cell"))),
        ("L350", Box::new(|v| step_mut(v, "learn")["proj_setup"][0]["proj"] = json!("nope"))),
        ("L351", Box::new(|v| {
            let s = step_mut(v, "learn");
            let d = s["proj_setup"][0].clone();
            s["proj_setup"].as_array_mut().unwrap().push(d);
        })),
        ("L352", Box::new(|v| step_mut(v, "learn")["proj_setup"][0]["value"] = json!(-1.0))),
        ("L353", Box::new(|v| step_mut(v, "learn")["controls"]["proj_visible"] = json!([]))),
        ("L353", Box::new(|v| step_mut(v, "learn")["controls"]["proj_changeable"][0]["step"] = json!(0.0))),
        ("L354", Box::new(|v| step_mut(v, "learn")["expect_proj"][0]["value"] = json!(0.5))),
        ("L355", Box::new(|v| step_mut(v, "challenge")["proj_solution"][0]["value"] = json!(5000.0))),
        ("L355", Box::new(|v| step_mut(v, "rheobase")["proj_solution"] = json!([{"proj": "electrode", "name": "weight", "value": 1.0}]))),
        ("L356", Box::new(|v| step_mut(v, "rheobase")["dt_ms"] = json!(0.0))),
        ("L357", Box::new(|v| step_mut(v, "learn")["protocol"][0]["proj"] = json!("electrode"))),
        ("L357", Box::new(|v| step_mut(v, "learn")["protocol"][0]["pop"] = json!("nope"))),
        ("L357", Box::new(|v| {
            step_mut(v, "learn")["protocol"][1]["name"] = json!("weight");
        })),
        ("L358", Box::new(|v| step_mut(v, "learn")["protocol"][2]["at_ms"] = json!(10.0))),
        ("L358", Box::new(|v| step_mut(v, "learn")["protocol"][2]["at_ms"] = json!(100.0))),
        ("L360", Box::new(|v| step_mut(v, "intro")["extra_observe"] = step_mut(v, "predict")["extra_observe"].clone())),
        ("L360", Box::new(|v| step_mut(v, "predict")["extra_conditions"] = step_mut(v, "challenge")["extra_conditions"].clone())),
        ("L361", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["proj"] = json!("plastic"))),
        ("L361", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["pop"] = json!("nope"))),
        ("L362", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["neurons"] = json!([2]))),
        ("L362", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["neurons"] = json!([]))),
        ("L363", Box::new(|v| {
            step_mut(v, "challenge")["extra_conditions"][0]["query"].as_object_mut().unwrap().remove("window");
        })),
        ("L363", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["window"]["t_end_ms"] = json!(200.0))),
        ("L364", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["level"] = json!(1.0))),
        ("L364", Box::new(|v| {
            step_mut(v, "learn")["extra_conditions"][3]["query"].as_object_mut().unwrap().remove("level");
        })),
        ("L364", Box::new(|v| {
            step_mut(v, "learn")["extra_conditions"][3]["query"].as_object_mut().unwrap().remove("neurons");
        })),
        ("L364", Box::new(|v| step_mut(v, "learn")["extra_conditions"][2]["query"]["ranges"] = json!([[1.0, 0.0]]))),
        ("L364", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["query"]["metric"] = json!("spike_time"))),
        ("L365", Box::new(|v| step_mut(v, "predict")["extra_observe"][0]["state"] = json!("h"))),
        ("L365", Box::new(|v| step_mut(v, "learn")["extra_conditions"][4]["trace"]["neuron"] = json!(5))),
        ("L367", Box::new(|v| step_mut(v, "learn")["extra_conditions"][4]["csv"] = json!("../secret.csv"))),
        ("L367", Box::new(|v| step_mut(v, "intro")["instruments"][0]["overlays"][0]["csv"] = json!("/abs/x.csv"))),
        ("L318", Box::new(|v| step_mut(v, "challenge")["extra_conditions"][0]["test"] = json!({"op": "between", "lo": 2, "hi": 1}))),
        ("L370", Box::new(|v| {
            step_mut(v, "rheobase")["sweep"].as_object_mut().unwrap().remove("proj");
        })),
        ("L370", Box::new(|v| step_mut(v, "rheobase")["sweep"]["pop"] = json!("cell"))),
        ("L371", Box::new(|v| step_mut(v, "rheobase")["sweep"]["values"] = json!([1, 2]))),
        ("L371", Box::new(|v| step_mut(v, "rheobase")["sweep"]["range"]["n"] = json!(1))),
        ("L371", Box::new(|v| step_mut(v, "rheobase")["sweep"]["range"]["from"] = json!(-10.0))),
        ("L372", Box::new(|v| step_mut(v, "rheobase")["extra_conditions"] = step_mut(v, "challenge")["extra_conditions"].clone())),
        ("L372", Box::new(|v| step_mut(v, "reflect")["sweep"] = step_mut(v, "rheobase")["sweep"].clone())),
        ("L373", Box::new(|v| step_mut(v, "challenge")["sweep"] = step_mut(v, "rheobase")["sweep"].clone())),
        ("L374", Box::new(|v| step_mut(v, "rheobase")["sweep"]["conditions"] = json!([]))),
        ("L375", Box::new(|v| step_mut(v, "rheobase")["sweep"]["conditions"][2]["x"] = json!(205.0))),
        ("L375", Box::new(|v| step_mut(v, "rheobase")["sweep"]["conditions"][3]["expect"] = json!([]))),
        ("L381", Box::new(|v| step_mut(v, "intro")["instruments"][0]["traces"][0]["state"] = json!("h"))),
        ("L381", Box::new(|v| step_mut(v, "predict")["instruments"][1]["b"]["neuron"] = json!(5))),
        ("L381", Box::new(|v| v["instruments"][0]["pops"] = json!(["nope"]))),
        ("L382", Box::new(|v| step_mut(v, "learn")["instruments"][0]["bins"] = json!(0))),
        ("L382", Box::new(|v| step_mut(v, "intro")["instruments"][1]["t_ms"] = json!([500.0]))),
        ("L382", Box::new(|v| step_mut(v, "intro")["instruments"] = step_mut(v, "rheobase")["instruments"].clone())),
        ("L382", Box::new(|v| step_mut(v, "learn")["instruments"][1]["proj"] = json!("plastic"))),
        ("L383", Box::new(|v| step_mut(v, "intro")["instruments"][0]["overlays"][0]["label"] = json!(""))),
        ("L384", Box::new(|v| step_mut(v, "intro")["equations"][0]["component"] = json!("bionet.lif"))),
        ("L384", Box::new(|v| step_mut(v, "intro")["equations"][1]["ode"] = json!(1))),
        // probe decimation (PF6)
        ("L210", Box::new(|v| v["record"]["sample_every_ms"] = json!(0.0))),
        ("L210", Box::new(|v| v["record"]["probes"][0]["sample_every_ms"] = json!(-1.0))),
        ("L210", Box::new(|v| v["record"]["proj_probes"][0]["sample_every_ms"] = json!(0.0))),
        ("L210", Box::new(|v| step_mut(v, "learn")["sample_every_ms"] = json!(-0.5))),
        ("L211", Box::new(|v| v["record"]["probes"][0]["sample_every_ms"] = json!(1.0))), // crossing_period + reference on cell.v
        ("L212", Box::new(|v| {
            v["record"]["proj_probes"][0]["sample_every_ms"] = json!(1.0);
            step_mut(v, "learn")["extra_conditions"][0]["num"]["window"]["t_end_ms"] = json!(50.5);
        })),
        ("L212", Box::new(|v| {
            step_mut(v, "learn")["sample_every_ms"] = json!(1.0);
            step_mut(v, "learn")["extra_conditions"][0]["den"] = json!({"metric": "trace_at", "proj": "plastic", "t_ms": 2.5});
        })),
    ];
    for (want, f) in cases {
        let got = codes_after(f);
        assert!(got.contains(&want), "{want} missing from {got:?}");
    }
}

#[test]
fn relaxed_rules_and_negative_controls() {
    use serde_json::json;
    // A manipulation with only expect_proj, a challenge with only proj knobs, checkpoints and
    // challenges graded only by extensions are valid (the fixture has all four).
    assert_eq!(validate(&fixture()), vec![]);
    // Decimation on the grid with final-value metrics is fine (PF6): windows end at the run end.
    assert_eq!(codes_after(|v| v["record"]["proj_probes"][0]["sample_every_ms"] = json!(1.0)), Vec::<&str>::new());
    assert_eq!(codes_after(|v| {
        v["record"]["proj_probes"][0]["sample_every_ms"] = json!(1.0);
        step_mut(v, "learn")["extra_conditions"][0]["num"]["window"]["t_end_ms"] = json!(50.0);
        step_mut(v, "learn")["extra_conditions"][0]["den"] = json!({"metric": "trace_at", "proj": "plastic", "t_ms": 3.0});
    }), Vec::<&str>::new());
    // ... but each still needs something.
    assert!(codes_after(|v| step_mut(v, "learn")["expect_proj"] = json!([]))
        .contains(&"L323"));
    assert!(codes_after(|v| {
        let s = step_mut(v, "challenge");
        s["controls"] = json!({});
        s.as_object_mut().unwrap().remove("proj_solution");
    })
    .contains(&"L328"));
    assert!(codes_after(|v| step_mut(v, "challenge")["extra_conditions"] = json!([])).contains(&"L327"));
    assert!(codes_after(|v| {
        step_mut(v, "rheobase").as_object_mut().unwrap().remove("sweep");
        step_mut(v, "rheobase")["instruments"] = json!([]);
    })
    .contains(&"L329"));
    assert!(codes_after(|v| step_mut(v, "rheobase")["controls"] = step_mut(v, "challenge")["controls"].clone()).contains(&"L330"));
    // Protocol events at the same time keep file order; at_ms 0 is fine.
    assert_eq!(codes_after(|v| step_mut(v, "learn")["protocol"][0]["at_ms"] = json!(0.0)), Vec::<&str>::new());
}

#[test]
fn component_codes() {
    use serde_json::json;
    let irs = fixture_irs();
    let mut weight_param = irs.clone();
    weight_param[2].params.push(param("weight", 0.0, 1.0, true));
    let mut not_live = irs.clone();
    not_live[0].params[1].live = false;
    not_live[3].params[0].live = false;
    let mut slow = irs.clone();
    slow[0].max_dt_ms = 0.01;
    let mut one_ode = irs.clone();
    one_ode[0].odes.pop();
    let cases: Vec<(&str, Mutation, &[ComponentIr])> = vec![
        ("L402", Box::new(|v| step_mut(v, "learn")["controls"]["proj_visible"][0]["name"] = json!("tau")), &irs),
        ("L402", Box::new(|v| step_mut(v, "learn")["protocol"][1]["name"] = json!("tau")), &irs),
        ("L403", Box::new(|v| step_mut(v, "learn")["protocol"][0]["value"] = json!(50.0)), &irs),
        ("L403", Box::new(|v| step_mut(v, "learn")["controls"]["proj_changeable"][0]["max"] = json!(5.0)), &irs),
        ("L404", Box::new(|_| {}), &not_live),
        ("L409", Box::new(|_| {}), &weight_param),
        ("L410", Box::new(|v| v["record"]["proj_probes"][0]["state"] = json!("y_post")), &irs),
        ("L411", Box::new(|v| step_mut(v, "intro")["equations"][0]["ode"] = json!(7)), &irs),
        ("L412", Box::new(|_| {}), &not_live),
        ("L413", Box::new(|_| {}), &one_ode),
        ("L413", Box::new(|v| step_mut(v, "predict")["instruments"][0]["y"]["pop"] = json!("drive")), &irs),
        ("L414", Box::new(|_| {}), &slow),
    ];
    for (want, f, comps) in cases {
        let got = codes_ir_after(f, comps);
        assert!(got.contains(&want), "{want} missing from {got:?}");
    }
    // A sweep over a pop parameter is range-checked too.
    let got = codes_ir_after(
        |v| {
            let sw = &mut step_mut(v, "rheobase")["sweep"];
            sw.as_object_mut().unwrap().remove("proj");
            sw["pop"] = json!("cell");
            sw["name"] = json!("phi");
        },
        &irs,
    );
    assert!(got.contains(&"L403"), "{got:?}");
    // dt sweep values above max_dt.
    let got = codes_ir_after(
        |v| {
            let sw = &mut step_mut(v, "rheobase")["sweep"];
            sw.as_object_mut().unwrap().remove("proj");
            sw.as_object_mut().unwrap().remove("range");
            sw["name"] = json!("dt_ms");
            sw["values"] = json!([0.01, 0.1]);
            sw["conditions"] = json!([{"kind": "y_max", "test": {"op": "ge", "value": 0}}]);
        },
        &irs,
    );
    assert!(got.contains(&"L414"), "{got:?}");
}

// ---------------------------------------------------------------- run plans

#[test]
fn run_plan_slices_protocol() {
    let l = fixture();
    let s = l.step("learn").unwrap();
    let plan = l.run_plan(s, &Lesson::learner_solution(s), None).unwrap();
    // dt 0.01, 100 ms: 10000 steps; changes after 5000 (two, file order) and 8000 steps.
    assert_eq!(plan.total_steps, 10000);
    assert_eq!(plan.segments.iter().map(|g| g.steps).collect::<Vec<_>>(), vec![5000, 3000, 2000]);
    assert_eq!(plan.segments[0].then.len(), 2);
    assert_eq!(plan.segments[0].then[0].pop.as_deref(), Some("cell"));
    assert_eq!(plan.segments[0].then[1].proj.as_deref(), Some("electrode"));
    assert!(plan.segments[2].then.is_empty());
    assert!(matches!(plan.segments[1].then[0].command(), Command::SetParam { pop, name, value } if pop == "electrode" && name == "gain" && value == 1.0));
    // proj_setup and the learner's proj values are in the network; weight is ProjSpec.weight.
    let el = plan.network.projs.iter().find(|q| q.id == "electrode").unwrap();
    assert_eq!(el.weight, 300.0);
    let pl = plan.network.projs.iter().find(|q| q.id == "plastic").unwrap();
    assert_eq!(pl.params, vec![("a_plus".to_string(), 0.05)]);
    assert_eq!(plan.probes.len(), 3);
    assert!(matches!(&plan.probes[2], Command::Probe { pop, state, neurons } if pop == "plastic" && state == "w" && neurons.len() == 8));
    assert_eq!(l.probe_specs()[2].pop, "plastic");
    let mut r = SimResults::default();
    plan.stamp(&mut r);
    assert_eq!(r.applied.len(), 3);
    assert_eq!(r.dt_ms, Some(0.01));
    assert_eq!(r.seed, Some(3));
    assert_eq!(r.proj_param("electrode", "weight"), Some(300.0));
    assert_eq!(r.proj_param("plastic", "a_plus"), Some(0.05));
}

#[test]
fn run_plan_rounding_dt_and_sweep_points() {
    let mut l = fixture();
    let s = l.steps.iter_mut().find(|s| s.id == "learn").unwrap();
    s.dt_ms = Some(0.1);
    s.protocol = vec![
        ProtocolEvent { at_ms: 0.0, pop: Some("cell".into()), proj: None, name: "phi".into(), value: 2.0 },
        ProtocolEvent { at_ms: 0.05, pop: Some("cell".into()), proj: None, name: "phi".into(), value: 3.0 },
        ProtocolEvent { at_ms: 0.149, pop: Some("cell".into()), proj: None, name: "phi".into(), value: 4.0 },
    ];
    let s = l.step("learn").unwrap().clone();
    let plan = l.run_plan(&s, &Overrides::default(), None).unwrap();
    // k = 0, round_ties_away(0.5) = 1, round(1.49) = 1; 100 ms at dt 0.1 = 1000 steps.
    assert_eq!(plan.network.dt_ms, 0.1);
    assert_eq!(plan.total_steps, 1000);
    assert_eq!(plan.segments.iter().map(|g| (g.steps, g.then.len())).collect::<Vec<_>>(), vec![(0, 1), (1, 2), (999, 0)]);
    assert_eq!(l.run_steps(&s), 1000);
    // Sweep points: the swept value is applied last; dt and seed globals.
    let r = l.step("rheobase").unwrap();
    let p = l.run_plan(r, &Overrides::default(), Some(3)).unwrap();
    assert_eq!(p.network.projs[0].weight, 230.0);
    assert_eq!(p.network.dt_ms, 0.02);
    assert_eq!(p.total_steps, 5000);
    assert!(l.run_plan(r, &Overrides::default(), Some(7)).is_err());
    assert!(l.run_plan(&s, &Overrides::default(), Some(0)).is_err());
    let mut r2 = r.clone();
    let sw = r2.sweep.as_mut().unwrap();
    sw.proj = None;
    sw.range = None;
    sw.name = "seed".into();
    sw.values = vec![5.0, 6.0];
    assert_eq!(l.run_plan(&r2, &Overrides::default(), Some(1)).unwrap().network.seed, 6);
    let sw = r2.sweep.as_mut().unwrap();
    sw.name = "dt_ms".into();
    sw.values = vec![0.05, 0.025];
    let p = l.run_plan(&r2, &Overrides::default(), Some(1)).unwrap();
    assert_eq!((p.network.dt_ms, p.total_steps), (0.025, 4000));
}

// ---------------------------------------------------------------- grading

fn trace(pop: &str, state: &str, neuron: u32, samples: Vec<(f64, f32)>) -> ProbeTrace {
    ProbeTrace { pop: pop.into(), state: state.into(), neuron, samples }
}

/// A passing run of the fixture's "learn" step, recorded through its plan.
fn learn_run(l: &Lesson) -> SimResults {
    let s = l.step("learn").unwrap();
    let plan = l.run_plan(s, &Lesson::learner_solution(s), None).unwrap();
    let mut r = SimResults { duration_ms: 100.0, ..Default::default() };
    plan.stamp(&mut r);
    // cell 0 spikes: period 20 ms before 50 ms (crossings of v at 10, 30) ; 1 spike in [50, 80), 3 in [80, 100)
    r.spikes.insert("cell".into(), vec![(0, 10.0), (0, 30.0), (0, 60.0), (0, 85.0), (0, 90.0), (0, 95.0)]);
    let v0: Vec<(f64, f32)> = (0..1000).map(|k| {
        let t = k as f64 * 0.1;
        let up = (10.0..10.5).contains(&t) || (30.0..30.5).contains(&t);
        (t, if up { 20.0 } else { -65.0 })
    }).collect();
    r.probes.push(trace("cell", "v", 0, v0));
    r.probes.push(trace("cell", "v", 1, vec![(0.0, -65.0)]));
    r.probes.push(trace("cell", "m", 0, vec![(0.0, 0.05)]));
    for n in 0..8u32 {
        let end = if n < 6 { 1.0 } else { 0.05 };
        r.probes.push(trace("plastic", "w", n, vec![(0.0, 0.5), (99.0, end)]));
    }
    r
}

fn reference_ctx(l: &Lesson) -> CheckContext {
    let mut ctx = CheckContext::default();
    // v of cell 0 at a few times (exactly the recorded trace) and the onset curve of the sweep.
    ctx.references.insert("book/reference/out/fig4_11.csv".into(), RefTable::parse("t,v\n0,-65\n5,-65\n10.2,20\n20,-65\n").unwrap());
    ctx.references.insert("book/reference/out/fig4_10.csv".into(), RefTable::parse("i,spikes\n200,0\n220,0\n230,1\n240,2\n260,4\n").unwrap());
    assert_eq!(CheckContext::reference_paths(l).len(), ctx.references.len());
    ctx
}

#[test]
fn grading_learn_step_with_extensions() {
    let l = fixture();
    let ctx = reference_ctx(&l);
    let mut res = LessonResults::default();
    res.runs.insert("learn".into(), learn_run(&l));
    let rep = check_with(&l, &res, &ctx);
    let s = rep.steps.iter().find(|s| s.step_id == "learn").unwrap();
    assert_eq!(s.outcome, Outcome::Passed, "{s:#?}");
    // proj setup, proj control, 3 protocol checks, expect_proj, 5 extra conditions
    assert_eq!(s.conditions.len(), 2 + 3 + 1 + 5, "{s:#?}");
    // Without reference data the reference condition fails, everything else holds.
    let rep = check(&l, &res);
    let s = rep.steps.iter().find(|s| s.step_id == "learn").unwrap();
    assert_eq!(s.outcome, Outcome::Failed);
    let bad: Vec<&ConditionReport> = s.conditions.iter().filter(|c| !c.passed).collect();
    assert_eq!(bad.len(), 1);
    assert!(bad[0].error.as_deref().unwrap().contains("reference data not loaded"));
    // A runner that ignored the protocol fails the step.
    let mut r = learn_run(&l);
    r.applied.pop();
    res.runs.insert("learn".into(), r);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "learn").unwrap();
    assert_eq!(s.outcome, Outcome::Failed);
    assert!(s.conditions.iter().any(|c| !c.passed && c.error.as_deref() == Some("protocol change not applied by the runner")));
    // Wrong learner value for the projection knob.
    let mut r = learn_run(&l);
    r.proj_params.iter_mut().find(|p| p.name == "a_plus").unwrap().value = 0.02;
    res.runs.insert("learn".into(), r);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "learn").unwrap();
    assert_eq!(s.outcome, Outcome::Failed);
    // proj_setup tampered.
    let mut r = learn_run(&l);
    r.proj_params.iter_mut().find(|p| p.proj == "electrode" && p.name == "weight").unwrap().value = 1.0;
    res.runs.insert("learn".into(), r);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "learn").unwrap();
    assert_eq!(s.outcome, Outcome::Failed);
    // Weights that did not grow fail the ratio.
    let mut r = learn_run(&l);
    for p in r.probes.iter_mut().filter(|p| p.pop == "plastic") {
        p.samples[1].1 = 0.5;
    }
    res.runs.insert("learn".into(), r);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "learn").unwrap();
    let ratio = s.conditions.iter().find(|c| c.description.starts_with("(trace_last")).unwrap();
    assert_eq!((ratio.measured, ratio.passed), (Some(1.0), false));
}

fn sweep_runs(l: &Lesson, counts: &[usize]) -> Vec<SimResults> {
    let s = l.step("rheobase").unwrap();
    counts
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let plan = l.run_plan(s, &Overrides::default(), Some(i)).unwrap();
            let mut r = SimResults { duration_ms: 100.0, ..Default::default() };
            plan.stamp(&mut r);
            r.spikes.insert("cell".into(), (0..n).map(|k| (0u32, 10.0 + k as f64)).collect());
            r
        })
        .collect()
}

#[test]
fn grading_sweep_step() {
    let l = fixture();
    let ctx = reference_ctx(&l);
    let mut res = LessonResults::default();
    // weights 200..260: counts 0 0 0 1 2 3 4 -> crossing at 230
    res.sweeps.insert("rheobase".into(), sweep_runs(&l, &[0, 0, 0, 1, 2, 3, 4]));
    let rep = check_with(&l, &res, &ctx);
    let s = rep.steps.iter().find(|s| s.step_id == "rheobase").unwrap();
    assert_eq!(s.outcome, Outcome::Passed, "{s:#?}");
    let sw = s.sweep.as_ref().unwrap();
    assert_eq!(sw.label, "spikes vs stimulus");
    assert_eq!(sw.y, vec![Some(0.0), Some(0.0), Some(0.0), Some(1.0), Some(2.0), Some(3.0), Some(4.0)]);
    assert_eq!(s.conditions.len(), 1 + 5);
    assert_eq!(s.conditions[1].measured, Some(230.0));
    // Onset too late.
    res.sweeps.insert("rheobase".into(), sweep_runs(&l, &[0, 0, 0, 0, 0, 1, 2]));
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "rheobase").unwrap();
    assert_eq!(s.outcome, Outcome::Failed);
    // Wrong number of points, or a point run with the wrong value, fails the integrity check.
    res.sweeps.insert("rheobase".into(), sweep_runs(&l, &[0, 0, 0, 1, 2, 3]));
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "rheobase").unwrap();
    assert!(!s.conditions[0].passed);
    let mut runs = sweep_runs(&l, &[0, 0, 0, 1, 2, 3, 4]);
    runs[2].proj_params.iter_mut().find(|p| p.proj == "electrode" && p.name == "weight").unwrap().value = 999.0;
    res.sweeps.insert("rheobase".into(), runs);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "rheobase").unwrap();
    assert!(!s.conditions[0].passed);
    assert!(s.conditions[0].error.as_deref().unwrap().starts_with("point 2: sweep electrode.weight = 220"), "{:?}", s.conditions[0]);
    // A run without dt recorded fails (the step overrides dt).
    let mut runs = sweep_runs(&l, &[0, 0, 0, 1, 2, 3, 4]);
    runs[0].dt_ms = None;
    res.sweeps.insert("rheobase".into(), runs);
    let s = check_with(&l, &res, &ctx).steps.into_iter().find(|s| s.step_id == "rheobase").unwrap();
    assert!(!s.conditions[0].passed);
    // Missing sweep results.
    res.sweeps.clear();
    let rep = check_with(&l, &res, &ctx);
    assert_eq!(rep.steps.iter().find(|s| s.step_id == "rheobase").unwrap().outcome, Outcome::Missing);
    assert!(!rep.passed);
}

#[test]
fn grading_observe_and_report_json() {
    let l = fixture();
    let mut res = LessonResults::default();
    res.answers.insert("predict".into(), LearnerAnswer::Numeric(1.0));
    res.runs.insert("predict".into(), learn_run(&l));
    let rep = check(&l, &res);
    let s = rep.steps.iter().find(|s| s.step_id == "predict").unwrap();
    assert_eq!(s.outcome, Outcome::Passed);
    assert_eq!(s.observed.len(), 1);
    assert_eq!(s.observed[0].measured, Some(-65.0));
    // Reports and results serialise; old reports have no "sweep" key.
    let text = serde_json::to_string(&rep).unwrap();
    assert!(!text.contains("\"sweep\""));
    // (serde_json float parsing is not bit-exact for every f64, so compare the exact fields.)
    let back: LessonResults = serde_json::from_str(&serde_json::to_string(&res).unwrap()).unwrap();
    let (a, b) = (&back.runs["predict"], &res.runs["predict"]);
    assert_eq!((&a.applied, &a.proj_params, a.dt_ms, a.seed), (&b.applied, &b.proj_params, b.dt_ms, b.seed));
    assert_eq!(back.answers, res.answers);
    let old: LessonResults = serde_json::from_str(r#"{"runs":{},"answers":{}}"#).unwrap();
    assert!(old.sweeps.is_empty());
}

// ---------------------------------------------------------------- bionet-ref playthroughs

/// Execute a run plan on bionet-ref exactly as a runner must (D-F6), recording like engine frames.
fn run_plan_on_ref(l: &Lesson, plan: &RunPlan) -> SimResults {
    let irs = bionet_ref::builtin::all();
    let mut eng = RefEngine::build(&plan.network, &irs).expect("build");
    let specs = l.probe_specs();
    let ids: Vec<ProbeId> = specs.iter().map(|p| eng.add_probe(&p.pop, &p.state, &p.neurons).expect("probe")).collect();
    for seg in &plan.segments {
        eng.run(seg.steps);
        for s in &seg.then {
            eng.set_param(s.target(), &s.name, s.value).expect("set_param");
        }
    }
    let dt = plan.network.dt_ms;
    let mut r = SimResults { duration_ms: plan.duration_ms, ..Default::default() };
    plan.stamp(&mut r);
    for s in eng.spikes() {
        let pop = plan.network.pops[s.pop as usize].id.clone();
        r.spikes.entry(pop).or_default().push((s.neuron, (s.step + 1) as f64 * dt));
    }
    for (p, id) in specs.iter().zip(&ids) {
        let samples = eng.probe_samples(*id);
        let k = p.neurons.len();
        for (col, &neuron) in p.neurons.iter().enumerate() {
            let key = format!("{}.{}", p.pop, p.state);
            let tr = samples
                .chunks(k)
                .enumerate()
                .filter(|(m, _)| plan.keeps(&key, *m as u64 + 1))
                .map(|(m, row)| ((m as u64 + 1) as f64 * dt, row[col] as f32))
                .collect();
            r.probes.push(ProbeTrace { pop: p.pop.clone(), state: p.state.clone(), neuron, samples: tr });
        }
    }
    r
}

const REF_LESSON: &str = r#"{
  "schema": 1, "id": "bionet.test.ext_ref", "title": "Rheobase and a current step on bionet-ref", "version": "0.1.0",
  "summary": "Sweep and protocol playthrough.",
  "misconception": {"statement": "s", "why_plausible": "w", "correct_view": "c", "how_attacked": "h"},
  "learning_goals": ["g"], "components": ["bionet.lif"], "references": ["r"],
  "network": {"dt_ms": 0.1, "seed": 1, "pops": [{"id": "cell", "size": 1, "component": "bionet.lif",
    "params": [["tau_m", 20.0], ["c_m", 250.0], ["v_rest", -65.0], ["v_reset", -70.0], ["v_th", -50.0], ["t_ref", 2.0], ["i_e", 0.0]]}],
    "projs": []},
  "record": {"duration_ms": 500.0, "probes": [{"pop": "cell", "state": "v", "neurons": [0]}]},
  "steps": [
    {"id": "guess", "title": "Guess", "body": {"type": "prediction", "prompt": "Rheobase?",
      "answer": {"kind": "numeric", "value": 187.5, "tol": 10, "unit": "pA"}, "explanation": "(v_th - v_rest)/R"}},
    {"id": "fi", "title": "Sweep", "body": {"type": "checkpoint", "conditions": [], "on_fail": "f", "explanation": "e"},
     "sweep": {"pop": "cell", "name": "i_e", "range": {"from": 170.0, "to": 210.0, "n": 9},
       "y": {"metric": "spike_count", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 500.0}},
       "conditions": [
         {"kind": "crossing_x", "level": 1.0, "test": {"op": "approx", "value": 187.5, "tol": 9.375}},
         {"kind": "monotonic", "direction": "increasing", "test": {"op": "le", "value": 0}},
         {"kind": "y_at", "x": 185.0, "test": {"op": "approx", "value": 0, "tol": 0}}]}},
    {"id": "step_on", "title": "Switch the current on at 100 ms", "body": {"type": "checkpoint",
      "conditions": [{"query": {"metric": "spike_count", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}},
                      "test": {"op": "approx", "value": 0, "tol": 0}}],
      "on_fail": "f", "explanation": "e"},
     "protocol": [{"at_ms": 100.0, "pop": "cell", "name": "i_e", "value": 400.0}],
     "extra_conditions": [
       {"kind": "metric", "query": {"metric": "trace_min", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}},
        "test": {"op": "approx", "value": -65.0, "tol": 1e-4}},
       {"kind": "metric", "query": {"metric": "trace_at", "pop": "cell", "t_ms": 100.0}, "test": {"op": "approx", "value": -65.0, "tol": 1e-4}},
       {"kind": "metric", "query": {"metric": "trace_at", "pop": "cell", "t_ms": 100.1}, "test": {"op": "gt", "value": -65.0}},
       {"kind": "metric", "query": {"metric": "crossing_count", "pop": "cell", "level": -50.5, "window": {"t_start_ms": 100.0, "t_end_ms": 500.0}},
        "test": {"op": "ge", "value": 5}},
       {"kind": "ratio",
        "num": {"metric": "mean_rate", "pop": "cell", "window": {"t_start_ms": 300.0, "t_end_ms": 500.0}},
        "den": {"metric": "mean_rate", "pop": "cell", "window": {"t_start_ms": 100.0, "t_end_ms": 300.0}},
        "test": {"op": "between", "lo": 0.8, "hi": 1.25}},
       {"kind": "metric", "query": {"metric": "isi_mean", "pop": "cell", "window": {"t_start_ms": 100.0, "t_end_ms": 500.0}},
        "test": {"op": "approx", "value": 17.6, "tol": 0.2}}]},
    {"id": "r", "title": "R", "body": {"type": "reflection", "prompt": "?", "model_answer": "a"}}
  ]
}"#;

#[test]
fn ref_playthrough_sweep_and_protocol() {
    let l = Lesson::from_json(REF_LESSON).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(validate_with_components(&l, &bionet_ref::builtin::all()), vec![]);
    let mut res = LessonResults::default();
    res.answers.insert("guess".into(), LearnerAnswer::Numeric(190.0));
    res.answers.insert("r".into(), LearnerAnswer::Text("leak".into()));
    let fi = l.step("fi").unwrap();
    let n = fi.sweep.as_ref().unwrap().points().len();
    let runs: Vec<SimResults> = (0..n).map(|i| run_plan_on_ref(&l, &l.run_plan(fi, &Overrides::default(), Some(i)).unwrap())).collect();
    res.sweeps.insert("fi".into(), runs);
    let st = l.step("step_on").unwrap();
    res.runs.insert("step_on".into(), run_plan_on_ref(&l, &l.run_plan(st, &Overrides::default(), None).unwrap()));
    let rep = check(&l, &res);
    assert!(rep.passed, "{rep:#?}");
    let sw = rep.steps[1].sweep.as_ref().unwrap();
    // No spike up to the rheobase 187.5 pA, spikes from 190 pA on.
    assert_eq!(&sw.y[..4], &[Some(0.0), Some(0.0), Some(0.0), Some(0.0)]);
    assert!(sw.y[4].unwrap() >= 1.0, "{sw:?}");
    // The step change: nothing before step 1000, the first spike exactly where the closed form
    // puts it after the change (t = 100 + tau ln(RI / (RI - 15)), RI = 32 mV -> 112.6 ms).
    let run = &res.runs["step_on"];
    let first = run.spikes["cell"].iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
    let want = 100.0 + 20.0 * (32.0f64 / 17.0).ln();
    assert!((first - want).abs() <= 0.1 + 1e-9, "first spike {first}, closed form {want}");
}

/// Probe decimation (PF6): the same run recorded at every step and with `sample_every_ms`; values
/// on the grid and final values are identical, the trace is about 3/k as long.
#[test]
fn ref_playthrough_decimated() {
    let mut v: serde_json::Value = serde_json::from_str(REF_LESSON).unwrap();
    v["steps"].as_array_mut().unwrap().retain(|s| s["id"] != "fi");
    let st = v["steps"].as_array_mut().unwrap().iter_mut().find(|s| s["id"] == "step_on").unwrap();
    st["extra_conditions"] = serde_json::json!([
        {"kind": "metric", "query": {"metric": "trace_at", "pop": "cell", "t_ms": 100.0}, "test": {"op": "approx", "value": -65.0, "tol": 1e-4}},
        {"kind": "metric", "query": {"metric": "trace_at", "pop": "cell", "t_ms": 250.0}, "test": {"op": "lt", "value": 0.0}},
        {"kind": "metric", "query": {"metric": "trace_last", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 500.0}}, "test": {"op": "lt", "value": 0.0}},
        {"kind": "metric", "query": {"metric": "trace_last", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 330.0}}, "test": {"op": "lt", "value": 0.0}},
        {"kind": "metric", "query": {"metric": "trace_first", "pop": "cell", "window": {"t_start_ms": 120.0, "t_end_ms": 500.0}}, "test": {"op": "lt", "value": 0.0}},
        {"kind": "metric", "query": {"metric": "trace_min", "pop": "cell", "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}}, "test": {"op": "approx", "value": -65.0, "tol": 1e-4}}]);
    let full = Lesson::from_json(&v.to_string()).unwrap();
    v["record"]["probes"][0]["sample_every_ms"] = serde_json::json!(10.0);
    let dec = Lesson::from_json(&v.to_string()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(validate_with_components(&dec, &bionet_ref::builtin::all()), vec![]);
    let step = full.step("step_on").unwrap();
    let pf = full.run_plan(step, &Overrides::default(), None).unwrap();
    let pd = dec.run_plan(dec.step("step_on").unwrap(), &Overrides::default(), None).unwrap();
    assert_eq!(pf.every("cell.v"), 1);
    assert_eq!(pd.every("cell.v"), 100);
    assert!(pd.notes.is_empty() && pf.notes.is_empty());
    let (rf, rd) = (run_plan_on_ref(&full, &pf), run_plan_on_ref(&dec, &pd));
    assert_eq!(rf.probes[0].samples.len(), 5000);
    assert_eq!(rd.probes[0].samples.len() as u64, bionet_lesson::sampling::kept_count(100, 5000));
    assert!(rd.probes[0].samples.len() < 160);
    assert_eq!(rd.sample_every.get("cell.v"), Some(&100));
    assert_eq!(rf.spikes, rd.spikes);
    let measured = |l: &Lesson, r: &SimResults| {
        let mut res = LessonResults::default();
        res.runs.insert("step_on".into(), r.clone());
        res.answers.insert("guess".into(), LearnerAnswer::Numeric(190.0));
        res.answers.insert("r".into(), LearnerAnswer::Text("t".into()));
        let rep = check(l, &res);
        let s = rep.steps.into_iter().find(|s| s.step_id == "step_on").unwrap();
        assert_eq!(s.outcome, Outcome::Passed, "{s:#?}");
        s.conditions.iter().map(|c| c.measured).collect::<Vec<_>>()
    };
    let (mf, md) = (measured(&full, &rf), measured(&dec, &rd));
    assert_eq!(mf, md, "decimated values on the grid must equal the full recording");
}

/// The automatic sample cap (PF6): a big probe without sample_every_ms on a long run is
/// decimated with a note; an explicit value is honoured and silences the cap.
#[test]
fn run_plan_auto_sample_cap() {
    let mut v: serde_json::Value = serde_json::from_str(REF_LESSON).unwrap();
    v["network"]["pops"][0]["size"] = serde_json::json!(1000);
    v["record"]["probes"][0]["neurons"] = serde_json::json!((0..1000).collect::<Vec<u32>>());
    v["record"]["duration_ms"] = serde_json::json!(10000.0); // 1e5 steps x 1000 values = 1e8 > cap
    let l: Lesson = serde_json::from_value(v.clone()).unwrap();
    let st = l.step("step_on").unwrap();
    let p = l.run_plan(st, &Overrides::default(), None).unwrap();
    assert_eq!(p.sampling.len(), 1);
    assert!(p.sampling[0].auto && p.sampling[0].every >= 4, "{:?}", p.sampling);
    let kept = bionet_lesson::sampling::kept_count(p.sampling[0].every, p.total_steps) * 1000;
    assert!(kept <= AUTO_SAMPLE_CAP, "{kept}");
    assert_eq!(p.notes.len(), 1);
    assert!(p.notes[0].contains("sample_every_ms"), "{}", p.notes[0]);
    // A short step stays at every step.
    v["steps"][2]["run_ms"] = serde_json::json!(500.0);
    let l: Lesson = serde_json::from_value(v.clone()).unwrap();
    let p = l.run_plan(l.step("step_on").unwrap(), &Overrides::default(), None).unwrap();
    assert_eq!((p.every("cell.v"), p.notes.len()), (1, 0));
    // Lesson default: explicit, no note.
    v["steps"][2].as_object_mut().unwrap().remove("run_ms");
    v["record"]["sample_every_ms"] = serde_json::json!(1.0);
    let l: Lesson = serde_json::from_value(v).unwrap();
    let p = l.run_plan(l.step("step_on").unwrap(), &Overrides::default(), None).unwrap();
    assert_eq!((p.every("cell.v"), p.sampling[0].auto, p.notes.len()), (10, false, 0));
}

// ---- LI3: instrument fields the app reads (phase ranges/seeds, sweep_curve, bifurcation scan, gating) ----

fn with_lesson_instrument(ins: serde_json::Value) -> impl FnOnce(&mut serde_json::Value) {
    move |v| v["instruments"] = serde_json::json!([ins])
}

#[test]
fn li3_app_shapes_parse_and_roundtrip() {
    use serde_json::json;
    let shapes = vec![
        json!({"kind": "phase", "x": {"pop": "cell", "state": "v", "neuron": 0}, "y": {"pop": "cell", "state": "m", "neuron": 0},
               "nullclines": true, "vector_field": true, "fixed_points": true,
               "x_range": [-2.5, 2.5], "y_range": [-1.0, 3.0], "seeds": [[0.0, 0.0], [1.0, -0.5]], "hybrid": false}),
        json!({"kind": "sweep_curve", "pop": "cell", "name": "i_e", "range": {"from": 0.0, "to": 10.0, "n": 11},
               "measure": "rate", "duration_ms": 500.0, "window_from_ms": 100.0}),
        json!({"kind": "sweep_curve", "pop": "cell", "name": "i_e", "values": [1.0, 2.0, 3.0], "measure": "count"}),
        json!({"kind": "bifurcation", "pop": "cell", "state": "v", "param": "i_e",
               "range": {"from": -1.0, "to": 1.0, "n": 21}, "y": "m"}),
        json!({"kind": "gating", "pop": "cell", "x": "v", "x_range": [-100.0, 50.0], "tau": true}),
        json!({"kind": "gating", "pop": "cell"}),
    ];
    for s in shapes {
        let ins: Instrument = serde_json::from_value(s.clone()).unwrap_or_else(|e| panic!("{s}: {e}"));
        assert_eq!(serde_json::to_value(&ins).unwrap(), s, "roundtrip");
    }
    let g: Instrument = serde_json::from_value(json!({"kind": "gating", "pop": "cell"})).unwrap();
    assert_eq!(g.kind(), "gating");
    // Defaults: hybrid true, measure isi_rate; neither is serialised.
    let p: Instrument = serde_json::from_value(json!({"kind": "phase", "x": {"pop": "cell", "state": "v", "neuron": 0},
        "y": {"pop": "cell", "state": "m", "neuron": 0}})).unwrap();
    assert!(matches!(p, Instrument::Phase { hybrid: true, .. }));
    // Unknown fields are still rejected.
    for bad in [
        json!({"kind": "gating", "pop": "cell", "states": ["m"]}),
        json!({"kind": "sweep_curve", "colour": "red"}),
        json!({"kind": "bifurcation", "pop": "cell", "state": "v", "zoom": 2}),
        json!({"kind": "phase", "x": {"pop": "cell", "state": "v", "neuron": 0}, "y": {"pop": "cell", "state": "m", "neuron": 0}, "extra": 1}),
        json!({"kind": "sweep_curve", "measure": "median"}),
    ] {
        assert!(serde_json::from_value::<Instrument>(bad.clone()).is_err(), "{bad}");
    }
}

#[test]
fn li3_valid_instruments_pass() {
    use serde_json::json;
    let irs = fixture_irs();
    let ok = [
        json!({"kind": "phase", "x": {"pop": "cell", "state": "v", "neuron": 0}, "y": {"pop": "cell", "state": "m", "neuron": 0},
               "x_range": [-90.0, 50.0], "y_range": [0.0, 1.0], "seeds": [[-65.0, 0.1]], "hybrid": false}),
        json!({"kind": "sweep_curve", "pop": "cell", "name": "i_e", "range": {"from": 0.0, "to": 10.0, "n": 11}, "duration_ms": 80.0, "window_from_ms": 20.0}),
        json!({"kind": "sweep_curve", "pop": "cell", "name": "i_e", "values": [1.0, 2.0]}),
        json!({"kind": "bifurcation", "pop": "cell", "state": "v", "param": "i_e", "range": {"from": 0.0, "to": 10.0, "n": 11}}),
        json!({"kind": "gating", "pop": "cell", "x": "v", "x_range": [-100.0, 50.0], "tau": true}),
        json!({"kind": "gating", "pop": "cell"}),
    ];
    for ins in ok {
        let mut v = fixture_value();
        with_lesson_instrument(ins.clone())(&mut v);
        let l: Lesson = serde_json::from_value(v).unwrap();
        assert_eq!(validate(&l), vec![], "{ins}");
        let errs = validate_with_components(&l, &irs);
        assert_eq!(errs, vec![], "{ins}");
    }
}

#[test]
fn li3_new_codes() {
    use serde_json::json;
    let cell = json!({"pop": "cell", "state": "v", "neuron": 0});
    let ph = |extra: serde_json::Value| {
        let mut p = json!({"kind": "phase", "x": cell, "y": {"pop": "cell", "state": "m", "neuron": 0}});
        for (k, val) in extra.as_object().unwrap() {
            p[k] = val.clone();
        }
        p
    };
    let sc = |extra: serde_json::Value| {
        let mut p = json!({"kind": "sweep_curve", "pop": "cell", "name": "i_e", "range": {"from": 0.0, "to": 1.0, "n": 5}});
        for (k, val) in extra.as_object().unwrap() {
            p[k] = val.clone();
        }
        p
    };
    let bf = |extra: serde_json::Value| {
        let mut p = json!({"kind": "bifurcation", "pop": "cell", "state": "v", "param": "i_e", "range": {"from": 0.0, "to": 1.0, "n": 5}});
        for (k, val) in extra.as_object().unwrap() {
            p[k] = val.clone();
        }
        p
    };
    let cases: Vec<(&str, serde_json::Value)> = vec![
        ("L385", ph(json!({"x_range": [1.0, 1.0]}))),
        ("L385", ph(json!({"y_range": [2.0, -2.0]}))),
        ("L385", ph(json!({"seeds": vec![[0.0, 0.0]; 17]}))),
        ("L386", sc(json!({"name": null}))),
        ("L386", sc(json!({"pop": null}))),
        ("L386", sc(json!({"values": [1.0, 2.0]}))),
        ("L386", sc(json!({"range": null}))),
        ("L386", sc(json!({"range": {"from": 0.0, "to": 1.0, "n": 1}}))),
        ("L386", sc(json!({"range": {"from": 0.0, "to": 1.0, "n": 201}}))),
        ("L386", sc(json!({"duration_ms": 0.0}))),
        ("L386", sc(json!({"duration_ms": 50.0, "window_from_ms": 50.0}))),
        ("L386", json!({"kind": "sweep_curve", "duration_ms": 50.0})),
        ("L381", sc(json!({"pop": "nope"}))),
        ("L382", json!({"kind": "sweep_curve"})),
        ("L382", json!({"kind": "bifurcation", "pop": "cell", "state": "v"})),
        ("L387", bf(json!({"param": null}))),
        ("L387", bf(json!({"range": null}))),
        ("L387", bf(json!({"range": {"from": 1.0, "to": 1.0, "n": 5}}))),
        ("L387", bf(json!({"range": {"from": 0.0, "to": 1.0, "n": 1}}))),
        ("L387", bf(json!({"y": "v"}))),
        ("L387", json!({"kind": "bifurcation", "pop": "cell", "state": "v", "y": "m"})),
        ("L381", bf(json!({"pop": "nope"}))),
        ("L388", json!({"kind": "gating", "pop": "cell", "x_range": [3.0, 1.0]})),
        ("L388", json!({"kind": "gating", "pop": "cell", "x": ""})),
        ("L381", json!({"kind": "gating", "pop": "nope"})),
    ];
    for (want, ins) in cases {
        let got = codes_after(with_lesson_instrument(ins.clone()));
        assert!(got.contains(&want), "{want} missing from {got:?} for {ins}");
    }
    // IR level.
    let irs = fixture_irs();
    let ir_cases: Vec<(&str, serde_json::Value)> = vec![
        ("L402", bf(json!({"param": "nope"}))),
        ("L402", sc(json!({"name": "nope"}))),
        ("L387", bf(json!({"state": "zz"}))),
        ("L387", bf(json!({"y": "zz"}))),
        ("L388", json!({"kind": "gating", "pop": "cell", "x": "zz"})),
    ];
    for (want, ins) in ir_cases {
        let got = codes_ir_after(with_lesson_instrument(ins.clone()), &irs);
        assert!(got.contains(&want), "{want} missing from {got:?} for {ins}");
    }
    // Gating needs ODEs.
    let mut no_odes = irs.clone();
    no_odes[0].odes.clear();
    let got = codes_ir_after(with_lesson_instrument(json!({"kind": "gating", "pop": "cell"})), &no_odes);
    assert!(got.contains(&"L388"), "{got:?}");
}
