//! Tidy: a deterministic layered layout (no clocks, no hashing, BTreeMap/Vec only).
use crate::catalog::Catalog;
use crate::geom::body_rect;
use crate::ids::PopId;
use crate::model::NetworkModel;
use bionet_core::ir::Kind;
use egui::{pos2, Pos2};
use std::collections::{BTreeMap, BTreeSet};

pub const TIDY_COL_GAP: f32 = 160.0;
pub const TIDY_ROW_GAP: f32 = 60.0;
pub const TIDY_SWEEPS: usize = 4;
pub const TIDY_ANIM_S: f64 = 0.3;

#[derive(Clone, Debug, PartialEq)]
pub struct TidyResult {
    pub pos: BTreeMap<PopId, Pos2>,
    pub flipped: BTreeMap<PopId, bool>,
    pub layer: BTreeMap<PopId, usize>,
}

pub fn tidy(model: &NetworkModel, catalog: &Catalog) -> TidyResult {
    let nodes: Vec<PopId> = model.pops.keys().copied().collect();
    // edges in ProjId order, self loops ignored
    let edges: Vec<(PopId, PopId)> = model.projs.values().filter(|j| j.pre != j.post).map(|j| (j.pre, j.post)).collect();
    let mut succ: BTreeMap<PopId, Vec<PopId>> = nodes.iter().map(|n| (*n, Vec::new())).collect();
    for (a, b) in &edges {
        if let Some(v) = succ.get_mut(a) {
            v.push(*b);
        }
    }
    for v in succ.values_mut() {
        v.sort();
        v.dedup();
    }

    // back edges: iterative DFS
    let mut back: BTreeSet<(PopId, PopId)> = BTreeSet::new();
    let mut visited: BTreeSet<PopId> = BTreeSet::new();
    let mut on_stack: BTreeSet<PopId> = BTreeSet::new();
    for &root in &nodes {
        if visited.contains(&root) {
            continue;
        }
        let mut stack: Vec<(PopId, usize)> = vec![(root, 0)];
        visited.insert(root);
        on_stack.insert(root);
        while let Some(&(v, i)) = stack.last() {
            let next = succ.get(&v).and_then(|s| s.get(i)).copied();
            match next {
                None => {
                    on_stack.remove(&v);
                    stack.pop();
                }
                Some(w) => {
                    if let Some(top) = stack.last_mut() {
                        top.1 += 1;
                    }
                    if on_stack.contains(&w) {
                        back.insert((v, w));
                    } else if !visited.contains(&w) {
                        visited.insert(w);
                        on_stack.insert(w);
                        stack.push((w, 0));
                    }
                }
            }
        }
    }
    let dag: Vec<(PopId, PopId)> = edges.iter().copied().filter(|e| !back.contains(e)).collect();

    // layers by Kahn's algorithm, smallest ready PopId first
    let is_input = |p: &PopId| {
        model.pops.get(p).and_then(|q| catalog.get(&q.component)).is_some_and(|ir| ir.kind == Kind::Input)
    };
    let has_input = nodes.iter().any(is_input);
    let mut indeg: BTreeMap<PopId, usize> = nodes.iter().map(|n| (*n, 0)).collect();
    for (_, b) in &dag {
        *indeg.get_mut(b).expect("node") += 1;
    }
    let mut ready: BTreeSet<PopId> = indeg.iter().filter(|(_, d)| **d == 0).map(|(n, _)| *n).collect();
    let mut layer: BTreeMap<PopId, usize> = BTreeMap::new();
    while let Some(&v) = ready.iter().next() {
        ready.remove(&v);
        let preds: Vec<PopId> = dag.iter().filter(|(_, b)| *b == v).map(|(a, _)| *a).collect();
        let l = if is_input(&v) {
            0
        } else if preds.is_empty() {
            usize::from(has_input)
        } else {
            preds.iter().map(|u| layer[u] + 1).max().unwrap_or(0)
        };
        layer.insert(v, l);
        for (a, b) in &dag {
            if *a == v {
                let d = indeg.get_mut(b).expect("node");
                *d -= 1;
                if *d == 0 {
                    ready.insert(*b);
                }
            }
        }
    }
    let max_layer = layer.values().copied().max().unwrap_or(0);

    // order inside layers: barycenter sweeps
    let mut order: Vec<Vec<PopId>> = vec![Vec::new(); max_layer + 1];
    for n in &nodes {
        order[layer[n]].push(*n);
    }
    let neighbours = |v: PopId, target_layer: usize| -> Vec<PopId> {
        let mut out = Vec::new();
        for (a, b) in &edges {
            if *a == v && layer[b] == target_layer {
                out.push(*b);
            }
            if *b == v && layer[a] == target_layer {
                out.push(*a);
            }
        }
        out
    };
    for s in 0..TIDY_SWEEPS {
        let seq: Vec<usize> = if s % 2 == 0 { (1..=max_layer).collect() } else { (0..max_layer).rev().collect() };
        for l in seq {
            let rl = if s % 2 == 0 { l - 1 } else { l + 1 };
            let ref_index: BTreeMap<PopId, usize> = order[rl].iter().enumerate().map(|(i, p)| (*p, i)).collect();
            let cur = order[l].clone();
            let mut keyed: Vec<(f64, PopId)> = cur
                .iter()
                .enumerate()
                .map(|(own, v)| {
                    let idxs: Vec<f64> = neighbours(*v, rl).iter().filter_map(|n| ref_index.get(n).map(|i| *i as f64)).collect();
                    let key = if idxs.is_empty() { own as f64 } else { idxs.iter().sum::<f64>() / idxs.len() as f64 };
                    (key, *v)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            order[l] = keyed.into_iter().map(|(_, v)| v).collect();
        }
    }

    // positions
    let body = |p: &PopId| model.pops.get(p).map(|q| body_rect(pos2(0.0, 0.0), q.size)).unwrap_or(egui::Rect::NOTHING);
    let mut pos: BTreeMap<PopId, Pos2> = BTreeMap::new();
    let mut left = 0.0f32;
    for col in &order {
        let w_col = col.iter().map(|p| body(p).width()).fold(0.0f32, f32::max);
        let total: f32 = col.iter().map(|p| body(p).height()).sum::<f32>() + TIDY_ROW_GAP * (col.len().saturating_sub(1)) as f32;
        let mut top = -total / 2.0;
        for p in col {
            let h = body(p).height();
            pos.insert(*p, pos2(left + w_col / 2.0, top + h / 2.0));
            top += h + TIDY_ROW_GAP;
        }
        left += w_col + TIDY_COL_GAP;
    }

    // flips
    let mut flipped = BTreeMap::new();
    for v in &nodes {
        let (mut right, mut lft, mut count) = (0usize, 0usize, 0usize);
        for (a, b) in &edges {
            if b == v {
                count += 1;
                if layer[a] > layer[v] {
                    right += 1;
                } else if layer[a] < layer[v] {
                    lft += 1;
                }
            }
        }
        flipped.insert(*v, right > lft && right * 2 > count);
    }
    TidyResult { pos, flipped, layer }
}

pub fn apply_tidy(model: &mut NetworkModel, r: &TidyResult) {
    for (id, p) in model.pops.iter_mut() {
        if let Some(x) = r.pos.get(id) {
            p.pos = *x;
        }
        if let Some(f) = r.flipped.get(id) {
            p.flipped = *f;
        }
    }
}

#[derive(Clone, Debug)]
pub struct TidyAnim {
    pub from: BTreeMap<PopId, Pos2>,
    pub to: BTreeMap<PopId, Pos2>,
    pub start_s: f64,
}

impl TidyAnim {
    /// Eased positions at `now_s` and whether the animation is finished.
    pub fn at(&self, now_s: f64) -> (BTreeMap<PopId, Pos2>, bool) {
        let t = ((now_s - self.start_s) / TIDY_ANIM_S).clamp(0.0, 1.0);
        let e = (1.0 - (1.0 - t).powi(3)) as f32;
        let m = self
            .to
            .iter()
            .map(|(id, to)| {
                let from = self.from.get(id).copied().unwrap_or(*to);
                (*id, from + (*to - from) * e)
            })
            .collect();
        (m, t >= 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snap::PortRef;
    use bionet_core::ports::PortDir;

    fn near(a: Pos2, x: f32, y: f32) -> bool {
        (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
    }
    fn connect(m: &mut NetworkModel, c: &Catalog, a: PopId, b: PopId) {
        let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In };
        m.add_proj(c, &from, &to, "bionet.exp_cond");
    }
    fn lesson_model(path: &str) -> NetworkModel {
        let l = bionet_lesson::Lesson::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        NetworkModel::from_spec(&l.network, &Catalog::builtin(), &BTreeMap::new()).unwrap().0
    }
    fn rects_disjoint(m: &NetworkModel, r: &TidyResult) -> bool {
        let rects: Vec<_> = m.pops.values().map(|p| body_rect(r.pos[&p.id], p.size)).collect();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                if a.intersects(*b) {
                    return false;
                }
            }
        }
        true
    }
    fn twelve(c: &Catalog) -> NetworkModel {
        let mut m = NetworkModel::new();
        for i in 1..=12 {
            m.add_pop(c, if i <= 3 { "bionet.poisson" } else { "bionet.lif" }, pos2(0.0, 0.0));
        }
        for i in 1..=9u32 {
            connect(&mut m, c, PopId(i), PopId(i + 3));
        }
        connect(&mut m, c, PopId(12), PopId(4));
        m
    }

    #[test]
    fn demo_positions() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let r = tidy(&m, &c);
        assert_eq!((r.layer[&PopId(1)], r.layer[&PopId(2)], r.layer[&PopId(3)]), (0, 1, 2));
        assert!(near(r.pos[&PopId(1)], 55.0, 0.0), "{:?}", r.pos);
        assert!(near(r.pos[&PopId(2)], 376.0, 0.0), "{:?}", r.pos);
        assert!(near(r.pos[&PopId(3)], 700.0, 0.0), "{:?}", r.pos);
        assert!(r.flipped.values().all(|f| !f));
    }

    #[test]
    fn lesson_networks() {
        let c = Catalog::builtin();
        let m = lesson_model(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/01_lif/lesson.json"));
        let r = tidy(&m, &c);
        assert!(near(r.pos[&PopId(1)], 40.0, -60.0) && near(r.pos[&PopId(2)], 40.0, 60.0), "{:?}", r.pos);
        let m = lesson_model(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/00_basics/lesson.json"));
        let r = tidy(&m, &c);
        assert!(near(r.pos[&PopId(1)], 40.0, 0.0) && near(r.pos[&PopId(2)], 280.0, 0.0), "{:?}", r.pos);
    }

    #[test]
    fn barycenter_uncrosses() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        for (comp, n) in [("bionet.poisson", 50), ("bionet.poisson", 50), ("bionet.lif", 100), ("bionet.lif", 100)] {
            let id = m.add_pop(&c, comp, pos2(0.0, 0.0)).unwrap();
            m.pops.get_mut(&id).unwrap().size = n;
        }
        connect(&mut m, &c, PopId(1), PopId(4));
        connect(&mut m, &c, PopId(2), PopId(3));
        let r = tidy(&m, &c);
        assert!(near(r.pos[&PopId(1)], 40.0, -61.0), "{:?}", r.pos);
        assert!(near(r.pos[&PopId(2)], 40.0, 61.0), "{:?}", r.pos);
        assert!(near(r.pos[&PopId(4)], 280.0, -70.0), "{:?}", r.pos);
        assert!(near(r.pos[&PopId(3)], 280.0, 70.0), "{:?}", r.pos);
    }

    #[test]
    fn flips_feedback_target() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::new();
        for comp in ["bionet.poisson", "bionet.lif", "bionet.lif", "bionet.lif"] {
            m.add_pop(&c, comp, pos2(0.0, 0.0));
        }
        for (a, b) in [(1, 2), (2, 3), (3, 4), (4, 2), (3, 2)] {
            connect(&mut m, &c, PopId(a), PopId(b));
        }
        let r = tidy(&m, &c);
        assert_eq!(r.layer.values().copied().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        assert_eq!(r.flipped, BTreeMap::from([(PopId(1), false), (PopId(2), true), (PopId(3), false), (PopId(4), false)]));
    }

    #[test]
    fn idempotent() {
        let c = Catalog::builtin();
        for mut m in [NetworkModel::demo(&c), twelve(&c)] {
            let r1 = tidy(&m, &c);
            apply_tidy(&mut m, &r1);
            assert_eq!(tidy(&m, &c), r1);
        }
    }

    #[test]
    fn no_overlap() {
        let c = Catalog::builtin();
        let mut models = vec![NetworkModel::demo(&c), twelve(&c)];
        models.push(lesson_model(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lessons/01_lif/lesson.json")));
        for m in &models {
            let r = tidy(m, &c);
            assert!(rects_disjoint(m, &r));
        }
    }

    #[test]
    fn anim_eases() {
        let a = TidyAnim {
            from: BTreeMap::from([(PopId(1), pos2(0.0, 0.0))]),
            to: BTreeMap::from([(PopId(1), pos2(100.0, 0.0))]),
            start_s: 0.0,
        };
        let (m, fin) = a.at(0.15);
        assert!((m[&PopId(1)].x - 87.5).abs() < 1e-3 && !fin);
        assert!(a.at(0.3).1);
    }
}
