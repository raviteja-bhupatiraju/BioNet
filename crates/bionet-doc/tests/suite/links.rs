use crate::common::*;
use bionet_core::{ir::Kind, ports::{PortDir, PortType}};
use bionet_doc::validate::{synapse_ports};
use bionet_doc::*;

fn try_proj(ed: &mut Editor, pre: Endpoint, post: Endpoint, syn: &str) -> Result<Outcome, DocError> {
    let before = ed.hash();
    let r = ed.execute(
        Command::AddProjection { id: "bad".into(), projection: proj(pre, post, syn) },
        &catalog(),
    );
    if r.is_err() {
        assert_eq!(ed.hash(), before);
    }
    r
}

fn with_ru() -> Editor {
    let mut ed = Editor::new(sample_document());
    ed.execute(Command::AddPopulation { id: "ru".into(), population: pop("RU", "test.rate_unit", 5, &[]) }, &catalog())
        .unwrap();
    ed
}

#[test]
fn conductance_into_current_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.cond_syn");
    assert!(matches!(
        r,
        Err(DocError::PortTypeMismatch { from_ty: PortType::Conductance, to_ty: PortType::Current, .. })
    ), "{r:?}");
}

#[test]
fn rate_into_spike_synapse_rejected() {
    let mut ed = with_ru();
    let r = try_proj(&mut ed, ep("ru", "r"), ep("exc", "i_syn"), "test.exp_syn");
    assert!(matches!(
        r,
        Err(DocError::PortTypeMismatch { from_ty: PortType::Rate, to_ty: PortType::Spikes, .. })
    ), "{r:?}");
}

#[test]
fn wrong_direction_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("exc", "i_syn"), ep("exc", "i_syn"), "test.exp_syn");
    assert!(matches!(r, Err(DocError::PortDirection { expected: PortDir::Out, .. })), "{r:?}");
    let r = try_proj(&mut ed, ep("exc", "spikes"), ep("exc", "spikes"), "test.exp_syn");
    assert!(matches!(r, Err(DocError::PortDirection { expected: PortDir::In, .. })), "{r:?}");
}

#[test]
fn unknown_port_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "nope"), ep("exc", "i_syn"), "test.exp_syn");
    assert!(matches!(r, Err(DocError::UnknownPort { .. })), "{r:?}");
}

#[test]
fn unknown_synapse_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.missing");
    assert!(matches!(r, Err(DocError::UnknownComponent { .. })), "{r:?}");
}

#[test]
fn neuron_as_synapse_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.lif");
    assert!(matches!(r, Err(DocError::WrongComponentKind { found: Kind::Neuron, .. })), "{r:?}");
}

#[test]
fn bad_synapse_shape_rejected() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.bad_syn");
    assert!(matches!(r, Err(DocError::SynapseShape { .. })), "{r:?}");
}

#[test]
fn codegen_style_synapse_accepted() {
    let cat = catalog();
    let io = synapse_ports(cat.get("test.codegen_syn").unwrap()).unwrap();
    assert_eq!(io.pre_name, "on_pre");
    assert_eq!(io.post.name, "g");
    let mut ed = Editor::new(sample_document());
    let mut p = proj(ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.codegen_syn");
    p.conn = Connectivity::AllToAll;
    let r = ed.execute(Command::AddProjection { id: "cg".into(), projection: p }, &cat);
    assert_eq!(r, Ok(Outcome::Applied));
    assert!(ed.doc().compile(&cat).is_ok());
    let mut ed = with_ru();
    let r = try_proj(&mut ed, ep("ru", "r"), ep("exc", "i_syn"), "test.codegen_syn");
    assert!(
        matches!(&r, Err(DocError::PortTypeMismatch { to, from_ty: PortType::Rate, to_ty: PortType::Spikes, .. })
            if to == "syn:test.codegen_syn.on_pre"),
        "{r:?}"
    );
}

#[test]
fn synapse_without_pre_input_rejected() {
    let cat = catalog();
    let r = synapse_ports(cat.get("test.no_pre_syn").unwrap());
    assert!(matches!(r, Err(DocError::SynapseShape { ref component, .. }) if component == "test.no_pre_syn"), "{r:?}");
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("poisson_in", "spikes"), ep("exc", "i_syn"), "test.no_pre_syn");
    assert!(matches!(r, Err(DocError::SynapseShape { ref component, .. }) if component == "test.no_pre_syn"), "{r:?}");
}

#[test]
fn library_shaped_synapse_accepted() {
    let cat = catalog();
    for id in ["bionet.exp_cond", "bionet.exp_cond_stdp"] {
        let io = synapse_ports(cat.get(id).unwrap()).unwrap();
        assert_eq!(io.pre_name, "pre");
        assert_eq!(io.post.name, "i_syn");
    }
}

#[test]
fn raster_on_non_spike_port_rejected() {
    let mut ed = with_ru();
    let h = ed.hash();
    let mk = |node: &str, port: &str| Command::AddInstrument {
        id: "r2".into(),
        instrument: Instrument {
            label: "r".into(),
            kind: InstrumentKind::SpikeRaster { target: ep(node, port) },
        },
    };
    let r = ed.execute(mk("exc", "i_syn"), &catalog());
    assert!(matches!(r, Err(DocError::PortDirection { .. })), "{r:?}");
    let r = ed.execute(mk("ru", "r"), &catalog());
    assert!(matches!(
        r,
        Err(DocError::PortTypeMismatch { from_ty: PortType::Rate, to_ty: PortType::Spikes, .. })
    ), "{r:?}");
    assert_eq!(ed.hash(), h);
}

#[test]
fn valid_link_accepted() {
    let mut ed = Editor::new(sample_document());
    let r = try_proj(&mut ed, ep("exc", "spikes"), ep("exc", "i_syn"), "test.exp_syn");
    assert_eq!(r, Ok(Outcome::Applied));
}
