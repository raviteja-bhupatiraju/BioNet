//! A simulated learner that emits the events the lesson runner and the celebration emit for one play of a
//! lesson (plan section 16.3). Used by the scripted playthroughs, the app's headless scenes and the
//! checker's "reference learner earns 3 stars" test.
use crate::events::{GameEvent, LaunchFrom};
use crate::session::{Game, Notice};
use bionet_lesson::{Answer, Lesson, StepBody};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct Learner {
    /// Prediction steps answered wrong (lesson id -> step ids); `all_wrong` overrides.
    pub wrong: BTreeMap<String, BTreeSet<String>>,
    pub all_wrong: bool,
    /// Hints opened per (lesson, step); `all_hints` opens every hint.
    pub hints: BTreeMap<(String, String), usize>,
    pub all_hints: bool,
    /// "Show me the answer" on every manipulation and challenge.
    pub show_answer: bool,
    pub quiz_first_wrong: bool,
}

impl Learner {
    pub fn perfect() -> Learner {
        Learner::default()
    }
    pub fn struggling() -> Learner {
        Learner { all_wrong: true, all_hints: true, show_answer: true, quiz_first_wrong: true, ..Default::default() }
    }
    pub fn mixed() -> Learner {
        let mut l = Learner::default();
        l.hints.insert(("bionet.lesson.01_lif".into(), "hit_40hz".into()), 1);
        l.hints.insert(("bionet.lesson.02_synapses".into(), "goalkeeper".into()), 2);
        l.wrong.insert("bionet.lesson.03_noise".into(), ["predict_twin".to_string(), "predict_double".to_string()].into());
        l
    }
    fn is_wrong(&self, lesson: &str, step: &str) -> bool {
        self.all_wrong || self.wrong.get(lesson).is_some_and(|s| s.contains(step))
    }
}

/// Emit the events the UI paths emit for one play of `l` by `who` on day `day`.
pub fn play(g: &mut Game, l: &Lesson, who: &Learner, day: i64) -> Vec<Notice> {
    let mut out = Vec::new();
    let mut t = 0.0;
    let mut e = |g: &mut Game, ev: GameEvent| {
        t += 1.0;
        out.extend(g.emit(ev, t, day));
    };
    let id = l.id.clone();
    e(g, GameEvent::LessonStarted { lesson: id.clone(), from: LaunchFrom::Map });
    for s in &l.steps {
        e(g, GameEvent::StepEntered { lesson: id.clone(), step: s.id.clone() });
        let kind = crate::level::StepKind::of(&s.body);
        let measured = |n: usize| vec![None; n];
        match &s.body {
            StepBody::Prediction { answer, observe, .. } => {
                let right = !who.is_wrong(&id, &s.id);
                // A wrong numeric guess is answer + 10 tol (Far); a wrong choice is the first wrong option.
                if let Answer::Numeric { value, tol, .. } = answer {
                    let guess = if right { *value } else { value + 10.0 * tol };
                    assert_eq!(crate::events::closeness(guess, *value, *tol) == crate::events::Closeness::Bullseye, right);
                }
                if observe.is_empty() {
                    e(g, GameEvent::PredictionLocked { lesson: id.clone(), step: s.id.clone(), verdict: Some(right) });
                } else {
                    e(g, GameEvent::PredictionLocked { lesson: id.clone(), step: s.id.clone(), verdict: None });
                    e(g, GameEvent::ExperimentFinished { lesson: id.clone(), step: s.id.clone(), passed: true, measured: measured(0) });
                    e(g, GameEvent::PredictionGraded { lesson: id.clone(), step: s.id.clone(), correct: right, guess: None, answer: None, tol: None });
                }
            }
            StepBody::Manipulation { conditions, .. } => {
                if who.show_answer {
                    e(g, GameEvent::AnswerShown { lesson: id.clone(), step: s.id.clone(), kind });
                }
                e(g, GameEvent::ExperimentFinished { lesson: id.clone(), step: s.id.clone(), passed: true, measured: measured(conditions.len()) });
            }
            StepBody::Challenge { hints, conditions, .. } => {
                let n = if who.all_hints { hints.len() } else { who.hints.get(&(id.clone(), s.id.clone())).copied().unwrap_or(0) };
                for i in 0..n {
                    e(g, GameEvent::HintShown { lesson: id.clone(), step: s.id.clone(), index: i });
                }
                if who.show_answer {
                    e(g, GameEvent::AnswerShown { lesson: id.clone(), step: s.id.clone(), kind });
                }
                e(g, GameEvent::ExperimentFinished { lesson: id.clone(), step: s.id.clone(), passed: true, measured: measured(conditions.len()) });
            }
            StepBody::Checkpoint { conditions, .. } => {
                e(g, GameEvent::ExperimentFinished { lesson: id.clone(), step: s.id.clone(), passed: true, measured: measured(conditions.len()) });
            }
            _ => {}
        }
        e(g, GameEvent::StepDone { lesson: id.clone(), step: s.id.clone(), kind });
    }
    e(g, GameEvent::LessonCompleted { lesson: id.clone(), steps_available: l.steps.iter().map(|s| s.id.clone()).collect() });
    for (i, _) in l.quiz.iter().enumerate() {
        if who.quiz_first_wrong {
            e(g, GameEvent::QuizAnswered { lesson: id.clone(), index: i, correct: false });
        }
        e(g, GameEvent::QuizAnswered { lesson: id.clone(), index: i, correct: true });
    }
    e(g, GameEvent::LessonLeft { lesson: id, completed: true });
    out
}

