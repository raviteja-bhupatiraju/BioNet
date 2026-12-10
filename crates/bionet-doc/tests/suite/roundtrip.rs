use crate::common::*;
use bionet_doc::*;

#[test]
fn doc_roundtrip_struct_and_bytes() {
    for d in [sample_document(), group_document()] {
        let j = d.to_json();
        let back = Document::from_json(&j).unwrap();
        assert_eq!(back, d);
        assert_eq!(back.to_json(), j);
    }
}

#[test]
fn float_roundtrip_exact() {
    for w in [0.1 + 0.2, 1e-300] {
        let mut d = sample_document();
        d.projections.get_mut("in_to_exc").unwrap().weight = w;
        let back = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(back, d);
    }
}

#[test]
fn integer_input_normalises() {
    let f = fixture();
    let s = f.replace("\"weight\": 50.0", "\"weight\": 50");
    assert_ne!(s, f);
    assert_eq!(Document::from_json(&s).unwrap().to_json(), f);
}

#[test]
fn unknown_field_rejected() {
    let f = fixture();
    let s = f.replacen('{', "{\"view\": {},", 1);
    assert!(matches!(Document::from_json(&s), Err(LoadError::Json(_))));
}

fn one_of_each() -> Vec<Command> {
    let sample = sample_document();
    let pop1 = sample.populations["exc"].clone();
    let proj1 = sample.projections["in_to_exc"].clone();
    let inst1 = sample.instruments["raster_exc"].clone();
    vec![
        Command::SetMeta { title: "t".into(), description: "d".into() },
        Command::SetSim { sim: SimSettings { dt_ms: 0.05, seed: 3 } },
        Command::AddPopulation { id: "p".into(), population: pop1 },
        Command::RemovePopulation { id: "p".into() },
        Command::SetPopulationSize { id: "exc".into(), size: 7 },
        Command::SetLabel { id: "exc".into(), label: "L".into() },
        Command::SetParam { node: "exc".into(), name: "tau_m".into(), value: Some(18.0) },
        Command::AddProjection { id: "j".into(), projection: proj1 },
        Command::RemoveProjection { id: "j".into() },
        Command::SetWeight { id: "j".into(), weight: 2.5 },
        Command::SetDelay { id: "j".into(), delay_ms: 0.5 },
        Command::SetConnectivity { id: "j".into(), conn: Connectivity::FixedInDegree { k: 3 } },
        Command::AddInstrument { id: "i".into(), instrument: inst1 },
        Command::RemoveInstrument { id: "i".into() },
        Command::AddGroup { id: "g".into(), group: core_group() },
        Command::RemoveGroup { id: "g".into() },
        Command::ReplaceGroup { id: "g".into(), group: core_group() },
        Command::SetProtocol {
            protocol: Protocol {
                duration_ms: 10.0,
                steps: vec![ProtocolStep {
                    at_ms: 1.0,
                    action: ProtocolAction::SetParam { node: "exc".into(), name: "tau_m".into(), value: 1.0 },
                }],
            },
        },
        Command::Batch {
            label: "b".into(),
            commands: vec![
                Command::SetMeta { title: "a".into(), description: "".into() },
                Command::RemoveGroup { id: "g".into() },
            ],
        },
    ]
}

#[test]
fn every_command_serde_roundtrip() {
    let all = one_of_each();
    assert_eq!(all.len(), 19);
    for c in all {
        let s = canon::to_canonical_json(&c);
        assert_eq!(serde_json::from_str::<Command>(&s).unwrap(), c, "{s}");
        if let Command::SetParam { .. } = c {
            assert!(s.contains("\"op\": \"set_param\""));
        }
    }
}

#[test]
fn command_from_llm_json() {
    let c: Command =
        serde_json::from_str("{\"op\":\"set_param\",\"node\":\"exc\",\"name\":\"tau_m\",\"value\":18.0}").unwrap();
    let mut ed = Editor::new(sample_document());
    ed.execute(c, &catalog()).unwrap();
    assert_eq!(ed.doc().populations["exc"].params["tau_m"], 18.0);
}
