//! The shared files: schemas, manifest, glossary, figures, coverage, core requests.
use crate::common::*;
use bionet_tutorial_check::data::*;
use bionet_tutorial_check::repo;
use bionet_tutorial_check::text;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn walk(p: &Path, out: &mut Vec<std::path::PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(p) {
        for e in rd.flatten() {
            let path = e.path();
            if path.is_dir() {
                walk(&path, out);
            } else {
                out.push(path);
            }
        }
    }
}

#[test]
fn schema_files_valid() {
    let mut p = Problems::default();
    let dir = repo::tutorial_dir(&root()).join("schema");
    let mut files = Vec::new();
    walk(&dir, &mut files);
    // backlog 3: tools/ holds data files of the content tools (e.g. backlog3_option_why.json), not JSON schemas
    let jsons: Vec<_> = files.iter().filter(|f| f.extension().is_some_and(|x| x == "json") && !f.components().any(|c| c.as_os_str() == "tools")).collect();
    p.check(jsons.len() >= 14, || format!("expected >= 14 schema files, found {}", jsons.len()));
    for f in jsons {
        match repo::read(f).and_then(|s| serde_json::from_str::<serde_json::Value>(&s).map_err(|e| format!("{}: {e}", f.display()))) {
            Err(e) => p.push(e),
            Ok(v) => {
                p.check(v.get("$schema").is_some() && v.get("title").is_some(), || format!("{}: needs $schema and title", f.display()));
            }
        }
    }
    for need in ["reader.md", "tools/merge_core_requests.py", "widgets/explorer.schema.json", "widgets/field2d.schema.json", "widgets/stepper.schema.json", "widgets/diagram.schema.json", "widgets/sim_mini.schema.json"] {
        p.check(dir.join(need).is_file(), || format!("tutorial/schema/{need} missing"));
    }
    p.finish("schema_files_valid");
}

#[test]
fn manifest_consistent() {
    let mut p = Problems::default();
    let m = manifest();
    let r = root();
    let t = repo::tutorial_dir(&r);
    p.check(m.schema == 1, || "manifest schema must be 1".into());
    p.check(m.units.len() == 8, || format!("{} units (want 8)", m.units.len()));
    let mut ids = BTreeSet::new();
    let mut last_page = 0;
    for (k, u) in m.units.iter().enumerate() {
        p.check(u.unit as usize == k, || format!("unit {} out of order (position {k})", u.unit));
        p.check(UNIT_DIRS.get(k) == Some(&u.dir.as_str()), || format!("unit {} dir '{}' (want {:?})", u.unit, u.dir, UNIT_DIRS.get(k)));
        p.check(u.pages[0] <= u.pages[1] && u.pages[0] > last_page, || format!("unit {} pages {:?} not in book order", u.unit, u.pages));
        last_page = u.pages[1];
        p.check(!u.lessons.is_empty(), || format!("unit {} has no lessons", u.unit));
        for (j, l) in u.lessons.iter().enumerate() {
            p.check(lesson_id_ok(&l.id), || format!("bad lesson id '{}'", l.id));
            p.check(l.id.starts_with(&format!("t{:02}_{:02}_", u.unit, j + 1)), || format!("lesson '{}' must be t{:02}_{:02}_* (unit {}, position {})", l.id, u.unit, j + 1, u.unit, j + 1));
            p.check(ids.insert(l.id.clone()), || format!("duplicate lesson id '{}'", l.id));
            p.check(!l.title.trim().is_empty() && !l.sections.is_empty(), || format!("{}: title and sections required", l.id));
            p.check(!l.pages.is_empty(), || format!("{}: pages required", l.id));
            for pr in &l.pages {
                p.check(pr[0] <= pr[1] && pr[0] >= u.pages[0] && pr[1] <= u.pages[1], || format!("{}: pages {pr:?} outside unit range {:?}", l.id, u.pages));
            }
            for pr in &l.also_pages {
                p.check(pr[0] <= pr[1] && pr[0] >= 1 && pr[1] <= m.book.pages, || format!("{}: also_pages {pr:?}", l.id));
            }
            p.check((l.tier == Tier::Needs) <= !l.needs.is_empty(), || format!("{}: tier needs without lanes", l.id));
            for n in &l.needs {
                p.check(n.starts_with("L-"), || format!("{}: need '{n}' is not a lane id", l.id));
            }
        }
    }
    p.check(ids.len() == 78, || format!("{} lessons (plan §2.4 has 78)", ids.len()));
    // what is on disk
    for d in repo::subdirs(&t) {
        if d == "schema" || d == "path" {
            continue;
        }
        let Some(u) = m.units.iter().find(|u| u.dir == d) else {
            p.push(format!("tutorial/{d}: not a unit of the manifest"));
            continue;
        };
        let lessons_here = repo::subdirs(&t.join(&d));
        for l in &lessons_here {
            if !u.lessons.iter().any(|x| &x.id == l) {
                p.push(format!("tutorial/{d}/{l}: not a lesson of unit {} in the manifest", u.unit));
                continue;
            }
            for f in ["lesson.json", "meta.json", "reader.md"] {
                p.check(t.join(&d).join(l).join(f).is_file(), || format!("tutorial/{d}/{l}: {f} missing (every authored lesson has lesson.json, meta.json, reader.md)"));
            }
        }
        let uf = t.join(&d).join("unit.json");
        if !uf.is_file() {
            p.check(lessons_here.is_empty(), || format!("tutorial/{d}/unit.json missing"));
            continue;
        }
        match repo::load::<UnitFile>(&uf) {
            Err(e) => p.push(e),
            Ok(f) => {
                let want: Vec<String> = u.lessons.iter().map(|l| l.id.clone()).collect();
                p.check(f.schema == 1, || format!("{d}/unit.json: schema must be 1"));
                p.check(f.unit == u.unit && f.title == u.title && f.chapter_title == u.chapter_title && f.pages == u.pages, || format!("{d}/unit.json: unit/title/chapter_title/pages differ from the manifest"));
                p.check(f.lessons == want, || format!("{d}/unit.json: lessons {:?} differ from the manifest {want:?}", f.lessons));
                p.check(!f.summary.trim().is_empty() && !f.recap.is_empty() && !f.goals.is_empty(), || format!("{d}/unit.json: summary, recap and goals required"));
            }
        }
    }
    p.finish("manifest_consistent");
}

#[test]
fn glossary_valid() {
    let mut p = Problems::default();
    let g = repo::glossary(&root()).unwrap_or_else(|e| panic!("{e}"));
    let m = manifest();
    p.check(g.schema == 1, || "glossary schema must be 1".into());
    p.check(g.terms.len() >= 50, || format!("only {} glossary terms", g.terms.len()));
    let mut seen: BTreeMap<String, String> = BTreeMap::new();
    for t in &g.terms {
        for n in std::iter::once(&t.term).chain(&t.aliases) {
            if let Some(prev) = seen.insert(n.to_lowercase(), t.term.clone()) {
                p.push(format!("glossary: name '{n}' used by '{prev}' and '{}'", t.term));
            }
        }
        p.check(!t.term.trim().is_empty() && !t.short.trim().is_empty(), || format!("glossary '{}': term and short required", t.term));
        p.check(text::words(&t.short) <= 25, || format!("glossary '{}': short has {} words (<= 25)", t.term, text::words(&t.short)));
        for l in &t.lessons {
            p.check(m.lesson(l).is_some(), || format!("glossary '{}': lesson '{l}' not in the manifest", t.term));
        }
        for pg in &t.pages {
            p.check(*pg >= 1 && *pg <= m.book.pages, || format!("glossary '{}': page {pg}", t.term));
        }
    }
    let names = g.names();
    for t in &g.terms {
        for s in &t.see {
            p.check(names.contains_key(&s.to_lowercase()), || format!("glossary '{}': see '{s}' is not a term", t.term));
        }
    }
    p.finish("glossary_valid");
}

/// The 114 figure ids of the book (plan §0).
fn all_figures() -> Vec<String> {
    [(1, 17), (2, 15), (3, 11), (4, 12), (5, 26), (6, 24), (7, 9)].iter().flat_map(|&(c, n)| (1..=n).map(move |k| format!("{c}.{k}"))).collect()
}

const TABLES: [&str; 10] = ["1.1", "2.1", "2.2", "4.1", "4.2", "5.1", "5.2", "6.1", "6.2", "6.3"];

#[test]
fn figures_valid() {
    let mut p = Problems::default();
    let r = root();
    let f = repo::figures(&r).unwrap_or_else(|e| panic!("{e}"));
    let cov = repo::coverage(&r).unwrap_or_else(|e| panic!("{e}"));
    let m = manifest();
    p.check(f.schema == 1, || "figures schema must be 1".into());
    let ids: Vec<String> = f.figures.iter().map(|e| e.figure.clone()).collect();
    p.check(ids == all_figures(), || "figures.json must list the 114 figures in book order".into());
    for e in &f.figures {
        let ch: u32 = e.figure.split('.').next().unwrap().parse().unwrap_or(0);
        let range = m.units.get(ch as usize).map(|u| u.pages).unwrap_or([0, 0]);
        p.check(e.page >= range[0] && e.page <= range[1], || format!("figure {}: page {} outside chapter {ch} {range:?}", e.figure, e.page));
        p.check(!e.caption_summary.trim().is_empty() && text::words(&e.caption_summary) <= 30, || format!("figure {}: caption_summary 1..30 words", e.figure));
        for c in &e.csv {
            p.check(c.starts_with("book/reference/out/") && c.ends_with(".csv") && !c.contains(".."), || format!("figure {}: csv path '{c}'", e.figure));
            p.check(r.join(c).is_file(), || format!("figure {}: {c} does not exist", e.figure));
        }
        p.check(!(e.csv_planned && (!e.csv.is_empty() || e.mode != FigMode::S)), || format!("figure {}: csv_planned only for S figures without csv", e.figure));
        if let Some(x) = &e.example {
            p.check(r.join("examples").join(x).join("network.json").is_file(), || format!("figure {}: example {x} missing", e.figure));
        }
        match cov.figures.iter().find(|c| c.figure == e.figure) {
            None => p.push(format!("figure {}: no coverage row", e.figure)),
            Some(c) => p.check(c.targets == e.targets && c.mode == e.mode, || format!("figure {}: targets/mode differ from coverage.json", e.figure)),
        }
    }
    p.finish("figures_valid");
}

/// Expand "2.28-2.33" into equation numbers.
fn expand_eq(s: &str) -> Result<Vec<(u32, u32)>, String> {
    let one = |x: &str| -> Result<(u32, u32), String> {
        let (a, b) = x.split_once('.').ok_or_else(|| format!("bad equation '{x}'"))?;
        Ok((a.parse().map_err(|_| format!("bad equation '{x}'"))?, b.parse().map_err(|_| format!("bad equation '{x}'"))?))
    };
    match s.split_once('-') {
        None => Ok(vec![one(s)?]),
        Some((a, b)) => {
            let (a, b) = (one(a)?, one(b)?);
            if a.0 != b.0 || a.1 > b.1 {
                return Err(format!("bad range '{s}'"));
            }
            Ok((a.1..=b.1).map(|k| (a.0, k)).collect())
        }
    }
}

#[test]
fn coverage_complete() {
    let mut p = Problems::default();
    let r = root();
    let cov = repo::coverage(&r).unwrap_or_else(|e| panic!("{e}"));
    let m = manifest();
    p.check(cov.schema == 1, || "coverage schema must be 1".into());
    // rows of plan §8.1 / §8.3 / §8.4 / §8.5
    p.check(cov.sections.len() >= 154, || format!("{} section rows (plan §8.1 has 154)", cov.sections.len()));
    let keys: BTreeSet<&str> = cov.sections.iter().map(|s| s.key.as_str()).collect();
    p.check(keys.len() == cov.sections.len(), || "duplicate section keys".into());
    let covered: BTreeSet<&str> = cov.sections.iter().flat_map(|s| s.sections.iter().map(String::as_str)).collect();
    for (_, l) in m.lessons() {
        for s in &l.sections {
            p.check(covered.contains(s.as_str()), || format!("section {s} of {} has no coverage row", l.id));
        }
    }
    for s in &cov.sections {
        p.check(s.pages[0] >= 1 && s.pages[0] <= s.pages[1] && s.pages[1] <= m.book.pages, || format!("section '{}': pages {:?}", s.key, s.pages));
        p.check(!s.targets.is_empty(), || format!("section '{}': no targets", s.key));
        // user mandate: a reading card is allowed only with a recorded, justified exception
        p.check(s.mode != CovMode::ReadingCard || s.exception.is_some(), || format!("section '{}': reading_card without an `exception` (mandate: every book item is a lab step or a justified exception)", s.key));
    }
    for (row, e) in cov.exceptions() {
        p.check(exception_justified(e), || format!("{row}: exception '{e}' must justify itself in >= {MIN_EXCEPTION_WORDS} words"));
    }
    let figs: Vec<String> = cov.figures.iter().map(|f| f.figure.clone()).collect();
    p.check(figs == all_figures(), || "coverage figures must be the 114 figures in book order".into());
    let modes = |k: FigMode| cov.figures.iter().filter(|f| f.mode == k).count();
    p.check((modes(FigMode::S), modes(FigMode::W), modes(FigMode::D)) == (63, 24, 27), || "figure modes must be 63 S, 24 W, 27 D (plan §8.4)".into());
    let tabs: Vec<&str> = cov.tables.iter().map(|t| t.table.as_str()).collect();
    p.check(tabs == TABLES, || format!("tables {tabs:?} (want {TABLES:?})"));
    let mut eqs = BTreeSet::new();
    for row in &cov.equations {
        for e in &row.equations {
            match expand_eq(e) {
                Err(err) => p.push(err),
                Ok(v) => {
                    for x in v {
                        p.check(eqs.insert(x), || format!("equation {}.{} listed twice", x.0, x.1));
                    }
                }
            }
        }
    }
    p.check(eqs.len() == 426, || format!("{} numbered equations covered (the book has 426)", eqs.len()));
    // targets: manifest lessons; authored lessons resolve their steps
    let authored: BTreeMap<String, repo::Authored> = repo::authored(&r).into_iter().map(|a| (a.id.clone(), a)).collect();
    let mut loaded: BTreeMap<String, Option<(Meta, Vec<String>)>> = BTreeMap::new();
    for (row, t) in cov.all_targets() {
        if m.lesson(&t.lesson).is_none() {
            p.push(format!("{row}: lesson '{}' not in the manifest", t.lesson));
            continue;
        }
        for s in &t.steps {
            p.check(is_plan_label(s) || s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'), || format!("{row}: bad step ref '{s}'"));
        }
        let Some(a) = authored.get(&t.lesson) else { continue };
        let entry = loaded.entry(t.lesson.clone()).or_insert_with(|| match (a.meta(), a.lesson()) {
            (Ok(meta), Ok(l)) => Some((meta, l.steps.iter().map(|s| s.id.clone()).collect())),
            _ => None,
        });
        let Some((meta, ids)) = entry else {
            p.push(format!("{row}: {} does not load (see lessons_parse_and_validate)", t.lesson));
            continue;
        };
        for s in &t.steps {
            p.check(step_ref_ok(s, meta, ids), || format!("{row}: {} has no step for '{s}' (map plan labels in meta.json steps.<id>.plan)", t.lesson));
        }
    }
    p.finish("coverage_complete");
}

#[test]
fn core_requests_valid() {
    let mut p = Problems::default();
    let r = root();
    let m = manifest();
    let g = repo::glossary(&r).unwrap_or_else(|e| panic!("{e}"));
    let cov = repo::coverage(&r).unwrap_or_else(|e| panic!("{e}"));
    let names = g.names();
    for (unit, path) in repo::core_request_files(&r) {
        let req: CoreRequests = match repo::load(&path) {
            Ok(x) => x,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        let at = format!("tutorial/{unit}/core_requests.json");
        p.check(req.schema == 1 && req.unit == unit, || format!("{at}: schema 1 and unit = '{unit}'"));
        let unit_lessons: Vec<&str> = m.units.iter().find(|u| u.dir == unit).map(|u| u.lessons.iter().map(|l| l.id.as_str()).collect()).unwrap_or_default();
        let lesson_ok = |l: &str| m.lesson(l).is_some();
        let mut added = BTreeSet::new();
        for t in &req.glossary_add {
            p.check(!t.short.trim().is_empty() && text::words(&t.short) <= 25, || format!("{at}: glossary_add '{}': short 1..25 words", t.term));
            p.check(added.insert(t.term.to_lowercase()), || format!("{at}: glossary_add '{}' twice", t.term));
            for l in &t.lessons {
                p.check(lesson_ok(l), || format!("{at}: glossary_add '{}': lesson '{l}' not in the manifest", t.term));
            }
            for a in &t.aliases {
                if let Some(other) = names.get(&a.to_lowercase()) {
                    p.check(other.term.eq_ignore_ascii_case(&t.term), || format!("{at}: alias '{a}' of '{}' is already used by '{}'", t.term, other.term));
                }
            }
        }
        for gl in &req.glossary_link {
            p.check(names.contains_key(&gl.term.to_lowercase()) || added.contains(&gl.term.to_lowercase()), || format!("{at}: glossary_link '{}' is not a term", gl.term));
            for l in &gl.lessons {
                p.check(lesson_ok(l), || format!("{at}: glossary_link '{}': lesson '{l}' not in the manifest", gl.term));
            }
        }
        for c in &req.coverage {
            let sel = [&c.row.section, &c.row.figure, &c.row.table, &c.row.equations].iter().filter(|x| x.is_some()).count();
            p.check(sel == 1, || format!("{at}: coverage row selector needs exactly one key"));
            let exists = c.row.section.as_ref().map(|k| cov.sections.iter().any(|s| &s.key == k)).unwrap_or(false)
                || c.row.figure.as_ref().map(|k| cov.figures.iter().any(|s| &s.figure == k)).unwrap_or(false)
                || c.row.table.as_ref().map(|k| cov.tables.iter().any(|s| &s.table == k)).unwrap_or(false)
                || c.row.equations.as_ref().map(|k| cov.equations.iter().any(|s| s.equations.first() == Some(k))).unwrap_or(false);
            p.check(exists, || format!("{at}: coverage row {:?} does not exist", c.row));
            for t in &c.targets {
                p.check(lesson_ok(&t.lesson), || format!("{at}: coverage target '{}' not in the manifest", t.lesson));
            }
        }
        for f in &req.figures {
            p.check(figure_id_ok(&f.figure) && cov.figures.iter().any(|x| x.figure == f.figure), || format!("{at}: figure '{}' unknown", f.figure));
            for c in f.csv.iter().flatten() {
                p.check(r.join(c).is_file(), || format!("{at}: figure {}: {c} does not exist", f.figure));
            }
        }
        for x in &req.manifest {
            p.check(unit_lessons.contains(&x.id.as_str()), || format!("{at}: manifest '{}' is not a lesson of {unit}", x.id));
        }
    }
    p.finish("core_requests_valid");
}
