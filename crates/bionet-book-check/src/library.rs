//! Component library (`components/*.bn`) and discovery of book examples and lessons.
use bionet_core::ir::ComponentIr;
use bionet_doc::Catalog;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every component that compiled, plus the files that did not (with the rendered diagnostics).
#[derive(Clone, Debug, Default)]
pub struct Library {
    pub components: BTreeMap<String, ComponentIr>,
    /// (file name, first lines of the diagnostics)
    pub failed: Vec<(String, String)>,
    pub catalog: Catalog,
}

impl Library {
    pub fn load(root: &Path) -> Result<Library, String> {
        let dir = root.join("components");
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
            .filter(|n| n.ends_with(".bn"))
            .collect();
        names.sort();
        let mut lib = Library { catalog: Catalog::new(), ..Default::default() };
        for n in names {
            let src = std::fs::read_to_string(dir.join(&n)).map_err(|e| format!("components/{n}: {e}"))?;
            match bionet_dsl::compile(&src) {
                Ok(c) => {
                    lib.catalog.insert(c.ir.clone());
                    lib.components.insert(c.ir.id.clone(), c.ir);
                }
                Err(d) => {
                    let text = bionet_dsl::render_diagnostics(&src, &n, &d);
                    lib.failed.push((n, text.lines().take(6).collect::<Vec<_>>().join("\n")));
                }
            }
        }
        Ok(lib)
    }

    /// Human explanation for an unknown component id.
    pub fn explain_missing(&self, id: &str) -> String {
        let stem = id.rsplit('.').next().unwrap_or(id);
        match self.failed.iter().find(|(f, _)| f.trim_end_matches(".bn") == stem) {
            Some((f, d)) => format!("{id} (components/{f} failed to compile: {})", d.lines().next().unwrap_or("")),
            None => format!("{id} (not in components/)"),
        }
    }
}

/// Example directory names under `examples/`, sorted.
pub fn example_dirs(root: &Path) -> Result<Vec<String>, String> {
    sorted_dirs(&root.join("examples"))
}

/// Lesson directories the harness grades, sorted: `lessons/1N_book_*` and every other lesson whose
/// `lesson.json` says `"engine": "julia"` (LF1).
pub fn book_lesson_dirs(root: &Path) -> Result<Vec<String>, String> {
    let lessons = root.join("lessons");
    Ok(sorted_dirs(&lessons)?.into_iter().filter(|d| is_book_dir(d) || is_julia_lesson(&lessons.join(d).join("lesson.json"))).collect())
}

fn is_book_dir(d: &str) -> bool {
    let b = d.as_bytes();
    b.len() > 8 && b[0] == b'1' && b[1].is_ascii_digit() && d[2..].starts_with("_book_")
}

fn is_julia_lesson(p: &Path) -> bool {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|v| v.get("engine").and_then(|e| e.as_str()) == Some("julia"))
}

fn sorted_dirs(p: &Path) -> Result<Vec<String>, String> {
    let mut v: Vec<String> = std::fs::read_dir(p)
        .map_err(|e| format!("{}: {e}", p.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir()) // follows symlinks
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    Ok(v)
}

/// Repository root: `--root`, else the nearest ancestor of the current directory with `components/`.
pub fn find_root(given: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(r) = given {
        return Ok(r);
    }
    let mut d = std::env::current_dir().map_err(|e| e.to_string())?;
    loop {
        if d.join("components").is_dir() && d.join("examples").is_dir() {
            return Ok(d);
        }
        if !d.pop() {
            return Err("cannot find the repository root (a directory with components/ and examples/); use --root".into());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn lesson_dir_filter() {
        let ok = |d: &str| {
            let b = d.as_bytes();
            b.len() > 8 && b[0] == b'1' && b[1].is_ascii_digit() && d[2..].starts_with("_book_")
        };
        assert!(ok("10_book_ch2") && ok("17_book_noise"));
        assert!(!ok("01_lif") && !ok("10_ch2") && !ok("20_book_x"));
    }
}
