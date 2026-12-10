use crate::common::*;
use bionet_doc::validate::delay_steps;
use bionet_doc::*;
use serde_json::json;

#[test]
fn sample_compiles_exactly() {
    let c = sample_document().compile(&catalog()).unwrap();
    assert_eq!(
        serde_json::to_value(&c.spec).unwrap(),
        json!({
            "dt_ms": 0.1,
            "seed": 42,
            "pops": [
                {"id": "exc", "size": 100, "component": "test.lif",
                 "params": [["tau_m", 15.0], ["v_rest", -65.0], ["v_reset", -65.0], ["v_th", -50.0], ["c_m", 250.0], ["t_ref", 2.0]]},
                {"id": "poisson_in", "size": 50, "component": "test.poisson", "params": [["rate", 0.02]]}
            ],
            "projs": [
                {"id": "in_to_exc", "pre": "poisson_in", "post": "exc", "synapse": "test.exp_syn",
                 "conn": {"FixedProb": 0.1}, "weight": 50.0, "delay_ms": 1.5, "params": [["tau_syn", 5.0]]}
            ]
        })
    );
    assert_eq!(c.components, vec!["test.exp_syn", "test.lif", "test.poisson"]);
    assert_eq!(c.rasters.len(), 1);
    assert_eq!(
        (c.rasters[0].instrument.as_str(), c.rasters[0].pop.as_str(), c.rasters[0].port.as_str()),
        ("raster_exc", "exc", "spikes")
    );
    assert_eq!(c.probes.len(), 1);
    let p = &c.probes[0];
    assert_eq!((p.instrument.as_str(), p.pop.as_str(), p.state.as_str()), ("vprobe_exc", "exc", "v"));
    assert_eq!(p.neurons, vec![0, 1, 2]);
    match p.to_proto() {
        bionet_proto::Command::Probe { pop, state, neurons } => {
            assert_eq!(pop, "exc");
            assert_eq!(state, "v");
            assert_eq!(neurons, vec![0, 1, 2]);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(c.duration_ms, 1000.0);
    assert_eq!(c.source_hash, sample_document().content_hash());
}

fn errs(d: &Document) -> Vec<DocError> {
    d.compile(&catalog()).unwrap_err()
}

#[test]
fn collects_all_errors() {
    let mut d = sample_document();
    d.populations.get_mut("exc").unwrap().size = 0;
    d.populations.insert("ghost".into(), pop("G", "test.missing", 1, &[]));
    d.populations.get_mut("poisson_in").unwrap().params.insert("bogus".into(), 1.0);
    let e = errs(&d);
    assert!(e.contains(&DocError::ZeroSize { node: "exc".into() }), "{e:?}");
    assert!(e.iter().any(|x| matches!(x, DocError::UnknownComponent { node, .. } if node == "ghost")), "{e:?}");
    assert!(e.contains(&DocError::UnknownParam { node: "poisson_in".into(), param: "bogus".into() }), "{e:?}");
    assert!(e.len() >= 3);
}

#[test]
fn param_out_of_range() {
    let mut d = sample_document();
    d.populations.get_mut("exc").unwrap().params.insert("tau_m".into(), 500.0);
    let e = errs(&d);
    assert!(e.iter().any(|x| matches!(x,
        DocError::ParamOutOfRange { param, value, min: Some(lo), max: Some(hi), .. }
        if param == "tau_m" && *value == 500.0 && *lo == 1.0 && *hi == 200.0)), "{e:?}");
}

#[test]
fn dt_too_large() {
    let mut d = sample_document();
    d.sim.dt_ms = 1.0;
    let e = errs(&d);
    let has = |c: &str| e.iter().any(|x| matches!(x, DocError::DtTooLarge { component, .. } if component == c));
    assert!(has("test.lif"), "{e:?}");
    assert!(has("test.exp_syn"), "{e:?}");
    assert!(!has("test.poisson"), "{e:?}");
}

#[test]
fn one_to_one_size_mismatch() {
    let mut d = sample_document();
    d.projections.get_mut("in_to_exc").unwrap().conn = Connectivity::OneToOne;
    assert!(errs(&d).iter().any(|x| matches!(x, DocError::ConnectivityInvalid { .. })));
    d.projections.get_mut("in_to_exc").unwrap().conn = Connectivity::FixedInDegree { k: 60 };
    assert!(errs(&d).iter().any(|x| matches!(x, DocError::ConnectivityInvalid { .. })));
}

#[test]
fn recurrent_in_degree_excludes_self_even_through_group_ports() {
    let mut d = group_document();
    let mut link = proj(ep("core", "out"), ep("exc", "i_syn"), "test.exp_syn");
    link.conn = Connectivity::FixedInDegree { k: 100 };
    d.projections.insert("recurrent".into(), link);
    let e = errs(&d);
    assert!(e.iter().any(|x| matches!(x,
        DocError::ConnectivityInvalid { projection, reason }
        if projection == "recurrent" && reason.contains("99"))), "{e:?}");
    d.projections.get_mut("recurrent").unwrap().conn = Connectivity::FixedInDegree { k: 99 };
    assert!(d.compile(&catalog()).is_ok());
    d.projections.get_mut("recurrent").unwrap().pre = ep("poisson_in", "spikes");
    d.projections.get_mut("recurrent").unwrap().conn = Connectivity::FixedInDegree { k: 50 };
    assert!(d.compile(&catalog()).is_ok());
}

#[test]
fn probe_neuron_out_of_range_on_compile() {
    let mut d = sample_document();
    d.populations.get_mut("exc").unwrap().size = 2;
    let e = errs(&d);
    assert!(e.iter().any(|x| matches!(x, DocError::NeuronOutOfRange { neuron: 2, size: 2, .. })), "{e:?}");
}

#[test]
fn dangling_projection_on_compile() {
    let mut d = sample_document();
    d.populations.remove("poisson_in");
    let e = errs(&d);
    assert!(
        e.contains(&DocError::DanglingReference { from: "in_to_exc".into(), to: "poisson_in".into() }),
        "{e:?}"
    );
}

#[test]
fn compile_deterministic() {
    let d = sample_document();
    let a = serde_json::to_string(&d.compile(&catalog()).unwrap().spec).unwrap();
    let b = serde_json::to_string(&d.compile(&catalog()).unwrap().spec).unwrap();
    assert_eq!(a, b);
}

#[test]
fn delay_steps_rounding() {
    assert_eq!(delay_steps(0.04, 0.1), 0.0);
    assert_eq!(delay_steps(0.05, 0.1), 1.0);
    assert_eq!(delay_steps(0.15, 0.1), 1.0);
    assert_eq!(delay_steps(0.25, 0.1), 3.0);
    assert_eq!(delay_steps(1.5, 0.1), 15.0);
}

fn has_invalid(e: &[DocError], w: &str) -> bool {
    e.iter().any(|x| matches!(x, DocError::InvalidValue { what, .. } if what == w))
}

#[test]
fn delay_too_short_on_compile() {
    let mut d = sample_document();
    for v in [0.04, 0.0] {
        d.projections.get_mut("in_to_exc").unwrap().delay_ms = v;
        assert!(has_invalid(&errs(&d), "projections.in_to_exc.delay_ms"));
    }
    for v in [0.05, 0.15] {
        d.projections.get_mut("in_to_exc").unwrap().delay_ms = v;
        let c = d.compile(&catalog()).unwrap();
        assert_eq!(c.spec.projs[0].delay_ms, v);
    }
    d.projections.get_mut("in_to_exc").unwrap().delay_ms = 0.04;
    d.sim.dt_ms = 0.0;
    let e = errs(&d);
    assert!(has_invalid(&e, "sim.dt_ms"), "{e:?}");
    assert!(!has_invalid(&e, "projections.in_to_exc.delay_ms"), "{e:?}");
    let mut ed = Editor::new(sample_document());
    let r = ed.execute(Command::SetDelay { id: "in_to_exc".into(), delay_ms: 0.04 }, &catalog());
    assert_eq!(r, Ok(Outcome::Applied));
}

#[test]
fn builtin_conductance_weight_nonnegative() {
    let mut d = sample_document();
    let mk = |syn: &str, w: f64| {
        let mut p = proj(ep("poisson_in", "spikes"), ep("exc", "i_syn"), syn);
        p.conn = Connectivity::AllToAll;
        p.weight = w;
        p
    };
    for syn in ["bionet.exp_cond", "bionet.exp_cond_stdp"] {
        d.projections.insert("cond".into(), mk(syn, -1.0));
        assert!(has_invalid(&errs(&d), "projections.cond.weight"), "{syn}");
    }
    d.projections.insert("cond".into(), mk("bionet.exp_cond", 0.0));
    let c = d.compile(&catalog()).unwrap();
    assert!(c.components.contains(&"bionet.exp_cond".to_string()));
    d.projections.insert("cond".into(), mk("test.exp_syn", -1.0));
    assert!(d.compile(&catalog()).is_ok());
    let mut ed = Editor::new(sample_document());
    let r = ed.execute(Command::SetWeight { id: "in_to_exc".into(), weight: -1.0 }, &catalog());
    assert_eq!(r, Ok(Outcome::Applied));
    assert!(ed.doc().compile(&catalog()).is_ok());
}
