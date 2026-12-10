//! Figure overlays: reference curves from CSV files (normally `book/reference/out/*.csv`, written by L-harness).
use super::figure::{LineSeries, LineStyle, SeriesColor};
use super::spec::Overlay;
use bionet_analysis::Csv;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The repository root: `$BIONET_ROOT`, then each folder of [`crate::guide::search_starts`] (the executable's
/// folder, a macOS bundle's `Contents/Resources`, the current folder) and its parents; the first folder that
/// contains `book/` or `components/`.
pub fn locate_repo_root() -> Option<PathBuf> {
    let ok = |p: &Path| p.join("book").is_dir() || p.join("components").is_dir();
    if let Some(r) = std::env::var_os("BIONET_ROOT").map(PathBuf::from) {
        if ok(&r) {
            return Some(r);
        }
    }
    for s in crate::guide::search_starts() {
        let mut cur = Some(s.as_path());
        while let Some(d) = cur {
            if ok(d) {
                return Some(d.to_path_buf());
            }
            cur = d.parent();
        }
    }
    None
}

/// Repository-relative path rules (as L-lessonfmt L367): forward slashes, no leading `/`, no `..`, ends in `.csv`.
pub fn valid_rel_path(p: &str) -> bool {
    !p.is_empty() && !p.starts_with('/') && !p.contains('\\') && !p.split('/').any(|s| s == ".." || s.is_empty()) && p.ends_with(".csv")
}

/// Parsed CSVs by repository-relative path. Files are read once; failures are remembered as messages.
#[derive(Clone, Debug, Default)]
pub struct RefStore {
    pub root: Option<PathBuf>,
    tables: BTreeMap<String, Result<Csv, String>>,
}

impl RefStore {
    pub fn new(root: Option<PathBuf>) -> Self {
        RefStore { root, tables: BTreeMap::new() }
    }

    /// Register CSV text directly (tests, embedded data).
    pub fn insert_text(&mut self, path: &str, text: &str) {
        self.tables.insert(path.to_string(), Csv::parse(text));
    }

    pub fn load(&mut self, path: &str) -> &Result<Csv, String> {
        if !self.tables.contains_key(path) {
            let r = if !valid_rel_path(path) {
                Err(format!("{path}: the curve file must be a .csv path inside the BioNet folder."))
            } else {
                match &self.root {
                    None => Err(format!("{path}: the repository folder with the published curves was not found. Start BioNet from its install folder, or set BIONET_ROOT to that folder.")),
                    Some(root) => std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}")).and_then(|s| Csv::parse(&s).map_err(|e| format!("{path}: {e}"))),
                }
            };
            self.tables.insert(path.to_string(), r);
        }
        &self.tables[path]
    }

    pub fn get(&self, path: &str) -> Option<&Result<Csv, String>> {
        self.tables.get(path)
    }

    /// Overlay paths that are not loaded yet.
    pub fn missing<'a>(&self, overlays: &'a [Overlay]) -> Vec<&'a str> {
        overlays.iter().map(|o| o.csv.as_str()).filter(|p| !self.tables.contains_key(*p)).collect()
    }
}

/// Line series of an overlay, or a note explaining why it is missing.
pub fn overlay_series(store: &RefStore, o: &Overlay) -> Result<LineSeries, String> {
    let csv = match store.get(&o.csv) {
        None => return Err(format!("{}: not loaded", o.csv)),
        Some(Err(e)) => return Err(e.clone()),
        Some(Ok(c)) => c,
    };
    let xi = csv.column_index(&o.x_col).ok_or_else(|| format!("{}: no column {}", o.csv, o.x_col))?;
    let yi = csv.column_index(&o.y_col).ok_or_else(|| format!("{}: no column {}", o.csv, o.y_col))?;
    let at = match &o.at {
        Some((c, v)) => Some((csv.column_index(c).ok_or_else(|| format!("{}: no column {c}", o.csv))?, *v)),
        None => None,
    };
    let pts: Vec<[f64; 2]> = csv.rows.iter().filter(|r| at.is_none_or(|(ci, v)| (r[ci] - v).abs() <= 1e-9 * v.abs().max(1.0))).map(|r| [r[xi], r[yi]]).filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
    let label = match &o.figure {
        Some(f) => format!("{} (Fig. {f})", o.label),
        None => o.label.clone(),
    };
    Ok(LineSeries::new(label, pts, SeriesColor::Reference, LineStyle::Dotted).width(1.8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_and_series() {
        let mut s = RefStore::new(None);
        s.insert_text("book/reference/out/t.csv", "t_ms,v\n0,1\n1,2\n");
        let o = Overlay { csv: "book/reference/out/t.csv".into(), x_col: "t_ms".into(), y_col: "v".into(), label: "book".into(), figure: Some("4.11".into()), at: None };
        let l = overlay_series(&s, &o).unwrap();
        assert_eq!(l.points, vec![[0.0, 1.0], [1.0, 2.0]]);
        assert_eq!(l.label, "book (Fig. 4.11)");
        let bad = Overlay { y_col: "w".into(), ..o.clone() };
        assert!(overlay_series(&s, &bad).unwrap_err().contains("no column w"));
        assert!(s.load("../x.csv").is_err());
        assert!(s.load("book/none.csv").as_ref().unwrap_err().contains("repository folder"));
        assert!(valid_rel_path("book/reference/out/fig4_11.csv") && !valid_rel_path("/abs.csv") && !valid_rel_path("a/../b.csv"));
    }

    #[test]
    fn real_reference_csvs_parse() {
        // the merged L-harness oracles (when the working copy has them)
        let Some(root) = locate_repo_root() else { return };
        let mut s = RefStore::new(Some(root.clone()));
        if !root.join("book/reference/out/fig7_3.csv").is_file() {
            return;
        }
        let c = s.load("book/reference/out/fig7_3.csv").as_ref().unwrap();
        assert!(c.column("x1_ic0").is_some());
    }
}
