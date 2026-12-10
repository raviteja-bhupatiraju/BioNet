//! Serde types of every file under `game/**` (docs/plans/game.md section 13), loading from embedded
//! sources or a folder, and the structural validation that needs no tutorial manifest.
//! Every file kind has `"schema": 1` and rejects unknown fields (content is embedded; typos must fail).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const GAME_SCHEMA_VERSION: u32 = 1;

/// World colour tokens (ui-polish token names) allowed in world files (section 13.3).
pub const WORLD_COLORS: &[&str] = &["accent", "kind_neuron", "info", "kind_synapse", "kind_input", "tab_docs", "success", "warning"];

/// Game icon names usable by world files (lower-case `GameIcon` variants, section 14.9).
pub const WORLD_ICONS: &[&str] = &["map", "flask", "brain", "bolt", "synapse", "gate", "wave", "tree", "spiral", "crown"];

/// Sandbox detector ids (section 11.2). The checker validates badge triggers against this list.
pub const DETECTOR_IDS: &[&str] = &[
    "first_run",
    "first_spike_sandbox",
    "first_action_potential",
    "builder",
    "figure_match",
    "saver",
    "explorer",
    "refractory_ceiling",
    "synfire_chain",
    "ei_balance",
    "burster",
    "limit_cycle",
    "hopf_found",
    "butterfly",
    "kaboom",
    "stable_cn",
    "collision",
    "saltatory",
    "big_network",
];

/// Names usable in `{"kind": "event", "name": ...}` badge triggers.
pub const EVENT_TRIGGERS: &[&str] = &["skip_ahead", "figure_match", "saver"];

fn default_schema() -> u32 {
    GAME_SCHEMA_VERSION
}

// ---------------------------------------------------------------------------------------------
// campaign.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CampaignFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    /// World ids in map order.
    pub worlds: Vec<String>,
    /// Suggested-order edges between world ids (and `"summit"`).
    #[serde(default)]
    pub edges: Vec<[String; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summit: Option<SummitSpec>,
    #[serde(default)]
    pub defaults: Defaults,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummitSpec {
    /// Lesson id of the finale level.
    pub node: String,
    pub title: String,
    pub tagline: String,
    /// Boss short ids (`b1` ...) after which the summit is suggested.
    #[serde(default)]
    pub suggest_after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Defaults {
    pub scientist_ratio: f64,
    pub hint_allowance: u8,
    pub boss_hint_allowance: u8,
    pub review_daily: u32,
    pub review_intervals: Vec<i64>,
    pub freeze_every: u32,
    pub freeze_max: u32,
    pub xp: XpTable,
}

impl Default for Defaults {
    fn default() -> Self {
        Defaults {
            scientist_ratio: 0.6,
            hint_allowance: 1,
            boss_hint_allowance: 2,
            review_daily: 5,
            review_intervals: vec![1, 3, 7, 14, 30],
            freeze_every: 7,
            freeze_max: 2,
            xp: XpTable::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct XpTable {
    pub star: u32,
    pub prediction: u32,
    pub quiz: u32,
    pub boss: u32,
    pub mg_first: u32,
    pub mg_later: u32,
    pub review: u32,
    pub review_daily_cap: u32,
    pub daily_experiment: u32,
    pub medal: MedalXp,
    pub figure: u32,
    pub equation: u32,
    pub glossary: u32,
}

impl Default for XpTable {
    fn default() -> Self {
        XpTable {
            star: 20,
            prediction: 10,
            quiz: 10,
            boss: 50,
            mg_first: 10,
            mg_later: 5,
            review: 5,
            review_daily_cap: 10,
            daily_experiment: 15,
            medal: MedalXp::default(),
            figure: 5,
            equation: 2,
            glossary: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MedalXp {
    pub bronze: u32,
    pub silver: u32,
    pub gold: u32,
}

impl Default for MedalXp {
    fn default() -> Self {
        MedalXp { bronze: 5, silver: 10, gold: 20 }
    }
}

impl MedalXp {
    pub fn of(&self, m: Medal) -> u32 {
        match m {
            Medal::Bronze => self.bronze,
            Medal::Silver => self.silver,
            Medal::Gold => self.gold,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// worlds/*.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    /// `w0`..`w7`, `summit`, or a fixture id.
    pub id: String,
    /// Tutorial unit number (none for the summit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<u8>,
    pub title: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub story: String,
    pub color: String,
    pub icon: String,
    /// Book page range [first, last].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<[u32; 2]>,
    pub nodes: Vec<NodeSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading_card: Option<ReadingCard>,
    /// Title of the generated `world:<id>` badge; default "{title} Cleared".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_title: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Level,
    Boss,
    Lab,
    Minigame,
}

impl NodeKind {
    /// Lesson-backed nodes (they have stars).
    pub fn is_lesson(self) -> bool {
        !matches!(self, NodeKind::Minigame)
    }
    /// Nodes on the main path (levels and bosses); labs and mini-games hang off it.
    pub fn is_main(self) -> bool {
        matches!(self, NodeKind::Level | NodeKind::Boss)
    }
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Level => "level",
            NodeKind::Boss => "boss",
            NodeKind::Lab => "lab",
            NodeKind::Minigame => "minigame",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeSpec {
    /// Lesson id (level, boss, lab) or mini-game id.
    pub id: String,
    pub kind: NodeKind,
    /// Optional nodes only: the level node they hang off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<StarSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonus: Vec<BonusSpec>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub time_trial: Vec<TimeTrialSpec>,
    /// Extra suggested prerequisites (node ids) for labs and mini-games.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerequisites: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scientist_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_allowance: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub master_extra: Vec<MasterExtra>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MasterExtra {
    /// That step passed within `n` runs.
    MaxRuns { step: String, n: u32 },
    /// At most `n` finished runs over the whole attempt.
    MaxTotalRuns { n: u32 },
    /// The bonus objective with this id was met.
    Bonus { id: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medal {
    Bronze,
    Silver,
    Gold,
}

impl Medal {
    pub fn name(self) -> &'static str {
        match self {
            Medal::Bronze => "Bronze",
            Medal::Silver => "Silver",
            Medal::Gold => "Gold",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BonusKind {
    MaxRuns,
    MaxTotalRuns,
    NoHints,
    Tight,
    PredictAll,
    /// Every prediction right on its first-ever lock (the Finale's gold medal).
    FirstTryAll,
}

/// A bonus objective (section 4.5). One flat struct (serde cannot combine `flatten` with
/// `deny_unknown_fields`); `rule()` checks that the fields of its kind are present.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BonusSpec {
    pub id: String,
    pub kind: BonusKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    /// `tight`: index of the condition in the step's graded conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tol_factor: Option<f64>,
    pub medal: Medal,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BonusRule {
    MaxRuns { step: String, n: u32 },
    MaxTotalRuns { n: u32 },
    NoHints,
    Tight { step: String, condition: usize, tol_factor: f64 },
    PredictAll,
    FirstTryAll,
}

impl BonusSpec {
    pub fn rule(&self) -> Result<BonusRule, String> {
        let need_step = || self.step.clone().ok_or_else(|| format!("bonus {}: needs \"step\"", self.id));
        let need_n = || self.n.ok_or_else(|| format!("bonus {}: needs \"n\"", self.id));
        Ok(match self.kind {
            BonusKind::MaxRuns => BonusRule::MaxRuns { step: need_step()?, n: need_n()? },
            BonusKind::MaxTotalRuns => BonusRule::MaxTotalRuns { n: need_n()? },
            BonusKind::NoHints => BonusRule::NoHints,
            BonusKind::PredictAll => BonusRule::PredictAll,
            BonusKind::FirstTryAll => BonusRule::FirstTryAll,
            BonusKind::Tight => {
                let tol_factor = self.tol_factor.ok_or_else(|| format!("bonus {}: needs \"tol_factor\"", self.id))?;
                if !(tol_factor > 0.0 && tol_factor < 1.0) {
                    return Err(format!("bonus {}: tol_factor must be in (0, 1)", self.id));
                }
                BonusRule::Tight {
                    step: need_step()?,
                    condition: self.condition.ok_or_else(|| format!("bonus {}: needs \"condition\"", self.id))?,
                    tol_factor,
                }
            }
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeTrialSpec {
    pub step: String,
    pub gold_s: f64,
    pub silver_s: f64,
    pub bronze_s: f64,
    /// Reference playthrough time measured by L-game-qa (documentation of where the defaults came from).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_s: Option<f64>,
}

impl TimeTrialSpec {
    pub fn medal_for(&self, seconds: f64) -> Option<Medal> {
        if seconds <= self.gold_s {
            Some(Medal::Gold)
        } else if seconds <= self.silver_s {
            Some(Medal::Silver)
        } else if seconds <= self.bronze_s {
            Some(Medal::Bronze)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingCard {
    pub title: String,
    pub entries: Vec<ReadingEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadingEntry {
    pub author: String,
    pub year: u32,
    pub title: String,
}

// ---------------------------------------------------------------------------------------------
// ranks.json, badges.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RanksFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub ranks: Vec<Rank>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rank {
    pub title: String,
    pub xp: u32,
    /// Rank-up banner text ("" for rank 0).
    #[serde(default)]
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BadgesFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub badges: Vec<BadgeSpec>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeCategory {
    Campaign,
    Practice,
    Codex,
    Discovery,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BadgeSpec {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub category: BadgeCategory,
    pub xp: u32,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub riddle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<String>,
    /// Lesson id for the "Try the level" button of a discovery card (`level` in badges.json).
    #[serde(default, rename = "level", alias = "lesson", skip_serializing_if = "Option::is_none")]
    pub lesson: Option<String>,
    pub trigger: Trigger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    Count { of: Counter, at_least: u32 },
    WorldDone { world: String },
    LevelDone { id: String },
    Coverage { fraction: f64 },
    Detector { id: String },
    Event { name: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Counter {
    LevelsDone,
    BossesDone,
    TotalStars,
    ThreeStarLevels,
    CleanLevels,
    FirstPredsRight,
    FirstQuizRight,
    ReviewRight,
    MythCleared,
    BestStreak,
    DailyDone,
    Medals,
    GoldMedals,
    Glossary,
    FiguresPassed,
    Equations,
    Tables,
    Errata,
    Reading,
    SequenceSolved,
    ExamplesOpened,
}

// ---------------------------------------------------------------------------------------------
// minigames/*.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookCite {
    #[serde(default)]
    pub pages: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub figures: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equations: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MiniGameFile {
    Sequence(SequenceGame),
    HotspotHunt(HotspotGame),
    SpotTheSlip(SlipGame),
    Estimate(EstimateGame),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SequenceGame {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookCite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lesson: Option<String>,
    pub prompt: String,
    /// In the correct order.
    pub cards: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explain: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HotspotGame {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookCite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lesson: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Tutorial widget spec path of the diagram.
    pub diagram: String,
    pub prompts: Vec<HotspotPrompt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HotspotPrompt {
    pub text: String,
    pub hotspot: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlipGame {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookCite>,
    pub lesson: String,
    pub page: u32,
    pub claim: String,
    /// Words quoted verbatim from the book (copyright budget, at most 25).
    #[serde(default)]
    pub quote_words: u32,
    pub question: SlipQuestion,
    pub correction: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SlipQuestion {
    Choice {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt: Option<String>,
        options: Vec<String>,
        correct: usize,
    },
    Numeric {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prompt: Option<String>,
        answer: f64,
        tol: f64,
        unit: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateGame {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<BookCite>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lesson: Option<String>,
    pub question: String,
    pub answer: f64,
    pub unit: String,
    pub range: [f64; 2],
    pub explain: String,
    pub page: u32,
}

impl MiniGameFile {
    pub fn id(&self) -> &str {
        match self {
            MiniGameFile::Sequence(g) => &g.id,
            MiniGameFile::HotspotHunt(g) => &g.id,
            MiniGameFile::SpotTheSlip(g) => &g.id,
            MiniGameFile::Estimate(g) => &g.id,
        }
    }
    pub fn title(&self) -> &str {
        match self {
            MiniGameFile::Sequence(g) => &g.title,
            MiniGameFile::HotspotHunt(g) => &g.title,
            MiniGameFile::SpotTheSlip(g) => &g.title,
            MiniGameFile::Estimate(g) => &g.title,
        }
    }
    pub fn kind_name(&self) -> &'static str {
        match self {
            MiniGameFile::Sequence(_) => "sequence",
            MiniGameFile::HotspotHunt(_) => "hotspot_hunt",
            MiniGameFile::SpotTheSlip(_) => "spot_the_slip",
            MiniGameFile::Estimate(_) => "estimate",
        }
    }
    pub fn lesson(&self) -> Option<&str> {
        match self {
            MiniGameFile::Sequence(g) => g.lesson.as_deref(),
            MiniGameFile::HotspotHunt(g) => g.lesson.as_deref(),
            MiniGameFile::SpotTheSlip(g) => Some(&g.lesson),
            MiniGameFile::Estimate(g) => g.lesson.as_deref(),
        }
    }
    pub fn schema(&self) -> u32 {
        match self {
            MiniGameFile::Sequence(g) => g.schema,
            MiniGameFile::HotspotHunt(g) => g.schema,
            MiniGameFile::SpotTheSlip(g) => g.schema,
            MiniGameFile::Estimate(g) => g.schema,
        }
    }
    /// First book page cited.
    pub fn page(&self) -> Option<u32> {
        match self {
            MiniGameFile::SpotTheSlip(g) => Some(g.page),
            MiniGameFile::Estimate(g) => Some(g.page),
            MiniGameFile::Sequence(g) => g.book.as_ref().and_then(|b| b.pages.first().copied()),
            MiniGameFile::HotspotHunt(g) => g.book.as_ref().and_then(|b| b.pages.first().copied()),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// coverage_game.json, review/distractors.json
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub items: Vec<CoverageItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageItem {
    /// Appendix A item id of docs/plans/book-gap.md, e.g. "1.1".
    pub item: String,
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub badges: Vec<String>,
    /// Boss steps that cover the item, as `<boss id>#<step prefix>`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistractorsFile {
    #[serde(default = "default_schema")]
    pub schema: u32,
    pub items: Vec<Distractors>,
}

/// Three wrong values for a numeric prediction, so it can become a 4-choice review item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Distractors {
    pub lesson: String,
    pub step: String,
    pub values: [f64; 3],
}

// ---------------------------------------------------------------------------------------------
// GameData: everything, loaded
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataError {
    /// Path relative to the game folder ("worlds/w02_spike_springs.json").
    pub path: String,
    pub message: String,
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "game/{}: {}", self.path, self.message)
    }
}

#[derive(Clone, Debug, Default)]
pub struct GameData {
    pub campaign: Option<CampaignFile>,
    /// In `campaign.worlds` order when a campaign is present (unknown worlds last, by path).
    pub worlds: Vec<WorldFile>,
    pub ranks: Option<RanksFile>,
    pub badges: Option<BadgesFile>,
    pub coverage: Option<CoverageFile>,
    pub distractors: Option<DistractorsFile>,
    pub minigames: BTreeMap<String, MiniGameFile>,
    /// (path, JSON source) of `bosses/<id>/lesson.json` and `labs/<id>/lesson.json`, sorted by path.
    /// They are lesson files (bionet-lesson schema); the app parses and validates them like lessons.
    pub lesson_sources: Vec<(String, String)>,
    /// (path, Markdown) of `bosses/<id>/reader.md`.
    pub readers: Vec<(String, String)>,
    /// (path, JSON) of `bosses/<id>/meta.json` and `labs/<id>/meta.json` (tier, step `requires`; tutorial meta format).
    pub metas: Vec<(String, String)>,
    pub errors: Vec<DataError>,
}

fn parse<T: serde::de::DeserializeOwned>(path: &str, text: &str, errors: &mut Vec<DataError>) -> Option<T> {
    match serde_json::from_str::<T>(text) {
        Ok(v) => Some(v),
        Err(e) => {
            errors.push(DataError { path: path.to_string(), message: e.to_string() });
            None
        }
    }
}

impl GameData {
    pub fn defaults(&self) -> Defaults {
        self.campaign.as_ref().map(|c| c.defaults.clone()).unwrap_or_default()
    }

    pub fn ranks(&self) -> Vec<Rank> {
        match &self.ranks {
            Some(r) if !r.ranks.is_empty() => r.ranks.clone(),
            _ => default_ranks(),
        }
    }

    pub fn world(&self, id: &str) -> Option<&WorldFile> {
        self.worlds.iter().find(|w| w.id == id)
    }

    /// The world node of a lesson or mini-game id (first match in world order).
    pub fn node(&self, id: &str) -> Option<(&WorldFile, &NodeSpec)> {
        self.worlds.iter().find_map(|w| w.nodes.iter().find(|n| n.id == id).map(|n| (w, n)))
    }

    /// Numeric-prediction distractors of a step.
    pub fn distractors_for(&self, lesson: &str, step: &str) -> Option<[f64; 3]> {
        self.distractors.as_ref()?.items.iter().find(|d| d.lesson == lesson && d.step == step).map(|d| d.values)
    }

    /// Parse every source; `sources` are (path relative to `game/`, text). Unknown paths are ignored;
    /// `schema/**` and `usability/**` belong to other tools. Parse and validation errors go to `errors`.
    pub fn load(sources: &[(String, String)]) -> GameData {
        let mut d = GameData::default();
        let mut sorted: Vec<&(String, String)> = sources.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(&b.0));
        for (path, text) in sorted {
            let p = path.replace('\\', "/");
            let parts: Vec<&str> = p.split('/').collect();
            match parts.as_slice() {
                ["campaign.json"] => d.campaign = parse(&p, text, &mut d.errors),
                ["ranks.json"] => d.ranks = parse(&p, text, &mut d.errors),
                ["badges.json"] => d.badges = parse(&p, text, &mut d.errors),
                ["coverage_game.json"] => d.coverage = parse(&p, text, &mut d.errors),
                ["review", "distractors.json"] => d.distractors = parse(&p, text, &mut d.errors),
                ["worlds", f] if f.ends_with(".json") => {
                    if let Some(w) = parse::<WorldFile>(&p, text, &mut d.errors) {
                        d.worlds.push(w);
                    }
                }
                ["minigames", f] if f.ends_with(".json") => {
                    if let Some(m) = parse::<MiniGameFile>(&p, text, &mut d.errors) {
                        let stem = f.trim_end_matches(".json");
                        if m.id() != stem {
                            d.errors.push(DataError { path: p.clone(), message: format!("id \"{}\" differs from the file name", m.id()) });
                        }
                        if d.minigames.insert(m.id().to_string(), m).is_some() {
                            d.errors.push(DataError { path: p.clone(), message: "duplicate mini-game id".into() });
                        }
                    }
                }
                ["bosses" | "labs", _, "lesson.json"] => d.lesson_sources.push((p.clone(), text.clone())),
                ["bosses" | "labs", _, "reader.md"] => d.readers.push((p.clone(), text.clone())),
                ["bosses" | "labs", _, "meta.json"] => d.metas.push((p.clone(), text.clone())),
                _ => {}
            }
        }
        if let Some(c) = &d.campaign {
            let order = |id: &str| c.worlds.iter().position(|w| w == id).unwrap_or(usize::MAX);
            d.worlds.sort_by_key(|w| order(&w.id));
        }
        let errs = validate(&d);
        d.errors.extend(errs);
        d
    }

    /// Load every file under `dir` (the `game/` folder).
    pub fn load_dir(dir: &Path) -> GameData {
        let mut sources = Vec::new();
        collect(dir, dir, &mut sources);
        GameData::load(&sources)
    }
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            collect(root, &p, out);
        } else if matches!(p.extension().and_then(|e| e.to_str()), Some("json" | "md")) {
            if let (Ok(rel), Ok(text)) = (p.strip_prefix(root), std::fs::read_to_string(&p)) {
                out.push((rel.to_string_lossy().replace('\\', "/"), text));
            }
        }
    }
}

/// Ranks of section 5.2, used when `ranks.json` is missing (tests, partial content).
pub fn default_ranks() -> Vec<Rank> {
    [
        ("Neuron Newcomer", 0, ""),
        ("Membrane Tinkerer", 150, "You can charge a membrane in your sleep."),
        ("Spike Starter", 400, "Your cells fire when you want them to."),
        ("Synapse Wrangler", 800, "You make messages cross the gap."),
        ("Plasticity Gardener", 1400, "Your synapses grow and shrink as they learn."),
        ("Gate Keeper", 2200, "Sodium and potassium answer to you."),
        ("Phase-Plane Navigator", 3200, "You read a spike as a path in a plane."),
        ("Compartment Architect", 4500, "You build neurons piece by piece."),
        ("Hines Engineer", 6000, "You solve a whole tree in one sweep."),
        ("Cable Master", 8000, "The whole course is your lab."),
    ]
    .into_iter()
    .map(|(t, x, s)| Rank { title: t.into(), xp: x, text: s.into() })
    .collect()
}

/// Structural rules that need no tutorial manifest and no lesson files (section 13.3 field rules
/// that are local to the game tree). Cross-checks against `tutorial/**` belong to bionet-game-check.
pub fn validate(d: &GameData) -> Vec<DataError> {
    let mut errs = Vec::new();
    let mut err = |path: &str, m: String| errs.push(DataError { path: path.to_string(), message: m });
    let check_schema = |path: &str, s: u32, err: &mut dyn FnMut(&str, String)| {
        if s != GAME_SCHEMA_VERSION {
            err(path, format!("schema {s}, expected {GAME_SCHEMA_VERSION}"));
        }
    };
    if let Some(c) = &d.campaign {
        check_schema("campaign.json", c.schema, &mut err);
        let mut seen = std::collections::BTreeSet::new();
        for w in &c.worlds {
            if !seen.insert(w) {
                err("campaign.json", format!("world {w} listed twice"));
            }
            if d.world(w).is_none() {
                err("campaign.json", format!("world {w} has no world file"));
            }
        }
        for [a, b] in &c.edges {
            for x in [a, b] {
                if x != "summit" && !c.worlds.contains(x) {
                    err("campaign.json", format!("edge names unknown world {x}"));
                }
            }
        }
        if edges_cyclic(&c.edges) {
            err("campaign.json", "edges form a cycle".into());
        }
        let df = &c.defaults;
        if !(df.scientist_ratio > 0.0 && df.scientist_ratio <= 1.0) {
            err("campaign.json", "defaults.scientist_ratio must be in (0, 1]".into());
        }
        if df.review_intervals.len() != 5 || df.review_intervals.windows(2).any(|w| w[0] >= w[1]) || df.review_intervals[0] < 1 {
            err("campaign.json", "defaults.review_intervals must be 5 increasing day counts".into());
        }
    }
    let mut world_ids = std::collections::BTreeSet::new();
    for w in &d.worlds {
        let path = format!("worlds/{}.json", w.id);
        check_schema(&path, w.schema, &mut err);
        if !world_ids.insert(w.id.clone()) {
            err(&path, format!("duplicate world id {}", w.id));
        }
        if !WORLD_COLORS.contains(&w.color.as_str()) {
            err(&path, format!("color {} is not a world colour token", w.color));
        }
        if !WORLD_ICONS.contains(&w.icon.as_str()) {
            err(&path, format!("icon {} is not a game icon name", w.icon));
        }
        if let Some([a, b]) = w.pages {
            if a > b {
                err(&path, "pages must be [first, last]".into());
            }
        }
        let mut node_ids = std::collections::BTreeSet::new();
        let bosses: Vec<usize> = w.nodes.iter().enumerate().filter(|(_, n)| n.kind == NodeKind::Boss).map(|(i, _)| i).collect();
        if bosses.len() > 1 {
            err(&path, "more than one boss node".into());
        }
        if bosses.first().is_some_and(|&bi| w.nodes.iter().skip(bi + 1).any(|n| n.kind == NodeKind::Level)) {
            err(&path, "the boss must be the last node on the path".into());
        }
        for n in &w.nodes {
            if !node_ids.insert(n.id.clone()) {
                err(&path, format!("node {} listed twice", n.id));
            }
            match (&n.attach_to, n.kind.is_main()) {
                (Some(_), true) => err(&path, format!("node {}: attach_to is only for labs and mini-games", n.id)),
                (Some(a), false) if !w.nodes.iter().any(|m| m.id == *a && m.kind == NodeKind::Level) => {
                    err(&path, format!("node {}: attach_to {a} is not a level node of this world", n.id));
                }
                _ => {}
            }
            if n.kind == NodeKind::Minigame && !d.minigames.contains_key(&n.id) && !d.minigames.is_empty() {
                err(&path, format!("node {}: no file minigames/{}.json", n.id, n.id));
            }
            if let Some(s) = &n.stars {
                if let Some(r) = s.scientist_ratio {
                    if !(r > 0.0 && r <= 1.0) {
                        err(&path, format!("node {}: scientist_ratio must be in (0, 1]", n.id));
                    }
                }
                if s.hint_allowance.is_some_and(|h| h > 3) {
                    err(&path, format!("node {}: hint_allowance must be 0 to 3", n.id));
                }
                for m in &s.master_extra {
                    if let MasterExtra::Bonus { id } = m {
                        if !n.bonus.iter().any(|b| b.id == *id) {
                            err(&path, format!("node {}: master_extra names unknown bonus {id}", n.id));
                        }
                    }
                }
            }
            let mut bonus_ids = std::collections::BTreeSet::new();
            for b in &n.bonus {
                if let Err(e) = b.rule() {
                    err(&path, format!("node {}: {e}", n.id));
                }
                if b.text.chars().count() > 60 {
                    err(&path, format!("node {}: bonus {} text longer than 60 characters", n.id, b.id));
                }
                if !bonus_ids.insert(b.id.clone()) {
                    err(&path, format!("node {}: bonus id {} twice", n.id, b.id));
                }
            }
            for t in &n.time_trial {
                if !(t.gold_s < t.silver_s && t.silver_s < t.bronze_s && t.gold_s > 0.0) {
                    err(&path, format!("node {}: time trial {} needs 0 < gold < silver < bronze", n.id, t.step));
                }
            }
            if !n.kind.is_lesson() && (n.stars.is_some() || !n.bonus.is_empty() || !n.time_trial.is_empty()) {
                err(&path, format!("node {}: mini-games have no stars, bonus or time trials", n.id));
            }
        }
        if let Some(rc) = &w.reading_card {
            if rc.entries.is_empty() || rc.entries.len() > 8 {
                err(&path, "reading_card needs 1 to 8 entries".into());
            }
        }
    }
    if let Some(r) = &d.ranks {
        check_schema("ranks.json", r.schema, &mut err);
        if r.ranks.first().map(|x| x.xp) != Some(0) {
            err("ranks.json", "the first rank must start at 0 XP".into());
        }
        if r.ranks.windows(2).any(|w| w[0].xp >= w[1].xp) {
            err("ranks.json", "rank thresholds must strictly increase".into());
        }
    }
    if let Some(b) = &d.badges {
        check_schema("badges.json", b.schema, &mut err);
        let mut ids = std::collections::BTreeSet::new();
        for x in &b.badges {
            if !ids.insert(x.id.clone()) {
                err("badges.json", format!("duplicate badge id {}", x.id));
            }
            if x.id.starts_with("world:") || x.id.starts_with("boss:") {
                err("badges.json", format!("badge {}: world: and boss: badges are generated from the campaign", x.id));
            }
            if ![25, 50, 100].contains(&x.xp) {
                err("badges.json", format!("badge {}: xp must be 25, 50 or 100", x.id));
            }
            if x.hidden && x.riddle.as_deref().is_none_or(|r| r.trim().is_empty()) {
                err("badges.json", format!("badge {}: hidden badges need a riddle", x.id));
            }
            match &x.trigger {
                Trigger::Detector { id } if !DETECTOR_IDS.contains(&id.as_str()) => {
                    err("badges.json", format!("badge {}: unknown detector {id}", x.id))
                }
                Trigger::Event { name } if !EVENT_TRIGGERS.contains(&name.as_str()) => {
                    err("badges.json", format!("badge {}: unknown event {name}", x.id))
                }
                Trigger::Coverage { fraction } if !(*fraction > 0.0 && *fraction <= 1.0) => {
                    err("badges.json", format!("badge {}: coverage fraction must be in (0, 1]", x.id))
                }
                _ => {}
            }
        }
    }
    for (id, m) in &d.minigames {
        let path = format!("minigames/{id}.json");
        check_schema(&path, m.schema(), &mut err);
        match m {
            MiniGameFile::Sequence(g) => {
                if !(4..=9).contains(&g.cards.len()) {
                    err(&path, "sequence needs 4 to 9 cards".into());
                }
            }
            MiniGameFile::HotspotHunt(g) => {
                if g.prompts.is_empty() {
                    err(&path, "hotspot_hunt needs at least one prompt".into());
                }
            }
            MiniGameFile::SpotTheSlip(g) => {
                if g.quote_words > 25 {
                    err(&path, "a slip quotes at most 25 words".into());
                }
                if let SlipQuestion::Choice { options, correct, .. } = &g.question {
                    if *correct >= options.len() || options.len() < 2 {
                        err(&path, "choice question needs 2+ options and a valid correct index".into());
                    }
                }
            }
            MiniGameFile::Estimate(g) => {
                let [lo, hi] = g.range;
                if !(lo > 0.0 && lo < hi && g.answer >= lo && g.answer <= hi) {
                    err(&path, "estimate needs 0 < lo < hi and the answer inside the range".into());
                }
            }
        }
    }
    errs
}

fn edges_cyclic(edges: &[[String; 2]]) -> bool {
    let mut nodes: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for [a, b] in edges {
        nodes.insert(a);
        nodes.insert(b);
    }
    // Kahn's algorithm.
    let mut indeg: BTreeMap<&str, usize> = nodes.iter().map(|n| (*n, 0)).collect();
    for [_, b] in edges {
        *indeg.get_mut(b.as_str()).unwrap() += 1;
    }
    let mut queue: Vec<&str> = indeg.iter().filter(|(_, d)| **d == 0).map(|(n, _)| *n).collect();
    let mut seen = 0;
    while let Some(n) = queue.pop() {
        seen += 1;
        for [a, b] in edges {
            if a == n {
                let d = indeg.get_mut(b.as_str()).unwrap();
                *d -= 1;
                if *d == 0 {
                    queue.push(b);
                }
            }
        }
    }
    seen != nodes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn src(path: &str, text: &str) -> (String, String) {
        (path.to_string(), text.to_string())
    }

    #[test]
    fn spec_world_example_parses() {
        let text = r#"{
          "schema": 1, "id": "w2", "unit": 2, "title": "Spike Springs",
          "tagline": "Charge a membrane until it fires.", "story": "The springs are full of charge.",
          "color": "info", "icon": "bolt", "pages": [41, 74],
          "nodes": [
            {"id": "bionet.tutorial.t02_01_charge_ohm", "kind": "level"},
            {"id": "bionet.tutorial.t02_05_if_neuron", "kind": "level",
             "stars": {"scientist_ratio": 0.6, "hint_allowance": 1, "master_extra": []},
             "bonus": [{"id": "fast_fit", "kind": "max_runs", "step": "match_tau", "n": 2, "medal": "silver",
                        "text": "Fit the cell in 2 runs or fewer"}],
             "time_trial": [{"step": "match_tau", "gold_s": 40, "silver_s": 80, "bronze_s": 160}]},
            {"id": "bionet.lesson.01_lif", "kind": "lab", "attach_to": "bionet.tutorial.t02_05_if_neuron"},
            {"id": "bionet.game.boss.b2_spike_sculptor", "kind": "boss",
             "stars": {"hint_allowance": 2, "master_extra": [{"kind": "max_runs", "step": "m1_forty_hz", "n": 2}]},
             "bonus": [{"id": "no_hints", "kind": "no_hints", "medal": "silver", "text": "Beat the boss with no hints"}]}
          ],
          "reading_card": {"title": "Further reading for Chapter 2", "entries": [{"author": "A", "year": 1999, "title": "T"}]}
        }"#;
        let w: WorldFile = serde_json::from_str(text).unwrap();
        assert_eq!(w.nodes.len(), 4);
        assert_eq!(w.nodes[1].bonus[0].rule().unwrap(), BonusRule::MaxRuns { step: "match_tau".into(), n: 2 });
        assert_eq!(w.nodes[3].stars.as_ref().unwrap().master_extra[0], MasterExtra::MaxRuns { step: "m1_forty_hz".into(), n: 2 });
        assert_eq!(w.nodes[1].time_trial[0].medal_for(39.0), Some(Medal::Gold));
        assert_eq!(w.nodes[1].time_trial[0].medal_for(100.0), Some(Medal::Bronze));
        assert_eq!(w.nodes[1].time_trial[0].medal_for(161.0), None);
        let d = GameData::load(&[src("worlds/w02_spike_springs.json", text)]);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    #[test]
    fn unknown_fields_fail() {
        let d = GameData::load(&[src("ranks.json", r#"{"schema":1,"ranks":[{"title":"A","xp":0,"txt":""}]}"#)]);
        assert_eq!(d.errors.len(), 1);
        assert!(serde_json::from_str::<NodeSpec>(r#"{"id":"x","kind":"level","stras":{}}"#).is_err());
        assert!(serde_json::from_str::<MiniGameFile>(r#"{"kind":"estimate","id":"e","title":"t","question":"q","answer":1,"unit":"","range":[0.1,10],"explain":"","page":1,"oops":1}"#).is_err());
    }

    #[test]
    fn spec_campaign_badges_minigame_parse() {
        let campaign = r#"{"schema": 1,
         "worlds": ["w0"], "edges": [["w0","summit"]],
         "summit": {"node": "bionet.game.boss.finale_model_chooser", "title": "The Summit",
                    "tagline": "Pick the simplest model that answers the question.", "suggest_after": ["b1"]},
         "defaults": {"scientist_ratio": 0.6, "hint_allowance": 1, "boss_hint_allowance": 2,
                      "review_daily": 5, "review_intervals": [1, 3, 7, 14, 30], "freeze_every": 7, "freeze_max": 2,
                      "xp": {"star": 20, "prediction": 10, "quiz": 10, "boss": 50, "mg_first": 10, "mg_later": 5,
                             "review": 5, "review_daily_cap": 10, "daily_experiment": 15,
                             "medal": {"bronze": 5, "silver": 10, "gold": 20},
                             "figure": 5, "equation": 2, "glossary": 1}}}"#;
        let c: CampaignFile = serde_json::from_str(campaign).unwrap();
        assert_eq!(c.defaults, Defaults::default());
        let badges = r#"{"schema": 1, "badges": [
          {"id": "sharp_eye_10", "title": "Sharp Eye", "desc": "Get 10 predictions right the first time.",
           "category": "campaign", "xp": 25, "hidden": false,
           "trigger": {"kind": "count", "of": "first_preds_right", "at_least": 10}},
          {"id": "synfire_chain", "title": "Domino Effect", "desc": "Build a chain of 4 groups that fire one after another.",
           "category": "discovery", "xp": 100, "hidden": true, "riddle": "Some chains pass a wave of spikes along.",
           "page": 33, "world": "w1", "trigger": {"kind": "detector", "id": "synfire_chain"}}
        ]}"#;
        let b: BadgesFile = serde_json::from_str(badges).unwrap();
        assert_eq!(b.badges[0].trigger, Trigger::Count { of: Counter::FirstPredsRight, at_least: 10 });
        let mg = r#"{"schema": 1, "id": "mg_seq_fig2_10", "kind": "sequence", "title": "Put the program in order",
         "book": {"pages": [62], "figures": ["2.10"]}, "lesson": "bionet.tutorial.t02_08_euler_methods",
         "prompt": "These are the steps of the integrate-and-fire program. Put them in order.",
         "cards": ["a", "b", "c", "d", "e", "f"],
         "explain": "The exact step uses the exponential."}"#;
        let d = GameData::load(&[src("minigames/mg_seq_fig2_10.json", mg), src("badges.json", badges)]);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        assert_eq!(d.minigames["mg_seq_fig2_10"].kind_name(), "sequence");
        assert_eq!(d.minigames["mg_seq_fig2_10"].page(), Some(62));
    }

    #[test]
    fn validation_catches_rules() {
        let bad_world = r#"{"id":"w9","title":"X","color":"pink","icon":"cat","nodes":[
            {"id":"b","kind":"boss"},{"id":"l","kind":"level"},
            {"id":"lab","kind":"lab","attach_to":"nope"},
            {"id":"l2","kind":"level","stars":{"hint_allowance":5},
             "bonus":[{"id":"t","kind":"tight","step":"s","condition":0,"tol_factor":1.5,"medal":"gold","text":"x"}],
             "time_trial":[{"step":"s","gold_s":50,"silver_s":40,"bronze_s":60}]}]}"#;
        let d = GameData::load(&[src("worlds/w9.json", bad_world), src("ranks.json", r#"{"ranks":[{"title":"a","xp":5},{"title":"b","xp":5}]}"#)]);
        let msgs: Vec<String> = d.errors.iter().map(|e| e.message.clone()).collect();
        for want in ["not a world colour", "not a game icon", "boss must be the last", "attach_to nope", "hint_allowance", "tol_factor", "gold < silver", "start at 0", "strictly increase"] {
            assert!(msgs.iter().any(|m| m.contains(want)), "missing {want}: {msgs:?}");
        }
    }

    #[test]
    fn cycle_detection() {
        let e = |a: &str, b: &str| [a.to_string(), b.to_string()];
        assert!(!edges_cyclic(&[e("w0", "w1"), e("w1", "w2"), e("w1", "w3"), e("w2", "summit"), e("w3", "summit")]));
        assert!(edges_cyclic(&[e("w0", "w1"), e("w1", "w0")]));
    }

    #[test]
    fn worlds_sorted_by_campaign() {
        let w = |id: &str| format!(r#"{{"id":"{id}","title":"{id}","color":"info","icon":"bolt","nodes":[]}}"#);
        let d = GameData::load(&[
            src("campaign.json", r#"{"worlds":["w1","w0"]}"#),
            src("worlds/a.json", &w("w0")),
            src("worlds/b.json", &w("w1")),
        ]);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        assert_eq!(d.worlds.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(), vec!["w1", "w0"]);
    }

    #[test]
    fn real_game_tree_loads() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game");
        if !dir.join("campaign.json").is_file() {
            return; // content not in this copy
        }
        let d = GameData::load_dir(&dir);
        assert!(d.errors.is_empty(), "{:#?}", d.errors);
        assert_eq!(d.worlds.len(), 9, "w0..w7 + summit");
        assert!(!d.lesson_sources.is_empty() && !d.metas.is_empty());
    }

    #[test]
    fn default_ranks_match_plan() {
        let r = default_ranks();
        assert_eq!(r.len(), 10);
        assert_eq!(r[3].title, "Synapse Wrangler");
        assert_eq!(r[9].xp, 8000);
    }
}
