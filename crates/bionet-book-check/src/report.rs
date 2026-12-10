//! The JSON report (`bionet-book-report/0`) and the human summary.
use crate::checks::{CheckResult, ExpectedResult, Status};
use crate::lessons::LessonResult;
use serde::Serialize;
use std::collections::BTreeMap;

pub const REPORT_FORMAT: &str = "bionet-book-report/0";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunSummary {
    pub index: usize,
    pub label: String,
    pub dt_ms: f64,
    pub steps: u64,
    pub steps_done: u64,
    pub wall_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ExampleResult {
    pub slug: String,
    pub book: bool,
    pub status: Status,
    pub message: String,
    pub items: Vec<String>,
    pub figures: Vec<String>,
    pub pages: Vec<u32>,
    pub runs: Vec<RunSummary>,
    pub checks: Vec<CheckResult>,
    pub expected: Vec<ExpectedResult>,
}

impl ExampleResult {
    /// error if the example could not run, else fail if any check/expected line failed or errored,
    /// else pass (skipped lines do not fail an example).
    pub fn finish(mut self) -> ExampleResult {
        if self.status != Status::Error {
            let all = self.checks.iter().map(|c| c.status).chain(self.expected.iter().map(|e| e.status));
            let st: Vec<Status> = all.collect();
            self.status = if st.iter().any(|s| matches!(s, Status::Fail | Status::Error)) {
                Status::Fail
            } else if !st.is_empty() && st.iter().all(|s| *s == Status::Skipped) {
                Status::Skipped
            } else {
                Status::Pass
            };
        }
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Counts {
    pub total: usize,
    pub pass: usize,
    pub fail: usize,
    pub error: usize,
    pub skipped: usize,
}

impl Counts {
    fn add(&mut self, s: Status) {
        self.total += 1;
        match s {
            Status::Pass => self.pass += 1,
            Status::Fail => self.fail += 1,
            Status::Error => self.error += 1,
            Status::Skipped => self.skipped += 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemStatus {
    pub status: Status,
    pub examples: Vec<String>,
    pub checks: usize,
    pub failed: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    pub format: String,
    pub engine: String,
    pub engine_version: String,
    pub root: String,
    pub wall_ms: f64,
    pub examples_summary: Counts,
    pub lessons_summary: Counts,
    pub examples: Vec<ExampleResult>,
    pub lessons: Vec<LessonResult>,
    /// Appendix-A item id -> status over every check that lists it.
    pub items: BTreeMap<String, ItemStatus>,
}

impl Report {
    pub fn new(engine: String, engine_version: String, root: String, examples: Vec<ExampleResult>, lessons: Vec<LessonResult>, wall_ms: f64) -> Report {
        let mut es = Counts::default();
        examples.iter().for_each(|e| es.add(e.status));
        let mut ls = Counts::default();
        lessons.iter().for_each(|l| ls.add(l.status));
        let mut items: BTreeMap<String, ItemStatus> = BTreeMap::new();
        for e in examples.iter().filter(|e| e.book) {
            let mut touched: Vec<&String> = e.items.iter().collect();
            if e.status == Status::Error {
                for it in &e.items {
                    let s = items.entry(it.clone()).or_insert(ItemStatus { status: Status::Skipped, examples: vec![], checks: 0, failed: 0 });
                    s.failed += 1;
                }
            }
            for c in &e.checks {
                for it in &c.items {
                    touched.push(it);
                    let s = items.entry(it.clone()).or_insert(ItemStatus { status: Status::Skipped, examples: vec![], checks: 0, failed: 0 });
                    s.checks += 1;
                    if matches!(c.status, Status::Fail | Status::Error) {
                        s.failed += 1;
                    }
                    if c.status == Status::Pass && s.status == Status::Skipped {
                        s.status = Status::Pass;
                    }
                }
            }
            for it in touched {
                let s = items.entry(it.clone()).or_insert(ItemStatus { status: Status::Skipped, examples: vec![], checks: 0, failed: 0 });
                if !s.examples.contains(&e.slug) {
                    s.examples.push(e.slug.clone());
                }
            }
        }
        for s in items.values_mut() {
            if s.failed > 0 {
                s.status = Status::Fail;
            }
        }
        Report {
            format: REPORT_FORMAT.into(),
            engine,
            engine_version,
            root,
            wall_ms,
            examples_summary: es,
            lessons_summary: ls,
            examples,
            lessons,
            items,
        }
    }

    pub fn ok(&self) -> bool {
        self.examples_summary.fail + self.examples_summary.error + self.lessons_summary.fail + self.lessons_summary.error == 0
    }

    /// One line per example and lesson, failures indented below.
    pub fn human(&self) -> String {
        let tag = |s: Status| match s {
            Status::Pass => "PASS ",
            Status::Fail => "FAIL ",
            Status::Error => "ERROR",
            Status::Skipped => "SKIP ",
        };
        let mut out = String::new();
        for e in &self.examples {
            let wall: f64 = e.runs.iter().map(|r| r.wall_ms).sum();
            out.push_str(&format!("{} example {} ({} runs, {:.1} s)\n", tag(e.status), e.slug, e.runs.len(), wall / 1e3));
            if !e.message.is_empty() {
                out.push_str(&format!("      {}\n", e.message));
            }
            for c in e.checks.iter().filter(|c| c.status != Status::Pass) {
                out.push_str(&format!("      {} check {} {}: measured {} expected {} {}\n", tag(c.status), c.index, c.metric, c.measured, c.expected, c.message));
            }
            for x in e.expected.iter().filter(|x| x.status != Status::Pass) {
                out.push_str(&format!("      {} expected {}: {}\n", tag(x.status), x.what, x.message));
            }
        }
        for l in &self.lessons {
            out.push_str(&format!("{} lesson {}\n", tag(l.status), l.dir));
            if !l.message.is_empty() {
                out.push_str(&format!("      {}\n", l.message));
            }
            for s in l.steps.iter().filter(|s| !s.failed.is_empty()) {
                out.push_str(&format!("      step {}: {}\n", s.step, s.failed.join("; ")));
            }
        }
        let (e, l) = (&self.examples_summary, &self.lessons_summary);
        out.push_str(&format!(
            "examples: {} pass, {} fail, {} error, {} skipped; lessons: {} pass, {} fail, {} error; {:.1} s\n",
            e.pass, e.fail, e.error, e.skipped, l.pass, l.fail, l.error, self.wall_ms / 1e3
        ));
        out
    }
}
