//! L-audit coverage checker (docs/plans/tutorial.md, "User mandate"): every book item must be a
//! hands-on lesson/lab step. `data/gaps.json` records the audited status of each book-gap Appendix A
//! item with evidence refs; this library resolves those refs against the repository and recomputes
//! what the steps really are, so the record cannot drift from the content.
//!
//! Evidence refs: `tNN_xx#step` (tutorial lesson), `lab:<lessons dir>#step`, `boss:<id>#step`,
//! `glab:<game lab>#step`, `example:<examples dir>`, `mg:<minigame id>`; a leading `?` marks a
//! planned node that must still be absent.
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const SIM_KINDS: [&str; 4] = ["prediction", "checkpoint", "manipulation", "challenge"];

/// Grade of one evidence ref, ordered from weakest to strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    Missing,
    Reading,
    Widget,
    Hidden,
    Sim,
}

pub fn root() -> PathBuf {
    if let Ok(r) = std::env::var("BIONET_AUDIT_ROOT") {
        return PathBuf::from(r);
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repo root")
}

pub fn read_json(p: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(p).ok()?).ok()
}

pub fn gaps() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/gaps.json");
    read_json(&p).expect("data/gaps.json parses")
}

/// Directory of a tutorial lesson id (`tutorial/u*/<id>`).
pub fn tutorial_dir(root: &Path, id: &str) -> Option<PathBuf> {
    for u in fs::read_dir(root.join("tutorial")).ok()?.flatten() {
        let n = u.file_name().to_string_lossy().to_string();
        if n.starts_with('u') && u.path().is_dir() {
            let d = u.path().join(id);
            if d.join("lesson.json").is_file() {
                return Some(d);
            }
        }
    }
    None
}

pub fn tutorial_lessons(root: &Path) -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    let Ok(units) = fs::read_dir(root.join("tutorial")) else { return v };
    for u in units.flatten() {
        if !u.file_name().to_string_lossy().starts_with('u') || !u.path().is_dir() {
            continue;
        }
        for l in fs::read_dir(u.path()).into_iter().flatten().flatten() {
            if l.path().join("meta.json").is_file() {
                v.push((l.file_name().to_string_lossy().to_string(), l.path()));
            }
        }
    }
    v.sort();
    v
}

fn step_grade(dir: &Path, step: &str) -> Grade {
    let Some(les) = read_json(&dir.join("lesson.json")) else { return Grade::Missing };
    let meta = read_json(&dir.join("meta.json")).unwrap_or(Value::Null);
    let Some(s) = les["steps"].as_array().and_then(|a| a.iter().find(|s| s["id"] == step)) else {
        return Grade::Missing;
    };
    let kind = s["body"]["type"].as_str().unwrap_or("");
    let widget = meta["steps"][step]["widgets"].as_array().is_some_and(|w| !w.is_empty());
    let requires = &meta["requires"];
    let hidden = requires.as_array().is_some_and(|r| !r.is_empty()) && requires.to_string().contains(&format!("\"{step}\""));
    if SIM_KINDS.contains(&kind) {
        if hidden { Grade::Hidden } else { Grade::Sim }
    } else if widget {
        Grade::Widget
    } else {
        Grade::Reading
    }
}

/// Resolves one evidence ref (without the planned-marker `?`).
pub fn grade_ref(root: &Path, r: &str) -> Grade {
    if let Some(ex) = r.strip_prefix("example:") {
        return if root.join("examples").join(ex).join("example.json").is_file() { Grade::Reading } else { Grade::Missing };
    }
    if let Some(mg) = r.strip_prefix("mg:") {
        return if root.join("game/minigames").join(format!("{mg}.json")).is_file() { Grade::Widget } else { Grade::Missing };
    }
    let (node, step) = r.split_once('#').unwrap_or((r, ""));
    let dir = if let Some(n) = node.strip_prefix("lab:") {
        Some(root.join("lessons").join(n))
    } else if let Some(n) = node.strip_prefix("boss:") {
        Some(root.join("game/bosses").join(n))
    } else if let Some(n) = node.strip_prefix("glab:") {
        Some(root.join("game/labs").join(n))
    } else {
        tutorial_dir(root, node)
    };
    match dir {
        Some(d) if d.join("lesson.json").is_file() => step_grade(&d, step),
        _ => Grade::Missing,
    }
}

/// The grade a recorded status requires; `missing` accepts Missing or Reading.
pub fn wanted(status: &str) -> Option<&'static [Grade]> {
    Some(match status {
        "playable" | "proxy" | "partial" => &[Grade::Sim],
        "widget" => &[Grade::Widget],
        "reading" => &[Grade::Reading],
        "missing" => &[Grade::Missing, Grade::Reading],
        "hidden" => &[Grade::Hidden],
        _ => return None,
    })
}

/// Checks every item of gaps.json; returns the list of problems.
pub fn check_items(root: &Path, g: &Value) -> Vec<String> {
    let mut errs = Vec::new();
    for it in g["items"].as_array().expect("items") {
        let id = it["id"].as_str().unwrap_or("?");
        let status = it["status"].as_str().unwrap_or("");
        let Some(want) = wanted(status) else {
            errs.push(format!("{id}: unknown status {status}"));
            continue;
        };
        let mut best = Grade::Missing;
        for r in it["evidence"].as_array().into_iter().flatten().filter_map(|r| r.as_str()) {
            if let Some(planned) = r.strip_prefix('?') {
                if grade_ref(root, planned) != Grade::Missing {
                    errs.push(format!("{id}: planned node {planned} now exists: re-audit the item and update gaps.json"));
                }
                continue;
            }
            let gr = grade_ref(root, r);
            if gr == Grade::Missing {
                errs.push(format!("{id}: evidence {r} does not resolve"));
            }
            best = best.max(gr);
        }
        if !want.contains(&best) {
            errs.push(format!("{id}: recorded `{status}` but the evidence grades {best:?}: re-audit and update gaps.json"));
        }
    }
    errs
}

/// Appendix A of docs/plans/book-gap.md: id -> core (true unless the class starts with `opt`).
pub fn appendix_a(root: &Path) -> BTreeMap<String, bool> {
    let txt = fs::read_to_string(root.join("docs/plans/book-gap.md")).expect("book-gap.md");
    let app = txt.split("## Appendix A").nth(1).unwrap_or("").split("## Appendix B").next().unwrap_or("");
    let mut m = BTreeMap::new();
    for line in app.lines() {
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        if cols.len() > 4 {
            let id = cols[1];
            let ok = id.split_once('.').is_some_and(|(a, b)| a.len() == 1 && !b.is_empty() && (a.to_string() + b).chars().all(|c| c.is_ascii_digit()));
            if ok {
                m.insert(id.to_string(), !cols[4].starts_with("opt"));
            }
        }
    }
    m
}

/// meta.json files with a non-empty `requires` (hidden steps), as repo-relative directories.
pub fn hidden_steps(root: &Path) -> Vec<String> {
    let mut dirs: Vec<PathBuf> = tutorial_lessons(root).into_iter().map(|(_, p)| p).collect();
    for sub in ["game/bosses", "game/labs", "lessons"] {
        for e in fs::read_dir(root.join(sub)).into_iter().flatten().flatten() {
            dirs.push(e.path());
        }
    }
    let mut v: Vec<String> = dirs
        .iter()
        .filter(|d| read_json(&d.join("meta.json")).is_some_and(|m| m["requires"].as_array().is_some_and(|r| !r.is_empty())))
        .map(|d| d.strip_prefix(root).unwrap_or(d).to_string_lossy().replace('\\', "/"))
        .collect();
    v.sort();
    v
}

/// Nodes named in game/coverage_game.json that have no content.
pub fn game_missing_nodes(root: &Path) -> Vec<String> {
    let cg = read_json(&root.join("game/coverage_game.json")).expect("coverage_game.json");
    let mut nodes: Vec<String> = cg["items"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|it| it["nodes"].as_array().cloned().unwrap_or_default())
        .filter_map(|n| n.as_str().map(String::from))
        .collect();
    nodes.sort();
    nodes.dedup();
    nodes
        .into_iter()
        .filter(|n| {
            let exists = if let Some(t) = n.strip_prefix("bionet.tutorial.") {
                tutorial_dir(root, t).is_some()
            } else if let Some(b) = n.strip_prefix("bionet.game.boss.") {
                root.join("game/bosses").join(b).is_dir()
            } else if let Some(l) = n.strip_prefix("bionet.game.") {
                root.join("game/labs").join(l).is_dir()
            } else if let Some(l) = n.strip_prefix("bionet.lesson.") {
                root.join("lessons").join(l).is_dir()
            } else if n.starts_with("mg_") {
                root.join("game/minigames").join(format!("{n}.json")).is_file()
            } else {
                false
            };
            !exists
        })
        .collect()
}

/// coverage.json sections in `reading_card` mode without an `exception` justification (mandate).
pub fn reading_cards_without_exception(root: &Path) -> Vec<String> {
    let cov = read_json(&root.join("tutorial/coverage.json")).expect("coverage.json");
    cov["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["mode"] == "reading_card" && s.get("exception").is_none())
        .filter_map(|s| s["key"].as_str().map(String::from))
        .collect()
}

/// coverage.json rows (sections, S/W figures, tables) whose explicit step targets are all
/// narrative/reflection steps without a widget.
pub fn narrative_only_rows(root: &Path) -> Vec<String> {
    let cov = read_json(&root.join("tutorial/coverage.json")).expect("coverage.json");
    let mut out = Vec::new();
    for (sect, key) in [("sections", "key"), ("figures", "figure"), ("tables", "table")] {
        for r in cov[sect].as_array().into_iter().flatten() {
            if r["mode"] == "reading_card" || (sect == "figures" && r["mode"] == "D") {
                continue;
            }
            let mut grades = Vec::new();
            let mut explicit = false;
            for t in r["targets"].as_array().into_iter().flatten() {
                let lid = t["lesson"].as_str().unwrap_or("");
                let (Some(steps), Some(d)) = (t["steps"].as_array(), tutorial_dir(root, lid)) else {
                    grades.push(Grade::Sim); // lesson-level target: not judged here
                    continue;
                };
                explicit = true;
                let meta = read_json(&d.join("meta.json")).unwrap_or(Value::Null);
                let empty = serde_json::Map::new();
                for sid in steps.iter().filter_map(|s| s.as_str()) {
                    for (step, info) in meta["steps"].as_object().unwrap_or(&empty) {
                        let in_plan = info["plan"].as_array().is_some_and(|p| p.iter().any(|x| x == sid));
                        if in_plan || step == sid {
                            grades.push(step_grade(&d, step));
                        }
                    }
                }
            }
            if explicit && !grades.is_empty() && grades.iter().all(|g| *g == Grade::Reading) {
                out.push(format!("{sect}:{}", r[key].as_str().unwrap_or("?")));
            }
        }
    }
    out
}

/// Tutorial lessons whose meta.json still lists `needs` (lanes the lesson waits for).
pub fn stale_needs(root: &Path) -> Vec<String> {
    tutorial_lessons(root)
        .into_iter()
        .filter(|(_, d)| read_json(&d.join("meta.json")).is_some_and(|m| m["needs"].as_array().is_some_and(|n| !n.is_empty())))
        .map(|(id, _)| id)
        .collect()
}

pub fn str_list(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect()
}

/// Per-chapter status counts, plus `core` and `opt` totals.
pub fn summary(g: &Value) -> BTreeMap<String, BTreeMap<String, usize>> {
    let mut m: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for it in g["items"].as_array().into_iter().flatten() {
        let id = it["id"].as_str().unwrap_or("?");
        let st = it["status"].as_str().unwrap_or("?").to_string();
        let ch = format!("ch{}", id.split('.').next().unwrap_or("?"));
        let tier = if it["core"].as_bool().unwrap_or(true) { "core" } else { "opt" };
        for k in [ch, tier.to_string(), "all".to_string()] {
            *m.entry(k).or_default().entry(st.clone()).or_default() += 1;
        }
    }
    m
}

pub fn strict() -> bool {
    std::env::var("AUDIT_STRICT").is_ok_and(|v| v == "1")
}
