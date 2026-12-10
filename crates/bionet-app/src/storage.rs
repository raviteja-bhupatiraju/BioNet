//! Config paths, atomic file writes, and the small JSON files (settings, progress, recent files).
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// `None` = no disk I/O (tests, headless).
#[derive(Clone, Debug, Default)]
pub struct Paths {
    pub config: Option<PathBuf>,
    pub docs: Option<PathBuf>,
    /// Active game profile id: learn's progress.json then lives in `profiles/<id>/` (game plan G-Q2).
    pub profile: Option<String>,
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|s| !s.is_empty()).map(PathBuf::from)
}

impl Paths {
    /// config: $BIONET_HOME, else (Windows) %APPDATA%\BioNet, else $XDG_CONFIG_HOME/bionet, else $HOME/.config/bionet.
    /// docs ("My networks"): $BIONET_DOCS_DIR, else (Windows) %USERPROFILE%\Documents\BioNet, else $HOME/BioNet.
    pub fn from_env() -> Paths {
        let config = env_path("BIONET_HOME")
            .or_else(|| if cfg!(windows) { env_path("APPDATA").map(|p| p.join("BioNet")) } else { None })
            .or_else(|| env_path("XDG_CONFIG_HOME").map(|p| p.join("bionet")))
            .or_else(|| env_path("HOME").map(|p| p.join(".config").join("bionet")));
        let docs = env_path("BIONET_DOCS_DIR")
            .or_else(|| if cfg!(windows) { env_path("USERPROFILE").map(|p| p.join("Documents").join("BioNet")) } else { None })
            .or_else(|| env_path("HOME").map(|p| p.join("BioNet")));
        Paths { config, docs, profile: None }
    }
    /// The same paths with learn's progress in the folder of game profile `id`.
    pub fn with_profile(mut self, id: &str) -> Paths {
        self.profile = Some(id.to_string());
        self
    }
    fn cfg(&self, name: &str) -> Option<PathBuf> {
        self.config.as_ref().map(|c| c.join(name))
    }
    pub fn settings(&self) -> Option<PathBuf> {
        self.cfg("settings.json")
    }
    pub fn progress(&self) -> Option<PathBuf> {
        match &self.profile {
            Some(id) => self.config.as_ref().map(|c| c.join("profiles").join(id).join("progress.json")),
            None => self.cfg("progress.json"),
        }
    }
    /// Home's small remembered choices (`home.json`: the name prompt was answered, the last tab).
    pub fn home(&self) -> Option<PathBuf> {
        self.cfg("home.json")
    }
    pub fn recent(&self) -> Option<PathBuf> {
        self.cfg("recent.json")
    }
    pub fn autosave(&self) -> Option<PathBuf> {
        self.cfg("autosave.bionet.json")
    }
    pub fn crash_log(&self) -> Option<PathBuf> {
        self.cfg("crash.log")
    }
    /// The student's own components (`*.bn`), editable in VS Code and reloaded while BioNet runs.
    pub fn user_components(&self) -> Option<PathBuf> {
        self.cfg("components")
    }
    /// Generated Julia code written for viewing (`<id>.jl`); regenerated, never read back.
    pub fn generated(&self) -> Option<PathBuf> {
        self.cfg("generated")
    }
}

/// Create parent dirs; write `.{file_name}.{pid}.tmp` in the same folder; sync_all; rename over `path`;
/// on any error remove the temp file and return the error.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "file".into());
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Missing or invalid -> Default.
pub fn read_json<T: serde::de::DeserializeOwned + Default>(path: Option<&Path>) -> T {
    path.and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Pretty JSON; errors go to stderr and are ignored.
pub fn write_json<T: Serialize>(path: Option<&Path>, v: &T) {
    let Some(p) = path else { return };
    match serde_json::to_string_pretty(v) {
        Ok(s) => {
            if let Err(e) = write_atomic(p, s.as_bytes()) {
                eprintln!("could not write {}: {e}", p.display());
            }
        }
        Err(e) => eprintln!("could not encode {}: {e}", p.display()),
    }
}

/// "x.bionet.json" -> "x.bionet-view.json"; otherwise append ".view.json".
pub fn view_path_for(doc_path: &Path) -> PathBuf {
    let name = doc_path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let new = match name.strip_suffix(".bionet.json") {
        Some(stem) => format!("{stem}.bionet-view.json"),
        None => format!("{name}.view.json"),
    };
    doc_path.with_file_name(new)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub lessons: BTreeMap<String, LessonProgress>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LessonProgress {
    pub completed: bool,
    pub steps_done: u32,
    pub steps_total: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recent {
    /// Newest first, max 10, deduplicated.
    pub files: Vec<String>,
}

impl Recent {
    pub fn push(&mut self, path: &str) {
        self.files.retain(|f| f != path);
        self.files.insert(0, path.to_string());
        self.files.truncate(10);
    }
}

impl Progress {
    /// Never downgrades: `completed` stays true; steps_done = max.
    pub fn record(&mut self, id: &str, done: u32, total: u32, completed: bool) {
        let e = self.lessons.entry(id.to_string()).or_default();
        e.completed |= completed;
        e.steps_done = e.steps_done.max(done);
        e.steps_total = total;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-learn-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn atomic_write_replaces() {
        let d = tmp("atomic");
        let p = d.join("sub").join("f.json");
        write_atomic(&p, b"a").unwrap();
        write_atomic(&p, b"b").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "b");
        let names: Vec<String> = std::fs::read_dir(p.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["f.json"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn read_json_default_on_missing_and_garbage() {
        let d = tmp("readjson");
        let p = d.join("x.json");
        assert_eq!(read_json::<Recent>(Some(&p)), Recent::default());
        std::fs::write(&p, "not json").unwrap();
        assert_eq!(read_json::<Recent>(Some(&p)), Recent::default());
        assert_eq!(read_json::<Recent>(None), Recent::default());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn view_path() {
        assert_eq!(view_path_for(Path::new("/a/x.bionet.json")), PathBuf::from("/a/x.bionet-view.json"));
        assert_eq!(view_path_for(Path::new("/a/x.json")), PathBuf::from("/a/x.json.view.json"));
    }

    #[test]
    fn recent_dedup_cap() {
        let mut r = Recent::default();
        for i in 0..12 {
            r.push(&format!("p{i}"));
        }
        r.push("p5");
        assert_eq!(r.files.len(), 10);
        assert_eq!(r.files[0], "p5");
        assert_eq!(r.files.iter().filter(|f| *f == "p5").count(), 1);
    }

    #[test]
    fn user_component_and_generated_dirs() {
        let p = Paths { config: Some(PathBuf::from("/c")), ..Default::default() };
        assert_eq!(p.user_components(), Some(PathBuf::from("/c/components")));
        assert_eq!(p.generated(), Some(PathBuf::from("/c/generated")));
        assert_eq!(Paths::default().user_components(), None);
    }

    #[test]
    fn progress_path_per_profile() {
        let p = Paths { config: Some(PathBuf::from("/c")), ..Default::default() };
        assert_eq!(p.progress(), Some(PathBuf::from("/c/progress.json")));
        assert_eq!(p.with_profile("p-1").progress(), Some(PathBuf::from("/c/profiles/p-1/progress.json")));
    }

    #[test]
    fn progress_never_downgrades() {
        let mut p = Progress::default();
        p.record("l", 5, 7, true);
        p.record("l", 2, 7, false);
        let e = &p.lessons["l"];
        assert!(e.completed);
        assert_eq!(e.steps_done, 5);
    }
}
