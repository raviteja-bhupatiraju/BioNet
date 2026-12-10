//! Help -> Student guide / Teacher guide / Research guide: the styled, self-contained HTML pages of `docs/html/`
//! (rendered from the Markdown in `docs/guide/` by scripts/build-docs.sh), installed next to the app
//! (`{app}\docs\html\`, installer/bionet.iss) and present in a source checkout. They open in the default browser.
use std::path::{Path, PathBuf};

pub const STUDENT: &str = "student-guide.html";
pub const TEACHER: &str = "teacher-guide.html";
pub const RESEARCH: &str = "research-guide.html";

/// The guide's path relative to the installation or repository root.
pub fn rel_path(name: &str) -> String {
    format!("docs/html/{name}")
}

/// Shown when the guide is not installed: where to read it instead.
pub fn not_found_text(name: &str) -> String {
    format!(
        "The guide was not found next to BioNet. Open it from the docs/html folder of the BioNet download ({}), or ask your teacher for a copy.",
        rel_path(name)
    )
}

/// `<root>/docs/html/<name>` for the first root that has it.
pub fn locate_in(roots: &[PathBuf], name: &str) -> Option<PathBuf> {
    roots.iter().map(|r| r.join("docs").join("html").join(name)).find(|p| p.is_file())
}

/// Folders from which the app's data files (`engine-julia/`, `docs/html/`, `book/`, `components/`) are searched,
/// each together with its parents: the executable's folder; inside a macOS app bundle
/// (`BioNet.app/Contents/MacOS/bionet-app`) also `Contents/Resources`; then the current folder.
pub fn search_starts() -> Vec<PathBuf> {
    starts_from(std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)), std::env::current_dir().ok())
}

/// [`search_starts`] for a given executable folder and current folder.
fn starts_from(exe_dir: Option<PathBuf>, cwd: Option<PathBuf>) -> Vec<PathBuf> {
    let resources = exe_dir.as_deref().and_then(Path::parent).map(|c| c.join("Resources")).filter(|r| r.is_dir());
    exe_dir.into_iter().chain(resources).chain(cwd).collect()
}

/// Candidate roots: $BIONET_ROOT, then every folder of [`search_starts`] and its parents.
pub fn roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::env::var_os("BIONET_ROOT").map(PathBuf::from).into_iter().collect();
    for s in search_starts() {
        out.extend(s.ancestors().map(Path::to_path_buf));
    }
    out
}

pub fn locate(name: &str) -> Option<PathBuf> {
    locate_in(&roots(), name)
}

/// Open `path` with the system's default program (tests never start a program).
pub fn open_in_os(path: &Path) -> Result<(), String> {
    if cfg!(test) {
        return Ok(());
    }
    let mut cmd = if cfg!(windows) {
        let mut c = std::process::Command::new("explorer");
        c.arg(path);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = std::process::Command::new("open");
        c.arg(path);
        c
    } else {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(path);
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn guides_found_in_the_repository() {
        for name in [STUDENT, TEACHER] {
            let p = locate_in(&[repo()], name).unwrap_or_else(|| panic!("{name} not in docs/html"));
            assert!(p.ends_with(Path::new("docs").join("html").join(name)));
        }
        assert!(locate_in(&[std::env::temp_dir().join("bionet-no-such-root")], STUDENT).is_none());
        assert!(not_found_text(TEACHER).contains("docs/html/teacher-guide.html"));
    }

    #[test]
    fn mac_bundle_resources_are_searched() {
        let app = std::env::temp_dir().join(format!("bionet-guide-test-{}", std::process::id())).join("BioNet.app");
        let (macos, res) = (app.join("Contents").join("MacOS"), app.join("Contents").join("Resources"));
        std::fs::create_dir_all(&macos).unwrap();
        let cwd = PathBuf::from("/somewhere");
        // without Contents/Resources: only the executable's folder and the current folder
        assert_eq!(starts_from(Some(macos.clone()), Some(cwd.clone())), vec![macos.clone(), cwd.clone()]);
        std::fs::create_dir_all(&res).unwrap();
        assert_eq!(starts_from(Some(macos.clone()), Some(cwd.clone())), vec![macos.clone(), res.clone(), cwd.clone()]);
        std::fs::create_dir_all(res.join("docs").join("html")).unwrap();
        std::fs::write(res.join("docs").join("html").join(STUDENT), "x").unwrap();
        let roots: Vec<PathBuf> = starts_from(Some(macos), None).into_iter().flat_map(|s| s.ancestors().map(Path::to_path_buf).collect::<Vec<_>>()).collect();
        assert_eq!(locate_in(&roots, STUDENT), Some(res.join("docs").join("html").join(STUDENT)));
        let _ = std::fs::remove_dir_all(app.parent().unwrap());
    }
}
