use crate::common::*;
use bionet_doc::*;

fn ed() -> Editor {
    Editor::new(sample_document())
}

#[test]
fn zero_size_rejected() {
    let mut e = ed();
    let r = e.execute(Command::AddPopulation { id: "z".into(), population: pop("Z", "test.lif", 0, &[]) }, &catalog());
    assert!(matches!(r, Err(DocError::ZeroSize { .. })), "{r:?}");
    let r = e.execute(Command::SetPopulationSize { id: "exc".into(), size: 0 }, &catalog());
    assert!(matches!(r, Err(DocError::ZeroSize { .. })), "{r:?}");
}

#[test]
fn shrinking_below_probe_rejected() {
    let mut e = ed();
    let r = e.execute(Command::SetPopulationSize { id: "exc".into(), size: 2 }, &catalog());
    assert!(matches!(r, Err(DocError::NeuronOutOfRange { neuron: 2, size: 2, .. })), "{r:?}");
}

#[test]
fn non_finite_rejected() {
    let mut e = ed();
    let r = e.execute(
        Command::SetParam { node: "exc".into(), name: "tau_m".into(), value: Some(f64::NAN) },
        &catalog(),
    );
    assert!(matches!(r, Err(DocError::NonFinite { .. })), "{r:?}");
    let r = e.execute(Command::SetWeight { id: "in_to_exc".into(), weight: f64::INFINITY }, &catalog());
    assert!(matches!(r, Err(DocError::NonFinite { .. })), "{r:?}");
}

#[test]
fn unknown_param_rejected() {
    let mut e = ed();
    let r = e.execute(Command::SetParam { node: "exc".into(), name: "bogus".into(), value: Some(1.0) }, &catalog());
    assert!(matches!(r, Err(DocError::UnknownParam { .. })), "{r:?}");
}

#[test]
fn duplicate_and_invalid_ids() {
    let mut e = ed();
    let add = |id: &str| Command::AddPopulation { id: id.into(), population: pop("P", "test.lif", 1, &[]) };
    assert!(matches!(e.execute(add("exc"), &catalog()), Err(DocError::DuplicateId { .. })));
    assert!(matches!(e.execute(add("Exc"), &catalog()), Err(DocError::InvalidId { .. })));
    let inst = sample_document().instruments["raster_exc"].clone();
    let r = e.execute(Command::AddInstrument { id: "in_to_exc".into(), instrument: inst }, &catalog());
    assert!(matches!(r, Err(DocError::DuplicateId { .. })), "{r:?}");
}

#[test]
fn remove_referenced_rejected() {
    let mut e = ed();
    let r = e.execute(Command::RemovePopulation { id: "exc".into() }, &catalog());
    match r {
        Err(DocError::StillReferenced { by, .. }) => {
            assert_eq!(by, vec!["in_to_exc".to_string(), "raster_exc".into(), "vprobe_exc".into()])
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn remove_cascade_then_undo() {
    let mut e = ed();
    let h = e.hash();
    let cmd = remove_cascade(e.doc(), "exc").unwrap();
    assert_eq!(
        cmd,
        Command::Batch {
            label: "Remove exc".into(),
            commands: vec![
                Command::RemoveInstrument { id: "raster_exc".into() },
                Command::RemoveInstrument { id: "vprobe_exc".into() },
                Command::RemoveProjection { id: "in_to_exc".into() },
                Command::RemovePopulation { id: "exc".into() },
            ]
        }
    );
    e.execute(cmd, &catalog()).unwrap();
    assert_eq!(e.doc().populations.keys().collect::<Vec<_>>(), vec!["poisson_in"]);
    assert!(e.doc().projections.is_empty() && e.doc().instruments.is_empty());
    assert_eq!(e.undo_len(), 1);
    assert!(e.undo(&catalog()).unwrap());
    assert_eq!(e.hash(), h);
}

#[test]
fn batch_atomic() {
    let mut e = ed();
    let h = e.hash();
    let doc0 = e.doc().clone();
    let bad = Command::Batch {
        label: "b".into(),
        commands: vec![
            Command::SetParam { node: "exc".into(), name: "tau_m".into(), value: Some(16.0) },
            Command::SetWeight { id: "in_to_exc".into(), weight: 10.0 },
            Command::AddPopulation { id: "z".into(), population: pop("Z", "test.lif", 0, &[]) },
        ],
    };
    let r = e.execute(bad, &catalog());
    assert!(matches!(r, Err(DocError::BatchFailed { index: 2, .. })), "{r:?}");
    assert_eq!(e.doc(), &doc0);
    assert_eq!(e.hash(), h);
    assert_eq!(e.undo_len(), 0);
    let good = Command::Batch {
        label: "b".into(),
        commands: vec![
            Command::SetParam { node: "exc".into(), name: "tau_m".into(), value: Some(16.0) },
            Command::SetWeight { id: "in_to_exc".into(), weight: 10.0 },
        ],
    };
    assert_eq!(e.execute(good, &catalog()), Ok(Outcome::Applied));
    assert_eq!(e.undo_len(), 1);
    assert_ne!(e.hash(), h);
    e.undo(&catalog()).unwrap();
    assert_eq!(e.hash(), h);
}

#[test]
fn empty_batch_rejected() {
    let mut e = ed();
    let r = e.execute(Command::Batch { label: "x".into(), commands: vec![] }, &catalog());
    match r {
        Err(DocError::InvalidValue { what, .. }) => assert_eq!(what, "batch"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn noop_not_logged() {
    let mut e = ed();
    let r = e.execute(Command::SetLabel { id: "exc".into(), label: "Excitatory".into() }, &catalog());
    assert_eq!(r, Ok(Outcome::NoOp));
    assert_eq!(e.undo_len(), 0);
}

#[test]
fn protocol_validation() {
    let mut e = ed();
    let step = |at: f64| ProtocolStep {
        at_ms: at,
        action: ProtocolAction::SetParam { node: "exc".into(), name: "tau_m".into(), value: 18.0 },
    };
    let set = |duration: f64, steps: Vec<ProtocolStep>| Command::SetProtocol {
        protocol: Protocol { duration_ms: duration, steps },
    };
    let r = e.execute(set(1000.0, vec![step(200.0), step(100.0)]), &catalog());
    assert!(matches!(r, Err(DocError::InvalidValue { .. })), "{r:?}");
    let r = e.execute(set(1000.0, vec![step(2000.0)]), &catalog());
    assert!(matches!(r, Err(DocError::InvalidValue { .. })), "{r:?}");
    let r = e.execute(set(0.0, vec![]), &catalog());
    assert!(matches!(r, Err(DocError::InvalidValue { .. })), "{r:?}");
    let r = e.execute(set(1000.0, vec![step(100.0)]), &catalog());
    assert_eq!(r, Ok(Outcome::Applied));
}
