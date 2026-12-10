//! Book coverage from `coverage.json` (tutorial §10.2 book map, §10.7; game badge `book_*`). Pure.
use super::data::{short_id, Coverage, CovMode, SectionRow, TutorialManifest};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionState {
    Done,
    Partial,
    NotStarted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SectionStatus {
    pub key: String,
    pub pages: [u32; 2],
    pub state: SectionState,
    pub reading_card: bool,
    /// Target lessons (short ids) in coverage order.
    pub lessons: Vec<String>,
}

/// Unit number of a coverage row: explicit `unit`, else from the first section id ("2.3.4" -> 2, Preface -> 0).
pub fn row_unit(r: &SectionRow, manifest: &TutorialManifest) -> Option<u32> {
    if let Some(u) = r.unit {
        return Some(u);
    }
    if let Some(s) = r.sections.first() {
        if s == "Preface" {
            return Some(0);
        }
        if let Some(c) = s.split('.').next().and_then(|c| c.parse::<u32>().ok()) {
            return Some(c);
        }
    }
    manifest.units.iter().find(|u| u.pages[0] <= r.pages[0] && r.pages[0] <= u.pages[1]).map(|u| u.unit)
}

/// Status of one row given the set of completed lessons (short ids).
pub fn row_state(r: &SectionRow, done: &BTreeSet<String>) -> SectionState {
    let lessons: Vec<&str> = r.targets.iter().map(|t| short_id(&t.lesson)).collect();
    let n = lessons.iter().filter(|l| done.contains(**l)).count();
    if !lessons.is_empty() && n == lessons.len() {
        SectionState::Done
    } else if n > 0 {
        SectionState::Partial
    } else {
        SectionState::NotStarted
    }
}

/// Every section row of `unit`, in page order.
pub fn unit_sections(cov: &Coverage, manifest: &TutorialManifest, unit: u32, done: &BTreeSet<String>) -> Vec<SectionStatus> {
    let mut v: Vec<SectionStatus> = cov
        .sections
        .iter()
        .filter(|r| row_unit(r, manifest) == Some(unit))
        .map(|r| SectionStatus {
            key: r.key.clone(),
            pages: r.pages,
            state: row_state(r, done),
            reading_card: r.mode == CovMode::ReadingCard,
            lessons: r.targets.iter().map(|t| short_id(&t.lesson).to_string()).collect(),
        })
        .collect();
    v.sort_by_key(|s| (s.pages[0], s.pages[1]));
    v
}

/// (done, total) section rows of a unit.
pub fn unit_coverage(cov: &Coverage, manifest: &TutorialManifest, unit: u32, done: &BTreeSet<String>) -> (usize, usize) {
    let s = unit_sections(cov, manifest, unit, done);
    (s.iter().filter(|x| x.state == SectionState::Done).count(), s.len())
}

/// Fraction of all section rows done (game badges book_25/50/100).
pub fn book_fraction(cov: &Coverage, done: &BTreeSet<String>) -> f64 {
    if cov.sections.is_empty() {
        return 0.0;
    }
    cov.sections.iter().filter(|r| row_state(r, done) == SectionState::Done).count() as f64 / cov.sections.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coverage_counts_on_real_data() {
        let d = super::super::data::TutorialData::load();
        let none = BTreeSet::new();
        let mut total = 0;
        for u in &d.manifest.units {
            let (done, n) = unit_coverage(&d.coverage, &d.manifest, u.unit, &none);
            assert_eq!(done, 0);
            total += n;
        }
        let with_unit = d.coverage.sections.iter().filter(|r| row_unit(r, &d.manifest).is_some()).count();
        assert_eq!(total, with_unit, "every row with a unit is counted once");
        assert!(with_unit + 3 >= d.coverage.sections.len(), "only back matter (bibliography, index) has no unit");
        // finishing every lesson of unit 2 completes every unit-2 row whose targets are all in unit 2
        let u2: BTreeSet<String> = d.manifest.unit(2).unwrap().lessons.iter().map(|l| l.id.clone()).collect();
        let rows = unit_sections(&d.coverage, &d.manifest, 2, &u2);
        assert!(!rows.is_empty());
        for r in &rows {
            let all_in_unit = r.lessons.iter().all(|l| u2.contains(l));
            assert_eq!(r.state == SectionState::Done, all_in_unit, "{}", r.key);
        }
        assert!(book_fraction(&d.coverage, &u2) > 0.0 && book_fraction(&d.coverage, &none) == 0.0);
    }

    #[test]
    fn partial_and_reading_card() {
        let r = SectionRow {
            key: "x".into(),
            pages: [1, 2],
            targets: vec![
                super::super::data::Target { lesson: "t01_01_a".into(), ..Default::default() },
                super::super::data::Target { lesson: "bionet.tutorial.t01_02_b".into(), ..Default::default() },
            ],
            mode: CovMode::ReadingCard,
            ..Default::default()
        };
        let one: BTreeSet<String> = ["t01_02_b".to_string()].into();
        assert_eq!(row_state(&r, &one), SectionState::Partial);
        let both: BTreeSet<String> = ["t01_01_a".to_string(), "t01_02_b".to_string()].into();
        assert_eq!(row_state(&r, &both), SectionState::Done);
        assert_eq!(row_state(&r, &BTreeSet::new()), SectionState::NotStarted);
    }
}
