//! Tutorial data files (tutorial/**, schemas in tutorial/schema/, contract docs/plans/l-tutorial-core.md).
//! The serde types mirror `bionet-tutorial-check/src/data.rs` but tolerate unknown fields (the checker is the
//! strict gate; the app keeps working when an additive field appears).
use super::widgets::spec::{self as wspec, Widget};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Tier {
    #[default]
    R0,
    R0j,
    #[serde(rename = "needs")]
    Needs,
}

// ---------------------------------------------------------------- tutorial.json

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TutorialManifest {
    pub schema: u32,
    pub title: String,
    pub book: BookInfo,
    pub units: Vec<UnitEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BookInfo {
    pub author: String,
    pub title: String,
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub pages: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UnitEntry {
    pub unit: u32,
    pub dir: String,
    pub title: String,
    pub chapter_title: String,
    pub pages: [u32; 2],
    #[serde(default)]
    pub lane: Option<String>,
    pub lessons: Vec<ManifestLesson>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManifestLesson {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub book_ref: String,
    #[serde(default)]
    pub sections: Vec<String>,
    #[serde(default)]
    pub pages: Vec<[u32; 2]>,
    #[serde(default)]
    pub also_pages: Vec<[u32; 2]>,
    #[serde(default)]
    pub tier: Tier,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub tier_note: Option<String>,
    /// Optional estimated minutes (game.md §13.1 proposal); ignored when absent.
    #[serde(default)]
    pub minutes: Option<u32>,
}

impl ManifestLesson {
    /// "pp. 57–59" (first range; "p. 57" for one page).
    pub fn pages_text(&self) -> String {
        match self.pages.first() {
            Some([a, b]) if a == b => format!("p. {a}"),
            Some([a, b]) => format!("pp. {a}\u{2013}{b}"),
            None => String::new(),
        }
    }
    /// Lesson number inside its unit (`t02_07_…` -> 7).
    pub fn number(&self) -> usize {
        self.id.get(4..6).and_then(|s| s.parse().ok()).unwrap_or(0)
    }
    pub fn first_page(&self) -> Option<u32> {
        self.pages.first().map(|p| p[0])
    }
    pub fn contains_page(&self, page: u32) -> bool {
        self.pages.iter().chain(&self.also_pages).any(|[a, b]| (*a..=*b).contains(&page))
    }
}

impl TutorialManifest {
    pub fn lessons(&self) -> impl Iterator<Item = (&UnitEntry, &ManifestLesson)> {
        self.units.iter().flat_map(|u| u.lessons.iter().map(move |l| (u, l)))
    }
    pub fn lesson(&self, id: &str) -> Option<(&UnitEntry, &ManifestLesson)> {
        let short = short_id(id);
        self.lessons().find(|(_, l)| l.id == short)
    }
    pub fn position(&self, id: &str) -> Option<usize> {
        let short = short_id(id);
        self.lessons().position(|(_, l)| l.id == short)
    }
    pub fn unit(&self, n: u32) -> Option<&UnitEntry> {
        self.units.iter().find(|u| u.unit == n)
    }
}

/// `bionet.tutorial.t02_07_isi_fi`, `bionet.path.p1_1_make_it_fire` or a short id -> the short id.
pub fn short_id(id: &str) -> &str {
    id.strip_prefix("bionet.tutorial.").or_else(|| id.strip_prefix(PATH_PREFIX)).unwrap_or(id)
}

/// The short id of a course or path lesson id (None for other lessons: extra labs, game levels).
pub fn tutorial_short(id: &str) -> Option<&str> {
    id.strip_prefix("bionet.tutorial.").or_else(|| id.strip_prefix(PATH_PREFIX))
}

pub fn full_id(short: &str) -> String {
    format!("bionet.tutorial.{}", short_id(short))
}

// ---------------------------------------------------------------- path.json (redesign spec §4.4)

/// Lesson ids of the main path are `bionet.path.<id>`.
pub const PATH_PREFIX: &str = "bionet.path.";

pub fn path_full_id(short: &str) -> String {
    format!("{PATH_PREFIX}{}", short_id(short))
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PathManifest {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub stages: Vec<PathStage>,
    #[serde(default)]
    pub project: Option<PathEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PathStage {
    pub id: String,
    pub number: u32,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub minutes: Option<u32>,
    #[serde(default)]
    pub lessons: Vec<PathEntry>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathKind {
    #[default]
    Lesson,
    Challenge,
    Project,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PathEntry {
    pub id: String,
    pub dir: String,
    pub title: String,
    #[serde(default)]
    pub kind: PathKind,
    #[serde(default)]
    pub minutes: Option<u32>,
    /// Not needed to move on (e.g. a full-engine side lesson).
    #[serde(default)]
    pub optional: bool,
    /// Student wording of a challenge's goal.
    #[serde(default)]
    pub goal: Option<String>,
    /// Difficulty of a challenge, 1..=4.
    #[serde(default)]
    pub level: Option<u8>,
}

impl PathEntry {
    /// "1.2b" from `p1_2b_…`; None for challenges and the project.
    pub fn number(&self) -> Option<String> {
        let rest = self.id.strip_prefix('p')?;
        let mut parts = rest.splitn(3, '_');
        let (stage, lesson) = (parts.next()?, parts.next()?);
        (stage.chars().all(|c| c.is_ascii_digit()) && lesson.starts_with(|c: char| c.is_ascii_digit())).then(|| format!("{stage}.{lesson}"))
    }
}

impl PathStage {
    pub fn challenges(&self) -> impl Iterator<Item = &PathEntry> {
        self.lessons.iter().filter(|l| l.kind == PathKind::Challenge)
    }
    /// The stage's ★ challenge on the Path: its first challenge.
    pub fn featured_challenge(&self) -> Option<&PathEntry> {
        self.challenges().next()
    }
    /// What the Path lists for the stage: its lessons and the featured challenge.
    pub fn path_rows(&self) -> impl Iterator<Item = &PathEntry> {
        let featured = self.featured_challenge().map(|c| c.id.as_str());
        self.lessons.iter().filter(move |l| l.kind != PathKind::Challenge || Some(l.id.as_str()) == featured)
    }
    /// (done, total) of the stage's required Path rows: its lessons and its ★ challenge. Home and the Teacher view
    /// both count a stage with this.
    pub fn walk_counts(&self, done: impl Fn(&str) -> bool) -> (usize, usize) {
        tally(self.path_rows().filter(|e| !e.optional), done)
    }
    /// (solved, total) of all the stage's challenges.
    pub fn challenge_counts(&self, done: impl Fn(&str) -> bool) -> (usize, usize) {
        tally(self.challenges(), done)
    }
}

fn tally<'a>(entries: impl Iterator<Item = &'a PathEntry>, done: impl Fn(&str) -> bool) -> (usize, usize) {
    entries.fold((0, 0), |(d, n), e| (d + usize::from(done(&e.id)), n + 1))
}

impl PathManifest {
    /// Every entry with its stage (the project has none), in path order.
    pub fn entries(&self) -> impl Iterator<Item = (Option<&PathStage>, &PathEntry)> {
        self.stages.iter().flat_map(|s| s.lessons.iter().map(move |l| (Some(s), l))).chain(self.project.iter().map(|p| (None, p)))
    }
    pub fn entry(&self, id: &str) -> Option<(Option<&PathStage>, &PathEntry)> {
        let short = short_id(id);
        self.entries().find(|(_, e)| e.id == short)
    }
    /// The required walk: every stage's path rows that are not optional, then the project.
    pub fn walk(&self) -> impl Iterator<Item = &PathEntry> {
        self.stages.iter().flat_map(|s| s.path_rows().filter(|e| !e.optional)).chain(self.project.iter())
    }
    /// (done, total) of the whole walk, the project included ("Path · 3 of 28").
    pub fn walk_counts(&self, done: impl Fn(&str) -> bool) -> (usize, usize) {
        tally(self.walk(), done)
    }
    /// The entry after `id` on the walk (an optional lesson continues where it would be).
    pub fn next_after(&self, id: &str) -> Option<&PathEntry> {
        let short = short_id(id);
        let all: Vec<&PathEntry> = self.stages.iter().flat_map(|s| s.path_rows()).chain(self.project.iter()).collect();
        let pos = all.iter().position(|e| e.id == short)?;
        all[pos + 1..].iter().find(|e| !e.optional).copied()
    }
}

// ---------------------------------------------------------------- unit.json, meta.json

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UnitFile {
    #[serde(default)]
    pub schema: u32,
    pub unit: u32,
    pub title: String,
    #[serde(default)]
    pub chapter_title: String,
    #[serde(default)]
    pub pages: [u32; 2],
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub lessons: Vec<String>,
    #[serde(default)]
    pub recap: Vec<String>,
    #[serde(default)]
    pub goals: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    #[serde(default)]
    pub schema: u32,
    pub lesson: String,
    #[serde(default)]
    pub tier: Tier,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub prerequisites: Vec<String>,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub labs: Vec<String>,
    #[serde(default)]
    pub seed_count: Option<u64>,
    #[serde(default)]
    pub steps: BTreeMap<String, StepMeta>,
    #[serde(default)]
    pub pins: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StepMeta {
    #[serde(default)]
    pub plan: Vec<String>,
    #[serde(default)]
    pub reader_anchor: Option<String>,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub widgets: Vec<String>,
    #[serde(default)]
    pub figures: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
}

// ---------------------------------------------------------------- glossary, coverage, figures

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Glossary {
    #[serde(default)]
    pub schema: u32,
    pub terms: Vec<GlossaryEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GlossaryEntry {
    pub term: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    pub short: String,
    #[serde(default)]
    pub long: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub lessons: Vec<String>,
    #[serde(default)]
    pub pages: Vec<u32>,
    #[serde(default)]
    pub see: Vec<String>,
}

impl Glossary {
    /// Lower-case term/alias -> index into `terms`.
    pub fn names(&self) -> BTreeMap<String, usize> {
        let mut m = BTreeMap::new();
        for (i, t) in self.terms.iter().enumerate() {
            m.insert(t.term.to_lowercase(), i);
            for a in &t.aliases {
                m.insert(a.to_lowercase(), i);
            }
        }
        m
    }
    pub fn find(&self, name: &str) -> Option<&GlossaryEntry> {
        let n = name.to_lowercase();
        self.terms.iter().find(|t| t.term.to_lowercase() == n || t.aliases.iter().any(|a| a.to_lowercase() == n))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub sections: Vec<SectionRow>,
    #[serde(default)]
    pub equations: Vec<EquationRow>,
    #[serde(default)]
    pub figures: Vec<FigureRow>,
    #[serde(default)]
    pub tables: Vec<TableRow>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub lesson: String,
    #[serde(default)]
    pub steps: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CovMode {
    #[default]
    Lesson,
    ReadingCard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FigMode {
    #[default]
    S,
    W,
    D,
}

impl FigMode {
    pub fn chip_word(self) -> &'static str {
        match self {
            FigMode::S => "Simulate",
            FigMode::W => "Widget",
            FigMode::D => "Drawing",
        }
    }
    pub fn words(self) -> &'static str {
        match self {
            FigMode::S => "Re-created by simulation",
            FigMode::W => "Interactive widget",
            FigMode::D => "Original drawing or reading card",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SectionRow {
    pub key: String,
    #[serde(default)]
    pub unit: Option<u32>,
    #[serde(default)]
    pub sections: Vec<String>,
    pub pages: [u32; 2],
    #[serde(default)]
    pub targets: Vec<Target>,
    #[serde(default)]
    pub mode: CovMode,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EquationRow {
    pub equations: Vec<String>,
    #[serde(default)]
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FigureRow {
    pub figure: String,
    #[serde(default)]
    pub mode: FigMode,
    #[serde(default)]
    pub mode_note: Option<String>,
    #[serde(default)]
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TableRow {
    pub table: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Figures {
    #[serde(default)]
    pub schema: u32,
    pub figures: Vec<FigureEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FigureEntry {
    pub figure: String,
    pub page: u32,
    pub caption_summary: String,
    #[serde(default)]
    pub mode: FigMode,
    #[serde(default)]
    pub mode_note: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub csv: Vec<String>,
    #[serde(default)]
    pub csv_planned: bool,
    #[serde(default)]
    pub example: Option<String>,
    #[serde(default)]
    pub targets: Vec<Target>,
    /// CSV column -> live state for the fit when they are named differently (e.g. the padded Izhikevich `v`).
    #[serde(default)]
    pub states: BTreeMap<String, String>,
    /// CSV path -> shift of its time axis in ms (e.g. -dt for a CSV stamped at the end of the step).
    #[serde(default)]
    pub t_offset_ms: BTreeMap<String, f64>,
}

// ---------------------------------------------------------------- loaded tree

/// One lesson folder (authored lesson).
#[derive(Clone, Debug, Default)]
pub struct LessonFiles {
    pub unit_dir: String,
    pub lesson_json: Option<String>,
    pub meta: Option<Meta>,
    pub reader: Option<String>,
    /// widget id -> parsed widget (or the parse error).
    pub widgets: BTreeMap<String, Result<Widget, String>>,
    /// "assets/<name>.svg" -> text.
    pub assets: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DataError {
    pub path: String,
    pub message: String,
}

#[derive(Clone, Debug, Default)]
pub struct TutorialData {
    pub manifest: TutorialManifest,
    pub glossary: Glossary,
    pub coverage: Coverage,
    pub figures: Figures,
    /// `path.json`: the main learning path (its lesson folders are in `lessons`, keyed by entry id).
    pub path: PathManifest,
    /// unit dir -> unit.json
    pub units: BTreeMap<String, UnitFile>,
    /// short lesson id -> files
    pub lessons: BTreeMap<String, LessonFiles>,
    /// short lesson id -> `practice.json` (`{"lesson": <lesson>, "pins": [..]}`): a version of a full-engine lesson for
    /// the practice engine (bionet-ref, builtin components), played when Julia is not running (P1-3).
    pub practice: BTreeMap<String, String>,
    pub errors: Vec<DataError>,
    /// Where the files came from ("embedded" or a directory).
    pub source: String,
}

/// True for the files the app reads (same filter as build.rs).
pub fn wanted(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        [f] => matches!(*f, "tutorial.json" | "glossary.json" | "coverage.json" | "figures.json" | "path.json"),
        ["path", _, f] | ["path", _, _, f] => matches!(*f, "lesson.json" | "meta.json" | "deeper.md"),
        [u, "unit.json"] => u.starts_with('u'),
        [u, _, f] => u.starts_with('u') && matches!(*f, "lesson.json" | "meta.json" | "reader.md" | "practice.json"),
        [u, _, "widgets", f] => u.starts_with('u') && f.ends_with(".json"),
        [u, _, "assets", f] => u.starts_with('u') && f.ends_with(".svg"),
        _ => false,
    }
}

/// (relative path, text) of every tutorial file: `$BIONET_TUTORIAL_DIR` if set, else the embedded table.
pub fn sources() -> (Vec<(String, String)>, String) {
    if let Some(dir) = std::env::var_os("BIONET_TUTORIAL_DIR").filter(|s| !s.is_empty()).map(PathBuf::from) {
        let files = read_dir_tree(&dir);
        if !files.is_empty() {
            return (files, dir.display().to_string());
        }
    }
    (crate::embedded::TUTORIAL_FILES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect(), "embedded".into())
}

/// Every wanted file under `dir` (sorted by path).
pub fn read_dir_tree(dir: &Path) -> Vec<(String, String)> {
    fn walk(base: &Path, d: &Path, depth: usize, out: &mut Vec<(String, String)>) {
        if depth > 4 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.filter_map(|e| e.ok()) {
            let p = e.path();
            if p.is_dir() {
                walk(base, &p, depth + 1, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if wanted(&rel) {
                    if let Ok(s) = std::fs::read_to_string(&p) {
                        out.push((rel, s));
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, 0, &mut out);
    out.sort();
    out
}

fn parse_json<T: serde::de::DeserializeOwned>(path: &str, text: &str, errors: &mut Vec<DataError>) -> Option<T> {
    match serde_json::from_str(text) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(DataError { path: path.to_string(), message: e.to_string() });
            None
        }
    }
}

impl TutorialData {
    pub fn load() -> TutorialData {
        let (files, source) = sources();
        let mut d = TutorialData::from_files(&files);
        d.source = source;
        static LOGGED: std::sync::Once = std::sync::Once::new();
        LOGGED.call_once(|| {
            for e in &d.errors {
                eprintln!("tutorial: {}: {}", e.path, e.message);
            }
        });
        d
    }

    pub fn from_files(files: &[(String, String)]) -> TutorialData {
        let mut d = TutorialData::default();
        let mut errors = Vec::new();
        for (path, text) in files {
            let parts: Vec<&str> = path.split('/').collect();
            match parts.as_slice() {
                ["tutorial.json"] => d.manifest = parse_json(path, text, &mut errors).unwrap_or_default(),
                ["glossary.json"] => d.glossary = parse_json(path, text, &mut errors).unwrap_or_default(),
                ["coverage.json"] => d.coverage = parse_json(path, text, &mut errors).unwrap_or_default(),
                ["figures.json"] => d.figures = parse_json(path, text, &mut errors).unwrap_or_default(),
                ["path.json"] => d.path = parse_json(path, text, &mut errors).unwrap_or_default(),
                ["path", rest @ ..] => {
                    if let Some((file, dir)) = rest.split_last().filter(|(_, d)| !d.is_empty()) {
                        let e = d.lessons.entry(dir[dir.len() - 1].to_string()).or_default();
                        e.unit_dir = std::iter::once("path").chain(dir[..dir.len() - 1].iter().copied()).collect::<Vec<_>>().join("/");
                        match *file {
                            "lesson.json" => e.lesson_json = Some(text.clone()),
                            "meta.json" => e.meta = parse_json(path, text, &mut errors),
                            "deeper.md" => e.reader = Some(text.clone()),
                            _ => {}
                        }
                    }
                }
                [u, "unit.json"] => {
                    if let Some(f) = parse_json::<UnitFile>(path, text, &mut errors) {
                        d.units.insert(u.to_string(), f);
                    }
                }
                [u, l, rest @ ..] => {
                    let e = d.lessons.entry(l.to_string()).or_default();
                    e.unit_dir = u.to_string();
                    match rest {
                        ["lesson.json"] => e.lesson_json = Some(text.clone()),
                        ["practice.json"] => {
                            d.practice.insert(l.to_string(), text.clone());
                        }
                        ["meta.json"] => e.meta = parse_json(path, text, &mut errors),
                        ["reader.md"] => e.reader = Some(text.clone()),
                        ["widgets", f] => {
                            let id = f.trim_end_matches(".json").to_string();
                            let w = wspec::parse(text);
                            if let Err(m) = &w {
                                errors.push(DataError { path: path.clone(), message: m.clone() });
                            }
                            e.widgets.insert(id, w);
                        }
                        ["assets", f] => {
                            e.assets.insert(format!("assets/{f}"), text.clone());
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        // a folder with only assets/widgets but no lesson.json is not an authored lesson
        d.lessons.retain(|_, l| l.lesson_json.is_some() || l.meta.is_some() || l.reader.is_some());
        d.errors = errors;
        d
    }

    pub fn figure(&self, id: &str) -> Option<&FigureEntry> {
        let base = id.trim_end_matches(|c: char| c.is_ascii_lowercase());
        self.figures.figures.iter().find(|f| f.figure == id).or_else(|| self.figures.figures.iter().find(|f| f.figure == base))
    }

    pub fn unit_file(&self, unit: &UnitEntry) -> Option<&UnitFile> {
        self.units.get(&unit.dir)
    }

    pub fn files(&self, id: &str) -> Option<&LessonFiles> {
        self.lessons.get(short_id(id))
    }

    /// Title of a course or path lesson.
    pub fn lesson_title(&self, id: &str) -> Option<String> {
        self.manifest.lesson(id).map(|(_, l)| l.title.clone()).or_else(|| self.path.entry(id).map(|(_, e)| e.title.clone()))
    }

    /// The id learn's progress uses for a course or path lesson.
    pub fn progress_id(&self, id: &str) -> String {
        if self.path.entry(id).is_some() { path_full_id(id) } else { full_id(id) }
    }

    pub fn meta(&self, id: &str) -> Option<&Meta> {
        self.files(id).and_then(|f| f.meta.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_manifest_and_files() {
        let d = TutorialData::from_files(&crate::embedded::TUTORIAL_FILES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect::<Vec<_>>());
        assert_eq!(d.manifest.units.len(), 8, "8 units");
        assert_eq!(d.manifest.lessons().count(), 78, "78 lessons");
        assert!(d.glossary.terms.len() >= 50);
        assert_eq!(d.figures.figures.len(), 114);
        assert!(!d.coverage.sections.is_empty());
        assert!(d.lessons.contains_key("t00_01_welcome"));
        for e in &d.errors {
            eprintln!("data error {}: {}", e.path, e.message);
            // widget parse errors are allowed (unknown future fields are tolerated, unknown kinds are not)
            assert!(e.path.contains("/widgets/"), "{}: {}", e.path, e.message);
        }
    }

    #[test]
    fn never_embeds_pdf_or_html() {
        for (p, _) in crate::embedded::TUTORIAL_FILES {
            assert!(!p.ends_with(".pdf") && !p.ends_with(".html") && !p.starts_with("schema"), "{p}");
            assert!(wanted(p), "{p}");
        }
        assert!(!wanted("nnBook2015_main.pdf") && !wanted("SimTut.html") && !wanted("schema/tutorial.schema.json"));
        assert!(wanted("u02_x/t02_01_a/widgets/w_a.json") && wanted("u02_x/t02_01_a/assets/n.svg"));
    }

    #[test]
    fn override_dir_reads_tree() {
        let dir = std::env::temp_dir().join(format!("bionet-tut-override-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("u00_welcome/t00_01_welcome")).unwrap();
        std::fs::write(dir.join("tutorial.json"), "{}").unwrap();
        std::fs::write(dir.join("u00_welcome/t00_01_welcome/reader.md"), "# Hi\n").unwrap();
        std::fs::write(dir.join("book.pdf"), "x").unwrap();
        let files = read_dir_tree(&dir);
        let names: Vec<&str> = files.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(names, vec!["tutorial.json", "u00_welcome/t00_01_welcome/reader.md"]);
        let d = TutorialData::from_files(&files);
        assert!(d.lessons["t00_01_welcome"].reader.is_some());
        assert_eq!(d.errors.len(), 1, "empty manifest object lacks fields");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ids() {
        assert_eq!(short_id("bionet.tutorial.t02_07_isi_fi"), "t02_07_isi_fi");
        assert_eq!(full_id("t02_07_isi_fi"), "bionet.tutorial.t02_07_isi_fi");
        let l = ManifestLesson { id: "t02_07_isi_fi".into(), pages: vec![[57, 59]], ..Default::default() };
        assert_eq!(l.number(), 7);
        assert_eq!(l.pages_text(), "pp. 57\u{2013}59");
        assert!(l.contains_page(58) && !l.contains_page(60));
    }

    #[test]
    fn path_manifest_is_embedded_and_consistent() {
        let d = TutorialData::from_files(&crate::embedded::TUTORIAL_FILES.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect::<Vec<_>>());
        let path = &d.path;
        assert_eq!(path.stages.len(), 5, "5 stages");
        assert_eq!(path.stages.iter().map(|s| s.number).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
        assert_eq!(path.project.as_ref().map(|p| p.kind), Some(PathKind::Project));
        let mut ids = BTreeMap::new();
        for (stage, e) in path.entries() {
            assert!(ids.insert(e.id.clone(), ()).is_none(), "duplicate id {}", e.id);
            let want = match stage {
                Some(s) => format!("path/{}/{}", s.id, e.id),
                None => format!("path/{}", e.id),
            };
            assert_eq!(e.dir, want, "dir of {}", e.id);
            assert!(!d.lessons.contains_key(&e.id) || d.lessons[&e.id].unit_dir == want.rsplit_once('/').unwrap().0);
        }
        for s in &path.stages {
            assert!(s.featured_challenge().is_some(), "stage {} has a challenge", s.number);
            assert!(s.lessons.iter().any(|l| l.kind == PathKind::Lesson));
        }
        assert_eq!(path.walk().next().map(|e| e.id.as_str()), Some("p1_1_make_it_fire"));
    }

    #[test]
    fn path_files_load_by_entry_id_and_missing_folders_are_no_error() {
        let manifest = r#"{"schema":1,"title":"T","stages":[{"id":"s1","number":1,"title":"Spark","lessons":[
            {"id":"p1_1_a","dir":"path/s1/p1_1_a","title":"A","kind":"lesson"},
            {"id":"p1_2b_x","dir":"path/s1/p1_2b_x","title":"X","kind":"lesson","optional":true},
            {"id":"p1_3_b","dir":"path/s1/p1_3_b","title":"B","kind":"lesson"},
            {"id":"c1_one","dir":"path/s1/c1_one","title":"One","kind":"challenge","goal":"Do it"},
            {"id":"c1_two","dir":"path/s1/c1_two","title":"Two","kind":"challenge","future_field":3}]}],
            "project":{"id":"project_open","dir":"path/project_open","title":"P","kind":"project"}}"#;
        let files = vec![
            ("path.json".to_string(), manifest.to_string()),
            ("path/s1/p1_1_a/lesson.json".to_string(), "{}".to_string()),
            ("path/s1/p1_1_a/deeper.md".to_string(), "# Deeper\n".to_string()),
            ("path/project_open/meta.json".to_string(), r#"{"lesson":"bionet.path.project_open"}"#.to_string()),
        ];
        assert!(files.iter().all(|(p, _)| wanted(p)));
        assert!(!wanted("path/s1/p1_1_a/notes.txt"));
        let d = TutorialData::from_files(&files);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        assert_eq!(d.lessons["p1_1_a"].unit_dir, "path/s1");
        assert!(d.lessons["p1_1_a"].reader.is_some());
        assert_eq!(d.lessons["project_open"].unit_dir, "path");
        assert!(!d.lessons.contains_key("p1_3_b"), "a missing folder is simply absent");
        let s = &d.path.stages[0];
        assert_eq!(s.path_rows().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["p1_1_a", "p1_2b_x", "p1_3_b", "c1_one"]);
        assert_eq!(d.path.walk().map(|e| e.id.as_str()).collect::<Vec<_>>(), vec!["p1_1_a", "p1_3_b", "c1_one", "project_open"]);
        let done = |id: &str| ["p1_1_a", "p1_2b_x", "c1_two", "project_open"].contains(&id);
        assert_eq!(s.walk_counts(done), (1, 3), "optional lessons and extra challenges are not path rows");
        assert_eq!(s.challenge_counts(done), (1, 2));
        assert_eq!(d.path.walk_counts(done), (2, 4), "the project counts");
        assert_eq!(d.path.next_after("bionet.path.p1_1_a").map(|e| e.id.as_str()), Some("p1_3_b"));
        assert_eq!(d.path.next_after("p1_2b_x").map(|e| e.id.as_str()), Some("p1_3_b"));
        assert_eq!(d.path.next_after("project_open"), None);
        assert_eq!(s.lessons[1].number().as_deref(), Some("1.2b"));
        assert_eq!(s.lessons[3].number(), None);
        assert_eq!(short_id("bionet.path.p1_1_a"), "p1_1_a");
        assert_eq!(tutorial_short("bionet.path.p1_1_a"), Some("p1_1_a"));
        assert_eq!(tutorial_short("bionet.lab.x"), None);
        assert_eq!(path_full_id("p1_1_a"), "bionet.path.p1_1_a");
    }
}
