//! Hit testing of ports, neurons, populations and links in screen space.
use crate::catalog::Catalog;
use crate::geom::{grid_layout, ViewTransform};
use crate::ids::{NeuronRef, PopId, ProjId};
use crate::links::{dist_point_polyline, fan_groups, flatten, link_geom_routed, route_clear, LinkGeom, LINK_SAMPLES};
use crate::lod::{is_visible, lod_for_zoom, show_label, show_ports, Lod, HEADER_PX};
use crate::model::NetworkModel;
use crate::snap::PortRef;
use bionet_core::ports::PortDir;
use egui::{Pos2, Rect};
use std::collections::BTreeMap;

pub const PORT_HIT_PX: f32 = 8.0;
pub const LINK_HIT_PX: f32 = 6.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Port(PortRef),
    Neuron(NeuronRef),
    Pop(PopId),
    Link(ProjId),
    Background,
}

pub struct Scene<'a> {
    pub model: &'a NetworkModel,
    pub catalog: &'a Catalog,
    pub view: &'a ViewTransform,
    pub origin: Pos2,
    pub clip: Rect,
    pub preferred_synapse: &'a str,
    pub pairing: crate::snap::Pairing,
}

/// World-space bezier of every projection whose end ports exist.
/// Forward links bend around other groups and away from links leaving the same dot (`route_clear`), shortest first.
pub fn link_geoms(model: &NetworkModel, catalog: &Catalog) -> BTreeMap<ProjId, LinkGeom> {
    let mut out = base_link_geoms(model, catalog);
    let forward = |j: &crate::model::Projection, g: &LinkGeom| {
        let s0 = if model.pops.get(&j.pre).is_some_and(|p| p.flipped) { -1.0 } else { 1.0 };
        j.pre != j.post && (g.pts[3].x - g.pts[0].x) * s0 >= 0.0
    };
    let mut order: Vec<(f32, ProjId)> = model.projs.values().filter_map(|j| out.get(&j.id).filter(|g| forward(j, g)).map(|g| ((g.pts[3] - g.pts[0]).length(), j.id))).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut placed: Vec<(ProjId, Vec<Pos2>)> = Vec::new();
    for (_, id) in order {
        let j = &model.projs[&id];
        let bodies: Vec<Rect> = model.pops.keys().filter(|p| **p != j.pre && **p != j.post).filter_map(|p| model.body(*p)).collect();
        let same_dot = |k: &ProjId| model.projs.get(k).is_some_and(|o| o.pre == j.pre && o.pre_port == j.pre_port && o.post != j.post);
        let siblings: Vec<Vec<Pos2>> = placed.iter().filter(|(k, _)| same_dot(k)).map(|(_, p)| p.clone()).collect();
        let g = route_clear(out[&id], &bodies, &siblings);
        out.insert(id, g);
        placed.push((id, flatten(&g.pts, LINK_SAMPLES)));
    }
    out
}

fn base_link_geoms(model: &NetworkModel, catalog: &Catalog) -> BTreeMap<ProjId, LinkGeom> {
    let fans = fan_groups(model.projs.values().map(|j| (j.id, j.pre, j.post)));
    let mut out = BTreeMap::new();
    for j in model.projs.values() {
        let a = model.port_world_pos(catalog, j.pre, &j.pre_port, PortDir::Out);
        let b = model.port_world_pos(catalog, j.post, &j.post_port, PortDir::In);
        if let (Some(a), Some(b)) = (a, b) {
            let (fi, fc) = fans.get(&j.id).copied().unwrap_or((0, 1));
            let s0 = if model.pops.get(&j.pre).is_some_and(|p| p.flipped) { -1.0 } else { 1.0 };
            let s3 = if model.pops.get(&j.post).is_some_and(|p| p.flipped) { -1.0 } else { 1.0 };
            let top = match (model.body(j.pre), model.body(j.post)) {
                (Some(x), Some(y)) => x.top().min(y.top()),
                _ => a.y.min(b.y),
            };
            out.insert(j.id, link_geom_routed(a, s0, b, s3, j.pre == j.post, fi, fc, top));
        }
    }
    out
}

/// World rect of every group and every link curve (backward links loop above the groups), for "fit" (B1).
pub fn content_bounds(model: &NetworkModel, catalog: &Catalog) -> Option<Rect> {
    let mut r = model.bounds()?;
    // a cell's Push dial and its value hang below and beside the body
    for p in model.pops.values().filter(|p| crate::canvas::is_cell(model, catalog, p.id)) {
        let body = crate::geom::body_rect(p.pos, p.size);
        let (c, k) = (body.center(), crate::paint::cell_radius(body));
        let side = if p.flipped { -1.0 } else { 1.0 };
        r.extend_with(egui::pos2(c.x - side * 3.6 * k, c.y + 3.4 * k));
    }
    for g in link_geoms(model, catalog).values() {
        for p in flatten(&g.pts, LINK_SAMPLES) {
            r.extend_with(p);
        }
    }
    Some(r)
}

/// What a part takes on the canvas around its body (world): its card header or tag above, its name (and a cell's
/// Push dial) below.
pub fn part_extent(body: Rect) -> Rect {
    Rect::from_min_max(body.min - egui::vec2(12.0, 26.0), body.max + egui::vec2(12.0, 24.0))
}

/// The world polyline of every link, for keeping a dropped part off them (L4).
pub fn wire_polylines(model: &NetworkModel, catalog: &Catalog) -> Vec<Vec<Pos2>> {
    link_geoms(model, catalog).values().map(|g| flatten(&g.pts, LINK_SAMPLES)).collect()
}

/// World units a dropped part moves at a time to get clear, and how many steps it may go each way.
const NUDGE_STEP: f32 = 20.0;
const NUDGE_STEPS: i32 = 8;

fn segment_hits_rect(a: Pos2, b: Pos2, r: Rect) -> bool {
    // Liang-Barsky: clip the segment against the rect
    let d = b - a;
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [(-d.x, a.x - r.min.x), (d.x, r.max.x - a.x), (-d.y, a.y - r.min.y), (d.y, r.max.y - a.y)] {
        if p.abs() < 1e-6 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    t0 <= t1
}

/// The smallest move (world, `NUDGE_STEP` at a time, the shortest first and up or down before sideways) that puts
/// `body`'s extent clear of `wires` and of other parts' `bodies`, inside `room` (the visible canvas above the Coach
/// band). Zero when it is clear already or no nearby spot is.
pub fn clear_offset(body: Rect, wires: &[Vec<Pos2>], bodies: &[Rect], room: Rect) -> egui::Vec2 {
    let clear = |off: egui::Vec2| {
        let r = part_extent(body.translate(off));
        room.contains_rect(r) && !bodies.iter().any(|b| part_extent(*b).intersects(r)) && !wires.iter().any(|w| w.windows(2).any(|s| segment_hits_rect(s[0], s[1], r)))
    };
    let n = NUDGE_STEPS;
    let mut offsets: Vec<(i32, i32)> = (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))).collect();
    offsets.sort_by_key(|&(i, j)| (i * i + j * j, i.abs(), -j));
    offsets.into_iter().map(|(i, j)| egui::vec2(i as f32, j as f32) * NUDGE_STEP).find(|o| clear(*o)).unwrap_or(egui::Vec2::ZERO)
}

/// Moves a just-added part off the `wires` that were there before it and off other parts, staying in `room` (L4).
pub fn settle_part(model: &mut NetworkModel, id: PopId, wires: &[Vec<Pos2>], room: Rect) {
    let bodies: Vec<Rect> = model.pops.keys().filter(|p| **p != id).filter_map(|p| model.body(*p)).collect();
    let Some(body) = model.body(id) else { return };
    let off = clear_offset(body, wires, &bodies, room);
    if let Some(p) = model.pops.get_mut(&id) {
        p.pos += off;
    }
}

pub fn hit_test(scene: &Scene, screen: Pos2) -> Hit {
    let view = scene.view;
    let origin = scene.origin;
    let world = view.s2w(origin, screen);
    // 1. ports
    for id in scene.model.z_order.iter().rev() {
        let Some(pop) = scene.model.pops.get(id) else { continue };
        let body = crate::geom::body_rect(pop.pos, pop.size);
        let body_s = view.w2s_rect(origin, body);
        if !is_visible(body_s, scene.clip) || !show_ports(body_s) {
            continue;
        }
        for dir in [PortDir::Out, PortDir::In] {
            let ports = scene.catalog.ports(&pop.component, dir);
            for (k, decl) in ports.iter().enumerate() {
                let s = view.w2s(origin, crate::geom::port_pos_flipped(body, dir, k, ports.len(), pop.flipped));
                if (s - screen).length() <= PORT_HIT_PX {
                    return Hit::Port(PortRef { pop: *id, port: decl.name.clone(), dir });
                }
            }
        }
    }
    // 2. bodies (and their header strips)
    for id in scene.model.z_order.iter().rev() {
        let Some(pop) = scene.model.pops.get(id) else { continue };
        let body = crate::geom::body_rect(pop.pos, pop.size);
        let body_s = view.w2s_rect(origin, body);
        let cell = crate::canvas::is_cell(scene.model, scene.catalog, *id);
        let bare = cell || crate::canvas::is_source(scene.model, scene.catalog, *id);
        if !bare && show_label(body_s) && is_visible(body_s, scene.clip) {
            let header = Rect::from_min_max(body_s.left_top() - egui::vec2(0.0, HEADER_PX), body_s.right_top());
            if header.contains(screen) {
                return Hit::Pop(*id);
            }
        }
        if body.contains(world) {
            // an input part has no voltage: a click selects it, never probes it (Critic N8)
            if scene.catalog.get(&pop.component).is_some_and(|ir| ir.kind == bionet_core::ir::Kind::Input) {
                return Hit::Pop(*id);
            }
            // a click on a group probes the neuron nearest to it, at any zoom
            if crate::canvas::is_cluster(scene.model, scene.catalog, *id) {
                return Hit::Neuron(NeuronRef { pop: *id, index: crate::geom::cluster_nearest(body, pop.size, world) });
            }
            let grid = grid_layout(pop.pos, pop.size);
            let index = if lod_for_zoom(view.zoom) == Lod::Blob || cell { None } else { grid.cell_at(world) };
            return Hit::Neuron(NeuronRef { pop: *id, index: index.unwrap_or_else(|| grid.nearest(world)) });
        }
    }
    // 3. links
    let geoms = link_geoms(scene.model, scene.catalog);
    for (id, g) in geoms.iter().rev() {
        let poly = flatten(&g.pts, LINK_SAMPLES);
        if dist_point_polyline(world, &poly) * view.zoom <= LINK_HIT_PX {
            return Hit::Link(*id);
        }
    }
    Hit::Background
}

pub fn pops_in_rect(model: &NetworkModel, world: Rect) -> Vec<PopId> {
    model
        .pops
        .values()
        .filter(|p| crate::geom::body_rect(p.pos, p.size).intersects(world))
        .map(|p| p.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::cubic_point;
    use egui::{pos2, vec2};

    fn one_pop_model(c: &Catalog) -> NetworkModel {
        let mut m = NetworkModel::new();
        let id = m.add_pop(c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        m.pops.get_mut(&id).unwrap().size = 100;
        m
    }
    fn big_clip() -> Rect {
        Rect::from_min_max(pos2(-1000.0, -1000.0), pos2(1000.0, 1000.0))
    }
    fn hit_at(m: &NetworkModel, c: &Catalog, view: &ViewTransform, s: Pos2) -> Hit {
        let scene = Scene { model: m, catalog: c, view, origin: pos2(0.0, 0.0), clip: big_clip(), preferred_synapse: "bionet.exp_cond", pairing: crate::snap::Pairing::BuiltIn };
        hit_test(&scene, s)
    }

    #[test]
    fn zoom1_hits() {
        let c = Catalog::builtin();
        let m = one_pop_model(&c);
        let v = ViewTransform::default();
        let p1 = PopId(1);
        assert_eq!(hit_at(&m, &c, &v, pos2(-27.0, -27.0)), Hit::Neuron(NeuronRef { pop: p1, index: 0 }));
        assert_eq!(hit_at(&m, &c, &v, pos2(-21.0, -27.0)), Hit::Neuron(NeuronRef { pop: p1, index: 1 }));
        // between the cells and the edge: the nearest neuron (probe at any zoom); (35, 0) is the out port
        assert_eq!(hit_at(&m, &c, &v, pos2(35.0, 20.0)), Hit::Neuron(NeuronRef { pop: p1, index: 89 }));
        assert_eq!(hit_at(&m, &c, &v, pos2(-44.0, 0.0)), Hit::Port(PortRef { pop: p1, port: "i_syn".into(), dir: PortDir::In }));
        assert_eq!(hit_at(&m, &c, &v, pos2(47.0, 0.0)), Hit::Port(PortRef { pop: p1, port: "spikes".into(), dir: PortDir::Out }));
        assert_eq!(hit_at(&m, &c, &v, pos2(200.0, 200.0)), Hit::Background);
    }

    /// Critic N8: an input part has no voltage; a click on it selects it and never probes a cell.
    #[test]
    fn an_input_body_selects_the_part() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let rain = m.add_part(&c, "bionet.poisson", pos2(0.0, 0.0)).unwrap();
        assert_eq!(hit_at(&m, &c, &ViewTransform::default(), pos2(0.0, 0.0)), Hit::Pop(rain));
    }

    #[test]
    fn header_hits_pop() {
        let c = Catalog::builtin();
        let m = one_pop_model(&c);
        let v = ViewTransform::default();
        let top = crate::geom::body_rect(pos2(0.0, 0.0), m.pops[&PopId(1)].size).min.y;
        assert_eq!(hit_at(&m, &c, &v, pos2(0.0, top - 10.0)), Hit::Pop(PopId(1)));
        assert_ne!(hit_at(&m, &c, &v, pos2(0.0, top - 30.0)), Hit::Pop(PopId(1)));
    }

    #[test]
    fn flipped_ports() {
        let c = Catalog::builtin();
        let mut m = one_pop_model(&c);
        m.pops.get_mut(&PopId(1)).unwrap().flipped = true;
        let v = ViewTransform::default();
        let p1 = PopId(1);
        assert_eq!(hit_at(&m, &c, &v, pos2(44.0, 0.0)), Hit::Port(PortRef { pop: p1, port: "i_syn".into(), dir: PortDir::In }));
        assert_eq!(hit_at(&m, &c, &v, pos2(-47.0, 0.0)), Hit::Port(PortRef { pop: p1, port: "spikes".into(), dir: PortDir::Out }));
    }

    #[test]
    fn blob_lod_hits_nearest_neuron() {
        let c = Catalog::builtin();
        let m = one_pop_model(&c);
        let v = ViewTransform { offset: vec2(0.0, 0.0), zoom: 0.25 };
        assert_eq!(hit_at(&m, &c, &v, pos2(-6.75, -6.75)), Hit::Neuron(NeuronRef { pop: PopId(1), index: 0 }));
        assert_eq!(hit_at(&m, &c, &v, pos2(6.75, 6.75)), Hit::Neuron(NeuronRef { pop: PopId(1), index: 99 }));
    }

    #[test]
    fn a_cell_has_no_header_and_any_click_probes_it() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let p = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let v = ViewTransform::default();
        assert_eq!(hit_at(&m, &c, &v, pos2(10.0, 20.0)), Hit::Neuron(NeuronRef { pop: p, index: 0 }));
        let top = m.body(p).unwrap().min.y;
        assert_eq!(hit_at(&m, &c, &v, pos2(0.0, top - 10.0)), Hit::Background);
    }

    #[test]
    fn a_cluster_click_finds_its_cell() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let p = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        m.pops.get_mut(&p).unwrap().size = 2;
        let v = ViewTransform::default();
        assert_eq!(hit_at(&m, &c, &v, pos2(22.0, 3.0)), Hit::Neuron(NeuronRef { pop: p, index: 1 }));
        assert_eq!(hit_at(&m, &c, &v, pos2(-22.0, 3.0)), Hit::Neuron(NeuronRef { pop: p, index: 0 }));
    }

    #[test]
    fn link_hit() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In };
        let j = m.add_proj(&c, &from, &to, "bionet.exp_cond");
        let g = link_geoms(&m, &c)[&j];
        let mid = cubic_point(&g.pts, 0.5);
        let v = ViewTransform::default();
        assert_eq!(hit_at(&m, &c, &v, mid + vec2(0.0, 3.0)), Hit::Link(j));
        assert_eq!(hit_at(&m, &c, &v, mid + vec2(0.0, 10.0)), Hit::Background);
    }

    /// fix2-words: Input -> brakes was drawn on top of Input -> crowd when the three groups lay in a row.
    #[test]
    fn a_link_past_another_group_bends_around_it() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let input = m.add_part(&c, "bionet.poisson", pos2(0.0, 0.0)).unwrap();
        let crowd = m.add_pop(&c, "bionet.lif", pos2(364.0, 0.0)).unwrap();
        let brakes = m.add_pop(&c, "bionet.lif", pos2(728.0, 0.0)).unwrap();
        m.pops.get_mut(&crowd).unwrap().size = 400;
        m.pops.get_mut(&brakes).unwrap().size = 100;
        let from = PortRef { pop: input, port: "spikes".into(), dir: PortDir::Out };
        let to = |pop| PortRef { pop, port: "i_syn".into(), dir: PortDir::In };
        let to_crowd = m.add_proj(&c, &from, &to(crowd), "bionet.exp_cond");
        let to_brakes = m.add_proj(&c, &from, &to(brakes), "bionet.exp_cond");
        let g = link_geoms(&m, &c);
        let crowd_body = m.body(crowd).unwrap();
        let path = flatten(&g[&to_brakes].pts, 48);
        assert!(path.iter().all(|p| !crowd_body.contains(*p)), "Input -> brakes crosses the crowd");
        let crowd_link = flatten(&g[&to_crowd].pts, LINK_SAMPLES);
        let near = path.iter().filter(|p| dist_point_polyline(**p, &crowd_link) < 10.0).count();
        assert!(near * 3 < path.len(), "{near} of {} samples lie on Input -> crowd", path.len());
        assert_eq!(g[&to_crowd], base_link_geoms(&m, &c)[&to_crowd], "the short link stays straight");
    }

    #[test]
    fn links_from_one_dot_to_a_column_of_groups_stay_apart() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let a = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let near = m.add_pop(&c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        let far = m.add_pop(&c, "bionet.lif", pos2(600.0, 4.0)).unwrap();
        let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
        let to = |pop| PortRef { pop, port: "i_syn".into(), dir: PortDir::In };
        let j1 = m.add_proj(&c, &from, &to(near), "bionet.exp_cond");
        let j2 = m.add_proj(&c, &from, &to(far), "bionet.exp_cond");
        let g = link_geoms(&m, &c);
        let short = flatten(&g[&j1].pts, LINK_SAMPLES);
        let mid = cubic_point(&g[&j2].pts, 0.25);
        assert!(dist_point_polyline(mid, &short) > 10.0, "{mid:?}");
    }

    #[test]
    fn a_part_dropped_on_a_wire_moves_off_it() {
        let room = Rect::from_min_max(egui::pos2(-1000.0, -1000.0), egui::pos2(1000.0, 1000.0));
        let wire = vec![egui::pos2(-300.0, 0.0), egui::pos2(300.0, 0.0)];
        let body = Rect::from_center_size(egui::pos2(0.0, 0.0), egui::vec2(80.0, 60.0));
        let off = clear_offset(body, std::slice::from_ref(&wire), &[], room);
        assert!(off.x == 0.0 && off.y != 0.0, "up or down, not sideways: {off:?}");
        assert!(!wire.windows(2).any(|s| segment_hits_rect(s[0], s[1], part_extent(body.translate(off)))));
        let away = Rect::from_center_size(egui::pos2(0.0, 300.0), egui::vec2(80.0, 60.0));
        assert_eq!(clear_offset(away, &[wire], &[], room), egui::Vec2::ZERO, "a part clear of the wire stays put");
    }

    #[test]
    fn a_dropped_part_keeps_out_of_the_coach_band_and_off_other_parts() {
        let room = Rect::from_min_max(egui::pos2(-500.0, -500.0), egui::pos2(500.0, 100.0));
        let body = Rect::from_center_size(egui::pos2(0.0, 90.0), egui::vec2(80.0, 60.0));
        let off = clear_offset(body, &[], &[], room);
        assert!(room.contains_rect(part_extent(body.translate(off))) && off.y < 0.0, "{off:?}");
        let other = Rect::from_center_size(egui::pos2(0.0, -200.0), egui::vec2(80.0, 60.0));
        let on_it = other.translate(egui::vec2(10.0, 10.0));
        let off = clear_offset(on_it, &[], &[other], room);
        assert!(!part_extent(other).intersects(part_extent(on_it.translate(off))), "{off:?}");
    }

    #[test]
    fn z_order_hit() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        let p1 = m.add_pop(&c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let p2 = m.add_pop(&c, "bionet.lif", pos2(20.0, 0.0)).unwrap();
        m.pops.get_mut(&p1).unwrap().size = 1;
        m.pops.get_mut(&p2).unwrap().size = 1;
        let v = ViewTransform::default();
        let at = |p| Hit::Neuron(NeuronRef { pop: p, index: 0 });
        assert_eq!(hit_at(&m, &c, &v, pos2(10.0, 25.0)), at(p2));
        m.bring_to_front(p1);
        assert_eq!(hit_at(&m, &c, &v, pos2(10.0, 25.0)), at(p1));
    }

    #[test]
    fn rect_query() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let r = |a: f32, b: f32, x: f32, y: f32| Rect::from_min_max(pos2(a, b), pos2(x, y));
        assert_eq!(pops_in_rect(&m, r(-350.0, -50.0, -250.0, 50.0)), vec![PopId(1)]);
        assert_eq!(pops_in_rect(&m, r(-10.0, -10.0, 10.0, 10.0)), vec![PopId(2)]);
        assert_eq!(pops_in_rect(&m, r(-400.0, -200.0, 400.0, 200.0)), vec![PopId(1), PopId(2), PopId(3)]);
    }

    #[test]
    fn fit_bounds_include_backward_loops() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let groups = m.bounds().unwrap();
        let all = content_bounds(&m, &c).unwrap();
        assert!((groups.min.y + 106.0).abs() < 1e-3, "{groups:?}");
        assert!(all.min.y <= -106.0 - crate::links::LOOP_CLEARANCE + 0.5, "{all:?}");
        assert!(all.contains_rect(groups));
    }
}
