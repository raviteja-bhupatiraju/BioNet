//! NetworkModel <-> bionet-doc Document/ViewState conversion and file I/O.
use crate::catalog::Catalog;
use crate::geom::{ViewTransform, MAX_ZOOM, MIN_ZOOM};
use crate::ids::{PopId, ProjId};
use crate::model::NetworkModel;
use crate::snap::PortRef;
use crate::storage::{view_path_for, write_atomic};
use bionet_core::ports::PortDir;
use bionet_doc::{is_valid_id, make_id, slugify, Document, Endpoint, NodeView, ViewState};
use egui::{pos2, vec2};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub struct DocExtras {
    pub meta: bionet_doc::Meta,
    pub instruments: BTreeMap<String, bionet_doc::Instrument>,
    pub protocol: bionet_doc::Protocol,
}

impl Default for DocExtras {
    fn default() -> Self {
        DocExtras {
            meta: bionet_doc::Meta { title: "Untitled".into(), description: String::new() },
            instruments: BTreeMap::new(),
            protocol: bionet_doc::Protocol { duration_ms: 1000.0, steps: Vec::new() },
        }
    }
}

fn doc_conn(c: &bionet_proto::Connectivity) -> bionet_doc::Connectivity {
    match c {
        bionet_proto::Connectivity::AllToAll => bionet_doc::Connectivity::AllToAll,
        bionet_proto::Connectivity::FixedProb(p) => bionet_doc::Connectivity::FixedProb { p: *p },
        bionet_proto::Connectivity::OneToOne => bionet_doc::Connectivity::OneToOne,
        bionet_proto::Connectivity::FixedInDegree(k) => bionet_doc::Connectivity::FixedInDegree { k: *k },
    }
}

fn proto_conn(c: &bionet_doc::Connectivity) -> bionet_proto::Connectivity {
    match c {
        bionet_doc::Connectivity::AllToAll => bionet_proto::Connectivity::AllToAll,
        bionet_doc::Connectivity::FixedProb { p } => bionet_proto::Connectivity::FixedProb(*p),
        bionet_doc::Connectivity::OneToOne => bionet_proto::Connectivity::OneToOne,
        bionet_doc::Connectivity::FixedInDegree { k } => bionet_proto::Connectivity::FixedInDegree(*k),
    }
}

/// Parameters that differ (bitwise) from the component's declared default.
fn non_default(catalog: &Catalog, comp: &str, params: &[(String, f64)]) -> BTreeMap<String, f64> {
    let ir = catalog.get(comp);
    params
        .iter()
        .filter(|(n, v)| {
            ir.and_then(|c| c.params.iter().find(|d| &d.name == n)).is_none_or(|d| d.default.to_bits() != v.to_bits())
        })
        .map(|(n, v)| (n.clone(), *v))
        .collect()
}

/// Model -> document + view. Returns the chosen ids so the caller can store them back into `doc_id`.
pub fn model_to_document(
    model: &NetworkModel,
    catalog: &Catalog,
    view: &ViewTransform,
    title: &str,
    extras: &DocExtras,
) -> (Document, ViewState, BTreeMap<PopId, String>, BTreeMap<ProjId, String>) {
    let mut doc = Document::new(title);
    doc.meta.description = extras.meta.description.clone();
    doc.instruments = extras.instruments.clone();
    doc.protocol = extras.protocol.clone();
    doc.sim.dt_ms = model.dt_ms;
    doc.sim.seed = model.seed;

    let mut pop_ids: BTreeMap<PopId, String> = BTreeMap::new();
    let pop_doc = |p: &crate::model::Population| bionet_doc::Population {
        label: p.name.clone(),
        component: p.component.clone(),
        size: p.size,
        params: non_default(catalog, &p.component, &p.params),
    };
    // pass 1: keep valid existing ids; pass 2: allocate new ones
    for p in model.pops.values() {
        if let Some(d) = p.doc_id.as_ref().filter(|d| is_valid_id(d) && !doc.contains_id(d)) {
            doc.populations.insert(d.clone(), pop_doc(p));
            pop_ids.insert(p.id, d.clone());
        }
    }
    for p in model.pops.values() {
        if let std::collections::btree_map::Entry::Vacant(slot) = pop_ids.entry(p.id) {
            let id = make_id(&doc, &p.name, "pop");
            doc.populations.insert(id.clone(), pop_doc(p));
            slot.insert(id);
        }
    }

    let mut proj_ids: BTreeMap<ProjId, String> = BTreeMap::new();
    let name = |id: PopId| model.pops.get(&id).map(|p| p.name.clone()).unwrap_or_default();
    let proj_doc = |j: &crate::model::Projection| -> Option<bionet_doc::Projection> {
        Some(bionet_doc::Projection {
            label: format!("{} \u{2192} {}", name(j.pre), name(j.post)),
            pre: Endpoint { node: pop_ids.get(&j.pre)?.clone(), port: j.pre_port.clone() },
            post: Endpoint { node: pop_ids.get(&j.post)?.clone(), port: j.post_port.clone() },
            synapse: j.synapse.clone(),
            conn: doc_conn(&j.conn),
            weight: j.weight,
            delay_ms: j.delay_ms,
            params: non_default(catalog, &j.synapse, &j.params),
        })
    };
    for j in model.projs.values() {
        if let (Some(d), Some(pd)) = (j.doc_id.as_ref().filter(|d| is_valid_id(d) && !doc.contains_id(d)), proj_doc(j)) {
            doc.projections.insert(d.clone(), pd);
            proj_ids.insert(j.id, d.clone());
        }
    }
    for j in model.projs.values() {
        if proj_ids.contains_key(&j.id) {
            continue;
        }
        let Some(pd) = proj_doc(j) else { continue };
        let base = format!("{}_to_{}", pop_ids[&j.pre], pop_ids[&j.post]);
        let id = make_id(&doc, &base, "link");
        doc.projections.insert(id.clone(), pd);
        proj_ids.insert(j.id, id);
    }

    let mut vs = ViewState { zoom: view.zoom as f64, pan: [view.offset.x as f64, view.offset.y as f64], ..ViewState::default() };
    for p in model.pops.values() {
        vs.nodes.insert(
            pop_ids[&p.id].clone(),
            NodeView { pos: [p.pos.x as f64, p.pos.y as f64], collapsed: false, flipped: p.flipped },
        );
    }
    (doc, vs, pop_ids, proj_ids)
}

pub struct Loaded {
    pub model: NetworkModel,
    pub view: Option<ViewTransform>,
    pub extras: DocExtras,
    pub needs_tidy: bool,
}

/// Document (+ optional view) -> model. Refuses documents with groups.
pub fn document_to_model(doc: &Document, view: Option<&ViewState>, catalog: &Catalog) -> Result<Loaded, String> {
    if !doc.groups.is_empty() {
        return Err("This file uses groups. This version of BioNet cannot open groups yet.".to_string());
    }
    let transform_scale = f64::from(MAX_ZOOM.max(MIN_ZOOM.recip()));
    let coordinate_limit = f64::from(f32::MAX) / (4.0 * transform_scale);
    let view = view.filter(|v| {
        v.zoom.is_finite() && v.zoom > 0.0
            && v.pan.iter().chain(v.nodes.values().flat_map(|n| n.pos.iter()))
                .all(|x| x.is_finite() && x.abs() <= coordinate_limit)
    });
    let mut m = NetworkModel::new();
    m.dt_ms = doc.sim.dt_ms;
    m.seed = doc.sim.seed;
    let mut map: BTreeMap<&str, PopId> = BTreeMap::new();
    let mut needs_tidy = view.is_none();
    for (id, p) in &doc.populations {
        let nv = view.and_then(|v| v.nodes.get(id));
        if nv.is_none() {
            needs_tidy = true;
        }
        let pos = nv.map_or(pos2(0.0, 0.0), |n| pos2(n.pos[0] as f32, n.pos[1] as f32));
        let pid = m
            .add_pop(catalog, &p.component, pos)
            .ok_or_else(|| format!("\u{201c}{id}\u{201d} uses the component {}, which BioNet does not have.", p.component))?;
        let pop = m.pops.get_mut(&pid).expect("just added");
        pop.name = p.label.clone();
        pop.size = p.size;
        for (k, v) in &p.params {
            match pop.params.iter_mut().find(|(n, _)| n == k) {
                Some(slot) => slot.1 = *v,
                None => pop.params.push((k.clone(), *v)),
            }
        }
        pop.doc_id = Some(id.clone());
        pop.flipped = nv.is_some_and(|n| n.flipped);
        map.insert(id.as_str(), pid);
    }
    for (id, j) in &doc.projections {
        let (Some(&pre), Some(&post)) = (map.get(j.pre.node.as_str()), map.get(j.post.node.as_str())) else {
            let bad = if map.contains_key(j.pre.node.as_str()) { &j.post.node } else { &j.pre.node };
            return Err(format!("Link \u{201c}{id}\u{201d} connects to \u{201c}{bad}\u{201d}, which is not a population."));
        };
        let from = PortRef { pop: pre, port: j.pre.port.clone(), dir: PortDir::Out };
        let to = PortRef { pop: post, port: j.post.port.clone(), dir: PortDir::In };
        let jid = m.add_proj(catalog, &from, &to, &j.synapse);
        let proj = m.projs.get_mut(&jid).expect("just added");
        proj.conn = proto_conn(&j.conn);
        proj.weight = j.weight;
        proj.delay_ms = j.delay_ms;
        for (k, v) in &j.params {
            match proj.params.iter_mut().find(|(n, _)| n == k) {
                Some(slot) => slot.1 = *v,
                None => proj.params.push((k.clone(), *v)),
            }
        }
        proj.doc_id = Some(id.clone());
    }
    let extras = DocExtras { meta: doc.meta.clone(), instruments: doc.instruments.clone(), protocol: doc.protocol.clone() };
    let view = view.map(|v| ViewTransform {
        offset: vec2(v.pan[0] as f32, v.pan[1] as f32),
        zoom: v.zoom.clamp(f64::from(MIN_ZOOM), f64::from(MAX_ZOOM)) as f32,
    });
    Ok(Loaded { model: m, view, extras, needs_tidy })
}

pub fn save_files(path: &Path, doc: &Document, view: &ViewState) -> std::io::Result<()> {
    write_atomic(path, doc.to_json().as_bytes())?;
    write_atomic(&view_path_for(path), view.to_json().as_bytes())
}

pub fn open_files(path: &Path, catalog: &Catalog) -> Result<Loaded, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let doc = Document::from_json(&text).map_err(|e| e.to_string())?;
    let view = std::fs::read_to_string(view_path_for(path)).ok().and_then(|s| ViewState::from_json(&s).ok());
    document_to_model(&doc, view.as_ref(), catalog)
}

/// "My Network" -> "my_network.bionet.json"
pub fn slug_file_name(title: &str) -> String {
    format!("{}.bionet.json", slugify(title, "network"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc_catalog(c: &Catalog) -> bionet_doc::Catalog {
        let mut dc = bionet_doc::Catalog::new();
        for ir in c.all() {
            dc.insert(ir.clone());
        }
        dc
    }

    fn demo_flipped(c: &Catalog) -> NetworkModel {
        let mut m = NetworkModel::demo(c);
        let p = m.pops.get_mut(&PopId(2)).unwrap();
        p.flipped = true;
        p.pos = pos2(-12.5, 99.25);
        m
    }

    #[test]
    fn roundtrip_demo() {
        let c = Catalog::builtin();
        let m = demo_flipped(&c);
        let (doc, vs, _, _) = model_to_document(&m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
        let back = document_to_model(&doc, Some(&vs), &c).unwrap();
        assert!(!back.needs_tidy);
        let b = &back.model;
        assert_eq!(b.pops.len(), 3);
        let by_name = |m: &NetworkModel| {
            let mut v: Vec<_> = m.pops.values().cloned().collect();
            v.sort_by(|a, b| a.name.cmp(&b.name));
            v
        };
        for (x, y) in by_name(&m).iter().zip(by_name(b).iter()) {
            assert_eq!((&x.name, &x.component, x.size, &x.params, x.pos, x.flipped), (&y.name, &y.component, y.size, &y.params, y.pos, y.flipped));
        }
        let by_pre = |m: &NetworkModel| {
            let mut v: Vec<_> = m.projs.values().cloned().collect();
            v.sort_by_key(|j| (m.pops[&j.pre].name.clone(), m.pops[&j.post].name.clone()));
            v
        };
        for (x, y) in by_pre(&m).iter().zip(by_pre(b).iter()) {
            assert_eq!((m.pops[&x.pre].name.clone(), m.pops[&x.post].name.clone()), (b.pops[&y.pre].name.clone(), b.pops[&y.post].name.clone()));
            assert_eq!((&x.pre_port, &x.post_port, &x.synapse), (&y.pre_port, &y.post_port, &y.synapse));
            assert_eq!(format!("{:?}", x.conn), format!("{:?}", y.conn));
            assert_eq!((x.weight, x.delay_ms, &x.params), (y.weight, y.delay_ms, &y.params));
        }
        assert_eq!((m.dt_ms, m.seed), (b.dt_ms, b.seed));
    }

    #[test]
    fn ids_stable() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let save = |m: &mut NetworkModel| {
            let (doc, _, pids, jids) = model_to_document(m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
            for (p, id) in pids {
                m.pops.get_mut(&p).unwrap().doc_id = Some(id);
            }
            for (j, id) in jids {
                m.projs.get_mut(&j).unwrap().doc_id = Some(id);
            }
            doc.to_json()
        };
        let a = save(&mut m);
        let b = save(&mut m);
        assert_eq!(a, b);
        m.pops.get_mut(&PopId(2)).unwrap().name = "Excitatory cells".into();
        let d = save(&mut m);
        assert!(d.contains("\"excitatory_e\""), "{d}");
        assert!(d.contains("Excitatory cells"));
    }

    #[test]
    fn doc_json_is_canonical() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let (doc, _, _, _) = model_to_document(&m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
        let json = doc.to_json();
        assert!(json.ends_with('\n'));
        assert!(Document::from_json(&json).is_ok());
        assert!(doc.compile(&doc_catalog(&c)).is_ok());
    }

    #[test]
    fn groups_refused() {
        let c = Catalog::builtin();
        let mut doc = Document::new("g");
        doc.groups.insert(
            "g1".into(),
            bionet_doc::Group {
                label: "g".into(),
                members: Default::default(),
                ports: Default::default(),
                params: Default::default(),
            },
        );
        assert_eq!(
            document_to_model(&doc, None, &c).err().unwrap(),
            "This file uses groups. This version of BioNet cannot open groups yet."
        );
    }

    #[test]
    fn unknown_component_refused() {
        let c = Catalog::builtin();
        let mut doc = Document::new("g");
        doc.populations.insert(
            "x".into(),
            bionet_doc::Population { label: "x".into(), component: "nope.nothing".into(), size: 1, params: Default::default() },
        );
        assert_eq!(
            document_to_model(&doc, None, &c).err().unwrap(),
            "\u{201c}x\u{201d} uses the component nope.nothing, which BioNet does not have."
        );
    }

    #[test]
    fn files_roundtrip() {
        let c = Catalog::builtin();
        let m = demo_flipped(&c);
        let dir = std::env::temp_dir().join(format!("bionet-learn-test-{}-docio", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("demo.bionet.json");
        let (doc, vs, _, _) = model_to_document(&m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
        save_files(&path, &doc, &vs).unwrap();
        assert!(dir.join("demo.bionet-view.json").is_file());
        let back = open_files(&path, &c).unwrap();
        assert_eq!(back.model.pops.len(), 3);
        assert!(back.model.pops.values().any(|p| p.flipped));
        let mut invalid_view = vs.clone();
        invalid_view.pan[0] = 1e300;
        save_files(&path, &doc, &invalid_view).unwrap();
        let recovered = open_files(&path, &c).unwrap();
        assert!(recovered.view.is_none() && recovered.needs_tidy);
        assert_eq!(recovered.model.structure_hash(&c), back.model.structure_hash(&c));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(slug_file_name("My Network!"), "my_network.bionet.json");
    }

    #[test]
    fn invalid_view_geometry_falls_back_without_losing_network() {
        let c = Catalog::builtin();
        let m = demo_flipped(&c);
        let (doc, view, _, _) = model_to_document(&m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
        let expected = document_to_model(&doc, None, &c).unwrap();
        for (field, value) in [
            ("zoom", 0.0), ("zoom", -1.0), ("zoom", f64::NAN), ("zoom", f64::INFINITY),
            ("pan", 1e300), ("pan", f64::NAN), ("pan", f64::from(f32::MAX)),
            ("node", -1e300), ("node", f64::INFINITY), ("node", f64::from(f32::MAX)),
        ] {
            let mut invalid = view.clone();
            match field {
                "zoom" => invalid.zoom = value,
                "pan" => invalid.pan[1] = value,
                "node" => invalid.nodes.values_mut().next().unwrap().pos[0] = value,
                _ => unreachable!(),
            }
            let loaded = document_to_model(&doc, Some(&invalid), &c).unwrap();
            assert!(loaded.view.is_none(), "accepted {field}={value}");
            assert!(loaded.needs_tidy);
            assert_eq!(loaded.model.structure_hash(&c), expected.model.structure_hash(&c));
            assert!(loaded.model.pops.values().all(|p| p.pos == pos2(0.0, 0.0)));
        }
    }

    #[test]
    fn positive_saved_zoom_is_clamped_before_conversion() {
        let c = Catalog::builtin();
        let m = demo_flipped(&c);
        let (doc, view, _, _) = model_to_document(&m, &c, &ViewTransform::default(), "Demo", &DocExtras::default());
        for (zoom, expected) in [(1e-300, crate::geom::MIN_ZOOM), (2.0, 2.0), (1e300, crate::geom::MAX_ZOOM)] {
            let mut saved = view.clone();
            saved.zoom = zoom;
            saved.pan = [120.0, -250.0];
            let loaded = document_to_model(&doc, Some(&saved), &c).unwrap();
            let transform = loaded.view.unwrap();
            assert!((transform.zoom - expected).abs() < f32::EPSILON);
            assert_eq!(transform.offset, vec2(120.0, -250.0));
            assert!(!loaded.needs_tidy);
            assert!(loaded.model.pops.values().any(|p| p.flipped));
        }
    }
}
