//! The `example.json` sidecar schema (version 1) and its validation rules.
use bionet_core::ir::Kind;
use bionet_doc::{Catalog, CompiledNetwork, Document};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Schema version written in every `example.json`.
pub const EXAMPLE_SCHEMA: u32 = 1;

/// Allowed tags, sorted.
pub const TAGS: [&str; 27] = [
    "adaptation",
    "balance",
    "biophysics",
    "bursting",
    "cable",
    "coding",
    "compartments",
    "dynamics",
    "f_i_curve",
    "firing_patterns",
    "inhibition",
    "ion_channels",
    "learning",
    "memory",
    "network",
    "noise",
    "numerics",
    "oscillation",
    "phase_plane",
    "plasticity",
    "rate_model",
    "refractoriness",
    "resonance",
    "single_neuron",
    "stimulus",
    "synapses",
    "timing",
];

/// Longest allowed sentence (in words) in `one_line`, `what_to_watch` and `try_this`.
pub const MAX_SENTENCE_WORDS: usize = 28;

/// Metadata of one example network.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleMeta {
    /// Always 1.
    pub schema: u32,
    /// Equal to the document's `meta.title`.
    pub title: String,
    /// One sentence for the gallery card; equal to the document's `meta.description`.
    pub one_line: String,
    /// 1 = first steps, 2 = intermediate, 3 = advanced.
    pub difficulty: u8,
    /// 1 to 5 tags from `TAGS`.
    pub tags: Vec<String>,
    /// What to look at while the example runs (plain language).
    pub what_to_watch: String,
    /// 2 to 5 suggested changes.
    pub try_this: Vec<String>,
    /// Behaviour bands checked by the tests.
    pub expected: Expected,
    /// Book provenance (docs/plans/book-gap.md section 7.1, schema v0; final semantics owned by lane L-harness).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book: Option<serde_json::Value>,
    /// Book reproduction checks (section 7.1; checked by the L-harness book checker, not by this crate).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_checks: Option<serde_json::Value>,
}

/// Behaviour that the tests check after running the example for `duration_ms`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// Which engines can run the example.
    pub engines: Engines,
    /// Run length in ms; equal to the document's `protocol.duration_ms`.
    pub duration_ms: f64,
    /// One band per population, sorted by population id.
    pub pops: Vec<PopBand>,
    /// Count relations between populations.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relations: Vec<Relation>,
    /// Mean final weights of builtin STDP projections.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weights: Vec<WeightBand>,
}

/// Engines that can run an example.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Engines {
    /// Only builtin components: bionet-ref and the Julia engine, bit-exact.
    RefAndJulia,
    /// At least one generated component: Julia engine only.
    Julia,
}

/// Total spike count of a population over the run, all neurons together.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PopBand {
    /// Population id.
    pub pop: String,
    /// Smallest accepted count.
    pub count_min: u64,
    /// Largest accepted count.
    pub count_max: u64,
    /// Exact count (planner-measured on bionet-ref); required for `ref_and_julia`, forbidden for `julia`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exact: Option<u64>,
}

/// `count(more) >= factor * count(less)`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    /// Population expected to fire more.
    pub more: String,
    /// Population expected to fire less.
    pub less: String,
    /// Factor, at least 1.
    pub factor: f64,
}

/// Band for the mean final weight (nS) of a `bionet.exp_cond_stdp` projection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WeightBand {
    /// Projection id.
    pub proj: String,
    /// Smallest accepted mean.
    pub mean_min: f64,
    /// Largest accepted mean.
    pub mean_max: f64,
}

impl ExampleMeta {
    /// Parses `example.json`.
    pub fn from_json(s: &str) -> Result<ExampleMeta, String> {
        serde_json::from_str(s).map_err(|e| format!("example.json: {e}"))
    }

    /// Canonical JSON (sorted keys, 2-space indent, trailing newline), the on-disk form.
    pub fn to_json(&self) -> String {
        bionet_doc::canon::to_canonical_json(self)
    }
}

/// The first sentence of `text` with more than `MAX_SENTENCE_WORDS` words, if any.
/// Sentences are the pieces between the characters `.`, `!` and `?`.
pub fn long_sentence(text: &str) -> Option<String> {
    text.split(['.', '!', '?'])
        .find(|s| s.split_whitespace().count() > MAX_SENTENCE_WORDS)
        .map(|s| s.trim().to_string())
}

fn check_text(errs: &mut Vec<String>, field: &str, s: &str, min: usize, max: usize) {
    if !s.is_ascii() {
        errs.push(format!("{field}: must be ASCII"));
    }
    if s.trim() != s {
        errs.push(format!("{field}: leading or trailing whitespace"));
    }
    if s.len() < min || s.len() > max {
        errs.push(format!("{field}: length {} outside {min}..={max}", s.len()));
    }
    if let Some(l) = long_sentence(s) {
        errs.push(format!("{field}: sentence longer than {MAX_SENTENCE_WORDS} words: {l}"));
    }
}

/// True if `id` is one of the four builtin (BNSS-1 native) component ids.
pub fn is_builtin(id: &str) -> bool {
    crate::library::BUILTIN_IDS.contains(&id)
}

/// Validates `meta` against its document (rules V1 to V12 of docs/plans/content.md section 4.3).
/// Returns every violation; empty means valid.
pub fn validate_example(meta: &ExampleMeta, doc: &Document, compiled: &CompiledNetwork, cat: &Catalog) -> Vec<String> {
    let mut e: Vec<String> = Vec::new();
    // V1
    if meta.schema != EXAMPLE_SCHEMA {
        e.push(format!("schema: expected {EXAMPLE_SCHEMA}, found {}", meta.schema));
    }
    // V2
    check_text(&mut e, "title", &meta.title, 3, 80);
    if meta.title != doc.meta.title {
        e.push("title: must equal network.json meta.title".to_string());
    }
    // V3
    check_text(&mut e, "one_line", &meta.one_line, 10, 140);
    if !meta.one_line.ends_with('.') {
        e.push("one_line: must end with '.'".to_string());
    }
    if meta.one_line != doc.meta.description {
        e.push("one_line: must equal network.json meta.description".to_string());
    }
    // V4
    if !(1..=3).contains(&meta.difficulty) {
        e.push(format!("difficulty: {} outside 1..=3", meta.difficulty));
    }
    // V5
    if meta.tags.is_empty() || meta.tags.len() > 5 {
        e.push(format!("tags: {} tags, need 1..=5", meta.tags.len()));
    }
    let mut seen = BTreeSet::new();
    for t in &meta.tags {
        if !TAGS.contains(&t.as_str()) {
            e.push(format!("tags: unknown tag {t}"));
        }
        if !seen.insert(t.as_str()) {
            e.push(format!("tags: duplicate tag {t}"));
        }
    }
    // V6
    check_text(&mut e, "what_to_watch", &meta.what_to_watch, 40, 700);
    if meta.try_this.len() < 2 || meta.try_this.len() > 5 {
        e.push(format!("try_this: {} items, need 2..=5", meta.try_this.len()));
    }
    for (i, t) in meta.try_this.iter().enumerate() {
        check_text(&mut e, &format!("try_this[{i}]"), t, 20, 300);
    }
    // V7
    let ex = &meta.expected;
    if ex.duration_ms != doc.protocol.duration_ms {
        e.push(format!("expected.duration_ms {} != protocol.duration_ms {}", ex.duration_ms, doc.protocol.duration_ms));
    }
    // Book examples (those with a `book` key) may use timed protocol steps: they are part of the book schema
    // (coordinator ruling D5, host-side timed SetParam; e.g. HH current steps, Figs 4.3 and 4.13).
    if !doc.protocol.steps.is_empty() && meta.book.is_none() {
        e.push("protocol.steps: examples must not use protocol steps (only book examples with a `book` key may)".to_string());
    }
    // V8
    let all_builtin = compiled.components.iter().all(|c| is_builtin(c));
    let want = if all_builtin { Engines::RefAndJulia } else { Engines::Julia };
    if ex.engines != want {
        e.push(format!("expected.engines: must be {want:?} for components {:?}", compiled.components));
    }
    // V9
    let ids: Vec<&String> = doc.populations.keys().collect();
    let listed: Vec<&String> = ex.pops.iter().map(|p| &p.pop).collect();
    if ids != listed {
        e.push(format!("expected.pops: must list every population once, sorted by id: want {ids:?}, found {listed:?}"));
    }
    for p in &ex.pops {
        if p.count_min > p.count_max {
            e.push(format!("expected.pops.{}: count_min > count_max", p.pop));
        }
        match (ex.engines, p.exact) {
            (Engines::RefAndJulia, None) => e.push(format!("expected.pops.{}: exact is required for ref_and_julia", p.pop)),
            (Engines::RefAndJulia, Some(x)) if x < p.count_min || x > p.count_max => {
                e.push(format!("expected.pops.{}: exact {x} outside its band", p.pop))
            }
            (Engines::Julia, Some(_)) => e.push(format!("expected.pops.{}: exact is not allowed for julia", p.pop)),
            _ => {}
        }
    }
    // V10
    for r in &ex.relations {
        if !doc.populations.contains_key(&r.more) || !doc.populations.contains_key(&r.less) || r.more == r.less {
            e.push(format!("expected.relations: bad pair {} / {}", r.more, r.less));
        }
        if !(r.factor.is_finite() && r.factor >= 1.0) {
            e.push(format!("expected.relations: factor {} must be finite and >= 1", r.factor));
        }
    }
    // V11
    for w in &ex.weights {
        match doc.projections.get(&w.proj) {
            Some(p) if p.synapse == "bionet.exp_cond_stdp" => {}
            _ => e.push(format!("expected.weights: {} is not a bionet.exp_cond_stdp projection", w.proj)),
        }
        if ex.engines != Engines::RefAndJulia {
            e.push("expected.weights: only allowed for ref_and_julia".to_string());
        }
        if !(w.mean_min.is_finite() && w.mean_max.is_finite() && 0.0 <= w.mean_min && w.mean_min <= w.mean_max) {
            e.push(format!("expected.weights.{}: need 0 <= mean_min <= mean_max", w.proj));
        }
    }
    // V12
    for (id, p) in &doc.projections {
        let Some(syn) = cat.get(&p.synapse) else { continue };
        if syn.kind != Kind::Synapse || is_builtin(&syn.id) {
            continue;
        }
        if let Some(w) = syn.params.iter().find(|d| d.name == "w") {
            let lo_ok = w.min.is_none_or(|lo| p.weight >= lo);
            let hi_ok = w.max.is_none_or(|hi| p.weight <= hi);
            if !(lo_ok && hi_ok) {
                e.push(format!("projections.{id}.weight {} outside the range of param w of {}", p.weight, syn.id));
            }
        }
        if p.params.contains_key("w") {
            e.push(format!("projections.{id}.params: must not set w (the weight field sets it)"));
        }
    }
    e
}

/// Checks spike counts (by population id) against the bands, exact counts and relations.
pub fn check_counts(ex: &Expected, counts: &BTreeMap<String, u64>) -> Vec<String> {
    let mut e = Vec::new();
    for p in &ex.pops {
        let Some(&c) = counts.get(&p.pop) else {
            e.push(format!("pop {}: no count", p.pop));
            continue;
        };
        if c < p.count_min || c > p.count_max {
            e.push(format!("pop {}: count {c} outside [{}, {}]", p.pop, p.count_min, p.count_max));
        }
        if let Some(x) = p.exact {
            if c != x {
                e.push(format!("pop {}: count {c} != exact {x}", p.pop));
            }
        }
    }
    for r in &ex.relations {
        let (m, l) = (counts.get(&r.more).copied().unwrap_or(0), counts.get(&r.less).copied().unwrap_or(0));
        if (m as f64) < r.factor * (l as f64) {
            e.push(format!("relation: {} ({m}) < {} * {} ({l})", r.more, r.factor, r.less));
        }
    }
    e
}

/// Checks mean STDP weights (by projection id) against the weight bands.
pub fn check_weights(ex: &Expected, means: &BTreeMap<String, f64>) -> Vec<String> {
    let mut e = Vec::new();
    for w in &ex.weights {
        match means.get(&w.proj) {
            Some(&m) if m >= w.mean_min && m <= w.mean_max => {}
            Some(&m) => e.push(format!("proj {}: mean weight {m} outside [{}, {}]", w.proj, w.mean_min, w.mean_max)),
            None => e.push(format!("proj {}: no weights", w.proj)),
        }
    }
    e
}
