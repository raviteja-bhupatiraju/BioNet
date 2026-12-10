//! LI1: open instruments (the app's analysis instruments) in documents.
use crate::common::*;
use bionet_core::ir::{Expr, Ode};
use bionet_doc::*;
use serde_json::json;

/// test.lif with a second state `m` and ODEs, so phase/gating/bifurcation instruments are valid.
fn rich_catalog() -> Catalog {
    let mut cat = catalog();
    let mut c = cat.get("test.lif").unwrap().clone();
    let mut m = c.states[0].clone();
    m.name = "m".into();
    c.states.push(m);
    for s in ["v", "m"] {
        c.odes.push(Ode { state: s.into(), rhs: Expr::Num(0.0) });
    }
    cat.insert(c);
    cat
}

fn open(spec: serde_json::Value) -> Instrument {
    Instrument { label: "open".into(), kind: serde_json::from_value(json!({"type": "open", "spec": spec})).unwrap() }
}

fn add(e: &mut Editor, id: &str, spec: serde_json::Value, cat: &Catalog) -> Result<Outcome, DocError> {
    e.execute(Command::AddInstrument { id: id.into(), instrument: open(spec) }, cat)
}

fn valid_specs() -> Vec<serde_json::Value> {
    let v = json!({"pop": "exc", "state": "v", "neuron": 0});
    let m = json!({"pop": "exc", "state": "m", "neuron": 0});
    vec![
        json!({"kind": "trace", "traces": [{"pop": "exc", "state": "v", "neurons": [0, 5]}], "overlays": [{"csv": "book/reference/out/a.csv", "x_col": "t", "y_col": "v", "label": "book"}]}),
        json!({"kind": "raster", "pops": ["exc", "poisson_in"]}),
        json!({"kind": "phase", "x": v, "y": m, "nullclines": true, "vector_field": true, "fixed_points": true,
               "x_range": [-90.0, 50.0], "y_range": [0.0, 1.0], "seeds": [[-65.0, 0.1]], "hybrid": false}),
        json!({"kind": "space_time", "pop": "exc", "state": "v"}),
        json!({"kind": "profile", "pop": "exc", "state": "v", "t_ms": [10.0, 20.0]}),
        json!({"kind": "histogram", "source": "isi", "pop": "exc", "bins": 20, "window": {"t_start_ms": 0.0, "t_end_ms": 100.0}}),
        json!({"kind": "histogram", "source": "trace_last", "proj": "in_to_exc", "bins": 10}),
        json!({"kind": "rate", "pops": ["exc"], "bin_ms": 5.0}),
        json!({"kind": "difference", "a": v, "b": m, "abs": true}),
        json!({"kind": "sweep_curve"}),
        json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th", "range": {"from": -60.0, "to": -40.0, "n": 11}, "measure": "rate", "duration_ms": 500.0, "window_from_ms": 100.0}),
        json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th", "values": [-50.0, -45.0]}),
        json!({"kind": "bifurcation", "pop": "exc", "state": "v"}),
        json!({"kind": "bifurcation", "pop": "exc", "state": "v", "param": "v_th", "range": {"from": -60.0, "to": -40.0, "n": 21}, "y": "m"}),
        json!({"kind": "gating", "pop": "exc", "x": "v", "x_range": [-100.0, 50.0], "tau": true}),
        json!({"kind": "gating", "pop": "exc"}),
    ]
}

#[test]
fn valid_open_instruments_add_roundtrip_and_compile() {
    let cat = rich_catalog();
    for (k, spec) in valid_specs().into_iter().enumerate() {
        let mut e = Editor::new(sample_document());
        let h0 = e.hash();
        add(&mut e, "oi", spec.clone(), &cat).unwrap_or_else(|er| panic!("{spec}: {er}"));
        // The stored JSON keeps the spec as given (kind tag, same field names).
        let doc_json: serde_json::Value = serde_json::from_str(&e.doc().to_json()).unwrap();
        assert_eq!(doc_json["instruments"]["oi"]["kind"], json!({"type": "open", "spec": spec}), "case {k}");
        assert_eq!(Document::from_json(&e.doc().to_json()).as_ref(), Ok(e.doc()));
        // Compiles; open instruments add no raster/probe plans.
        let c = compile(e.doc(), &cat).unwrap_or_else(|er| panic!("{spec}: {er:?}"));
        assert_eq!((c.rasters.len(), c.probes.len()), (1, 1));
        // Undo restores the hash.
        assert!(e.undo(&cat).unwrap());
        assert_eq!(e.hash(), h0);
    }
}

#[test]
fn invalid_open_instruments_rejected() {
    let cat = rich_catalog();
    let v = json!({"pop": "exc", "state": "v", "neuron": 0});
    let m = json!({"pop": "exc", "state": "m", "neuron": 0});
    let range = json!({"from": 0.0, "to": 1.0, "n": 5});
    let bad: Vec<(&str, serde_json::Value)> = vec![
        ("dangling", json!({"kind": "raster", "pops": ["nope"]})),
        ("empty pops", json!({"kind": "raster", "pops": []})),
        ("state", json!({"kind": "space_time", "pop": "exc", "state": "zz"})),
        ("neuron", json!({"kind": "phase", "x": {"pop": "exc", "state": "v", "neuron": 100}, "y": m})),
        ("neuron list", json!({"kind": "trace", "traces": [{"pop": "exc", "state": "v", "neurons": [100]}]})),
        ("both targets", json!({"kind": "trace", "traces": [{"pop": "exc", "proj": "in_to_exc", "state": "v"}]})),
        ("x_range", json!({"kind": "phase", "x": v, "y": m, "x_range": [1.0, 1.0]})),
        ("too many seeds", json!({"kind": "phase", "x": v, "y": m, "seeds": vec![[1.0, 2.0]; 17]})),
        ("bins", json!({"kind": "histogram", "source": "isi", "pop": "exc", "bins": 0})),
        ("isi proj", json!({"kind": "histogram", "source": "isi", "pop": "exc", "proj": "in_to_exc", "bins": 5})),
        ("bin_ms", json!({"kind": "rate", "pops": ["exc"], "bin_ms": 0.0})),
        ("profile", json!({"kind": "profile", "pop": "exc", "state": "v", "t_ms": []})),
        ("sweep unmatched", json!({"kind": "sweep_curve", "pop": "exc"})),
        ("sweep orphan", json!({"kind": "sweep_curve", "duration_ms": 5.0})),
        ("sweep param", json!({"kind": "sweep_curve", "pop": "exc", "name": "zz", "range": range})),
        ("sweep both", json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th", "range": range, "values": [1.0, 2.0]})),
        ("sweep none", json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th"})),
        ("sweep n", json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th", "range": {"from": 0.0, "to": 1.0, "n": 1}})),
        ("sweep window", json!({"kind": "sweep_curve", "pop": "exc", "name": "v_th", "range": range, "duration_ms": 10.0, "window_from_ms": 10.0})),
        ("bif param only", json!({"kind": "bifurcation", "pop": "exc", "state": "v", "param": "v_th"})),
        ("bif y only", json!({"kind": "bifurcation", "pop": "exc", "state": "v", "y": "m"})),
        ("bif y same", json!({"kind": "bifurcation", "pop": "exc", "state": "v", "param": "v_th", "range": range, "y": "v"})),
        ("bif param", json!({"kind": "bifurcation", "pop": "exc", "state": "v", "param": "zz", "range": range})),
        ("gating x", json!({"kind": "gating", "pop": "exc", "x": "zz"})),
        ("gating range", json!({"kind": "gating", "pop": "exc", "x_range": [2.0, 1.0]})),
        ("overlay path", json!({"kind": "trace", "traces": [{"pop": "exc", "state": "v"}], "overlays": [{"csv": "../x.csv", "x_col": "t", "y_col": "v", "label": "b"}]})),
    ];
    for (what, spec) in bad {
        let mut e = Editor::new(sample_document());
        let h0 = e.hash();
        assert!(add(&mut e, "oi", spec.clone(), &cat).is_err(), "{what}: {spec} accepted");
        assert_eq!(e.hash(), h0, "{what}");
    }
    // Gating needs ODEs (catalog() has none).
    let mut e = Editor::new(sample_document());
    assert!(add(&mut e, "oi", json!({"kind": "gating", "pop": "exc"}), &catalog()).is_err());
    // Unknown fields and kinds do not even parse.
    for spec in [json!({"kind": "gating", "pop": "exc", "states": ["m"]}), json!({"kind": "bogus"})] {
        assert!(serde_json::from_value::<InstrumentKind>(json!({"type": "open", "spec": spec})).is_err());
    }
}

#[test]
fn negative_zero_is_canonical() {
    let cat = rich_catalog();
    let mut a = Editor::new(sample_document());
    let mut b = Editor::new(sample_document());
    let neg = json!({"kind": "profile", "pop": "exc", "state": "v", "t_ms": [-0.0, 1.0]});
    let pos = json!({"kind": "profile", "pop": "exc", "state": "v", "t_ms": [0.0, 1.0]});
    add(&mut a, "oi", neg, &cat).unwrap();
    add(&mut b, "oi", pos, &cat).unwrap();
    assert_eq!(a.doc().to_json(), b.doc().to_json());
    assert_eq!(a.hash(), b.hash());
}

#[test]
fn removal_and_resize_respect_open_instruments() {
    let cat = rich_catalog();
    let mut e = Editor::new(sample_document());
    add(&mut e, "ph", json!({"kind": "phase", "x": {"pop": "exc", "state": "v", "neuron": 50}, "y": {"pop": "exc", "state": "m", "neuron": 0}}), &cat).unwrap();
    add(&mut e, "rt", json!({"kind": "rate", "pops": ["exc", "poisson_in"], "bin_ms": 5.0}), &cat).unwrap();
    add(&mut e, "wt", json!({"kind": "histogram", "source": "trace_last", "proj": "in_to_exc", "bins": 10}), &cat).unwrap();
    // Shrinking below a selected neuron is refused.
    assert!(matches!(
        e.execute(Command::SetPopulationSize { id: "exc".into(), size: 10 }, &cat),
        Err(DocError::NeuronOutOfRange { .. })
    ));
    // A referenced population or projection cannot be removed directly...
    for id in ["poisson_in", "in_to_exc"] {
        let cmd = if id == "poisson_in" { Command::RemovePopulation { id: id.into() } } else { Command::RemoveProjection { id: id.into() } };
        assert!(matches!(e.execute(cmd, &cat), Err(DocError::StillReferenced { .. })), "{id}");
    }
    // ... but the cascade removes the dependents, and undo restores everything.
    let h0 = e.hash();
    let cmd = remove_cascade(e.doc(), "poisson_in").unwrap();
    e.execute(cmd, &cat).unwrap();
    assert!(!e.doc().instruments.contains_key("rt") && !e.doc().instruments.contains_key("wt"));
    assert!(e.doc().instruments.contains_key("ph"));
    assert!(e.undo(&cat).unwrap());
    assert_eq!(e.hash(), h0);
}

#[test]
fn old_documents_unchanged() {
    // Old documents (no open instruments) parse and re-serialise exactly; the golden tests cover the bytes.
    let d = Document::from_json(&fixture()).unwrap();
    assert!(d.instruments.values().all(|i| !matches!(i.kind, InstrumentKind::Open { .. })));
    assert_eq!(d.to_json(), fixture());
}
