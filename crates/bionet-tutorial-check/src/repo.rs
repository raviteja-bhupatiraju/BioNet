//! Repository access: paths, the shared files, and every authored lesson.
use crate::data::*;
use bionet_lesson::Lesson;
use serde::de::DeserializeOwned;
use std::path::{Path, PathBuf};

/// Repository root (this crate is crates/bionet-tutorial-check). `BIONET_TUTORIAL_ROOT` overrides.
pub fn root() -> PathBuf {
    match std::env::var("BIONET_TUTORIAL_ROOT") {
        Ok(r) if !r.is_empty() => PathBuf::from(r),
        _ => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
    }
}

pub fn tutorial_dir(root: &Path) -> PathBuf {
    root.join("tutorial")
}

pub fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let s = read(path)?;
    serde_json::from_str(&s).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn manifest(root: &Path) -> Result<Manifest, String> {
    load(&tutorial_dir(root).join("tutorial.json"))
}
pub fn glossary(root: &Path) -> Result<Glossary, String> {
    load(&tutorial_dir(root).join("glossary.json"))
}
pub fn coverage(root: &Path) -> Result<Coverage, String> {
    load(&tutorial_dir(root).join("coverage.json"))
}
pub fn figures(root: &Path) -> Result<Figures, String> {
    load(&tutorial_dir(root).join("figures.json"))
}

/// Sorted names of the subdirectories of `p` (empty if `p` does not exist).
pub fn subdirs(p: &Path) -> Vec<String> {
    let mut v: Vec<String> = match std::fs::read_dir(p) {
        Ok(rd) => rd.filter_map(|e| e.ok()).filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false)).map(|e| e.file_name().to_string_lossy().into_owned()).collect(),
        Err(_) => vec![],
    };
    v.sort();
    v
}

/// One authored lesson (its folder exists).
#[derive(Clone, Debug)]
pub struct Authored {
    pub unit: String,
    pub id: String,
    pub dir: PathBuf,
}

impl Authored {
    pub fn lesson_path(&self) -> PathBuf {
        self.dir.join("lesson.json")
    }
    pub fn lesson(&self) -> Result<Lesson, String> {
        let text = read(&self.lesson_path())?;
        Lesson::from_json(&text).map_err(|e| format!("{}: {e}", self.id))
    }
    pub fn meta(&self) -> Result<Meta, String> {
        load(&self.dir.join("meta.json"))
    }
    pub fn reader_src(&self) -> Result<String, String> {
        read(&self.dir.join("reader.md"))
    }
    /// Widget files: (id = file stem, path).
    pub fn widget_files(&self) -> Vec<(String, PathBuf)> {
        let d = self.dir.join("widgets");
        let mut v: Vec<(String, PathBuf)> = match std::fs::read_dir(&d) {
            Ok(rd) => rd
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "json"))
                .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), p))
                .collect(),
            Err(_) => vec![],
        };
        v.sort();
        v
    }
}

/// `BIONET_TUTORIAL_ONLY=t02_07_isi_fi,t02_08_euler_methods` restricts the lesson checks.
fn only() -> Option<Vec<String>> {
    std::env::var("BIONET_TUTORIAL_ONLY").ok().filter(|s| !s.trim().is_empty()).map(|s| s.split(',').map(|x| x.trim().to_string()).collect())
}

/// Every lesson folder under the unit folders that looks like a lesson id (whether or not it is
/// in the manifest; manifest_consistent reports strays), filtered by BIONET_TUTORIAL_ONLY.
pub fn authored(root: &Path) -> Vec<Authored> {
    let t = tutorial_dir(root);
    let filter = only();
    let mut v = Vec::new();
    for unit in subdirs(&t).into_iter().filter(|d| d.starts_with('u')) {
        for id in subdirs(&t.join(&unit)).into_iter().filter(|d| d.starts_with('t')) {
            if filter.as_ref().is_some_and(|f| !f.contains(&id)) {
                continue;
            }
            v.push(Authored { dir: t.join(&unit).join(&id), unit: unit.clone(), id });
        }
    }
    v
}

/// `tutorial/<unit>/core_requests.json` files that exist.
pub fn core_request_files(root: &Path) -> Vec<(String, PathBuf)> {
    let t = tutorial_dir(root);
    subdirs(&t).into_iter().filter(|d| d.starts_with('u')).map(|u| (u.clone(), t.join(&u).join("core_requests.json"))).filter(|(_, p)| p.is_file()).collect()
}

/// The component library: builtins (bit-exact IRs of bionet-ref) plus every `components/*.bn`
/// that compiles (bionet-book-check's loader).
pub struct Components {
    pub lib: bionet_book_check::library::Library,
}

impl Components {
    pub fn load(root: &Path) -> Result<Components, String> {
        Ok(Components { lib: bionet_book_check::library::Library::load(root)? })
    }
    pub fn has(&self, id: &str) -> bool {
        self.lib.components.contains_key(id) || bionet_ref::builtin::all().iter().any(|c| c.id == id)
    }
    /// IRs for a lesson: builtins from bionet-ref for `engine: any`, the compiled library (which
    /// also holds the builtins' .bn files) for `engine: julia`.
    pub fn irs_for(&self, lesson: &Lesson) -> Result<Vec<bionet_core::ir::ComponentIr>, String> {
        let builtins = bionet_ref::builtin::all();
        let julia = lesson.engine == bionet_lesson::Engine::Julia;
        let mut out = Vec::new();
        let mut missing = Vec::new();
        for c in &lesson.components {
            let ir = if julia { self.lib.components.get(c).cloned() } else { None }.or_else(|| builtins.iter().find(|b| &b.id == c).cloned()).or_else(|| self.lib.components.get(c).cloned());
            match ir {
                Some(ir) => out.push(ir),
                None => missing.push(self.lib.explain_missing(c)),
            }
        }
        if missing.is_empty() {
            Ok(out)
        } else {
            Err(format!("missing components: {}", missing.join(", ")))
        }
    }
}
