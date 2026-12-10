//! Review deck (Leitner boxes), review item sources and questions, daily practice order, streaks
//! (section 10). Pure.
use crate::data::{Defaults, GameData, MiniGameFile, SlipQuestion};
use crate::profile::splitmix64;
use bionet_lesson::{Answer, Lesson, StepBody};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Default Leitner intervals in days for boxes 0..=4.
pub const INTERVALS: [i64; 5] = [1, 3, 7, 14, 30];

/// Whole days since 1970-01-01 in UTC (section 10.1).
pub fn today_utc() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| (d.as_secs() / 86_400) as i64).unwrap_or(0)
}

/// ISO date `YYYY-MM-DD` of a day number (civil-from-days, proleptic Gregorian).
pub fn iso_date(day: i64) -> String {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewCard {
    #[serde(rename = "box")]
    pub level: u8,
    pub due: i64,
    pub right: u32,
    pub wrong: u32,
}

impl ReviewCard {
    pub fn new(level: u8, today: i64, intervals: &[i64]) -> ReviewCard {
        let level = level.min(4);
        ReviewCard { level, due: today + interval(intervals, level), right: 0, wrong: 0 }
    }
    /// Right: box + 1 (max 4), due = today + interval of the new box. Wrong: box 0, due tomorrow.
    /// (Plan section 16.3: a box-0 card answered right at D+1 is due at D+4.)
    pub fn answer(&mut self, correct: bool, today: i64, intervals: &[i64]) {
        if correct {
            self.level = (self.level + 1).min(4);
            self.due = today + interval(intervals, self.level);
            self.right += 1;
        } else {
            self.level = 0;
            self.due = today + interval(intervals, 0);
            self.wrong += 1;
        }
    }
}

fn interval(intervals: &[i64], level: u8) -> i64 {
    intervals.get(level as usize).copied().unwrap_or(INTERVALS[(level as usize).min(4)]).max(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Quiz,
    Misconception,
    Prediction,
    Slip,
    Estimate,
}

pub fn quiz_item(lesson: &str, index: usize) -> String {
    format!("quiz:{lesson}:{index}")
}
pub fn myth_item(lesson: &str) -> String {
    format!("myth:{lesson}")
}
pub fn pred_item(lesson: &str, step: &str) -> String {
    format!("pred:{lesson}:{step}")
}
pub fn slip_item(mg: &str) -> String {
    format!("slip:{mg}")
}
pub fn est_item(mg: &str) -> String {
    format!("est:{mg}")
}

/// (kind, lesson or mini-game id, rest) of an item id.
pub fn parse_item(id: &str) -> Option<(ItemKind, &str, Option<&str>)> {
    let (kind, rest) = id.split_once(':')?;
    let k = match kind {
        "quiz" => ItemKind::Quiz,
        "myth" => ItemKind::Misconception,
        "pred" => ItemKind::Prediction,
        "slip" => ItemKind::Slip,
        "est" => ItemKind::Estimate,
        _ => return None,
    };
    match k {
        ItemKind::Quiz | ItemKind::Prediction => {
            let (a, b) = rest.rsplit_once(':')?;
            Some((k, a, Some(b)))
        }
        _ => Some((k, rest, None)),
    }
}

/// Insert a card if absent. Returns true when inserted.
pub fn enter(deck: &mut BTreeMap<String, ReviewCard>, id: String, level: u8, today: i64, intervals: &[i64]) -> bool {
    if deck.contains_key(&id) {
        return false;
    }
    deck.insert(id, ReviewCard::new(level, today, intervals));
    true
}

/// Insert or send back to box 0 (a fresh wrong answer).
pub fn enter_wrong(deck: &mut BTreeMap<String, ReviewCard>, id: String, today: i64, intervals: &[i64]) {
    let c = deck.entry(id).or_insert_with(|| ReviewCard::new(0, today, intervals));
    c.level = 0;
    c.due = today + interval(intervals, 0);
}

/// Due items for a session at `today`, at most `n`: overdue first, then most often wrong, then a
/// day-seeded hash (stable within a day, different across days).
pub fn due_items(deck: &BTreeMap<String, ReviewCard>, today: i64, n: usize) -> Vec<String> {
    let mut v: Vec<(&String, &ReviewCard)> = deck.iter().filter(|(_, c)| c.due <= today).collect();
    v.sort_by_key(|(id, c)| (c.due, std::cmp::Reverse(c.wrong), seeded(id, today)));
    v.into_iter().take(n).map(|(id, _)| id.clone()).collect()
}

pub fn due_count(deck: &BTreeMap<String, ReviewCard>, today: i64) -> usize {
    deck.values().filter(|c| c.due <= today).count()
}

fn seeded(id: &str, day: i64) -> u64 {
    splitmix64(crate::profile::fnv1a64(id.as_bytes()) ^ (day as u64).wrapping_mul(0x9E37_79B9))
}

/// Deterministic shuffle of `n` indices with a seed.
pub fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut s = seed;
    for i in (1..n).rev() {
        s = splitmix64(s);
        let j = (s % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
    v
}

/// One review question, ready to show.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewQuestion {
    pub item: String,
    pub prompt: String,
    pub options: Vec<String>,
    pub correct: usize,
    /// Shown after a right answer ("Yes! {why}").
    pub why: String,
    /// The line of each option after a wrong pick, in the shown order (empty = none; backlog 3).
    pub option_why: Vec<String>,
    /// Lesson the item comes from (for `from "{level title}"`).
    pub lesson: Option<String>,
    pub page: Option<u32>,
}

/// Options in a seeded order; `correct` follows its option.
fn arrange(item: &str, day: i64, options: Vec<String>, correct: usize) -> (Vec<String>, usize) {
    let order = shuffled(options.len(), seeded(item, day));
    let correct_new = order.iter().position(|&i| i == correct).unwrap_or(0);
    (order.into_iter().map(|i| options[i].clone()).collect(), correct_new)
}

/// `option_why` in the same seeded order that `arrange` gives the options (empty stays empty).
fn arrange_why(item: &str, day: i64, why: &[String]) -> Vec<String> {
    if why.is_empty() {
        return Vec::new();
    }
    shuffled(why.len(), seeded(item, day)).into_iter().map(|i| why[i].clone()).collect()
}

fn fmt_num(x: f64) -> String {
    let s = format!("{x:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// Build the question of a review item. `lesson_of` finds lessons by id.
pub fn question_for<'a>(item: &str, lesson_of: &dyn Fn(&str) -> Option<&'a Lesson>, data: &GameData, day: i64) -> Option<ReviewQuestion> {
    let (kind, id, rest) = parse_item(item)?;
    let first_page = |l: &Lesson| l.book.as_ref().and_then(|b| b.pages.first().copied());
    match kind {
        ItemKind::Quiz => {
            let l = lesson_of(id)?;
            let q = l.quiz.get(rest?.parse::<usize>().ok()?)?;
            let (options, correct) = arrange(item, day, q.options.clone(), q.correct);
            let option_why = arrange_why(item, day, &q.option_why);
            Some(ReviewQuestion { item: item.into(), prompt: q.question.clone(), options, correct, why: q.why.clone(), option_why, lesson: Some(id.into()), page: first_page(l) })
        }
        ItemKind::Misconception => {
            let l = lesson_of(id)?;
            Some(ReviewQuestion {
                item: item.into(),
                prompt: format!("True or false: {}", l.misconception.statement),
                options: vec!["True".into(), "False".into()],
                correct: 1,
                why: l.misconception.correct_view.clone(),
                option_why: Vec::new(),
                lesson: Some(id.into()),
                page: first_page(l),
            })
        }
        ItemKind::Prediction => {
            let l = lesson_of(id)?;
            let step = l.step(rest?)?;
            let StepBody::Prediction { prompt, answer, explanation, option_why, .. } = &step.body else { return None };
            let (opts, correct, why_lines) = match answer {
                Answer::Choice { options, correct } => (options.clone(), *correct, option_why.clone()),
                Answer::Numeric { value, unit, .. } => {
                    let d = data.distractors_for(id, &step.id)?;
                    let u = if unit.is_empty() { String::new() } else { format!(" {unit}") };
                    let mut o = vec![format!("{}{u}", fmt_num(*value))];
                    o.extend(d.iter().map(|x| format!("{}{u}", fmt_num(*x))));
                    (o, 0, Vec::new())
                }
            };
            let (options, correct) = arrange(item, day, opts, correct);
            let option_why = arrange_why(item, day, &why_lines);
            let page = step.book.as_ref().and_then(|b| b.pages.first().copied()).or_else(|| first_page(l));
            Some(ReviewQuestion { item: item.into(), prompt: prompt.clone(), options, correct, why: explanation.clone(), option_why, lesson: Some(id.into()), page })
        }
        ItemKind::Slip => {
            let Some(MiniGameFile::SpotTheSlip(g)) = data.minigames.get(id) else { return None };
            let (prompt, opts, correct) = match &g.question {
                SlipQuestion::Choice { prompt, options, correct } => (prompt.clone(), options.clone(), *correct),
                SlipQuestion::Numeric { prompt, answer, unit, .. } => {
                    let u = if unit.is_empty() { String::new() } else { format!(" {unit}") };
                    let opts = [1.0, 0.1, 10.0, 100.0].iter().map(|f| format!("{}{u}", fmt_num(answer * f))).collect();
                    (prompt.clone(), opts, 0)
                }
            };
            let (options, correct) = arrange(item, day, opts, correct);
            let prompt = match prompt {
                Some(p) => format!("{}\n{p}", g.claim),
                None => g.claim.clone(),
            };
            Some(ReviewQuestion { item: item.into(), prompt, options, correct, why: g.correction.clone(), option_why: Vec::new(), lesson: Some(g.lesson.clone()), page: Some(g.page) })
        }
        ItemKind::Estimate => {
            let Some(MiniGameFile::Estimate(g)) = data.minigames.get(id) else { return None };
            let u = if g.unit.is_empty() { String::new() } else { format!(" {}", g.unit) };
            let opts = [1.0, 0.1, 10.0, 100.0].iter().map(|f| format!("{}{u}", fmt_num(g.answer * f))).collect();
            let (options, correct) = arrange(item, day, opts, 0);
            Some(ReviewQuestion { item: item.into(), prompt: g.question.clone(), options, correct, why: g.explain.clone(), option_why: Vec::new(), lesson: g.lesson.clone(), page: Some(g.page) })
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Streak
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Streak {
    pub current: u32,
    pub best: u32,
    pub last_active_day: Option<i64>,
    pub freezes: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreakMsg {
    Started,
    Grew(u32),
    Saved { days: u32, covered: u32 },
    Reset,
    EarnedFreeze,
}

impl Streak {
    /// A day with real learning (section 10.4). Same day or a clock moving backwards: no change.
    pub fn touch(&mut self, today: i64, d: &Defaults) -> Vec<StreakMsg> {
        let mut out = Vec::new();
        match self.last_active_day {
            Some(last) if today <= last => return out,
            None => {
                self.current = 1;
                out.push(StreakMsg::Started);
            }
            Some(last) if today == last + 1 => {
                self.current += 1;
                out.push(StreakMsg::Grew(self.current));
            }
            Some(last) => {
                let missed = (today - last - 1) as u32;
                if self.freezes >= missed {
                    self.freezes -= missed;
                    self.current += 1;
                    out.push(StreakMsg::Saved { days: self.current, covered: missed });
                } else {
                    self.current = 1;
                    out.push(StreakMsg::Reset);
                }
            }
        }
        self.last_active_day = Some(today);
        self.best = self.best.max(self.current);
        if d.freeze_every > 0 && self.current.is_multiple_of(d.freeze_every) && self.freezes < d.freeze_max {
            self.freezes += 1;
            out.push(StreakMsg::EarnedFreeze);
        }
        out
    }
}

/// Pick the daily experiment: a challenge step of a finished level, oldest last-played first; ties
/// broken by a day-seeded hash. `candidates` = (lesson id, step id, last played day).
pub fn pick_daily_experiment(candidates: &[(String, String, i64)], day: i64) -> Option<(String, String)> {
    candidates
        .iter()
        .min_by_key(|(l, s, last)| (*last, seeded(&format!("{l}/{s}"), day)))
        .map(|(l, s, _)| (l.clone(), s.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leitner_moves() {
        let iv = INTERVALS;
        let mut c = ReviewCard::new(0, 100, &iv);
        assert_eq!(c.due, 101);
        c.answer(true, 101, &iv);
        assert_eq!((c.level, c.due), (1, 104));
        c.answer(true, 104, &iv);
        assert_eq!((c.level, c.due), (2, 111));
        c.answer(true, 111, &iv);
        c.answer(true, 125, &iv);
        assert_eq!((c.level, c.due), (4, 155));
        c.answer(true, 155, &iv);
        assert_eq!((c.level, c.due), (4, 185), "box stays at 4");
        c.answer(false, 185, &iv);
        assert_eq!((c.level, c.due, c.wrong), (0, 186, 1), "wrong: box 0, never the same session");
        assert_eq!(ReviewCard::new(1, 10, &iv).due, 13);
    }

    #[test]
    fn due_order_overdue_then_wrong_then_hash() {
        let mut deck = BTreeMap::new();
        deck.insert("a".to_string(), ReviewCard { level: 0, due: 10, right: 0, wrong: 0 });
        deck.insert("b".to_string(), ReviewCard { level: 0, due: 8, right: 0, wrong: 0 });
        deck.insert("c".to_string(), ReviewCard { level: 0, due: 10, right: 0, wrong: 5 });
        deck.insert("d".to_string(), ReviewCard { level: 0, due: 11, right: 0, wrong: 9 });
        assert_eq!(due_items(&deck, 10, 5), vec!["b", "c", "a"]);
        assert_eq!(due_items(&deck, 10, 2), vec!["b", "c"]);
        assert_eq!(due_count(&deck, 10), 3);
    }

    #[test]
    fn enter_rules() {
        let mut deck = BTreeMap::new();
        assert!(enter(&mut deck, "x".into(), 1, 10, &INTERVALS));
        assert!(!enter(&mut deck, "x".into(), 0, 11, &INTERVALS));
        assert_eq!(deck["x"].due, 13);
        enter_wrong(&mut deck, "x".into(), 12, &INTERVALS);
        assert_eq!((deck["x"].level, deck["x"].due), (0, 13));
    }

    #[test]
    fn item_ids() {
        assert_eq!(parse_item("quiz:bionet.lesson.01_lif:2"), Some((ItemKind::Quiz, "bionet.lesson.01_lif", Some("2"))));
        assert_eq!(parse_item("pred:bionet.lesson.01_lif:predict_steady"), Some((ItemKind::Prediction, "bionet.lesson.01_lif", Some("predict_steady"))));
        assert_eq!(parse_item("myth:bionet.lesson.01_lif"), Some((ItemKind::Misconception, "bionet.lesson.01_lif", None)));
        assert_eq!(parse_item("nope:x"), None);
    }

    fn d() -> Defaults {
        Defaults::default()
    }

    #[test]
    fn streak_rules() {
        let mut s = Streak::default();
        assert_eq!(s.touch(10, &d()), vec![StreakMsg::Started]);
        assert_eq!(s.touch(10, &d()), vec![], "same day");
        assert_eq!(s.touch(11, &d()), vec![StreakMsg::Grew(2)]);
        assert_eq!(s.touch(9, &d()), vec![], "clock backwards never inflates");
        assert_eq!(s.current, 2);
        // reach 7 -> freeze
        for day in 12..=16 {
            s.touch(day, &d());
        }
        assert_eq!(s.current, 7);
        assert_eq!(s.freezes, 1);
        // gap of 1 missed day covered
        assert_eq!(s.touch(18, &d()), vec![StreakMsg::Saved { days: 8, covered: 1 }]);
        assert_eq!(s.freezes, 0);
        // gap without freezes -> fresh start
        assert_eq!(s.touch(21, &d()), vec![StreakMsg::Reset]);
        assert_eq!((s.current, s.best), (1, 8));
    }

    #[test]
    fn freeze_cap_two() {
        let mut s = Streak::default();
        for day in 0..30 {
            s.touch(day, &d());
        }
        assert_eq!(s.current, 30);
        assert_eq!(s.freezes, 2);
    }

    #[test]
    fn iso_dates() {
        assert_eq!(iso_date(0), "1970-01-01");
        assert_eq!(iso_date(20405), "2025-11-13");
        assert_eq!(iso_date(11016), "2000-02-29");
    }

    #[test]
    fn shuffle_is_permutation_and_stable() {
        let a = shuffled(6, 42);
        let mut b = a.clone();
        b.sort();
        assert_eq!(b, (0..6).collect::<Vec<_>>());
        assert_eq!(a, shuffled(6, 42));
    }

    #[test]
    fn questions_from_fixture_lessons() {
        let lessons = crate::level::fixture_lessons();
        let of = |id: &str| lessons.iter().find(|l| l.id == id);
        let data = GameData::default();
        let q = question_for("quiz:bionet.lesson.00_basics:0", &of, &data, 5).unwrap();
        assert_eq!(q.options[q.correct], lessons[0].quiz[0].options[lessons[0].quiz[0].correct]);
        let m = question_for("myth:bionet.lesson.03_noise", &of, &data, 5).unwrap();
        assert!(m.prompt.starts_with("True or false: "));
        assert_eq!(m.options[m.correct], "False");
        let p = question_for("pred:bionet.lesson.03_noise:predict_twin", &of, &data, 5).unwrap();
        assert!(p.options.len() >= 2);
        // numeric predictions need distractors
        assert!(question_for("pred:bionet.lesson.01_lif:predict_steady", &of, &data, 5).is_none());
        let data2 = GameData::load(&[(
            "review/distractors.json".into(),
            r#"{"schema":1,"items":[{"lesson":"bionet.lesson.01_lif","step":"predict_steady","values":[1,2,3]}]}"#.into(),
        )]);
        let n = question_for("pred:bionet.lesson.01_lif:predict_steady", &of, &data2, 5).unwrap();
        assert_eq!(n.options.len(), 4);
    }

    /// Backlog 3: per-option lines are shuffled with their options, every day.
    #[test]
    fn option_why_follows_the_shuffle() {
        let mut lessons = crate::level::fixture_lessons();
        {
            let q0 = &mut lessons[0].quiz[0];
            let c = q0.correct;
            let w: Vec<String> = q0.options.iter().enumerate().map(|(k, o)| if k == c { String::new() } else { format!("why {o}") }).collect();
            q0.option_why = w;
        }
        let of = |id: &str| lessons.iter().find(|l| l.id == id);
        let data = GameData::default();
        for day in 0..20 {
            let q = question_for("quiz:bionet.lesson.00_basics:0", &of, &data, day).unwrap();
            assert_eq!(q.option_why.len(), q.options.len());
            for (k, o) in q.options.iter().enumerate() {
                if k == q.correct {
                    assert!(q.option_why[k].is_empty());
                } else {
                    assert_eq!(q.option_why[k], format!("why {o}"));
                }
            }
        }
        assert!(question_for("myth:bionet.lesson.03_noise", &of, &data, 5).unwrap().option_why.is_empty());
    }

    #[test]
    fn daily_pick_oldest_first() {
        let c = vec![("a".to_string(), "s".to_string(), 5), ("b".to_string(), "t".to_string(), 3)];
        assert_eq!(pick_daily_experiment(&c, 9), Some(("b".into(), "t".into())));
        assert_eq!(pick_daily_experiment(&[], 9), None);
    }
}
