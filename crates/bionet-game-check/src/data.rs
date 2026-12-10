//! Serde types of the game data files (docs/plans/game.md §13). Every struct denies unknown
//! fields, so a typo fails the checker. The JSON Schemas in `game/schema/*.schema.json` describe
//! the same shapes for authors; `crate::schema` validates every file against them as well.
//!
//! These types are the checker's own copy until L-game-app delivers `bionet-game-data` (§17.3
//! step 1); field names follow §13 exactly so the two can be swapped.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn is_false(b: &bool) -> bool {
    !*b
}

// ---------------------------------------------------------------- campaign.json (§13.4)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Campaign {
    pub schema: u32,
    pub worlds: Vec<String>,
    pub edges: Vec<[String; 2]>,
    pub summit: Summit,
    pub defaults: Defaults,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summit {
    pub node: String,
    pub title: String,
    pub tagline: String,
    pub suggest_after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defaults {
    pub scientist_ratio: f64,
    pub hint_allowance: u32,
    pub boss_hint_allowance: u32,
    pub review_daily: u32,
    pub review_intervals: Vec<u32>,
    pub freeze_every: u32,
    pub freeze_max: u32,
    pub xp: XpTable,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MedalXp {
    pub bronze: u32,
    pub silver: u32,
    pub gold: u32,
}

// ---------------------------------------------------------------- worlds/*.json (§13.3)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub schema: u32,
    pub id: String,
    /// Tutorial unit number (W0..W7); absent for the Summit and for test fixtures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<u32>,
    pub title: String,
    pub tagline: String,
    pub story: String,
    pub color: String,
    pub icon: String,
    pub pages: [u32; 2],
    /// Title of the generated `world:<id>` badge; default "{title} Cleared".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_title: Option<String>,
    pub nodes: Vec<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reading_card: Option<ReadingCard>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    Level,
    Boss,
    Lab,
    Minigame,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach_to: Option<String>,
    /// Suggested prerequisites (soft locks) for optional nodes; levels use their lesson's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prerequisites: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<StarRules>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bonus: Vec<Bonus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub time_trial: Vec<TimeTrial>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarRules {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scientist_ratio: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint_allowance: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub master_extra: Vec<MasterExtra>,
}

/// `{"kind": "max_runs", "step", "n"}`, `{"kind": "max_total_runs", "n"}`, `{"kind": "bonus", "id"}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MasterExtra {
    MaxRuns { step: String, n: u32 },
    MaxTotalRuns { n: u32 },
    Bonus { id: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Medal {
    Bronze,
    Silver,
    Gold,
}

/// Bonus objectives (§4.5); every kind carries `id`, `medal` and `text`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Bonus {
    MaxRuns { id: String, step: String, n: u32, medal: Medal, text: String },
    MaxTotalRuns { id: String, n: u32, medal: Medal, text: String },
    NoHints { id: String, medal: Medal, text: String },
    Tight { id: String, step: String, condition: usize, tol_factor: f64, medal: Medal, text: String },
    PredictAll { id: String, medal: Medal, text: String },
    /// Finale: every case's choice right on its first lock (§7).
    FirstTryAll { id: String, medal: Medal, text: String },
}

impl Bonus {
    pub fn id(&self) -> &str {
        match self {
            Bonus::MaxRuns { id, .. } | Bonus::MaxTotalRuns { id, .. } | Bonus::NoHints { id, .. } | Bonus::Tight { id, .. } | Bonus::PredictAll { id, .. } | Bonus::FirstTryAll { id, .. } => id,
        }
    }
    pub fn medal(&self) -> Medal {
        match self {
            Bonus::MaxRuns { medal, .. } | Bonus::MaxTotalRuns { medal, .. } | Bonus::NoHints { medal, .. } | Bonus::Tight { medal, .. } | Bonus::PredictAll { medal, .. } | Bonus::FirstTryAll { medal, .. } => *medal,
        }
    }
    pub fn text(&self) -> &str {
        match self {
            Bonus::MaxRuns { text, .. } | Bonus::MaxTotalRuns { text, .. } | Bonus::NoHints { text, .. } | Bonus::Tight { text, .. } | Bonus::PredictAll { text, .. } | Bonus::FirstTryAll { text, .. } => text,
        }
    }
    /// The run step the objective names, if any.
    pub fn step(&self) -> Option<&str> {
        match self {
            Bonus::MaxRuns { step, .. } | Bonus::Tight { step, .. } => Some(step),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeTrial {
    pub step: String,
    pub gold_s: f64,
    pub silver_s: f64,
    pub bronze_s: f64,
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

// ---------------------------------------------------------------- ranks.json, badges.json (§13.5)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ranks {
    pub schema: u32,
    pub ranks: Vec<Rank>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rank {
    pub title: String,
    pub xp: u32,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Badges {
    pub schema: u32,
    pub badges: Vec<Badge>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BadgeCategory {
    Campaign,
    Practice,
    Codex,
    Discovery,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Badge {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub category: BadgeCategory,
    pub xp: u32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub riddle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<String>,
    /// Level to offer from the discovery card ("Try the level", §11.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    pub trigger: Trigger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Trigger {
    Count { of: String, at_least: u32 },
    WorldDone { world: String },
    LevelDone { id: String },
    Coverage { fraction: f64 },
    Detector { id: String },
    Event { name: String },
}

/// `of` values of `count` triggers (§13.5).
pub const COUNT_OF: &[&str] = &[
    "levels_done",
    "bosses_done",
    "total_stars",
    "three_star_levels",
    "clean_levels",
    "first_preds_right",
    "first_quiz_right",
    "review_right",
    "myth_cleared",
    "best_streak",
    "daily_done",
    "medals",
    "gold_medals",
    "glossary",
    "figures_passed",
    "equations",
    "tables",
    "errata",
    "reading",
    "sequence_solved",
    "examples_opened",
];

/// Detector ids of §11.2 (L-game-app implements one pure function per id).
pub const DETECTOR_IDS: &[&str] = &[
    "first_run",
    "first_spike_sandbox",
    "first_action_potential",
    "builder",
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

/// Event names of `event` triggers.
pub const EVENT_NAMES: &[&str] = &["skip_ahead", "figure_match", "saver"];

// ---------------------------------------------------------------- coverage_game.json (§13.7)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageGame {
    pub schema: u32,
    pub items: Vec<CoverageItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageItem {
    pub item: String,
    pub nodes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<String>,
    /// Boss/lab steps that cover the item ("<node id>#<step id>").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

// ---------------------------------------------------------------- minigames/*.json (§13.6)

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookRef {
    pub pages: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub figures: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub equations: Vec<String>,
}

/// One mini-game item (§8.3, §13.6). Every kind carries `schema`, `id`, `title`, `book` and
/// `lesson` (the level whose card shows it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MiniGame {
    Sequence {
        schema: u32,
        id: String,
        title: String,
        book: BookRef,
        lesson: String,
        prompt: String,
        /// Cards in the correct order (the app shuffles them).
        cards: Vec<String>,
        explain: String,
    },
    HotspotHunt {
        schema: u32,
        id: String,
        title: String,
        book: BookRef,
        lesson: String,
        /// Tutorial `diagram` widget spec, repository-relative.
        diagram: String,
        prompts: Vec<HotspotPrompt>,
    },
    SpotTheSlip {
        schema: u32,
        id: String,
        title: String,
        book: BookRef,
        lesson: String,
        page: u32,
        claim: String,
        /// Words quoted verbatim from the book (0 = paraphrase).
        quote_words: u32,
        question: SlipQuestion,
        correction: String,
    },
    Estimate {
        schema: u32,
        id: String,
        title: String,
        book: BookRef,
        lesson: String,
        question: String,
        answer: f64,
        unit: String,
        range: [f64; 2],
        explain: String,
        page: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HotspotPrompt {
    pub text: String,
    pub hotspot: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SlipQuestion {
    Choice { prompt: String, options: Vec<String>, correct: usize },
    Numeric { prompt: String, answer: f64, tol: f64, unit: String },
}

impl MiniGame {
    pub fn kind(&self) -> &'static str {
        match self {
            MiniGame::Sequence { .. } => "sequence",
            MiniGame::HotspotHunt { .. } => "hotspot_hunt",
            MiniGame::SpotTheSlip { .. } => "spot_the_slip",
            MiniGame::Estimate { .. } => "estimate",
        }
    }
    pub fn schema(&self) -> u32 {
        match self {
            MiniGame::Sequence { schema, .. } | MiniGame::HotspotHunt { schema, .. } | MiniGame::SpotTheSlip { schema, .. } | MiniGame::Estimate { schema, .. } => *schema,
        }
    }
    pub fn id(&self) -> &str {
        match self {
            MiniGame::Sequence { id, .. } | MiniGame::HotspotHunt { id, .. } | MiniGame::SpotTheSlip { id, .. } | MiniGame::Estimate { id, .. } => id,
        }
    }
    pub fn title(&self) -> &str {
        match self {
            MiniGame::Sequence { title, .. } | MiniGame::HotspotHunt { title, .. } | MiniGame::SpotTheSlip { title, .. } | MiniGame::Estimate { title, .. } => title,
        }
    }
    pub fn book(&self) -> &BookRef {
        match self {
            MiniGame::Sequence { book, .. } | MiniGame::HotspotHunt { book, .. } | MiniGame::SpotTheSlip { book, .. } | MiniGame::Estimate { book, .. } => book,
        }
    }
    pub fn lesson(&self) -> &str {
        match self {
            MiniGame::Sequence { lesson, .. } | MiniGame::HotspotHunt { lesson, .. } | MiniGame::SpotTheSlip { lesson, .. } | MiniGame::Estimate { lesson, .. } => lesson,
        }
    }
    /// Learner-facing texts (writing-level lint).
    pub fn texts(&self) -> Vec<String> {
        let mut t = vec![self.title().to_string()];
        match self {

            MiniGame::Sequence { prompt, cards, explain, .. } => {
                t.push(prompt.clone());
                t.extend(cards.iter().cloned());
                t.push(explain.clone());
            }
            MiniGame::HotspotHunt { prompts, .. } => t.extend(prompts.iter().map(|p| p.text.clone())),
            MiniGame::SpotTheSlip { claim, question, correction, .. } => {
                t.push(claim.clone());
                match question {
                    SlipQuestion::Choice { prompt, options, .. } => {
                        t.push(prompt.clone());
                        t.extend(options.iter().cloned());
                    }
                    SlipQuestion::Numeric { prompt, .. } => t.push(prompt.clone()),
                }
                t.push(correction.clone());
            }
            MiniGame::Estimate { question, explain, .. } => t.extend([question.clone(), explain.clone()]),
        }
        t
    }
}

// ---------------------------------------------------------------- review/distractors.json (§10.2)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Distractors {
    pub schema: u32,
    pub items: Vec<Distractor>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Distractor {
    pub lesson: String,
    pub step: String,
    pub values: [f64; 3],
}

// ---------------------------------------------------------------- fixture expectations (§16.3)

/// `crates/bionet-game-check/fixtures/personas.json`: the scripted learners of §16.3 and the
/// exact results the rules must give on the practice world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonaFile {
    pub schema: u32,
    pub world: String,
    pub day: i64,
    pub facts: FixtureFacts,
    pub personas: Vec<Persona>,
    pub next_day: NextDay,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixtureFacts {
    pub predictions: u32,
    pub choice_predictions: u32,
    pub numeric_predictions: u32,
    pub quiz: u32,
    pub challenges_in: Vec<String>,
    pub hints_in: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Persona {
    pub id: String,
    pub policy: Policy,
    pub stars: Vec<u8>,
    pub total_stars: u32,
    pub xp: u32,
    pub xp_parts: BTreeMap<String, u32>,
    pub rank: String,
    pub badges: Vec<String>,
    pub deck_due_d1: u32,
    pub deck_due_d3: u32,
    pub deck_kinds_d1: BTreeMap<String, u32>,
}

/// Learner policy (§16.3 driver).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// "right" | "wrong" | "right_except"
    pub prediction: String,
    /// "<lesson id>/<step id>" predictions answered wrong under right_except.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wrong: Vec<String>,
    /// "<lesson id>/<step id>" -> hints opened; "*" opens every hint of every step.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hints: BTreeMap<String, u32>,
    /// "Show me the answer" on every manipulation and challenge.
    #[serde(default, skip_serializing_if = "is_false")]
    pub show_answer_all: bool,
    /// "first_try_right" | "first_try_wrong"
    pub quiz: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NextDay {
    pub persona: String,
    pub offered: u32,
    pub due_after: i64,
    pub box_after: u32,
    pub xp_gain: u32,
    pub streak: u32,
    pub replay_persona: String,
    pub replay_level: String,
}
