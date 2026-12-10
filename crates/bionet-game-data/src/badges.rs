//! Badge catalog (static from badges.json + generated world/boss badges) and the pure evaluation
//! `newly_earned` (section 6).
use crate::campaign::{boss_short_id, Campaign};
use crate::data::{BadgeCategory, BadgeSpec, Counter, GameData, MiniGameFile, NodeKind, Trigger};
use crate::profile::{BadgeRecord, GameProfile};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BadgeCatalog {
    pub badges: Vec<BadgeSpec>,
}

impl BadgeCatalog {
    /// Static badges, then `world:<id>` for every world with a boss (not the summit), then `boss:<short>`
    /// for every boss including the finale.
    pub fn build(data: &GameData, campaign: &Campaign) -> BadgeCatalog {
        let mut badges: Vec<BadgeSpec> = data.badges.as_ref().map(|b| b.badges.clone()).unwrap_or_default();
        for w in campaign.worlds.iter().filter(|w| !w.is_summit() && w.boss().is_some()) {
            badges.push(BadgeSpec {
                id: format!("world:{}", w.id),
                title: w.badge_title.clone().unwrap_or_else(|| format!("{} Cleared", w.title)),
                desc: format!("Finish every level in {}.", w.title),
                category: BadgeCategory::Campaign,
                xp: 50,
                hidden: false,
                riddle: None,
                page: w.pages.map(|p| p[0]),
                world: Some(w.id.clone()),
                lesson: None,
                trigger: Trigger::WorldDone { world: w.id.clone() },
            });
        }
        for w in &campaign.worlds {
            if let Some(b) = w.boss() {
                let title = if b.title.is_empty() { format!("Boss of {}", w.title) } else { b.title.clone() };
                badges.push(BadgeSpec {
                    id: format!("boss:{}", boss_short_id(&b.id, &w.id)),
                    title,
                    desc: format!("Beat the boss of {}.", w.title),
                    category: BadgeCategory::Campaign,
                    xp: 50,
                    hidden: false,
                    riddle: None,
                    page: None,
                    world: Some(w.id.clone()),
                    lesson: Some(b.id.clone()),
                    trigger: Trigger::LevelDone { id: b.id.clone() },
                });
            }
        }
        BadgeCatalog { badges }
    }

    /// The one badge total shown everywhere (map header, cabinet, profile, teacher exports): the static badges of
    /// badges.json plus the generated world and boss badges.
    pub fn total(&self) -> usize {
        self.badges.len()
    }

    /// Badges of `p` that are in this catalog (an id from an older version of the data does not count).
    pub fn earned_count(&self, p: &GameProfile) -> usize {
        self.badges.iter().filter(|b| p.badges.contains_key(&b.id)).count()
    }

    pub fn get(&self, id: &str) -> Option<&BadgeSpec> {
        self.badges.iter().find(|b| b.id == id)
    }

    pub fn xp_of(&self, id: &str) -> u32 {
        self.get(id).map_or(0, |b| b.xp)
    }

    pub fn detector_ids(&self) -> Vec<&str> {
        self.badges
            .iter()
            .filter_map(|b| match &b.trigger {
                Trigger::Detector { id } => Some(id.as_str()),
                _ => None,
            })
            .collect()
    }
}

/// What the triggers look at besides the profile.
pub struct BadgeCtx<'a> {
    pub campaign: &'a Campaign,
    pub data: &'a GameData,
    /// Book sections as lists of lesson ids (from tutorial/coverage.json); empty = coverage never met.
    pub sections: &'a [Vec<String>],
    /// Detectors that fired for this evaluation.
    pub detected: &'a BTreeSet<String>,
    /// Event triggers that fired for this evaluation (`skip_ahead`, `figure_match`, `saver`).
    pub events: &'a BTreeSet<String>,
}

pub fn counter(p: &GameProfile, c: Counter, cx: &BadgeCtx) -> u32 {
    let bosses = cx.campaign.boss_ids();
    let n = |x: usize| x as u32;
    match c {
        Counter::LevelsDone => n(p.levels.values().filter(|r| r.done()).count()),
        Counter::BossesDone => n(p.levels.iter().filter(|(id, r)| r.done() && bosses.contains(*id)).count()),
        Counter::TotalStars => p.levels.values().map(|r| r.best_stars as u32).sum(),
        Counter::ThreeStarLevels => n(p.levels.values().filter(|r| r.best_stars >= 3).count()),
        Counter::CleanLevels => n(p.levels.values().filter(|r| r.clean).count()),
        Counter::FirstPredsRight => n(p.first_preds.values().filter(|v| **v).count()),
        Counter::FirstQuizRight => n(p.first_quiz.values().filter(|v| **v).count()),
        Counter::ReviewRight => p.review_log.values().map(|d| d.right).sum(),
        Counter::MythCleared => n(p.review.iter().filter(|(id, c)| id.starts_with("myth:") && c.level >= 3).count()),
        Counter::BestStreak => p.streak.best,
        Counter::DailyDone => n(p.daily.values().filter(|d| d.done).count()),
        Counter::Medals => n(p.levels.values().map(|r| r.medals.len() + r.trial_medals.len()).sum()),
        Counter::GoldMedals => n(p
            .levels
            .values()
            .flat_map(|r| r.medals.values().chain(r.trial_medals.values()))
            .filter(|m| **m == crate::data::Medal::Gold)
            .count()),
        Counter::Glossary => n(p.codex.glossary.len()),
        Counter::FiguresPassed => n(p.codex.figures.values().filter(|f| f.state == crate::profile::FigureState::Reproduced).count()),
        Counter::Equations => n(p.codex.equations.len()),
        Counter::Tables => n(p.codex.tables.len()),
        Counter::Errata => n(p.codex.errata.len()),
        Counter::Reading => n(p.codex.reading.len()),
        Counter::SequenceSolved => n(p
            .minigames
            .iter()
            .filter(|(id, m)| m.solved && matches!(cx.data.minigames.get(*id), Some(MiniGameFile::Sequence(_))))
            .count()),
        Counter::ExamplesOpened => n(p.detector_memory.examples_opened.len()),
    }
}

/// Fraction of book sections whose lessons are all done.
pub fn coverage_fraction(p: &GameProfile, sections: &[Vec<String>]) -> f64 {
    let counted: Vec<&Vec<String>> = sections.iter().filter(|s| !s.is_empty()).collect();
    if counted.is_empty() {
        return 0.0;
    }
    counted.iter().filter(|s| s.iter().all(|l| p.level_done(l))).count() as f64 / counted.len() as f64
}

pub fn trigger_holds(t: &Trigger, p: &GameProfile, cx: &BadgeCtx) -> bool {
    match t {
        Trigger::Count { of, at_least } => counter(p, *of, cx) >= *at_least,
        Trigger::WorldDone { world } => cx.campaign.world(world).is_some_and(|w| w.done(p)),
        Trigger::LevelDone { id } => p.level_done(id),
        Trigger::Coverage { fraction } => !cx.sections.is_empty() && coverage_fraction(p, cx.sections) >= fraction - 1e-9,
        Trigger::Detector { id } => cx.detected.contains(id),
        Trigger::Event { name } => cx.events.contains(name),
    }
}

/// Badges whose trigger holds and that the profile does not have yet (never repeats).
pub fn newly_earned(p: &GameProfile, catalog: &BadgeCatalog, cx: &BadgeCtx) -> Vec<String> {
    catalog.badges.iter().filter(|b| !p.badges.contains_key(&b.id) && trigger_holds(&b.trigger, p, cx)).map(|b| b.id.clone()).collect()
}

pub fn award(p: &mut GameProfile, ids: &[String], day: i64) {
    for id in ids {
        p.badges.entry(id.clone()).or_insert(BadgeRecord { day, seen: false });
    }
}

/// Badge counts for the cabinet: (earned, total).
pub fn earned_of(p: &GameProfile, catalog: &BadgeCatalog) -> (usize, usize) {
    (catalog.earned_count(p), catalog.total())
}

/// Kind of a world node for a lesson id ("level", "boss", ...), for exports.
pub fn node_kind(campaign: &Campaign, lesson: &str) -> Option<NodeKind> {
    campaign.node(lesson).map(|(_, n)| n.kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::LessonInfo;
    use crate::profile::{LevelRecord, MiniGameRecord, ReviewDay};
    use crate::review::ReviewCard;

    fn setup() -> (GameData, Campaign, BadgeCatalog) {
        let d = crate::campaign::tests::practice_data();
        let c = Campaign::build(&d, &|id| Some(LessonInfo { title: format!("Title {id}"), ..Default::default() }));
        let cat = BadgeCatalog::build(&d, &c);
        (d, c, cat)
    }

    fn earned(p: &GameProfile, d: &GameData, c: &Campaign, cat: &BadgeCatalog, sections: &[Vec<String>], det: &[&str], ev: &[&str]) -> Vec<String> {
        let detected: BTreeSet<String> = det.iter().map(|s| s.to_string()).collect();
        let events: BTreeSet<String> = ev.iter().map(|s| s.to_string()).collect();
        newly_earned(p, cat, &BadgeCtx { campaign: c, data: d, sections, detected: &detected, events: &events })
    }

    #[test]
    fn catalog_static_plus_generated() {
        let (_, _, cat) = setup();
        assert_eq!(cat.badges.len(), 57 + 2, "57 static + world:practice + boss:practice");
        assert_eq!(cat.get("world:practice").unwrap().title, "Practice World Cleared");
        assert_eq!(cat.get("boss:practice").unwrap().title, "Title bionet.lesson.06_wta");
        assert_eq!(cat.xp_of("synfire_chain"), 100);
        assert!(cat.detector_ids().contains(&"kaboom"));
    }

    /// Polish item 8: one badge count everywhere. The total is static + one per world with a boss (not the summit)
    /// + one per boss, for the fixture and for the real campaign; stale ids never count.
    #[test]
    fn badge_count_is_the_catalog() {
        let check = |d: &GameData, c: &Campaign| {
            let cat = BadgeCatalog::build(d, c);
            let stat = d.badges.as_ref().map_or(0, |b| b.badges.len());
            let worlds = c.worlds.iter().filter(|w| !w.is_summit() && w.boss().is_some()).count();
            let bosses = c.worlds.iter().filter(|w| w.boss().is_some()).count();
            assert_eq!(cat.total(), stat + worlds + bosses);
            let mut p = GameProfile::default();
            p.badges.insert(cat.badges[0].id.clone(), BadgeRecord::default());
            p.badges.insert("no_longer_exists".into(), BadgeRecord::default());
            assert_eq!(earned_of(&p, &cat), (1, cat.total()));
            let s = crate::teacher::summarize(&p, 0, "", &Default::default(), 0, &cat);
            assert_eq!(s.badges, 1, "the teacher export counts the same badges as the cabinet");
            cat.total()
        };
        let (d, c, _) = setup();
        assert_eq!(check(&d, &c), 59);
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game");
        if dir.join("campaign.json").is_file() {
            let d = GameData::load_dir(&dir);
            let c = Campaign::build(&d, &|id| Some(LessonInfo { title: format!("Title {id}"), ..Default::default() }));
            let n = check(&d, &c);
            eprintln!("real campaign: {n} badges");
        }
    }

    #[test]
    fn each_trigger_kind() {
        let (d, c, cat) = setup();
        let mut p = GameProfile::default();
        assert!(earned(&p, &d, &c, &cat, &[], &[], &[]).is_empty());
        // count
        p.levels.insert("bionet.lesson.00_basics".into(), LevelRecord { best_stars: 3, clean: true, ..Default::default() });
        assert_eq!(earned(&p, &d, &c, &cat, &[], &[], &[]), vec!["first_level"]);
        // level_done (boss) + bosses_done
        p.levels.insert("bionet.lesson.06_wta".into(), LevelRecord { best_stars: 1, ..Default::default() });
        let e = earned(&p, &d, &c, &cat, &[], &[], &[]);
        assert!(e.contains(&"boss:practice".to_string()) && e.contains(&"boss_1".to_string()));
        assert!(!e.contains(&"world:practice".to_string()));
        // world_done
        for l in ["01_lif", "02_synapses", "03_noise", "04_balance", "05_stdp"] {
            p.levels.insert(format!("bionet.lesson.{l}"), LevelRecord { best_stars: 1, ..Default::default() });
        }
        assert!(earned(&p, &d, &c, &cat, &[], &[], &[]).contains(&"world:practice".to_string()));
        // coverage
        let sections = vec![vec!["bionet.lesson.00_basics".to_string()], vec!["bionet.lesson.01_lif".to_string(), "x".to_string()]];
        let e = earned(&p, &d, &c, &cat, &sections, &[], &[]);
        assert!(e.contains(&"book_25".to_string()) && e.contains(&"book_50".to_string()) && !e.contains(&"book_100".to_string()));
        // detector and event
        let e = earned(&p, &d, &c, &cat, &[], &["synfire_chain"], &["saver"]);
        assert!(e.contains(&"synfire_chain".to_string()) && e.contains(&"saver".to_string()));
        // never repeats
        let ids = earned(&p, &d, &c, &cat, &sections, &["synfire_chain"], &["saver"]);
        award(&mut p, &ids, 5);
        assert!(earned(&p, &d, &c, &cat, &sections, &["synfire_chain"], &["saver"]).is_empty());
        assert_eq!(p.badges["saver"].day, 5);
    }

    #[test]
    fn counters() {
        let (d, c, cat) = setup();
        let detected = BTreeSet::new();
        let cx = BadgeCtx { campaign: &c, data: &d, sections: &[], detected: &detected, events: &detected };
        let mut p = GameProfile::default();
        p.review_log.insert("1".into(), ReviewDay { right: 7, answered: 9 });
        p.review_log.insert("2".into(), ReviewDay { right: 4, answered: 4 });
        assert_eq!(counter(&p, Counter::ReviewRight, &cx), 11);
        p.review.insert("myth:a".into(), ReviewCard { level: 3, ..Default::default() });
        p.review.insert("myth:b".into(), ReviewCard { level: 2, ..Default::default() });
        p.review.insert("quiz:a:0".into(), ReviewCard { level: 4, ..Default::default() });
        assert_eq!(counter(&p, Counter::MythCleared, &cx), 1);
        p.minigames.insert("mg".into(), MiniGameRecord { solved: true, first_try: true, day: 0 });
        assert_eq!(counter(&p, Counter::SequenceSolved, &cx), 0, "not a sequence item in the data");
        p.detector_memory.examples_opened.extend((0..10).map(|i| format!("ex{i}")));
        assert_eq!(counter(&p, Counter::ExamplesOpened, &cx), 10);
        assert!(earned(&p, &d, &c, &cat, &[], &[], &[]).contains(&"explorer".to_string()));
        assert!(earned(&p, &d, &c, &cat, &[], &[], &[]).contains(&"memory_10".to_string()));
        let (e, t) = earned_of(&p, &cat);
        assert_eq!((e, t), (0, 59));
    }
}
