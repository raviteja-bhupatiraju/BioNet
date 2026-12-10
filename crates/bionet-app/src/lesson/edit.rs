//! Editing inside lessons (redesign D4, E1, E2): the student may add parts and draw links at any step; the lesson's
//! own pops and links are pinned (no delete, rename or resize; parameters only through the step's controls); the
//! shelf offers the step's allowed parts; new parts that match a ghost take the lesson's spec.
use super::ghost;
use crate::app::BioNetApp;
use crate::ids::{PopId, ProjId, SelItem};
use crate::inspector::{InspectorEdit, ProjEdit};
use crate::palette::PaletteEvent;
use bionet_lesson::{BuildSlot, Lesson, Step};
use std::collections::BTreeSet;

const NOT_NEEDED: &str = "That part is not needed in this lesson. Use one of the parts on the shelf.";
const PINNED: &str = "This part belongs to the lesson, so it stays as it is. You can move it and link to it.";

/// Component ids the shelf offers in `step`: the free-build list, else the parts of the step's ghosts, else the
/// lesson's own components.
pub fn allowed_parts(lesson: &Lesson, step: &Step) -> Vec<String> {
    if let Some(fb) = &step.free_build {
        return fb.allow.clone();
    }
    let mut v: Vec<String> = step
        .build
        .iter()
        .filter_map(|b| match b {
            BuildSlot::Pop(id) => lesson.network.pops.iter().find(|p| p.id == *id).map(|p| p.component.clone()),
            BuildSlot::Proj(id) => lesson.network.projs.iter().find(|q| q.id == *id).map(|q| q.synapse.clone()),
        })
        .collect();
    if v.is_empty() {
        v = lesson.components.clone();
    }
    v.sort();
    v.dedup();
    v
}

/// A new link's synapse is allowed when the lesson lists it, or when it is what this engine puts in place of a listed
/// synapse that cannot drive the receiving neuron here (the Julia engine runs a current link into a Tiring neuron).
fn link_allowed(allowed: &[String], components: &[String], pairing: crate::snap::Pairing, synapse: &str, post_component: &str) -> bool {
    let listed = |s: &str| allowed.iter().chain(components).any(|c| c == s);
    listed(synapse) || (pairing.pairs(synapse, post_component) && crate::snap::NATIVE_SYNAPSES.iter().any(|n| listed(n) && !pairing.pairs(n, post_component)))
}

impl BioNetApp {
    /// A lesson pop (pinned) of the current lesson.
    pub fn lesson_pinned_pop(&self, p: PopId) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.pop_map.values().any(|id| *id == p))
    }

    /// A lesson projection (pinned) of the current lesson.
    pub fn lesson_pinned_proj(&self, j: ProjId) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.proj_map.values().any(|id| *id == j))
    }

    /// True if the selection holds a pinned element (the Details panel then shows the lesson lock).
    pub fn lesson_selection_pinned(&self) -> bool {
        self.selection.items.iter().any(|i| match i {
            SelItem::Pop(p) => self.lesson_pinned_pop(*p),
            SelItem::Proj(j) => self.lesson_pinned_proj(*j),
        })
    }

    /// The parts the shelf offers during a lesson (None = no lesson: everything).
    pub fn lesson_allowed_parts(&self) -> Option<Vec<String>> {
        let run = self.lesson.as_ref()?;
        Some(allowed_parts(&run.lesson, &run.lesson.steps[run.current]))
    }

    /// Components of the current step's ghost groups still to fill (the shelf's accent goes to them, D5).
    pub fn lesson_needed_parts(&self) -> Vec<String> {
        let Some(run) = self.lesson.as_ref() else { return Vec::new() };
        ghost::pending(run, &self.model, run.current)
            .iter()
            .filter_map(|b| match b {
                BuildSlot::Pop(id) => run.lesson.network.pops.iter().find(|p| p.id == *id).map(|p| p.component.clone()),
                BuildSlot::Proj(_) => None,
            })
            .collect()
    }

    pub fn lesson_allows_part(&self, component: &str) -> bool {
        self.lesson_allowed_parts().is_none_or(|v| v.iter().any(|c| c == component))
    }

    /// The link switches offer Learn: on the free bench, and in a lesson that allows Learn links (Stage 5 and the
    /// project), not before (Designer later 5).
    pub fn offer_learn(&self) -> bool {
        self.lesson_allows_part(crate::palette::link_synapse(crate::palette::LinkKind::Learn))
    }

    /// Structural edits wait while a lesson experiment is being recorded (the run is built from the model).
    pub fn lesson_edit_locked(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.capture.is_some())
    }

    /// Palette events during a lesson: parts outside the step's list are refused with a note.
    pub(crate) fn lesson_filter_palette(&mut self, events: Vec<PaletteEvent>) -> Vec<PaletteEvent> {
        if self.lesson.is_none() {
            return events;
        }
        let locked = self.lesson_edit_locked();
        let (ok, refused): (Vec<_>, Vec<_>) = events.into_iter().partition(|e| match e {
            PaletteEvent::CreateAtCenter(id) | PaletteEvent::Inject(id) => !locked && self.lesson_allows_part(id),
            PaletteEvent::LoadDemo | PaletteEvent::OpenGallery => false,
            _ => true,
        });
        if !refused.is_empty() {
            self.toast(if locked { "Wait until the run is finished." } else { NOT_NEEDED });
        }
        ok
    }

    /// A Details edit during a lesson: None when it is refused (pinned element) or handled here (a pinned
    /// parameter that the step's controls offer goes through them). Student-made parts are edited freely.
    pub(crate) fn lesson_filter_edit(&mut self, e: InspectorEdit) -> Option<InspectorEdit> {
        let Some(run) = self.lesson.as_ref() else { return Some(e) };
        let lesson_pop = |p: PopId| run.pop_map.iter().find(|(_, id)| **id == p).map(|(k, _)| k.clone());
        let lesson_proj = |j: ProjId| run.proj_map.iter().find(|(_, id)| **id == j).map(|(k, _)| k.clone());
        let step = &run.lesson.steps[run.current];
        match &e {
            InspectorEdit::Rename(p, _) | InspectorEdit::Size(p, _) if lesson_pop(*p).is_some() => {
                self.toast(PINNED);
                None
            }
            InspectorEdit::Param(p, name, v) => match lesson_pop(*p) {
                Some(lp) if step.controls.changeable.iter().any(|c| c.pop == lp && c.name == *name) => {
                    let (name, v) = (name.clone(), *v);
                    self.set_lesson_control(&lp, &name, v);
                    None
                }
                Some(_) => None,
                None => Some(e),
            },
            InspectorEdit::Proj(j, edit) => match lesson_proj(*j) {
                // R7: the student switches the kind of a link they drew the wrong way
                Some(_) if matches!(edit, ProjEdit::Kind(_)) && run.wrong_kind.contains(j) => Some(e),
                Some(lj) => {
                    let knob = match edit {
                        ProjEdit::Weight(w) => Some((bionet_lesson::WEIGHT.to_string(), *w)),
                        ProjEdit::Param(n, v) => Some((n.clone(), *v)),
                        _ => None,
                    };
                    if let Some((name, v)) = knob.filter(|(n, _)| step.controls.proj_changeable.iter().any(|c| c.proj == lj && c.name == *n)) {
                        self.set_lesson_proj_control(&lj, &name, v);
                    }
                    None
                }
                None => Some(e),
            },
            _ => Some(e),
        }
    }

    /// Delete the selection's student-made parts; pinned lesson parts stay (with a note).
    pub(crate) fn lesson_delete_filter(&mut self) {
        if self.lesson.is_none() {
            return;
        }
        let before = self.selection.items.len();
        let keep: Vec<SelItem> = self
            .selection
            .items
            .iter()
            .copied()
            .filter(|i| match i {
                SelItem::Pop(p) => !self.lesson_pinned_pop(*p),
                SelItem::Proj(j) => !self.lesson_pinned_proj(*j),
            })
            .collect();
        if keep.len() < before {
            self.toast(PINNED);
        }
        self.selection.clear();
        for i in keep {
            self.selection.add(i);
        }
    }

    /// After every edit: snap new parts to pending ghosts, refuse parts the step does not allow, keep the
    /// free-build group limit, and remember the student's own parts.
    pub(crate) fn reconcile_lesson_edits(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        if run.capture.is_some() {
            return;
        }
        self.fix_slot_kinds();
        let Some(run) = self.lesson.as_ref() else { return };
        let known_pop = |p: &PopId| run.pop_map.values().any(|x| x == p) || run.student_pops.contains(p);
        let known_proj = |j: &ProjId| run.proj_map.values().any(|x| x == j) || run.student_projs.contains(j);
        let new_pops: Vec<PopId> = self.model.pops.keys().filter(|p| !known_pop(p)).copied().collect();
        let new_projs: Vec<ProjId> = self.model.projs.keys().filter(|j| !known_proj(j)).copied().collect();
        if new_pops.is_empty() && new_projs.is_empty() {
            return;
        }
        let step = &run.lesson.steps[run.current];
        let allowed = allowed_parts(&run.lesson, step);
        let pairing = self.pairing();
        let max_pops = step.free_build.as_ref().and_then(|f| f.max_pops).map(|m| m as usize);
        let mut note: Option<String> = None;
        let mut keep_pops = Vec::new();
        let mut keep_projs = Vec::new();
        let mut select: Option<SelItem> = None;
        let mut model = self.model.clone();
        for p in new_pops {
            let comp = model.pops[&p].component.clone();
            if let Some(slot) = ghost::snap_pop(run, &model, &comp) {
                model.remove_pop(p);
                run.ghosts.materialize(&mut model, &slot);
                select = run.ghosts.item(&slot);
            } else if !allowed.contains(&comp) {
                model.remove_pop(p);
                note = Some(NOT_NEEDED.to_string());
            } else if max_pops.is_some_and(|m| model.pops.len() > m) {
                model.remove_pop(p);
                note = Some(format!("This challenge allows at most {} groups.", max_pops.unwrap_or(0)));
            } else {
                keep_pops.push(p);
            }
        }
        for j in new_projs {
            let Some(q) = model.projs.get(&j).cloned() else { continue };
            if let Some(slot) = ghost::snap_proj(run, &model, q.pre, q.post) {
                let inhibit = crate::defaults::is_inhibit(&model, j);
                model.projs.remove(&j);
                run.ghosts.materialize(&mut model, &slot);
                // R7: the link keeps the kind the student drew; the goal ticks once it is the lesson's
                if let Some(SelItem::Proj(k)) = run.ghosts.item(&slot).filter(|k| matches!(k, SelItem::Proj(k) if crate::defaults::is_inhibit(&model, *k) != inhibit)) {
                    crate::defaults::set_inhibit(&mut model, &self.catalog, k, inhibit);
                }
                select = run.ghosts.item(&slot);
            } else if !link_allowed(&allowed, &run.lesson.components, pairing, &q.synapse, model.pops.get(&q.post).map_or("", |p| p.component.as_str())) {
                model.projs.remove(&j);
                note = Some(NOT_NEEDED.to_string());
            } else {
                keep_projs.push(j);
            }
        }
        self.model = model;
        if let Some(run) = self.lesson.as_mut() {
            run.student_pops.extend(keep_pops);
            run.student_projs.extend(keep_projs);
        }
        if let Some(s) = select {
            // a filled ghost: frame what is built and what is left (F4)
            self.selection.select_only(s);
            self.pending_fit = true;
        }
        self.selection.prune(&self.model);
        self.repin_lesson_probes();
        self.built_hash = None;
        if let Some(n) = note {
            self.toast(n);
        }
    }

    /// R7: a slot link the student drew with the other kind takes the lesson's link once they switch its kind.
    fn fix_slot_kinds(&mut self) {
        let Some(run) = self.lesson.as_mut() else { return };
        let wrong: BTreeSet<ProjId> = run.ghosts.wrong_kind(&self.model).into_iter().collect();
        for j in run.wrong_kind.difference(&wrong) {
            if let Some(t) = run.ghosts.template(*j).filter(|_| self.model.projs.contains_key(j)) {
                self.model.projs.insert(*j, t.clone());
                self.built_hash = None;
            }
        }
        run.wrong_kind = wrong;
    }

    /// Lesson probes of pops that exist (a built ghost gets its recorded probes back).
    pub(crate) fn repin_lesson_probes(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        for p in &run.lesson.record.probes {
            if let Some(id) = run.pop_map.get(&p.pop).filter(|id| self.model.pops.contains_key(id)) {
                let v = self.probes.pinned.entry(*id).or_default();
                for n in &p.neurons {
                    if !v.contains(n) {
                        v.push(*n);
                    }
                }
            }
        }
    }

    /// Build every pending element of steps up to `step` (entering a later step, or "Complete the circuit").
    pub(crate) fn materialize_pending(&mut self, step: usize) {
        let Some(run) = self.lesson.as_ref() else { return };
        let mut model = self.model.clone();
        let mut changed = false;
        // pops first, so links between two built pops can follow
        let mut slots = ghost::pending(run, &model, step);
        slots.sort_by_key(|b| matches!(b, BuildSlot::Proj(_)));
        for b in slots {
            changed |= run.ghosts.materialize(&mut model, &b);
        }
        if changed {
            self.model = model;
            self.repin_lesson_probes();
            self.built_hash = None;
        }
    }
}
