//! The Push dial beside a one-cell neuron (Designer P2-1): drag it to change the steady push (`i_e`) live.
use crate::ids::PopId;
use crate::inspector::InspectorEdit;
use crate::lesson::run::LessonRun;
use crate::model::NetworkModel;
use egui::{pos2, vec2, Color32, Painter, Pos2, Rect, Stroke};
use std::collections::BTreeMap;

pub const PARAM: &str = "i_e";
/// A full turn of the dial (pA); stronger pushes still show, with the arc full.
pub const FULL_PA: f64 = 800.0;
/// pA per screen pixel of drag (right or up turns it up).
const PA_PER_PX: f64 = 2.0;
const SWEEP: f32 = 1.5 * std::f32::consts::PI;
const START: f32 = 0.75 * std::f32::consts::PI;

/// Who may turn which dial: everyone outside a lesson; in a lesson, a lesson neuron only when the step lets the learner
/// change its push (then as that lesson control), a neuron the student added always.
#[derive(Clone, Debug, Default)]
pub struct DialAccess {
    lesson: Option<Lesson>,
}

#[derive(Clone, Debug)]
struct Lesson {
    pinned: Vec<PopId>,
    /// Neuron -> (lesson population id, largest push), where the step lets the push change.
    controls: BTreeMap<PopId, (String, f64)>,
}

/// How a drag on a dial reaches the model.
#[derive(Clone, Debug, PartialEq)]
pub enum Turn {
    /// A Details edit.
    Free,
    /// A lesson control of this lesson population.
    Lesson(String),
    /// Shown, not turnable.
    ReadOnly,
}

impl DialAccess {
    pub fn for_lesson(run: Option<&LessonRun>) -> Self {
        let lesson = run.map(|r| Lesson {
            pinned: r.pop_map.values().copied().collect(),
            controls: r.lesson.steps[r.current].controls.changeable.iter().filter(|c| c.name == PARAM).filter_map(|c| r.pop_map.get(&c.pop).map(|id| (*id, (c.pop.clone(), c.max)))).collect(),
        });
        DialAccess { lesson }
    }

    pub fn turn(&self, pop: PopId, edit_locked: bool) -> Turn {
        match &self.lesson {
            None => Turn::Free,
            Some(l) => match l.controls.get(&pop) {
                Some((lp, _)) => Turn::Lesson(lp.clone()),
                None if edit_locked || l.pinned.contains(&pop) => Turn::ReadOnly,
                None => Turn::Free,
            },
        }
    }
}

impl DialAccess {
    /// The largest push the step allows for a lesson control, if it is one.
    pub fn lesson_max(&self, pop: PopId) -> Option<f64> {
        self.lesson.as_ref()?.controls.get(&pop).map(|(_, max)| *max)
    }
}

/// Where a cell's dial sits: below the dendrites, joined to the lowest one.
pub fn dial_center(body: Rect, flipped: bool) -> (Pos2, f32) {
    let r = crate::paint::cell_radius(body);
    let c = body.center();
    let side = if flipped { -1.0 } else { 1.0 };
    (pos2(c.x - side * 2.7 * r, c.y + 1.9 * r), (0.75 * r).max(5.0))
}

/// The dial's pickable area, down to the value under it, so its tooltip opens below the value, not over it.
pub fn dial_rect(center: Pos2, radius: f32) -> Rect {
    let r = radius + 6.0;
    Rect::from_min_max(center - vec2(r, r), center + vec2(r, r + 12.0))
}

/// The push after dragging by `delta` screen pixels, kept in [0, max].
pub fn turned(value: f64, delta: egui::Vec2, max: f64) -> f64 {
    (value + PA_PER_PX * (delta.x - delta.y) as f64).clamp(0.0, max).round()
}

/// The dial: a ring, an arc filled to the push, a knob at its end, and the value under it.
#[allow(clippy::too_many_arguments)]
pub fn paint_dial(p: &Painter, center: Pos2, radius: f32, value: f64, color: Color32, track: Color32, text: Color32, active: bool) {
    let frac = (value / FULL_PA).clamp(0.0, 1.0) as f32;
    let arc = |from: f32, to: f32| -> Vec<Pos2> {
        let n = 24;
        (0..=n).map(|i| from + (to - from) * i as f32 / n as f32).map(|a| center + radius * vec2(a.cos(), a.sin())).collect()
    };
    let w = (0.35 * radius).clamp(2.0, 4.0);
    p.add(egui::Shape::line(arc(START, START + SWEEP), Stroke::new(w, track)));
    if frac > 0.0 {
        p.add(egui::Shape::line(arc(START, START + SWEEP * frac), Stroke::new(w, color)));
    }
    let a = START + SWEEP * frac;
    p.circle_filled(center + radius * vec2(a.cos(), a.sin()), w + if active { 2.0 } else { 1.0 }, color);
    if radius >= 7.0 {
        p.text(center, egui::Align2::CENTER_CENTER, "Push", egui::FontId::proportional((0.55 * radius).clamp(8.0, 11.0)), text);
        p.text(center + vec2(0.0, radius + 3.0), egui::Align2::CENTER_TOP, format!("{value:.0} pA"), egui::FontId::proportional(11.0), text);
    }
}

/// One dial frame: paint it and turn it on drag. Returns the edit, if any.
#[allow(clippy::too_many_arguments)]
pub fn dial_ui(ui: &egui::Ui, model: &NetworkModel, pop: PopId, body: Rect, turn: &Turn, max: f64, color: Color32, b: &crate::theme::Bench) -> Option<InspectorEdit> {
    let flipped = model.pops.get(&pop).is_some_and(|p| p.flipped);
    let (center, radius) = dial_center(body, flipped);
    let value = model.param(pop, PARAM)?;
    let resp = ui.interact(dial_rect(center, radius), ui.scope_id().with(("push_dial", pop.0)), if *turn == Turn::ReadOnly { egui::Sense::hover() } else { egui::Sense::drag() });
    let active = resp.dragged() || resp.hovered();
    let tip = crate::paint::lower_dendrite_tip(body, flipped);
    ui.painter().line_segment([center + (tip - center).normalized() * radius, tip], Stroke::new(1.0, crate::colors::with_alpha(color, 120)));
    paint_dial(ui.painter(), center, radius, value, color, b.card_border, b.card_title, active);
    let tip = match turn {
        Turn::ReadOnly => "Push: the steady current into this neuron. This step does not let you change it.",
        _ => "Push: the steady current into this neuron. Drag right or up to push harder.",
    };
    // no tooltip while turning: it would cover the value under the dial
    let resp = if resp.dragged() { resp } else { resp.on_hover_text(tip) };
    if !resp.dragged() || resp.drag_delta() == egui::Vec2::ZERO {
        return None;
    }
    let v = turned(value, resp.drag_delta(), max);
    (v != value).then(|| match turn {
        Turn::Lesson(lp) => InspectorEdit::LessonControl(lp.clone(), PARAM.to_string(), v),
        _ => InspectorEdit::Param(pop, PARAM.to_string(), v),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_right_or_up_pushes_harder_within_range() {
        assert_eq!(turned(0.0, vec2(10.0, 0.0), 5000.0), 20.0);
        assert_eq!(turned(100.0, vec2(0.0, -5.0), 5000.0), 110.0);
        assert_eq!(turned(10.0, vec2(-50.0, 0.0), 5000.0), 0.0);
        assert_eq!(turned(4990.0, vec2(50.0, 0.0), 5000.0), 5000.0);
    }

    #[test]
    fn outside_a_lesson_every_dial_turns() {
        assert_eq!(DialAccess::default().turn(PopId(1), false), Turn::Free);
        let l = DialAccess { lesson: Some(Lesson { pinned: vec![PopId(1), PopId(2)], controls: [(PopId(1), ("cell".to_string(), 400.0))].into_iter().collect() }) };
        assert_eq!(l.lesson_max(PopId(1)), Some(400.0));
        assert_eq!(l.turn(PopId(1), false), Turn::Lesson("cell".into()));
        assert_eq!(l.turn(PopId(2), false), Turn::ReadOnly, "a lesson neuron without a push control");
        assert_eq!(l.turn(PopId(3), false), Turn::Free, "a neuron the student added");
        assert_eq!(l.turn(PopId(3), true), Turn::ReadOnly, "not while an experiment records");
    }
}
