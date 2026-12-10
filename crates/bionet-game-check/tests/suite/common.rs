//! Shared helpers of the suite.
use bionet_game_check::repo;
use bionet_tutorial_check::data::Manifest;
use std::path::PathBuf;

pub fn root() -> PathBuf {
    repo::root()
}

pub fn manifest() -> Manifest {
    bionet_tutorial_check::repo::manifest(&root()).unwrap_or_else(|e| panic!("{e}"))
}

/// Collects problems and panics once with all of them. Warnings are printed, and become
/// problems with `GAME_CHECK_STRICT=1` (wave G4).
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
    pub fn warn(&mut self, s: impl Into<String>) {
        let s = s.into();
        if repo::strict() {
            self.0.push(format!("(strict) {s}"));
        } else {
            eprintln!("warning: {s}");
        }
    }
    pub fn finish(self, what: &str) {
        assert!(self.0.is_empty(), "{what}: {} problem(s):\n  {}", self.0.len(), self.0.join("\n  "));
    }
}
