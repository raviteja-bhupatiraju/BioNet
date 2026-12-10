//! What the game layer still adds to a lesson card (D3: no stars, XP or hint allowances on the bench): the
//! optional debrief of a boss or lab can be skipped.
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::data::NodeKind;
use crate::theme;
use egui::Ui;

/// What the strip and the HUD lines show (built once per frame by `game_strip_ctx`).
#[derive(Clone, Debug, PartialEq)]
pub struct GameStripCtx {
    pub world_title: String,
    pub color: String,
    pub kind: NodeKind,
    pub number: usize,
    /// Id of the running lesson (course lessons show "Lesson 1.3", usability C4).
    pub lesson_id: String,
    pub best_stars: u8,
    /// Stars this try can still earn (None after completion).
    pub still: Option<u8>,
    pub criteria: Vec<String>,
    pub hints_used: u32,
    pub allowance: u32,
    /// The current step is the debrief (reflection) of a boss or lab, not answered yet: it may be skipped.
    pub optional_reflection: bool,
}

/// egui temp-data key set by the strip's "Skip it" button and consumed by `game_frame`.
pub fn skip_reflection_id() -> egui::Id {
    egui::Id::unique("game_skip_reflection")
}

impl BioNetApp {
    pub fn game_strip_ctx(&self) -> Option<GameStripCtx> {
        if !self.game.enabled() {
            return None;
        }
        let run = self.lesson.as_ref()?;
        let m = self.game.core.level_meta(&run.lesson.id)?;
        let optional_reflection = matches!(m.kind, NodeKind::Boss | NodeKind::Lab) && self.game_reflection_open();
        Some(GameStripCtx {
            world_title: m.world_title,
            color: m.color,
            kind: m.kind,
            number: m.number,
            lesson_id: run.lesson.id.clone(),
            best_stars: m.best_stars,
            still: m.still,
            criteria: m.criteria,
            hints_used: m.hints_used,
            allowance: m.meta.hint_allowance,
            optional_reflection,
        })
    }

    /// The running lesson's current step is a reflection that has no answer yet.
    fn game_reflection_open(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| {
            let cur = r.current.min(r.steps.len().saturating_sub(1));
            matches!(r.lesson.steps.get(cur).map(|s| &s.body), Some(bionet_lesson::StepBody::Reflection { .. })) && r.steps.get(cur).is_some_and(|st| st.answer.is_none())
        })
    }

    /// Skip the open debrief of a boss or lab (usability P2-17): it counts as answered, so the level can finish.
    pub fn game_skip_reflection(&mut self) -> bool {
        if !self.game_strip_ctx().is_some_and(|g| g.optional_reflection) {
            return false;
        }
        self.apply_lesson_event(crate::lesson::LessonEvent::SetText(copy::REFLECTION_SKIPPED.into()));
        self.apply_lesson_event(crate::lesson::LessonEvent::SubmitReflection);
        true
    }
}

/// "The debrief is optional. Skip it" on the guide card of a boss or lab debrief.
pub fn debrief_skip(ui: &mut Ui, g: &GameStripCtx) {
    if !g.optional_reflection {
        return;
    }
    let t = theme::tokens(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.label(theme::muted(copy::REFLECTION_OPTIONAL, &t));
        if crate::widgets::button_small(ui, crate::widgets::Kind::Secondary, None, copy::SKIP_IT, true).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(skip_reflection_id(), true));
        }
    });
}
