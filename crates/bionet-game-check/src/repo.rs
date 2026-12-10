//! Repository access: the game tree, its files by kind, and the lesson-shaped nodes (bosses and
//! stub labs) with their `meta.json` sidecars (same format as tutorial lessons, l-tutorial-core §3).
use crate::data::*;
use bionet_lesson::Lesson;
use bionet_tutorial_check::data::Meta;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};

/// Repository root (this crate is crates/bionet-game-check). `BIONET_GAME_ROOT` overrides.
pub fn root() -> PathBuf {
    match std::env::var("BIONET_GAME_ROOT") {
        Ok(r) if !r.is_empty() => PathBuf::from(r),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
    }
}

pub fn game_dir(root: &Path) -> PathBuf {
    root.join("game")
}

pub fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// `GAME_CHECK_STRICT=1`: warnings (missing lesson files, unauthored levels) become failures.
pub fn strict() -> bool {
    std::env::var("GAME_CHECK_STRICT").is_ok_and(|v| v == "1")
}

pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let s = read(path)?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load_value(path: &Path) -> Result<serde_json::Value, String> {
    load(path)
}

/// Sorted `*.json` files directly in `dir` (empty if it does not exist).
pub fn json_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::fs::read_dir(dir) {
        Ok(rd) => rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "json")).collect(),
        Err(_) => vec![],
    };
    v.sort();
    v
}

pub fn subdirs(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::fs::read_dir(p) {
        Ok(rd) => rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect(),
        Err(_) => vec![],
    };
    v.sort();
    v
}

/// Every data file of the game tree with the schema file that describes it.
pub fn data_files(root: &Path) -> Vec<(PathBuf, &'static str)> {
    let g = game_dir(root);
    let mut v = vec![
        (g.join("campaign.json"), "campaign.schema.json"),
        (g.join("ranks.json"), "ranks.schema.json"),
        (g.join("badges.json"), "badges.schema.json"),
        (g.join("coverage_game.json"), "coverage_game.schema.json"),
        (g.join("review/distractors.json"), "distractors.schema.json"),
    ];
    for f in json_files(&g.join("worlds")) {
        v.push((f, "world.schema.json"));
    }
    for f in json_files(&g.join("minigames")) {
        v.push((f, "minigame.schema.json"));
    }
    for d in lesson_dirs(root) {
        v.push((d.dir.join("meta.json"), "lesson_meta.schema.json"));
    }
    v
}

pub fn campaign(root: &Path) -> Result<Campaign, String> {
    load(&game_dir(root).join("campaign.json"))
}
pub fn ranks(root: &Path) -> Result<Ranks, String> {
    load(&game_dir(root).join("ranks.json"))
}
pub fn badges(root: &Path) -> Result<Badges, String> {
    load(&game_dir(root).join("badges.json"))
}
pub fn coverage(root: &Path) -> Result<CoverageGame, String> {
    load(&game_dir(root).join("coverage_game.json"))
}
pub fn distractors(root: &Path) -> Result<Distractors, String> {
    load(&game_dir(root).join("review/distractors.json"))
}

/// World files in campaign order: `worlds/w0*.json` … then `summit.json` (by file name).
pub fn worlds(root: &Path) -> Result<Vec<World>, String> {
    let mut files = json_files(&game_dir(root).join("worlds"));
    files.sort_by_key(|p| p.file_name().is_some_and(|n| n == "summit.json"));
    files.iter().map(|p| load(p)).collect()
}

pub fn minigames(root: &Path) -> Result<Vec<(PathBuf, MiniGame)>, String> {
    json_files(&game_dir(root).join("minigames")).into_iter().map(|p| load(&p).map(|m| (p, m))).collect()
}

/// A lesson-shaped game node: `game/bosses/<id>/` or `game/labs/<id>/`.
#[derive(Clone, Debug)]
pub struct LessonDir {
    /// "bosses" or "labs"
    pub group: &'static str,
    /// Folder name (short id).
    pub short: String,
    pub dir: PathBuf,
}

impl LessonDir {
    /// The lesson id the folder must hold.
    pub fn expected_id(&self) -> String {
        match self.group {
            "bosses" => format!("bionet.game.boss.{}", self.short),
            _ => format!("bionet.game.{}", self.short),
        }
    }
    pub fn lesson(&self) -> Result<Lesson, String> {
        let text = read(&self.dir.join("lesson.json"))?;
        Lesson::from_json(&text).map_err(|e| format!("{}: {e}", self.short))
    }
    pub fn meta(&self) -> Result<Meta, String> {
        load(&self.dir.join("meta.json"))
    }
}

/// `GAME_CHECK_ONLY=b1_calm_cortex,lab_fast_synapses` restricts the lesson checks.
fn only() -> Option<Vec<String>> {
    std::env::var("GAME_CHECK_ONLY").ok().filter(|s| !s.trim().is_empty()).map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
}

pub fn lesson_dirs(root: &Path) -> Vec<LessonDir> {
    let g = game_dir(root);
    let mut v = Vec::new();
    for group in ["bosses", "labs"] {
        for d in subdirs(&g.join(group)) {
            let short = d.file_name().unwrap().to_string_lossy().into_owned();
            v.push(LessonDir { group, short, dir: d });
        }
    }
    v
}

/// `lesson_dirs` filtered by `GAME_CHECK_ONLY`.
pub fn lesson_dirs_filtered(root: &Path) -> Vec<LessonDir> {
    let f = only();
    lesson_dirs(root).into_iter().filter(|d| f.as_ref().is_none_or(|f| f.contains(&d.short))).collect()
}

/// Path of the lesson file for a node id, if the id has a known home:
/// `bionet.tutorial.<short>` → `tutorial/<unit dir>/<short>/lesson.json` (unit dir from the
/// manifest), `bionet.lesson.<dir>` → `lessons/<dir>/lesson.json`, `bionet.game.boss.<short>` →
/// `game/bosses/<short>/lesson.json`, `bionet.game.lab_<name>` → `game/labs/lab_<name>/lesson.json`.
pub fn lesson_path(root: &Path, manifest: &bionet_tutorial_check::data::Manifest, id: &str) -> Option<PathBuf> {
    if let Some(short) = id.strip_prefix("bionet.tutorial.") {
        let (unit, _) = manifest.lesson(short)?;
        return Some(root.join("tutorial").join(&unit.dir).join(short).join("lesson.json"));
    }
    if let Some(d) = id.strip_prefix("bionet.lesson.") {
        return Some(root.join("lessons").join(d).join("lesson.json"));
    }
    if let Some(s) = id.strip_prefix("bionet.game.boss.") {
        return Some(game_dir(root).join("bosses").join(s).join("lesson.json"));
    }
    if let Some(s) = id.strip_prefix("bionet.game.").filter(|s| s.starts_with("lab_")) {
        return Some(game_dir(root).join("labs").join(s).join("lesson.json"));
    }
    None
}

/// Load the lesson behind a node id (None if its file does not exist yet).
pub fn node_lesson(root: &Path, manifest: &bionet_tutorial_check::data::Manifest, id: &str) -> Result<Option<Lesson>, String> {
    let Some(p) = lesson_path(root, manifest, id) else { return Err(format!("{id}: not a lesson id this game knows")) };
    if !p.is_file() {
        return Ok(None);
    }
    let text = read(&p)?;
    Lesson::from_json(&text).map(Some).map_err(|e| format!("{id}: {e}"))
}
