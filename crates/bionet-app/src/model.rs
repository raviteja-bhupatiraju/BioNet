//! App-local network model (until bionet-doc merges).
use crate::catalog::{is_finished, Catalog};
use crate::geom::body_rect;
use crate::ids::{IdAllocator, PopId, ProjId};
use crate::snap::PortRef;
use bionet_core::ir::Kind;
use bionet_core::ports::{PortDir, PortType};
use bionet_proto::{Connectivity, NetworkSpec, PopSpec, ProjSpec};
use egui::{pos2, Pos2, Rect};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

pub const DEFAULT_DT_MS: f64 = 0.1;
pub const DEFAULT_SEED: u64 = 42;

#[derive(Clone, Debug, PartialEq)]
pub struct Population {
    pub id: PopId,
    pub name: String,
    pub component: String,
    pub size: u32,
    pub pos: Pos2,
    pub params: Vec<(String, f64)>,
    /// In ports on the right, Out ports on the left. Layout only: never hashed. Default false.
    pub flipped: bool,
    /// Document id this population had when it was loaded or last saved.
    pub doc_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Projection {
    pub id: ProjId,
    pub pre: PopId,
    pub post: PopId,
    pub pre_port: String,
    pub post_port: String,
    pub synapse: String,
    pub conn: Connectivity,
    pub weight: f64,
    pub delay_ms: f64,
    pub params: Vec<(String, f64)>,
    /// Document id this projection had when it was loaded or last saved.
    pub doc_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NetworkModel {
    pub pops: BTreeMap<PopId, Population>,
    pub projs: BTreeMap<ProjId, Projection>,
    pub z_order: Vec<PopId>,
    pub dt_ms: f64,
    pub seed: u64,
    pub alloc: IdAllocator,
}

impl Default for NetworkModel {
    fn default() -> Self {
        Self::new()
    }
}

fn hash_conn<H: Hasher>(c: &Connectivity, h: &mut H) {
    match c {
        Connectivity::AllToAll => 0u8.hash(h),
        Connectivity::FixedProb(p) => {
            1u8.hash(h);
            p.to_bits().hash(h);
        }
        Connectivity::OneToOne => 2u8.hash(h),
        Connectivity::FixedInDegree(k) => {
            3u8.hash(h);
            k.hash(h);
        }
    }
}

impl NetworkModel {
    pub fn new() -> Self {
        NetworkModel {
            pops: BTreeMap::new(),
            projs: BTreeMap::new(),
            z_order: Vec::new(),
            dt_ms: DEFAULT_DT_MS,
            seed: DEFAULT_SEED,
            alloc: IdAllocator::new(),
        }
    }

    pub fn add_pop(&mut self, catalog: &Catalog, component: &str, pos: Pos2) -> Option<PopId> {
        let ir = catalog.get(component)?;
        if !matches!(ir.kind, Kind::Neuron | Kind::Input) || !is_finished(&ir.didactic) {
            return None;
        }
        let size = crate::defaults::group_size(&ir.name, ir.kind);
        let id = self.alloc.pop();
        let label = crate::palette::short_label(&ir.name);
        // numbered per kind (Neuron 1, Neuron 2, Random spikes 1), the first number not taken
        let n = (1..).find(|n| !self.pops.values().any(|p| p.name == format!("{label} {n}"))).unwrap_or(1);
        let pop = Population {
            id,
            name: format!("{label} {n}"),
            component: component.to_string(),
            size,
            pos,
            params: ir.params.iter().map(|p| (p.name.clone(), p.default)).collect(),
            flipped: false,
            doc_id: None,
        };
        self.pops.insert(id, pop);
        self.z_order.push(id);
        Some(id)
    }

    /// A new part from the shelf: `add_pop` plus the presets that make it work at once (D6).
    pub fn add_part(&mut self, catalog: &Catalog, component: &str, pos: Pos2) -> Option<PopId> {
        let id = self.add_pop(catalog, component, pos)?;
        let name = catalog.get(component).map(|c| c.name.clone()).unwrap_or_default();
        for (param, v) in crate::defaults::part_presets(&name) {
            self.set_param(id, param, *v);
        }
        Some(id)
    }

    /// A link with the synapse's own defaults (documents and lessons set every field next). A link the student draws
    /// gets the working defaults on top (`add_link`).
    pub fn add_proj(&mut self, catalog: &Catalog, from: &PortRef, to: &PortRef, synapse: &str) -> ProjId {
        let id = self.alloc.proj();
        // the link's Strength starts at the synapse's own default weight (`w`, or `w0` for learning rules; B3)
        let (params, weight) = catalog
            .get(synapse)
            .map(|ir| {
                let params: Vec<(String, f64)> = ir.params.iter().map(|p| (p.name.clone(), p.default)).collect();
                let w = ir.params.iter().find(|p| p.name == "w").or_else(|| ir.params.iter().find(|p| p.name == "w0")).map_or(1.0, |p| p.default);
                (params, w)
            })
            .unwrap_or_else(|| (Vec::new(), 1.0));
        self.projs.insert(
            id,
            Projection {
                id,
                pre: from.pop,
                post: to.pop,
                pre_port: from.port.clone(),
                post_port: to.port.clone(),
                synapse: synapse.to_string(),
                conn: Connectivity::FixedProb(0.1),
                weight,
                delay_ms: 1.5,
                params,
                doc_id: None,
            },
        );
        id
    }

    /// A new link drawn by the student: pattern and strength from the group sizes (D6).
    pub fn add_link(&mut self, catalog: &Catalog, from: &PortRef, to: &PortRef, synapse: &str) -> ProjId {
        let id = self.add_proj(catalog, from, to, synapse);
        crate::defaults::apply_link_defaults(self, catalog, id);
        id
    }

    /// Electrode drop (palette CURRENT INJECTION, B3): `electrode` (a `stim_*` component) dropped at `world` onto a
    /// neuron group. Adds a one-neuron silent source (a single spike at 1e7 ms, so it never fires) left of the group
    /// and an all-to-all link with the electrode; the link's Strength is the electrode's default current. Err = a
    /// message for the student; the model is unchanged then.
    pub fn drop_electrode(&mut self, catalog: &Catalog, electrode: &str, world: Pos2) -> Result<(PopId, ProjId), String> {
        const MISS: &str = "Drop the electrode onto a neuron group: it injects current into that group.";
        let target = self.z_order.iter().rev().copied().find(|id| self.body(*id).is_some_and(|b| b.contains(world))).ok_or_else(|| MISS.to_string())?;
        self.add_electrode(catalog, electrode, target)
    }

    pub(crate) fn electrode_target(&self, catalog: &Catalog, target: PopId) -> Result<(&Population, PortRef), String> {
        const MISS: &str = "Choose a neuron group: an electrode injects current into that group.";
        let pop = self.pops.get(&target).ok_or_else(|| "That group no longer exists. Choose another group.".to_string())?;
        let Some(ir) = catalog.get(&pop.component).filter(|c| c.kind == Kind::Neuron) else { return Err(MISS.to_string()) };
        if ir.id == crate::snap::NATIVE_NEURON {
            return Err("An electrode cannot drive the Simple neuron (leaky integrate-and-fire). Give that group a Steady push (input current) instead, or use \u{201c}Simple neuron for current synapses\u{201d}.".to_string());
        }
        let port = catalog
            .ports(&pop.component, PortDir::In)
            .into_iter()
            .find(|p| p.ty == PortType::Current)
            .map(|p| p.name.clone())
            .ok_or_else(|| format!("\u{201c}{}\u{201d} has no current input, so an electrode cannot drive it.", pop.name))?;
        Ok((pop, PortRef { pop: target, port, dir: PortDir::In }))
    }

    pub fn add_electrode(&mut self, catalog: &Catalog, electrode: &str, target: PopId) -> Result<(PopId, ProjId), String> {
        let (pop, to) = self.electrode_target(catalog, target)?;
        let body = body_rect(pop.pos, pop.size);
        let pos = pos2(body.left() - 140.0, pop.pos.y);
        let src = self.add_pop(catalog, "bionet.single_spike", pos).ok_or_else(|| "The Single spike component is missing, so BioNet cannot add an electrode.".to_string())?;
        if let Some(p) = self.pops.get_mut(&src) {
            p.name = "Electrode source".to_string();
            p.size = 1;
        }
        self.set_param(src, "t_spike", 1.0e7);
        let from = PortRef { pop: src, port: "spikes".into(), dir: PortDir::Out };
        let j = self.add_proj(catalog, &from, &to, electrode);
        if let Some(p) = self.projs.get_mut(&j) {
            p.conn = Connectivity::AllToAll;
        }
        Ok((src, j))
    }

    pub fn remove_pop(&mut self, id: PopId) {
        self.pops.remove(&id);
        self.z_order.retain(|p| *p != id);
        self.projs.retain(|_, j| j.pre != id && j.post != id);
    }

    pub fn remove_proj(&mut self, id: ProjId) {
        self.projs.remove(&id);
    }

    pub fn bring_to_front(&mut self, id: PopId) {
        if let Some(i) = self.z_order.iter().position(|p| *p == id) {
            let p = self.z_order.remove(i);
            self.z_order.push(p);
        }
    }

    pub fn proj_param(&self, proj: ProjId, name: &str) -> Option<f64> {
        self.projs.get(&proj)?.params.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// The link weight parameter (`w`, or `w0` for learning rules) is the link's Strength: setting it sets `weight`
    /// as well, because the engines take the weight from there (B2).
    pub fn set_proj_param(&mut self, proj: ProjId, name: &str, v: f64) {
        if let Some(j) = self.projs.get_mut(&proj) {
            if name == "w" || name == "w0" {
                j.weight = v;
            }
            if let Some(e) = j.params.iter_mut().find(|(n, _)| n == name) {
                e.1 = v;
            }
        }
    }

    pub fn param(&self, pop: PopId, name: &str) -> Option<f64> {
        self.pops.get(&pop)?.params.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    pub fn set_param(&mut self, pop: PopId, name: &str, v: f64) {
        if let Some(p) = self.pops.get_mut(&pop) {
            if let Some(e) = p.params.iter_mut().find(|(n, _)| n == name) {
                e.1 = v;
            }
        }
    }

    pub fn body(&self, id: PopId) -> Option<Rect> {
        self.pops.get(&id).map(|p| body_rect(p.pos, p.size))
    }

    /// Port position in world space for the given pop / port name / direction.
    pub fn port_world_pos(&self, catalog: &Catalog, pop: PopId, port: &str, dir: PortDir) -> Option<Pos2> {
        let p = self.pops.get(&pop)?;
        let ports = catalog.ports(&p.component, dir);
        let k = ports.iter().position(|d| d.name == port)?;
        Some(crate::geom::port_pos_flipped(body_rect(p.pos, p.size), dir, k, ports.len(), p.flipped))
    }

    pub fn bounds(&self) -> Option<Rect> {
        self.pops.values().map(|p| body_rect(p.pos, p.size)).reduce(|a, b| a.union(b))
    }

    pub fn row_offsets(&self) -> Vec<(PopId, u32, u32)> {
        let mut row = 0u32;
        self.pops
            .values()
            .map(|p| {
                let e = (p.id, row, p.size);
                row += p.size;
                e
            })
            .collect()
    }

    pub fn to_spec(&self) -> NetworkSpec {
        NetworkSpec {
            dt_ms: self.dt_ms,
            seed: self.seed,
            pops: self
                .pops
                .values()
                .map(|p| PopSpec { id: p.id.engine_id(), size: p.size, component: p.component.clone(), params: p.params.clone() })
                .collect(),
            projs: self
                .projs
                .values()
                .map(|j| ProjSpec {
                    id: j.id.engine_id(),
                    pre: j.pre.engine_id(),
                    post: j.post.engine_id(),
                    synapse: j.synapse.clone(),
                    conn: j.conn.clone(),
                    weight: j.weight,
                    delay_ms: j.delay_ms,
                    params: j.params.clone(),
                })
                .collect(),
        }
    }

    /// Hash of everything that needs a rebuild. Only comparable within one process.
    /// `flipped`, `doc_id`, names and positions are layout/bookkeeping and are deliberately NOT hashed.
    pub fn structure_hash(&self, catalog: &Catalog) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.dt_ms.to_bits().hash(&mut h);
        self.seed.hash(&mut h);
        for p in self.pops.values() {
            p.id.hash(&mut h);
            p.component.hash(&mut h);
            p.size.hash(&mut h);
            let ir = catalog.get(&p.component);
            for (name, v) in &p.params {
                let live = ir.and_then(|c| c.params.iter().find(|d| &d.name == name)).map(|d| d.live).unwrap_or(false);
                if !live {
                    name.hash(&mut h);
                    v.to_bits().hash(&mut h);
                }
            }
        }
        for j in self.projs.values() {
            j.id.hash(&mut h);
            j.pre.hash(&mut h);
            j.post.hash(&mut h);
            j.synapse.hash(&mut h);
            hash_conn(&j.conn, &mut h);
            j.weight.to_bits().hash(&mut h);
            j.delay_ms.to_bits().hash(&mut h);
            for (name, v) in &j.params {
                name.hash(&mut h);
                v.to_bits().hash(&mut h);
            }
        }
        h.finish()
    }

    /// Build a model from a NetworkSpec (lessons). Pops are added in spec order (PopIds 1..), named by their
    /// spec id; projections in spec order with the first matching ports. Positions come from `layout`
    /// (else (0,0)). Returns the model and spec id -> PopId.
    pub fn from_spec(
        spec: &NetworkSpec,
        catalog: &Catalog,
        layout: &BTreeMap<String, [f64; 2]>,
    ) -> Result<(NetworkModel, BTreeMap<String, PopId>), String> {
        let mut m = NetworkModel::new();
        m.dt_ms = spec.dt_ms;
        m.seed = spec.seed;
        let mut map: BTreeMap<String, PopId> = BTreeMap::new();
        for ps in &spec.pops {
            let pos = layout.get(&ps.id).map_or(pos2(0.0, 0.0), |p| pos2(p[0] as f32, p[1] as f32));
            let id = m
                .add_pop(catalog, &ps.component, pos)
                .ok_or_else(|| format!("Group {}: the component {} is not available. Swap the group for another component.", ps.id, ps.component))?;
            let pop = m.pops.get_mut(&id).expect("just added");
            pop.name = ps.id.clone();
            pop.size = ps.size;
            for (name, v) in &ps.params {
                if let Some(slot) = pop.params.iter_mut().find(|(n, _)| n == name) {
                    slot.1 = *v;
                } else {
                    pop.params.push((name.clone(), *v));
                }
            }
            map.insert(ps.id.clone(), id);
        }
        for q in &spec.projs {
            let (Some(&pre), Some(&post)) = (map.get(&q.pre), map.get(&q.post)) else {
                let bad = if map.contains_key(&q.pre) { &q.post } else { &q.pre };
                return Err(format!("Link {}: there is no group called {}", q.id, bad));
            };
            let pre_comp = m.pops[&pre].component.clone();
            let post_comp = m.pops[&post].component.clone();
            let pre_port = catalog
                .ports(&pre_comp, PortDir::Out)
                .into_iter()
                .find(|p| p.ty == bionet_core::ports::PortType::Spikes)
                .map(|p| p.name.clone());
            let syn_out = catalog.get(&q.synapse).and_then(|ir| {
                let outs: Vec<_> = ir.ports.iter().filter(|p| p.dir == PortDir::Out && p.ty != bionet_core::ports::PortType::Spikes).collect();
                (outs.len() == 1).then(|| outs[0].ty)
            });
            let post_port = syn_out.and_then(|ty| catalog.ports(&post_comp, PortDir::In).into_iter().find(|p| p.ty == ty).map(|p| p.name.clone()));
            let (Some(pre_port), Some(post_port)) = (pre_port, post_port) else {
                return Err(format!("Link {}: these two components cannot be connected", q.id));
            };
            let from = PortRef { pop: pre, port: pre_port, dir: PortDir::Out };
            let to = PortRef { pop: post, port: post_port, dir: PortDir::In };
            let j = m.add_proj(catalog, &from, &to, &q.synapse);
            let proj = m.projs.get_mut(&j).expect("just added");
            proj.conn = q.conn.clone();
            proj.weight = q.weight;
            proj.delay_ms = q.delay_ms;
            for (name, v) in &q.params {
                if let Some(slot) = proj.params.iter_mut().find(|(n, _)| n == name) {
                    slot.1 = *v;
                } else {
                    proj.params.push((name.clone(), *v));
                }
            }
        }
        Ok((m, map))
    }

    pub fn demo(catalog: &Catalog) -> Self {
        let mut m = NetworkModel::new();
        let input = m.add_pop(catalog, "bionet.poisson", pos2(-300.0, 0.0)).expect("poisson");
        let e = m.add_pop(catalog, "bionet.lif", pos2(0.0, 0.0)).expect("lif");
        let i = m.add_pop(catalog, "bionet.lif", pos2(300.0, 0.0)).expect("lif");
        for (id, name, size) in [(input, "Random input", 200), (e, "Excitatory (E)", 1000), (i, "Inhibitory (I)", 250)] {
            let p = m.pops.get_mut(&id).expect("pop");
            p.name = name.to_string();
            p.size = size;
        }
        let out = |pop| PortRef { pop, port: "spikes".into(), dir: PortDir::Out };
        let inp = |pop| PortRef { pop, port: "i_syn".into(), dir: PortDir::In };
        let syn = "bionet.exp_cond";
        m.add_proj(catalog, &out(input), &inp(e), syn);
        m.add_proj(catalog, &out(e), &inp(i), syn);
        let j3 = m.add_proj(catalog, &out(i), &inp(e), syn);
        m.projs.get_mut(&j3).expect("proj").weight = 2.0;
        m.set_proj_param(j3, "e_rev", -80.0);
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_pop_defaults() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let id = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0));
        assert_eq!(id, Some(PopId(1)));
        let p = &m.pops[&PopId(1)];
        assert_eq!(p.size, 1);
        assert_eq!(p.name, "Neuron 1");
        assert_eq!(p.params.len(), 7);
        assert_eq!(p.params[0], ("tau_m".to_string(), 20.0));
        assert_eq!(p.params[6], ("i_e".to_string(), 0.0));
        assert_eq!(m.z_order, vec![PopId(1)]);
        assert!(m.add_pop(&c, "bionet.exp_cond", pos2(0.0, 0.0)).is_none());
        assert!(m.add_pop(&c, "nope", pos2(0.0, 0.0)).is_none());
    }

    #[test]
    fn remove_cascades() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.remove_pop(PopId(3));
        assert_eq!(m.projs.keys().copied().collect::<Vec<_>>(), vec![ProjId(1)]);
        assert_eq!(m.z_order, vec![PopId(1), PopId(2)]);
    }

    #[test]
    fn to_spec_demo() {
        let c = Catalog::builtin();
        let s = NetworkModel::demo(&c).to_spec();
        assert_eq!(s.pops.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), vec!["p1", "p2", "p3"]);
        assert_eq!(s.pops.iter().map(|p| p.size).collect::<Vec<_>>(), vec![200, 1000, 250]);
        assert_eq!(
            s.pops.iter().map(|p| p.component.as_str()).collect::<Vec<_>>(),
            vec!["bionet.poisson", "bionet.lif", "bionet.lif"]
        );
        assert_eq!(s.projs.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), vec!["j1", "j2", "j3"]);
        let j3 = &s.projs[2];
        assert_eq!((j3.pre.as_str(), j3.post.as_str()), ("p3", "p2"));
        assert_eq!(j3.weight, 2.0);
        assert_eq!(j3.params, vec![("tau_syn".to_string(), 5.0), ("e_rev".to_string(), -80.0)]);
        assert_eq!(s.projs[0].params, vec![("tau_syn".to_string(), 5.0), ("e_rev".to_string(), 0.0)]);
        assert!(s.projs.iter().all(|j| j.weight >= 0.0));
        assert_eq!(j3.synapse, "bionet.exp_cond");
        assert_eq!(j3.delay_ms, 1.5);
        assert_eq!(s.dt_ms, 0.1);
        assert_eq!(s.seed, 42);
    }

    #[test]
    fn hash_sensitivity() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let h0 = m.structure_hash(&c);
        m.pops.get_mut(&PopId(2)).unwrap().pos = pos2(5.0, 5.0);
        m.pops.get_mut(&PopId(2)).unwrap().name = "renamed".into();
        assert_eq!(m.structure_hash(&c), h0);
        m.set_param(PopId(2), "tau_m", 30.0);
        assert_eq!(m.structure_hash(&c), h0);
        m.set_param(PopId(2), "c_m", 300.0);
        assert_eq!(m.structure_hash(&c), h0);
        m.pops.get_mut(&PopId(2)).unwrap().size = 999;
        let h2 = m.structure_hash(&c);
        assert_ne!(h2, h0);
        let from = PortRef { pop: PopId(1), port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: PopId(3), port: "i_syn".into(), dir: PortDir::In };
        m.add_proj(&c, &from, &to, "bionet.exp_cond");
        let h3 = m.structure_hash(&c);
        assert_ne!(h3, h2);
        m.set_proj_param(ProjId(3), "e_rev", -70.0);
        assert_ne!(m.structure_hash(&c), h3);
    }

    #[test]
    fn hash_ignores_flip_and_doc_id() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let h0 = m.structure_hash(&c);
        m.pops.get_mut(&PopId(2)).unwrap().flipped = true;
        m.pops.get_mut(&PopId(2)).unwrap().doc_id = Some("e".into());
        m.projs.get_mut(&ProjId(1)).unwrap().doc_id = Some("j".into());
        assert_eq!(m.structure_hash(&c), h0);
    }

    fn lesson_net(path: &str) -> NetworkSpec {
        let l: bionet_lesson::Lesson = bionet_lesson::Lesson::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        l.network
    }

    #[test]
    fn from_spec_lesson1() {
        let c = Catalog::builtin();
        let spec = lesson_net(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/01_lif/lesson.json"));
        let (m, map) = NetworkModel::from_spec(&spec, &c, &BTreeMap::new()).unwrap();
        assert_eq!(map["cell_a"], PopId(1));
        assert_eq!(map["cell_b"], PopId(2));
        assert_eq!(m.pops[&PopId(1)].name, "cell_a");
        let back = m.to_spec();
        assert_eq!(back.pops.len(), 2);
        assert_eq!((back.pops[0].id.as_str(), back.pops[1].id.as_str()), ("p1", "p2"));
        for (a, b) in back.pops.iter().zip(&spec.pops) {
            assert_eq!(a.params, b.params);
            assert_eq!(a.size, b.size);
        }
    }

    #[test]
    fn from_spec_lesson0() {
        let c = Catalog::builtin();
        let spec = lesson_net(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/00_basics/lesson.json"));
        let (m, _) = NetworkModel::from_spec(&spec, &c, &BTreeMap::new()).unwrap();
        assert_eq!(m.projs.len(), 1);
        let j = &m.projs[&ProjId(1)];
        assert_eq!((j.pre, j.post), (PopId(1), PopId(2)));
        assert_eq!((j.pre_port.as_str(), j.post_port.as_str()), ("spikes", "i_syn"));
        assert!(matches!(j.conn, Connectivity::FixedProb(p) if (p - 0.1).abs() < 1e-12));
        assert_eq!(j.params, vec![("tau_syn".to_string(), 5.0), ("e_rev".to_string(), 0.0)]);
    }

    #[test]
    fn from_spec_errors() {
        let c = Catalog::builtin();
        let mut spec = lesson_net(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/00_basics/lesson.json"));
        spec.projs[0].post = "zzz".into();
        assert_eq!(
            NetworkModel::from_spec(&spec, &c, &BTreeMap::new()).unwrap_err(),
            "Link drive_to_cells: there is no group called zzz"
        );
        spec.pops[0].component = "nope".into();
        assert_eq!(
            NetworkModel::from_spec(&spec, &c, &BTreeMap::new()).unwrap_err(),
            "Group drive: the component nope is not available. Swap the group for another component."
        );
    }

    #[test]
    fn demo_names_say_what_they_are() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let names: Vec<&str> = m.pops.values().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Random input", "Excitatory (E)", "Inhibitory (I)"]);
    }

    fn lib() -> Catalog {
        crate::library::load_catalog().0
    }

    #[test]
    fn link_strength_defaults_and_param() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In };
        let j = m.add_proj(&c, &from, &to, "bionet.exp_curr");
        assert_eq!(m.projs[&j].weight, 100.0, "exp_curr's default w");
        m.set_proj_param(j, "w", -250.0);
        assert_eq!(m.projs[&j].weight, -250.0);
        assert_eq!(m.proj_param(j, "w"), Some(-250.0));
        let k = m.add_proj(&c, &from, &to, "bionet.exp_cond");
        assert_eq!(m.projs[&k].weight, 1.0, "built-in synapse without a w parameter");
    }

    #[test]
    fn drop_electrode_creates_source_and_link() {
        let c = lib();
        let mut m = NetworkModel::new();
        let target = m.add_pop(&c, "bionet.lif_curr", pos2(0.0, 0.0)).unwrap();
        let (src, j) = m.drop_electrode(&c, "book.stim_step", pos2(0.0, 0.0)).unwrap();
        let s = &m.pops[&src];
        assert_eq!((s.component.as_str(), s.size, s.name.as_str()), ("bionet.single_spike", 1, "Electrode source"));
        assert_eq!(m.param(src, "t_spike"), Some(1.0e7));
        assert!(s.pos.x < m.body(target).unwrap().left());
        let p = &m.projs[&j];
        assert_eq!((p.pre, p.post, p.post_port.as_str(), p.synapse.as_str()), (src, target, "i_syn", "book.stim_step"));
        assert!(matches!(p.conn, Connectivity::AllToAll));
        assert_eq!(p.weight, 300.0);
    }

    #[test]
    fn drop_electrode_refusals() {
        let c = lib();
        let mut m = NetworkModel::new();
        m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let n = m.pops.len();
        let miss = m.drop_electrode(&c, "book.stim_step", pos2(900.0, 900.0)).unwrap_err();
        assert!(miss.starts_with("Drop the electrode onto a neuron group"), "{miss}");
        let lif = m.drop_electrode(&c, "book.stim_step", pos2(0.0, 0.0)).unwrap_err();
        assert!(lif.contains("Simple neuron for current synapses"), "{lif}");
        assert_eq!(m.pops.len(), n);
        assert!(m.projs.is_empty());
    }

    #[test]
    fn hash_nonlive() {
        let mut comps = crate::builtin::builtin_components();
        comps[0].params.iter_mut().find(|p| p.name == "c_m").unwrap().live = false;
        let c = Catalog::new(comps);
        let mut m = NetworkModel::demo(&c);
        let h0 = m.structure_hash(&c);
        m.set_param(PopId(2), "c_m", 300.0);
        assert_ne!(m.structure_hash(&c), h0);
    }

    #[test]
    fn row_offsets_demo() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        assert_eq!(m.row_offsets(), vec![(PopId(1), 0, 200), (PopId(2), 200, 1000), (PopId(3), 1200, 250)]);
    }

    #[test]
    fn bring_to_front() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.bring_to_front(PopId(1));
        assert_eq!(m.z_order, vec![PopId(2), PopId(3), PopId(1)]);
    }
}
