//! A small reference model of the game rules (docs/plans/game.md §4 stars, §5 XP and ranks,
//! §6 badges, §10 review deck and streak). It exists so that the data in `game/**` and the
//! expected numbers of the persona playthrough (§16.3, `fixtures/personas.json`) are checked
//! against the written rules before L-game-app's `game::score` exists; the app's own tests must
//! reach the same numbers from the same fixture.
//!
//! Rule notes (where the plan text is ambiguous the model follows the §16.3 table):
//! - Review: a right answer moves the card to `box = min(box + 1, 4)` and sets
//!   `due = today + INTERVALS[new box]` (so box 0 → box 1 is due in 3 days, as §10.2 entry and
//!   §16.3 "due D+4" say); a wrong answer sets box 0, due tomorrow.
//! - `levels_done` counts every finished lesson node (level, boss or lab).
use crate::data::*;
use bionet_lesson::{Answer, Lesson, StepBody};
use std::collections::{BTreeMap, BTreeSet};

// ---------------------------------------------------------------- lesson facts

#[derive(Clone, Debug, PartialEq)]
pub struct PredFact {
    pub step: String,
    pub choice: bool,
}

/// What the rules need to know about one lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelFacts {
    pub id: String,
    pub preds: Vec<PredFact>,
    pub quiz: usize,
    pub challenges: Vec<String>,
    pub manipulations: Vec<String>,
    /// step id → number of hints the step offers
    pub hints: BTreeMap<String, usize>,
    pub has_misconception: bool,
}

impl LevelFacts {
    pub fn from_lesson(l: &Lesson) -> LevelFacts {
        let mut f = LevelFacts { id: l.id.clone(), preds: vec![], quiz: l.quiz.len(), challenges: vec![], manipulations: vec![], hints: BTreeMap::new(), has_misconception: !l.misconception.statement.trim().is_empty() };
        for s in &l.steps {
            match &s.body {
                StepBody::Prediction { answer, .. } => f.preds.push(PredFact { step: s.id.clone(), choice: matches!(answer, Answer::Choice { .. }) }),
                StepBody::Challenge { hints, .. } => {
                    f.challenges.push(s.id.clone());
                    if !hints.is_empty() {
                        f.hints.insert(s.id.clone(), hints.len());
                    }
                }
                StepBody::Manipulation { .. } => f.manipulations.push(s.id.clone()),
                _ => {}
            }
        }
        f
    }
}

// ---------------------------------------------------------------- attempts and stars (§4)

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Attempt {
    pub lesson: String,
    pub completed: bool,
    /// (step id, right) for every available prediction step, in order.
    pub preds: Vec<(String, bool)>,
    pub challenges_total: u32,
    pub challenges_unaided: u32,
    pub manip_answer_shown: u32,
    pub hints_used: u32,
    /// step id → finished non-demo runs
    pub runs: BTreeMap<String, u32>,
    /// first click right, per quiz question
    pub quiz_first_try: Vec<bool>,
    /// bonus objective ids met
    pub bonus: BTreeSet<String>,
    /// prediction steps with a choice answer (numeric ones enter the deck only with distractors)
    pub choice_preds: BTreeSet<String>,
}

impl Attempt {
    pub fn preds_right(&self) -> u32 {
        self.preds.iter().filter(|(_, r)| *r).count() as u32
    }
    pub fn clean(&self) -> bool {
        self.hints_used == 0 && self.manip_answer_shown == 0 && self.challenges_unaided == self.challenges_total
    }
}

/// Resolved star rules of one level node.
#[derive(Clone, Debug, PartialEq)]
pub struct StarMeta {
    pub scientist_ratio: f64,
    pub hint_allowance: u32,
    pub master_extra: Vec<MasterExtra>,
}

impl StarMeta {
    pub fn resolve(node: &Node, d: &Defaults) -> StarMeta {
        let boss = node.kind == NodeKind::Boss;
        let s = node.stars.clone().unwrap_or_default();
        StarMeta {
            scientist_ratio: s.scientist_ratio.unwrap_or(d.scientist_ratio),
            hint_allowance: s.hint_allowance.unwrap_or(if boss { d.boss_hint_allowance } else { d.hint_allowance }),
            master_extra: s.master_extra,
        }
    }
}

/// §4.2, exactly.
pub fn stars(a: &Attempt, m: &StarMeta) -> u8 {
    let finished = a.completed;
    let total = a.preds.len() as f64;
    let ratio = if a.preds.is_empty() { 1.0 } else { a.preds_right() as f64 / total };
    let scientist = finished && ratio >= m.scientist_ratio;
    let extra = m.master_extra.iter().all(|c| match c {
        MasterExtra::MaxRuns { step, n } => a.runs.get(step).is_some_and(|r| r <= n),
        MasterExtra::MaxTotalRuns { n } => a.runs.values().sum::<u32>() <= *n,
        MasterExtra::Bonus { id } => a.bonus.contains(id),
    });
    let master = scientist && a.challenges_unaided == a.challenges_total && a.manip_answer_shown == 0 && a.hints_used <= m.hint_allowance && extra;
    finished as u8 + scientist as u8 + master as u8
}

// ---------------------------------------------------------------- profile

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelRec {
    pub best_stars: u8,
    pub attempts: u32,
    pub clean_ever: bool,
    pub kind: Option<NodeKind>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub kind: &'static str,
    pub bx: u32,
    pub due: i64,
    pub right: u32,
    pub wrong: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    pub current: u32,
    pub best: u32,
    pub last_day: Option<i64>,
    pub freezes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreakChange {
    None,
    Started,
    Grew(u32),
    Saved(u32, u32),
    Reset,
}

#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub levels: BTreeMap<String, LevelRec>,
    /// "<lesson>/<step>" → right on the first ever lock
    pub first_preds: BTreeMap<String, bool>,
    /// "<lesson>/<index>" → right on the first ever click
    pub first_quiz: BTreeMap<String, bool>,
    pub badges: BTreeSet<String>,
    pub review: BTreeMap<String, Card>,
    /// day → right review answers that day
    pub review_log: BTreeMap<i64, u32>,
    pub streak: Streak,
}

/// The rules and data one profile is scored against.
pub struct Rules<'a> {
    pub defaults: &'a Defaults,
    pub ranks: &'a [Rank],
    /// static badges (badges.json) plus generated ones
    pub badges: Vec<Badge>,
    /// world id → (level/boss node ids that clear it)
    pub world_nodes: BTreeMap<String, Vec<String>>,
    /// lesson ids per book section, for `coverage` triggers
    pub sections: Vec<Vec<String>>,
    /// lesson id → step id → numeric prediction distractors present
    pub distractors: BTreeSet<(String, String)>,
}

/// Id of the generated boss badge of a world: `w3` → `boss:b3`, `summit` → `boss:finale`, other
/// ids (fixtures) → `boss:<id>`.
pub fn boss_badge_id(world: &str) -> String {
    let b = world.strip_prefix('w').filter(|d| d.len() == 1 && d.chars().all(|c| c.is_ascii_digit()));
    match (b, world) {
        (Some(d), _) => format!("boss:b{d}"),
        (None, "summit") => "boss:finale".into(),
        (None, w) => format!("boss:{w}"),
    }
}

/// Generated badges (§6.1, §13.5): `world:<id>` for every world with a boss except the Summit,
/// `boss:<b>` for every boss. 50 XP each.
pub fn generated_badges(worlds: &[World], boss_titles: &BTreeMap<String, String>) -> Vec<Badge> {
    let mut v = Vec::new();
    for w in worlds {
        let boss = w.nodes.iter().find(|n| n.kind == NodeKind::Boss);
        if w.id != "summit" && boss.is_some() {
            v.push(Badge {
                id: format!("world:{}", w.id),
                title: w.badge_title.clone().unwrap_or_else(|| format!("{} Cleared", w.title)),
                desc: format!("Finish every level in {}.", w.title),
                category: BadgeCategory::Campaign,
                xp: 50,
                hidden: false,
                riddle: None,
                page: None,
                world: Some(w.id.clone()),
                level: None,
                trigger: Trigger::WorldDone { world: w.id.clone() },
            });
        }
        if let Some(b) = boss {
            let title = boss_titles.get(&b.id).cloned().unwrap_or_else(|| b.id.clone());
            v.push(Badge {
                id: boss_badge_id(&w.id),
                title,
                desc: format!("Beat the boss of {}.", w.title),
                category: BadgeCategory::Campaign,
                xp: 50,
                hidden: false,
                riddle: None,
                page: None,
                world: Some(w.id.clone()),
                level: Some(b.id.clone()),
                trigger: Trigger::LevelDone { id: b.id.clone() },
            });
        }
    }
    v
}

impl Rules<'_> {
    pub fn rank_of(&self, xp: u32) -> &Rank {
        self.ranks.iter().rev().find(|r| xp >= r.xp).unwrap_or(&self.ranks[0])
    }
}

impl Profile {
    pub fn total_stars(&self) -> u32 {
        self.levels.values().map(|l| l.best_stars as u32).sum()
    }
    fn done(&self, id: &str) -> bool {
        self.levels.get(id).is_some_and(|l| l.best_stars >= 1)
    }

    pub fn count(&self, of: &str) -> u32 {
        match of {
            "levels_done" => self.levels.values().filter(|l| l.best_stars >= 1).count() as u32,
            "bosses_done" => self.levels.values().filter(|l| l.best_stars >= 1 && l.kind == Some(NodeKind::Boss)).count() as u32,
            "total_stars" => self.total_stars(),
            "three_star_levels" => self.levels.values().filter(|l| l.best_stars == 3).count() as u32,
            "clean_levels" => self.levels.values().filter(|l| l.best_stars >= 1 && l.clean_ever).count() as u32,
            "first_preds_right" => self.first_preds.values().filter(|r| **r).count() as u32,
            "first_quiz_right" => self.first_quiz.values().filter(|r| **r).count() as u32,
            "review_right" => self.review.values().map(|c| c.right).sum(),
            "myth_cleared" => self.review.values().filter(|c| c.kind == "misconception" && c.bx >= 3).count() as u32,
            "best_streak" => self.streak.best,
            // not exercised by the fixture (no mini-games, codex, medals or sandbox events)
            _ => 0,
        }
    }

    /// XP by source (§5.1); the total is the sum of the parts.
    pub fn xp_parts(&self, r: &Rules) -> BTreeMap<String, u32> {
        let x = &r.defaults.xp;
        let mut m = BTreeMap::new();
        m.insert("stars".to_string(), self.total_stars() * x.star);
        m.insert("predictions".to_string(), self.count("first_preds_right") * x.prediction);
        m.insert("quiz".to_string(), self.count("first_quiz_right") * x.quiz);
        m.insert("boss".to_string(), self.count("bosses_done") * x.boss);
        let review: u32 = self.review_log.values().map(|n| (*n).min(x.review_daily_cap) * x.review).sum();
        m.insert("review".to_string(), review);
        let badges: u32 = r.badges.iter().filter(|b| self.badges.contains(&b.id)).map(|b| b.xp).sum();
        m.insert("badges".to_string(), badges);
        m
    }

    pub fn xp(&self, r: &Rules) -> u32 {
        self.xp_parts(r).values().sum()
    }

    fn trigger_holds(&self, t: &Trigger, r: &Rules) -> bool {
        match t {
            Trigger::Count { of, at_least } => self.count(of) >= *at_least,
            Trigger::WorldDone { world } => r.world_nodes.get(world).is_some_and(|ns| !ns.is_empty() && ns.iter().all(|n| self.done(n))),
            Trigger::LevelDone { id } => self.done(id),
            Trigger::Coverage { fraction } => {
                if r.sections.is_empty() {
                    return false;
                }
                let done = r.sections.iter().filter(|s| !s.is_empty() && s.iter().all(|l| self.done(l))).count();
                done as f64 / r.sections.len() as f64 >= *fraction
            }
            Trigger::Detector { .. } | Trigger::Event { .. } => false,
        }
    }

    /// Award every badge whose trigger holds now; returns the new ones (§6, PiSim newly_earned).
    pub fn award(&mut self, r: &Rules) -> Vec<String> {
        let new: Vec<String> = r.badges.iter().filter(|b| !self.badges.contains(&b.id) && self.trigger_holds(&b.trigger, r)).map(|b| b.id.clone()).collect();
        self.badges.extend(new.iter().cloned());
        new
    }

    /// Streak rule of §10.4 (PiSim `touch`).
    pub fn touch(&mut self, day: i64, r: &Rules) -> StreakChange {
        let s = &mut self.streak;
        let ch = match s.last_day {
            Some(l) if day <= l => return StreakChange::None,
            None => {
                s.current = 1;
                StreakChange::Started
            }
            Some(l) if day == l + 1 => {
                s.current += 1;
                StreakChange::Grew(s.current)
            }
            Some(l) => {
                let missed = (day - l - 1) as u32;
                if s.freezes >= missed {
                    s.freezes -= missed;
                    s.current += 1;
                    StreakChange::Saved(s.current, missed)
                } else {
                    s.current = 1;
                    StreakChange::Reset
                }
            }
        };
        s.last_day = Some(day);
        if s.current > 0 && s.current.is_multiple_of(r.defaults.freeze_every) && s.freezes < r.defaults.freeze_max {
            s.freezes += 1;
        }
        s.best = s.best.max(s.current);
        ch
    }

    fn put_card(&mut self, id: String, kind: &'static str, bx: u32, due: i64, replace: bool) {
        if replace || !self.review.contains_key(&id) {
            self.review.insert(id, Card { kind, bx, due, right: 0, wrong: 0 });
        }
    }

    /// Record a completed attempt on `day`: stars (best kept), first-time prediction and quiz
    /// results, review cards (§10.2), streak, badges. Returns the attempt's stars.
    pub fn ingest(&mut self, node: &Node, a: &Attempt, day: i64, r: &Rules) -> u8 {
        let meta = StarMeta::resolve(node, r.defaults);
        let st = stars(a, &meta);
        let rec = self.levels.entry(a.lesson.clone()).or_default();
        rec.kind = Some(node.kind);
        rec.attempts += 1;
        rec.best_stars = rec.best_stars.max(st);
        rec.clean_ever |= a.completed && a.clean();
        for (step, right) in &a.preds {
            self.first_preds.entry(format!("{}/{}", a.lesson, step)).or_insert(*right);
        }
        for (i, right) in a.quiz_first_try.iter().enumerate() {
            self.first_quiz.entry(format!("{}/{}", a.lesson, i)).or_insert(*right);
        }
        if a.completed {
            let iv = &r.defaults.review_intervals;
            for (i, right) in a.quiz_first_try.iter().enumerate() {
                let (bx, due) = if *right { (1, day + iv[1] as i64) } else { (0, day + iv[0] as i64) };
                self.put_card(format!("quiz:{}:{}", a.lesson, i), "quiz", bx, due, false);
            }
            if a.preds.iter().any(|(_, r)| !r) {
                self.put_card(format!("myth:{}", a.lesson), "misconception", 0, day + iv[0] as i64, true);
            }
            for (step, right) in &a.preds {
                if *right {
                    continue;
                }
                if a.choice_preds.contains(step) || r.distractors.contains(&(a.lesson.clone(), step.clone())) {
                    self.put_card(format!("pred:{}:{}", a.lesson, step), "prediction", 0, day + iv[0] as i64, true);
                }
            }
            self.touch(day, r);
        }
        self.award(r);
        st
    }

    /// Cards due on `day`, in session order (§10.3): overdue first, then most often wrong, then
    /// a day-seeded hash; at most `cap`.
    pub fn due_items(&self, day: i64, cap: usize) -> Vec<String> {
        let mut v: Vec<(&String, &Card)> = self.review.iter().filter(|(_, c)| c.due <= day).collect();
        v.sort_by(|a, b| {
            let oa = a.1.due < day;
            let ob = b.1.due < day;
            ob.cmp(&oa).then(b.1.wrong.cmp(&a.1.wrong)).then(seed_hash(a.0, day).cmp(&seed_hash(b.0, day)))
        });
        v.into_iter().take(cap).map(|(k, _)| k.clone()).collect()
    }

    /// Answer one review card on `day` (§10.1).
    pub fn answer(&mut self, item: &str, right: bool, day: i64, r: &Rules) {
        let iv = &r.defaults.review_intervals;
        if let Some(c) = self.review.get_mut(item) {
            if right {
                c.bx = (c.bx + 1).min(4);
                c.due = day + iv[c.bx as usize] as i64;
                c.right += 1;
                *self.review_log.entry(day).or_default() += 1;
            } else {
                c.bx = 0;
                c.due = day + iv[0] as i64;
                c.wrong += 1;
            }
        }
    }

    /// Count of cards due exactly on `day` (deck table of §16.3).
    pub fn due_on(&self, day: i64) -> u32 {
        self.review.values().filter(|c| c.due == day).count() as u32
    }
}

/// FNV-1a of (item, day): the day-seeded tie-break.
pub fn seed_hash(item: &str, day: i64) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in item.bytes().chain(day.to_le_bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// ---------------------------------------------------------------- scripted learner (§16.3)

/// Build the attempt a learner with `policy` makes on a lesson (every step done, one run per
/// run step, as the reference playthrough does).
pub fn attempt_for(f: &LevelFacts, p: &Policy) -> Attempt {
    let mut a = Attempt { lesson: f.id.clone(), completed: true, ..Default::default() };
    a.choice_preds = f.preds.iter().filter(|p| p.choice).map(|p| p.step.clone()).collect();
    for pr in &f.preds {
        let key = format!("{}/{}", f.id, pr.step);
        let right = match p.prediction.as_str() {
            "right" => true,
            "wrong" => false,
            _ => !p.wrong.contains(&key),
        };
        a.preds.push((pr.step.clone(), right));
    }
    a.challenges_total = f.challenges.len() as u32;
    if p.show_answer_all {
        a.manip_answer_shown = f.manipulations.len() as u32;
        a.challenges_unaided = 0;
    } else {
        a.challenges_unaided = a.challenges_total;
    }
    a.hints_used = if p.hints.contains_key("*") {
        f.hints.values().sum::<usize>() as u32
    } else {
        f.hints.keys().map(|s| p.hints.get(&format!("{}/{}", f.id, s)).copied().unwrap_or(0).min(f.hints[s] as u32)).sum()
    };
    for s in f.challenges.iter().chain(&f.manipulations) {
        a.runs.insert(s.clone(), 1);
    }
    a.quiz_first_try = vec![p.quiz == "first_try_right"; f.quiz];
    a
}

/// Play every node of `world` in path order with `policy` on `day`.
pub fn play(profile: &mut Profile, world: &World, facts: &BTreeMap<String, LevelFacts>, policy: &Policy, day: i64, r: &Rules) -> Vec<u8> {
    let mut out = Vec::new();
    for n in world.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Level | NodeKind::Boss | NodeKind::Lab)) {
        let f = &facts[&n.id];
        let a = attempt_for(f, policy);
        out.push(profile.ingest(n, &a, day, r));
    }
    out
}

/// Replay one lesson with every prediction wrong (the "no farming, no loss" check of §16.3).
pub fn replay_wrong(profile: &mut Profile, node: &Node, f: &LevelFacts, day: i64, r: &Rules) -> u8 {
    let p = Policy { prediction: "wrong".into(), quiz: "first_try_wrong".into(), ..Default::default() };
    let a = attempt_for(f, &p);
    profile.ingest(node, &a, day, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn defaults() -> Defaults {
        Defaults {
            scientist_ratio: 0.6,
            hint_allowance: 1,
            boss_hint_allowance: 2,
            review_daily: 5,
            review_intervals: vec![1, 3, 7, 14, 30],
            freeze_every: 7,
            freeze_max: 2,
            xp: XpTable { star: 20, prediction: 10, quiz: 10, boss: 50, mg_first: 10, mg_later: 5, review: 5, review_daily_cap: 10, daily_experiment: 15, medal: MedalXp { bronze: 5, silver: 10, gold: 20 }, figure: 5, equation: 2, glossary: 1 },
        }
    }

    #[test]
    fn star_rules() {
        let m = StarMeta { scientist_ratio: 0.6, hint_allowance: 1, master_extra: vec![] };
        let mut a = Attempt { completed: true, preds: vec![("p".into(), true), ("q".into(), true)], ..Default::default() };
        assert_eq!(stars(&a, &m), 3);
        a.hints_used = 2;
        assert_eq!(stars(&a, &m), 2);
        a.hints_used = 0;
        a.preds[0].1 = false;
        assert_eq!(stars(&a, &m), 1, "1 of 2 = 0.5 < 0.6");
        a.preds.clear();
        assert_eq!(stars(&a, &m), 3, "no predictions: ratio 1");
        a.completed = false;
        assert_eq!(stars(&a, &m), 0);
        let m2 = StarMeta { master_extra: vec![MasterExtra::MaxRuns { step: "c".into(), n: 2 }], ..m };
        let mut a = Attempt { completed: true, ..Default::default() };
        a.runs.insert("c".into(), 3);
        assert_eq!(stars(&a, &m2), 2);
        a.runs.insert("c".into(), 2);
        assert_eq!(stars(&a, &m2), 3);
    }

    #[test]
    fn streak_rules() {
        let d = defaults();
        let r = Rules { defaults: &d, ranks: &[], badges: vec![], world_nodes: BTreeMap::new(), sections: vec![], distractors: BTreeSet::new() };
        let mut p = Profile::default();
        assert_eq!(p.touch(10, &r), StreakChange::Started);
        assert_eq!(p.touch(10, &r), StreakChange::None);
        assert_eq!(p.touch(9, &r), StreakChange::None, "clock backwards never counts");
        for day in 11..=16 {
            p.touch(day, &r);
        }
        assert_eq!((p.streak.current, p.streak.freezes), (7, 1));
        assert_eq!(p.touch(18, &r), StreakChange::Saved(8, 1));
        assert_eq!(p.touch(25, &r), StreakChange::Reset);
        assert_eq!((p.streak.current, p.streak.best), (1, 8));
    }

    #[test]
    fn review_moves() {
        let d = defaults();
        let r = Rules { defaults: &d, ranks: &[], badges: vec![], world_nodes: BTreeMap::new(), sections: vec![], distractors: BTreeSet::new() };
        let mut p = Profile::default();
        p.put_card("a".into(), "quiz", 0, 11, true);
        p.answer("a", true, 11, &r);
        assert_eq!((p.review["a"].bx, p.review["a"].due), (1, 14));
        p.answer("a", true, 14, &r);
        assert_eq!((p.review["a"].bx, p.review["a"].due), (2, 21));
        p.answer("a", false, 21, &r);
        assert_eq!((p.review["a"].bx, p.review["a"].due), (0, 22));
        assert_eq!(boss_badge_id("w3"), "boss:b3");
        assert_eq!(boss_badge_id("summit"), "boss:finale");
        assert_eq!(boss_badge_id("practice"), "boss:practice");
    }
}
