//! What the game needs to know about a lesson: step kinds, predictions, hints, conditions, quiz size.
//! Built from a `bionet_lesson::Lesson` (`LevelShape::from_lesson`) or by hand in tests.
use bionet_lesson::{Answer, Lesson, StepBody, Test};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    Narrative,
    Prediction,
    Manipulation,
    Challenge,
    Checkpoint,
    Reflection,
}

impl StepKind {
    pub fn of(body: &StepBody) -> StepKind {
        match body {
            StepBody::Narrative { .. } => StepKind::Narrative,
            StepBody::Prediction { .. } => StepKind::Prediction,
            StepBody::Manipulation { .. } => StepKind::Manipulation,
            StepBody::Challenge { .. } => StepKind::Challenge,
            StepBody::Checkpoint { .. } => StepKind::Checkpoint,
            StepBody::Reflection { .. } => StepKind::Reflection,
        }
    }
    pub fn needs_run(self) -> bool {
        matches!(self, StepKind::Manipulation | StepKind::Challenge | StepKind::Checkpoint)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PredShape {
    Choice { options: usize, correct: usize },
    Numeric { value: f64, tol: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepShape {
    pub id: String,
    pub kind: StepKind,
    pub hints: usize,
    /// "Show me the answer" exists (solution values, or expect_params of a manipulation).
    pub has_answer: bool,
    pub pred: Option<PredShape>,
    /// Graded tests in report order (body conditions, then extra conditions).
    pub tests: Vec<Test>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LevelShape {
    pub id: String,
    pub title: String,
    pub steps: Vec<StepShape>,
    pub quiz_len: usize,
    pub learning_goals: Vec<String>,
    pub recap: Vec<String>,
    /// Book page range of the lesson, when it cites the book.
    pub pages: Option<(u32, u32)>,
    pub julia: bool,
}

impl LevelShape {
    pub fn from_lesson(l: &Lesson) -> LevelShape {
        let steps = l
            .steps
            .iter()
            .map(|s| {
                let kind = StepKind::of(&s.body);
                let (hints, pred, mut tests) = match &s.body {
                    StepBody::Challenge { hints, conditions, .. } => (hints.len(), None, conditions.iter().map(|c| c.test.clone()).collect()),
                    StepBody::Manipulation { conditions, .. } | StepBody::Checkpoint { conditions, .. } => {
                        (0, None, conditions.iter().map(|c| c.test.clone()).collect())
                    }
                    StepBody::Prediction { answer, .. } => (
                        0,
                        Some(match answer {
                            Answer::Choice { options, correct } => PredShape::Choice { options: options.len(), correct: *correct },
                            Answer::Numeric { value, tol, .. } => PredShape::Numeric { value: *value, tol: *tol },
                        }),
                        Vec::new(),
                    ),
                    _ => (0, None, Vec::new()),
                };
                tests.extend(s.extra_conditions.iter().filter_map(xtest));
                let has_answer = !s.solution.is_empty()
                    || !s.proj_solution.is_empty()
                    || matches!(&s.body, StepBody::Manipulation { expect_params, .. } if !expect_params.is_empty());
                StepShape { id: s.id.clone(), kind, hints, has_answer, pred, tests }
            })
            .collect();
        let pages = l.book.as_ref().and_then(book_pages);
        LevelShape {
            id: l.id.clone(),
            title: l.title.clone(),
            steps,
            quiz_len: l.quiz.len(),
            learning_goals: l.learning_goals.clone(),
            recap: l.recap.clone(),
            pages,
            julia: !matches!(l.engine, bionet_lesson::Engine::Any),
        }
    }

    pub fn step(&self, id: &str) -> Option<&StepShape> {
        self.steps.iter().find(|s| s.id == id)
    }

    pub fn count(&self, kind: StepKind) -> usize {
        self.steps.iter().filter(|s| s.kind == kind).count()
    }
}

fn xtest(_c: &bionet_lesson::XCondition) -> Option<Test> {
    // Extra conditions use their own test vocabulary; `tight` bonus objectives only scale the body's
    // conditions, so extra conditions occupy a slot with no scalable test.
    None
}

fn book_pages(b: &bionet_lesson::BookRef) -> Option<(u32, u32)> {
    Some((*b.pages.iter().min()?, *b.pages.iter().max()?))
}

/// Shapes of the seven learn lessons 00-06 (fixture world, section 16.3).
#[cfg(test)]
pub(crate) fn fixture_lessons() -> Vec<Lesson> {
    [
        include_str!("../../../lessons/00_basics/lesson.json"),
        include_str!("../../../lessons/01_lif/lesson.json"),
        include_str!("../../../lessons/02_synapses/lesson.json"),
        include_str!("../../../lessons/03_noise/lesson.json"),
        include_str!("../../../lessons/04_balance/lesson.json"),
        include_str!("../../../lessons/05_stdp/lesson.json"),
        include_str!("../../../lessons/06_wta/lesson.json"),
    ]
    .iter()
    .map(|s| Lesson::from_json(s).expect("fixture lesson parses"))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_facts_match_plan() {
        // Section 16.3: 18 predictions (14 choice, 4 numeric), 18 quiz questions (01_lif has none),
        // 5 challenge steps (01, 02, 03, 04, 06), hints in the same five lessons.
        let shapes: Vec<LevelShape> = fixture_lessons().iter().map(LevelShape::from_lesson).collect();
        let preds: Vec<&StepShape> = shapes.iter().flat_map(|s| s.steps.iter()).filter(|s| s.kind == StepKind::Prediction).collect();
        assert_eq!(preds.len(), 18);
        assert_eq!(preds.iter().filter(|p| matches!(p.pred, Some(PredShape::Choice { .. }))).count(), 14);
        assert_eq!(shapes.iter().map(|s| s.quiz_len).sum::<usize>(), 18);
        assert_eq!(shapes[1].quiz_len, 0);
        let chal: Vec<usize> = shapes.iter().enumerate().filter(|(_, s)| s.count(StepKind::Challenge) > 0).map(|(i, _)| i).collect();
        assert_eq!(chal, vec![1, 2, 3, 4, 6]);
        assert!(shapes.iter().flat_map(|s| s.steps.iter()).filter(|s| s.kind == StepKind::Challenge).all(|s| s.hints > 0 && s.has_answer));
        assert!(shapes[1].steps.iter().filter(|s| s.kind == StepKind::Manipulation).all(|s| s.has_answer));
    }
}
