//! Defaults that work (D6): the size of a new part, the pattern and strength of a new link, and the one-control
//! Excite | Inhibit switch. Calibrated on the built-in engine (tests below): the first thing a student builds fires.
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::model::NetworkModel;
use crate::palette::LinkKind;
use crate::snap::PortRef;
use bionet_core::ir::Kind;
use bionet_core::ports::{PortDir, PortType};
use bionet_proto::Connectivity;

/// Links between groups this small (both ends) connect every cell to every cell, so a synapse always exists and every
/// cell of a group gets the same volley (T7: a wave crosses a chain of 20-cell groups whole).
pub const SMALL_GROUP: u32 = 20;
/// Bigger groups get a random pattern dense enough for this many senders per receiving cell.
pub const MIN_FAN_IN: f64 = 10.0;
/// Today's sparsest random pattern; denser when the sender group is small.
pub const BASE_PROB: f64 = 0.1;
/// Cells in a new Random spikes group and their rate (per ms): a light rain that makes a default Neuron fire
/// irregularly, a few times per second.
pub const RANDOM_SPIKES_SIZE: u32 = 10;
pub const RANDOM_SPIKES_RATE: f64 = 0.02;
/// Total excitatory conductance (nS) all senders of one receiver bring when they fire once: about 1.5x the jump from
/// rest to the firing line of a default Neuron. Divided by the fan-in, clamped to `EXCITE_NS_RANGE`.
pub const EXCITE_NS: f64 = 30.0;
pub const EXCITE_NS_RANGE: (f64, f64) = (0.5, 25.0);
/// The same for signed current synapses (pA), which drive neurons other than the built-in Neuron.
pub const EXCITE_PA: f64 = 1800.0;
pub const EXCITE_PA_RANGE: (f64, f64) = (20.0, 2500.0);
/// An inhibitory bump is about half an excitatory one at rest, so Inhibit doubles the strength.
pub const INHIBIT_FACTOR: f64 = 2.0;
pub const EXCITE_E_REV: f64 = 0.0;
pub const INHIBIT_E_REV: f64 = -80.0;
/// A brake lasts a little longer than a push (GABA-A-like, 10 ms): long enough to cover the gap between the spikes of
/// a neuron that holds another one down, so two Tiring neurons take turns instead of firing spike for spike.
pub const INHIBIT_TAU_SYN: f64 = 10.0;
/// A Learn link starts weak, so the cue does nothing before training, and learns within a few seconds of pairing: the
/// values Pavlov's bell and the Stage 5 lessons are calibrated with (R1; 20x the synapse's own learning step).
pub const LEARN_START_NS: f64 = 0.3;
pub const LEARN_PRESET: [(&str, f64); 3] = [("a_plus", 0.2), ("a_minus", 0.24), ("w_max", 4.0)];
/// An Excite loop (a group linked back onto itself) holds a memory. Its push lasts as long as the slow receptors
/// memory cells use (NMDA-like, 80 ms), so the group can stay on at a calm rate that a brake holds down; a fast loop
/// only fires all out or dies. It takes no share of the group's excitation.
pub const LOOP_TAU_SYN: f64 = 80.0;
/// Total loop conductance (nS) over a cell's senders: 0.15 nS each in a 20-cell group, which holds a memory at about
/// 45 spikes a second under the referee or brake of Stage 4 (calibrated in `tutorial/path/s4_decide`).
pub const LOOP_NS: f64 = 3.0;

/// Cells in a new group of a component (`name` is its short name, `kind` its kind).
pub fn group_size(name: &str, kind: Kind) -> u32 {
    match (kind, name) {
        (Kind::Input, "poisson") => RANDOM_SPIKES_SIZE,
        (Kind::Input, n) if n.starts_with("poisson") => RANDOM_SPIKES_SIZE,
        _ => 1,
    }
}

/// Parameter values a new part from the shelf starts with, where the component's own default does not work.
pub fn part_presets(name: &str) -> &'static [(&'static str, f64)] {
    match name {
        "poisson" => &[("rate", RANDOM_SPIKES_RATE)],
        // tires over about half a second, so two of them with Inhibit links both ways take turns (F8; calibration
        // test shelf_tiring_neurons_take_turns)
        "adaptive_lif" => &[("tau_a", 500.0), ("b_a", 20.0)],
        _ => &[],
    }
}

/// The pattern of a new link from `pre` cells to `post` cells.
pub fn link_pattern(pre: u32, post: u32) -> Connectivity {
    if pre <= SMALL_GROUP && post <= SMALL_GROUP {
        Connectivity::AllToAll
    } else {
        Connectivity::FixedProb((MIN_FAN_IN / pre.max(1) as f64).clamp(BASE_PROB, 1.0))
    }
}

/// Expected number of sending cells per receiving cell.
pub fn fan_in(conn: &Connectivity, pre: u32) -> f64 {
    match conn {
        Connectivity::AllToAll => pre as f64,
        Connectivity::FixedProb(p) => p * pre as f64,
        Connectivity::OneToOne => 1.0,
        Connectivity::FixedInDegree(k) => *k as f64,
    }
}

/// How a synapse sets whether it excites or inhibits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignStyle {
    /// A target voltage (`e_rev`): 0 mV excites, -80 mV inhibits.
    Reversal,
    /// A signed current strength: positive excites, negative inhibits.
    Signed,
    /// Fixed by the synapse type (electrodes, `_inh` synapses).
    Fixed,
}

pub fn sign_style(catalog: &Catalog, synapse: &str) -> SignStyle {
    let Some(ir) = catalog.get(synapse) else { return SignStyle::Fixed };
    if ir.params.iter().any(|p| p.name == "e_rev") {
        SignStyle::Reversal
    } else if !crate::palette::is_electrode(&ir.name) && !ir.id.contains("_inh") && crate::links::strength(catalog, synapse).min < 0.0 {
        SignStyle::Signed
    } else {
        SignStyle::Fixed
    }
}

/// The excitatory strength of a new link with `fan_in` senders per receiver; None keeps the synapse's own default.
pub fn excite_strength(style: SignStyle, fan_in: f64) -> Option<f64> {
    let k = fan_in.max(1.0);
    match style {
        SignStyle::Reversal => Some((EXCITE_NS / k).clamp(EXCITE_NS_RANGE.0, EXCITE_NS_RANGE.1)),
        SignStyle::Signed => Some((EXCITE_PA / k).clamp(EXCITE_PA_RANGE.0, EXCITE_PA_RANGE.1)),
        SignStyle::Fixed => None,
    }
}

/// Pattern and strength of a freshly drawn link `j`, from the sizes of its two ends (D6). The excitation into one
/// neuron is shared: a second link into it gets its share, and the links already there that still have their default
/// strength give up theirs (F19), so two buttons ring a bell only together. A Learn link starts weak and takes no share.
pub fn apply_link_defaults(model: &mut NetworkModel, catalog: &Catalog, j: ProjId) {
    let Some(p) = model.projs.get(&j) else { return };
    let size = |id| model.pops.get(&id).map_or(1, |q| q.size);
    let conn = link_pattern(size(p.pre), size(p.post));
    let style = sign_style(catalog, &p.synapse);
    let learn = is_learn_synapse(&p.synapse);
    model.projs.get_mut(&j).expect("checked").conn = conn;
    if learn {
        set_learn_defaults(model, catalog, j);
        return;
    }
    if style == SignStyle::Fixed {
        return;
    }
    if is_memory_loop(model, catalog, j) {
        set_loop_defaults(model, catalog, j);
        return;
    }
    let before = excite_fan_in(model, catalog, j, false);
    let after = excite_fan_in(model, catalog, j, true);
    share_excitation(model, catalog, j, style, before, after);
    let Some(w) = excite_strength(style, after) else { return };
    set_weight(model, catalog, j, w);
}

/// True for the Learn link's synapse (spike-timing learning).
pub fn is_learn_synapse(synapse: &str) -> bool {
    synapse == crate::palette::link_synapse(crate::palette::LinkKind::Learn)
}

/// True when the link is a Learn link.
pub fn is_learn(model: &NetworkModel, j: ProjId) -> bool {
    model.projs.get(&j).is_some_and(|p| is_learn_synapse(&p.synapse))
}

/// True for a conductance link from a group back onto itself that is not a Learn link: it gets the memory-loop
/// defaults while it excites.
fn is_memory_loop(model: &NetworkModel, catalog: &Catalog, j: ProjId) -> bool {
    model.projs.get(&j).is_some_and(|p| p.pre == p.post && !is_learn_synapse(&p.synapse) && sign_style(catalog, &p.synapse) == SignStyle::Reversal)
}

/// A memory loop's default strength for `fan_in` senders per cell.
pub fn loop_strength(fan_in: f64) -> f64 {
    (LOOP_NS / fan_in.max(1.0)).clamp(0.01, EXCITE_NS_RANGE.1)
}

fn own_fan_in(model: &NetworkModel, j: ProjId) -> f64 {
    model.projs.get(&j).map_or(1.0, |p| fan_in(&p.conn, model.pops.get(&p.pre).map_or(1, |x| x.size)))
}

/// A memory loop that excites: the slow push and its own strength.
fn set_loop_defaults(model: &mut NetworkModel, catalog: &Catalog, j: ProjId) {
    model.set_proj_param(j, "tau_syn", LOOP_TAU_SYN);
    set_weight(model, catalog, j, loop_strength(own_fan_in(model, j)));
}

/// A Learn link's start: weak, with the learning step that shows within a run.
fn set_learn_defaults(model: &mut NetworkModel, catalog: &Catalog, j: ProjId) {
    set_weight(model, catalog, j, LEARN_START_NS);
    for (name, v) in LEARN_PRESET {
        model.set_proj_param(j, name, v);
    }
}

/// Senders per cell of the excitatory links into `j`'s target with `j`'s kind of strength, with or without `j`.
fn excite_fan_in(model: &NetworkModel, catalog: &Catalog, j: ProjId, with_j: bool) -> f64 {
    let Some(p) = model.projs.get(&j) else { return 0.0 };
    let style = sign_style(catalog, &p.synapse);
    model
        .projs
        .values()
        .filter(|q| q.post == p.post && q.pre != q.post && (q.id != j || with_j) && sign_style(catalog, &q.synapse) == style && !is_learn_synapse(&q.synapse) && (q.id == j || !is_inhibit(model, q.id)))
        .map(|q| fan_in(&q.conn, model.pops.get(&q.pre).map_or(1, |x| x.size)))
        .sum()
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// The other excitatory links into `j`'s target that still have the default strength for `before` senders get the one
/// for `after` senders.
fn share_excitation(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, style: SignStyle, before: f64, after: f64) {
    let (Some(old), Some(new)) = (excite_strength(style, before), excite_strength(style, after)) else { return };
    let Some(post) = model.projs.get(&j).map(|p| p.post) else { return };
    let others: Vec<ProjId> = model
        .projs
        .values()
        .filter(|q| q.post == post && q.pre != q.post && q.id != j && sign_style(catalog, &q.synapse) == style && !is_learn_synapse(&q.synapse) && !is_inhibit(model, q.id) && same(q.weight.abs(), old))
        .map(|q| q.id)
        .collect();
    for k in others {
        set_weight(model, catalog, k, new);
    }
}

/// Sets a link's Strength: through the synapse's weight parameter when it has one (`w`, `w0`), else the weight.
pub fn set_weight(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, w: f64) {
    let Some(synapse) = model.projs.get(&j).map(|p| p.synapse.clone()) else { return };
    match crate::links::strength(catalog, &synapse).param {
        Some(name) => model.set_proj_param(j, &name, w),
        None => model.projs.get_mut(&j).expect("checked").weight = w,
    }
}

/// A link's Strength (the synapse's weight parameter when it has one, else the weight).
pub fn weight(model: &NetworkModel, catalog: &Catalog, j: ProjId) -> Option<f64> {
    let p = model.projs.get(&j)?;
    match crate::links::strength(catalog, &p.synapse).param {
        Some(name) => model.proj_param(j, &name),
        None => Some(p.weight),
    }
}

/// The strength of every link into `post`, to compare after a new link took its share.
pub fn strengths_into(model: &NetworkModel, catalog: &Catalog, post: PopId) -> Vec<(ProjId, f64)> {
    model.projs.values().filter(|q| q.post == post).filter_map(|q| Some((q.id, weight(model, catalog, q.id)?))).collect()
}

/// One line when a new link re-split the links already into its target (Critic L2): a circuit that worked must not
/// change without a word.
pub fn shared_note(model: &NetworkModel, catalog: &Catalog, before: &[(ProjId, f64)]) -> Option<String> {
    let (k, old, new) = before.iter().find_map(|(k, old)| weight(model, catalog, *k).filter(|new| !same(*new, *old)).map(|new| (*k, *old, new)))?;
    let p = model.projs.get(&k)?;
    let name = &model.pops.get(&p.post)?.name;
    let unit = crate::links::strength(catalog, &p.synapse).unit;
    let f = |v: f64| crate::inspector::format_sig(v, 2);
    Some(format!("The links into \u{201c}{name}\u{201d} now share the work: each is {} {unit} (was {}), so the inputs fire it together.", f(new), f(old)))
}

/// Coach fix for a link without synapses: every cell to every cell, at the working strength, keeping its sign.
pub fn connect_all(model: &mut NetworkModel, catalog: &Catalog, j: ProjId) {
    let inhibit = is_inhibit(model, j);
    let Some(p) = model.projs.get(&j) else { return };
    let style = sign_style(catalog, &p.synapse);
    let senders = model.pops.get(&p.pre).map_or(1, |q| q.size);
    model.projs.get_mut(&j).expect("checked").conn = Connectivity::AllToAll;
    let Some(w) = excite_strength(style, senders as f64) else { return };
    let w = match (inhibit, style) {
        (false, _) => w,
        (true, SignStyle::Signed) => -INHIBIT_FACTOR * w,
        (true, _) => INHIBIT_FACTOR * w,
    };
    set_weight(model, catalog, j, w);
}

/// Coach fix for a neuron nothing drives: a Random spikes part to its left with an Excite link into it.
pub fn add_random_spikes(model: &mut NetworkModel, catalog: &Catalog, pairing: crate::snap::Pairing, pop: PopId) {
    let Some(target) = model.pops.get(&pop) else { return };
    let (component, flipped) = (target.component.clone(), target.flipped);
    let body = model.body(pop).expect("exists");
    let at = egui::pos2(if flipped { body.right() + 160.0 } else { body.left() - 160.0 }, body.center().y);
    let Some(src) = model.add_part(catalog, "bionet.poisson", at) else { return };
    let Some(port) = catalog.ports(&component, PortDir::In).into_iter().next().map(|p| (p.name.clone(), p.ty)) else { return };
    let Ok(synapse) = crate::snap::choose_synapse(catalog, pairing, "bionet.exp_cond", PortType::Spikes, port.1, &component) else { return };
    let from = PortRef { pop: src, port: "spikes".into(), dir: PortDir::Out };
    model.add_link(catalog, &from, &PortRef { pop, port: port.0, dir: PortDir::In }, &synapse);
}

/// True when the link inhibits.
pub fn is_inhibit(model: &NetworkModel, j: ProjId) -> bool {
    model.projs.get(&j).is_some_and(|p| crate::links::is_inhibitory(p, model))
}

/// The Excite | Inhibit switch: flips the target voltage (or the sign of a current strength) and doubles the strength
/// on the way to Inhibit, halves it on the way back. False when this synapse type cannot switch.
pub fn set_inhibit(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, inhibit: bool) -> bool {
    let Some(p) = model.projs.get(&j) else { return false };
    let style = sign_style(catalog, &p.synapse);
    if style == SignStyle::Fixed {
        return false;
    }
    if is_inhibit(model, j) == inhibit {
        return true;
    }
    let (w, synapse) = (p.weight.abs(), p.synapse.clone());
    let own = fan_in(&p.conn, model.pops.get(&p.pre).map_or(1, |x| x.size));
    let with_j = excite_fan_in(model, catalog, j, true);
    let without_j = excite_fan_in(model, catalog, j, false);
    let memory_loop = is_memory_loop(model, catalog, j);
    // a link at its shared (or loop) default strength becomes a brake of its own default strength (brakes are not
    // shared), and back
    let excite_default = if memory_loop { Some(loop_strength(own)) } else { excite_strength(style, with_j) };
    let pooled = excite_default.is_some_and(|d| same(w, d));
    let mag = match (inhibit, pooled) {
        (true, true) => INHIBIT_FACTOR * excite_strength(style, own).unwrap_or(w),
        (true, false) => INHIBIT_FACTOR * w,
        (false, _) if excite_strength(style, own).is_some_and(|d| same(w, INHIBIT_FACTOR * d)) => excite_default.unwrap_or(w),
        (false, _) => w / INHIBIT_FACTOR,
    };
    set_weight(model, catalog, j, if style == SignStyle::Signed && inhibit { -mag } else { mag });
    if style == SignStyle::Reversal {
        model.set_proj_param(j, "e_rev", if inhibit { INHIBIT_E_REV } else { EXCITE_E_REV });
        let excite_tau = catalog.get(&synapse).and_then(|ir| ir.params.iter().find(|d| d.name == "tau_syn")).map(|d| d.default);
        let excite_tau = if memory_loop { Some(LOOP_TAU_SYN) } else { excite_tau };
        if let (Some(tau), Some(_)) = (excite_tau, model.proj_param(j, "tau_syn")) {
            model.set_proj_param(j, "tau_syn", if inhibit { INHIBIT_TAU_SYN } else { tau });
        }
    }
    // the excitation left into the target is shared again
    let (before, after) = if inhibit { (with_j, without_j) } else { (without_j, with_j) };
    share_excitation(model, catalog, j, style, before, after);
    true
}

/// What a link is: Learn, Inhibit or Excite.
pub fn kind_of(model: &NetworkModel, j: ProjId) -> LinkKind {
    if is_learn(model, j) {
        LinkKind::Learn
    } else if is_inhibit(model, j) {
        LinkKind::Inhibit
    } else {
        LinkKind::Excite
    }
}

/// True when a link can be switched to Learn: a conductance link (a target voltage, not a signed current).
pub fn can_learn(model: &NetworkModel, catalog: &Catalog, j: ProjId) -> bool {
    model.projs.get(&j).is_some_and(|p| sign_style(catalog, &p.synapse) == SignStyle::Reversal)
}

/// The Excite | Inhibit | Learn switch (R2). To Learn, the link gets the learning synapse and starts weak, and the
/// excitation it held is shared again; from Learn, it gets the plain synapse and its share of the excitation (then
/// Inhibit as usual). False when this link cannot become `kind`.
pub fn set_kind(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, kind: LinkKind) -> bool {
    let from = kind_of(model, j);
    if from == kind {
        return true;
    }
    if (kind == LinkKind::Learn || from == LinkKind::Learn) && !can_learn(model, catalog, j) {
        return false;
    }
    match (from, kind) {
        (_, LinkKind::Learn) => {
            if from == LinkKind::Inhibit {
                set_inhibit(model, catalog, j, false);
            }
            let (with_j, without_j) = (excite_fan_in(model, catalog, j, true), excite_fan_in(model, catalog, j, false));
            set_synapse(model, catalog, j, crate::palette::link_synapse(LinkKind::Learn));
            set_learn_defaults(model, catalog, j);
            share_excitation(model, catalog, j, SignStyle::Reversal, with_j, without_j);
            true
        }
        (LinkKind::Learn, _) => {
            set_synapse(model, catalog, j, crate::palette::link_synapse(LinkKind::Excite));
            let (before, after) = (excite_fan_in(model, catalog, j, false), excite_fan_in(model, catalog, j, true));
            share_excitation(model, catalog, j, SignStyle::Reversal, before, after);
            if is_memory_loop(model, catalog, j) {
                set_loop_defaults(model, catalog, j);
            } else if let Some(w) = excite_strength(SignStyle::Reversal, after) {
                set_weight(model, catalog, j, w);
            }
            kind == LinkKind::Excite || set_inhibit(model, catalog, j, true)
        }
        _ => set_inhibit(model, catalog, j, kind == LinkKind::Inhibit),
    }
}

/// Swaps a link's synapse type; its parameters start at the new synapse's defaults.
fn set_synapse(model: &mut NetworkModel, catalog: &Catalog, j: ProjId, synapse: &str) {
    let params = catalog.get(synapse).map(|ir| ir.params.iter().map(|p| (p.name.clone(), p.default)).collect()).unwrap_or_default();
    if let Some(p) = model.projs.get_mut(&j) {
        p.synapse = synapse.to_string();
        p.params = params;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn lib() -> Catalog {
        crate::library::load_catalog().0
    }

    fn link(m: &mut NetworkModel, c: &Catalog, a: PopId, b: PopId, syn: &str) -> ProjId {
        let to = m.pops[&b].component.clone();
        let port = c.ports(&to, PortDir::In).first().map(|p| p.name.clone()).unwrap();
        m.add_link(c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port, dir: PortDir::In }, syn)
    }

    #[test]
    fn small_groups_connect_all_big_ones_keep_ten_inputs() {
        let pat = |a, b| format!("{:?}", link_pattern(a, b));
        assert_eq!(pat(1, 1), "AllToAll");
        assert_eq!(pat(20, 20), "AllToAll");
        assert_eq!(pat(40, 1), "FixedProb(0.25)");
        assert_eq!(pat(1000, 1000), "FixedProb(0.1)");
        assert_eq!(pat(5, 100), "FixedProb(1.0)");
        assert!(fan_in(&link_pattern(50, 50), 50) >= MIN_FAN_IN);
    }

    #[test]
    fn strength_scales_with_senders() {
        assert_eq!(excite_strength(SignStyle::Reversal, 1.0), Some(25.0));
        assert_eq!(excite_strength(SignStyle::Reversal, 10.0), Some(3.0));
        assert_eq!(excite_strength(SignStyle::Reversal, 100.0), Some(0.5));
        assert_eq!(excite_strength(SignStyle::Signed, 1.0), Some(1800.0));
        assert_eq!(excite_strength(SignStyle::Fixed, 1.0), None);
    }

    #[test]
    fn new_parts_are_one_cell_and_random_spikes_a_light_rain() {
        let c = lib();
        let mut m = NetworkModel::new();
        for (comp, n) in [("bionet.lif", 1), ("bionet.adaptive_lif", 1), ("bionet.poisson", RANDOM_SPIKES_SIZE), ("bionet.regular_input", 1), ("bionet.single_spike", 1)] {
            let id = m.add_part(&c, comp, pos2(0.0, 0.0)).unwrap();
            assert_eq!(m.pops[&id].size, n, "{comp}");
        }
        assert_eq!(m.param(PopId(3), "rate"), Some(RANDOM_SPIKES_RATE));
        let lesson = m.add_pop(&c, "bionet.poisson", pos2(0.0, 0.0)).unwrap();
        assert_eq!(m.param(lesson, "rate"), Some(0.01), "documents and lessons keep the component's default");
    }

    #[test]
    fn new_links_get_a_synapse_and_a_strength_that_fits() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let j = link(&mut m, &c, a, b, "bionet.exp_cond");
        assert!(matches!(m.projs[&j].conn, Connectivity::AllToAll));
        assert_eq!(m.projs[&j].weight, 25.0);
        let r = m.add_part(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
        let b2 = m.add_pop(&c, "bionet.lif", pos2(300.0, 300.0)).unwrap();
        let k = link(&mut m, &c, r, b2, "bionet.exp_cond");
        assert_eq!(m.projs[&k].weight, 3.0);
        let t = m.add_pop(&c, "bionet.adaptive_lif", pos2(600.0, 0.0)).unwrap();
        let cur = link(&mut m, &c, a, t, "bionet.exp_curr");
        assert_eq!((m.projs[&cur].weight, m.proj_param(cur, "w")), (1800.0, Some(1800.0)));
        let b3 = m.add_pop(&c, "bionet.lif", pos2(300.0, 600.0)).unwrap();
        let learn = link(&mut m, &c, a, b3, "bionet.exp_cond_stdp");
        assert_eq!(m.projs[&learn].weight, LEARN_START_NS, "a Learn link starts weak");
        assert_eq!((m.proj_param(learn, "a_plus"), m.proj_param(learn, "a_minus"), m.proj_param(learn, "w_max")), (Some(0.2), Some(0.24), Some(4.0)));
        let k2 = link(&mut m, &c, r, b3, "bionet.exp_cond");
        assert_eq!((m.projs[&k2].weight, m.projs[&learn].weight), (3.0, LEARN_START_NS), "a Learn link takes no share of the excitation");
    }

    /// F19: a second link into the same neuron shares the excitation with the first one (still at its default), so
    /// neither alone fires it; a link the student set keeps its strength, and a brake is not shared.
    #[test]
    fn links_into_one_neuron_share_the_excitation() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, -100.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(0.0, 100.0)).unwrap();
        let bell = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let ja = link(&mut m, &c, a, bell, "bionet.exp_cond");
        assert_eq!(m.projs[&ja].weight, 25.0);
        let jb = link(&mut m, &c, b, bell, "bionet.exp_cond");
        assert_eq!((m.projs[&ja].weight, m.projs[&jb].weight), (15.0, 15.0));
        assert!(set_inhibit(&mut m, &c, jb, true));
        assert_eq!((m.projs[&ja].weight, m.projs[&jb].weight), (25.0, 50.0), "a brake is its own: the excitation is A's alone again");
        assert!(set_inhibit(&mut m, &c, jb, false));
        assert_eq!((m.projs[&ja].weight, m.projs[&jb].weight), (15.0, 15.0));
        set_weight(&mut m, &c, ja, 6.0);
        let d = m.add_pop(&c, "bionet.lif", pos2(0.0, 300.0)).unwrap();
        let jd = link(&mut m, &c, d, bell, "bionet.exp_cond");
        assert_eq!((m.projs[&ja].weight, m.projs[&jb].weight, m.projs[&jd].weight), (6.0, 10.0, 10.0), "the student's 6 stays");
    }

    /// Critic L2: a re-split of the links already there is said in one line; a first link says nothing.
    #[test]
    fn a_re_split_is_announced() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, -100.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(0.0, 100.0)).unwrap();
        let bell = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        m.pops.get_mut(&bell).unwrap().name = "Bell".into();
        let before = strengths_into(&m, &c, bell);
        link(&mut m, &c, a, bell, "bionet.exp_cond");
        assert_eq!(shared_note(&m, &c, &before), None);
        let before = strengths_into(&m, &c, bell);
        link(&mut m, &c, b, bell, "bionet.exp_cond");
        assert_eq!(shared_note(&m, &c, &before).as_deref(), Some("The links into \u{201c}Bell\u{201d} now share the work: each is 15 nS (was 25), so the inputs fire it together."));
    }

    #[test]
    fn excite_inhibit_switch_round_trips() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let j = link(&mut m, &c, a, b, "bionet.exp_cond");
        assert!(set_inhibit(&mut m, &c, j, true));
        assert!(is_inhibit(&m, j));
        assert_eq!((m.projs[&j].weight, m.proj_param(j, "e_rev"), m.proj_param(j, "tau_syn")), (50.0, Some(-80.0), Some(INHIBIT_TAU_SYN)));
        assert!(set_inhibit(&mut m, &c, j, true), "already inhibiting: no change");
        assert_eq!(m.projs[&j].weight, 50.0);
        assert!(set_inhibit(&mut m, &c, j, false));
        assert_eq!((m.projs[&j].weight, m.proj_param(j, "e_rev"), m.proj_param(j, "tau_syn")), (25.0, Some(0.0), Some(5.0)));
        let t = m.add_pop(&c, "bionet.adaptive_lif", pos2(600.0, 0.0)).unwrap();
        let cur = link(&mut m, &c, a, t, "bionet.exp_curr");
        assert!(set_inhibit(&mut m, &c, cur, true));
        assert_eq!((m.projs[&cur].weight, m.proj_param(cur, "w")), (-3600.0, Some(-3600.0)));
        assert!(is_inhibit(&m, cur));
        let e = m.add_electrode(&c, "book.stim_step", t).unwrap().1;
        assert!(!set_inhibit(&mut m, &c, e, true), "an electrode has no switch");
    }

    /// A loop holds a memory: slow and weak, outside the shared excitation; Inhibit makes it an ordinary brake, and
    /// back to Excite restores the loop defaults.
    #[test]
    fn a_loop_gets_the_slow_memory_push() {
        let c = lib();
        let mut m = NetworkModel::new();
        let cue = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let g = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        m.pops.get_mut(&g).unwrap().size = 20;
        let into = link(&mut m, &c, cue, g, "bionet.exp_cond");
        let lp = link(&mut m, &c, g, g, "bionet.exp_cond");
        let loop_state = |m: &NetworkModel| (m.projs[&lp].weight, m.proj_param(lp, "tau_syn"), m.proj_param(lp, "e_rev"));
        assert_eq!(loop_state(&m), (LOOP_NS / 20.0, Some(LOOP_TAU_SYN), Some(0.0)));
        assert_eq!(m.projs[&into].weight, 25.0, "the cue keeps its full strength: a loop takes no share");
        assert!(set_inhibit(&mut m, &c, lp, true));
        assert_eq!(loop_state(&m), (INHIBIT_FACTOR * 1.5, Some(INHIBIT_TAU_SYN), Some(INHIBIT_E_REV)));
        assert!(set_inhibit(&mut m, &c, lp, false));
        assert_eq!(loop_state(&m), (LOOP_NS / 20.0, Some(LOOP_TAU_SYN), Some(0.0)));
        assert!(set_kind(&mut m, &c, lp, LinkKind::Learn) && set_kind(&mut m, &c, lp, LinkKind::Excite));
        assert_eq!(loop_state(&m), (LOOP_NS / 20.0, Some(LOOP_TAU_SYN), Some(0.0)));
    }

    /// R2: the link switch has a third kind. Learn swaps in the learning synapse, weak; back to Excite takes the shared
    /// default again; Inhibit -> Learn -> Inhibit round-trips.
    #[test]
    fn link_kind_switch_includes_learn() {
        let c = lib();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, -100.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(0.0, 100.0)).unwrap();
        let post = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let ja = link(&mut m, &c, a, post, "bionet.exp_cond");
        let jb = link(&mut m, &c, b, post, "bionet.exp_cond");
        assert_eq!((m.projs[&ja].weight, m.projs[&jb].weight), (15.0, 15.0));
        assert!(set_kind(&mut m, &c, jb, LinkKind::Learn));
        assert_eq!(kind_of(&m, jb), LinkKind::Learn);
        assert_eq!((m.projs[&jb].synapse.as_str(), m.projs[&jb].weight, m.proj_param(jb, "a_plus")), ("bionet.exp_cond_stdp", LEARN_START_NS, Some(0.2)));
        assert_eq!(m.projs[&ja].weight, 25.0, "A holds all the excitation again");
        assert!(set_kind(&mut m, &c, jb, LinkKind::Excite));
        assert_eq!((m.projs[&jb].synapse.as_str(), m.projs[&ja].weight, m.projs[&jb].weight), ("bionet.exp_cond", 15.0, 15.0));
        assert!(set_kind(&mut m, &c, jb, LinkKind::Inhibit));
        assert!(set_kind(&mut m, &c, jb, LinkKind::Learn));
        assert!(!is_inhibit(&m, jb) && m.proj_param(jb, "e_rev") == Some(0.0));
        assert!(set_kind(&mut m, &c, jb, LinkKind::Inhibit));
        assert_eq!((kind_of(&m, jb), m.projs[&jb].weight, m.projs[&ja].weight), (LinkKind::Inhibit, 50.0, 25.0));
        let t = m.add_pop(&c, "bionet.adaptive_lif", pos2(600.0, 0.0)).unwrap();
        let cur = link(&mut m, &c, a, t, "bionet.exp_curr");
        assert!(!set_kind(&mut m, &c, cur, LinkKind::Learn), "a current link cannot learn");
    }

    /// Calibration on the built-in engine (D6, Critic acceptance test 8): the first things a student builds work.
    #[cfg(feature = "mock")]
    mod calibration {
        use super::*;

        const MS: f64 = 2000.0;

        /// Spikes per second of every group after `MS` of simulated time on the built-in engine.
        fn rates(m: &NetworkModel) -> Vec<f64> {
            let spec = m.to_spec();
            let mut eng = bionet_ref::RefEngine::build(&spec, &bionet_ref::builtin::all()).expect("builds on the built-in engine");
            eng.set_record_spikes(true);
            eng.run((MS / spec.dt_ms).round() as u64);
            let spikes = eng.take_spikes();
            spec.pops.iter().enumerate().map(|(i, p)| spikes.iter().filter(|s| s.pop as usize == i).count() as f64 / (p.size as f64 * MS / 1000.0)).collect()
        }

        fn pushed_neuron(m: &mut NetworkModel, c: &Catalog, x: f32, push_pa: f64) -> PopId {
            let id = m.add_pop(c, "bionet.lif", pos2(x, 0.0)).unwrap();
            m.set_param(id, "i_e", push_pa);
            id
        }

        #[test]
        fn random_spikes_make_a_neuron_fire() {
            let c = lib();
            let mut m = NetworkModel::new();
            let r = m.add_part(&c, "bionet.poisson", pos2(-300.0, 0.0)).unwrap();
            let n = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
            link(&mut m, &c, r, n, "bionet.exp_cond");
            let hz = rates(&m)[1];
            assert!((2.0..=15.0).contains(&hz), "Random spikes -> Neuron fires irregularly at a few per second: {hz} Hz");
        }

        #[test]
        fn a_firing_neuron_makes_the_next_one_fire() {
            let c = lib();
            let mut m = NetworkModel::new();
            let a = pushed_neuron(&mut m, &c, 0.0, 400.0);
            let b = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
            link(&mut m, &c, a, b, "bionet.exp_cond");
            let r = rates(&m);
            assert!(r[0] > 10.0, "the pushed neuron fires: {r:?}");
            assert!(r[1] >= 0.9 * r[0], "one spike of A makes B fire: {r:?}");
        }

        /// Two Tiring neurons from the shelf with these pushes and Inhibit links both ways (all defaults): how often
        /// the one firing changes after the first 200 ms, and the spikes of each, in 3 s.
        fn turns(push: (f64, f64)) -> (usize, usize, usize) {
            let c = lib();
            let mut m = NetworkModel::new();
            let a = m.add_part(&c, "bionet.adaptive_lif", pos2(0.0, 0.0)).unwrap();
            let b = m.add_part(&c, "bionet.adaptive_lif", pos2(300.0, 0.0)).unwrap();
            m.set_param(a, "i_e", push.0);
            m.set_param(b, "i_e", push.1);
            for (x, y) in [(a, b), (b, a)] {
                let j = link(&mut m, &c, x, y, crate::snap::choose_synapse(&c, crate::snap::Pairing::BuiltIn, "bionet.exp_cond", PortType::Spikes, PortType::Current, "bionet.adaptive_lif").unwrap().as_str());
                assert!(set_inhibit(&mut m, &c, j, true));
                assert_eq!((m.projs[&j].synapse.as_str(), m.proj_param(j, "e_rev"), m.proj_param(j, "tau_syn")), ("bionet.exp_cond", Some(-80.0), Some(INHIBIT_TAU_SYN)));
            }
            let spec = m.to_spec();
            let mut eng = bionet_ref::RefEngine::build(&spec, &bionet_ref::builtin::all()).expect("builds");
            eng.set_record_spikes(true);
            eng.run(30_000);
            let mut who: Vec<(u64, u32)> = eng.take_spikes().iter().filter(|s| s.step >= 2000).map(|s| (s.step, s.pop)).collect();
            who.sort();
            let switches = who.windows(2).filter(|w| w[0].1 != w[1].1).count();
            (switches, who.iter().filter(|w| w.1 == 0).count(), who.iter().filter(|w| w.1 == 1).count())
        }

        /// F8 / Critic test 9: Coach pushes (300 and the fix's 270), Walker's hint (400 / 380) and the edges of the
        /// range the Coach accepts give alternating bursts; the same push fires in lockstep (the Coach says so, P013).
        #[test]
        fn shelf_tiring_neurons_take_turns() {
            use crate::problems::{PUSH_PA, TURNS_APART, TURNS_FIX, TURNS_SAME};
            for strong in [PUSH_PA, 400.0, 500.0] {
                for ratio in [TURNS_FIX, 380.0 / 400.0, TURNS_SAME - 0.01, TURNS_APART + 0.01] {
                    let (switches, x, y) = turns((strong, strong * ratio));
                    let per_burst = (x + y) as f64 / (switches + 1) as f64;
                    assert!(switches >= 4 && x.min(y) >= 5 && per_burst >= 2.5, "{strong} pA x {ratio}: {switches} switches, {x} and {y} spikes");
                }
            }
            let (_, x, y) = turns((PUSH_PA, PUSH_PA));
            assert_eq!(x, y, "the same push: both fire together");
        }

        /// T7 (Domino 4): a chain of 20-cell groups with default links passes each synchronous wave on, once per wave.
        #[test]
        fn default_links_pass_a_wave_down_a_chain_of_groups() {
            let c = lib();
            let mut m = NetworkModel::new();
            let start = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
            m.pops.get_mut(&start).unwrap().size = 20;
            m.set_param(start, "i_e", 190.0);
            let mut prev = start;
            for k in 1..4 {
                let g = m.add_pop(&c, "bionet.lif", pos2(240.0 * k as f32, 0.0)).unwrap();
                m.pops.get_mut(&g).unwrap().size = 20;
                link(&mut m, &c, prev, g, "bionet.exp_cond");
                prev = g;
            }
            let r = rates(&m);
            assert!(r[0] > 3.0, "Start fires in waves: {r:?}");
            assert!(r[3] >= 0.9 * r[0] && r[3] <= 1.1 * r[0], "End fires once per wave of Start: {r:?}");
        }

        #[test]
        fn inhibit_silences_a_weakly_driven_neuron() {
            let c = lib();
            let mut m = NetworkModel::new();
            let rain = m.add_part(&c, "bionet.poisson", pos2(-300.0, 200.0)).unwrap();
            let b = m.add_pop(&c, "bionet.lif", pos2(0.0, 200.0)).unwrap();
            link(&mut m, &c, rain, b, "bionet.exp_cond");
            let free = rates(&m)[1];
            let brake = pushed_neuron(&mut m, &c, -300.0, 400.0);
            let j = link(&mut m, &c, brake, b, "bionet.exp_cond");
            assert!(set_inhibit(&mut m, &c, j, true));
            let braked = rates(&m)[1];
            assert!(free >= 2.0 && braked <= 0.2 * free, "the brake silences the neuron: {free} Hz -> {braked} Hz");
        }
    }
}
