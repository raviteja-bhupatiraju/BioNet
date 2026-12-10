//! Assets embedded by build.rs (components, lessons, examples) with author overrides from env vars.
use std::path::PathBuf;

pub struct EmbeddedExample {
    pub slug: &'static str,
    pub network: &'static str,
    pub meta: Option<&'static str>,
    pub view: Option<&'static str>,
}
include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var(name).ok().filter(|s| !s.is_empty()).map(PathBuf::from)
}

/// (file name, source). Embedded files, then files from $BIONET_COMPONENTS_DIR (*.bn) replacing same-named
/// embedded ones and adding new ones; result sorted by file name.
pub fn component_sources() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = COMPONENT_SOURCES.iter().map(|(n, s)| (n.to_string(), s.to_string())).collect();
    if let Some(dir) = env_dir("BIONET_COMPONENTS_DIR") {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.filter_map(|e| e.ok()) {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "bn") {
                    let (Some(name), Ok(src)) = (p.file_name().map(|n| n.to_string_lossy().into_owned()), std::fs::read_to_string(&p)) else {
                        continue;
                    };
                    match v.iter_mut().find(|(n, _)| *n == name) {
                        Some(slot) => slot.1 = src,
                        None => v.push((name, src)),
                    }
                }
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

/// (dir name, lesson.json text). Embedded, then $BIONET_LESSONS_DIR/<dir>/lesson.json overrides by dir name; sorted.
pub fn lesson_sources() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = LESSON_SOURCES.iter().map(|(n, s)| (n.to_string(), s.to_string())).collect();
    if let Some(dir) = env_dir("BIONET_LESSONS_DIR") {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.filter_map(|e| e.ok()) {
                let p = e.path();
                let f = p.join("lesson.json");
                let (Some(name), Ok(src)) = (p.file_name().map(|n| n.to_string_lossy().into_owned()), std::fs::read_to_string(&f)) else {
                    continue;
                };
                match v.iter_mut().find(|(n, _)| *n == name) {
                    Some(slot) => slot.1 = src,
                    None => v.push((name, src)),
                }
            }
        }
    }
    v.sort_by(|a, b| a.0.cmp(&b.0));
    v
}

pub fn example_sources() -> &'static [EmbeddedExample] {
    EXAMPLE_SOURCES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_library() {
        let names: Vec<String> = component_sources().into_iter().map(|(n, _)| n).collect();
        for want in ["exp_cond.bn", "exp_cond_stdp.bn", "lif.bn", "poisson.bn", "surrogate_lif.bn"] {
            assert!(names.iter().any(|n| n == want), "{want} missing from {names:?}");
        }
        let pos: Vec<usize> = ["exp_cond.bn", "exp_cond_stdp.bn", "lif.bn", "poisson.bn", "surrogate_lif.bn"]
            .iter()
            .map(|w| names.iter().position(|n| n == w).unwrap())
            .collect();
        assert!(pos.windows(2).all(|w| w[0] < w[1]), "{names:?}");
        let lessons = lesson_sources();
        assert_eq!(lessons[0].0, "00_basics");
        assert_eq!(lessons[1].0, "01_lif");
    }
}
