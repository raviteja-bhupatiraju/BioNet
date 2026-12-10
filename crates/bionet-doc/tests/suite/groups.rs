use crate::common::*;
use bionet_core::{ports::{PortDir, PortType}, units::Dim};
use bionet_doc::*;

fn drive_core() -> Command {
    let mut p = proj(ep("poisson_in", "spikes"), ep("core", "drive"), "test.exp_syn");
    p.conn = Connectivity::AllToAll;
    p.weight = 5.0;
    p.delay_ms = 1.0;
    Command::AddProjection { id: "drive_core".into(), projection: p }
}

fn group_ed() -> Editor {
    Editor::new(group_document())
}

fn group_with(f: impl FnOnce(&mut Group)) -> Command {
    let mut g = Group {
        label: "G".into(),
        members: ["exc".to_string()].into_iter().collect(),
        ports: Default::default(),
        params: Default::default(),
    };
    f(&mut g);
    Command::AddGroup { id: "g2".into(), group: g }
}

#[test]
fn group_document_compiles_with_override() {
    let cat = catalog();
    let mut e = group_ed();
    e.execute(drive_core(), &cat).unwrap();
    let c = e.doc().compile(&cat).unwrap();
    let exc = c.spec.pops.iter().find(|p| p.id == "exc").unwrap();
    assert!(exc.params.contains(&("tau_m".to_string(), 30.0)), "{:?}", exc.params);
    let pj = c.spec.projs.iter().find(|p| p.id == "drive_core").unwrap();
    assert_eq!(pj.post, "exc");
}

#[test]
fn group_unit_mismatch_rejected() {
    let mut e = Editor::new(sample_document());
    let cmd = group_with(|g| {
        g.params.insert(
            "tau".into(),
            GroupParam {
                dim: Dim::TIME,
                unit_label: "ms".into(),
                value: 1.0,
                bindings: [ParamRef { node: "exc".into(), param: "v_th".into() }].into_iter().collect(),
            },
        );
    });
    let r = e.execute(cmd, &catalog());
    assert!(matches!(r, Err(DocError::UnitMismatch { expected: Dim::TIME, found: Dim::VOLTAGE, .. })), "{r:?}");
}

#[test]
fn group_port_type_mismatch_rejected() {
    let mut e = Editor::new(sample_document());
    let cmd = group_with(|g| {
        g.ports.insert(
            "p".into(),
            GroupPort { dir: PortDir::In, ty: PortType::Voltage, inner: ep("exc", "i_syn") },
        );
    });
    let r = e.execute(cmd, &catalog());
    assert!(matches!(r, Err(DocError::PortTypeMismatch { .. })), "{r:?}");
}

#[test]
fn group_port_outside_members_rejected() {
    let mut e = Editor::new(sample_document());
    let cmd = group_with(|g| {
        g.ports.insert(
            "p".into(),
            GroupPort { dir: PortDir::Out, ty: PortType::Spikes, inner: ep("poisson_in", "spikes") },
        );
    });
    let r = e.execute(cmd, &catalog());
    assert!(matches!(r, Err(DocError::EndpointNotInGroup { .. })), "{r:?}");
}

#[test]
fn node_in_two_groups_rejected() {
    let mut e = group_ed();
    let r = e.execute(group_with(|_| {}), &catalog());
    assert!(matches!(r, Err(DocError::NodeInMultipleGroups { .. })), "{r:?}");
}

#[test]
fn group_cycle_rejected() {
    let cat = catalog();
    let mut e = Editor::new(sample_document());
    let g = |members: &[&str]| Group {
        label: "G".into(),
        members: members.iter().map(|s| s.to_string()).collect(),
        ports: Default::default(),
        params: Default::default(),
    };
    e.execute(Command::AddGroup { id: "a".into(), group: g(&[]) }, &cat).unwrap();
    e.execute(Command::AddGroup { id: "b".into(), group: g(&["a"]) }, &cat).unwrap();
    let r = e.execute(Command::ReplaceGroup { id: "a".into(), group: g(&["b"]) }, &cat);
    assert!(matches!(r, Err(DocError::GroupCycle { .. })), "{r:?}");
}

#[test]
fn remove_group_with_referenced_port_rejected_then_cascade() {
    let cat = catalog();
    let mut e = group_ed();
    e.execute(drive_core(), &cat).unwrap();
    let h = e.hash();
    let r = e.execute(Command::RemoveGroup { id: "core".into() }, &cat);
    assert!(matches!(r, Err(DocError::StillReferenced { .. })), "{r:?}");
    let cmd = remove_cascade(e.doc(), "core").unwrap();
    e.execute(cmd, &cat).unwrap();
    assert!(!e.doc().projections.contains_key("drive_core"));
    assert!(!e.doc().groups.contains_key("core"));
    assert!(e.undo(&cat).unwrap());
    assert_eq!(e.hash(), h);
}

#[test]
fn cascade_member_population_undoes_cleanly() {
    let cat = catalog();
    let mut e = group_ed();
    e.execute(drive_core(), &cat).unwrap();
    let h = e.hash();
    let cmd = remove_cascade(e.doc(), "exc").unwrap();
    let mut emptied = core_group();
    emptied.members.clear();
    emptied.ports.clear();
    for p in emptied.params.values_mut() {
        p.bindings.clear();
    }
    assert_eq!(
        cmd,
        Command::Batch {
            label: "Remove exc".into(),
            commands: vec![
                Command::RemoveInstrument { id: "raster_exc".into() },
                Command::RemoveInstrument { id: "vprobe_exc".into() },
                Command::RemoveProjection { id: "drive_core".into() },
                Command::RemoveProjection { id: "in_to_exc".into() },
                Command::ReplaceGroup { id: "core".into(), group: emptied },
                Command::RemovePopulation { id: "exc".into() },
            ]
        }
    );
    e.execute(cmd, &cat).unwrap();
    assert!(!e.doc().populations.contains_key("exc"));
    assert!(e.doc().groups.contains_key("core"));
    let after = e.hash();
    assert_eq!(e.undo(&cat), Ok(true));
    assert_eq!(e.hash(), h);
    assert_eq!(e.redo(&cat), Ok(true));
    assert_eq!(e.hash(), after);
}

#[test]
fn set_group_param_merges() {
    let cat = catalog();
    let mut e = group_ed();
    let sp = |v: Option<f64>| Command::SetParam { node: "core".into(), name: "tau".into(), value: v };
    let n0 = e.undo_len();
    e.execute(sp(Some(31.0)), &cat).unwrap();
    e.execute(sp(Some(32.0)), &cat).unwrap();
    assert_eq!(e.undo_len(), n0 + 1);
    let r = e.execute(sp(None), &cat);
    assert!(matches!(r, Err(DocError::InvalidValue { .. })), "{r:?}");
}
