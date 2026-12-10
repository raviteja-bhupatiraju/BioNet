//! Typed view of the book fields of `example.json` (schema v0, docs/plans/l-harness.md §1) and a
//! lenient copy of the v1 `expected` block. `example.json` itself is read leniently; the book
//! objects reject unknown keys so that typos fail loudly.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookMeta {
    pub items: Vec<String>,
    #[serde(default)]
    pub figures: Vec<String>,
    #[serde(default)]
    pub tables: Vec<String>,
    #[serde(default)]
    pub pages: Vec<u32>,
    #[serde(default)]
    pub engine: Option<String>,
    #[serde(default)]
    pub overlay: Option<String>,
    #[serde(default)]
    pub runs: Vec<BookRun>,
    #[serde(default)]
    pub sweeps: Vec<BookSweep>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookRun {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub dt_ms: Option<f64>,
    #[serde(default)]
    pub duration_ms: Option<f64>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub params: Vec<ParamOverride>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamOverride {
    pub node: String,
    pub name: String,
    pub value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookSweep {
    pub id: String,
    #[serde(default)]
    pub run: usize,
    pub node: String,
    pub name: String,
    #[serde(default)]
    pub values: Option<Vec<f64>>,
    /// [lo, hi, n]
    #[serde(default)]
    pub range: Option<[f64; 3]>,
}

impl BookSweep {
    pub fn points(&self) -> Result<Vec<f64>, String> {
        match (&self.values, &self.range) {
            (Some(v), None) if !v.is_empty() => Ok(v.clone()),
            (None, Some([lo, hi, n])) if *n >= 1.0 && n.fract() == 0.0 => Ok(bionet_analysis::linspace(*lo, *hi, *n as usize)),
            _ => Err(format!("sweep {}: give exactly one of a non-empty `values` or `range: [lo, hi, n]`", self.id)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FirstAbove {
    pub level: f64,
    pub between: [f64; 2],
}

/// One check. Which fields apply depends on `metric` (l-harness.md §1.4); unknown keys are errors.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookCheck {
    pub metric: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    // selectors
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pop: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neuron: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neurons: Option<Vec<u32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_ms: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub probes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_mv: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nth: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_mm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_column: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t_offset_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<Box<BookCheck>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<Box<BookCheck>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Box<BookCheck>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    // expectations
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approx: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tol: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rel_tol: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub between: Option<[f64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ge: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub le: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undefined: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tol_ms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_abs: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rms: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monotone: Option<bionet_analysis::Monotone>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_above: Option<FirstAbove>,
}

/// v1 `expected` block (lenient copy of bionet-content's types).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Expected {
    #[serde(default)]
    pub engines: String,
    #[serde(default)]
    pub duration_ms: f64,
    #[serde(default)]
    pub pops: Vec<PopBand>,
    #[serde(default)]
    pub relations: Vec<Relation>,
    #[serde(default)]
    pub weights: Vec<WeightBand>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopBand {
    pub pop: String,
    pub count_min: u64,
    pub count_max: u64,
    #[serde(default)]
    pub exact: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Relation {
    pub more: String,
    pub less: String,
    pub factor: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeightBand {
    pub proj: String,
    pub mean_min: f64,
    pub mean_max: f64,
}

/// The parts of `example.json` the checker reads. Other keys are ignored.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ExampleJson {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub expected: Option<Expected>,
    #[serde(default)]
    pub book: Option<BookMeta>,
    #[serde(default)]
    pub book_checks: Vec<BookCheck>,
    /// Legacy location (book-gap §7.1); `book.runs` is canonical.
    #[serde(default)]
    pub book_runs: Vec<BookRun>,
    #[serde(default)]
    pub book_sweeps: Vec<BookSweep>,
}

impl ExampleJson {
    pub fn parse(text: &str) -> Result<ExampleJson, String> {
        let mut e: ExampleJson = serde_json::from_str(text).map_err(|e| format!("example.json: {e}"))?;
        if let Some(b) = e.book.as_mut() {
            if !e.book_runs.is_empty() {
                if !b.runs.is_empty() {
                    return Err("example.json: both book.runs and book_runs given".into());
                }
                b.runs = std::mem::take(&mut e.book_runs);
            }
            if !e.book_sweeps.is_empty() {
                if !b.sweeps.is_empty() {
                    return Err("example.json: both book.sweeps and book_sweeps given".into());
                }
                b.sweeps = std::mem::take(&mut e.book_sweeps);
            }
        }
        Ok(e)
    }

    /// Runs to execute (at least one: the document as is).
    pub fn runs(&self) -> Vec<BookRun> {
        match &self.book {
            Some(b) if !b.runs.is_empty() => b.runs.clone(),
            _ => vec![BookRun::default()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_book_fields_and_rejects_typos() {
        let t = r#"{"schema":1,"title":"x","extra":5,
            "book":{"items":["2.14"],"runs":[{"dt_ms":1.0},{"dt_ms":0.01,"label":"fine"}],
                    "sweeps":[{"id":"fI","node":"c","name":"i_e","range":[0,100,3]}]},
            "book_checks":[{"metric":"spike_times","run":1,"pop":"rs","expect":[1.0],"tol_ms":0.02},
                           {"metric":"ratio","a":{"metric":"probe_max","probe":"a.v"},"b":{"metric":"probe_max","probe":"b.v"},"le":0.7}]}"#;
        let e = ExampleJson::parse(t).unwrap();
        let b = e.book.as_ref().unwrap();
        assert_eq!(e.runs().len(), 2);
        assert_eq!(b.sweeps[0].points().unwrap(), vec![0.0, 50.0, 100.0]);
        assert_eq!(e.book_checks[1].a.as_ref().unwrap().probe.as_deref(), Some("a.v"));
        let bad = r#"{"book":{"items":[]},"book_checks":[{"metric":"spike_count","popp":"x"}]}"#;
        assert!(ExampleJson::parse(bad).is_err());
        let legacy = r#"{"book":{"items":["1"]},"book_runs":[{"dt_ms":0.5}]}"#;
        assert_eq!(ExampleJson::parse(legacy).unwrap().runs()[0].dt_ms, Some(0.5));
        assert_eq!(ExampleJson::parse(r#"{"title":"t"}"#).unwrap().runs().len(), 1);
    }
}
