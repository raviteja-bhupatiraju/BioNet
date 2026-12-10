//! Reference CSV data (D-F9): figure overlays and `reference` / `reference_curve` conditions.
//!
//! Format: optional lines starting with `#`, one header line of comma-separated column names, then
//! rows of comma-separated numbers (blank lines ignored). Paths are repository-relative.
use crate::ext::{CurveCondition, XCondition};
use crate::format::Lesson;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefTable {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<f64>>,
}

impl RefTable {
    pub fn parse(text: &str) -> Result<RefTable, String> {
        let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let header = lines.next().ok_or("empty CSV (no header line)")?;
        let columns: Vec<String> = header.split(',').map(|c| c.trim().to_string()).collect();
        if columns.iter().any(|c| c.is_empty()) {
            return Err("CSV header has an empty column name".into());
        }
        let mut rows = Vec::new();
        for (i, l) in lines.enumerate() {
            let row: Result<Vec<f64>, _> = l.split(',').map(|c| c.trim().parse::<f64>()).collect();
            let row = row.map_err(|e| format!("CSV data row {}: {e}", i + 1))?;
            if row.len() != columns.len() {
                return Err(format!("CSV data row {} has {} values, header has {}", i + 1, row.len(), columns.len()));
            }
            rows.push(row);
        }
        Ok(RefTable { columns, rows })
    }

    pub fn column(&self, name: &str) -> Option<Vec<f64>> {
        let k = self.columns.iter().position(|c| c == name)?;
        Some(self.rows.iter().map(|r| r[k]).collect())
    }

    /// (x, y) pairs of two columns, sorted by x.
    pub fn series(&self, x_col: &str, y_col: &str) -> Result<Vec<(f64, f64)>, String> {
        let x = self.column(x_col).ok_or_else(|| format!("CSV has no column '{x_col}'"))?;
        let y = self.column(y_col).ok_or_else(|| format!("CSV has no column '{y_col}'"))?;
        let mut v: Vec<(f64, f64)> = x.into_iter().zip(y).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(v)
    }
}

/// Linear interpolation of a series sorted by x; `None` outside [x_first, x_last].
pub fn interp(series: &[(f64, f64)], x: f64) -> Option<f64> {
    let (first, last) = (series.first()?, series.last()?);
    if !(x >= first.0 && x <= last.0) {
        return None;
    }
    let k = series.partition_point(|p| p.0 < x);
    if k < series.len() && series[k].0 == x {
        return Some(series[k].1);
    }
    let (a, b) = (series[k - 1], series[k]);
    Some(a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0))
}

/// Data `check_with` needs beyond the results: reference tables by repository-relative path.
#[derive(Clone, Debug, Default)]
pub struct CheckContext {
    pub references: BTreeMap<String, RefTable>,
}

impl CheckContext {
    /// Every CSV path a lesson's graded conditions read (overlays are display-only, not included).
    pub fn reference_paths(lesson: &Lesson) -> Vec<String> {
        let mut v = Vec::new();
        for s in &lesson.steps {
            for c in &s.extra_conditions {
                if let XCondition::Reference { csv, .. } = c {
                    v.push(csv.clone());
                }
            }
            if let Some(sw) = &s.sweep {
                for c in &sw.conditions {
                    if let CurveCondition::ReferenceCurve { csv, .. } = c {
                        v.push(csv.clone());
                    }
                }
            }
        }
        v.sort();
        v.dedup();
        v
    }

    /// Load every reference CSV of the lesson from `repo_root`.
    pub fn load(lesson: &Lesson, repo_root: &Path) -> Result<CheckContext, String> {
        let mut ctx = CheckContext::default();
        for p in Self::reference_paths(lesson) {
            let text = std::fs::read_to_string(repo_root.join(&p)).map_err(|e| format!("{p}: {e}"))?;
            ctx.references.insert(p.clone(), RefTable::parse(&text).map_err(|e| format!("{p}: {e}"))?);
        }
        Ok(ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_interp() {
        let t = RefTable::parse("# fig 4.11\nt, v\n0, -65\n\n1,-60\n2,-50\n").unwrap();
        assert_eq!(t.columns, vec!["t", "v"]);
        let s = t.series("t", "v").unwrap();
        assert_eq!(interp(&s, 0.5), Some(-62.5));
        assert_eq!(interp(&s, 2.0), Some(-50.0));
        assert_eq!(interp(&s, 0.0), Some(-65.0));
        assert_eq!(interp(&s, 2.1), None);
        assert!(t.series("t", "x").is_err());
        assert!(RefTable::parse("t,v\n1,2,3\n").is_err());
        assert!(RefTable::parse("t,v\n1,abc\n").is_err());
        assert!(RefTable::parse("# only\n").is_err());
    }
}
