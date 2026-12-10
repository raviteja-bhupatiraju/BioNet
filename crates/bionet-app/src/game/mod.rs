//! The game layer in the app (docs/plans/game.md section 14). The pure logic (stars, XP, ranks, badges,
//! review deck, detectors, profiles, exports) lives in `bionet-game-data` and is re-exported here; this
//! module owns the app glue: `GameState` on `BioNetApp`, the hook entry point `game_emit`, the sandbox
//! observer and snapshot, saving, `GameOut` application, and the screens under `ui`.
pub use bionet_game_data::{badges, campaign, data, detect, events, level, profile, review, score, session, sim, teacher};
pub use bionet_game_data::{Game, GameEvent, LaunchFrom, StepKind};

pub mod copy;
pub mod icons;
pub mod minigame;
pub mod seam;
pub mod snapshot;
pub mod ui;
#[cfg(feature = "mock")]
pub mod fixture;
#[cfg(feature = "mock")]
pub mod shots;
#[cfg(all(test, feature = "mock"))]
mod playthrough;

use crate::app::BioNetApp;
use crate::lesson::LessonEntry;
use crate::storage::Paths;
use bionet_game_data::campaign::{Availability, LessonInfo};
use bionet_game_data::profile::{GameProfile, ProfileIndex, ProfileStore};
use bionet_game_data::session::LevelResult;
use bionet_lesson::Lesson;

/// Seconds between debounced profile writes (section 13.8).
pub const SAVE_DEBOUNCE_S: f64 = 2.0;

/// What the game asks the app to do, applied after the frame's panels (section 14.3).
#[derive(Clone, Debug, PartialEq)]
pub enum GameOut {
    OpenLesson { id: String, step: Option<usize>, from: LaunchFrom },
    OpenReference { lesson: String, anchor: Option<String>, page: Option<u32> },
    OpenFigure { figure: String },
    Toast(String),
    Save,
}

/// Where a lesson entry comes from (plan section 14.3), derived from `LessonEntry.dir`: `game/...` for
/// bosses and labs, `tutorial/...` for the tutorial slot, else learn's `lessons/`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LessonSource {
    #[default]
    Builtin,
    Tutorial,
    Game,
}

pub fn lesson_source(e: &LessonEntry) -> LessonSource {
    if e.dir.starts_with("game/") {
        LessonSource::Game
    } else if e.dir.starts_with("tutorial/") {
        LessonSource::Tutorial
    } else {
        LessonSource::Builtin
    }
}

/// Screens of the game layer. `Closed` = the normal lab.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum GameScreen {
    #[default]
    Closed,
    Map,
    Profile,
    Cabinet(ui::cabinet::CabinetTab),
    Review(ui::review::ReviewSession),
    Teacher(ui::teacher::TeacherUi),
    MiniGame(minigame::MiniGameRun),
    Welcome(ui::profile::WelcomeDraft),
    Board(ui::profile::BoardUi),
}

/// What the sandbox observer remembers between frames (section 11.3).
#[derive(Clone, Debug, Default)]
pub struct SandboxObs {
    pub example: Option<usize>,
    pub doc_path: Option<std::path::PathBuf>,
    pub saved_rev: u64,
    pub undo_rev: u64,
    pub hash: Option<u64>,
    pub run_id: u64,
    pub was_running: bool,
    pub built_hash: Option<u64>,
}

pub struct GameState {
    pub core: Game,
    pub store: Option<ProfileStore>,
    pub index: ProfileIndex,
    pub screen: GameScreen,
    /// Launch source of the next `start_lesson` (consumed by the `LessonStarted` hook).
    pub pending_launch: Option<LaunchFrom>,
    pub outs: Vec<GameOut>,
    pub last_save_s: f64,
    pub map: ui::map::MapUi,
    /// Banner on screen: (banner, start time).
    pub banner: Option<(session::Banner, f64)>,
    /// Celebration animation start (game section).
    pub celebrate_start: Option<f64>,
    /// Imported student files (teacher view), merged by profile id.
    pub imports: Vec<teacher::StudentExport>,
    pub obs: SandboxObs,
    /// Other local profiles (read from disk when the profile, board or teacher screen opens).
    pub peers: Vec<GameProfile>,
    /// (lesson, step) of the daily experiment being played.
    pub daily_target: Option<(String, String)>,
    /// Number of tutorial lessons the campaign was last built with (rebuild when it changes).
    pub tutorial_lessons: usize,
    /// The game's own observer of learn's runner (same signals as the tutorial's, game plan 14.4).
    pub watcher: crate::tutorial::events::LessonWatcher,
    /// Entries of `tutorial.out` already forwarded.
    pub out_seen: usize,
    /// Key of the course decoration last written (written again only when it changes).
    pub decor_key: Option<(bool, u32, usize, usize)>,
    /// Folder the teacher view exports to (picked in its folder browser; None = the documents folder).
    pub export_dir: Option<std::path::PathBuf>,
    /// Toast when the profile is read-only was shown.
    read_only_noted: bool,
    /// The running Time Trial: (lesson, step, start time, still clean = no hint or answer shown).
    pub trial: Option<(String, String, f64, bool)>,
}

/// Sources of `game/**` (path relative to `game/`, text): embedded by build.rs, then files of
/// `$BIONET_GAME_DIR` replacing same-path ones (author override, like lessons).
pub fn game_sources() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = crate::embedded::GAME_SOURCES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect();
    if let Some(dir) = std::env::var_os("BIONET_GAME_DIR").filter(|s| !s.is_empty()) {
        let mut extra = Vec::new();
        collect_dir(std::path::Path::new(&dir), std::path::Path::new(&dir), &mut extra);
        for (p, s) in extra {
            match v.iter_mut().find(|(q, _)| *q == p) {
                Some(slot) => slot.1 = s,
                None => v.push((p, s)),
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

fn collect_dir(root: &std::path::Path, dir: &std::path::Path, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if p.is_dir() {
            collect_dir(root, &p, out);
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("json" | "md")) {
            if let (Ok(rel), Ok(text)) = (p.strip_prefix(root), std::fs::read_to_string(&p)) {
                out.push((rel.to_string_lossy().replace('\\', "/"), text));
            }
        }
    }
}

/// Boss and lab lessons of `game/**` as lesson entries (dir `game/<bosses|labs>/<id>`), gated exactly like
/// tutorial lessons: steps whose `meta.json` `requires` are unmet, or that use runner features the app lacks,
/// are hidden (T-D5, NEEDS GC3).
pub fn load_game_lessons(data: &bionet_game_data::GameData, catalog: &crate::catalog::Catalog, first_number: usize) -> Vec<LessonEntry> {
    let env = crate::tutorial::avail::GateEnv { catalog, instruments: &crate::tutorial::avail::INSTRUMENT_KINDS, julia: true };
    data.lesson_sources
        .iter()
        .enumerate()
        .map(|(i, (path, src))| {
            let dir = path.trim_end_matches("/lesson.json").to_string();
            let meta_path = format!("{dir}/meta.json");
            let meta = data.metas.iter().find(|(p, _)| *p == meta_path).and_then(|(_, t)| serde_json::from_str::<crate::tutorial::data::Meta>(t).ok());
            let files = crate::tutorial::data::LessonFiles {
                unit_dir: dir.clone(),
                lesson_json: Some(src.clone()),
                meta,
                reader: None,
                widgets: Default::default(),
                assets: Default::default(),
            };
            let g = crate::tutorial::avail::gate(&files, &env);
            let lesson = match (g.lesson, g.error) {
                (Some(l), _) => Ok(l),
                (None, Some(e)) => Err(e),
                (None, None) => Err(format!("needs {}", g.unmet.join(", "))),
            };
            LessonEntry { dir: format!("game/{dir}"), number: first_number + i, lesson }
        })
        .collect()
}

fn lessons_of(entries: &[LessonEntry]) -> Vec<Lesson> {
    entries.iter().filter_map(|e| e.lesson.as_ref().ok().cloned()).collect()
}

/// Tutorial facts (prerequisites, minutes) for the campaign. Until L-tutorial-ui merges there is no
/// manifest: `seam::manifest_info` returns None and lesson files alone describe levels.
fn manifest(id: &str) -> Option<LessonInfo> {
    seam::manifest_info(id)
}

impl GameState {
    /// Load `game/**`, append its boss and lab lessons to `lessons` (`source = Game`), and build the
    /// in-memory state (the profile store opens later, in `game_startup`).
    pub fn with_game_lessons(lessons: &mut Vec<LessonEntry>, catalog: &crate::catalog::Catalog) -> GameState {
        let data = bionet_game_data::GameData::load(&game_sources());
        for e in &data.errors {
            eprintln!("{e}");
        }
        let n = lessons.len();
        lessons.extend(load_game_lessons(&data, catalog, n + 1));
        GameState::from_data(data, lessons)
    }

    /// No disk I/O: a fresh in-memory profile (tests, headless scenes).
    pub fn headless(lessons: &[LessonEntry]) -> GameState {
        GameState::from_data(bionet_game_data::GameData::load(&game_sources()), lessons)
    }

    fn from_data(data: bionet_game_data::GameData, lessons: &[LessonEntry]) -> GameState {
        let today = review::today_utc();
        let core = Game::new(data, lessons_of(lessons), &manifest, GameProfile::new("p-000000", "Me", today));
        GameState {
            core,
            store: None,
            index: ProfileIndex::default(),
            screen: GameScreen::Closed,
            pending_launch: None,
            outs: Vec::new(),
            last_save_s: 0.0,
            map: ui::map::MapUi::default(),
            banner: None,
            celebrate_start: None,
            imports: Vec::new(),
            obs: SandboxObs::default(),
            peers: Vec::new(),
            daily_target: None,
            tutorial_lessons: usize::MAX,
            watcher: Default::default(),
            out_seen: 0,
            decor_key: None,
            export_dir: None,
            read_only_noted: false,
            trial: None,
        }
    }

    /// Open the profile store under the config folder (migrating learn's progress.json on first run).
    /// Returns the progress.json path of the active profile, for learn's progress (G-Q2).
    pub fn load(paths: &Paths, lessons: &[LessonEntry]) -> GameState {
        let mut g = GameState::headless(lessons);
        let Some(config) = paths.config.clone() else { return g };
        let store = ProfileStore::new(config).with_writer(crate::storage::write_atomic);
        let today = review::today_utc();
        let opened = store.open(today, profile::now_ns());
        if opened.migrated {
            // the tutorial's progress file moves into the first profile too (left in place, like progress.json)
            if let (Some(id), Ok(t)) = (opened.index.active.as_ref(), std::fs::read(store.config.join("tutorial.json"))) {
                let _ = crate::storage::write_atomic(&store.profile_dir(id).join("tutorial.json"), &t);
            }
        }
        g.index = opened.index;
        g.core.set_teacher(g.index.teacher.settings.clone());
        match opened.profile {
            Some(p) => g.core.set_profile(p, opened.read_only),
            // no welcome card at start (D3): Home asks for a name after the first lesson
            None => {}
        }
        g.store = Some(store);
        g
    }

    /// Profile chosen with `--profile <id>` (classroom shortcuts).
    pub fn select_profile(&mut self, id: &str) -> bool {
        let Some(store) = self.store.clone() else { return false };
        if !self.index.order.iter().any(|x| x == id) {
            return false;
        }
        self.save_now();
        let (p, ro) = store.load_profile(id, review::today_utc());
        self.index.active = Some(id.to_string());
        let _ = store.save_index(&self.index);
        self.core.set_profile(p, ro);
        self.read_only_noted = false;
        if matches!(self.screen, GameScreen::Welcome(_)) {
            self.screen = GameScreen::Closed;
        }
        true
    }

    /// Path of the active profile's learn/tutorial progress.json (None = no profile or no disk).
    pub fn progress_path(&self) -> Option<std::path::PathBuf> {
        let store = self.store.as_ref()?;
        let id = self.index.active.as_ref()?;
        Some(store.progress_path(id))
    }

    /// Re-read the other local profiles of this machine.
    pub fn refresh_peers(&mut self) {
        let Some(store) = &self.store else {
            self.peers.clear();
            return;
        };
        let today = review::today_utc();
        self.peers = self.index.order.iter().filter(|id| **id != self.core.profile.id).map(|id| store.load_profile(id, today).0).collect();
    }

    pub fn enabled(&self) -> bool {
        self.core.enabled
    }

    pub fn open(&mut self, s: GameScreen) {
        self.screen = s;
    }

    pub fn is_open(&self) -> bool {
        !matches!(self.screen, GameScreen::Closed)
    }

    /// Write the profile now when it changed (and is writable).
    pub fn save_now(&mut self) {
        if !self.core.dirty {
            return;
        }
        if self.core.read_only {
            if !self.read_only_noted {
                self.read_only_noted = true;
                self.outs.push(GameOut::Toast(copy::NEWER_PROFILE.into()));
            }
            self.core.dirty = false;
            return;
        }
        if let Some(store) = &self.store {
            if self.index.active.as_deref() == Some(self.core.profile.id.as_str()) {
                let _ = store.save_profile(&self.core.profile);
            }
        }
        self.core.dirty = false;
    }

    /// Debounced save: at most one write per `SAVE_DEBOUNCE_S`.
    pub fn save_tick(&mut self, now_s: f64) {
        if self.core.dirty && now_s - self.last_save_s >= SAVE_DEBOUNCE_S {
            self.last_save_s = now_s;
            self.save_now();
        }
    }

    pub fn save_index(&self) {
        if let Some(store) = &self.store {
            let _ = store.save_index(&self.index);
        }
    }

    /// The game part of the running lesson's celebration.
    pub fn result_for(&self, lesson: &str) -> Option<&LevelResult> {
        self.core.last_result.as_ref().filter(|r| r.lesson == lesson)
    }

    /// Decoration of L-tutorial-ui's course map (section 15.1).
    pub fn course_decor(&self) -> seam::CourseDecor {
        let mut d = seam::CourseDecor { show: self.core.enabled, ..Default::default() };
        for w in &self.core.campaign.worlds {
            let (earned, max) = ui::map::world_stars(w, &self.core.profile);
            if let Some(u) = w.unit {
                d.units.insert(u, seam::UnitDecor { world_title: Some(w.title.clone()), stars: (earned, max) });
            }
            let boss = w.boss().map(|b| (b.title.clone(), b.id.clone()));
            let last_level = w.levels().last().map(|n| n.id.clone());
            for n in w.levels() {
                let row = d.rows.entry(n.id.clone()).or_default();
                row.stars = Some(self.core.profile.best_stars(&n.id));
                if Some(&n.id) == last_level.as_ref() {
                    row.boss_after = boss.as_ref().map(|b| b.0.clone());
                    row.boss_id = boss.as_ref().map(|b| b.1.clone());
                }
            }
        }
        d
    }
}

impl BioNetApp {
    /// The single hook entry point: forwards to `Game::emit` with the frame time and today's UTC day.
    pub fn game_emit(&mut self, ev: GameEvent) {
        let today = review::today_utc();
        let daily = match (&ev, &self.game.daily_target) {
            (GameEvent::StepDone { lesson, step, .. }, Some((l, s))) if lesson == l && step == s => Some((l.clone(), s.clone())),
            _ => None,
        };
        if matches!(ev, GameEvent::LessonLeft { .. }) {
            self.game.daily_target = None;
        }
        let trial = self.trial_clock(&ev);
        self.game.core.emit(ev, self.now_s, today);
        if let Some(t) = trial {
            self.game.core.emit(t, self.now_s, today);
        }
        if let Some((lesson, step)) = daily {
            self.game.daily_target = None;
            self.game.core.emit(GameEvent::DailyExperimentSolved { lesson, step }, self.now_s, today);
        }
    }

    /// Time Trials (class setting "Time Trials"): entering a timed challenge step starts the clock, a hint or an
    /// answer makes the attempt untimed, finishing the step clean returns the `TimeTrialFinished` event.
    fn trial_clock(&mut self, ev: &GameEvent) -> Option<GameEvent> {
        let same = |t: &Option<(String, String, f64, bool)>, l: &str, s: &str| t.as_ref().is_some_and(|t| t.0 == l && t.1 == s);
        match ev {
            GameEvent::StepEntered { lesson, step } => {
                let timed = self.game.core.teacher.timed_modes && self.game.core.campaign.node(lesson).is_some_and(|(_, n)| n.spec.time_trial.iter().any(|t| t.step == *step));
                self.game.trial = timed.then(|| (lesson.clone(), step.clone(), self.now_s, true));
                None
            }
            GameEvent::HintShown { lesson, step, .. } | GameEvent::AnswerShown { lesson, step, .. } => {
                if same(&self.game.trial, lesson, step) {
                    if let Some(t) = self.game.trial.as_mut() {
                        t.3 = false;
                    }
                }
                None
            }
            GameEvent::StepDone { lesson, step, .. } if same(&self.game.trial, lesson, step) => {
                let (l, s, start, clean) = self.game.trial.take()?;
                clean.then(|| GameEvent::TimeTrialFinished { lesson: l, step: s, seconds: (self.now_s - start).max(0.0) })
            }
            GameEvent::LessonLeft { .. } => {
                self.game.trial = None;
                None
            }
            _ => None,
        }
    }

    /// The title of step `step` of lesson `lesson` (game, lesson or tutorial id); the id with spaces when unknown.
    pub fn game_step_title(&self, lesson: &str, step: &str) -> String {
        let from_entries = self.lessons.iter().filter_map(|e| e.lesson.as_ref().ok()).find(|l| l.id == lesson).and_then(|l| l.step(step)).map(|s| s.title.clone());
        from_entries.unwrap_or_else(|| crate::tutorial::notes::step_titles(&self.tutorial.data, lesson, &[step.to_string()]).remove(0))
    }

    /// Lesson availability as the map and the course list compute it (tutorial section 10.8). Uses
    /// L-tutorial-ui's `lesson_availability` once merged (`seam::lesson_availability`).
    pub fn game_availability(&self, lesson_id: &str) -> Availability {
        seam::lesson_availability(self, lesson_id)
    }

    /// Start a lesson by id, remembering where it was launched from.
    /// The map (or any game screen) closes first and the launch source is recorded before the lesson starts, for
    /// tutorial lessons too (they start through `tutorial::open_lesson`, which reports `LessonStarted` at once).
    pub fn game_open_lesson(&mut self, id: &str, step: Option<usize>, from: LaunchFrom) {
        self.request(crate::filemenu::PendingAction::GameLesson { id: id.to_string(), step, from });
    }

    pub(crate) fn game_open_lesson_now(&mut self, id: &str, step: Option<usize>, from: LaunchFrom) {
        let tutorial = seam::is_tutorial_lesson(self, id);
        let entry = self.lessons.iter().position(|e| e.lesson.as_ref().is_ok_and(|l| l.id == id));
        if !tutorial && entry.is_none() {
            self.toast(copy::LEVEL_MISSING);
            return;
        }
        self.game.pending_launch = Some(from);
        self.game.screen = GameScreen::Closed;
        if tutorial {
            crate::tutorial::open_lesson_now(self, id, step, false);
            return;
        }
        let Some(entry) = entry else { return };
        if self.start_lesson(entry).is_ok() {
            if let Some(i) = step {
                self.fast_forward_lesson(i);
            }
        }
    }

    /// Open the teacher view (Help menu, and the map's "More" menu); it asks for the PIN first.
    pub fn game_open_teacher(&mut self) {
        ui::apply(self, vec![ui::Action::Open(GameScreen::Teacher(ui::teacher::TeacherUi::default()))]);
    }

    /// Apply queued `GameOut`s (after the frame's panels).
    pub fn game_apply_outs(&mut self) {
        for o in std::mem::take(&mut self.game.outs) {
            match o {
                GameOut::OpenLesson { id, step, from } => self.game_open_lesson(&id, step, from),
                GameOut::OpenReference { lesson, anchor, page } => {
                    self.game_emit(GameEvent::ReferenceOpened { lesson: lesson.clone(), anchor: anchor.clone() });
                    seam::open_reference(self, &lesson, anchor.as_deref(), page);
                }
                GameOut::OpenFigure { figure } => seam::open_figure(self, &figure),
                // no game toasts over a lesson (D3); they stay in Help > Recent messages
                GameOut::Toast(t) if self.lesson.is_some() => self.log_message_only(t),
                GameOut::Toast(t) => self.toast(t),
                GameOut::Save => self.game.save_now(),
            }
        }
    }

    /// Per-frame game work: observe the sandbox, run detectors when due, save, draw the game screens,
    /// banners, and apply `GameOut`s. Called once per frame after the canvas and overlays.
    pub fn game_frame(&mut self, ctx: &egui::Context) {
        self.game_forward_tutorial();
        if self.game.tutorial_lessons != self.tutorial.gated.len() {
            self.game_refresh_lessons();
        }
        let key = (self.game.enabled(), self.game.core.total_stars(), self.game.core.campaign.worlds.len(), self.game.core.profile.levels.len());
        // no stars on the course map (D3): the decor stays hidden
        if self.game.decor_key != Some(key) && !self.game.core.campaign.worlds.is_empty() {
            self.game.decor_key = Some(key);
            let mut decor = self.game.course_decor();
            decor.show = false;
            self.tutorial.decor = Some(decor);
        }
        let skip = ui::strip::skip_reflection_id();
        if ctx.data(|d| d.get_temp::<bool>(skip)).unwrap_or(false) {
            ctx.data_mut(|d| d.remove::<bool>(skip));
            self.game_skip_reflection();
        }
        snapshot::observe(self);
        snapshot::tick_detectors(self);
        let now = self.now_s;
        self.game.save_tick(now);
        ui::frame(self, ctx);
        self.game_apply_outs();
    }

    /// Switch learn's progress to the active profile's folder (G-Q2).
    pub fn game_sync_progress_path(&mut self) {
        if let Some(p) = self.game.progress_path() {
            self.paths.profile = self.game.index.active.clone();
            // the tutorial's own progress moves with the profile (NEEDS TU7)
            let tut = p.with_file_name("tutorial.json");
            self.tutorial.store = crate::tutorial::progress::TutorialStore::load(Some(&tut));
            self.tutorial.store_path = Some(tut);
            self.progress = crate::storage::read_json(Some(&p));
            let today = review::today_utc();
            let done: Vec<String> = self.progress.lessons.iter().filter(|(_, e)| e.completed).map(|(k, _)| k.clone()).collect();
            if self.game.core.profile.sync_from_progress(done.iter().map(|s| s.as_str()), today) {
                self.game.core.dirty = true;
            }
        }
    }

    /// Startup: open the profile store, switch learn's progress to the active profile, apply `--profile`.
    pub fn game_startup(&mut self, profile: Option<&str>) {
        self.game = GameState::load(&self.paths, &self.lessons);
        self.game_refresh_lessons();
        if let Some(id) = profile {
            if !self.game.select_profile(id) {
                self.toast(copy::fill(copy::NO_SUCH_PROFILE, &[("id", id)]));
            }
        }
        self.game_sync_progress_path();
    }

    /// Settings > Reset all progress (`BioNetApp::reset_all_progress`): also resets the active profile's game file.
    pub fn game_reset_profile(&mut self) {
        if let Some(store) = self.game.store.clone() {
            store.reset(&mut self.game.core.profile);
        } else {
            let p = &self.game.core.profile;
            let fresh = GameProfile { id: p.id.clone(), nickname: p.nickname.clone(), avatar: p.avatar.clone(), class_code: p.class_code.clone(), created_day: p.created_day, settings: p.settings.clone(), ..Default::default() };
            self.game.core.profile = fresh;
        }
        self.game.core.log = None;
        self.game.core.last_result = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_sources_sorted_and_relative() {
        let v = game_sources();
        assert!(v.windows(2).all(|w| w[0].0 <= w[1].0));
        assert!(v.iter().all(|(p, _)| !p.starts_with('/') && !p.starts_with("game/")));
    }

    #[test]
    fn headless_state_has_no_store() {
        let g = GameState::headless(&[]);
        assert!(g.store.is_none());
        assert!(g.progress_path().is_none());
        assert!(!g.is_open());
    }

    #[test]
    fn load_creates_store_without_a_welcome_card() {
        let d = std::env::temp_dir().join(format!("bionet-game-app-{}-welcome", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let paths = Paths { config: Some(d.clone()), ..Default::default() };
        let g = GameState::load(&paths, &[]);
        assert!(g.store.is_some());
        assert!(!g.is_open(), "no welcome card at start (D3)");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn load_migrates_old_progress() {
        let d = std::env::temp_dir().join(format!("bionet-game-app-{}-migrate", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("progress.json"), r#"{"lessons":{"bionet.lesson.00_basics":{"completed":true,"steps_done":7,"steps_total":7}}}"#).unwrap();
        let paths = Paths { config: Some(d.clone()), ..Default::default() };
        let g = GameState::load(&paths, &[]);
        assert_eq!(g.core.profile.nickname, "Me");
        assert_eq!(g.core.profile.best_stars("bionet.lesson.00_basics"), 1);
        assert!(g.progress_path().unwrap().is_file());
        assert!(!matches!(g.screen, GameScreen::Welcome(_)));
        let _ = std::fs::remove_dir_all(&d);
    }
}
