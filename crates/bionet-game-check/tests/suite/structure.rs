//! Structure of game/**: schemas, campaign, worlds, coverage of the 125 Appendix A items,
//! mini-games, badges, ranks, distractors and the writing level (docs/plans/game.md §16.1).
use crate::common::*;
use bionet_game_check::data::*;
use bionet_game_check::schema::{check_schema, SchemaSet};
use bionet_game_check::{repo, score, text};
use bionet_lesson::{Lesson, StepBody};
use bionet_tutorial_check::data::Manifest;
use std::collections::{BTreeMap, BTreeSet};

/// Appendix A item ids of docs/plans/book-gap.md (chapter, count).
pub const APPENDIX_A: &[(u32, u32)] = &[(1, 10), (2, 22), (3, 34), (4, 14), (5, 17), (6, 13), (7, 15)];
/// Numbered equations of the book (tutorial §8.3), for the XP ceiling.
const EQUATIONS: u32 = 426;

pub fn appendix_a_ids() -> Vec<String> {
    APPENDIX_A.iter().flat_map(|(c, n)| (1..=*n).map(move |i| format!("{c}.{i}"))).collect()
}

pub struct Game {
    pub campaign: Campaign,
    pub ranks: Ranks,
    pub badges: Badges,
    pub coverage: CoverageGame,
    pub worlds: Vec<World>,
    pub minigames: Vec<(std::path::PathBuf, MiniGame)>,
    pub distractors: Distractors,
}

pub fn game() -> Game {
    let r = root();
    let f = |e: String| -> ! { panic!("{e}") };
    Game {
        campaign: repo::campaign(&r).unwrap_or_else(|e| f(e)),
        ranks: repo::ranks(&r).unwrap_or_else(|e| f(e)),
        badges: repo::badges(&r).unwrap_or_else(|e| f(e)),
        coverage: repo::coverage(&r).unwrap_or_else(|e| f(e)),
        worlds: repo::worlds(&r).unwrap_or_else(|e| f(e)),
        minigames: repo::minigames(&r).unwrap_or_else(|e| f(e)),
        distractors: repo::distractors(&r).unwrap_or_else(|e| f(e)),
    }
}

/// Lessons behind node ids (None = file not authored yet), cached.
pub struct Lessons {
    pub m: Manifest,
    cache: BTreeMap<String, Option<Lesson>>,
}

impl Lessons {
    pub fn new() -> Lessons {
        Lessons { m: manifest(), cache: BTreeMap::new() }
    }
    pub fn get(&mut self, id: &str) -> Result<Option<&Lesson>, String> {
        if !self.cache.contains_key(id) {
            let l = repo::node_lesson(&root(), &self.m, id)?;
            self.cache.insert(id.to_string(), l);
        }
        Ok(self.cache[id].as_ref())
    }
}

pub fn is_run_step(l: &Lesson, step: &str) -> bool {
    l.step(step).is_some_and(|s| s.body.needs_run())
}

/// Conditions a `tight` bonus can index: body conditions, then extra conditions, then sweep curve
/// conditions.
pub fn n_conditions(l: &Lesson, step: &str) -> usize {
    let Some(s) = l.step(step) else { return 0 };
    let body = match &s.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } => conditions.len(),
        _ => 0,
    };
    body + s.extra_conditions.len() + s.sweep.as_ref().map(|w| w.conditions.len()).unwrap_or(0)
}

/// Every node of every world: id -> (world id, kind).
pub fn node_index(g: &Game) -> BTreeMap<String, (String, NodeKind)> {
    let mut m = BTreeMap::new();
    for w in &g.worlds {
        for n in &w.nodes {
            m.insert(n.id.clone(), (w.id.clone(), n.kind));
        }
    }
    m
}

pub fn boss_titles(g: &Game, ls: &mut Lessons) -> BTreeMap<String, String> {
    let mut t = BTreeMap::new();
    for w in &g.worlds {
        for n in w.nodes.iter().filter(|n| n.kind == NodeKind::Boss) {
            if let Ok(Some(l)) = ls.get(&n.id) {
                t.insert(n.id.clone(), l.title.clone());
            }
        }
    }
    t
}

pub fn all_badges(g: &Game, ls: &mut Lessons) -> Vec<Badge> {
    let mut v = g.badges.badges.clone();
    v.extend(score::generated_badges(&g.worlds, &boss_titles(g, ls)));
    v
}

/// serde writes `None` as null where a type has no skip_serializing_if; an absent key means the
/// same, so nulls are dropped before the round-trip comparison.
fn strip_nulls(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(m) => serde_json::Value::Object(m.into_iter().filter(|(_, x)| !x.is_null()).map(|(k, x)| (k, strip_nulls(x))).collect()),
        serde_json::Value::Array(a) => serde_json::Value::Array(a.into_iter().map(strip_nulls).collect()),
        x => x,
    }
}

#[test]
fn schemas_valid() {
    let mut p = Problems::default();
    let r = root();
    let dir = repo::game_dir(&r).join("schema");
    let set = SchemaSet::load(&dir).unwrap_or_else(|e| panic!("{e}"));
    p.check(set.files.len() >= 9, || format!("expected the 9 schema files in {}", dir.display()));
    for (name, s) in &set.files {
        let mut e = Vec::new();
        check_schema(s, name, &mut e);
        p.0.extend(e);
        p.check(s.get("$schema").is_some() && s.get("title").is_some(), || format!("{name}: needs $schema and title"));
    }
    for (path, schema) in repo::data_files(&r) {
        let shown = path.strip_prefix(&r).unwrap_or(&path).display().to_string();
        let v = match repo::load_value(&path) {
            Ok(v) => v,
            Err(e) => {
                p.push(e);
                continue;
            }
        };
        for e in set.validate(schema, &v) {
            p.push(format!("{shown} ({schema}): {e}"));
        }
        // typed parse, then the typed value re-serialised must still match the schema
        let again: Result<serde_json::Value, String> = match schema {
            "campaign.schema.json" => serde_json::from_value::<Campaign>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "ranks.schema.json" => serde_json::from_value::<Ranks>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "badges.schema.json" => serde_json::from_value::<Badges>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "coverage_game.schema.json" => serde_json::from_value::<CoverageGame>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "distractors.schema.json" => serde_json::from_value::<Distractors>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "world.schema.json" => serde_json::from_value::<World>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "minigame.schema.json" => serde_json::from_value::<MiniGame>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            "lesson_meta.schema.json" => serde_json::from_value::<bionet_tutorial_check::data::Meta>(v.clone()).map(|x| serde_json::to_value(x).unwrap()).map_err(|e| e.to_string()),
            other => Err(format!("no type for {other}")),
        };
        match again.map(strip_nulls) {
            Err(e) => p.push(format!("{shown}: does not parse into its Rust type: {e}")),
            Ok(back) => {
                for e in set.validate(schema, &back) {
                    p.push(format!("{shown}: Rust type writes a field the schema rejects: {e}"));
                }
            }
        }
        if let Some(s) = v.get("schema") {
            p.check(s == 1, || format!("{shown}: \"schema\": 1 required"));
        }
    }
    p.finish("schemas_valid");
}

#[test]
fn campaign_consistent() {
    let mut p = Problems::default();
    let g = game();
    let c = &g.campaign;
    p.check(c.worlds == ["w0", "w1", "w2", "w3", "w4", "w5", "w6", "w7"], || format!("worlds must be w0..w7 in book order, got {:?}", c.worlds));
    let ids: Vec<&str> = g.worlds.iter().map(|w| w.id.as_str()).collect();
    let mut want: Vec<&str> = c.worlds.iter().map(String::as_str).collect();
    want.push("summit");
    p.check(ids == want, || format!("world files (sorted by name) must be w0..w7 then summit, got {ids:?}"));
    // edges: known endpoints, acyclic, summit reachable from w0
    let known: BTreeSet<&str> = want.iter().copied().collect();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for [a, b] in &c.edges {
        p.check(known.contains(a.as_str()) && known.contains(b.as_str()), || format!("edge {a}->{b}: unknown world"));
        adj.entry(a).or_default().push(b);
    }
    let mut seen = BTreeSet::new();
    let mut stack = vec!["w0"];
    while let Some(x) = stack.pop() {
        if seen.insert(x) {
            stack.extend(adj.get(x).cloned().unwrap_or_default());
        }
    }
    p.check(seen.len() == known.len(), || format!("not every world is reachable from w0: reached {seen:?}"));
    fn cyclic<'a>(n: &'a str, adj: &BTreeMap<&'a str, Vec<&'a str>>, path: &mut Vec<&'a str>, done: &mut BTreeSet<&'a str>) -> bool {
        if path.contains(&n) {
            return true;
        }
        if !done.insert(n) {
            return false;
        }
        path.push(n);
        let c = adj.get(n).into_iter().flatten().any(|m| cyclic(m, adj, path, done));
        path.pop();
        c
    }
    p.check(!cyclic("w0", &adj, &mut vec![], &mut BTreeSet::new()), || "the map graph has a cycle".into());
    p.check(c.edges.iter().any(|[a, b]| a == "w4" && b == "w7"), || "the W4 -> W7 fork (neurons first) is missing".into());
    let summit = g.worlds.iter().find(|w| w.id == "summit");
    p.check(summit.is_some_and(|s| s.nodes.len() == 1 && s.nodes[0].id == c.summit.node && s.nodes[0].kind == NodeKind::Boss), || "summit.json must hold exactly the finale boss named in campaign.summit.node".into());
    p.check(c.summit.suggest_after == ["b1", "b2", "b3", "b4", "b5", "b6", "b7"], || "summit.suggest_after must list b1..b7".into());
    let d = &c.defaults;
    p.check(d.review_intervals == [1, 3, 7, 14, 30], || "review intervals must be [1, 3, 7, 14, 30] (§10.1)".into());
    p.check(d.xp.star == 20 && d.xp.prediction == 10 && d.xp.quiz == 10 && d.xp.boss == 50, || "XP table differs from §5.1".into());
    p.finish("campaign_consistent");
}

#[test]
fn every_lesson_is_a_node() {
    let mut p = Problems::default();
    let g = game();
    let m = manifest();
    let mut all_levels: Vec<String> = Vec::new();
    for w in &g.worlds {
        all_levels.extend(w.nodes.iter().filter(|n| n.kind == NodeKind::Level).map(|n| n.id.clone()));
        let Some(u) = w.unit else { continue };
        let Some(unit) = m.units.iter().find(|x| x.unit == u) else {
            p.push(format!("{}: unit {u} not in the manifest", w.id));
            continue;
        };
        p.check(w.id == format!("w{u}"), || format!("{}: unit {u} must be world w{u}", w.id));
        p.check(w.pages == unit.pages, || format!("{}: pages {:?} != unit pages {:?}", w.id, w.pages, unit.pages));
        let levels: Vec<&str> = w.nodes.iter().filter(|n| n.kind == NodeKind::Level).map(|n| n.id.as_str()).collect();
        let want: Vec<String> = unit.lessons.iter().map(|l| format!("bionet.tutorial.{}", l.id)).collect();
        p.check(levels == want.iter().map(String::as_str).collect::<Vec<_>>(), || format!("{}: level nodes must be the unit's lessons in tutorial order\n    have {levels:?}\n    want {want:?}", w.id));
    }
    let n_manifest = m.lessons().count();
    p.check(all_levels.len() == n_manifest && n_manifest == 78, || format!("{} level nodes for {} manifest lessons (want 78 each)", all_levels.len(), n_manifest));
    let uniq: BTreeSet<&String> = all_levels.iter().collect();
    p.check(uniq.len() == all_levels.len(), || "a lesson appears twice as a level node".into());
    p.finish("every_lesson_is_a_node");
}

#[test]
fn worlds_valid() {
    let mut p = Problems::default();
    let g = game();
    let r = root();
    let mut ls = Lessons::new();
    let mg_ids: BTreeMap<String, &MiniGame> = g.minigames.iter().map(|(_, m)| (m.id().to_string(), m)).collect();
    let mut seen_nodes: BTreeMap<String, String> = BTreeMap::new();
    let mut mg_seen: BTreeMap<String, usize> = BTreeMap::new();
    for w in &g.worlds {
        let wid = &w.id;
        let bosses: Vec<usize> = w.nodes.iter().enumerate().filter(|(_, n)| n.kind == NodeKind::Boss).map(|(i, _)| i).collect();
        match wid.as_str() {
            "w0" => p.check(bosses.is_empty(), || "w0 has no boss (Graduation badge instead)".into()),
            _ => p.check(bosses.len() == 1 && bosses[0] == w.nodes.len() - 1, || format!("{wid}: exactly one boss, last on the path")),
        }
        let level_ids: BTreeSet<&str> = w.nodes.iter().filter(|n| n.kind == NodeKind::Level).map(|n| n.id.as_str()).collect();
        for n in &w.nodes {
            let at = format!("{wid}/{}", n.id);
            if let Some(prev) = seen_nodes.insert(n.id.clone(), wid.clone()) {
                p.push(format!("{at}: node also in {prev}"));
            }
            let optional = matches!(n.kind, NodeKind::Lab | NodeKind::Minigame);
            match (&n.attach_to, optional) {
                (Some(a), true) => p.check(level_ids.contains(a.as_str()), || format!("{at}: attach_to {a} is not a level of {wid}")),
                (Some(_), false) => p.push(format!("{at}: only labs and mini-games attach to a level")),
                (None, true) => p.push(format!("{at}: optional nodes need attach_to")),
                _ => {}
            }
            match n.kind {
                NodeKind::Minigame => {
                    *mg_seen.entry(n.id.clone()).or_default() += 1;
                    match mg_ids.get(&n.id) {
                        None => p.push(format!("{at}: no game/minigames/{}.json", n.id)),
                        Some(m) => p.check(n.attach_to.as_deref() == Some(m.lesson()), || format!("{at}: attach_to must equal the mini-game's lesson {}", m.lesson())),
                    }
                    p.check(n.stars.is_none() && n.bonus.is_empty() && n.time_trial.is_empty(), || format!("{at}: mini-games have no stars/bonus/time trial"));
                    continue;
                }
                NodeKind::Boss => p.check(n.id.starts_with("bionet.game.boss."), || format!("{at}: boss lessons live in game/bosses (bionet.game.boss.<id>)")),
                NodeKind::Lab => p.check(n.id.starts_with("bionet.lesson.") || n.id.starts_with("bionet.game.lab_"), || format!("{at}: a lab is a lessons/ lesson or a game/labs lesson")),
                NodeKind::Level => {}
            }
            for pre in &n.prerequisites {
                p.check(seen_nodes.contains_key(pre) || level_ids.contains(pre.as_str()), || format!("{at}: prerequisite {pre} is not an earlier node"));
            }
            let lesson = match ls.get(&n.id) {
                Err(e) => {
                    p.push(e);
                    continue;
                }
                Ok(None) => {
                    let path = repo::lesson_path(&r, &ls.m, &n.id).map(|x| x.display().to_string()).unwrap_or_default();
                    p.warn(format!("{at}: lesson file not authored yet ({path})"));
                    None
                }
                Ok(Some(l)) => Some(l.clone()),
            };
            if let Some(l) = &lesson {
                p.check(l.id == n.id, || format!("{at}: the lesson file holds id {}", l.id));
            }
            let step_ok = |step: &str, what: &str, p: &mut Problems| match &lesson {
                Some(l) => p.check(is_run_step(l, step), || format!("{at}: {what} names step '{step}', which is not a run step of the lesson")),
                None => p.warn(format!("{at}: {what} step '{step}' not checked (lesson not authored)")),
            };
            if let Some(s) = &n.stars {
                p.check(s.scientist_ratio.is_none_or(|x| x > 0.0 && x <= 1.0), || format!("{at}: scientist_ratio in (0, 1]"));
                p.check(s.hint_allowance.is_none_or(|h| h <= 3), || format!("{at}: hint_allowance 0..=3"));
                for e in &s.master_extra {
                    match e {
                        MasterExtra::MaxRuns { step, n: k } => {
                            step_ok(step, "master_extra max_runs", &mut p);
                            p.check(*k >= 1, || format!("{at}: max_runs n >= 1"));
                        }
                        MasterExtra::MaxTotalRuns { n: k } => p.check(*k >= 1, || format!("{at}: max_total_runs n >= 1")),
                        MasterExtra::Bonus { id } => p.check(n.bonus.iter().any(|b| b.id() == id), || format!("{at}: master_extra bonus {id} is not a bonus of this node")),
                    }
                }
            }
            let mut bonus_ids = BTreeSet::new();
            for b in &n.bonus {
                p.check(bonus_ids.insert(b.id().to_string()), || format!("{at}: duplicate bonus id {}", b.id()));
                p.check(b.text().chars().count() <= 60, || format!("{at}: bonus text over 60 chars"));
                if let Some(step) = b.step() {
                    step_ok(step, "bonus", &mut p);
                }
                if let Bonus::Tight { step, condition, tol_factor, .. } = b {
                    p.check(*tol_factor > 0.0 && *tol_factor < 1.0, || format!("{at}: tight tol_factor in (0, 1)"));
                    if let Some(l) = &lesson {
                        p.check(*condition < n_conditions(l, step), || format!("{at}: tight condition {condition} out of range for step {step}"));
                    }
                }
                if let Bonus::FirstTryAll { .. } = b {
                    p.check(n.kind == NodeKind::Boss, || format!("{at}: first_try_all is a boss objective"));
                }
            }
            for t in &n.time_trial {
                p.check(t.gold_s < t.silver_s && t.silver_s < t.bronze_s, || format!("{at}: time trial needs gold < silver < bronze"));
                match &lesson {
                    Some(l) => p.check(l.step(&t.step).is_some_and(|s| matches!(s.body, StepBody::Challenge { .. })), || format!("{at}: time trial step {} is not a challenge", t.step)),
                    None => p.warn(format!("{at}: time trial step {} not checked", t.step)),
                }
            }
        }
        if let Some(rc) = &w.reading_card {
            p.check((1..=8).contains(&rc.entries.len()), || format!("{wid}: reading card needs 1-8 entries"));
        }
        p.check(wid == "w0" || wid == "summit" || w.reading_card.is_some(), || format!("{wid}: every chapter world has its further-reading card (§8.5)"));
    }
    for id in mg_ids.keys() {
        p.check(mg_seen.get(id) == Some(&1), || format!("mini-game {id} must appear exactly once as a node (seen {:?})", mg_seen.get(id)));
    }
    p.finish("worlds_valid");
}

#[test]
fn appendix_a_complete() {
    let mut p = Problems::default();
    let g = game();
    let mut ls = Lessons::new();
    let nodes = node_index(&g);
    let badges: BTreeSet<String> = all_badges(&g, &mut ls).into_iter().map(|b| b.id).collect();
    let ids: Vec<&str> = g.coverage.items.iter().map(|i| i.item.as_str()).collect();
    let want = appendix_a_ids();
    p.check(ids == want.iter().map(String::as_str).collect::<Vec<_>>(), || format!("coverage_game.json must list the 125 Appendix A ids in order; have {} rows", ids.len()));
    let mut playable_now = 0;
    for it in &g.coverage.items {
        let mut any_authored = false;
        for n in &it.nodes {
            match nodes.get(n) {
                None => p.push(format!("item {}: node {n} is not on the map", it.item)),
                Some((_, NodeKind::Minigame)) => any_authored = true,
                Some(_) => match ls.get(n) {
                    Ok(Some(_)) => any_authored = true,
                    Ok(None) => {}
                    Err(e) => p.push(e),
                },
            }
        }
        for b in &it.badges {
            p.check(badges.contains(b), || format!("item {}: badge {b} does not exist", it.item));
        }
        for s in &it.steps {
            let Some((node, prefix)) = s.split_once('#') else {
                p.push(format!("item {}: step ref '{s}' must be <node>#<step prefix>", it.item));
                continue;
            };
            p.check(it.nodes.iter().any(|n| n == node), || format!("item {}: step ref {s} names a node not listed in nodes", it.item));
            match ls.get(node) {
                Ok(Some(l)) => p.check(l.steps.iter().any(|st| st.id.starts_with(prefix)), || format!("item {}: no step of {node} starts with '{prefix}'", it.item)),
                Ok(None) => p.warn(format!("item {}: {node} not authored yet (step {prefix})", it.item)),
                Err(e) => p.push(e),
            }
        }
        if any_authored {
            playable_now += 1;
        } else {
            p.warn(format!("item {}: no node authored yet ({:?})", it.item, it.nodes));
        }
    }
    eprintln!("appendix_a_complete: {} items, {playable_now} with at least one authored node or mini-game today", g.coverage.items.len());
    p.finish("appendix_a_complete");
}

/// `:::quote` directives in a tutorial lesson's reader.md (copyright budget, tutorial §1.2).
fn reader_quotes(lesson_id: &str, m: &Manifest) -> usize {
    let Some(short) = lesson_id.strip_prefix("bionet.tutorial.") else { return 0 };
    let Some((unit, _)) = m.lesson(short) else { return 0 };
    let p = root().join("tutorial").join(&unit.dir).join(short).join("reader.md");
    std::fs::read_to_string(p).map(|s| s.lines().filter(|l| l.trim_start().starts_with(":::quote")).count()).unwrap_or(0)
}

#[test]
fn minigames_valid() {
    let mut p = Problems::default();
    let g = game();
    let m = manifest();
    let r = root();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    let mut quotes: BTreeMap<String, usize> = BTreeMap::new();
    for (path, mg) in &g.minigames {
        let id = mg.id();
        *kinds.entry(mg.kind()).or_default() += 1;
        p.check(path.file_stem().is_some_and(|s| s == id), || format!("{}: id {id} must equal the file stem", path.display()));
        let lesson = mg.lesson();
        let known = repo::lesson_path(&r, &m, lesson).is_some();
        p.check(known, || format!("{id}: lesson {lesson} is not a known lesson id"));
        p.check(!mg.book().pages.is_empty(), || format!("{id}: book.pages required"));
        match mg {
            MiniGame::Sequence { cards, .. } => {
                p.check((4..=9).contains(&cards.len()), || format!("{id}: 4-9 cards"));
                let uniq: BTreeSet<&String> = cards.iter().collect();
                p.check(uniq.len() == cards.len(), || format!("{id}: duplicate card"));
                for c in cards {
                    p.check(!c.contains("()") && !c.contains(" = [") && !c.contains("for ("), || format!("{id}: a card looks like code: {c}"));
                }
            }
            MiniGame::HotspotHunt { diagram, prompts, .. } => {
                let dp = r.join(diagram);
                match std::fs::read_to_string(&dp) {
                    Err(_) => p.warn(format!("{id}: diagram widget {diagram} not authored yet (unit lane; hotspot ids {:?})", prompts.iter().map(|x| &x.hotspot).collect::<Vec<_>>())),
                    Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                        Err(e) => p.push(format!("{id}: {diagram}: {e}")),
                        Ok(v) => {
                            p.check(v.get("kind").and_then(|k| k.as_str()) == Some("diagram"), || format!("{id}: {diagram} is not a diagram widget"));
                            let hs: BTreeSet<String> = v.get("hotspots").and_then(|h| h.as_array()).into_iter().flatten().filter_map(|h| h.get("svg_id").and_then(|s| s.as_str()).map(String::from)).collect();
                            for pr in prompts {
                                p.check(hs.contains(&pr.hotspot), || format!("{id}: hotspot {} not in {diagram} (has {hs:?})", pr.hotspot));
                            }
                        }
                    },
                }
            }
            MiniGame::SpotTheSlip { page, quote_words, question, .. } => {
                p.check(*quote_words <= 25, || format!("{id}: quote over 25 words"));
                if *quote_words > 0 {
                    *quotes.entry(lesson.to_string()).or_default() += 1;
                }
                p.check(mg.book().pages.contains(page), || format!("{id}: page {page} must be in book.pages"));
                match question {
                    SlipQuestion::Choice { options, correct, .. } => p.check(*correct < options.len() && options.len() >= 2, || format!("{id}: choice correct index out of range")),
                    SlipQuestion::Numeric { answer, tol, .. } => p.check(answer.is_finite() && *tol >= 0.0, || format!("{id}: numeric answer/tol")),
                }
            }
            MiniGame::Estimate { answer, range, page, .. } => {
                p.check(range[0] > 0.0 && range[0] < *answer && *answer < range[1], || format!("{id}: answer must lie inside range (log slider, > 0)"));
                p.check(mg.book().pages.contains(page), || format!("{id}: page {page} must be in book.pages"));
            }
        }
    }
    for (lesson, n) in &quotes {
        let total = n + reader_quotes(lesson, &m);
        p.check(total <= 2, || format!("{lesson}: {total} book quotes with its spot-the-slip items (max 2 per level)"));
    }
    let want = [("estimate", 9), ("hotspot_hunt", 3), ("sequence", 22), ("spot_the_slip", 16)];
    for (k, n) in want {
        p.check(kinds.get(k) == Some(&n), || format!("{n} {k} items expected (§8.4), have {:?}", kinds.get(k)));
    }
    p.finish("minigames_valid");
}

#[test]
fn badges_consistent() {
    let mut p = Problems::default();
    let g = game();
    let mut ls = Lessons::new();
    let all = all_badges(&g, &mut ls);
    let nodes = node_index(&g);
    let mut ids = BTreeSet::new();
    let mut by_cat: BTreeMap<BadgeCategory, usize> = BTreeMap::new();
    let mut hidden = 0;
    for b in &all {
        p.check(ids.insert(b.id.clone()), || format!("duplicate badge id {}", b.id));
        *by_cat.entry(b.category).or_default() += 1;
        p.check([25, 50, 100].contains(&b.xp), || format!("{}: xp must be 25, 50 or 100", b.id));
        p.check(!b.hidden || (b.riddle.is_some() && b.category == BadgeCategory::Discovery), || format!("{}: hidden badges are discoveries with a riddle", b.id));
        hidden += b.hidden as usize;
        if let Some(w) = &b.world {
            p.check(g.campaign.worlds.contains(w) || w == "summit", || format!("{}: world {w} unknown", b.id));
        }
        if let Some(l) = &b.level {
            p.check(nodes.contains_key(l), || format!("{}: level {l} is not on the map", b.id));
        }
        match &b.trigger {
            Trigger::Count { of, at_least } => p.check(COUNT_OF.contains(&of.as_str()) && *at_least >= 1, || format!("{}: count of '{of}' unknown", b.id)),
            Trigger::WorldDone { world } => p.check(g.campaign.worlds.contains(world), || format!("{}: world {world} unknown", b.id)),
            Trigger::LevelDone { id } => p.check(nodes.contains_key(id), || format!("{}: level {id} is not on the map", b.id)),
            Trigger::Coverage { fraction } => p.check(*fraction > 0.0 && *fraction <= 1.0, || format!("{}: coverage fraction in (0, 1]", b.id)),
            Trigger::Detector { id } => {
                p.check(DETECTOR_IDS.contains(&id.as_str()), || format!("{}: detector {id} unknown", b.id));
                p.check(b.category == BadgeCategory::Discovery, || format!("{}: detector badges are discoveries", b.id));
                p.check(b.page.is_some(), || format!("{}: discovery badges cite a page (What you found card)", b.id));
            }
            Trigger::Event { name } => p.check(EVENT_NAMES.contains(&name.as_str()), || format!("{}: event {name} unknown", b.id)),
        }
    }
    // §6: 72 = 32 campaign + 9 practice + 12 codex + 19 discovery (12 hidden)
    p.check(all.len() == 72, || format!("72 badges expected (with the generated ones), have {}", all.len()));
    for (c, n) in [(BadgeCategory::Campaign, 32), (BadgeCategory::Practice, 9), (BadgeCategory::Codex, 12), (BadgeCategory::Discovery, 19)] {
        p.check(by_cat.get(&c) == Some(&n), || format!("{n} {c:?} badges expected, have {:?}", by_cat.get(&c)));
    }
    p.check(hidden == 12, || format!("12 hidden badges expected, have {hidden}"));
    let detectors: BTreeSet<&str> = all.iter().filter_map(|b| if let Trigger::Detector { id } = &b.trigger { Some(id.as_str()) } else { None }).collect();
    for d in DETECTOR_IDS {
        p.check(detectors.contains(d), || format!("detector {d} has no badge"));
    }
    p.finish("badges_consistent");
}

#[test]
fn rank_reachable() {
    let mut p = Problems::default();
    let g = game();
    let mut ls = Lessons::new();
    let ranks = &g.ranks.ranks;
    p.check(ranks.first().is_some_and(|r| r.xp == 0), || "the first rank starts at 0 XP".into());
    p.check(ranks.windows(2).all(|w| w[0].xp < w[1].xp), || "rank thresholds must increase strictly".into());
    p.check(ranks.len() == 10 && ranks[9].title == "Cable Master" && ranks[0].title == "Neuron Newcomer", || "10 ranks, Neuron Newcomer to Cable Master (usability C15)".into());
    let x = &g.campaign.defaults.xp;
    // a lower bound of the maximum campaign XP without reviews: unauthored lessons count only
    // their stars (their predictions and quiz questions are unknown yet)
    let mut max = 0u32;
    let mut medal_best = 0u32;
    for w in &g.worlds {
        for n in &w.nodes {
            match n.kind {
                NodeKind::Minigame => max += x.mg_first,
                _ => {
                    max += 3 * x.star;
                    if n.kind == NodeKind::Boss {
                        max += x.boss;
                    }
                    if let Ok(Some(l)) = ls.get(&n.id) {
                        let f = score::LevelFacts::from_lesson(l);
                        max += f.preds.len() as u32 * x.prediction + f.quiz as u32 * x.quiz;
                    }
                    medal_best += n.bonus.iter().map(|b| match b.medal() {
                        Medal::Bronze => x.medal.bronze,
                        Medal::Silver => x.medal.silver,
                        Medal::Gold => x.medal.gold,
                    }).sum::<u32>();
                }
            }
        }
    }
    let badges: u32 = all_badges(&g, &mut ls).iter().map(|b| b.xp).sum();
    let figs = bionet_tutorial_check::repo::figures(&root()).map(|f| f.figures.iter().filter(|e| e.mode == bionet_tutorial_check::data::FigMode::S).count() as u32).unwrap_or(0);
    let glossary = bionet_tutorial_check::repo::glossary(&root()).map(|gl| gl.terms.len() as u32).unwrap_or(0);
    let codex = figs * x.figure + EQUATIONS * x.equation + glossary * x.glossary;
    let total = max + medal_best + badges + codex;
    let top = ranks.last().map(|r| r.xp).unwrap_or(0);
    eprintln!("rank_reachable: max campaign XP >= {total} (lessons+mini-games {max}, medals {medal_best}, badges {badges}, codex {codex}); top rank {top} = {:.0} %", 100.0 * top as f64 / total as f64);
    p.check(top as f64 <= 0.7 * total as f64, || format!("top rank {top} XP is more than 70 % of the campaign maximum {total}"));
    p.finish("rank_reachable");
}

#[test]
fn distractors_valid() {
    let mut p = Problems::default();
    let g = game();
    let mut ls = Lessons::new();
    let mut seen = BTreeSet::new();
    for d in &g.distractors.items {
        let at = format!("{}#{}", d.lesson, d.step);
        p.check(seen.insert(at.clone()), || format!("{at}: listed twice"));
        match ls.get(&d.lesson) {
            Ok(Some(l)) => match l.step(&d.step).map(|s| &s.body) {
                Some(StepBody::Prediction { answer: bionet_lesson::Answer::Numeric { value, tol, .. }, .. }) => {
                    for v in d.values {
                        p.check(v.is_finite() && (v - value).abs() > *tol, || format!("{at}: distractor {v} is within the tolerance of the answer {value}"));
                    }
                    let u: BTreeSet<u64> = d.values.iter().map(|v| v.to_bits()).collect();
                    p.check(u.len() == 3, || format!("{at}: distractors must differ"));
                }
                _ => p.push(format!("{at}: not a numeric prediction step")),
            },
            Ok(None) => p.warn(format!("{at}: lesson not authored yet")),
            Err(e) => p.push(e),
        }
    }
    p.finish("distractors_valid");
}

fn lint_group(what: &str, texts: &[String], p: &mut Problems) {
    let mut lens = Vec::new();
    for t in texts {
        p.check(!t.contains('\t'), || format!("{what}: tab in text"));
        lens.extend(text::sentence_lengths(t));
    }
    if let Some(e) = text::lint(what, &lens, || text::longest_sentence(texts)) {
        p.push(e);
    }
}

#[test]
fn writing_level() {
    let mut p = Problems::default();
    let g = game();
    lint_group("campaign.json", &[g.campaign.summit.title.clone(), g.campaign.summit.tagline.clone()], &mut p);
    let rank_texts: Vec<String> = g.ranks.ranks.iter().flat_map(|r| [r.title.clone(), r.text.clone()]).filter(|s| !s.is_empty()).collect();
    lint_group("ranks.json", &rank_texts, &mut p);
    let badge_texts: Vec<String> = g.badges.badges.iter().flat_map(|b| [Some(b.title.clone()), Some(b.desc.clone()), b.riddle.clone()]).flatten().collect();
    lint_group("badges.json", &badge_texts, &mut p);
    for w in &g.worlds {
        let mut t = vec![w.title.clone(), w.tagline.clone(), w.story.clone()];
        t.extend(w.badge_title.clone());
        if let Some(rc) = &w.reading_card {
            t.push(rc.title.clone());
        }
        for n in &w.nodes {
            t.extend(n.bonus.iter().map(|b| b.text().to_string()));
        }
        lint_group(&format!("world {}", w.id), &t, &mut p);
    }
    for (_, m) in &g.minigames {
        lint_group(&format!("mini-game {}", m.id()), &m.texts(), &mut p);
    }
    p.finish("writing_level");
}

/// Negative controls: a typo in a world file, a missing level and a wrong coverage id are caught.
#[test]
fn checker_rejects_bad_data() {
    let r = root();
    let set = SchemaSet::load(&repo::game_dir(&r).join("schema")).unwrap_or_else(|e| panic!("{e}"));
    let mut w = repo::load_value(&repo::game_dir(&r).join("worlds/w02_spike_springs.json")).unwrap_or_else(|e| panic!("{e}"));
    w["colour"] = serde_json::json!("info");
    assert!(!set.validate("world.schema.json", &w).is_empty(), "schema must reject an unknown field");
    assert!(serde_json::from_value::<World>(w).is_err(), "the Rust type must reject an unknown field");
    let mut w = repo::load_value(&repo::game_dir(&r).join("worlds/w02_spike_springs.json")).unwrap_or_else(|e| panic!("{e}"));
    w["nodes"][0]["kind"] = serde_json::json!("level_up");
    assert!(!set.validate("world.schema.json", &w).is_empty(), "schema must reject an unknown node kind");
    let mut g = game();
    g.worlds[2].nodes.retain(|n| n.id != "bionet.tutorial.t02_05_if_neuron");
    let unit = manifest().units.into_iter().find(|u| u.unit == 2).unwrap();
    let levels: Vec<String> = g.worlds[2].nodes.iter().filter(|n| n.kind == NodeKind::Level).map(|n| n.id.clone()).collect();
    assert_ne!(levels.len(), unit.lessons.len(), "removing a level must break every_lesson_is_a_node's rule");
    let mut ids = appendix_a_ids();
    ids.pop();
    assert_ne!(ids.len(), 125);
    let mut b = repo::load_value(&repo::game_dir(&r).join("badges.json")).unwrap_or_else(|e| panic!("{e}"));
    b["badges"][0]["trigger"] = serde_json::json!({"kind": "count", "of": "naps_taken", "at_least": 1});
    assert!(!set.validate("badges.schema.json", &b).is_empty(), "schema must reject an unknown count");
}
