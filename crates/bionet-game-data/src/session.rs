//! `Game`: the game layer's state machine without any GUI. Owns the data, the campaign, the active
//! profile and the running attempt; `emit` is the only mutation entry point (section 14.3). The app's
//! `game::GameState` wraps it with screens and animations.
use crate::badges::{award, newly_earned, BadgeCatalog, BadgeCtx};
use crate::campaign::{Campaign, CWorld, LessonInfo};
use crate::copy;
use crate::data::{BadgeCategory, Defaults, GameData, MasterExtra, MiniGameFile, NodeKind, Rank};
use crate::detect::{self, SandboxSnapshot};
use crate::events::{GameEvent, LaunchFrom};
use crate::level::{LevelShape, PredShape, StepKind};
use crate::profile::{day_key, GameProfile, GameFeatures, MiniGameRecord, TeacherSettings};
use crate::review::{self, StreakMsg};
use crate::score::{self, attempt_from_log, stars, AttemptLog, StarMeta, Stars, XpCtx};
use bionet_lesson::Lesson;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BannerKind {
    Badge(BadgeCategory),
    Discovery,
    Rank,
    Streak,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub kind: BannerKind,
    pub title: String,
    pub text: String,
    pub badge: Option<String>,
    pub page: Option<u32>,
    /// Lesson for a "Try the level" button (discoveries).
    pub lesson: Option<String>,
}

/// The game part of a celebration (section 14.5).
#[derive(Clone, Debug, PartialEq)]
pub struct LevelResult {
    pub lesson: String,
    pub title: String,
    pub kind: Option<NodeKind>,
    pub finale: bool,
    pub stars: Stars,
    pub prev_best: u8,
    /// (criterion text, met).
    pub criteria: Vec<(String, bool)>,
    pub xp_before: u32,
    pub xp_after: u32,
    pub rank_before: usize,
    pub rank_after: usize,
    pub new_badges: Vec<String>,
    /// Next main-path node on the map (id, title).
    pub next: Option<(String, String)>,
    pub pages: Option<(u32, u32)>,
    pub from: LaunchFrom,
}

impl LevelResult {
    pub fn xp_gained(&self) -> u32 {
        self.xp_after.saturating_sub(self.xp_before)
    }
    pub fn is_boss(&self) -> bool {
        self.kind == Some(NodeKind::Boss)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
    LevelFinished { lesson: String, stars: u8 },
    BadgeEarned(String),
    RankUp(usize),
    Streak(StreakMsg),
}

/// What the lesson strip and HUD lines show for a level (section 14.5).
#[derive(Clone, Debug, PartialEq)]
pub struct LevelMeta {
    pub lesson: String,
    pub world: String,
    pub world_title: String,
    pub color: String,
    pub kind: NodeKind,
    pub number: usize,
    pub meta: StarMeta,
    pub preds_total: u32,
    pub criteria: Vec<String>,
    pub best_stars: u8,
    /// Stars still reachable by the running attempt (None when this lesson is not running).
    pub still: Option<u8>,
    pub hints_used: u32,
    pub pages: Option<(u32, u32)>,
}

pub fn resolve_enabled(t: &TeacherSettings, p: &GameProfile) -> bool {
    match t.game_features {
        GameFeatures::On => true,
        GameFeatures::Off => false,
        GameFeatures::StudentChoice => p.settings.game_features,
    }
}

pub struct Game {
    pub data: GameData,
    pub defaults: Defaults,
    pub ranks: Vec<Rank>,
    pub campaign: Campaign,
    pub catalog: BadgeCatalog,
    pub lessons: BTreeMap<String, Lesson>,
    pub shapes: BTreeMap<String, LevelShape>,
    /// Book sections as lesson id lists (tutorial/coverage.json), for `book_*` badges.
    pub sections: Vec<Vec<String>>,
    pub profile: GameProfile,
    pub read_only: bool,
    pub teacher: TeacherSettings,
    pub enabled: bool,
    pub log: Option<AttemptLog>,
    pub banners: VecDeque<Banner>,
    pub last_result: Option<LevelResult>,
    /// Profile changed since the last save.
    pub dirty: bool,
    /// Structural edit since the network was created or opened (section 11.3).
    pub sandbox_authored: bool,
    pub detect_last_s: f64,
    boss_ids: BTreeSet<String>,
}

/// World ids for the `skip_ahead` badge (enter W7 before W5).
const SKIP_TO: &str = "w7";
const SKIP_PAST: &str = "w5";

impl Game {
    /// `manifest` adds tutorial facts (prerequisites, minutes) for lesson ids; lessons without a file are
    /// "coming soon".
    pub fn new(data: GameData, lessons: Vec<Lesson>, manifest: &dyn Fn(&str) -> Option<LessonInfo>, profile: GameProfile) -> Game {
        let defaults = data.defaults();
        let ranks = data.ranks();
        let mut g = Game {
            data,
            defaults,
            ranks,
            campaign: Campaign::default(),
            catalog: BadgeCatalog::default(),
            lessons: BTreeMap::new(),
            shapes: BTreeMap::new(),
            sections: vec![],
            profile,
            read_only: false,
            teacher: TeacherSettings::default(),
            enabled: true,
            log: None,
            banners: VecDeque::new(),
            last_result: None,
            dirty: false,
            sandbox_authored: false,
            detect_last_s: f64::NEG_INFINITY,
            boss_ids: BTreeSet::new(),
        };
        g.set_lessons(lessons, manifest);
        g.enabled = resolve_enabled(&g.teacher, &g.profile);
        g
    }

    /// Rebuild campaign and catalog when the lesson list or the manifest changes.
    pub fn set_lessons(&mut self, lessons: Vec<Lesson>, manifest: &dyn Fn(&str) -> Option<LessonInfo>) {
        self.shapes = lessons.iter().map(|l| (l.id.clone(), LevelShape::from_lesson(l))).collect();
        self.lessons = lessons.into_iter().map(|l| (l.id.clone(), l)).collect();
        let shapes = &self.shapes;
        let info = |id: &str| -> Option<LessonInfo> {
            let s = shapes.get(id)?;
            let m = manifest(id).unwrap_or_default();
            Some(LessonInfo {
                title: if m.title.is_empty() { s.title.clone() } else { m.title },
                prerequisites: m.prerequisites,
                pages: m.pages.or(s.pages),
                steps: s.steps.len(),
                minutes: m.minutes,
                learning_goals: if m.learning_goals.is_empty() { s.learning_goals.clone() } else { m.learning_goals },
            })
        };
        self.campaign = Campaign::build(&self.data, &info);
        self.catalog = BadgeCatalog::build(&self.data, &self.campaign);
        self.boss_ids = self.campaign.boss_ids();
    }

    pub fn set_profile(&mut self, p: GameProfile, read_only: bool) {
        self.profile = p;
        self.read_only = read_only;
        self.log = None;
        self.banners.clear();
        self.last_result = None;
        self.dirty = false;
        self.enabled = resolve_enabled(&self.teacher, &self.profile);
    }

    pub fn set_teacher(&mut self, t: TeacherSettings) {
        self.teacher = t;
        self.enabled = resolve_enabled(&self.teacher, &self.profile);
    }

    pub fn xp(&self) -> u32 {
        let f = |b: &str| self.catalog.xp_of(b);
        score::xp(&self.profile, &XpCtx { table: &self.defaults.xp, boss_ids: &self.boss_ids, badge_xp: &f })
    }

    pub fn xp_of(&self, p: &GameProfile) -> u32 {
        let f = |b: &str| self.catalog.xp_of(b);
        score::xp(p, &XpCtx { table: &self.defaults.xp, boss_ids: &self.boss_ids, badge_xp: &f })
    }

    pub fn rank(&self) -> usize {
        score::rank_of(self.xp(), &self.ranks)
    }

    pub fn rank_title(&self, i: usize) -> &str {
        self.ranks.get(i).map_or("", |r| r.title.as_str())
    }

    pub fn boss_ids(&self) -> &BTreeSet<String> {
        &self.boss_ids
    }

    pub fn total_stars(&self) -> u32 {
        self.profile.levels.values().map(|r| r.best_stars as u32).sum()
    }

    pub fn star_meta(&self, lesson: &str) -> StarMeta {
        self.campaign.star_meta(lesson, &self.defaults)
    }

    pub fn criteria(&self, lesson: &str) -> Vec<String> {
        let meta = self.star_meta(lesson);
        let p = self.shapes.get(lesson).map_or(0, |s| s.count(StepKind::Prediction)) as u32;
        let mut v = vec![copy::CRIT_FINISHED.to_string()];
        v.push(if p == 0 {
            copy::CRIT_SCIENTIST_NONE.to_string()
        } else if p == 1 {
            copy::CRIT_SCIENTIST_ONE.to_string()
        } else {
            copy::fill(copy::CRIT_SCIENTIST, &[("k", &meta.preds_needed(p).to_string()), ("p", &p.to_string())])
        });
        let mut master = if meta.hint_allowance == 0 { copy::CRIT_MASTER_NONE.to_string() } else { copy::plural(meta.hint_allowance, copy::CRIT_MASTER_ONE, copy::CRIT_MASTER) }.replace("{h}", &meta.hint_allowance.to_string());
        for m in &meta.master_extra {
            let extra = match m {
                MasterExtra::MaxRuns { step, n } => copy::fill(copy::CRIT_MAX_RUNS, &[("step", step), ("n", &n.to_string())]),
                MasterExtra::MaxTotalRuns { n } => copy::fill(copy::CRIT_MAX_TOTAL_RUNS, &[("n", &n.to_string())]),
                MasterExtra::Bonus { id } => {
                    let text = self.campaign.node(lesson).and_then(|(_, n)| n.spec.bonus.iter().find(|b| b.id == *id)).map(|b| b.text.clone()).unwrap_or_else(|| id.clone());
                    copy::fill(copy::CRIT_BONUS, &[("text", &text)])
                }
            };
            master.push_str(". ");
            master.push_str(&extra);
        }
        v.push(master);
        v
    }

    pub fn level_meta(&self, lesson: &str) -> Option<LevelMeta> {
        let (w, n) = self.campaign.node(lesson)?;
        if !n.kind.is_lesson() {
            return None;
        }
        let meta = self.star_meta(lesson);
        let shape = self.shapes.get(lesson);
        let (still, hints_used) = match (&self.log, shape) {
            (Some(log), Some(s)) if log.lesson == lesson && log.completed.is_none() => (Some(score::still_reachable(log, s, &meta).count()), log.hints_used()),
            (Some(log), _) if log.lesson == lesson => (None, log.hints_used()),
            _ => (None, 0),
        };
        Some(LevelMeta {
            lesson: lesson.into(),
            world: w.id.clone(),
            world_title: w.title.clone(),
            color: w.color.clone(),
            kind: n.kind,
            number: n.number,
            preds_total: shape.map_or(0, |s| s.count(StepKind::Prediction)) as u32,
            criteria: self.criteria(lesson),
            meta,
            best_stars: self.profile.best_stars(lesson),
            still,
            hints_used,
            pages: n.info.as_ref().and_then(|i| i.pages),
        })
    }

    fn push_banner(&mut self, b: Banner) {
        if !self.enabled {
            return;
        }
        let badge = matches!(b.kind, BannerKind::Badge(_) | BannerKind::Discovery);
        if badge && self.profile.settings.reduce_banners {
            return;
        }
        if b.kind == BannerKind::Streak && !self.teacher.show_streaks {
            return;
        }
        self.banners.push_back(b);
    }

    fn streak_banners(&mut self, msgs: &[StreakMsg]) {
        for m in msgs {
            let text = match m {
                StreakMsg::Started => copy::STREAK_STARTED.to_string(),
                StreakMsg::Grew(n) => copy::fill(copy::STREAK_GREW, &[("n", &n.to_string())]),
                StreakMsg::Saved { days, covered } => copy::fill(if *covered == 1 { copy::STREAK_SAVED_ONE } else { copy::STREAK_SAVED }, &[("n", &days.to_string()), ("k", &covered.to_string())]),
                StreakMsg::Reset => copy::STREAK_RESET.to_string(),
                StreakMsg::EarnedFreeze => copy::STREAK_FREEZE.to_string(),
            };
            self.push_banner(Banner { kind: BannerKind::Streak, title: copy::STREAK_TITLE.into(), text, badge: None, page: None, lesson: None });
        }
    }

    fn touch_streak(&mut self, today: i64, notices: &mut Vec<Notice>) {
        let d = self.defaults.clone();
        let msgs = self.profile.streak.touch(today, &d);
        self.streak_banners(&msgs);
        notices.extend(msgs.into_iter().map(Notice::Streak));
    }

    fn check_badges(&mut self, detected: &BTreeSet<String>, events: &BTreeSet<String>, today: i64) -> Vec<String> {
        let ids = newly_earned(
            &self.profile,
            &self.catalog,
            &BadgeCtx { campaign: &self.campaign, data: &self.data, sections: &self.sections, detected, events },
        );
        award(&mut self.profile, &ids, today);
        for id in &ids {
            let Some(b) = self.catalog.get(id).cloned() else { continue };
            let discovery = b.category == BadgeCategory::Discovery;
            let mut text = b.desc.clone();
            if id == "kaboom" {
                text = format!("{text} {}", copy::KABOOM_NOTE);
            }
            let title = if discovery { copy::fill(copy::DISCOVERY_TITLE, &[("title", &b.title)]) } else { copy::fill(copy::BADGE_TITLE, &[("title", &b.title)]) };
            self.push_banner(Banner {
                kind: if discovery { BannerKind::Discovery } else { BannerKind::Badge(b.category) },
                title,
                text,
                badge: Some(id.clone()),
                page: b.page,
                lesson: b.lesson.clone(),
            });
        }
        ids
    }

    /// The only mutation entry point. `today` = `review::today_utc()` in the app.
    pub fn emit(&mut self, ev: GameEvent, now_s: f64, today: i64) -> Vec<Notice> {
        let xp0 = self.xp();
        let rank0 = score::rank_of(xp0, &self.ranks);
        let mut notices = Vec::new();
        let mut detected = BTreeSet::new();
        let mut events = BTreeSet::new();
        if let Some(log) = self.log.as_mut() {
            log.ingest(&ev, now_s);
        }
        match &ev {
            GameEvent::LessonStarted { lesson, from } => {
                if self.is_first_level_of(lesson, SKIP_TO) && self.campaign.world(SKIP_PAST).is_some_and(|w| !w.main_path().any(|n| self.profile.level_done(&n.id))) {
                    events.insert("skip_ahead".to_string());
                }
                let mut log = AttemptLog::new(lesson, *from, now_s);
                log.first_completion = self.profile.levels.get(lesson).is_none_or(|r| r.completions == 0);
                self.log = Some(log);
                self.last_result = None;
                let r = self.profile.levels.entry(lesson.clone()).or_default();
                r.attempts += 1;
                r.last_day = Some(today);
            }
            GameEvent::PredictionLocked { lesson, step, verdict: Some(ok) } | GameEvent::PredictionGraded { lesson, step, correct: ok, .. } => {
                self.profile.first_preds.entry(format!("{lesson}/{step}")).or_insert(*ok);
            }
            GameEvent::LessonCompleted { lesson, .. } => {
                if self.log.as_ref().is_some_and(|l| l.lesson == *lesson) {
                    self.finalize(lesson, today, xp0, rank0, &mut notices);
                }
            }
            GameEvent::QuizAnswered { lesson, index, correct } => {
                let key = format!("{lesson}/{index}");
                if let std::collections::btree_map::Entry::Vacant(e) = self.profile.first_quiz.entry(key) {
                    e.insert(*correct);
                    let iv = self.defaults.review_intervals.clone();
                    let c = self.profile.review.entry(review::quiz_item(lesson, *index)).or_insert_with(|| review::ReviewCard::new(0, today, &iv));
                    *c = review::ReviewCard { level: if *correct { 1 } else { 0 }, due: today + if *correct { iv[1] } else { iv[0] }, right: c.right, wrong: c.wrong };
                }
            }
            GameEvent::LessonLeft { lesson, .. } => {
                if self.log.as_ref().is_some_and(|l| l.lesson == *lesson) {
                    self.log = None;
                }
            }
            GameEvent::FigureViewed { figure } => {
                self.profile.codex.figures.entry(figure.clone()).or_default();
            }
            GameEvent::FigureReproduced { figure, passed, rmse } => {
                let f = self.profile.codex.figures.entry(figure.clone()).or_default();
                if *passed {
                    f.state = crate::profile::FigureState::Reproduced;
                    if rmse.is_some() && (f.rmse.is_none() || rmse < &f.rmse) {
                        f.rmse = *rmse;
                    }
                    events.insert("figure_match".to_string());
                }
            }
            GameEvent::EquationExplained { eq } => {
                self.profile.codex.equations.insert(eq.clone());
            }
            GameEvent::GlossaryOpened { term } => {
                self.profile.codex.glossary.insert(term.clone());
            }
            GameEvent::TableOpened { table } => {
                self.profile.codex.tables.insert(table.clone());
            }
            GameEvent::ErratumOpened { page } => {
                self.profile.codex.errata_viewed.insert(format!("p{page}"));
            }
            GameEvent::ExampleOpened { id } => {
                self.profile.detector_memory.examples_opened.insert(id.clone());
                self.sandbox_authored = false;
            }
            GameEvent::StructuralEdit => self.sandbox_authored = true,
            GameEvent::NetworkSaved => {
                if self.sandbox_authored {
                    events.insert("saver".to_string());
                }
            }
            GameEvent::EngineError { code } => {
                if detect::kaboom(&SandboxSnapshot { engine_error: Some(code.clone()), ..Default::default() }) {
                    detected.insert("kaboom".to_string());
                }
            }
            GameEvent::MiniGameSolved { id, first_try } => self.minigame_solved(id, *first_try, today),
            GameEvent::ReviewAnswered { item, correct } => {
                let iv = self.defaults.review_intervals.clone();
                if let Some(c) = self.profile.review.get_mut(item) {
                    c.answer(*correct, today, &iv);
                }
                let d = self.profile.review_log.entry(day_key(today)).or_default();
                d.answered += 1;
                d.right += *correct as u32;
            }
            GameEvent::ReviewSessionEnded { answered } => {
                if *answered >= 3 {
                    self.touch_streak(today, &mut notices);
                }
            }
            GameEvent::DailyExperimentSolved { lesson, step } => {
                let d = self.profile.daily.entry(day_key(today)).or_default();
                if !d.done {
                    d.done = true;
                    d.experiment = Some(format!("{lesson}/{step}"));
                    self.touch_streak(today, &mut notices);
                }
            }
            GameEvent::TimeTrialFinished { lesson, step, seconds } => {
                let spec = self.campaign.node(lesson).and_then(|(_, n)| n.spec.time_trial.iter().find(|t| t.step == *step).cloned());
                let r = self.profile.levels.entry(lesson.clone()).or_default();
                let best = r.trial_best_s.entry(step.clone()).or_insert(*seconds);
                *best = best.min(*seconds);
                if let Some(m) = spec.and_then(|t| t.medal_for(*seconds)) {
                    let e = r.trial_medals.entry(step.clone()).or_insert(m);
                    *e = (*e).max(m);
                }
            }
            _ => {}
        }
        let new = self.check_badges(&detected, &events, today);
        notices.extend(new.iter().cloned().map(Notice::BadgeEarned));
        self.after_change(xp0, rank0, today, &new, &mut notices);
        if !matches!(ev, GameEvent::StepEntered { .. }) {
            self.dirty = true;
        }
        notices
    }

    fn after_change(&mut self, xp0: u32, rank0: usize, today: i64, new: &[String], notices: &mut Vec<Notice>) {
        let xp1 = self.xp();
        if xp1 > xp0 {
            *self.profile.xp_log.entry(day_key(today)).or_default() += xp1 - xp0;
        }
        let rank1 = score::rank_of(xp1, &self.ranks);
        if let Some(r) = self.last_result.as_mut() {
            r.xp_after = xp1;
            r.rank_after = rank1;
            for b in new {
                if !r.new_badges.contains(b) {
                    r.new_badges.push(b.clone());
                }
            }
        }
        let _ = rank0;
        if rank1 > self.profile.seen_rank {
            self.profile.seen_rank = rank1;
            let rank = self.ranks[rank1].clone();
            self.push_banner(Banner { kind: BannerKind::Rank, title: copy::fill(copy::RANK_UP_TITLE, &[("rank", &rank.title)]), text: rank.text, badge: None, page: None, lesson: None });
            notices.push(Notice::RankUp(rank1));
        }
    }

    fn is_first_level_of(&self, lesson: &str, world: &str) -> bool {
        self.campaign.world(world).and_then(|w| w.levels().next()).is_some_and(|n| n.id == lesson)
    }

    fn minigame_solved(&mut self, id: &str, first_try: bool, today: i64) {
        let e = self.profile.minigames.entry(id.to_string()).or_default();
        if e.solved {
            return;
        }
        *e = MiniGameRecord { solved: true, first_try, day: today };
        let iv = self.defaults.review_intervals.clone();
        match self.data.minigames.get(id) {
            Some(MiniGameFile::SpotTheSlip(g)) => {
                self.profile.codex.errata.insert(format!("p{}", g.page));
                review::enter(&mut self.profile.review, review::slip_item(id), 1, today, &iv);
            }
            Some(MiniGameFile::Estimate(_)) => {
                review::enter(&mut self.profile.review, review::est_item(id), 1, today, &iv);
            }
            _ => {}
        }
    }

    fn finalize(&mut self, lesson: &str, today: i64, xp0: u32, rank0: usize, notices: &mut Vec<Notice>) {
        let Some(log) = self.log.clone() else { return };
        let node = self.campaign.node(lesson).map(|(w, n)| (w.id.clone(), n.clone()));
        let meta = self.star_meta(lesson);
        let bonus = node.as_ref().map(|(_, n)| n.spec.bonus.clone()).unwrap_or_default();
        let shape = self.shapes.get(lesson).cloned();
        let (attempt, st) = match &shape {
            Some(s) => {
                let a = attempt_from_log(&log, s, &bonus);
                let st = stars(&a, &meta);
                (a, st)
            }
            // Unknown lesson shape: completion is all we know.
            None => (score::LevelAttempt { completed: true, ..Default::default() }, Stars { finished: true, ..Default::default() }),
        };
        let r = self.profile.levels.entry(lesson.to_string()).or_default();
        let prev_best = r.best_stars;
        r.completions += 1;
        r.first_done_day.get_or_insert(today);
        r.last_day = Some(today);
        r.seconds_total += attempt.seconds;
        let rec = attempt.record(st);
        if r.best.as_ref().is_none_or(|b| rec.better_than(b)) {
            r.best = Some(rec);
        }
        r.best_stars = r.best_stars.max(st.count());
        r.clean |= attempt.clean();
        for (id, m) in &attempt.bonus {
            let e = r.medals.entry(id.clone()).or_insert(*m);
            *e = (*e).max(*m);
        }
        // Review deck (section 10.2).
        let iv = self.defaults.review_intervals.clone();
        if let Some(s) = &shape {
            for i in 0..s.quiz_len {
                review::enter(&mut self.profile.review, review::quiz_item(lesson, i), 0, today, &iv);
            }
            let wrong = log.wrong_preds();
            if !wrong.is_empty() {
                review::enter_wrong(&mut self.profile.review, review::myth_item(lesson), today, &iv);
            }
            for step in wrong {
                let numeric_ok = self.data.distractors_for(lesson, step).is_some();
                if matches!(s.step(step).and_then(|x| x.pred.as_ref()), Some(PredShape::Choice { .. })) || numeric_ok {
                    review::enter_wrong(&mut self.profile.review, review::pred_item(lesson, step), today, &iv);
                }
            }
        }
        // Further-reading card of the world, when its boss is done.
        if let Some((wid, n)) = &node {
            if n.kind == NodeKind::Boss && self.campaign.world(wid).is_some_and(|w: &CWorld| w.reading_card.is_some()) {
                self.profile.codex.reading.insert(wid.clone());
            }
        }
        self.touch_streak(today, notices);
        let criteria_txt = self.criteria(lesson);
        let met = [st.finished, st.scientist, st.master];
        let next = self.campaign.next_after(lesson, &self.profile).map(|n| (n.id.clone(), n.title.clone()));
        let title = self.campaign.node(lesson).map(|(_, n)| n.title.clone()).or_else(|| shape.as_ref().map(|s| s.title.clone())).unwrap_or_default();
        self.last_result = Some(LevelResult {
            lesson: lesson.into(),
            title,
            kind: node.as_ref().map(|(_, n)| n.kind),
            finale: node.as_ref().is_some_and(|(w, _)| w == "summit"),
            stars: st,
            prev_best,
            criteria: criteria_txt.into_iter().zip(met).collect(),
            xp_before: xp0,
            xp_after: xp0,
            rank_before: rank0,
            rank_after: rank0,
            new_badges: vec![],
            next,
            pages: node.as_ref().and_then(|(_, n)| n.info.as_ref().and_then(|i| i.pages)),
            from: log.from,
        });
        notices.push(Notice::LevelFinished { lesson: lesson.into(), stars: st.count() });
    }

    /// Run the sandbox detectors on a snapshot (section 11.1). Call on Pause, run end and every 2 s.
    pub fn sandbox_tick(&mut self, snap: &SandboxSnapshot, now_s: f64, today: i64) -> Vec<Notice> {
        self.detect_last_s = now_s;
        self.profile.detector_memory.observe(snap);
        let wanted: BTreeSet<String> = self.catalog.detector_ids().into_iter().filter(|id| !self.profile.badges.contains_key(*id)).map(|s| s.to_string()).collect();
        if wanted.is_empty() {
            return vec![];
        }
        let detected = detect::evaluate(snap, &self.profile.detector_memory, &wanted);
        if detected.is_empty() {
            return vec![];
        }
        let xp0 = self.xp();
        let rank0 = score::rank_of(xp0, &self.ranks);
        let new = self.check_badges(&detected, &BTreeSet::new(), today);
        let mut notices: Vec<Notice> = new.iter().cloned().map(Notice::BadgeEarned).collect();
        self.after_change(xp0, rank0, today, &new, &mut notices);
        self.dirty = true;
        notices
    }

    /// Due review items for today's session (capped by the teacher's / campaign's daily size).
    pub fn due_review(&self, today: i64) -> Vec<String> {
        let n = self.teacher.review_daily.clamp(3, 10) as usize;
        review::due_items(&self.profile.review, today, n)
    }

    pub fn review_question(&self, item: &str, today: i64) -> Option<review::ReviewQuestion> {
        let lessons = &self.lessons;
        let of = |id: &str| lessons.get(id);
        review::question_for(item, &of, &self.data, today)
    }

    /// Candidate daily experiment of `today`: a challenge step of a finished level.
    pub fn daily_experiment(&self, today: i64) -> Option<(String, String)> {
        let c: Vec<(String, String, i64)> = self
            .profile
            .levels
            .iter()
            .filter(|(_, r)| r.done())
            .filter_map(|(id, r)| self.shapes.get(id).map(|s| (id, r, s)))
            .flat_map(|(id, r, s)| s.steps.iter().filter(|st| st.kind == StepKind::Challenge).map(move |st| (id.clone(), st.id.clone(), r.last_day.unwrap_or(0))))
            .collect();
        review::pick_daily_experiment(&c, today)
    }

    pub fn daily_done(&self, today: i64) -> bool {
        self.profile.daily.get(&day_key(today)).is_some_and(|d| d.done)
    }
}
