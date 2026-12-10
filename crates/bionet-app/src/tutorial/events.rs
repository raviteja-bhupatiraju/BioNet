//! Outbound events (docs/plans/game.md §15.2 and §14.4). `TutorialOut` is produced by the tutorial panels;
//! `LessonSignal` is produced by `LessonWatcher`, which observes learn's lesson runner from outside (no hooks inside
//! `lesson/run.rs` are needed; the game lane may later replace the watcher with direct hooks, the enum stays).
use crate::lesson::LessonRun;
use bionet_lesson::{Answer, LearnerAnswer, Outcome, StepBody};

/// Events of the tutorial panels (game §15.2). Figure ids as in figures.json, equation ids as book numbers.
#[derive(Clone, Debug, PartialEq)]
pub enum TutorialOut {
    OpenGameLevel(String),
    ReferenceOpened { lesson: String, anchor: Option<String> },
    FigureViewed { figure: String },
    FigureReproduced { figure: String, passed: bool, rmse: Option<f64> },
    EquationExplained { eq: String },
    GlossaryOpened { term: String },
    TableOpened { table: String },
    ErratumOpened { page: u32 },
    WidgetAnswered { lesson: String, widget: String, correct: bool },
    LessonOpened { lesson: String, from_map: bool },
}

/// Summary of one lesson attempt, sent with `LessonCompleted`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonStats {
    /// Step ids of the playable (filtered) lesson.
    pub steps_available: Vec<String>,
    pub steps_done: usize,
    pub predictions_right: u32,
    pub predictions_total: u32,
    pub hints_used: u32,
    pub answers_shown: u32,
    pub runs: u32,
    pub seconds: f64,
}

/// What happened in the lesson runner (names = game §14.4 `GameEvent`).
#[derive(Clone, Debug, PartialEq)]
pub enum LessonSignal {
    LessonStarted { lesson: String },
    StepEntered { lesson: String, step: String },
    PredictionLocked { lesson: String, step: String, verdict: Option<bool> },
    PredictionGraded { lesson: String, step: String, correct: bool, guess: Option<f64>, answer: Option<f64>, tol: Option<f64> },
    HintShown { lesson: String, step: String, index: usize },
    AnswerShown { lesson: String, step: String },
    ExperimentFinished { lesson: String, step: String, passed: bool },
    StepDone { lesson: String, step: String, kind: &'static str },
    LessonCompleted { lesson: String, stats: LessonStats },
    QuizAnswered { lesson: String, index: usize, correct: bool },
    LessonLeft { lesson: String, completed: bool },
}

#[derive(Clone, Debug, Default)]
struct StepSnap {
    done: bool,
    answered: bool,
    report: Option<Outcome>,
    report_n: usize,
    hints: usize,
    shown: bool,
}

#[derive(Clone, Debug, Default)]
struct Snap {
    lesson: String,
    entry: usize,
    current: usize,
    steps: Vec<StepSnap>,
    completed: bool,
    capturing: bool,
    quiz_answered: Option<usize>,
}

/// Diffs the runner state once per frame.
#[derive(Clone, Debug, Default)]
pub struct LessonWatcher {
    snap: Option<Snap>,
    stats: LessonStats,
    started_s: f64,
    report_counter: Vec<usize>,
}

fn guess_of(a: &LearnerAnswer) -> Option<f64> {
    match a {
        LearnerAnswer::Numeric(x) => Some(*x),
        LearnerAnswer::Choice(k) => Some(*k as f64),
        _ => None,
    }
}

fn answer_of(a: &Answer) -> (Option<f64>, Option<f64>) {
    match a {
        Answer::Numeric { value, tol, .. } => (Some(*value), Some(*tol)),
        Answer::Choice { correct, .. } => (Some(*correct as f64), None),
    }
}

impl LessonWatcher {
    fn take(run: &LessonRun, counters: &mut Vec<usize>) -> Snap {
        counters.resize(run.steps.len(), 0);
        Snap {
            lesson: run.lesson.id.clone(),
            entry: run.entry,
            current: run.current,
            steps: run
                .steps
                .iter()
                .enumerate()
                .map(|(i, s)| StepSnap {
                    done: s.done,
                    answered: s.answer.is_some(),
                    report: s.report.as_ref().map(|r| r.outcome),
                    report_n: counters[i],
                    hints: s.hints_shown,
                    shown: s.answer_shown,
                })
                .collect(),
            completed: run.completed,
            capturing: run.capture.as_ref().is_some_and(|c| !c.from_demo),
            quiz_answered: run.celebrate.as_ref().and_then(|c| c.quiz_feedback.as_ref().map(|_| c.quiz_index)),
        }
    }

    /// Compare with the previous frame and return the signals. `now_s` is the app time.
    pub fn observe(&mut self, run: Option<&LessonRun>, now_s: f64) -> Vec<LessonSignal> {
        let mut out = Vec::new();
        let prev = self.snap.take();
        let Some(run) = run else {
            if let Some(p) = prev {
                out.push(LessonSignal::LessonLeft { lesson: p.lesson, completed: p.completed });
            }
            return out;
        };
        let restarted = prev.as_ref().is_some_and(|p| p.lesson != run.lesson.id || p.entry != run.entry || p.steps.len() != run.steps.len() || (p.steps.iter().any(|s| s.done) && run.steps.iter().all(|s| !s.done) && run.current == 0 && !run.completed));
        let prev = if restarted {
            let p = prev.unwrap();
            out.push(LessonSignal::LessonLeft { lesson: p.lesson, completed: p.completed });
            None
        } else {
            prev
        };
        let id = run.lesson.id.clone();
        // finished experiments: a capture ended and the current step's report is present
        let was_capturing = prev.as_ref().is_some_and(|p| p.capturing);
        let capturing_now = run.capture.as_ref().is_some_and(|c| !c.from_demo);
        if was_capturing && !capturing_now {
            let i = prev.as_ref().map_or(run.current, |p| p.current).min(run.steps.len() - 1);
            if let Some(r) = &run.steps[i].report {
                self.report_counter.resize(run.steps.len(), 0);
                self.report_counter[i] += 1;
                self.stats.runs += 1;
                out.push(LessonSignal::ExperimentFinished { lesson: id.clone(), step: run.lesson.steps[i].id.clone(), passed: r.outcome == Outcome::Passed });
            }
        }
        let now = Self::take(run, &mut self.report_counter);
        let Some(p) = prev else {
            self.stats = LessonStats { steps_available: run.lesson.steps.iter().map(|s| s.id.clone()).collect(), ..Default::default() };
            self.started_s = now_s;
            out.push(LessonSignal::LessonStarted { lesson: id.clone() });
            out.push(LessonSignal::StepEntered { lesson: id.clone(), step: run.lesson.steps[run.current].id.clone() });
            self.snap = Some(now);
            return out;
        };
        if p.current != now.current {
            out.push(LessonSignal::StepEntered { lesson: id.clone(), step: run.lesson.steps[now.current].id.clone() });
        }
        for (i, (a, b)) in p.steps.iter().zip(&now.steps).enumerate() {
            let step = &run.lesson.steps[i];
            let st = &run.steps[i];
            if let StepBody::Prediction { answer, observe, .. } = &step.body {
                if !a.answered && b.answered {
                    let given = st.answer.as_ref();
                    let verdict = given.filter(|_| observe.is_empty()).map(|g| bionet_lesson::grade_answer(answer, g));
                    out.push(LessonSignal::PredictionLocked { lesson: id.clone(), step: step.id.clone(), verdict });
                }
                let graded_now = b.answered && (observe.is_empty() || (b.report.is_some() && b.report_n > a.report_n) || (a.report.is_none() && b.report.is_some()));
                let graded_before = a.answered && (observe.is_empty() || a.report.is_some());
                if graded_now && !graded_before {
                    if let Some(g) = st.answer.as_ref() {
                        let correct = bionet_lesson::grade_answer(answer, g);
                        let (ans, tol) = answer_of(answer);
                        self.stats.predictions_total += 1;
                        self.stats.predictions_right += correct as u32;
                        out.push(LessonSignal::PredictionGraded { lesson: id.clone(), step: step.id.clone(), correct, guess: guess_of(g), answer: ans, tol });
                    }
                }
            }
            if b.hints > a.hints {
                for k in a.hints..b.hints {
                    self.stats.hints_used += 1;
                    out.push(LessonSignal::HintShown { lesson: id.clone(), step: step.id.clone(), index: k });
                }
            }
            if b.shown && !a.shown {
                self.stats.answers_shown += 1;
                out.push(LessonSignal::AnswerShown { lesson: id.clone(), step: step.id.clone() });
            }
            if b.done && !a.done {
                out.push(LessonSignal::StepDone { lesson: id.clone(), step: step.id.clone(), kind: step.body.kind() });
            }
        }
        if now.completed && !p.completed {
            self.stats.steps_done = run.done_count();
            self.stats.seconds = (now_s - self.started_s).max(0.0);
            out.push(LessonSignal::LessonCompleted { lesson: id.clone(), stats: self.stats.clone() });
        }
        if now.quiz_answered.is_some() && now.quiz_answered != p.quiz_answered {
            if let Some(c) = run.celebrate.as_ref() {
                if let Some((correct, _)) = &c.quiz_feedback {
                    out.push(LessonSignal::QuizAnswered { lesson: id.clone(), index: c.quiz_index, correct: *correct });
                }
            }
        }
        self.snap = Some(now);
        out
    }

    pub fn stats(&self) -> &LessonStats {
        &self.stats
    }
}
