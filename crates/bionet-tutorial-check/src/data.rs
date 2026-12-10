//! Serde types of the tutorial data files (schemas in `tutorial/schema/*.schema.json`).
//! Every struct denies unknown fields, so a typo fails the checker.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    R0,
    R0j,
    #[serde(rename = "needs")]
    Needs,
}

// ---------------------------------------------------------------- tutorial.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: u32,
    pub title: String,
    pub book: BookInfo,
    pub units: Vec<UnitEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookInfo {
    pub author: String,
    pub title: String,
    pub draft: String,
    pub pages: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitEntry {
    pub unit: u32,
    pub dir: String,
    pub title: String,
    pub chapter_title: String,
    pub pages: [u32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    pub lessons: Vec<LessonEntry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LessonEntry {
    pub id: String,
    pub title: String,
    pub book_ref: String,
    pub sections: Vec<String>,
    pub pages: Vec<[u32; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also_pages: Vec<[u32; 2]>,
    pub tier: Tier,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier_note: Option<String>,
}

impl Manifest {
    /// Every lesson with its unit, in course order.
    pub fn lessons(&self) -> impl Iterator<Item = (&UnitEntry, &LessonEntry)> {
        self.units.iter().flat_map(|u| u.lessons.iter().map(move |l| (u, l)))
    }
    pub fn lesson(&self, id: &str) -> Option<(&UnitEntry, &LessonEntry)> {
        self.lessons().find(|(_, l)| l.id == id)
    }
    /// Position of a lesson in course order.
    pub fn position(&self, id: &str) -> Option<usize> {
        self.lessons().position(|(_, l)| l.id == id)
    }
}

// ---------------------------------------------------------------- unit.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitFile {
    pub schema: u32,
    pub unit: u32,
    pub title: String,
    pub chapter_title: String,
    pub pages: [u32; 2],
    pub summary: String,
    pub lessons: Vec<String>,
    pub recap: Vec<String>,
    pub goals: Vec<String>,
}

// ---------------------------------------------------------------- meta.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Meta {
    pub schema: u32,
    pub lesson: String,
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
    pub pins: Vec<Pin>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub step: String,
    pub condition: String,
    pub value: f64,
    #[serde(default)]
    pub tol: Option<f64>,
    #[serde(default)]
    pub seed: Option<u64>,
}

impl Meta {
    /// Plan labels (S<k>) implemented by some step.
    pub fn plan_labels(&self) -> std::collections::BTreeSet<&str> {
        self.steps.values().flat_map(|s| s.plan.iter().map(String::as_str)).collect()
    }
    pub fn seeds(&self) -> u64 {
        self.seed_count.unwrap_or(20)
    }
}

/// A `requires` token: (kind, value). Kinds: component, instrument, widget, feature, lane.
pub fn parse_requirement(s: &str) -> Result<(&str, &str), String> {
    let (k, v) = s.split_once(':').ok_or_else(|| format!("requirement '{s}' must be <kind>:<value>"))?;
    if !matches!(k, "component" | "instrument" | "widget" | "feature" | "lane") {
        return Err(format!("requirement '{s}': unknown kind '{k}' (component, instrument, widget, feature, lane)"));
    }
    if v.is_empty() || !v.chars().all(|c| c.is_ascii_alphanumeric() || "_.:-".contains(c)) {
        return Err(format!("requirement '{s}': bad value"));
    }
    Ok((k, v))
}

// ---------------------------------------------------------------- glossary.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glossary {
    pub schema: u32,
    pub terms: Vec<Term>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub term: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    pub short: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lessons: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub see: Vec<String>,
}

impl Glossary {
    /// Lower-case term and alias names -> term.
    pub fn names(&self) -> BTreeMap<String, &Term> {
        let mut m = BTreeMap::new();
        for t in &self.terms {
            m.insert(t.term.to_lowercase(), t);
            for a in &t.aliases {
                m.insert(a.to_lowercase(), t);
            }
        }
        m
    }
}

// ---------------------------------------------------------------- coverage.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub schema: u32,
    pub sections: Vec<SectionRow>,
    pub equations: Vec<EquationRow>,
    pub figures: Vec<FigureRow>,
    pub tables: Vec<TableRow>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub lesson: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CovMode {
    Lesson,
    ReadingCard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FigMode {
    S,
    W,
    D,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionRow {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<u32>,
    pub sections: Vec<String>,
    pub pages: [u32; 2],
    pub targets: Vec<Target>,
    pub mode: CovMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Justified exception from the mandate "every book item is a graded lab step" (front/back
    /// matter, bibliographies, draft stubs that cannot be simulated). Required on reading cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquationRow {
    pub equations: Vec<String>,
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FigureRow {
    pub figure: String,
    pub mode: FigMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
    pub targets: Vec<Target>,
    /// Justified exception from the mandate "every book item is a graded lab step" (front/back
    /// matter, bibliographies, draft stubs that cannot be simulated). Required on reading cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableRow {
    pub table: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub targets: Vec<Target>,
    /// Justified exception from the mandate "every book item is a graded lab step" (front/back
    /// matter, bibliographies, draft stubs that cannot be simulated). Required on reading cards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception: Option<String>,
}

impl Coverage {
    /// Every target of every row with a row label (for error messages).
    pub fn all_targets(&self) -> Vec<(String, &Target)> {
        let mut v = Vec::new();
        for r in &self.sections {
            v.extend(r.targets.iter().map(|t| (format!("section '{}'", r.key), t)));
        }
        for r in &self.equations {
            v.extend(r.targets.iter().map(|t| (format!("equations {}", r.equations.join(", ")), t)));
        }
        for r in &self.figures {
            v.extend(r.targets.iter().map(|t| (format!("figure {}", r.figure), t)));
        }
        for r in &self.tables {
            v.extend(r.targets.iter().map(|t| (format!("table {}", r.table), t)));
        }
        v
    }

    /// Every recorded exception with a row label.
    pub fn exceptions(&self) -> Vec<(String, &str)> {
        let mut v = Vec::new();
        v.extend(self.sections.iter().filter_map(|r| r.exception.as_deref().map(|e| (format!("section '{}'", r.key), e))));
        v.extend(self.figures.iter().filter_map(|r| r.exception.as_deref().map(|e| (format!("figure {}", r.figure), e))));
        v.extend(self.tables.iter().filter_map(|r| r.exception.as_deref().map(|e| (format!("table {}", r.table), e))));
        v
    }
}

/// An exception is justified when it says why in at least `MIN_EXCEPTION_WORDS` words.
pub const MIN_EXCEPTION_WORDS: usize = 8;

pub fn exception_justified(e: &str) -> bool {
    e.split_whitespace().count() >= MIN_EXCEPTION_WORDS
}

// ---------------------------------------------------------------- figures.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Figures {
    pub schema: u32,
    pub figures: Vec<FigureEntry>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FigKind {
    Plot,
    Schematic,
    Anatomy,
    Photo,
    Listing,
    TableLike,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FigureEntry {
    pub figure: String,
    pub page: u32,
    pub caption_summary: String,
    pub mode: FigMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<FigKind>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub csv: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub csv_planned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<Target>,
    /// CSV column -> live state for the fit when they are named differently (e.g. the padded Izhikevich `v`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub states: std::collections::BTreeMap<String, String>,
    /// CSV path -> shift of its time axis in ms for the fit (e.g. -dt for a CSV stamped at the end of the step).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub t_offset_ms: std::collections::BTreeMap<String, f64>,
}

// ---------------------------------------------------------------- core_requests.json

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreRequests {
    pub schema: u32,
    pub unit: String,
    #[serde(default)]
    pub glossary_add: Vec<Term>,
    #[serde(default)]
    pub glossary_link: Vec<GlossaryLink>,
    #[serde(default)]
    pub coverage: Vec<CoverageRequest>,
    #[serde(default)]
    pub figures: Vec<FigureRequest>,
    #[serde(default)]
    pub manifest: Vec<ManifestRequest>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GlossaryLink {
    pub term: String,
    #[serde(default)]
    pub lessons: Vec<String>,
    #[serde(default)]
    pub pages: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageOp {
    Add,
    Set,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RowSel {
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub figure: Option<String>,
    #[serde(default)]
    pub table: Option<String>,
    #[serde(default)]
    pub equations: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageRequest {
    pub row: RowSel,
    pub op: CoverageOp,
    pub targets: Vec<Target>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FigureRequest {
    pub figure: String,
    #[serde(default)]
    pub caption_summary: Option<String>,
    #[serde(default)]
    pub csv: Option<Vec<String>>,
    #[serde(default)]
    pub csv_planned: Option<bool>,
    #[serde(default)]
    pub example: Option<String>,
    #[serde(default)]
    pub mode_note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestRequest {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub tier: Option<Tier>,
    #[serde(default)]
    pub needs: Option<Vec<String>>,
    #[serde(default)]
    pub tier_note: Option<String>,
}

// ---------------------------------------------------------------- id rules

pub const UNIT_DIRS: [&str; 8] = [
    "u00_welcome",
    "u01_brain_as_computer",
    "u02_idealized_neurons",
    "u03_idealized_synapses",
    "u04_conductance_models",
    "u05_cables",
    "u06_isolated_neuron",
    "u07_dynamical_systems",
];

/// `t<UU>_<LL>_<slug>`.
pub fn lesson_id_ok(id: &str) -> bool {
    let b = id.as_bytes();
    b.len() > 8
        && b[0] == b't'
        && b[1] == b'0'
        && (b'0'..=b'7').contains(&b[2])
        && b[3] == b'_'
        && b[4].is_ascii_digit()
        && b[5].is_ascii_digit()
        && b[6] == b'_'
        && id[7..].split('_').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

pub fn figure_id_ok(id: &str) -> bool {
    let base = id.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let suffix = id.len() - base.len();
    suffix <= 1 && table_id_ok(base)
}

pub fn table_id_ok(id: &str) -> bool {
    match id.split_once('.') {
        Some((c, n)) => c.len() == 1 && ('1'..='7').contains(&c.chars().next().unwrap()) && !n.is_empty() && n.len() <= 2 && n.chars().all(|x| x.is_ascii_digit()),
        None => false,
    }
}

/// Plan step label `S<k>`.
pub fn is_plan_label(s: &str) -> bool {
    s.len() > 1 && s.starts_with('S') && s[1..].chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ids() {
        assert!(lesson_id_ok("t02_07_isi_fi") && lesson_id_ok("t00_01_welcome"));
        assert!(!lesson_id_ok("t08_01_x") && !lesson_id_ok("t02_7_x") && !lesson_id_ok("t02_07_") && !lesson_id_ok("t02_07_A"));
        assert!(figure_id_ok("2.8") && figure_id_ok("2.8a") && figure_id_ok("5.26") && !figure_id_ok("8.1") && !figure_id_ok("2.8ab"));
        assert!(is_plan_label("S12") && !is_plan_label("S") && !is_plan_label("first_run"));
        assert!(parse_requirement("component:book.poisson_ref").is_ok());
        assert!(parse_requirement("lane:L-stoch").is_ok());
        assert!(parse_requirement("book.x").is_err() && parse_requirement("color:red").is_err());
    }
    #[test]
    fn coverage_exception_field() {
        let row: SectionRow = serde_json::from_str(r#"{"key":"2.6 Annotated bibliography","sections":["2.6"],"pages":[73,73],"targets":[{"lesson":"t02_13_linear_ode"}],"mode":"reading_card","exception":"Back matter: an annotated list of further reading, nothing to simulate."}"#).unwrap();
        assert!(row.exception.as_deref().is_some_and(exception_justified));
        assert!(!exception_justified("bibliography"));
        let plain: SectionRow = serde_json::from_str(r#"{"key":"x","sections":["2.6"],"pages":[73,73],"targets":[{"lesson":"t"}],"mode":"lesson"}"#).unwrap();
        assert!(plain.exception.is_none() && !serde_json::to_string(&plain).unwrap().contains("exception"));
    }
}
