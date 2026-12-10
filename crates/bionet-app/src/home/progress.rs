//! Where the student is on the main path: a mark per entry, the next entry and the stage counts (pure).
use crate::tutorial::avail::Availability;
use crate::tutorial::data::{PathManifest, PathStage};
use std::collections::BTreeMap;

/// A row's mark on the Path: done ✓, next ●, started ◐, not yet ○.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Done,
    Next,
    Started,
    NotYet,
}

/// What Home needs to know about one entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryState {
    pub mark: Mark,
    pub avail: Availability,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathProgress {
    pub entries: BTreeMap<String, EntryState>,
    /// The entry the hero card starts (first not-done, playable entry on the walk).
    pub next: Option<String>,
    /// The student has started or finished anything on the path.
    pub returning: bool,
}

impl PathProgress {
    pub fn state(&self, id: &str) -> EntryState {
        self.entries.get(id).copied().unwrap_or(EntryState { mark: Mark::NotYet, avail: Availability::ComingSoon })
    }

    pub fn done(&self, id: &str) -> bool {
        self.state(id).mark == Mark::Done
    }

    /// (done, total) of the stage's required Path rows.
    pub fn stage_counts(&self, s: &PathStage) -> (usize, usize) {
        s.walk_counts(|id| self.done(id))
    }

    /// (solved, total) of every challenge.
    pub fn challenge_counts(&self, path: &PathManifest) -> (usize, usize) {
        path.stages.iter().map(|s| s.challenge_counts(|id| self.done(id))).fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
    }

    /// (done, total) of the whole Path, the project included: the Path tab's "Path · 3 of 28".
    pub fn path_counts(&self, path: &PathManifest) -> (usize, usize) {
        path.walk_counts(|id| self.done(id))
    }
}

/// Marks for every entry. `resume` is the unfinished entry the student left (Continue goes back to it);
/// `done` and `started` take the entry id; `avail` says whether its lesson can open. Only the Continue target is
/// marked next.
pub fn compute(path: &PathManifest, resume: Option<&str>, done: impl Fn(&str) -> bool, started: impl Fn(&str) -> bool, avail: impl Fn(&str) -> Availability) -> PathProgress {
    let playable = |id: &str| avail(id) != Availability::ComingSoon;
    let first = || path.walk().find(|e| !done(&e.id) && playable(&e.id)).or_else(|| path.walk().find(|e| !done(&e.id))).map(|e| e.id.clone());
    let next = resume.filter(|id| playable(id)).map(String::from).or_else(first);
    let mut returning = false;
    let entries = path
        .entries()
        .map(|(_, e)| {
            let (d, s) = (done(&e.id), started(&e.id));
            returning |= d || s;
            let mark = if d {
                Mark::Done
            } else if next.as_deref() == Some(e.id.as_str()) {
                Mark::Next
            } else if s {
                Mark::Started
            } else {
                Mark::NotYet
            };
            (e.id.clone(), EntryState { mark, avail: avail(&e.id) })
        })
        .collect();
    PathProgress { entries, next, returning }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> PathManifest {
        serde_json::from_str(
            r#"{"stages":[{"id":"s1","number":1,"title":"Spark","lessons":[
                {"id":"p1_1_a","dir":"path/s1/p1_1_a","title":"A"},
                {"id":"p1_2b_x","dir":"path/s1/p1_2b_x","title":"X","optional":true},
                {"id":"p1_3_b","dir":"path/s1/p1_3_b","title":"B"},
                {"id":"c1_one","dir":"path/s1/c1_one","title":"One","kind":"challenge"},
                {"id":"c1_two","dir":"path/s1/c1_two","title":"Two","kind":"challenge"}]}],
             "project":{"id":"project_open","dir":"path/project_open","title":"P","kind":"project"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn first_launch_points_at_the_first_lesson() {
        let m = manifest();
        let p = compute(&m, None, |_| false, |_| false, |_| Availability::Available);
        assert_eq!(p.next.as_deref(), Some("p1_1_a"));
        assert!(!p.returning);
        assert_eq!(p.state("p1_1_a").mark, Mark::Next);
        assert_eq!(p.state("p1_3_b").mark, Mark::NotYet);
        assert_eq!(p.stage_counts(&m.stages[0]), (0, 3), "optional lessons and extra challenges are not counted");
        assert_eq!(p.challenge_counts(&m), (0, 2));
    }

    #[test]
    fn returning_skips_done_optional_and_unwritten_entries() {
        let m = manifest();
        let p = compute(&m, None, |id| id == "p1_1_a", |id| id == "c1_two", |id| if id == "p1_3_b" { Availability::ComingSoon } else { Availability::Available });
        assert!(p.returning);
        assert_eq!(p.next.as_deref(), Some("c1_one"), "1.2b is optional, 1.3 is not written yet");
        assert_eq!(p.state("p1_1_a").mark, Mark::Done);
        assert_eq!(p.state("c1_two").mark, Mark::Started);
        assert_eq!(p.stage_counts(&m.stages[0]), (1, 3));
        let none_written = compute(&m, None, |_| false, |_| false, |_| Availability::ComingSoon);
        assert_eq!(none_written.next.as_deref(), Some("p1_1_a"), "nothing written: still the first entry");
        assert_eq!(none_written.state("missing").avail, Availability::ComingSoon);
    }

    #[test]
    fn the_entry_left_unfinished_is_the_one_next_marker() {
        let m = manifest();
        let p = compute(&m, Some("c1_two"), |id| id == "p1_1_a", |id| id == "c1_two" || id == "p1_3_b", |_| Availability::Available);
        assert_eq!(p.next.as_deref(), Some("c1_two"));
        assert_eq!(p.entries.values().filter(|e| e.mark == Mark::Next).count(), 1);
        assert_eq!(p.state("p1_3_b").mark, Mark::Started, "started, not a second next");
    }
}
