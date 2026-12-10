//! Selection and the most-recently-probed neuron set.
use crate::catalog::Catalog;
use crate::ids::{NeuronRef, PopId, ProjId, SelItem};
use crate::model::NetworkModel;
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_PROBES: usize = 8;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    pub items: BTreeSet<SelItem>,
    pub focus: Option<NeuronRef>,
}

impl Selection {
    pub fn select_only(&mut self, it: SelItem) {
        self.items.clear();
        self.items.insert(it);
    }
    pub fn toggle(&mut self, it: SelItem) {
        if !self.items.remove(&it) {
            self.items.insert(it);
        }
    }
    pub fn add(&mut self, it: SelItem) {
        self.items.insert(it);
    }
    /// Clears items, keeps focus.
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn pops(&self) -> Vec<PopId> {
        self.items.iter().filter_map(|i| if let SelItem::Pop(p) = i { Some(*p) } else { None }).collect()
    }
    pub fn projs(&self) -> Vec<ProjId> {
        self.items.iter().filter_map(|i| if let SelItem::Proj(p) = i { Some(*p) } else { None }).collect()
    }
    pub fn contains(&self, it: SelItem) -> bool {
        self.items.contains(&it)
    }
    pub fn single_pop(&self) -> Option<PopId> {
        (self.items.len() == 1).then(|| self.pops().first().copied()).flatten()
    }
    pub fn single_proj(&self) -> Option<ProjId> {
        (self.items.len() == 1).then(|| self.projs().first().copied()).flatten()
    }
    /// Drop items/focus that no longer exist.
    pub fn prune(&mut self, model: &NetworkModel) {
        self.items.retain(|i| match i {
            SelItem::Pop(p) => model.pops.contains_key(p),
            SelItem::Proj(j) => model.projs.contains_key(j),
        });
        if let Some(f) = self.focus {
            if !model.pops.get(&f.pop).is_some_and(|p| f.index < p.size) {
                self.focus = None;
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ProbeSet {
    /// Front = most recent.
    pub mru: Vec<NeuronRef>,
    pub sent: BTreeMap<PopId, Vec<u32>>,
    /// Neurons that stay probed whatever the selection (lessons pin their recorded probes).
    pub pinned: BTreeMap<PopId, Vec<u32>>,
}

impl ProbeSet {
    pub fn touch(&mut self, n: NeuronRef) {
        self.mru.retain(|x| *x != n);
        self.mru.insert(0, n);
        self.mru.truncate(MAX_PROBES);
    }

    pub fn desired(&self, model: &NetworkModel, catalog: &Catalog) -> BTreeMap<PopId, Vec<u32>> {
        let mut out: BTreeMap<PopId, Vec<u32>> = BTreeMap::new();
        for n in &self.mru {
            let Some(p) = model.pops.get(&n.pop) else { continue };
            if n.index >= p.size || catalog.first_probe_state(&p.component).is_none() {
                continue;
            }
            out.entry(n.pop).or_default().push(n.index);
        }
        // a neuron drawn as a cell shows its voltage, so it is always probed
        let is_cell = |c: &str| catalog.get(c).is_some_and(|ir| ir.kind == bionet_core::ir::Kind::Neuron) && catalog.first_probe_state(c).is_some();
        for p in model.pops.values().filter(|p| p.size == 1 && is_cell(&p.component)).take(MAX_PROBES) {
            out.entry(p.id).or_default().push(0);
        }
        for (pop, list) in &self.pinned {
            let Some(p) = model.pops.get(pop) else { continue };
            if catalog.first_probe_state(&p.component).is_none() {
                continue;
            }
            out.entry(*pop).or_default().extend(list.iter().copied().filter(|i| *i < p.size));
        }
        for v in out.values_mut() {
            v.sort_unstable();
            v.dedup();
        }
        out
    }

    pub fn diff(&self, desired: &BTreeMap<PopId, Vec<u32>>) -> Vec<(PopId, Vec<u32>)> {
        let mut out: BTreeMap<PopId, Vec<u32>> = BTreeMap::new();
        for (p, v) in desired {
            if self.sent.get(p) != Some(v) {
                out.insert(*p, v.clone());
            }
        }
        for (p, v) in &self.sent {
            if !desired.contains_key(p) && !v.is_empty() {
                out.insert(*p, Vec::new());
            }
        }
        out.into_iter().collect()
    }

    pub fn mark_sent(&mut self, d: &BTreeMap<PopId, Vec<u32>>) {
        self.sent = d.clone();
    }

    pub fn prune(&mut self, model: &NetworkModel) {
        self.mru.retain(|n| model.pops.get(&n.pop).is_some_and(|p| n.index < p.size));
        self.pinned.retain(|p, v| match model.pops.get(p) {
            Some(pop) => {
                v.retain(|i| *i < pop.size);
                true
            }
            None => false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nr(p: u32, i: u32) -> NeuronRef {
        NeuronRef { pop: PopId(p), index: i }
    }

    #[test]
    fn toggle() {
        let mut s = Selection::default();
        s.toggle(SelItem::Pop(PopId(1)));
        assert!(s.contains(SelItem::Pop(PopId(1))));
        s.toggle(SelItem::Pop(PopId(1)));
        assert!(s.items.is_empty());
    }

    #[test]
    fn probe_mru() {
        let mut p = ProbeSet::default();
        for i in 0..10 {
            p.touch(nr(1, i));
        }
        assert_eq!(p.mru.len(), 8);
        assert_eq!(p.mru[0], nr(1, 9));
        p.touch(nr(1, 5));
        assert_eq!(p.mru.len(), 8);
        assert_eq!(p.mru[0], nr(1, 5));
    }

    #[test]
    fn probe_desired_diff() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let mut p = ProbeSet::default();
        p.touch(nr(2, 5));
        p.touch(nr(2, 3));
        p.touch(nr(1, 0));
        let d = p.desired(&m, &c);
        assert_eq!(d, BTreeMap::from([(PopId(2), vec![3, 5])]));
        assert_eq!(p.diff(&d), vec![(PopId(2), vec![3, 5])]);
        p.mark_sent(&d);
        p.touch(nr(2, 3));
        let d = p.desired(&m, &c);
        assert!(p.diff(&d).is_empty());
        m.remove_pop(PopId(2));
        p.prune(&m);
        let d = p.desired(&m, &c);
        assert!(d.is_empty());
        assert_eq!(p.diff(&d), vec![(PopId(2), vec![])]);
    }

    #[test]
    fn pinned_union() {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        let mut p = ProbeSet::default();
        p.pinned.insert(PopId(2), vec![0]);
        p.touch(nr(2, 5));
        assert_eq!(p.desired(&m, &c), BTreeMap::from([(PopId(2), vec![0, 5])]));
    }

    #[test]
    fn prune_focus() {
        let c = Catalog::builtin();
        let mut m = NetworkModel::demo(&c);
        let mut s = Selection { focus: Some(nr(3, 249)), ..Default::default() };
        m.pops.get_mut(&PopId(3)).unwrap().size = 100;
        s.prune(&m);
        assert_eq!(s.focus, None);
    }
}
