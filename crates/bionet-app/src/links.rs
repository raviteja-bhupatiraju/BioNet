//! Projection bundle geometry: cubic beziers, fan offsets, widths, hit distances.
use crate::catalog::Catalog;
use crate::ids::{PopId, ProjId};
use crate::model::{NetworkModel, Projection};
use bionet_proto::Connectivity;
use egui::{pos2, vec2, Pos2};
use std::collections::BTreeMap;

pub const LINK_SAMPLES: usize = 24;
/// Links between the same two groups (e.g. a fast and a slow synapse) fan out this far apart, so each stays visible.
pub const FAN_SPACING: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkGeom {
    pub pts: [Pos2; 4],
}

pub fn link_geom(p0: Pos2, p3: Pos2, self_loop: bool, fan_index: usize, fan_count: usize) -> LinkGeom {
    link_geom_dirs(p0, 1.0, p3, 1.0, self_loop, fan_index, fan_count)
}

/// How far above the higher of the two groups (past a card's header) a backward link's loop passes (world units).
pub const LOOP_CLEARANCE: f32 = 48.0;

/// s0 = +1 when the out port faces right (pre not flipped), -1 when flipped; s3 = +1 when the in port faces
/// left (post not flipped), -1 when flipped. Without body sizes; see `link_geom_routed`.
pub fn link_geom_dirs(p0: Pos2, s0: f32, p3: Pos2, s3: f32, self_loop: bool, fan_index: usize, fan_count: usize) -> LinkGeom {
    link_geom_routed(p0, s0, p3, s3, self_loop, fan_index, fan_count, p0.y.min(p3.y))
}

/// Like `link_geom_dirs`; `top_y` is the upper edge (smallest y) of the two groups' bodies. A link that runs against
/// its out port's direction (backwards) loops above both groups instead of running back over the forward links
/// (B1), and stays in the canvas instead of under the Scope or the Coach line below it (Designer later 4): the
/// highest point of its curve is `LOOP_CLEARANCE` above `top_y`. Several backward links between the same groups
/// stack `FAN_SPACING` apart.
#[allow(clippy::too_many_arguments)]
pub fn link_geom_routed(p0: Pos2, s0: f32, p3: Pos2, s3: f32, self_loop: bool, fan_index: usize, fan_count: usize, top_y: f32) -> LinkGeom {
    let off = (fan_index as f32 - (fan_count as f32 - 1.0) / 2.0) * FAN_SPACING;
    if !self_loop && (p3.x - p0.x) * s0 < 0.0 {
        let dx = (p3.x - p0.x).abs();
        let y_top = top_y.min(p0.y).min(p3.y) - LOOP_CLEARANCE;
        // a cubic with both handles at height y is highest at t = 1/2: (p0.y + p3.y)/8 + 3y/4
        let y = ((y_top - (p0.y + p3.y) / 8.0) * 4.0 / 3.0).min(p0.y.min(p3.y) - (0.35 * dx).clamp(90.0, 220.0)) - off;
        let h0 = (2.5 * (p0.y - y_top)).clamp(60.0, 300.0);
        let h3 = (2.5 * (p3.y - y_top)).clamp(60.0, 300.0);
        return LinkGeom { pts: [p0, pos2(p0.x + h0 * s0, y), pos2(p3.x - h3 * s3, y), p3] };
    }
    let (mut p1, mut p2) = if self_loop {
        (p0 + vec2(60.0 * s0, -80.0), p3 + vec2(-60.0 * s3, -80.0))
    } else {
        let d = ((p3.x - p0.x).abs() * 0.5).max(40.0);
        (p0 + vec2(d * s0, 0.0), p3 - vec2(d * s3, 0.0))
    };
    let delta = p3 - p0;
    let dir = if delta.length() < 1e-3 { vec2(1.0, 0.0) } else { delta.normalized() };
    let perp = vec2(-dir.y, dir.x);
    p1 += perp * off;
    p2 += perp * off;
    LinkGeom { pts: [p0, p1, p2, p3] }
}

/// A forward link bends away from what would hide it: another group's body on its way, or a link from the same
/// dot running along it (Input -> brakes laid over Input -> crowd when the groups line up).
pub const BOW_STEP: f32 = 40.0;
const BOW_STEPS: usize = 8;
/// World units kept clear around a group body the link passes.
const BODY_CLEARANCE: f32 = 12.0;
/// Two curves closer than this (world units) over more than `OVERLAP_SHARE` of a link read as one line.
const OVERLAP_DIST: f32 = 10.0;
const OVERLAP_SHARE: f32 = 0.3;
const ROUTE_SAMPLES: usize = 48;

/// The link with both handles moved `h` across its chord (positive: to the chord's right-hand normal).
pub fn bow(g: &LinkGeom, h: f32) -> LinkGeom {
    let d = g.pts[3] - g.pts[0];
    let n = if d.length() < 1e-3 { vec2(0.0, 1.0) } else { vec2(-d.y, d.x).normalized() };
    LinkGeom { pts: [g.pts[0], g.pts[1] + n * h, g.pts[2] + n * h, g.pts[3]] }
}

fn crosses(poly: &[Pos2], bodies: &[egui::Rect]) -> bool {
    bodies.iter().any(|r| {
        let r = r.expand(BODY_CLEARANCE);
        poly.iter().any(|p| r.contains(*p))
    })
}

fn overlaps(poly: &[Pos2], others: &[Vec<Pos2>]) -> bool {
    let inner = &poly[1..poly.len() - 1];
    others.iter().any(|o| inner.iter().filter(|p| dist_point_polyline(**p, o) < OVERLAP_DIST).count() as f32 > OVERLAP_SHARE * inner.len() as f32)
}

/// `g` unchanged when it passes clear of `bodies` (other groups) and `siblings` (curves of links from the same dot),
/// else the smallest bow, `BOW_STEP` at a time and first away from what is in the way, that clears them.
pub fn route_clear(g: LinkGeom, bodies: &[egui::Rect], siblings: &[Vec<Pos2>]) -> LinkGeom {
    let clear = |c: &LinkGeom| {
        let poly = flatten(&c.pts, ROUTE_SAMPLES);
        !crosses(&poly, bodies) && !overlaps(&poly, siblings)
    };
    if clear(&g) {
        return g;
    }
    let (p0, d) = (g.pts[0], g.pts[3] - g.pts[0]);
    let normal = vec2(-d.y, d.x);
    let mid = |ps: &[Pos2]| ps.iter().fold(vec2(0.0, 0.0), |a, p| a + p.to_vec2()) / ps.len().max(1) as f32;
    let poly = flatten(&g.pts, ROUTE_SAMPLES);
    let blocker = bodies.iter().find(|r| poly.iter().any(|p| r.expand(BODY_CLEARANCE).contains(*p))).map(|r| r.center().to_vec2());
    let blocker = blocker.or_else(|| siblings.iter().find(|s| overlaps(&poly, std::slice::from_ref(s))).map(|s| mid(s)));
    let away = match blocker.map(|c| normal.dot(c - p0.to_vec2())) {
        Some(s) if s > 1e-3 => -1.0,
        Some(s) if s < -1e-3 => 1.0,
        // in line with the chord: bend up on screen
        _ if normal.y > 0.0 => -1.0,
        _ => 1.0,
    };
    (1..=BOW_STEPS)
        .flat_map(|k| [away, -away].map(|s| bow(&g, s * k as f32 * BOW_STEP)))
        .find(|c| clear(c))
        .unwrap_or_else(|| bow(&g, away * BOW_STEPS as f32 * BOW_STEP))
}

/// What a link's Strength (its weight) means for synapse `syn` (B2): the synapse parameter that receives the weight
/// (`w`, or `w0` for learning rules), its unit and range. Built-in conductance synapses keep the weight as state:
/// nS from 0 to 100.
#[derive(Clone, Debug, PartialEq)]
pub struct Strength {
    pub param: Option<String>,
    pub unit: String,
    pub min: f64,
    pub max: f64,
}

pub fn strength(catalog: &Catalog, syn: &str) -> Strength {
    let ir = catalog.get(syn);
    let decl = ir.and_then(|c| c.params.iter().find(|p| p.name == "w").or_else(|| c.params.iter().find(|p| p.name == "w0")));
    if let Some(d) = decl {
        return Strength { param: Some(d.name.clone()), unit: d.unit_label.clone(), min: d.min.unwrap_or(-1.0e6), max: d.max.unwrap_or(1.0e6) };
    }
    let unit = ir.and_then(|c| c.states.iter().find(|s| s.name == "w")).map(|s| s.unit_label.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| "nS".to_string());
    Strength { param: None, unit, min: 0.0, max: 100.0 }
}

/// Hover text of a link, in plain words (review 1): what kind of link, how strong, how long the message takes and how
/// active the sender is (`delay`: whether to say how late a spike arrives). The raw values stay in Details.
pub fn link_readout(p: &Projection, model: &NetworkModel, catalog: &Catalog, history: &crate::recording::SimHistory, delay: bool) -> String {
    let nm = |id: PopId| model.pops.get(&id).map(|q| q.name.clone()).unwrap_or_else(|| id.engine_id());
    let unit = strength(catalog, &p.synapse).unit;
    let kind = if is_inhibitory(p, model) { "Inhibit link (a brake)" } else { "Excite link" };
    let line = match (crate::defaults::is_learn_synapse(&p.synapse), history.weight_change(p.id)) {
        (true, Some((a, b))) => format!("Learn link, strength {} (it {})", learn_change(a, b, &unit), grew_word(a, b)),
        (true, None) => format!("Learn link: starts weak at {} {unit} and grows when its spikes help the next cell fire", sig(p.weight)),
        _ => format!("{kind}, strength {} {unit}", crate::lesson::text::value_words(crate::lesson::text::Measure::Plain, p.weight.abs())),
    };
    let mut lines = vec![format!("{} \u{2192} {}", nm(p.pre), nm(p.post)), line];
    if delay {
        lines.push(format!("Each spike arrives {} ms later", crate::lesson::text::ms(p.delay_ms)));
    }
    if history.latest_step.is_none() {
        lines.push(format!("{} has not run yet", nm(p.pre)));
    } else {
        let t_now = history.t_ms();
        let window = 500.0f64.min(t_now).max(history.dt_ms);
        let n = history.spikes_in_window(t_now, window).filter(|s| s.pop == p.pre).count() as f64;
        let size = model.pops.get(&p.pre).map_or(1, |q| q.size).max(1) as f64;
        let rate = crate::lesson::text::value_words(crate::lesson::text::Measure::Rate { each: size > 1.0 }, n / (size * window / 1000.0));
        lines.push(if rate == "no spikes" { format!("{} is quiet right now", nm(p.pre)) } else { format!("{} fires {rate} right now", nm(p.pre)) });
    }
    lines.join("\n")
}

fn sig(x: f64) -> String {
    crate::inspector::format_sig(x, 2)
}

/// A Learn link's strength from the start of the run to now: "0.3 \u{2192} 2.4 nS".
pub fn learn_change(start: f32, now: f32, unit: &str) -> String {
    format!("{} \u{2192} {} {unit}", sig(start as f64), sig(now as f64))
}

fn grew_word(start: f32, now: f32) -> &'static str {
    match now - start {
        d if d > 0.01 * start.abs().max(0.01) => "grew",
        d if d < -0.01 * start.abs().max(0.01) => "shrank",
        _ => "has not changed",
    }
}

/// The words on a Learn link's wire: how it starts, then how its strength changed in the run.
pub fn learn_words(change: Option<(f32, f32)>, unit: &str) -> String {
    match change {
        Some((a, b)) => format!("Learn \u{b7} {}", learn_change(a, b, unit)),
        None => "Learn \u{b7} starts weak".to_string(),
    }
}

/// Screen width of a Learn link: thin while weak, up to 4.5 px thicker at its strongest (`w_max`), so the eye sees
/// it grow during a run.
pub fn learn_width_px(w: f64, w_max: f64) -> f32 {
    2.5 + 4.5 * (w / w_max.max(1e-9)).clamp(0.0, 1.0) as f32
}

pub fn cubic_point(pts: &[Pos2; 4], t: f32) -> Pos2 {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    pos2(
        a * pts[0].x + b * pts[1].x + c * pts[2].x + d * pts[3].x,
        a * pts[0].y + b * pts[1].y + c * pts[2].y + d * pts[3].y,
    )
}

pub fn flatten(pts: &[Pos2; 4], n: usize) -> Vec<Pos2> {
    let n = n.max(1);
    (0..=n).map(|i| cubic_point(pts, i as f32 / n as f32)).collect()
}

pub fn dist_point_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 <= f32::EPSILON {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

pub fn dist_point_polyline(p: Pos2, poly: &[Pos2]) -> f32 {
    match poly.len() {
        0 => f32::INFINITY,
        1 => (p - poly[0]).length(),
        _ => poly.windows(2).map(|w| dist_point_segment(p, w[0], w[1])).fold(f32::INFINITY, f32::min),
    }
}

pub fn synapse_estimate(conn: &Connectivity, pre: u32, post: u32) -> u64 {
    match conn {
        Connectivity::AllToAll => pre as u64 * post as u64,
        Connectivity::FixedProb(p) => (p * pre as f64 * post as f64).round() as u64,
        Connectivity::OneToOne => pre.min(post) as u64,
        Connectivity::FixedInDegree(k) => *k as u64 * post as u64,
    }
}

/// Inhibition: an inhibitory synapse type (`_inh` in its id), a negative strength (current synapses), or a reversal
/// potential below the receiver's threshold (conductance synapses).
pub fn is_inhibitory(proj: &Projection, model: &NetworkModel) -> bool {
    if proj.synapse.contains("_inh") || proj.weight < 0.0 {
        return true;
    }
    let Some((_, e_rev)) = proj.params.iter().find(|(n, _)| n == "e_rev") else { return false };
    let v_th = model.param(proj.post, "v_th").unwrap_or(-50.0);
    *e_rev < v_th
}

/// Screen width of a link: 2.5 px for one synapse (visible at lesson zoom, D11), thicker with more synapses.
pub fn link_width_px(n_syn: u64) -> f32 {
    (2.5 + (n_syn.max(1) as f64).log10() as f32).clamp(2.5, 6.0)
}

/// The link's strength in words, compared with the default a fresh link of this size gets: "weak", "medium" or
/// "strong". None for synapses with no default strength (electrodes, fixed types).
pub fn strength_word(model: &NetworkModel, catalog: &Catalog, j: ProjId) -> Option<&'static str> {
    use crate::defaults::{excite_strength, fan_in, sign_style, INHIBIT_FACTOR};
    let p = model.projs.get(&j)?;
    let pre = model.pops.get(&p.pre)?.size;
    let base = excite_strength(sign_style(catalog, &p.synapse), fan_in(&p.conn, pre))? * if is_inhibitory(p, model) { INHIBIT_FACTOR } else { 1.0 };
    let w = match strength(catalog, &p.synapse).param {
        Some(name) => model.proj_param(j, &name)?,
        None => p.weight,
    };
    Some(strength_band(w.abs() / base))
}

/// Strength relative to the default: below 0.6x weak, above 1.6x strong.
pub fn strength_band(ratio: f64) -> &'static str {
    match ratio {
        r if r < 0.6 => "weak",
        r if r > 1.6 => "strong",
        _ => "medium",
    }
}

/// (index, count) per projection, grouped by ordered (pre, post); index follows ProjId order.
pub fn fan_groups(projs: impl Iterator<Item = (ProjId, PopId, PopId)>) -> BTreeMap<ProjId, (usize, usize)> {
    let mut groups: BTreeMap<(PopId, PopId), Vec<ProjId>> = BTreeMap::new();
    for (j, a, b) in projs {
        groups.entry((a, b)).or_default().push(j);
    }
    let mut out = BTreeMap::new();
    for ids in groups.values_mut() {
        ids.sort();
        let n = ids.len();
        for (i, j) in ids.iter().enumerate() {
            out.insert(*j, (i, n));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit::LINK_HIT_PX;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }
    fn near2(a: Pos2, b: Pos2) -> bool {
        near(a.x, b.x) && near(a.y, b.y)
    }

    #[test]
    fn straight() {
        let g = link_geom(pos2(0.0, 0.0), pos2(100.0, 0.0), false, 0, 1);
        let want = [pos2(0.0, 0.0), pos2(50.0, 0.0), pos2(50.0, 0.0), pos2(100.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!(near2(*a, *b));
        }
        let g = link_geom(pos2(0.0, 0.0), pos2(30.0, 0.0), false, 0, 1);
        assert!(near2(g.pts[1], pos2(40.0, 0.0)));
        assert!(near2(g.pts[2], pos2(-10.0, 0.0)));
    }

    #[test]
    fn flipped_dirs() {
        let g = link_geom_dirs(pos2(0.0, 0.0), -1.0, pos2(100.0, 0.0), 1.0, false, 0, 1);
        // a flipped sender facing away from its target: the link loops above (B1)
        let want = [pos2(0.0, 0.0), pos2(-120.0, -90.0), pos2(-20.0, -90.0), pos2(100.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!(near2(*a, *b), "{a:?} vs {b:?}");
        }
        let g = link_geom_dirs(pos2(0.0, 0.0), 1.0, pos2(100.0, 0.0), -1.0, false, 0, 1);
        let want = [pos2(0.0, 0.0), pos2(50.0, 0.0), pos2(150.0, 0.0), pos2(100.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!(near2(*a, *b), "{a:?} vs {b:?}");
        }
        let g = link_geom_dirs(pos2(-40.0, 0.0), -1.0, pos2(40.0, 0.0), -1.0, true, 0, 1);
        let want = [pos2(-40.0, 0.0), pos2(-100.0, -80.0), pos2(100.0, -80.0), pos2(40.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!(near2(*a, *b), "{a:?} vs {b:?}");
        }
    }

    #[test]
    fn readout_demo() {
        let c = crate::catalog::Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let h = crate::recording::SimHistory::new(0.1);
        assert_eq!(
            link_readout(&m.projs[&ProjId(3)], &m, &c, &h, true),
            "Inhibitory (I) \u{2192} Excitatory (E)\nInhibit link (a brake), strength 2 nS\nEach spike arrives 1.5 ms later\nInhibitory (I) has not run yet"
        );
        assert!(!link_readout(&m.projs[&ProjId(3)], &m, &c, &h, false).contains("later"), "no delay line before Stage 5");
    }

    #[test]
    fn self_loop() {
        let g = link_geom(pos2(40.0, 0.0), pos2(-40.0, 0.0), true, 0, 1);
        let want = [pos2(40.0, 0.0), pos2(100.0, -80.0), pos2(-100.0, -80.0), pos2(-40.0, 0.0)];
        for (a, b) in g.pts.iter().zip(want.iter()) {
            assert!(near2(*a, *b), "{:?} vs {:?}", a, b);
        }
    }

    #[test]
    fn fan() {
        let g = link_geom(pos2(0.0, 0.0), pos2(100.0, 0.0), false, 0, 2);
        assert!(near2(g.pts[1], pos2(50.0, -8.0)) && near2(g.pts[2], pos2(50.0, -8.0)));
        let g = link_geom(pos2(0.0, 0.0), pos2(100.0, 0.0), false, 1, 2);
        assert!(near2(g.pts[1], pos2(50.0, 8.0)) && near2(g.pts[2], pos2(50.0, 8.0)));
    }

    #[test]
    fn distance() {
        let g = link_geom(pos2(0.0, 0.0), pos2(100.0, 0.0), false, 0, 1);
        let poly = flatten(&g.pts, LINK_SAMPLES);
        let d = dist_point_polyline(pos2(50.0, 3.0), &poly);
        assert!((d - 3.0).abs() < 0.05, "{d}");
        assert!(d * 1.0 <= LINK_HIT_PX);
        assert!(d * 3.0 > LINK_HIT_PX);
    }

    #[test]
    fn cubic_endpoints() {
        let g = link_geom(pos2(5.0, 6.0), pos2(100.0, 20.0), false, 0, 1);
        assert!(near2(cubic_point(&g.pts, 0.0), g.pts[0]));
        assert!(near2(cubic_point(&g.pts, 1.0), g.pts[3]));
    }

    #[test]
    fn estimates() {
        assert_eq!(synapse_estimate(&Connectivity::FixedProb(0.1), 200, 1000), 20_000);
        assert_eq!(synapse_estimate(&Connectivity::AllToAll, 10, 10), 100);
        assert_eq!(synapse_estimate(&Connectivity::OneToOne, 50, 80), 50);
        assert_eq!(synapse_estimate(&Connectivity::FixedInDegree(10), 5, 1000), 10_000);
    }

    #[test]
    fn widths() {
        assert_eq!(link_width_px(0), 2.5);
        assert_eq!(link_width_px(1), 2.5);
        assert_eq!(link_width_px(100), 4.5);
        assert_eq!(link_width_px(20_000), 6.0);
        assert_eq!(link_width_px(10u64.pow(9)), 6.0);
        assert_eq!([strength_band(0.3), strength_band(1.0), strength_band(2.5)], ["weak", "medium", "strong"]);
    }

    #[test]
    fn learn_links_say_how_they_grew() {
        assert_eq!(learn_words(None, "nS"), "Learn \u{b7} starts weak");
        assert_eq!(learn_words(Some((0.3, 2.437)), "nS"), "Learn \u{b7} 0.3 \u{2192} 2.4 nS");
        assert_eq!([grew_word(0.3, 2.4), grew_word(0.3, 0.1), grew_word(0.3, 0.3)], ["grew", "shrank", "has not changed"]);
        assert_eq!((learn_width_px(0.0, 4.0), learn_width_px(4.0, 4.0), learn_width_px(9.0, 4.0)), (2.5, 7.0, 7.0));
    }

    #[test]
    fn fan_groups_two() {
        let (p1, p2) = (PopId(1), PopId(2));
        let g = fan_groups(vec![(ProjId(1), p1, p2), (ProjId(2), p1, p2), (ProjId(3), p2, p1)].into_iter());
        assert_eq!(g[&ProjId(1)], (0, 2));
        assert_eq!(g[&ProjId(2)], (1, 2));
        assert_eq!(g[&ProjId(3)], (0, 1));
    }

    #[test]
    fn inhibitory_by_e_rev() {
        let c = crate::catalog::Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        assert!(!is_inhibitory(&m.projs[&ProjId(1)], &m));
        assert!(!is_inhibitory(&m.projs[&ProjId(2)], &m));
        assert!(is_inhibitory(&m.projs[&ProjId(3)], &m));
        m.set_proj_param(ProjId(3), "e_rev", -40.0);
        assert!(!is_inhibitory(&m.projs[&ProjId(3)], &m));
        m.projs.get_mut(&ProjId(1)).unwrap().weight = -1.0;
        assert!(is_inhibitory(&m.projs[&ProjId(1)], &m), "a negative strength inhibits");
        let j = m.projs.get_mut(&ProjId(2)).unwrap();
        j.synapse = "book.alpha_cond_inh".into();
        j.params.clear();
        assert!(is_inhibitory(&m.projs[&ProjId(2)], &m), "an inhibitory synapse type");
    }

    fn sample_inside(pts: &[Pos2; 4], r: egui::Rect) -> bool {
        (1..48).map(|i| cubic_point(pts, i as f32 / 48.0)).any(|p| p.x > r.min.x && p.x < r.max.x && p.y > r.min.y && p.y < r.max.y)
    }

    /// B1: the demo's I -> E link (I's output dot at (358, 0), E's input dot at (-106, 0)) loops above both groups,
    /// clear of E's header.
    #[test]
    fn backward_link_detours() {
        let e = egui::Rect::from_min_max(pos2(-106.0, -106.0), pos2(106.0, 106.0));
        let i = egui::Rect::from_min_max(pos2(242.0, -58.0), pos2(358.0, 58.0));
        let g = link_geom_routed(pos2(358.0, 0.0), 1.0, pos2(-106.0, 0.0), 1.0, false, 0, 1, -106.0);
        assert_eq!((g.pts[0], g.pts[3]), (pos2(358.0, 0.0), pos2(-106.0, 0.0)));
        assert!(g.pts[1].x > 358.0 && g.pts[2].x < -106.0, "it leaves and arrives the way the dots face");
        assert!(!sample_inside(&g.pts, e) && !sample_inside(&g.pts, i), "the loop crosses a group");
        let high = (0..=48).map(|k| cubic_point(&g.pts, k as f32 / 48.0).y).fold(f32::MAX, f32::min);
        assert!((high - (-106.0 - LOOP_CLEARANCE)).abs() < 0.5, "{high}");
    }

    #[test]
    fn reciprocal_links_do_not_overlap() {
        let fwd = link_geom_routed(pos2(106.0, 0.0), 1.0, pos2(242.0, 0.0), 1.0, false, 0, 1, -106.0);
        let back = link_geom_routed(pos2(358.0, 0.0), 1.0, pos2(-106.0, 0.0), 1.0, false, 0, 1, -106.0);
        let f = flatten(&fwd.pts, LINK_SAMPLES);
        for k in 1..LINK_SAMPLES {
            let p = cubic_point(&back.pts, k as f32 / LINK_SAMPLES as f32);
            assert!(dist_point_polyline(p, &f) > 20.0, "sample {k} at {p:?} lies on the forward link");
        }
    }
}
