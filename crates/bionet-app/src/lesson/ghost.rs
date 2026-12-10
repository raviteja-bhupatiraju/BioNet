//! Ghost slots (redesign E1): lesson elements the student builds. The lesson network is loaded whole, then every
//! build-slot element (and every link touching a built pop) is taken out of the model and kept here as a template
//! with its original id, so `pop_map`/`proj_map` stay valid. An element is pending while its id is missing from the
//! model; the canvas shows the current step's pending elements as dashed ghosts. A part the student adds that matches
//! a pending ghost (same component; a link between the same two groups) is replaced by the template, so it takes the
//! lesson's spec. Pending state is derived from the model, so undo and redo need no bookkeeping.
use super::run::LessonRun;
use crate::geom::{body_rect, ViewTransform};
use crate::ids::{PopId, ProjId};
use crate::model::{NetworkModel, Population, Projection};
use bionet_lesson::{BuildSlot, Lesson};
use egui::{Color32, Painter, Pos2, Rect, Stroke};
use std::collections::BTreeMap;

/// Templates of every element a lesson builds, by lesson id.
#[derive(Clone, Debug, Default)]
pub struct Ghosts {
    pub pops: BTreeMap<String, Population>,
    pub projs: BTreeMap<String, Projection>,
    /// Lesson ids of projections that are build slots themselves (the others come back with their pops).
    pub slot_projs: Vec<String>,
}

impl Ghosts {
    /// Take every build-slot element (and the links of built pops) out of a freshly loaded lesson model.
    pub fn extract(lesson: &Lesson, model: &mut NetworkModel, pop_map: &BTreeMap<String, PopId>, proj_map: &BTreeMap<String, ProjId>) -> Ghosts {
        let mut g = Ghosts::default();
        for slot in lesson.build_slots() {
            match slot {
                BuildSlot::Pop(id) => {
                    let Some(&pid) = pop_map.get(id) else { continue };
                    for (lid, jid) in proj_map {
                        if let Some(j) = model.projs.get(jid).filter(|j| j.pre == pid || j.post == pid) {
                            g.projs.insert(lid.clone(), j.clone());
                        }
                    }
                    if let Some(p) = model.pops.get(&pid) {
                        g.pops.insert(id.clone(), p.clone());
                    }
                    model.remove_pop(pid);
                }
                BuildSlot::Proj(id) => {
                    let Some(&jid) = proj_map.get(id) else { continue };
                    if let Some(j) = model.projs.remove(&jid) {
                        g.projs.insert(id.clone(), j);
                    }
                    g.slot_projs.push(id.clone());
                }
            }
        }
        g
    }

    pub fn is_empty(&self) -> bool {
        self.pops.is_empty() && self.projs.is_empty()
    }

    /// Put one element back (a pop brings back its non-slot links whose other end exists). Returns false if a
    /// projection's end is still missing.
    pub fn materialize(&self, model: &mut NetworkModel, slot: &BuildSlot) -> bool {
        match slot {
            BuildSlot::Pop(id) => {
                let Some(p) = self.pops.get(id) else { return false };
                if !model.pops.contains_key(&p.id) {
                    model.pops.insert(p.id, p.clone());
                    model.z_order.push(p.id);
                }
                self.restore_links(model);
                true
            }
            BuildSlot::Proj(id) => {
                let Some(j) = self.projs.get(id) else { return false };
                if !(model.pops.contains_key(&j.pre) && model.pops.contains_key(&j.post)) {
                    return false;
                }
                if !self.kind_matches(model, j) {
                    model.projs.insert(j.id, j.clone());
                }
                true
            }
        }
    }

    /// True if the model has link template `j` with the lesson's kind (Excite or Inhibit).
    fn kind_matches(&self, model: &NetworkModel, j: &Projection) -> bool {
        model.projs.get(&j.id).is_some_and(|m| crate::links::is_inhibitory(m, model) == crate::links::is_inhibitory(j, model))
    }

    /// Slot links in the model with the other kind than the lesson's (R7).
    pub fn wrong_kind(&self, model: &NetworkModel) -> Vec<ProjId> {
        self.slot_projs.iter().filter_map(|id| self.projs.get(id)).filter(|j| model.projs.contains_key(&j.id) && !self.kind_matches(model, j)).map(|j| j.id).collect()
    }

    /// The lesson's template of slot link `id` (in model ids).
    pub fn template(&self, id: ProjId) -> Option<&Projection> {
        self.projs.values().find(|j| j.id == id)
    }

    /// Non-slot links of built pops whose two ends exist again.
    fn restore_links(&self, model: &mut NetworkModel) {
        for (lid, j) in &self.projs {
            if !self.slot_projs.contains(lid) && model.pops.contains_key(&j.pre) && model.pops.contains_key(&j.post) {
                model.projs.entry(j.id).or_insert_with(|| j.clone());
            }
        }
    }

    /// True if the element of `slot` is in the model.
    pub fn present(&self, model: &NetworkModel, slot: &BuildSlot) -> bool {
        match slot {
            BuildSlot::Pop(id) => self.pops.get(id).is_none_or(|p| model.pops.contains_key(&p.id)),
            BuildSlot::Proj(id) => self.projs.get(id).is_none_or(|j| self.kind_matches(model, j)),
        }
    }
}

/// Build slots of steps up to and including `step` that are not built yet (earlier steps first).
pub fn pending(run: &LessonRun, model: &NetworkModel, step: usize) -> Vec<BuildSlot> {
    run.lesson.steps.iter().take(step + 1).flat_map(|s| s.build.iter()).filter(|b| !run.ghosts.present(model, b)).cloned().collect()
}

/// The pending ghost slot a newly added pop of `component` snaps to.
pub fn snap_pop(run: &LessonRun, model: &NetworkModel, component: &str) -> Option<BuildSlot> {
    pending(run, model, run.current).into_iter().find(|b| matches!(b, BuildSlot::Pop(id) if run.ghosts.pops.get(id).is_some_and(|p| p.component == component)))
}

/// The pending ghost slot a newly drawn link from `pre` to `post` snaps to.
pub fn snap_proj(run: &LessonRun, model: &NetworkModel, pre: PopId, post: PopId) -> Option<BuildSlot> {
    pending(run, model, run.current).into_iter().find(|b| matches!(b, BuildSlot::Proj(id) if run.ghosts.projs.get(id).is_some_and(|j| j.pre == pre && j.post == post)))
}

impl Ghosts {
    /// The model selection item of a slot's element.
    pub fn item(&self, slot: &BuildSlot) -> Option<crate::ids::SelItem> {
        match slot {
            BuildSlot::Pop(id) => self.pops.get(id).map(|p| crate::ids::SelItem::Pop(p.id)),
            BuildSlot::Proj(id) => self.projs.get(id).map(|j| crate::ids::SelItem::Proj(j.id)),
        }
    }
}

/// What the canvas draws for one pending element of the current step.
#[derive(Clone, Debug, PartialEq)]
pub enum GhostShape {
    /// Dashed outline of a group to add, at its lesson position; `label` names it ("Your neuron").
    Pop { body: Rect, label: String, component: String, size: u32 },
    /// Dashed arrow of a link to draw, between two existing groups.
    Proj { from: Rect, to: Rect, label: String },
}

/// The ghosts of the current step, in world coordinates.
pub fn shapes(run: &LessonRun, model: &NetworkModel) -> Vec<GhostShape> {
    let l = &run.lesson;
    let body_of = |pid: PopId| model.pops.get(&pid).map(|p| body_rect(p.pos, p.size));
    l.steps[run.current]
        .build
        .iter()
        .filter(|b| !run.ghosts.present(model, b))
        .filter_map(|b| match b {
            BuildSlot::Pop(id) => {
                let p = run.ghosts.pops.get(id)?;
                Some(GhostShape::Pop { body: body_rect(p.pos, p.size), label: l.pop_name(id).to_string(), component: p.component.clone(), size: p.size })
            }
            BuildSlot::Proj(id) => {
                let j = run.ghosts.projs.get(id)?;
                let label = match model.projs.contains_key(&j.id) {
                    false => "Draw this link",
                    true if crate::links::is_inhibitory(j, model) => "Click it, pick Inhibit",
                    true => "Click it, pick Excite",
                };
                Some(GhostShape::Proj { from: body_of(j.pre)?, to: body_of(j.post)?, label: label.to_string() })
            }
        })
        .collect()
}

fn dashed(painter: &Painter, a: Pos2, b: Pos2, stroke: Stroke) {
    painter.extend(egui::Shape::dashed_line(&[a, b], stroke, 7.0, 5.0));
}

fn dashed_rect(painter: &Painter, r: Rect, stroke: Stroke) {
    let c = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    painter.extend(egui::Shape::dashed_line(&c, stroke, 7.0, 5.0));
}

/// Where the segment from the centre of `r` towards `toward` leaves `r`.
fn exit_point(r: Rect, toward: Pos2) -> Pos2 {
    let c = r.center();
    let d = toward - c;
    if d.length() < 1e-3 {
        return c;
    }
    let tx = if d.x.abs() > 1e-6 { (r.width() / 2.0) / d.x.abs() } else { f32::INFINITY };
    let ty = if d.y.abs() > 1e-6 { (r.height() / 2.0) / d.y.abs() } else { f32::INFINITY };
    c + d * tx.min(ty).min(1.0)
}

/// A one-cell neuron's ghost: the cell glyph drawn dashed (body, dendrites, axon), as it will look once added.
fn dashed_cell(painter: &Painter, r: Rect, stroke: Stroke) {
    let c = r.center();
    let rad = crate::paint::cell_radius(r);
    painter.circle_filled(c, rad, crate::theme::alpha(stroke.color, 24));
    let n = 36;
    let ring: Vec<Pos2> = (0..=n).map(|i| c + rad * egui::Vec2::angled(i as f32 * std::f32::consts::TAU / n as f32)).collect();
    painter.extend(egui::Shape::dashed_line(&ring, stroke, 6.0, 4.0));
    for dy in [-0.32, 0.0, 0.32] {
        dashed(painter, c - egui::vec2(rad * 0.7, -dy * rad), egui::pos2(r.left() + 0.9 * (c.x - r.left()) * f32::abs(dy), c.y + dy * r.height()), stroke);
    }
    dashed(painter, c + egui::vec2(rad, 0.0), egui::pos2(r.right(), c.y), stroke);
}

/// Draw the ghosts on the canvas (screen space through `view`, `origin` = canvas rect min). `is_cell` tells a
/// one-cell neuron (drawn as a dashed cell) from a group (a dashed card); the name goes under either.
pub fn paint(painter: &Painter, view: &ViewTransform, origin: Pos2, shapes: &[GhostShape], color: Color32, text: Color32, is_cell: &dyn Fn(&str, u32) -> bool) {
    let stroke = Stroke::new(2.0, color);
    let font = egui::FontId::proportional(13.0);
    for s in shapes {
        match s {
            GhostShape::Pop { body, label, component, size } => {
                let r = view.w2s_rect(origin, *body);
                if is_cell(component, *size) {
                    dashed_cell(painter, r, stroke);
                } else {
                    painter.rect_filled(r, 6.0, crate::theme::alpha(color, 24));
                    dashed_rect(painter, r, stroke);
                }
                painter.text(egui::pos2(r.center().x, r.bottom() + 4.0), egui::Align2::CENTER_TOP, label, font.clone(), text);
            }
            GhostShape::Proj { from, to, label } => {
                let (fa, ta) = (view.w2s_rect(origin, *from), view.w2s_rect(origin, *to));
                let a = exit_point(fa, ta.center());
                let b = exit_point(ta, fa.center());
                dashed(painter, a, b, stroke);
                let dir = (b - a).normalized();
                let n = egui::vec2(-dir.y, dir.x);
                painter.add(egui::Shape::convex_polygon(vec![b, b - dir * 12.0 + n * 6.0, b - dir * 12.0 - n * 6.0], color, Stroke::NONE));
                painter.text(a + (b - a) * 0.5 - n * 12.0, egui::Align2::CENTER_BOTTOM, label, font.clone(), text);
            }
        }
    }
}

/// The world rect around every ghost of the current step (None without ghosts).
pub fn bounds(shapes: &[GhostShape]) -> Option<Rect> {
    shapes
        .iter()
        .map(|s| match s {
            GhostShape::Pop { body, .. } => *body,
            GhostShape::Proj { from, to, .. } => from.union(*to),
        })
        .reduce(|a, b| a.union(b))
}

impl crate::app::BioNetApp {
    /// The current step's ghosts in world coordinates, for the canvas fit.
    pub(crate) fn lesson_ghost_bounds(&self) -> Option<Rect> {
        bounds(&shapes(self.lesson.as_ref()?, &self.model))
    }

    /// Draw the current step's ghosts over the canvas (called once per frame after the canvas).
    pub(crate) fn paint_lesson_ghosts(&self, ctx: &egui::Context, canvas: Rect) {
        let Some(run) = self.lesson.as_ref() else { return };
        let shapes = shapes(run, &self.model);
        if shapes.is_empty() {
            return;
        }
        let t = crate::theme::tokens(ctx);
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, egui::Id::unique("lesson_ghosts"))).with_clip_rect(canvas);
        let cat = &self.catalog;
        let is_cell = |component: &str, size: u32| size == 1 && cat.get(component).is_some_and(|c| c.kind == bionet_core::ir::Kind::Neuron);
        paint(&painter, &self.view, canvas.min, &shapes, t.accent, t.text_muted, &is_cell);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_point_lies_on_the_border() {
        let r = Rect::from_center_size(egui::pos2(0.0, 0.0), egui::vec2(20.0, 10.0));
        assert_eq!(exit_point(r, egui::pos2(100.0, 0.0)), egui::pos2(10.0, 0.0));
        assert_eq!(exit_point(r, egui::pos2(0.0, -100.0)), egui::pos2(0.0, -5.0));
        assert_eq!(exit_point(r, egui::pos2(0.0, 0.0)), egui::pos2(0.0, 0.0));
    }
}
