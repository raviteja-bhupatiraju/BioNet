use crate::common::*;
use bionet_doc::*;

fn add_pop(id: &str) -> Command {
    let s = sample_document();
    Command::AddPopulation { id: id.into(), population: s.populations[id].clone() }
}

fn new_ed() -> Editor {
    let mut e = Editor::new(Document::new("LIF population driven by Poisson input"));
    e.execute(Command::SetSim { sim: SimSettings { dt_ms: 0.1, seed: 42 } }, &catalog()).unwrap();
    e
}

#[test]
fn hash_independent_of_insertion_order() {
    let s = sample_document();
    let proj = Command::AddProjection { id: "in_to_exc".into(), projection: s.projections["in_to_exc"].clone() };
    let inst = |id: &str| Command::AddInstrument { id: id.into(), instrument: s.instruments[id].clone() };
    let cat = catalog();
    let mut a = new_ed();
    for c in [add_pop("poisson_in"), add_pop("exc"), proj.clone(), inst("raster_exc"), inst("vprobe_exc")] {
        a.execute(c, &cat).unwrap();
    }
    let mut b = new_ed();
    for c in [add_pop("exc"), add_pop("poisson_in"), inst("vprobe_exc"), proj, inst("raster_exc")] {
        b.execute(c, &cat).unwrap();
    }
    assert_eq!(a.doc().to_json(), b.doc().to_json());
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.hash(), s.content_hash());
}

#[test]
fn hash_changes_on_edit_and_restores() {
    let cat = catalog();
    let mut e = Editor::new(sample_document());
    let h = e.hash();
    let sp = |v: f64| Command::SetParam { node: "exc".into(), name: "tau_m".into(), value: Some(v) };
    e.execute(sp(16.0), &cat).unwrap();
    assert_ne!(e.hash(), h);
    e.execute(sp(15.0), &cat).unwrap();
    assert_eq!(e.hash(), h);
}

#[test]
fn neg_zero_normalised() {
    let cat = catalog();
    let mut e = Editor::new(sample_document());
    let w = |x: f64| Command::SetWeight { id: "in_to_exc".into(), weight: x };
    e.execute(w(-0.0), &cat).unwrap();
    let j1 = e.doc().to_json();
    e.execute(w(0.0), &cat).unwrap();
    let j2 = e.doc().to_json();
    assert_eq!(j1, j2);
    assert!(j2.contains("\"weight\": 0.0"));
}

#[test]
fn view_does_not_affect_hash() {
    let d = sample_document();
    let h = d.content_hash();
    let mut v = ViewState::default();
    let ids: Vec<String> = d
        .populations
        .keys()
        .chain(d.projections.keys())
        .chain(d.instruments.keys())
        .cloned()
        .collect();
    for (i, id) in ids.iter().enumerate() {
        v.set_pos(id, [i as f64, 2.0 * i as f64]);
        v.set_collapsed(id, true);
    }
    v.zoom = 2.0;
    assert_eq!(d.content_hash(), h);
    let j = d.to_json();
    assert!(!j.contains("\"pos\"") && !j.contains("\"zoom\""));
}
