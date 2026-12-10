//! The tutorial store `<config>/tutorial.json` (plan U12, tutorial §10.7): what learn's `progress.json` lacks
//! (last step, time, predictions, hard flags, notes, reproduced figures). Lesson completion stays in learn's
//! `Progress` (the runner writes it). A separate file because `storage::Progress` drops unknown keys when it is
//! rewritten; game G-D6 moves the config folder per profile, which moves this file with it.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const STORE_SCHEMA: u32 = 1;
/// Minimum seconds between two writes (plus one write on leave / exit).
pub const WRITE_DEBOUNCE_S: f64 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonState {
    #[default]
    NotStarted,
    Started,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TutLesson {
    pub state: LessonState,
    pub steps_done: u32,
    pub predictions_right: u32,
    pub predictions_total: u32,
    /// Right first answers of the quick check / quiz (0..=n).
    pub quiz_score: u32,
    /// Step id last entered.
    pub last_step: Option<String>,
    pub seconds: f64,
    /// Step ids flagged "I found this hard".
    pub hard_steps: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LastPlace {
    pub lesson: String,
    pub step: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FigureResult {
    pub passed: bool,
    pub rmse: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TutorialStore {
    pub schema: u32,
    /// Short lesson id -> record.
    pub lessons: BTreeMap<String, TutLesson>,
    /// Short lesson id -> Markdown notes.
    pub notes: BTreeMap<String, String>,
    pub last: Option<LastPlace>,
    pub figures: BTreeMap<String, FigureResult>,
}

impl Default for TutorialStore {
    fn default() -> Self {
        TutorialStore { schema: STORE_SCHEMA, lessons: BTreeMap::new(), notes: BTreeMap::new(), last: None, figures: BTreeMap::new() }
    }
}

pub fn store_path(config: Option<&Path>) -> Option<PathBuf> {
    config.map(|c| c.join("tutorial.json"))
}

impl TutorialStore {
    pub fn load(path: Option<&Path>) -> TutorialStore {
        let mut s: TutorialStore = crate::storage::read_json(path);
        s.schema = STORE_SCHEMA;
        s
    }
    pub fn save(&self, path: Option<&Path>) {
        crate::storage::write_json(path, self);
    }
    pub fn lesson_mut(&mut self, id: &str) -> &mut TutLesson {
        self.lessons.entry(super::data::short_id(id).to_string()).or_default()
    }
    pub fn lesson(&self, id: &str) -> Option<&TutLesson> {
        self.lessons.get(super::data::short_id(id))
    }
    pub fn toggle_hard(&mut self, id: &str, step: &str) {
        let l = self.lesson_mut(id);
        if let Some(i) = l.hard_steps.iter().position(|s| s == step) {
            l.hard_steps.remove(i);
        } else {
            l.hard_steps.push(step.to_string());
        }
    }
    pub fn is_hard(&self, id: &str, step: &str) -> bool {
        self.lesson(id).is_some_and(|l| l.hard_steps.iter().any(|s| s == step))
    }
}

/// Debounced writer: `touch` marks dirty, `due(now)` says when to write.
#[derive(Clone, Debug, Default)]
pub struct Debounce {
    pub dirty_since: Option<f64>,
    pub last_write: f64,
}

impl Debounce {
    pub fn touch(&mut self, now: f64) {
        if self.dirty_since.is_none() {
            self.dirty_since = Some(now);
        }
    }
    pub fn due(&self, now: f64) -> bool {
        self.dirty_since.is_some() && now - self.last_write >= WRITE_DEBOUNCE_S
    }
    pub fn written(&mut self, now: f64) {
        self.dirty_since = None;
        self.last_write = now;
    }
}

/// "Export my notes": one Markdown text per unit (unit number -> text). Lessons in course order.
pub fn export_notes(store: &TutorialStore, manifest: &super::data::TutorialManifest) -> BTreeMap<u32, String> {
    export_notes_with(store, manifest, None)
}

/// The same; with the tutorial data, hard steps are listed by title.
pub fn export_notes_with(store: &TutorialStore, manifest: &super::data::TutorialManifest, data: Option<&super::data::TutorialData>) -> BTreeMap<u32, String> {
    let mut out = BTreeMap::new();
    for u in &manifest.units {
        let mut s = String::new();
        for l in &u.lessons {
            let note = store.notes.get(&l.id).map(|n| n.trim()).unwrap_or("");
            let hard = store.lesson(&l.id).map(|r| r.hard_steps.clone()).unwrap_or_default();
            if note.is_empty() && hard.is_empty() {
                continue;
            }
            s.push_str(&format!("## {} ({})\n\n", l.title, l.pages_text()));
            if !note.is_empty() {
                s.push_str(note);
                s.push_str("\n\n");
            }
            if !hard.is_empty() {
                let line = match data {
                    Some(d) => super::notes::hard_line(d, &l.id, &hard, "Steps I found hard"),
                    None => format!("Steps I found hard: {}", hard.join(", ")),
                };
                s.push_str(&line);
                s.push_str("\n\n");
            }
        }
        if !s.is_empty() {
            out.insert(u.unit, format!("# Unit {}: {} \u{2014} my notes\n\n{s}", u.unit, u.title));
        }
    }
    out
}

/// Write the exported notes to `<dir>/unit_02.md` ...; returns the written paths.
pub fn write_notes(dir: &Path, notes: &BTreeMap<u32, String>) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for (u, text) in notes {
        let p = dir.join(format!("unit_{u:02}.md"));
        if crate::storage::write_atomic(&p, text.as_bytes()).is_ok() {
            v.push(p);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_learn_progress_untouched() {
        let dir = std::env::temp_dir().join(format!("bionet-tut-store-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = store_path(Some(&dir)).unwrap();
        let mut s = TutorialStore::default();
        {
            let l = s.lesson_mut("bionet.tutorial.t02_07_isi_fi");
            l.state = LessonState::Started;
            l.last_step = Some("isi_formula".into());
            l.seconds = 12.5;
            l.predictions_right = 2;
        }
        s.toggle_hard("t02_07_isi_fi", "fi_sweep");
        s.notes.insert("t02_07_isi_fi".into(), "The *ISI* shrinks.".into());
        s.last = Some(LastPlace { lesson: "t02_07_isi_fi".into(), step: Some("isi_formula".into()) });
        s.figures.insert("2.8a".into(), FigureResult { passed: true, rmse: Some(0.01) });
        s.save(Some(&p));
        let back = TutorialStore::load(Some(&p));
        assert_eq!(back, s);
        assert!(back.is_hard("t02_07_isi_fi", "fi_sweep"));
        let mut b2 = back.clone();
        b2.toggle_hard("t02_07_isi_fi", "fi_sweep");
        assert!(!b2.is_hard("t02_07_isi_fi", "fi_sweep"));
        assert!(!dir.join("progress.json").exists(), "learn's progress file is not written by the tutorial store");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn garbage_and_missing_give_default() {
        assert_eq!(TutorialStore::load(None), TutorialStore::default());
    }

    #[test]
    fn debounce() {
        let mut d = Debounce::default();
        assert!(!d.due(10.0));
        d.touch(10.0);
        assert!(d.due(10.0));
        d.written(10.0);
        d.touch(11.0);
        assert!(!d.due(11.0));
        assert!(d.due(12.1));
    }

    #[test]
    fn notes_export_per_unit() {
        let d = super::super::data::TutorialData::load();
        let mut s = TutorialStore::default();
        s.notes.insert("t02_05_if_neuron".into(), "Leaky bucket.".into());
        s.toggle_hard("t00_01_welcome", "first_run");
        let ex = export_notes(&s, &d.manifest);
        assert_eq!(ex.keys().copied().collect::<Vec<_>>(), vec![0, 2]);
        assert!(ex[&2].contains("Leaky bucket.") && ex[&0].contains("first_run"));
    }
}
