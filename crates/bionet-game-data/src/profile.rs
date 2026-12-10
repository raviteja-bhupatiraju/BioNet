//! Learner data (section 13.8): `profiles.json` (ProfileIndex), and per profile a folder with learn's
//! `progress.json` (schema unchanged) and `game.json` (GameProfile). Local only, versioned, written
//! atomically. Migration v0 -> v1 copies the old `<config>/progress.json` into the first profile.
use crate::data::Medal;
use crate::detect::DetectorMemory;
use crate::review::{ReviewCard, Streak};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const PROFILE_VERSION: u32 = 1;
pub const INDEX_VERSION: u32 = 1;
pub const NICKNAME_MAX: usize = 24;
pub const CLASS_CODE_MAX: usize = 12;
pub const AVATAR_COLORS: u8 = 8;
pub const AVATAR_SHAPES: &[&str] = &["neuron", "synapse", "axon", "spike", "star", "wave"];

// ---------------------------------------------------------------------------------------------
// profiles.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileIndex {
    pub version: u32,
    pub active: Option<String>,
    pub order: Vec<String>,
    pub teacher: Teacher,
    pub imports: Vec<ImportRef>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for ProfileIndex {
    fn default() -> Self {
        ProfileIndex { version: INDEX_VERSION, active: None, order: vec![], teacher: Teacher::default(), imports: vec![], extra: Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Teacher {
    pub pin_hash: Option<String>,
    pub salt: Option<String>,
    pub settings: TeacherSettings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameFeatures {
    On,
    Off,
    #[default]
    StudentChoice,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeacherSettings {
    pub game_features: GameFeatures,
    pub board_enabled: bool,
    pub show_streaks: bool,
    pub timed_modes: bool,
    pub highlight_world: Option<String>,
    /// Path stage the teacher points the class at (redesign: replaces the world highlight on Home).
    pub highlight_stage: Option<String>,
    pub review_daily: u32,
}

impl Default for TeacherSettings {
    fn default() -> Self {
        TeacherSettings {
            game_features: GameFeatures::StudentChoice,
            board_enabled: false,
            show_streaks: true,
            timed_modes: true,
            highlight_world: None,
            highlight_stage: None,
            review_daily: 5,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportRef {
    pub profile_id: String,
    pub file_day: i64,
    /// Relative to the config folder ("imports/p-....json").
    pub path: String,
}

// ---------------------------------------------------------------------------------------------
// game.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Avatar {
    /// Index into the population palette (0..8).
    pub color: u8,
    pub shape: String,
}

impl Default for Avatar {
    fn default() -> Self {
        Avatar { color: 0, shape: "neuron".into() }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileSettings {
    pub game_features: bool,
    pub show_on_board: bool,
    pub timed_modes: bool,
    pub reduce_banners: bool,
}

impl Default for ProfileSettings {
    fn default() -> Self {
        ProfileSettings { game_features: true, show_on_board: false, timed_modes: false, reduce_banners: false }
    }
}

/// The best attempt of a level (section 4.2).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BestRecord {
    pub finished: bool,
    pub scientist: bool,
    pub master: bool,
    pub hints_used: u32,
    pub answers_shown: u32,
    pub preds_right: u32,
    pub preds_total: u32,
    pub runs_total: u32,
    pub seconds: f64,
}

impl BestRecord {
    pub fn stars(&self) -> u8 {
        self.finished as u8 + self.scientist as u8 + self.master as u8
    }
    /// Better = more stars, then fewer hints, then fewer runs.
    pub fn better_than(&self, other: &BestRecord) -> bool {
        (self.stars(), std::cmp::Reverse(self.hints_used), std::cmp::Reverse(self.runs_total))
            > (other.stars(), std::cmp::Reverse(other.hints_used), std::cmp::Reverse(other.runs_total))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LevelRecord {
    pub best_stars: u8,
    pub best: Option<BestRecord>,
    /// Times the level was started.
    pub attempts: u32,
    pub completions: u32,
    pub first_done_day: Option<i64>,
    pub last_day: Option<i64>,
    pub seconds_total: f64,
    /// Best medal per bonus objective id.
    pub medals: BTreeMap<String, Medal>,
    /// Best Time Trial time per challenge step.
    pub trial_best_s: BTreeMap<String, f64>,
    /// Best Time Trial medal per challenge step.
    pub trial_medals: BTreeMap<String, Medal>,
    /// Some completed attempt used no hints and no answers.
    pub clean: bool,
    /// Created from learn's progress.json (completed before the game recorded details).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub from_progress: bool,
}

impl LevelRecord {
    pub fn done(&self) -> bool {
        self.best_stars >= 1
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MiniGameRecord {
    pub solved: bool,
    pub first_try: bool,
    pub day: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BadgeRecord {
    pub day: i64,
    /// Shown to the learner (banner or cabinet).
    pub seen: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigureState {
    #[default]
    Viewed,
    Reproduced,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FigureRecord {
    pub state: FigureState,
    pub rmse: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Codex {
    pub glossary: BTreeSet<String>,
    pub figures: BTreeMap<String, FigureRecord>,
    pub equations: BTreeSet<String>,
    pub tables: BTreeSet<String>,
    /// Slips spotted (solved spot_the_slip items), as "p<page>".
    pub errata: BTreeSet<String>,
    /// Correction boxes opened in the Reference, as "p<page>".
    pub errata_viewed: BTreeSet<String>,
    /// World ids whose further-reading card was collected.
    pub reading: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewDay {
    pub right: u32,
    pub answered: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DailyRecord {
    /// "lesson id/step id" of the daily experiment.
    pub experiment: Option<String>,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameProfile {
    pub version: u32,
    pub id: String,
    pub nickname: String,
    pub avatar: Avatar,
    pub class_code: String,
    pub created_day: i64,
    pub settings: ProfileSettings,
    pub levels: BTreeMap<String, LevelRecord>,
    /// "lesson/step" -> right on the first-ever lock.
    pub first_preds: BTreeMap<String, bool>,
    /// "lesson/index" -> right on the first-ever click.
    pub first_quiz: BTreeMap<String, bool>,
    pub minigames: BTreeMap<String, MiniGameRecord>,
    pub badges: BTreeMap<String, BadgeRecord>,
    pub detector_memory: DetectorMemory,
    pub codex: Codex,
    pub review: BTreeMap<String, ReviewCard>,
    /// Review answers per day (right, answered).
    pub review_log: BTreeMap<String, ReviewDay>,
    pub daily: BTreeMap<String, DailyRecord>,
    pub streak: Streak,
    /// Increase of xp() per day (never summed for the total, G-D5).
    pub xp_log: BTreeMap<String, u32>,
    /// Highest rank index announced.
    pub seen_rank: usize,
    /// Keys written by a newer app, kept on save.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Default for GameProfile {
    fn default() -> Self {
        GameProfile {
            version: PROFILE_VERSION,
            id: String::new(),
            nickname: String::new(),
            avatar: Avatar::default(),
            class_code: String::new(),
            created_day: 0,
            settings: ProfileSettings::default(),
            levels: BTreeMap::new(),
            first_preds: BTreeMap::new(),
            first_quiz: BTreeMap::new(),
            minigames: BTreeMap::new(),
            badges: BTreeMap::new(),
            detector_memory: DetectorMemory::default(),
            codex: Codex::default(),
            review: BTreeMap::new(),
            review_log: BTreeMap::new(),
            daily: BTreeMap::new(),
            streak: Streak::default(),
            xp_log: BTreeMap::new(),
            seen_rank: 0,
            extra: Default::default(),
        }
    }
}

impl GameProfile {
    pub fn new(id: &str, nickname: &str, today: i64) -> GameProfile {
        GameProfile { id: id.into(), nickname: clean_nickname(nickname), created_day: today, ..Default::default() }
    }

    pub fn best_stars(&self, lesson: &str) -> u8 {
        self.levels.get(lesson).map_or(0, |r| r.best_stars)
    }

    pub fn level_done(&self, lesson: &str) -> bool {
        self.best_stars(lesson) >= 1
    }

    /// Lessons completed in learn's progress without a game record get 1 star (section 14.6).
    /// Returns true when something changed.
    pub fn sync_from_progress<'a>(&mut self, completed: impl IntoIterator<Item = &'a str>, today: i64) -> bool {
        let mut changed = false;
        for id in completed {
            let r = self.levels.entry(id.to_string()).or_default();
            if r.best_stars == 0 {
                r.best_stars = 1;
                r.completions = r.completions.max(1);
                r.first_done_day.get_or_insert(today);
                r.best.get_or_insert(BestRecord { finished: true, ..Default::default() });
                r.from_progress = true;
                changed = true;
            }
        }
        changed
    }

    /// Last active day (any level played, review answered or xp gained).
    pub fn last_active_day(&self) -> Option<i64> {
        let lv = self.levels.values().filter_map(|r| r.last_day).max();
        let rv = self.review_log.keys().filter_map(|k| k.parse().ok()).max();
        let xp = self.xp_log.keys().filter_map(|k| k.parse().ok()).max();
        [lv, rv, xp].into_iter().flatten().max()
    }
}

/// Map key of a day number. Day maps use string keys: serde cannot read integer map keys inside a
/// struct with a flattened field (`extra`).
pub fn day_key(day: i64) -> String {
    day.to_string()
}

pub fn clean_nickname(s: &str) -> String {
    let t: String = s.trim().chars().filter(|c| !c.is_control()).take(NICKNAME_MAX).collect();
    if t.is_empty() {
        "Player 1".into()
    } else {
        t
    }
}

/// Letters, digits and '-', at most 12 characters.
pub fn clean_class_code(s: &str) -> String {
    s.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(CLASS_CODE_MAX).collect()
}

// ---------------------------------------------------------------------------------------------
// ids, hashing
// ---------------------------------------------------------------------------------------------

pub fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn now_ns() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0)
}

/// `p-` + 6 hex digits from splitmix64(seed).
pub fn new_profile_id(seed: u64) -> String {
    format!("p-{:06x}", splitmix64(seed) & 0xFF_FFFF)
}

pub fn new_salt(seed: u64) -> String {
    format!("{:016x}", splitmix64(seed ^ 0x5A17))
}

/// FNV-1a-64 of PIN + salt, hex (section 12.4: keeps students out by accident, not strong security).
pub fn pin_hash(pin: &str, salt: &str) -> String {
    format!("{:016x}", fnv1a64(format!("{pin}{salt}").as_bytes()))
}

/// 4 to 8 digits.
pub fn pin_valid(pin: &str) -> bool {
    (4..=8).contains(&pin.len()) && pin.chars().all(|c| c.is_ascii_digit())
}

impl Teacher {
    pub fn has_pin(&self) -> bool {
        self.pin_hash.is_some()
    }
    pub fn set_pin(&mut self, pin: &str, seed: u64) -> bool {
        if !pin_valid(pin) {
            return false;
        }
        let salt = new_salt(seed);
        self.pin_hash = Some(pin_hash(pin, &salt));
        self.salt = Some(salt);
        true
    }
    pub fn verify(&self, pin: &str) -> bool {
        match (&self.pin_hash, &self.salt) {
            (Some(h), Some(s)) => pin_hash(pin, s) == *h,
            _ => false,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Migration and file I/O
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Migrated {
    /// Parsed; `read_only` when the file was written by a newer app (version > PROFILE_VERSION).
    Ok { profile: GameProfile, read_only: bool },
    Invalid(String),
}

/// Parse a `game.json`. Handles v1 (and files without a version, read as v1). Unknown keys are kept in
/// `extra`. A higher version opens read-only (toast `copy::NEWER_PROFILE`).
pub fn migrate(json: &str) -> Migrated {
    let v: serde_json::Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(e) => return Migrated::Invalid(e.to_string()),
    };
    let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(PROFILE_VERSION as u64) as u32;
    match serde_json::from_value::<GameProfile>(v) {
        Ok(mut p) => {
            let read_only = version > PROFILE_VERSION;
            if !read_only {
                p.version = PROFILE_VERSION;
            }
            Migrated::Ok { profile: p, read_only }
        }
        Err(e) => Migrated::Invalid(e.to_string()),
    }
}

/// Completed lesson ids of a learn/tutorial `progress.json` (schema: `{"lessons": {id: {"completed": bool, ...}}}`).
pub fn completed_in_progress(json: &str) -> Vec<String> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return vec![] };
    let Some(m) = v.get("lessons").and_then(|l| l.as_object()) else { return vec![] };
    m.iter().filter(|(_, e)| e.get("completed").and_then(|c| c.as_bool()) == Some(true)).map(|(k, _)| k.clone()).collect()
}

/// Writes `bytes` to `path` atomically. The app passes learn's `storage::write_atomic`.
pub type WriteFn = fn(&Path, &[u8]) -> std::io::Result<()>;

/// Same algorithm as learn's `storage::write_atomic` (temp file in the same folder, sync, rename),
/// for users of this crate without the app (checker, tools).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// The profile folders under the config directory.
#[derive(Clone, Debug)]
pub struct ProfileStore {
    pub config: PathBuf,
    pub write: WriteFn,
}

/// What `ProfileStore::open` found.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    pub index: ProfileIndex,
    /// The active profile, if any profile exists.
    pub profile: Option<GameProfile>,
    pub read_only: bool,
    /// A v0 -> v1 migration ran (progress.json copied into a new profile `Me`).
    pub migrated: bool,
}

impl ProfileStore {
    pub fn new(config: impl Into<PathBuf>) -> ProfileStore {
        ProfileStore { config: config.into(), write: write_atomic }
    }
    pub fn with_writer(mut self, w: WriteFn) -> ProfileStore {
        self.write = w;
        self
    }
    pub fn index_path(&self) -> PathBuf {
        self.config.join("profiles.json")
    }
    pub fn old_progress_path(&self) -> PathBuf {
        self.config.join("progress.json")
    }
    pub fn profile_dir(&self, id: &str) -> PathBuf {
        self.config.join("profiles").join(id)
    }
    pub fn progress_path(&self, id: &str) -> PathBuf {
        self.profile_dir(id).join("progress.json")
    }
    pub fn game_path(&self, id: &str) -> PathBuf {
        self.profile_dir(id).join("game.json")
    }
    pub fn imports_dir(&self) -> PathBuf {
        self.config.join("imports")
    }

    fn write_json<T: Serialize>(&self, path: &Path, v: &T) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(v).map_err(std::io::Error::other)?;
        (self.write)(path, s.as_bytes())
    }

    pub fn save_index(&self, idx: &ProfileIndex) -> std::io::Result<()> {
        self.write_json(&self.index_path(), idx)
    }

    pub fn save_profile(&self, p: &GameProfile) -> std::io::Result<()> {
        self.write_json(&self.game_path(&p.id), p)
    }

    pub fn load_index(&self) -> Option<ProfileIndex> {
        let s = std::fs::read_to_string(self.index_path()).ok()?;
        serde_json::from_str(&s).ok()
    }

    /// Missing file -> a fresh profile with that id. Unreadable -> fresh profile, read-only (never
    /// overwrite data we could not parse).
    pub fn load_profile(&self, id: &str, today: i64) -> (GameProfile, bool) {
        match std::fs::read_to_string(self.game_path(id)) {
            Err(_) => (GameProfile::new(id, "Player 1", today), false),
            Ok(s) => match migrate(&s) {
                Migrated::Ok { mut profile, read_only } => {
                    if profile.id.is_empty() {
                        profile.id = id.to_string();
                    }
                    (profile, read_only)
                }
                Migrated::Invalid(_) => (GameProfile::new(id, "Player 1", today), true),
            },
        }
    }

    /// Learn/tutorial progress of a profile, raw JSON (None if missing).
    pub fn read_progress(&self, id: &str) -> Option<String> {
        std::fs::read_to_string(self.progress_path(id)).ok()
    }

    /// Open the store. No `profiles.json`:
    /// - with an old `<config>/progress.json`: create profile `Me`, copy progress.json into its folder
    ///   (old file left untouched), derive 1 star per completed lesson (v0 -> v1);
    /// - else: no profile yet (the app shows the welcome card).
    pub fn open(&self, today: i64, seed: u64) -> Opened {
        if let Some(index) = self.load_index() {
            let active = index.active.clone().or_else(|| index.order.first().cloned());
            let (profile, read_only) = match &active {
                Some(id) => {
                    let (p, ro) = self.load_profile(id, today);
                    (Some(p), ro)
                }
                None => (None, false),
            };
            return Opened { index, profile, read_only, migrated: false };
        }
        let Ok(old) = std::fs::read_to_string(self.old_progress_path()) else {
            return Opened { index: ProfileIndex::default(), profile: None, read_only: false, migrated: false };
        };
        let (index, profile) = self.migrate_v0(&old, today, seed);
        Opened { index, profile: Some(profile), read_only: false, migrated: true }
    }

    fn migrate_v0(&self, old_progress: &str, today: i64, seed: u64) -> (ProfileIndex, GameProfile) {
        let id = new_profile_id(seed);
        let mut p = GameProfile::new(&id, "Me", today);
        let completed = completed_in_progress(old_progress);
        p.sync_from_progress(completed.iter().map(|s| s.as_str()), today);
        let _ = (self.write)(&self.progress_path(&id), old_progress.as_bytes());
        let _ = self.save_profile(&p);
        let index = ProfileIndex { active: Some(id.clone()), order: vec![id], ..Default::default() };
        let _ = self.save_index(&index);
        (index, p)
    }

    /// Create a profile, make it active, save both files. Returns the new profile.
    pub fn create(&self, index: &mut ProfileIndex, nickname: &str, avatar: Avatar, class_code: &str, today: i64, seed: u64) -> GameProfile {
        let mut s = seed;
        let mut id = new_profile_id(s);
        while index.order.contains(&id) {
            s = s.wrapping_add(1);
            id = new_profile_id(s);
        }
        let mut p = GameProfile::new(&id, nickname, today);
        p.avatar = avatar;
        p.class_code = clean_class_code(class_code);
        index.order.push(id.clone());
        index.active = Some(id);
        let _ = self.save_profile(&p);
        let _ = self.save_index(index);
        p
    }

    /// Remove a profile folder and its index entry. The next profile in order becomes active.
    pub fn remove(&self, index: &mut ProfileIndex, id: &str) {
        index.order.retain(|x| x != id);
        if index.active.as_deref() == Some(id) {
            index.active = index.order.first().cloned();
        }
        let _ = std::fs::remove_dir_all(self.profile_dir(id));
        let _ = self.save_index(index);
    }

    /// Reset the active profile's progress and game file (learn's "Reset lesson progress").
    pub fn reset(&self, p: &mut GameProfile) {
        let keep = GameProfile {
            id: p.id.clone(),
            nickname: p.nickname.clone(),
            avatar: p.avatar.clone(),
            class_code: p.class_code.clone(),
            created_day: p.created_day,
            settings: p.settings.clone(),
            ..Default::default()
        };
        *p = keep;
        let _ = std::fs::remove_file(self.progress_path(&p.id));
        let _ = self.save_profile(p);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-game-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn round_trip_and_unknown_keys_kept() {
        let mut p = GameProfile::new("p-abcdef", "Ada", 20400);
        p.levels.insert("l".into(), LevelRecord { best_stars: 2, attempts: 3, ..Default::default() });
        p.first_preds.insert("l/s".into(), true);
        p.review_log.insert(day_key(20403), ReviewDay { right: 4, answered: 5 });
        p.xp_log.insert(day_key(20403), 85);
        let s = serde_json::to_string(&p).unwrap();
        let back: GameProfile = serde_json::from_str(&s).unwrap();
        assert_eq!(back, p);
        let mut v: serde_json::Value = serde_json::from_str(&s).unwrap();
        v["future_feature"] = serde_json::json!({"x": 1});
        let Migrated::Ok { profile, read_only } = migrate(&v.to_string()) else { panic!() };
        assert!(!read_only);
        assert_eq!(profile.extra["future_feature"]["x"], 1);
        let again = serde_json::to_value(&profile).unwrap();
        assert_eq!(again["future_feature"]["x"], 1);
    }

    #[test]
    fn newer_version_read_only() {
        let Migrated::Ok { read_only, profile } = migrate(r#"{"version": 2, "id": "p-1", "nickname": "N"}"#) else { panic!() };
        assert!(read_only);
        assert_eq!(profile.version, 2);
        assert!(matches!(migrate("garbage"), Migrated::Invalid(_)));
    }

    #[test]
    fn spec_example_parses() {
        let text = r#"{"version": 1, "id": "p-7f3a2c", "nickname": "Ada", "avatar": {"color": 2, "shape": "neuron"},
         "class_code": "7B", "created_day": 20400,
         "settings": {"game_features": true, "show_on_board": false, "timed_modes": false, "reduce_banners": false},
         "levels": {"bionet.tutorial.t02_05_if_neuron": {
             "best_stars": 3, "best": {"finished": true, "scientist": true, "master": true, "hints_used": 0,
               "answers_shown": 0, "preds_right": 2, "preds_total": 2, "runs_total": 5, "seconds": 412.0},
             "attempts": 2, "completions": 2, "first_done_day": 20401, "last_day": 20403, "seconds_total": 903.0,
             "medals": {"fast_fit": "silver"}, "trial_best_s": {"match_tau": 38.2}}},
         "first_preds": {"bionet.tutorial.t02_05_if_neuron/predict_peak": true},
         "first_quiz": {"bionet.tutorial.t02_05_if_neuron/0": true},
         "minigames": {"mg_seq_fig2_10": {"solved": true, "first_try": true, "day": 20402}},
         "badges": {"first_level": {"day": 20400, "seen": true}},
         "codex": {"glossary": ["capacitance"], "figures": {"2.8a": {"state": "reproduced", "rmse": 0.012}},
                   "equations": ["2.29"], "tables": ["2.2"], "errata": ["p57"], "reading": ["w2"]},
         "review": {"quiz:bionet.tutorial.t02_05_if_neuron:0": {"box": 1, "due": 20404, "right": 1, "wrong": 0}},
         "daily": {"20403": {"experiment": "bionet.tutorial.t02_07_isi_fi/isi_2tau", "done": true}},
         "streak": {"current": 3, "best": 5, "last_active_day": 20403, "freezes": 0},
         "xp_log": {"20403": 85},
         "seen_rank": 2}"#;
        let Migrated::Ok { profile, read_only } = migrate(text) else { panic!() };
        assert!(!read_only);
        assert_eq!(profile.levels["bionet.tutorial.t02_05_if_neuron"].medals["fast_fit"], Medal::Silver);
        assert_eq!(profile.xp_log["20403"], 85);
        assert!(profile.daily["20403"].done);
        assert_eq!(profile.streak.best, 5);
    }

    #[test]
    fn v0_migration_copies_progress_and_derives_stars() {
        let d = tmp("migrate");
        let old = r#"{"lessons": {"bionet.lesson.00_basics": {"completed": true, "steps_done": 7, "steps_total": 7},
                                   "bionet.lesson.01_lif": {"completed": false, "steps_done": 3, "steps_total": 13}}}"#;
        std::fs::write(d.join("progress.json"), old).unwrap();
        let store = ProfileStore::new(&d);
        let o = store.open(20400, 42);
        assert!(o.migrated);
        let p = o.profile.unwrap();
        assert_eq!(p.nickname, "Me");
        assert_eq!(p.best_stars("bionet.lesson.00_basics"), 1);
        assert_eq!(p.levels["bionet.lesson.00_basics"].first_done_day, Some(20400));
        assert!(!p.level_done("bionet.lesson.01_lif"));
        // old file untouched, copy in the profile folder
        assert_eq!(std::fs::read_to_string(d.join("progress.json")).unwrap(), old);
        assert_eq!(store.read_progress(&p.id).unwrap(), old);
        // second open reads the index, no new migration
        let o2 = store.open(20401, 7);
        assert!(!o2.migrated);
        assert_eq!(o2.profile.unwrap().id, p.id);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn fresh_store_has_no_profile_then_create_switch_remove() {
        let d = tmp("fresh");
        let store = ProfileStore::new(&d);
        let mut o = store.open(20400, 1);
        assert!(o.profile.is_none() && !o.migrated);
        let a = store.create(&mut o.index, "  Ada  ", Avatar { color: 3, shape: "star".into() }, "7B!", 20400, 1);
        let b = store.create(&mut o.index, "", Avatar::default(), "", 20400, 1);
        assert_ne!(a.id, b.id);
        assert_eq!(a.nickname, "Ada");
        assert_eq!(a.class_code, "7B");
        assert_eq!(b.nickname, "Player 1");
        assert_eq!(o.index.active.as_deref(), Some(b.id.as_str()));
        store.remove(&mut o.index, &b.id);
        assert_eq!(o.index.active.as_deref(), Some(a.id.as_str()));
        assert!(!store.profile_dir(&b.id).exists());
        let o2 = store.open(20401, 9);
        assert_eq!(o2.profile.unwrap().nickname, "Ada");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn atomic_save_and_newer_file_untouched_on_load() {
        let d = tmp("atomic");
        let store = ProfileStore::new(&d);
        let p = GameProfile::new("p-000001", "N", 1);
        store.save_profile(&p).unwrap();
        let names: Vec<String> = std::fs::read_dir(store.profile_dir("p-000001")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["game.json"]);
        std::fs::write(store.game_path("p-000002"), "{broken").ok();
        std::fs::create_dir_all(store.profile_dir("p-000002")).unwrap();
        std::fs::write(store.game_path("p-000002"), "{broken").unwrap();
        let (_, ro) = store.load_profile("p-000002", 1);
        assert!(ro, "unparsable files must not be overwritten");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn pin_hash_verify() {
        let mut t = Teacher::default();
        assert!(!t.set_pin("12a4", 1));
        assert!(!t.set_pin("123", 1));
        assert!(t.set_pin("2468", 99));
        assert!(t.verify("2468"));
        assert!(!t.verify("2469"));
        assert_eq!(pin_hash("1234", "s"), pin_hash("1234", "s"));
        assert_ne!(pin_hash("1234", "s"), pin_hash("1234", "t"));
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn ids() {
        let id = new_profile_id(12345);
        assert!(id.starts_with("p-") && id.len() == 8, "{id}");
        assert_ne!(new_profile_id(1), new_profile_id(2));
    }

    #[test]
    fn sync_from_progress_one_star_only_once() {
        let mut p = GameProfile::new("p", "N", 1);
        p.levels.insert("b".into(), LevelRecord { best_stars: 3, ..Default::default() });
        assert!(p.sync_from_progress(["a", "b"], 5));
        assert_eq!(p.best_stars("a"), 1);
        assert_eq!(p.best_stars("b"), 3);
        assert!(!p.sync_from_progress(["a"], 6));
    }
}
