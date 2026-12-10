//! Applies interaction actions to the model, selection, probes and view.
use crate::catalog::Catalog;
use crate::geom::ViewTransform;
use crate::ids::{NeuronRef, SelItem};
use crate::interaction::Action;
use crate::model::NetworkModel;
use crate::selection::{ProbeSet, Selection};
use egui::Pos2;

pub struct ApplyCtx<'a> {
    pub catalog: &'a Catalog,
    pub origin: Pos2,
}

#[derive(Debug, Default, PartialEq)]
pub struct ApplyOutcome {
    pub structural_change: bool,
    pub focus_changed: Option<NeuronRef>,
    pub toast: Option<String>,
}

pub fn apply_actions(
    actions: &[Action],
    model: &mut NetworkModel,
    sel: &mut Selection,
    probes: &mut ProbeSet,
    view: &mut ViewTransform,
    ctx: &ApplyCtx,
) -> ApplyOutcome {
    let mut out = ApplyOutcome::default();
    for a in actions {
        match a {
            Action::SelectOnly(it) => sel.select_only(*it),
            Action::ToggleSelect(it) => sel.toggle(*it),
            Action::ClearSelection => sel.clear(),
            Action::SetSelection { pops, additive } => {
                if !*additive {
                    sel.clear();
                }
                for p in pops {
                    sel.add(SelItem::Pop(*p));
                }
            }
            Action::FocusNeuron(n) => {
                sel.focus = Some(*n);
                sel.select_only(SelItem::Pop(n.pop));
                probes.touch(*n);
                out.focus_changed = Some(*n);
            }
            Action::BringToFront(p) => model.bring_to_front(*p),
            Action::MovePops { ids, delta_world } => {
                for id in ids {
                    if let Some(p) = model.pops.get_mut(id) {
                        p.pos += *delta_world;
                    }
                }
            }
            Action::CommitMove { .. } => {}
            Action::Pan(d) => view.pan(*d),
            Action::ZoomAt { anchor, factor } => view.zoom_at(ctx.origin, *anchor, *factor),
            Action::CreateProjection { from, to, synapse } => {
                let before = crate::defaults::strengths_into(model, ctx.catalog, to.pop);
                let id = model.add_link(ctx.catalog, from, to, synapse);
                sel.select_only(SelItem::Proj(id));
                out.structural_change = true;
                out.toast = crate::defaults::shared_note(model, ctx.catalog, &before);
            }
            Action::RejectLink { reason } => out.toast = Some(reason.clone()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{PopId, ProjId};
    use crate::snap::PortRef;
    use bionet_core::ports::PortDir;
    use egui::{pos2, vec2};

    struct Fix {
        c: Catalog,
        m: NetworkModel,
        s: Selection,
        p: ProbeSet,
        v: ViewTransform,
    }
    fn fix() -> Fix {
        let c = Catalog::builtin();
        let m = NetworkModel::demo(&c);
        Fix { c, m, s: Selection::default(), p: ProbeSet::default(), v: ViewTransform::default() }
    }
    fn run(f: &mut Fix, a: &[Action]) -> ApplyOutcome {
        let ctx = ApplyCtx { catalog: &f.c, origin: pos2(0.0, 0.0) };
        apply_actions(a, &mut f.m, &mut f.s, &mut f.p, &mut f.v, &ctx)
    }

    #[test]
    fn apply_move() {
        let mut f = fix();
        let o = run(&mut f, &[Action::MovePops { ids: vec![PopId(2)], delta_world: vec2(5.0, 5.0) }]);
        assert_eq!(f.m.pops[&PopId(2)].pos, pos2(5.0, 5.0));
        assert!(!o.structural_change);
    }

    #[test]
    fn apply_create_proj() {
        let mut f = fix();
        let from = PortRef { pop: PopId(1), port: "spikes".into(), dir: PortDir::Out };
        let to = PortRef { pop: PopId(3), port: "i_syn".into(), dir: PortDir::In };
        let o = run(&mut f, &[Action::CreateProjection { from, to, synapse: "bionet.exp_cond".into() }]);
        assert_eq!(f.m.projs.len(), 4);
        assert_eq!(f.s.items.iter().copied().collect::<Vec<_>>(), vec![SelItem::Proj(ProjId(4))]);
        assert!(o.structural_change);
    }

    #[test]
    fn apply_focus() {
        let mut f = fix();
        let n = NeuronRef { pop: PopId(2), index: 3 };
        let o = run(&mut f, &[Action::FocusNeuron(n)]);
        assert_eq!(f.s.focus, Some(n));
        assert_eq!(f.s.items.iter().copied().collect::<Vec<_>>(), vec![SelItem::Pop(PopId(2))]);
        assert_eq!(f.p.mru[0], n);
        assert_eq!(o.focus_changed, Some(n));
    }

    #[test]
    fn apply_reject_toast() {
        let mut f = fix();
        let o = run(&mut f, &[Action::RejectLink { reason: "nope".into() }]);
        assert_eq!(o.toast.as_deref(), Some("nope"));
    }

    #[test]
    fn apply_set_selection_additive() {
        let mut f = fix();
        f.s.select_only(SelItem::Pop(PopId(1)));
        run(&mut f, &[Action::SetSelection { pops: vec![PopId(2)], additive: true }]);
        assert_eq!(f.s.pops(), vec![PopId(1), PopId(2)]);
        run(&mut f, &[Action::SetSelection { pops: vec![PopId(2)], additive: false }]);
        assert_eq!(f.s.pops(), vec![PopId(2)]);
    }
}
