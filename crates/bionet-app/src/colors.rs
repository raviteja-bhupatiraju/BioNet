//! Okabe-Ito palette and role colours. Every colour used by the app comes from here.
use bionet_core::ir::Kind;
use bionet_core::ports::PortType;
use crate::catalog::Catalog;
use crate::ids::PopId;
use crate::model::NetworkModel;
use egui::Color32;
use std::collections::BTreeMap;

pub const BLACK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const ORANGE: Color32 = Color32::from_rgb(0xE6, 0x9F, 0x00);
pub const SKY_BLUE: Color32 = Color32::from_rgb(0x56, 0xB4, 0xE9);
pub const BLUISH_GREEN: Color32 = Color32::from_rgb(0x00, 0x9E, 0x73);
pub const YELLOW: Color32 = Color32::from_rgb(0xF0, 0xE4, 0x42);
pub const BLUE: Color32 = Color32::from_rgb(0x00, 0x72, 0xB2);
pub const VERMILLION: Color32 = Color32::from_rgb(0xD5, 0x5E, 0x00);
pub const REDDISH_PURPLE: Color32 = Color32::from_rgb(0xCC, 0x79, 0xA7);
/// The second excitatory group: pale cyan, so no group shares the Excite-link and success green (teal failed the
/// tritan check against sky blue).
pub const CYAN: Color32 = Color32::from_rgb(0xA5, 0xE3, 0xEA);
pub const WHITE: Color32 = Color32::WHITE;
pub const NEUTRAL: Color32 = Color32::GRAY;
pub const SERIES: [Color32; 5] = [SKY_BLUE, ORANGE, BLUISH_GREEN, REDDISH_PURPLE, BLUE];

pub fn series(i: usize) -> Color32 {
    SERIES[i % SERIES.len()]
}

pub fn kind_fill(kind: Kind) -> Color32 {
    match kind {
        Kind::Neuron => BLUE,
        Kind::Input => ORANGE,
        _ => REDDISH_PURPLE,
    }
}

pub fn port_type_color(t: PortType) -> Color32 {
    match t {
        PortType::Spikes => YELLOW,
        PortType::Voltage => SKY_BLUE,
        PortType::Current => BLUISH_GREEN,
        PortType::Conductance => ORANGE,
        PortType::Rate => REDDISH_PURPLE,
        _ => Color32::GRAY,
    }
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8 };
    Color32::from_rgba_unmultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

pub const POP_INPUT: [Color32; 2] = [ORANGE, YELLOW];
pub const POP_EXC: [Color32; 2] = [SKY_BLUE, CYAN];
pub const POP_INH: [Color32; 2] = [REDDISH_PURPLE, VERMILLION];
/// The second colour of each role, drawn with a double outline so neighbours differ by shape too (DN8).
pub const SECOND_OF_ROLE: [Color32; 3] = [YELLOW, CYAN, VERMILLION];
pub const POP_OTHER: Color32 = Color32::from_rgb(0x9A, 0xA5, 0xB8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopRole {
    Input,
    Excitatory,
    Inhibitory,
    Other,
}

/// Input: kind Input. Inhibitory: a neuron with at least one outgoing projection, all of them inhibitory.
/// Excitatory: any other neuron. Other: any other kind.
pub fn pop_role(model: &NetworkModel, catalog: &Catalog, pop: PopId) -> PopRole {
    let Some(p) = model.pops.get(&pop) else { return PopRole::Other };
    match catalog.get(&p.component).map(|c| c.kind) {
        Some(Kind::Input) => PopRole::Input,
        Some(Kind::Neuron) => {
            let out: Vec<_> = model.projs.values().filter(|j| j.pre == pop).collect();
            if !out.is_empty() && out.iter().all(|j| crate::links::is_inhibitory(j, model)) {
                PopRole::Inhibitory
            } else {
                PopRole::Excitatory
            }
        }
        _ => PopRole::Other,
    }
}

/// The k-th population of a role (PopId order) gets that role's palette[k % 2].
pub fn population_colors(model: &NetworkModel, catalog: &Catalog) -> BTreeMap<PopId, Color32> {
    let mut counts = [0usize; 3];
    let mut out = BTreeMap::new();
    for id in model.pops.keys() {
        let col = match pop_role(model, catalog, *id) {
            PopRole::Input => {
                counts[0] += 1;
                POP_INPUT[(counts[0] - 1) % 2]
            }
            PopRole::Excitatory => {
                counts[1] += 1;
                POP_EXC[(counts[1] - 1) % 2]
            }
            PopRole::Inhibitory => {
                counts[2] += 1;
                POP_INH[(counts[2] - 1) % 2]
            }
            PopRole::Other => POP_OTHER,
        };
        out.insert(*id, col);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cat() -> Catalog {
        crate::library::load_catalog().0
    }

    #[test]
    fn demo_roles() {
        let c = cat();
        let m = NetworkModel::demo(&c);
        let cols = population_colors(&m, &c);
        for (id, p) in &m.pops {
            let role = pop_role(&m, &c, *id);
            let want = match role {
                PopRole::Input => ORANGE,
                PopRole::Excitatory => SKY_BLUE,
                PopRole::Inhibitory => REDDISH_PURPLE,
                PopRole::Other => POP_OTHER,
            };
            assert_eq!(cols[id], want, "{}", p.name);
        }
        assert!(m.pops.keys().any(|id| pop_role(&m, &c, *id) == PopRole::Input));
        assert!(m.pops.keys().any(|id| pop_role(&m, &c, *id) == PopRole::Inhibitory));
    }

    #[test]
    fn two_excitatory_and_wrap() {
        let c = cat();
        let mut m = NetworkModel::new();
        for k in 0..3 {
            m.add_pop(&c, "bionet.lif", egui::pos2(k as f32 * 300.0, 0.0));
        }
        let cols: Vec<Color32> = population_colors(&m, &c).values().copied().collect();
        assert_eq!(cols, vec![SKY_BLUE, CYAN, SKY_BLUE]);
    }

    #[test]
    fn lerp_mid() {
        assert_eq!(lerp(BLACK, Color32::WHITE, 0.5), Color32::from_rgba_unmultiplied(128, 128, 128, 255));
    }

    #[test]
    fn series_wraps() {
        assert_eq!(series(5), SKY_BLUE);
    }
}
