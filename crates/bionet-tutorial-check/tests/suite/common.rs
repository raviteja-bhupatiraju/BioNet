//! Shared helpers of the suite.
use bionet_tutorial_check::data::*;
use bionet_tutorial_check::repo::{self, Authored};
use std::path::PathBuf;

pub fn root() -> PathBuf {
    repo::root()
}

pub fn manifest() -> Manifest {
    repo::manifest(&root()).unwrap_or_else(|e| panic!("{e}"))
}

pub fn authored() -> Vec<Authored> {
    repo::authored(&root())
}

/// Collects problems and panics once with all of them.
#[derive(Default)]
pub struct Problems(pub Vec<String>);

impl Problems {
    pub fn push(&mut self, s: impl Into<String>) {
        self.0.push(s.into());
    }
    pub fn check(&mut self, ok: bool, s: impl FnOnce() -> String) {
        if !ok {
            self.0.push(s());
        }
    }
    pub fn finish(self, what: &str) {
        assert!(self.0.is_empty(), "{what}: {} problem(s):\n  {}", self.0.len(), self.0.join("\n  "));
    }
}

/// Steps referenced by a coverage target that resolve in an authored lesson: plan labels through
/// meta.json, other strings as step ids.
pub fn step_ref_ok(r: &str, meta: &Meta, step_ids: &[String]) -> bool {
    if is_plan_label(r) {
        meta.plan_labels().contains(r)
    } else {
        step_ids.iter().any(|s| s == r)
    }
}
