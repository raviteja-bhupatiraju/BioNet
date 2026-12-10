//! Type-checked snapping for link creation, and which synapse a new link gets.
use crate::catalog::Catalog;
use crate::geom::{port_pos_flipped, ViewTransform};
use crate::ids::PopId;
use crate::model::NetworkModel;
use bionet_core::ir::{Kind, Trigger};
use bionet_core::ports::{PortDir, PortType};
use egui::Pos2;

pub const SNAP_RADIUS_PX: f32 = 24.0;

/// The built-in synapses, and the neurons each engine lets them drive.
pub const NATIVE_SYNAPSES: [&str; 2] = ["bionet.exp_cond", "bionet.exp_cond_stdp"];
pub const NATIVE_NEURON: &str = "bionet.lif";
const TIRING_NEURON: &str = "bionet.adaptive_lif";

/// Which synapse may drive which neuron, by the engine that runs the network.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pairing {
    /// The Julia engine (engine-julia/src/build.jl, projection plan): the built-in synapses drive only the built-in
    /// leaky integrate-and-fire neuron, and every other synapse drives only the other neurons. Also used while the
    /// engine is not known yet, since both engines run what it allows.
    #[default]
    Julia,
    /// The built-in engine also lets the built-in synapses drive the Tiring neuron (so its brake is a conductance
    /// that stops at -80 mV, as in lesson 3.4).
    BuiltIn,
}

impl Pairing {
    pub fn for_engine(engine_name: Option<&str>) -> Self {
        if engine_name == Some(crate::refclient::REF_ENGINE_NAME) {
            Pairing::BuiltIn
        } else {
            Pairing::Julia
        }
    }

    pub fn pairs(self, synapse: &str, post_component: &str) -> bool {
        let native = NATIVE_SYNAPSES.contains(&synapse);
        match self {
            Pairing::Julia => native == (post_component == NATIVE_NEURON),
            Pairing::BuiltIn if native => post_component == NATIVE_NEURON || post_component == TIRING_NEURON,
            Pairing::BuiltIn => post_component != NATIVE_NEURON,
        }
    }
}

/// Plain words for what a dot carries (B7, B11).
pub fn port_type_words(ty: PortType) -> &'static str {
    match ty {
        PortType::Spikes => "spikes",
        PortType::Voltage => "voltage",
        PortType::Current => "current",
        PortType::Conductance => "channel opening (conductance)",
        PortType::Rate => "firing rate",
        PortType::Modulator => "modulator signal",
        PortType::Error => "error signal",
        PortType::Reward => "reward signal",
        PortType::Data => "data",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortRef {
    pub pop: PopId,
    pub port: String,
    pub dir: PortDir,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SnapTarget {
    Valid { to: PortRef, synapse: String },
    Invalid { to: PortRef, reason: String },
}

/// A synapse or learning rule that turns spikes into `dst` (one out port of that type, an `on pre` rule). Electrodes
/// are never link synapses: they are added by dropping them onto a group.
fn accepts(catalog: &Catalog, syn: &str, dst: PortType) -> bool {
    let Some(ir) = catalog.get(syn) else { return false };
    if !matches!(ir.kind, Kind::Synapse | Kind::Plasticity) || crate::palette::is_electrode(&ir.name) || !ir.events.iter().any(|e| e.trigger == Trigger::OnPre) {
        return false;
    }
    let outs: Vec<_> = ir.ports.iter().filter(|p| p.dir == PortDir::Out).collect();
    outs.len() == 1 && outs[0].ty == dst
}

/// The synapse of a new link from a `src` dot to a `dst` dot of a `post_component` group: the checked one if it fits,
/// else the first fitting synapse in palette order. Err = a message for the student.
pub fn choose_synapse(catalog: &Catalog, pairing: Pairing, preferred: &str, src: PortType, dst: PortType, post_component: &str) -> Result<String, String> {
    if src != PortType::Spikes {
        return Err(format!("Can't connect: this output sends {}, but a link can only carry spikes. Start from an output dot that sends spikes.", port_type_words(src)));
    }
    let fits = |id: &str| accepts(catalog, id, dst) && pairing.pairs(id, post_component);
    if fits(preferred) {
        return Ok(preferred.to_string());
    }
    if let Some(s) = crate::palette::link_synapse_order(catalog).into_iter().find(|s| fits(&s.id)) {
        return Ok(s.id.clone());
    }
    if catalog.all().iter().any(|s| accepts(catalog, &s.id, dst)) {
        Err("Can't connect: none of your synapses can drive this group through this dot. Try another input dot.".to_string())
    } else {
        Err(format!("Can't connect: this input takes {}, but a link carries spikes. Try another left-hand dot.", port_type_words(dst)))
    }
}

/// The toast when a new link got another synapse than the checked one (B11).
pub fn substitution_note(catalog: &Catalog, preferred: &str, chosen: &str) -> Option<String> {
    (preferred != chosen).then(|| {
        let name = catalog.get(chosen).map_or_else(|| chosen.to_string(), |c| crate::palette::display_name(&c.name));
        format!("Used {name}: the checked synapse does not fit this input.")
    })
}

fn port_type(catalog: &Catalog, model: &NetworkModel, r: &PortRef) -> Option<PortType> {
    let pop = model.pops.get(&r.pop)?;
    catalog.port(&pop.component, &r.port).map(|p| p.ty)
}

/// A second link between the same two groups would hide under the first (fix3-a).
pub const ALREADY_LINKED: &str = "These two are already linked. Click the link to change it.";

pub fn evaluate(catalog: &Catalog, model: &NetworkModel, pairing: Pairing, preferred: &str, from: &PortRef, to: &PortRef) -> SnapTarget {
    let invalid = |reason: &str| SnapTarget::Invalid { to: to.clone(), reason: reason.to_string() };
    if from.dir != PortDir::Out || to.dir != PortDir::In {
        return invalid("Drag from an output dot to an input dot (outputs are on the right of a group, inputs on the left).");
    }
    let (Some(src), Some(dst)) = (port_type(catalog, model, from), port_type(catalog, model, to)) else {
        return invalid("That dot no longer exists. Try again.");
    };
    if model.projs.values().any(|j| j.pre == from.pop && j.post == to.pop) {
        return invalid(ALREADY_LINKED);
    }
    let post = model.pops.get(&to.pop).map(|p| p.component.as_str()).unwrap_or("");
    match choose_synapse(catalog, pairing, preferred, src, dst, post) {
        Ok(synapse) => SnapTarget::Valid { to: to.clone(), synapse },
        Err(reason) => SnapTarget::Invalid { to: to.clone(), reason },
    }
}

pub fn nearest_in_port(model: &NetworkModel, catalog: &Catalog, view: &ViewTransform, origin: Pos2, cursor: Pos2) -> Option<(PortRef, f32)> {
    let mut best: Option<(PortRef, f32)> = None;
    for pop in model.pops.values() {
        let body = crate::geom::body_rect(pop.pos, pop.size);
        let ports = catalog.ports(&pop.component, PortDir::In);
        for (k, decl) in ports.iter().enumerate() {
            let s = view.w2s(origin, port_pos_flipped(body, PortDir::In, k, ports.len(), pop.flipped));
            let d = (s - cursor).length();
            if d <= SNAP_RADIUS_PX && best.as_ref().is_none_or(|(_, bd)| d < *bd) {
                best = Some((PortRef { pop: pop.id, port: decl.name.clone(), dir: PortDir::In }, d));
            }
        }
    }
    best
}

/// Where a link dragged from `from` lands at `cursor`: the nearest input dot, else the input of the group under the
/// pointer (T4: a drop anywhere on a group's body connects).
pub fn snap(scene: &crate::hit::Scene, from: &PortRef, cursor: Pos2) -> Option<SnapTarget> {
    let eval = |to: &PortRef| evaluate(scene.catalog, scene.model, scene.pairing, scene.preferred_synapse, from, to);
    if let Some((to, _)) = nearest_in_port(scene.model, scene.catalog, scene.view, scene.origin, cursor) {
        return Some(eval(&to));
    }
    let pop = body_under(scene, from.pop, cursor)?;
    let targets: Vec<SnapTarget> = scene.catalog.ports(&pop.component, PortDir::In).iter().map(|d| eval(&PortRef { pop: pop.id, port: d.name.clone(), dir: PortDir::In })).collect();
    targets.iter().find(|t| matches!(t, SnapTarget::Valid { .. })).or(targets.first()).cloned()
}

/// Screen pixels around a group's body that still count as a drop on it.
const BODY_DROP_PX: f32 = 12.0;

/// The topmost group other than `except` whose body (plus a small margin) is under the pointer.
fn body_under<'a>(scene: &'a crate::hit::Scene, except: PopId, cursor: Pos2) -> Option<&'a crate::model::Population> {
    let world = scene.view.s2w(scene.origin, cursor);
    let margin = BODY_DROP_PX / scene.view.zoom.max(1e-3);
    scene.model.z_order.iter().rev().filter(|id| **id != except).filter_map(|id| scene.model.pops.get(id)).find(|p| crate::geom::body_rect(p.pos, p.size).expand(margin).contains(world))
}
#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::ir::{ComponentIr, Kind, PortDecl};
    use egui::pos2;

    #[test]
    fn lif_to_lif_valid() {
        let c = Catalog::builtin();
        assert_eq!(choose_synapse(&c, Pairing::Julia, "bionet.exp_cond", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    #[test]
    fn preferred_fallback() {
        let c = Catalog::builtin();
        assert_eq!(choose_synapse(&c, Pairing::Julia, "does.not.exist", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    #[test]
    fn invalid_reason() {
        let mut comps = crate::builtin::builtin_components();
        let mut v: ComponentIr = comps[0].clone();
        v.id = "test.vclamp".into();
        v.kind = Kind::Neuron;
        v.ports = vec![PortDecl { name: "v_cmd".into(), dir: PortDir::In, ty: PortType::Voltage }];
        comps.push(v);
        let c = Catalog::new(comps);
        assert_eq!(
            choose_synapse(&c, Pairing::Julia, "bionet.exp_cond", PortType::Spikes, PortType::Voltage, "test.vclamp"),
            Err("Can't connect: this input takes voltage, but a link carries spikes. Try another left-hand dot.".to_string())
        );
    }

    #[test]
    fn nearest_port() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let view = ViewTransform::default();
        let origin = pos2(0.0, 0.0);
        let e_in = view.w2s(origin, m.port_world_pos(&c, PopId(2), "i_syn", PortDir::In).unwrap());
        let (r, d) = nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(10.0, 0.0)).unwrap();
        assert_eq!((r.pop, r.port.as_str()), (PopId(2), "i_syn"));
        assert!((d - 10.0).abs() < 1e-3);
        assert!(nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(-30.0, 0.0)).is_none());
    }

    #[test]
    fn flipped_in_port() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        m.pops.get_mut(&PopId(2)).unwrap().flipped = true;
        let view = ViewTransform::default();
        let origin = pos2(0.0, 0.0);
        let e_in = view.w2s(origin, m.port_world_pos(&c, PopId(2), "i_syn", PortDir::In).unwrap());
        let (r, d) = nearest_in_port(&m, &c, &view, origin, e_in + egui::vec2(5.0, 0.0)).unwrap();
        assert_eq!((r.pop, r.port.as_str()), (PopId(2), "i_syn"));
        assert!((d - 5.0).abs() < 1e-3);
    }

    #[test]
    fn snap_valid_from_poisson() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let from = PortRef { pop: PopId(1), port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: PopId(3), port: "i_syn".into(), dir: PortDir::In };
        match evaluate(&c, &m, Pairing::Julia, "bionet.exp_cond", &from, &to) {
            SnapTarget::Valid { synapse, .. } => assert_eq!(synapse, "bionet.exp_cond"),
            other => panic!("{other:?}"),
        }
        // the demo's input already drives E: a second link would be drawn under the first
        let e = PortRef { pop: PopId(2), port: "i_syn".into(), dir: PortDir::In };
        assert_eq!(evaluate(&c, &m, Pairing::Julia, "bionet.exp_cond", &from, &e), SnapTarget::Invalid { to: e.clone(), reason: ALREADY_LINKED.into() });
        match evaluate(&c, &m, Pairing::Julia, "bionet.exp_cond", &to, &from) {
            SnapTarget::Invalid { reason, .. } => assert!(reason.starts_with("Drag from an output dot"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn non_spike_source() {
        let c = Catalog::builtin();
        assert_eq!(
            choose_synapse(&c, Pairing::Julia, "bionet.exp_cond", PortType::Voltage, PortType::Current, "bionet.lif"),
            Err("Can't connect: this output sends voltage, but a link can only carry spikes. Start from an output dot that sends spikes.".to_string())
        );
    }

    #[test]
    fn skips_bad_synapses() {
        let base = crate::builtin::builtin_components();
        let exp = base[2].clone();
        let mut no_onpre = exp.clone();
        no_onpre.id = "test.no_onpre".into();
        no_onpre.events.clear();
        no_onpre.ports = vec![PortDecl { name: "i".into(), dir: PortDir::Out, ty: PortType::Current }];
        let mut two_out = exp.clone();
        two_out.id = "test.two_out".into();
        two_out.ports = vec![
            PortDecl { name: "a".into(), dir: PortDir::Out, ty: PortType::Current },
            PortDecl { name: "b".into(), dir: PortDir::Out, ty: PortType::Current },
        ];
        let c = Catalog::new(vec![base[0].clone(), base[1].clone(), no_onpre, two_out, exp]);
        assert_eq!(choose_synapse(&c, Pairing::Julia, "test.no_onpre", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
        assert_eq!(choose_synapse(&c, Pairing::Julia, "test.two_out", PortType::Spikes, PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
    }

    /// The engines refuse a built-in synapse on a generated neuron and a generated synapse on the built-in neuron;
    /// the built-in engine also runs the built-in synapses into the Tiring neuron (F1: take turns in Walker).
    #[test]
    fn engine_pairing_rule() {
        let (c, _) = crate::library::load_catalog();
        for pairing in [Pairing::Julia, Pairing::BuiltIn] {
            let pick = |pref: &str, dst: PortType, post: &str| choose_synapse(&c, pairing, pref, PortType::Spikes, dst, post);
            assert_eq!(pick("bionet.exp_cond", PortType::Current, "bionet.izhikevich"), Ok("bionet.exp_curr".to_string()));
            assert_eq!(pick("bionet.exp_curr", PortType::Current, "bionet.lif"), Ok("bionet.exp_cond".to_string()));
            assert_eq!(pick("book.alpha_cond", PortType::Conductance, "book.lif_cond"), Ok("book.alpha_cond".to_string()));
            assert_eq!(pick("book.stdp_mult_alpha", PortType::Conductance, "book.lif_cond"), Ok("book.stdp_mult_alpha".to_string()));
        }
        let tiring = |pairing, pref: &str| choose_synapse(&c, pairing, pref, PortType::Spikes, PortType::Current, "bionet.adaptive_lif");
        assert_eq!(tiring(Pairing::Julia, "bionet.exp_cond"), Ok("bionet.exp_curr".to_string()));
        assert_eq!(tiring(Pairing::BuiltIn, "bionet.exp_cond"), Ok("bionet.exp_cond".to_string()));
        assert_eq!(tiring(Pairing::BuiltIn, "bionet.exp_cond_stdp"), Ok("bionet.exp_cond_stdp".to_string()));
        assert_eq!(Pairing::for_engine(Some("bionet-ref")), Pairing::BuiltIn);
        assert_eq!(Pairing::for_engine(None), Pairing::Julia);
    }

    /// T4: a link dropped anywhere on a group's body connects to its input; a drop on its own body or on empty
    /// canvas does not.
    #[test]
    fn a_drop_on_the_body_connects() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let view = ViewTransform::default();
        let scene = crate::hit::Scene { model: &m, catalog: &c, view: &view, origin: pos2(0.0, 0.0), clip: egui::Rect::EVERYTHING, preferred_synapse: "bionet.exp_cond", pairing: Pairing::BuiltIn };
        let from = PortRef { pop: PopId(1), port: "spikes".into(), dir: PortDir::Out };
        let centre = |p: PopId| view.w2s(pos2(0.0, 0.0), m.body(p).unwrap().center());
        match snap(&scene, &from, centre(PopId(3))) {
            Some(SnapTarget::Valid { to, synapse }) => assert_eq!((to.pop, to.port.as_str(), synapse.as_str()), (PopId(3), "i_syn", "bionet.exp_cond")),
            other => panic!("{other:?}"),
        }
        assert!(snap(&scene, &from, centre(PopId(1))).is_none(), "its own body");
        assert!(snap(&scene, &from, pos2(-5000.0, -5000.0)).is_none());
    }

    #[test]
    fn electrodes_never_chosen() {
        let (c, _) = crate::library::load_catalog();
        for n in crate::palette::ELECTRODES {
            let id = format!("book.{n}");
            assert!(c.get(&id).is_some(), "{id}");
            assert_eq!(choose_synapse(&c, Pairing::Julia, &id, PortType::Spikes, PortType::Current, "bionet.lif_curr"), Ok("bionet.exp_curr".to_string()), "{id}");
        }
    }

    #[test]
    fn fallback_reports_substitute() {
        let (c, _) = crate::library::load_catalog();
        assert_eq!(substitution_note(&c, "bionet.exp_cond", "bionet.exp_curr").as_deref(), Some("Used Current synapse: the checked synapse does not fit this input."));
        assert_eq!(substitution_note(&c, "bionet.exp_cond", "bionet.exp_cond"), None);
    }

    #[test]
    fn port_words() {
        assert_eq!(port_type_words(PortType::Current), "current");
        assert_eq!(port_type_words(PortType::Conductance), "channel opening (conductance)");
    }
}
