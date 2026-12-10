//! Attempts, stars, XP and ranks (sections 4 and 5). Pure.
use crate::data::{BonusRule, BonusSpec, Defaults, Medal, MasterExtra, NodeKind, NodeSpec, Rank, XpTable};
use crate::events::{GameEvent, LaunchFrom};
use crate::level::{LevelShape, PredShape, StepKind};
use crate::profile::{BestRecord, GameProfile};
use bionet_lesson::Test;
use std::collections::{BTreeMap, BTreeSet};

/// Events of one attempt, from `LessonStarted` until the lesson is left (section 14.4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AttemptLog {
    pub lesson: String,
    pub from: LaunchFrom,
    pub started_s: f64,
    /// Prediction step -> verdict of the locked answer (None = locked, verdict not known yet).
    pub preds: BTreeMap<String, Option<bool>>,
    /// Hints opened per step (max index + 1).
    pub hints: BTreeMap<String, usize>,
    /// Steps where "Show me the answer" was used.
    pub answers_shown: BTreeMap<String, StepKind>,
    /// Finished non-demo runs per step.
    pub runs: BTreeMap<String, u32>,
    /// Runs needed for the first pass, per step.
    pub runs_to_pass: BTreeMap<String, u32>,
    /// Measured condition values of the first passing run, per step.
    pub measured: BTreeMap<String, Vec<Option<f64>>>,
    pub done: BTreeSet<String>,
    /// Quick-check question -> first click right.
    pub quiz_first: BTreeMap<usize, bool>,
    /// (wall time, available steps) at `LessonCompleted`.
    pub completed: Option<(f64, Vec<String>)>,
    /// No earlier completion of this level (set by the session at `LessonStarted`).
    pub first_completion: bool,
}

impl AttemptLog {
    pub fn new(lesson: &str, from: LaunchFrom, now_s: f64) -> AttemptLog {
        AttemptLog { lesson: lesson.into(), from, started_s: now_s, ..Default::default() }
    }

    /// Record a lesson-scoped event of this lesson. Returns false for events of other lessons.
    pub fn ingest(&mut self, ev: &GameEvent, now_s: f64) -> bool {
        if ev.lesson() != Some(self.lesson.as_str()) {
            return false;
        }
        match ev {
            GameEvent::PredictionLocked { step, verdict, .. } => {
                let e = self.preds.entry(step.clone()).or_insert(None);
                if verdict.is_some() {
                    *e = *verdict;
                }
            }
            GameEvent::PredictionGraded { step, correct, .. } => {
                self.preds.insert(step.clone(), Some(*correct));
            }
            GameEvent::HintShown { step, index, .. } => {
                let e = self.hints.entry(step.clone()).or_default();
                *e = (*e).max(index + 1);
            }
            GameEvent::AnswerShown { step, kind, .. } => {
                self.answers_shown.insert(step.clone(), *kind);
            }
            GameEvent::ExperimentFinished { step, passed, measured, .. } => {
                let n = self.runs.entry(step.clone()).or_default();
                *n += 1;
                if *passed && !self.runs_to_pass.contains_key(step) {
                    self.runs_to_pass.insert(step.clone(), *n);
                    self.measured.insert(step.clone(), measured.clone());
                }
            }
            GameEvent::StepDone { step, .. } => {
                self.done.insert(step.clone());
            }
            GameEvent::LessonCompleted { steps_available, .. } => {
                if self.completed.is_none() {
                    self.completed = Some((now_s, steps_available.clone()));
                }
            }
            GameEvent::QuizAnswered { index, correct, .. } => {
                self.quiz_first.entry(*index).or_insert(*correct);
            }
            _ => {}
        }
        true
    }

    pub fn hints_used(&self) -> u32 {
        self.hints.values().sum::<usize>() as u32
    }

    /// Prediction steps answered wrong in this attempt.
    pub fn wrong_preds(&self) -> Vec<&str> {
        self.preds.iter().filter(|(_, v)| **v == Some(false)).map(|(k, _)| k.as_str()).collect()
    }
}

/// What one attempt achieved (section 4.1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelAttempt {
    pub completed: bool,
    pub preds_total: u32,
    pub preds_right: u32,
    pub challenges_total: u32,
    pub challenges_unaided: u32,
    pub manip_answer_shown: u32,
    pub answers_shown: u32,
    pub hints_used: u32,
    pub runs: BTreeMap<String, u32>,
    pub runs_to_pass: BTreeMap<String, u32>,
    pub runs_total: u32,
    pub quiz_first_try: BTreeMap<usize, bool>,
    /// Bonus objectives met: (id, medal).
    pub bonus: Vec<(String, Medal)>,
    pub seconds: f64,
}

impl LevelAttempt {
    pub fn record(&self, stars: Stars) -> BestRecord {
        BestRecord {
            finished: stars.finished,
            scientist: stars.scientist,
            master: stars.master,
            hints_used: self.hints_used,
            answers_shown: self.answers_shown,
            preds_right: self.preds_right,
            preds_total: self.preds_total,
            runs_total: self.runs_total,
            seconds: self.seconds,
        }
    }
    pub fn clean(&self) -> bool {
        self.completed && self.hints_used == 0 && self.answers_shown == 0
    }
}

/// Steps that count: those reported available at completion (steps hidden by `requires` do not count,
/// T-D5), else every step.
fn available<'a>(log: &'a AttemptLog, shape: &'a LevelShape) -> Vec<&'a crate::level::StepShape> {
    match &log.completed {
        Some((_, ids)) if !ids.is_empty() => shape.steps.iter().filter(|s| ids.contains(&s.id)).collect(),
        _ => shape.steps.iter().collect(),
    }
}

pub fn attempt_from_log(log: &AttemptLog, shape: &LevelShape, bonus: &[BonusSpec]) -> LevelAttempt {
    let steps = available(log, shape);
    let preds: Vec<_> = steps.iter().filter(|s| s.kind == StepKind::Prediction).collect();
    let challenges: Vec<_> = steps.iter().filter(|s| s.kind == StepKind::Challenge).collect();
    let mut a = LevelAttempt {
        completed: log.completed.is_some(),
        preds_total: preds.len() as u32,
        preds_right: preds.iter().filter(|s| log.preds.get(&s.id) == Some(&Some(true))).count() as u32,
        challenges_total: challenges.len() as u32,
        challenges_unaided: challenges
            .iter()
            .filter(|s| (log.runs_to_pass.contains_key(&s.id) || log.done.contains(&s.id)) && !log.answers_shown.contains_key(&s.id))
            .count() as u32,
        manip_answer_shown: log.answers_shown.values().filter(|k| **k == StepKind::Manipulation).count() as u32,
        answers_shown: log.answers_shown.len() as u32,
        hints_used: log.hints_used(),
        runs: log.runs.clone(),
        runs_to_pass: log.runs_to_pass.clone(),
        runs_total: log.runs.values().sum(),
        quiz_first_try: log.quiz_first.clone(),
        bonus: vec![],
        seconds: log.completed.as_ref().map_or(0.0, |(t, _)| (t - log.started_s).max(0.0)),
    };
    a.bonus = bonus.iter().filter(|b| bonus_met(b, &a, log, shape)).map(|b| (b.id.clone(), b.medal)).collect();
    a
}

/// Scale a test's tolerance by `f` (< 1 = tighter). Tests without a tolerance are kept as they are.
pub fn tighten(t: &Test, f: f64) -> Test {
    match t {
        Test::Approx { value, tol } => Test::Approx { value: *value, tol: tol * f },
        Test::Between { lo, hi } => {
            let mid = 0.5 * (lo + hi);
            let half = 0.5 * (hi - lo) * f;
            Test::Between { lo: mid - half, hi: mid + half }
        }
        other => other.clone(),
    }
}

fn bonus_met(b: &BonusSpec, a: &LevelAttempt, log: &AttemptLog, shape: &LevelShape) -> bool {
    if !a.completed {
        return false;
    }
    match b.rule() {
        Err(_) => false,
        Ok(BonusRule::MaxRuns { step, n }) => a.runs_to_pass.get(&step).is_some_and(|r| *r <= n),
        Ok(BonusRule::MaxTotalRuns { n }) => a.runs_total <= n,
        Ok(BonusRule::NoHints) => a.hints_used == 0 && a.answers_shown == 0,
        Ok(BonusRule::PredictAll) => a.preds_right == a.preds_total,
        // first try = the predictions of this attempt were right and this is the level's first completion
        Ok(BonusRule::FirstTryAll) => a.preds_right == a.preds_total && log.first_completion,
        Ok(BonusRule::Tight { step, condition, tol_factor }) => {
            let Some(test) = shape.step(&step).and_then(|s| s.tests.get(condition)) else { return false };
            let Some(x) = log.measured.get(&step).and_then(|m| m.get(condition)).copied() else { return false };
            tighten(test, tol_factor).eval(x)
        }
    }
}

/// Star rules of a level, resolved from its node and the campaign defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct StarMeta {
    pub scientist_ratio: f64,
    pub hint_allowance: u32,
    pub master_extra: Vec<MasterExtra>,
}

impl StarMeta {
    pub fn resolve(node: Option<&NodeSpec>, d: &Defaults) -> StarMeta {
        let boss = node.is_some_and(|n| n.kind == NodeKind::Boss);
        let s = node.and_then(|n| n.stars.as_ref());
        StarMeta {
            scientist_ratio: s.and_then(|s| s.scientist_ratio).unwrap_or(d.scientist_ratio),
            hint_allowance: s.and_then(|s| s.hint_allowance).unwrap_or(if boss { d.boss_hint_allowance } else { d.hint_allowance }) as u32,
            master_extra: s.map(|s| s.master_extra.clone()).unwrap_or_default(),
        }
    }

    /// Predictions needed for the Scientist star out of `total`.
    pub fn preds_needed(&self, total: u32) -> u32 {
        ((self.scientist_ratio * total as f64) - 1e-9).ceil().max(0.0) as u32
    }
}

impl Default for StarMeta {
    fn default() -> Self {
        StarMeta::resolve(None, &Defaults::default())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stars {
    pub finished: bool,
    pub scientist: bool,
    pub master: bool,
}

impl Stars {
    pub fn count(&self) -> u8 {
        self.finished as u8 + self.scientist as u8 + self.master as u8
    }
}

fn extra_holds(m: &MasterExtra, a: &LevelAttempt) -> bool {
    match m {
        MasterExtra::MaxRuns { step, n } => a.runs_to_pass.get(step).is_some_and(|r| r <= n),
        MasterExtra::MaxTotalRuns { n } => a.runs_total <= *n,
        MasterExtra::Bonus { id } => a.bonus.iter().any(|(b, _)| b == id),
    }
}

/// Section 4.2, exactly.
pub fn stars(a: &LevelAttempt, meta: &StarMeta) -> Stars {
    let finished = a.completed;
    let ratio = if a.preds_total > 0 { a.preds_right as f64 / a.preds_total as f64 } else { 1.0 };
    let scientist = finished && ratio >= meta.scientist_ratio - 1e-12;
    let master = scientist
        && a.challenges_unaided == a.challenges_total
        && a.manip_answer_shown == 0
        && a.hints_used <= meta.hint_allowance
        && meta.master_extra.iter().all(|c| extra_holds(c, a));
    Stars { finished, scientist, master }
}

/// Stars the running attempt can still earn ("This try can still earn {n} stars").
pub fn still_reachable(log: &AttemptLog, shape: &LevelShape, meta: &StarMeta) -> Stars {
    let steps = available(log, shape);
    let preds: Vec<_> = steps.iter().filter(|s| s.kind == StepKind::Prediction).collect();
    let total = preds.len() as u32;
    let wrong = preds.iter().filter(|s| log.preds.get(&s.id) == Some(&Some(false))).count() as u32;
    let scientist = total == 0 || (total - wrong) as f64 / total as f64 >= meta.scientist_ratio - 1e-12;
    let challenge_shown = log.answers_shown.values().any(|k| matches!(k, StepKind::Challenge | StepKind::Manipulation));
    let runs_total: u32 = log.runs.values().sum();
    let extras_ok = meta.master_extra.iter().all(|m| match m {
        MasterExtra::MaxRuns { step, n } => match log.runs_to_pass.get(step) {
            Some(r) => r <= n,
            None => log.runs.get(step).copied().unwrap_or(0) < *n,
        },
        MasterExtra::MaxTotalRuns { n } => runs_total <= *n,
        MasterExtra::Bonus { .. } => true,
    });
    let master = scientist && !challenge_shown && log.hints_used() <= meta.hint_allowance && extras_ok;
    Stars { finished: true, scientist, master }
}

/// Correct-answer predicate of a numeric or choice prediction (the runner's verdict rule).
pub fn prediction_right(p: &PredShape, choice: Option<usize>, numeric: Option<f64>) -> Option<bool> {
    match (p, choice, numeric) {
        (PredShape::Choice { correct, .. }, Some(c), _) => Some(c == *correct),
        (PredShape::Numeric { value, tol }, _, Some(x)) => Some((x - value).abs() <= *tol),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// XP and ranks
// ---------------------------------------------------------------------------------------------

/// What `xp` needs besides the profile.
pub struct XpCtx<'a> {
    pub table: &'a XpTable,
    pub boss_ids: &'a BTreeSet<String>,
    /// XP of a badge id (0 if unknown).
    pub badge_xp: &'a dyn Fn(&str) -> u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XpBreakdown {
    pub stars: u32,
    pub predictions: u32,
    pub quiz: u32,
    pub bosses: u32,
    pub minigames: u32,
    pub review: u32,
    pub daily: u32,
    pub medals: u32,
    pub codex: u32,
    pub badges: u32,
}

impl XpBreakdown {
    pub fn total(&self) -> u32 {
        self.stars + self.predictions + self.quiz + self.bosses + self.minigames + self.review + self.daily + self.medals + self.codex + self.badges
    }
}

/// XP, derived from best results and first-time events (G-D5). Repeating something never adds XP.
pub fn xp_breakdown(p: &GameProfile, cx: &XpCtx) -> XpBreakdown {
    let t = cx.table;
    let stars: u32 = p.levels.values().map(|r| r.best_stars as u32).sum();
    let bosses = p.levels.iter().filter(|(id, r)| r.done() && cx.boss_ids.contains(*id)).count() as u32;
    let minigames: u32 = p.minigames.values().filter(|m| m.solved).map(|m| if m.first_try { t.mg_first } else { t.mg_later }).sum();
    let review: u32 = p.review_log.values().map(|d| d.right.min(t.review_daily_cap) * t.review).sum();
    let daily = p.daily.values().filter(|d| d.done).count() as u32 * t.daily_experiment;
    let medals: u32 = p
        .levels
        .values()
        .flat_map(|r| r.medals.values().chain(r.trial_medals.values()))
        .map(|m| t.medal.of(*m))
        .sum();
    let figures = p.codex.figures.values().filter(|f| f.state == crate::profile::FigureState::Reproduced).count() as u32;
    let codex = figures * t.figure + p.codex.equations.len() as u32 * t.equation + p.codex.glossary.len() as u32 * t.glossary;
    let badges: u32 = p.badges.keys().map(|b| (cx.badge_xp)(b)).sum();
    XpBreakdown {
        stars: stars * t.star,
        predictions: p.first_preds.values().filter(|v| **v).count() as u32 * t.prediction,
        quiz: p.first_quiz.values().filter(|v| **v).count() as u32 * t.quiz,
        bosses: bosses * t.boss,
        minigames,
        review,
        daily,
        medals,
        codex,
        badges,
    }
}

pub fn xp(p: &GameProfile, cx: &XpCtx) -> u32 {
    xp_breakdown(p, cx).total()
}

/// Index of the highest rank whose threshold is reached.
pub fn rank_of(xp: u32, ranks: &[Rank]) -> usize {
    ranks.iter().rposition(|r| xp >= r.xp).unwrap_or(0)
}

/// XP still needed for the next rank (None at the top).
pub fn xp_to_next(xp: u32, ranks: &[Rank]) -> Option<(usize, u32)> {
    let i = rank_of(xp, ranks);
    ranks.get(i + 1).map(|r| (i + 1, r.xp.saturating_sub(xp)))
}

/// 0..=1 progress inside the current rank band.
pub fn rank_progress(xp: u32, ranks: &[Rank]) -> f32 {
    let i = rank_of(xp, ranks);
    match (ranks.get(i), ranks.get(i + 1)) {
        (Some(a), Some(b)) if b.xp > a.xp => ((xp - a.xp) as f32 / (b.xp - a.xp) as f32).clamp(0.0, 1.0),
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::StepShape;
    use crate::profile::{LevelRecord, MiniGameRecord, ReviewDay};

    fn step(id: &str, kind: StepKind) -> StepShape {
        StepShape {
            id: id.into(),
            kind,
            hints: if kind == StepKind::Challenge { 3 } else { 0 },
            has_answer: kind.needs_run(),
            pred: (kind == StepKind::Prediction).then_some(PredShape::Choice { options: 3, correct: 0 }),
            tests: if kind.needs_run() { vec![Test::Approx { value: 40.0, tol: 2.0 }] } else { vec![] },
        }
    }

    fn shape() -> LevelShape {
        LevelShape {
            id: "L".into(),
            title: "L".into(),
            steps: vec![
                step("n", StepKind::Narrative),
                step("p1", StepKind::Prediction),
                step("p2", StepKind::Prediction),
                step("p3", StepKind::Prediction),
                step("m", StepKind::Manipulation),
                step("c", StepKind::Challenge),
                step("hidden_p", StepKind::Prediction),
            ],
            quiz_len: 2,
            learning_goals: vec![],
            recap: vec![],
            pages: None,
            julia: false,
        }
    }

    fn ev_pred(step: &str, ok: bool) -> GameEvent {
        GameEvent::PredictionLocked { lesson: "L".into(), step: step.into(), verdict: Some(ok) }
    }
    fn ev_run(step: &str, passed: bool, x: f64) -> GameEvent {
        GameEvent::ExperimentFinished { lesson: "L".into(), step: step.into(), passed, measured: vec![Some(x)] }
    }
    fn complete() -> GameEvent {
        GameEvent::LessonCompleted { lesson: "L".into(), steps_available: ["n", "p1", "p2", "p3", "m", "c"].iter().map(|s| s.to_string()).collect() }
    }

    fn perfect_log() -> AttemptLog {
        let mut log = AttemptLog::new("L", LaunchFrom::Map, 0.0);
        for e in [ev_pred("p1", true), ev_pred("p2", true), ev_pred("p3", true), ev_run("m", true, 40.0), ev_run("c", true, 40.0), complete()] {
            log.ingest(&e, 100.0);
        }
        log
    }

    #[test]
    fn perfect_attempt_three_stars_hidden_steps_ignored() {
        let a = attempt_from_log(&perfect_log(), &shape(), &[]);
        assert_eq!(a.preds_total, 3, "hidden prediction not counted");
        assert_eq!(a.seconds, 100.0);
        assert_eq!(stars(&a, &StarMeta::default()).count(), 3);
    }

    #[test]
    fn not_completed_zero_stars() {
        let mut log = perfect_log();
        log.completed = None;
        assert_eq!(stars(&attempt_from_log(&log, &shape(), &[]), &StarMeta::default()).count(), 0);
    }

    #[test]
    fn scientist_ratio_and_no_predictions() {
        let mut log = perfect_log();
        log.preds.insert("p3".into(), Some(false));
        let s = stars(&attempt_from_log(&log, &shape(), &[]), &StarMeta::default());
        assert!(s.scientist, "2 of 3 >= 0.6");
        log.preds.insert("p2".into(), Some(false));
        let s = stars(&attempt_from_log(&log, &shape(), &[]), &StarMeta::default());
        assert_eq!((s.finished, s.scientist, s.master), (true, false, false));
        // a level without predictions: ratio 1
        let mut sh = shape();
        sh.steps.retain(|s| s.kind != StepKind::Prediction);
        let a = attempt_from_log(&log, &sh, &[]);
        assert_eq!(a.preds_total, 0);
        assert_eq!(stars(&a, &StarMeta::default()).count(), 3);
        assert_eq!(StarMeta::default().preds_needed(5), 3);
        assert_eq!(StarMeta::default().preds_needed(3), 2);
    }

    #[test]
    fn master_conditions() {
        let meta = StarMeta::default();
        // one hint is free, two are not
        let mut log = perfect_log();
        log.ingest(&GameEvent::HintShown { lesson: "L".into(), step: "c".into(), index: 0 }, 1.0);
        assert!(stars(&attempt_from_log(&log, &shape(), &[]), &meta).master);
        log.ingest(&GameEvent::HintShown { lesson: "L".into(), step: "c".into(), index: 1 }, 1.0);
        assert!(!stars(&attempt_from_log(&log, &shape(), &[]), &meta).master);
        // answer shown on the challenge -> not unaided
        let mut log = perfect_log();
        log.answers_shown.insert("c".into(), StepKind::Challenge);
        let a = attempt_from_log(&log, &shape(), &[]);
        assert_eq!(a.challenges_unaided, 0);
        assert!(!stars(&a, &meta).master);
        // answer shown on a manipulation
        let mut log = perfect_log();
        log.answers_shown.insert("m".into(), StepKind::Manipulation);
        assert!(!stars(&attempt_from_log(&log, &shape(), &[]), &meta).master);
    }

    #[test]
    fn master_extra_kinds() {
        let mut log = AttemptLog::new("L", LaunchFrom::Map, 0.0);
        for e in [ev_pred("p1", true), ev_pred("p2", true), ev_pred("p3", true), ev_run("m", true, 40.0), ev_run("c", false, 30.0), ev_run("c", false, 31.0), ev_run("c", true, 40.5), complete()] {
            log.ingest(&e, 10.0);
        }
        let bonus = vec![BonusSpec {
            id: "tight".into(),
            kind: crate::data::BonusKind::Tight,
            step: Some("c".into()),
            n: None,
            condition: Some(0),
            tol_factor: Some(0.5),
            medal: Medal::Gold,
        text: "x".into(),
        }];
        let a = attempt_from_log(&log, &shape(), &bonus);
        assert_eq!(a.runs_to_pass["c"], 3);
        assert_eq!(a.runs_total, 4);
        assert_eq!(a.bonus, vec![("tight".to_string(), Medal::Gold)], "40.5 within 40 +/- 1");
        let m = |x: MasterExtra| StarMeta { master_extra: vec![x], ..StarMeta::default() };
        assert!(stars(&a, &m(MasterExtra::MaxRuns { step: "c".into(), n: 3 })).master);
        assert!(!stars(&a, &m(MasterExtra::MaxRuns { step: "c".into(), n: 2 })).master);
        assert!(stars(&a, &m(MasterExtra::MaxTotalRuns { n: 4 })).master);
        assert!(!stars(&a, &m(MasterExtra::MaxTotalRuns { n: 3 })).master);
        assert!(stars(&a, &m(MasterExtra::Bonus { id: "tight".into() })).master);
        assert!(!stars(&a, &m(MasterExtra::Bonus { id: "other".into() })).master);
    }

    #[test]
    fn bonus_kinds() {
        let log = perfect_log();
        let mk = |kind, step: Option<&str>, n: Option<u32>| BonusSpec {
            id: format!("{kind:?}"),
            kind,
            step: step.map(|s| s.into()),
            n,
            condition: None,
            tol_factor: None,
            medal: Medal::Bronze,
            text: "t".into(),
        };
        use crate::data::BonusKind::*;
        let specs = vec![mk(MaxRuns, Some("c"), Some(1)), mk(MaxTotalRuns, None, Some(1)), mk(NoHints, None, None), mk(PredictAll, None, None)];
        let a = attempt_from_log(&log, &shape(), &specs);
        let ids: Vec<&str> = a.bonus.iter().map(|(i, _)| i.as_str()).collect();
        assert_eq!(ids, vec!["MaxRuns", "NoHints", "PredictAll"]);
    }

    #[test]
    fn tighten_tests() {
        assert_eq!(tighten(&Test::Approx { value: 10.0, tol: 2.0 }, 0.5), Test::Approx { value: 10.0, tol: 1.0 });
        assert_eq!(tighten(&Test::Between { lo: 5.0, hi: 15.0 }, 0.5), Test::Between { lo: 7.5, hi: 12.5 });
        assert_eq!(tighten(&Test::Gt { value: 1.0 }, 0.5), Test::Gt { value: 1.0 });
    }

    #[test]
    fn best_record_ties() {
        let a = BestRecord { finished: true, scientist: true, master: false, hints_used: 2, runs_total: 5, ..Default::default() };
        let b = BestRecord { hints_used: 1, ..a.clone() };
        let c = BestRecord { runs_total: 4, ..a.clone() };
        let d = BestRecord { master: true, hints_used: 9, ..a.clone() };
        assert!(b.better_than(&a));
        assert!(c.better_than(&a));
        assert!(d.better_than(&b));
        assert!(!a.better_than(&a));
    }

    #[test]
    fn still_reachable_live() {
        let meta = StarMeta::default();
        let sh = shape();
        let mut log = AttemptLog::new("L", LaunchFrom::Map, 0.0);
        assert_eq!(still_reachable(&log, &sh, &meta).count(), 3);
        log.ingest(&ev_pred("p1", false), 0.0);
        assert_eq!(still_reachable(&log, &sh, &meta).count(), 3, "3 of 4 still possible");
        log.ingest(&ev_pred("p2", false), 0.0);
        assert_eq!(still_reachable(&log, &sh, &meta).count(), 1);
        let mut log = AttemptLog::new("L", LaunchFrom::Map, 0.0);
        log.ingest(&GameEvent::AnswerShown { lesson: "L".into(), step: "c".into(), kind: StepKind::Challenge }, 0.0);
        assert_eq!(still_reachable(&log, &sh, &meta).count(), 2);
    }

    #[test]
    fn ingest_ignores_other_lessons_and_first_quiz_click_decides() {
        let mut log = AttemptLog::new("L", LaunchFrom::Map, 0.0);
        assert!(!log.ingest(&GameEvent::HintShown { lesson: "X".into(), step: "c".into(), index: 0 }, 0.0));
        log.ingest(&GameEvent::QuizAnswered { lesson: "L".into(), index: 0, correct: false }, 0.0);
        log.ingest(&GameEvent::QuizAnswered { lesson: "L".into(), index: 0, correct: true }, 0.0);
        assert!(!log.quiz_first[&0]);
        // locked without verdict, graded later
        log.ingest(&GameEvent::PredictionLocked { lesson: "L".into(), step: "p1".into(), verdict: None }, 0.0);
        assert_eq!(log.preds["p1"], None);
        log.ingest(&GameEvent::PredictionGraded { lesson: "L".into(), step: "p1".into(), correct: true, guess: None, answer: None, tol: None }, 0.0);
        assert_eq!(log.preds["p1"], Some(true));
    }

    fn ctx_xp(p: &GameProfile, bosses: &[&str]) -> XpBreakdown {
        let boss_ids: BTreeSet<String> = bosses.iter().map(|s| s.to_string()).collect();
        let t = XpTable::default();
        let f = |b: &str| if b == "first_level" { 25 } else { 0 };
        xp_breakdown(p, &XpCtx { table: &t, boss_ids: &boss_ids, badge_xp: &f })
    }

    #[test]
    fn xp_each_source_once() {
        let mut p = GameProfile::default();
        p.levels.insert("a".into(), LevelRecord { best_stars: 3, medals: [("x".to_string(), Medal::Gold)].into(), trial_medals: [("s".to_string(), Medal::Bronze)].into(), ..Default::default() });
        p.levels.insert("boss".into(), LevelRecord { best_stars: 1, ..Default::default() });
        p.first_preds.insert("a/p".into(), true);
        p.first_preds.insert("a/q".into(), false);
        p.first_quiz.insert("a/0".into(), true);
        p.minigames.insert("m1".into(), MiniGameRecord { solved: true, first_try: true, day: 1 });
        p.minigames.insert("m2".into(), MiniGameRecord { solved: true, first_try: false, day: 1 });
        p.minigames.insert("m3".into(), MiniGameRecord { solved: false, first_try: false, day: 1 });
        p.review_log.insert("1".into(), ReviewDay { right: 14, answered: 20 });
        p.review_log.insert("2".into(), ReviewDay { right: 2, answered: 3 });
        p.daily.insert("1".into(), crate::profile::DailyRecord { experiment: None, done: true });
        p.codex.glossary.insert("g".into());
        p.codex.equations.insert("2.1".into());
        p.codex.figures.insert("2.8".into(), crate::profile::FigureRecord { state: crate::profile::FigureState::Reproduced, rmse: None });
        p.codex.figures.insert("2.9".into(), crate::profile::FigureRecord::default());
        p.badges.insert("first_level".into(), Default::default());
        let b = ctx_xp(&p, &["boss"]);
        assert_eq!(b.stars, 80);
        assert_eq!(b.predictions, 10);
        assert_eq!(b.quiz, 10);
        assert_eq!(b.bosses, 50);
        assert_eq!(b.minigames, 15);
        assert_eq!(b.review, 60, "daily cap 10 answers: 10*5 + 2*5");
        assert_eq!(b.daily, 15);
        assert_eq!(b.medals, 25);
        assert_eq!(b.codex, 5 + 2 + 1);
        assert_eq!(b.badges, 25);
        assert_eq!(b.total(), 80 + 10 + 10 + 50 + 15 + 60 + 15 + 25 + 8 + 25);
    }

    #[test]
    fn rank_thresholds() {
        let r = crate::data::default_ranks();
        for (i, rank) in r.iter().enumerate() {
            assert_eq!(rank_of(rank.xp, &r), i);
            if rank.xp > 0 {
                assert_eq!(rank_of(rank.xp - 1, &r), i - 1);
            }
            assert_eq!(rank_of(rank.xp + 1, &r), i);
        }
        assert_eq!(xp_to_next(1130, &r), Some((4, 270)));
        assert_eq!(xp_to_next(9000, &r), None);
        assert!((rank_progress(1100, &r) - 0.5).abs() < 1e-6);
    }
}
