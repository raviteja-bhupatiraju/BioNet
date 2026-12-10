//! Game events (section 14.4): the only input of the game layer. The lesson runner, the tutorial panel
//! and the sandbox emit them; `session::Game::emit` consumes them.
use crate::level::StepKind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchFrom {
    Map,
    CourseList,
    #[default]
    LessonPicker,
    DailyExperiment,
    Review,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
    LessonStarted { lesson: String, from: LaunchFrom },
    StepEntered { lesson: String, step: String },
    /// `verdict` is Some when the prediction has no observe queries (graded at lock time).
    PredictionLocked { lesson: String, step: String, verdict: Option<bool> },
    /// After the run of a prediction step with observe queries.
    PredictionGraded { lesson: String, step: String, correct: bool, guess: Option<f64>, answer: Option<f64>, tol: Option<f64> },
    HintShown { lesson: String, step: String, index: usize },
    AnswerShown { lesson: String, step: String, kind: StepKind },
    /// Non-demo runs only. `measured` = the measured value of each graded body condition, in order.
    ExperimentFinished { lesson: String, step: String, passed: bool, measured: Vec<Option<f64>> },
    StepDone { lesson: String, step: String, kind: StepKind },
    /// `steps_available` = step ids not hidden by `requires` (T-D5).
    LessonCompleted { lesson: String, steps_available: Vec<String> },
    /// Every click; the first click per question decides.
    QuizAnswered { lesson: String, index: usize, correct: bool },
    LessonLeft { lesson: String, completed: bool },
    // From L-tutorial-ui's TutorialOut queue (section 15).
    ReferenceOpened { lesson: String, anchor: Option<String> },
    FigureViewed { figure: String },
    FigureReproduced { figure: String, passed: bool, rmse: Option<f64> },
    EquationExplained { eq: String },
    GlossaryOpened { term: String },
    TableOpened { table: String },
    ErratumOpened { page: u32 },
    WidgetAnswered { lesson: String, widget: String, correct: bool },
    // App and sandbox.
    ExampleOpened { id: String },
    NetworkSaved,
    StructuralEdit,
    EngineError { code: String },
    MiniGameSolved { id: String, first_try: bool },
    ReviewAnswered { item: String, correct: bool },
    ReviewSessionEnded { answered: u32 },
    /// The daily experiment step was passed.
    DailyExperimentSolved { lesson: String, step: String },
    /// A Time Trial challenge was passed in `seconds` without hints or answers.
    TimeTrialFinished { lesson: String, step: String, seconds: f64 },
}

impl GameEvent {
    /// Lesson id for lesson-scoped events.
    pub fn lesson(&self) -> Option<&str> {
        use GameEvent::*;
        match self {
            LessonStarted { lesson, .. }
            | StepEntered { lesson, .. }
            | PredictionLocked { lesson, .. }
            | PredictionGraded { lesson, .. }
            | HintShown { lesson, .. }
            | AnswerShown { lesson, .. }
            | ExperimentFinished { lesson, .. }
            | StepDone { lesson, .. }
            | LessonCompleted { lesson, .. }
            | QuizAnswered { lesson, .. }
            | LessonLeft { lesson, .. } => Some(lesson),
            _ => None,
        }
    }
}

/// Closeness of a numeric guess (section 4.3). Only `Bullseye` counts as right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closeness {
    Bullseye,
    Close,
    Far,
}

pub fn closeness(guess: f64, answer: f64, tol: f64) -> Closeness {
    let d = (guess - answer).abs();
    if d <= tol {
        Closeness::Bullseye
    } else if d <= 3.0 * tol {
        Closeness::Close
    } else {
        Closeness::Far
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closeness_bands() {
        assert_eq!(closeness(10.0, 10.5, 0.5), Closeness::Bullseye);
        assert_eq!(closeness(11.4, 10.0, 0.5), Closeness::Close);
        assert_eq!(closeness(11.6, 10.0, 0.5), Closeness::Far);
    }
}
