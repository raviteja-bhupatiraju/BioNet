//! The seam to L-tutorial-ui (plan section 15, docs/NEEDS.md TU4): course decoration, `TutorialOut`
//! forwarding, `LessonSignal` translation (the tutorial's `LessonWatcher` observes learn's runner, so
//! `lesson/run.rs` needs no game hooks), the tutorial manifest, availability and the open APIs.
//! Nothing else in `game/**` names `crate::tutorial`.
use crate::app::BioNetApp;
use crate::game::{GameEvent, GameOut, LaunchFrom, StepKind};
use bionet_game_data::campaign::{Availability, LessonInfo};
use std::collections::BTreeMap;

pub use crate::tutorial::decor::{CourseDecor, RowDecor, UnitDecor};
pub use crate::tutorial::events::{LessonSignal, TutorialOut};

/// A tutorial event as a `GameEvent`, or a level to open (id, launched from).
pub fn translate(out: TutorialOut) -> Result<GameEvent, (String, LaunchFrom)> {
    Ok(match out {
        TutorialOut::OpenGameLevel(id) => return Err((id, LaunchFrom::CourseList)),
        TutorialOut::ReferenceOpened { lesson, anchor } => GameEvent::ReferenceOpened { lesson, anchor },
        TutorialOut::FigureViewed { figure } => GameEvent::FigureViewed { figure },
        TutorialOut::FigureReproduced { figure, passed, rmse } => GameEvent::FigureReproduced { figure, passed, rmse },
        TutorialOut::EquationExplained { eq } => GameEvent::EquationExplained { eq },
        TutorialOut::GlossaryOpened { term } => GameEvent::GlossaryOpened { term },
        TutorialOut::TableOpened { table } => GameEvent::TableOpened { table },
        TutorialOut::ErratumOpened { page } => GameEvent::ErratumOpened { page },
        TutorialOut::WidgetAnswered { lesson, widget, correct } => GameEvent::WidgetAnswered { lesson, widget, correct },
        TutorialOut::LessonOpened { lesson, from_map } => return Err((lesson, if from_map { LaunchFrom::Map } else { LaunchFrom::CourseList })),
    })
}

pub fn step_kind(name: &str) -> StepKind {
    match name {
        "prediction" => StepKind::Prediction,
        "manipulation" => StepKind::Manipulation,
        "challenge" => StepKind::Challenge,
        "checkpoint" => StepKind::Checkpoint,
        "reflection" => StepKind::Reflection,
        _ => StepKind::Narrative,
    }
}

impl BioNetApp {
    fn running_step(&self, lesson: &str, step: &str) -> Option<(&bionet_lesson::Step, &crate::lesson::StepState)> {
        let run = self.lesson.as_ref().filter(|r| r.lesson.id == lesson)?;
        let i = run.lesson.steps.iter().position(|s| s.id == step)?;
        Some((&run.lesson.steps[i], &run.steps[i]))
    }

    /// A watcher signal as a `GameEvent`, filled in from the running lesson (launch source, step kind,
    /// measured condition values for `tight` bonuses).
    pub fn game_signal_event(&mut self, s: LessonSignal) -> GameEvent {
        match s {
            LessonSignal::LessonStarted { lesson } => {
                let tutorial = crate::tutorial::manifest(self).lesson(&lesson).is_some();
                let from = self.game.pending_launch.take().unwrap_or(if tutorial { LaunchFrom::CourseList } else { LaunchFrom::LessonPicker });
                GameEvent::LessonStarted { lesson, from }
            }
            LessonSignal::StepEntered { lesson, step } => GameEvent::StepEntered { lesson, step },
            LessonSignal::PredictionLocked { lesson, step, verdict } => GameEvent::PredictionLocked { lesson, step, verdict },
            LessonSignal::PredictionGraded { lesson, step, correct, guess, answer, tol } => GameEvent::PredictionGraded { lesson, step, correct, guess, answer, tol },
            LessonSignal::HintShown { lesson, step, index } => GameEvent::HintShown { lesson, step, index },
            LessonSignal::AnswerShown { lesson, step } => {
                let kind = self.running_step(&lesson, &step).map_or(StepKind::Manipulation, |(s, _)| StepKind::of(&s.body));
                GameEvent::AnswerShown { lesson, step, kind }
            }
            LessonSignal::ExperimentFinished { lesson, step, passed } => {
                let measured = self
                    .running_step(&lesson, &step)
                    .and_then(|(s, st)| {
                        let n = body_conditions(s);
                        st.report.as_ref().map(|r| r.conditions.iter().skip(r.conditions.len().saturating_sub(n)).map(|c| c.measured).collect())
                    })
                    .unwrap_or_default();
                GameEvent::ExperimentFinished { lesson, step, passed, measured }
            }
            LessonSignal::StepDone { lesson, step, kind } => GameEvent::StepDone { lesson, step, kind: step_kind(kind) },
            LessonSignal::LessonCompleted { lesson, stats } => GameEvent::LessonCompleted { lesson, steps_available: stats.steps_available },
            LessonSignal::QuizAnswered { lesson, index, correct } => GameEvent::QuizAnswered { lesson, index, correct },
            LessonSignal::LessonLeft { lesson, completed } => GameEvent::LessonLeft { lesson, completed },
        }
    }

    /// Drain the tutorial's two queues (TU4) into the game. Called once per frame after the panels, and by
    /// tests after `crate::tutorial::tick`.
    pub fn game_forward_tutorial(&mut self) {
        // The game runs its own `LessonWatcher`, so the tutorial's signal queue stays for other readers.
        let now = self.now_s;
        let sigs = self.game.watcher.observe(self.lesson.as_ref(), now);
        for s in sigs {
            let ev = self.game_signal_event(s);
            self.game_emit(ev);
        }
        // `TutorialOut` is read without draining (other readers may `take_tutorial_out`); the game drains
        // only before the tutorial's own cap would drop entries.
        let len = self.tutorial.out.len();
        if len < self.game.out_seen {
            self.game.out_seen = 0;
        }
        let new: Vec<TutorialOut> = self.tutorial.out[self.game.out_seen..].to_vec();
        self.game.out_seen = len;
        if len >= 200 {
            self.tutorial.out.clear();
            self.game.out_seen = 0;
        }
        for o in new {
            match translate(o) {
                Ok(ev) => self.game_emit(ev),
                Err((id, from)) => {
                    // `LessonOpened` only says where the next `LessonStarted` came from.
                    if self.lesson.as_ref().is_some_and(|r| r.lesson.id == id || crate::tutorial::data::short_id(&r.lesson.id) == id) {
                        continue;
                    }
                    if self.game.core.campaign.node(&id).is_some_and(|(_, n)| n.kind == crate::game::data::NodeKind::Boss) {
                        self.game.outs.push(GameOut::OpenLesson { id, step: None, from });
                    } else {
                        self.game.pending_launch = Some(from);
                    }
                }
            }
        }
    }

    /// Lessons and tutorial facts for the campaign: learn's and game lessons from `app.lessons`, plus the
    /// tutorial's playable (gated) copies. Rebuilt when the set of tutorial lessons changes.
    pub fn game_refresh_lessons(&mut self) {
        let mut lessons: Vec<bionet_lesson::Lesson> = self.lessons.iter().filter(|e| !e.dir.starts_with("tutorial/")).filter_map(|e| e.lesson.as_ref().ok().cloned()).collect();
        lessons.extend(self.tutorial.gated.values().filter_map(|g| g.lesson.clone()));
        let info = manifest_infos(self);
        self.game.tutorial_lessons = self.tutorial.gated.len();
        self.game.core.set_lessons(lessons, &|id| info.get(id).cloned());
    }
}

fn body_conditions(s: &bionet_lesson::Step) -> usize {
    match &s.body {
        bionet_lesson::StepBody::Manipulation { conditions, .. } | bionet_lesson::StepBody::Challenge { conditions, .. } | bionet_lesson::StepBody::Checkpoint { conditions, .. } => conditions.len(),
        _ => 0,
    }
}

/// Tutorial manifest facts by full lesson id (title, pages, minutes, prerequisites from meta.json).
pub fn manifest_infos(app: &BioNetApp) -> BTreeMap<String, LessonInfo> {
    let d = &app.tutorial.data;
    d.manifest
        .lessons()
        .map(|(_, l)| {
            let full = crate::tutorial::data::full_id(&l.id);
            let pages = {
                let a = l.pages.iter().map(|p| p[0]).min();
                let b = l.pages.iter().map(|p| p[1]).max();
                a.zip(b)
            };
            let prerequisites = d.meta(&l.id).map(|m| m.prerequisites.iter().map(|p| crate::tutorial::data::full_id(crate::tutorial::data::short_id(p))).collect()).unwrap_or_default();
            (full, LessonInfo { title: l.title.clone(), prerequisites, pages, steps: 0, minutes: l.minutes, learning_goals: vec![] })
        })
        .collect()
}

/// Kept for code that has no app at hand (fixtures): no tutorial facts.
pub fn manifest_info(_id: &str) -> Option<LessonInfo> {
    None
}

/// Tutorial section 10.8 through L-tutorial-ui for tutorial lessons; other lessons are available unless
/// they need Julia on the practice engine; unknown ids are "coming soon".
pub fn lesson_availability(app: &BioNetApp, id: &str) -> Availability {
    if crate::tutorial::manifest(app).lesson(crate::tutorial::data::short_id(id)).is_some() {
        return match crate::tutorial::lesson_availability(app, id) {
            crate::tutorial::avail::Availability::Available => Availability::Available,
            crate::tutorial::avail::Availability::NeedsJulia => Availability::NeedsJulia,
            crate::tutorial::avail::Availability::ComingSoon => Availability::ComingSoon,
        };
    }
    match app.lessons.iter().find_map(|e| e.lesson.as_ref().ok().filter(|l| l.id == id)) {
        None => Availability::ComingSoon,
        Some(l) if l.engine == bionet_lesson::Engine::Julia && matches!(app.content_engine(), Some("bionet-ref") | Some("mock")) => Availability::NeedsJulia,
        Some(_) => Availability::Available,
    }
}

/// True when `id` is a lesson of the tutorial manifest (it opens through `tutorial::open_lesson`).
pub fn is_tutorial_lesson(app: &BioNetApp, id: &str) -> bool {
    crate::tutorial::manifest(app).lesson(crate::tutorial::data::short_id(id)).is_some()
}

/// Tutorial lessons open through `tutorial::open_lesson` (the Reference scrolls along). False = not a
/// tutorial lesson; the caller starts it with the learn runner.
pub fn open_tutorial_lesson(app: &mut BioNetApp, id: &str, step: Option<usize>) -> bool {
    if !is_tutorial_lesson(app, id) {
        return false;
    }
    crate::tutorial::open_lesson(app, id, step);
    true
}

pub fn open_reference(app: &mut BioNetApp, lesson: &str, anchor: Option<&str>, page: Option<u32>) {
    crate::tutorial::open_reference(app, lesson, anchor, page);
}

pub fn open_figure(app: &mut BioNetApp, figure: &str) {
    crate::tutorial::open_figure(app, figure);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_all() {
        assert_eq!(translate(TutorialOut::GlossaryOpened { term: "x".into() }), Ok(GameEvent::GlossaryOpened { term: "x".into() }));
        assert_eq!(translate(TutorialOut::OpenGameLevel("b".into())), Err(("b".to_string(), LaunchFrom::CourseList)));
        assert_eq!(translate(TutorialOut::LessonOpened { lesson: "l".into(), from_map: true }), Err(("l".to_string(), LaunchFrom::Map)));
        assert_eq!(step_kind("challenge"), StepKind::Challenge);
    }
}
