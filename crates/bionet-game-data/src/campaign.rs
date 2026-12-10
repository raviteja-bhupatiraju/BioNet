//! The campaign resolved against the lessons the app has: worlds, nodes with titles, numbers and
//! suggested prerequisites; node states (section 3.3, computed, never stored). Soft locks never block.
use crate::data::{GameData, NodeKind, NodeSpec, ReadingCard};
use crate::profile::GameProfile;
use crate::score::StarMeta;
use std::collections::BTreeSet;

/// What the app knows about a lesson id (tutorial manifest, lesson file).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LessonInfo {
    pub title: String,
    /// Suggested prerequisites from the tutorial manifest (lesson ids).
    pub prerequisites: Vec<String>,
    pub pages: Option<(u32, u32)>,
    pub steps: usize,
    /// Estimated play time (tutorial.json `minutes`, optional field G-Q6).
    pub minutes: Option<u32>,
    pub learning_goals: Vec<String>,
}

impl LessonInfo {
    /// `about {2 x steps} min` when the manifest gives none.
    pub fn minutes_or_estimate(&self) -> u32 {
        self.minutes.unwrap_or((2 * self.steps) as u32).max(1)
    }
}

/// Same computation as tutorial section 10.8 (provided by L-tutorial-ui's `lesson_availability`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Availability {
    #[default]
    Available,
    NeedsJulia,
    ComingSoon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeState {
    Done,
    UpNext,
    Suggested,
    Later,
    ComingSoon,
    NeedsJulia,
}

impl NodeState {
    pub fn name(self) -> &'static str {
        match self {
            NodeState::Done => "done",
            NodeState::UpNext => "up next",
            NodeState::Suggested => "suggested",
            NodeState::Later => "later",
            NodeState::ComingSoon => "coming soon",
            NodeState::NeedsJulia => "needs the full engine",
        }
    }
    /// Only technical blocks stop play (G-D3).
    pub fn playable(self) -> bool {
        !matches!(self, NodeState::ComingSoon | NodeState::NeedsJulia)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CNode {
    pub id: String,
    pub kind: NodeKind,
    pub world: String,
    pub attach_to: Option<String>,
    pub title: String,
    /// 1-based level number inside the world (levels only; 0 otherwise).
    pub number: usize,
    /// Suggested prerequisites: every group needs one done node (soft lock only).
    pub prereqs: Vec<Vec<String>>,
    pub spec: NodeSpec,
    pub info: Option<LessonInfo>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CWorld {
    pub id: String,
    pub unit: Option<u8>,
    pub title: String,
    pub tagline: String,
    pub story: String,
    pub color: String,
    pub icon: String,
    pub pages: Option<[u32; 2]>,
    pub badge_title: Option<String>,
    pub reading_card: Option<ReadingCard>,
    pub nodes: Vec<CNode>,
}

impl CWorld {
    pub fn boss(&self) -> Option<&CNode> {
        self.nodes.iter().find(|n| n.kind == NodeKind::Boss)
    }
    pub fn levels(&self) -> impl Iterator<Item = &CNode> {
        self.nodes.iter().filter(|n| n.kind == NodeKind::Level)
    }
    pub fn main_path(&self) -> impl Iterator<Item = &CNode> {
        self.nodes.iter().filter(|n| n.kind.is_main())
    }
    /// Cleared = every tutorial level and the boss done (labs and mini-games not needed).
    pub fn done(&self, p: &GameProfile) -> bool {
        let mut main = self.main_path().peekable();
        main.peek().is_some() && main.all(|n| p.level_done(&n.id))
    }
    /// (earned, max) stars of its tutorial levels and boss.
    pub fn stars(&self, p: &GameProfile) -> (u32, u32) {
        let main: Vec<&CNode> = self.main_path().collect();
        (main.iter().map(|n| p.best_stars(&n.id) as u32).sum(), 3 * main.len() as u32)
    }
    pub fn is_summit(&self) -> bool {
        self.id == "summit"
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Campaign {
    pub worlds: Vec<CWorld>,
    pub edges: Vec<[String; 2]>,
}

/// Boss short id: `bionet.game.boss.b1_calm_cortex` -> `b1`, `...finale_model_chooser` -> `finale`;
/// other lesson ids (fixtures) use the world id.
pub fn boss_short_id(lesson: &str, world: &str) -> String {
    match lesson.strip_prefix("bionet.game.boss.") {
        Some(rest) => rest.split('_').next().unwrap_or(rest).to_string(),
        None => world.to_string(),
    }
}

fn node_done(p: &GameProfile, n: &CNode) -> bool {
    match n.kind {
        NodeKind::Minigame => p.minigames.get(&n.id).is_some_and(|m| m.solved),
        _ => p.level_done(&n.id),
    }
}

impl Campaign {
    /// Resolve the worlds of `data`. `info` describes lesson ids the app knows (None = not shipped).
    pub fn build(data: &GameData, info: &dyn Fn(&str) -> Option<LessonInfo>) -> Campaign {
        let mut worlds: Vec<CWorld> = data
            .worlds
            .iter()
            .map(|w| {
                let mut k = 0;
                let nodes = w
                    .nodes
                    .iter()
                    .map(|n| {
                        let number = if n.kind == NodeKind::Level {
                            k += 1;
                            k
                        } else {
                            0
                        };
                        let li = if n.kind.is_lesson() { info(&n.id) } else { None };
                        let title = match (n.kind, &li) {
                            (_, Some(i)) if !i.title.is_empty() => i.title.clone(),
                            (NodeKind::Minigame, _) => data.minigames.get(&n.id).map(|m| m.title().to_string()).unwrap_or_else(|| n.id.clone()),
                            _ => n.id.rsplit('.').next().unwrap_or(&n.id).replace('_', " "),
                        };
                        CNode { id: n.id.clone(), kind: n.kind, world: w.id.clone(), attach_to: n.attach_to.clone(), title, number, prereqs: vec![], spec: n.clone(), info: li }
                    })
                    .collect();
                CWorld {
                    id: w.id.clone(),
                    unit: w.unit,
                    title: w.title.clone(),
                    tagline: w.tagline.clone(),
                    story: w.story.clone(),
                    color: w.color.clone(),
                    icon: w.icon.clone(),
                    pages: w.pages,
                    badge_title: w.badge_title.clone(),
                    reading_card: w.reading_card.clone(),
                    nodes,
                }
            })
            .collect();
        // The summit from campaign.json when there is no world file for it.
        if let Some(s) = data.campaign.as_ref().and_then(|c| c.summit.as_ref()) {
            if !worlds.iter().any(|w| w.is_summit()) {
                let li = info(&s.node);
                let spec = NodeSpec { id: s.node.clone(), kind: NodeKind::Boss, attach_to: None, stars: None, bonus: vec![], time_trial: vec![], prerequisites: vec![] };
                let title = li.as_ref().map(|i| i.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| s.title.clone());
                worlds.push(CWorld {
                    id: "summit".into(),
                    unit: None,
                    title: s.title.clone(),
                    tagline: s.tagline.clone(),
                    story: String::new(),
                    color: "accent".into(),
                    icon: "crown".into(),
                    pages: None,
                    badge_title: None,
                    reading_card: None,
                    nodes: vec![CNode { id: s.node.clone(), kind: NodeKind::Boss, world: "summit".into(), attach_to: None, title, number: 0, prereqs: vec![], spec, info: li }],
                });
            }
        }
        let edges = data.campaign.as_ref().map(|c| c.edges.clone()).unwrap_or_default();
        let suggest_after: Vec<String> = data.campaign.as_ref().and_then(|c| c.summit.as_ref()).map(|s| s.suggest_after.clone()).unwrap_or_default();
        let mut c = Campaign { worlds, edges };
        c.resolve_prereqs(&suggest_after);
        c
    }

    fn predecessors(&self, wi: usize) -> Vec<usize> {
        let id = &self.worlds[wi].id;
        let from_edges: Vec<usize> = self.edges.iter().filter(|[_, b]| b == id).filter_map(|[a, _]| self.worlds.iter().position(|w| w.id == *a)).collect();
        if !from_edges.is_empty() || !self.edges.is_empty() {
            from_edges
        } else if wi > 0 {
            vec![wi - 1]
        } else {
            vec![]
        }
    }

    fn resolve_prereqs(&mut self, suggest_after: &[String]) {
        let all_bosses: Vec<(String, String)> = self.worlds.iter().filter_map(|w| w.boss().map(|b| (boss_short_id(&b.id, &w.id), b.id.clone()))).collect();
        for wi in 0..self.worlds.len() {
            let preds = self.predecessors(wi);
            let entry: Vec<String> = preds
                .iter()
                .flat_map(|&p| {
                    let w = &self.worlds[p];
                    let mut v: Vec<String> = w.levels().last().map(|n| n.id.clone()).into_iter().collect();
                    v.extend(w.boss().map(|b| b.id.clone()));
                    v
                })
                .collect();
            let levels: Vec<String> = self.worlds[wi].levels().map(|n| n.id.clone()).collect();
            let summit = self.worlds[wi].is_summit();
            let mut prev_level: Option<String> = None;
            for n in self.worlds[wi].nodes.iter_mut() {
                n.prereqs = match n.kind {
                    NodeKind::Level => {
                        let from_manifest: Vec<Vec<String>> = n.info.as_ref().map(|i| i.prerequisites.iter().map(|p| vec![p.clone()]).collect()).unwrap_or_default();
                        if !from_manifest.is_empty() {
                            from_manifest
                        } else if let Some(p) = &prev_level {
                            vec![vec![p.clone()]]
                        } else if !entry.is_empty() {
                            vec![entry.clone()]
                        } else {
                            vec![]
                        }
                    }
                    NodeKind::Boss if summit => all_bosses
                        .iter()
                        .filter(|(short, id)| *id != n.id && (suggest_after.is_empty() || suggest_after.contains(short)))
                        .map(|(_, id)| vec![id.clone()])
                        .collect(),
                    NodeKind::Boss => levels.iter().map(|l| vec![l.clone()]).collect(),
                    NodeKind::Lab | NodeKind::Minigame => n.spec.prerequisites.iter().map(|p| vec![p.clone()]).collect(),
                };
                if n.kind == NodeKind::Level {
                    prev_level = Some(n.id.clone());
                }
            }
        }
    }

    pub fn world(&self, id: &str) -> Option<&CWorld> {
        self.worlds.iter().find(|w| w.id == id)
    }

    pub fn node(&self, id: &str) -> Option<(&CWorld, &CNode)> {
        self.worlds.iter().find_map(|w| w.nodes.iter().find(|n| n.id == id).map(|n| (w, n)))
    }

    pub fn boss_ids(&self) -> BTreeSet<String> {
        self.worlds.iter().flat_map(|w| w.nodes.iter()).filter(|n| n.kind == NodeKind::Boss).map(|n| n.id.clone()).collect()
    }

    pub fn star_meta(&self, lesson: &str, d: &crate::data::Defaults) -> StarMeta {
        StarMeta::resolve(self.node(lesson).map(|(_, n)| &n.spec), d)
    }

    /// The state of one node, ignoring `UpNext` (see `world_states`).
    pub fn node_state(&self, n: &CNode, p: &GameProfile, avail: &dyn Fn(&str) -> Availability) -> NodeState {
        if node_done(p, n) {
            return NodeState::Done;
        }
        if n.kind.is_lesson() {
            if n.info.is_none() {
                return NodeState::ComingSoon;
            }
            match avail(&n.id) {
                Availability::ComingSoon => return NodeState::ComingSoon,
                Availability::NeedsJulia => return NodeState::NeedsJulia,
                Availability::Available => {}
            }
        }
        let satisfied = n.prereqs.iter().all(|g| g.iter().any(|id| self.node(id).is_some_and(|(_, m)| node_done(p, m)) || p.level_done(id)));
        if satisfied {
            NodeState::Suggested
        } else {
            NodeState::Later
        }
    }

    /// States of every node of a world; the first suggested main-path node that is not done is `UpNext`.
    pub fn world_states(&self, w: &CWorld, p: &GameProfile, avail: &dyn Fn(&str) -> Availability) -> Vec<NodeState> {
        let mut v: Vec<NodeState> = w.nodes.iter().map(|n| self.node_state(n, p, avail)).collect();
        if let Some(i) = w.nodes.iter().zip(v.iter()).position(|(n, s)| n.kind.is_main() && *s == NodeState::Suggested) {
            v[i] = NodeState::UpNext;
        }
        v
    }

    /// First unmet prerequisite of a node (for "We suggest finishing X first.").
    pub fn missing_prereq(&self, n: &CNode, p: &GameProfile) -> Option<&CNode> {
        n.prereqs
            .iter()
            .find(|g| !g.iter().any(|id| p.level_done(id) || self.node(id).is_some_and(|(_, m)| node_done(p, m))))
            .and_then(|g| g.first())
            .and_then(|id| self.node(id).map(|(_, m)| m))
    }

    /// The next main-path node after `lesson` in path order (world by world) that is not done.
    pub fn next_after(&self, lesson: &str, p: &GameProfile) -> Option<&CNode> {
        let path: Vec<&CNode> = self.worlds.iter().flat_map(|w| w.main_path()).collect();
        let i = path.iter().position(|n| n.id == lesson)?;
        path.into_iter().skip(i + 1).find(|n| !p.level_done(&n.id))
    }

    /// Every lesson id with a node (levels, bosses, labs).
    pub fn lesson_ids(&self) -> Vec<String> {
        self.worlds.iter().flat_map(|w| w.nodes.iter()).filter(|n| n.kind.is_lesson()).map(|n| n.id.clone()).collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::profile::LevelRecord;

    pub(crate) fn practice_data() -> GameData {
        GameData::load(&[
            ("campaign.json".into(), include_str!("../testdata/practice_campaign.json").into()),
            ("worlds/practice.json".into(), include_str!("../testdata/practice_world.json").into()),
            ("badges.json".into(), include_str!("../testdata/badges.json").into()),
            ("ranks.json".into(), include_str!("../testdata/ranks.json").into()),
            ("minigames/mg_seq_fig2_10.json".into(), include_str!("../testdata/mg_seq_fig2_10.json").into()),
        ])
    }

    fn two_worlds() -> GameData {
        let w = |id: &str, nodes: &str| format!(r#"{{"id":"{id}","title":"{id}","color":"info","icon":"bolt","nodes":[{nodes}]}}"#);
        GameData::load(&[
            ("campaign.json".into(), r#"{"worlds":["w1","w2"],"edges":[["w1","w2"]]}"#.into()),
            ("worlds/w1.json".into(), w("w1", r#"{"id":"a","kind":"level"},{"id":"b","kind":"level"},{"id":"lab","kind":"lab","attach_to":"a"},{"id":"boss1","kind":"boss"}"#)),
            ("worlds/w2.json".into(), w("w2", r#"{"id":"c","kind":"level"},{"id":"d","kind":"level"},{"id":"js","kind":"level"},{"id":"missing","kind":"level"}"#)),
        ])
    }

    fn info(id: &str) -> Option<LessonInfo> {
        (id != "missing").then(|| LessonInfo { title: format!("T {id}"), steps: 5, ..Default::default() })
    }

    #[test]
    fn prereqs_and_states() {
        let d = two_worlds();
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        let c = Campaign::build(&d, &info);
        let (_, b) = c.node("b").unwrap();
        assert_eq!(b.prereqs, vec![vec!["a".to_string()]]);
        assert_eq!(b.number, 2);
        let (_, boss) = c.node("boss1").unwrap();
        assert_eq!(boss.prereqs.len(), 2);
        let (_, cn) = c.node("c").unwrap();
        assert_eq!(cn.prereqs, vec![vec!["b".to_string(), "boss1".to_string()]], "previous world's last level or boss");
        let avail = |id: &str| if id == "js" { Availability::NeedsJulia } else { Availability::Available };
        let mut p = GameProfile::default();
        let w1 = c.world("w1").unwrap();
        let s = c.world_states(w1, &p, &avail);
        assert_eq!(s, vec![NodeState::UpNext, NodeState::Later, NodeState::Suggested, NodeState::Later]);
        p.levels.insert("a".into(), LevelRecord { best_stars: 2, ..Default::default() });
        let s = c.world_states(w1, &p, &avail);
        assert_eq!(s, vec![NodeState::Done, NodeState::UpNext, NodeState::Suggested, NodeState::Later]);
        assert_eq!(c.missing_prereq(&w1.nodes[3], &p).unwrap().id, "b");
        let w2 = c.world("w2").unwrap();
        let s = c.world_states(w2, &p, &avail);
        assert_eq!(s, vec![NodeState::Later, NodeState::Later, NodeState::NeedsJulia, NodeState::ComingSoon]);
        p.levels.insert("b".into(), LevelRecord { best_stars: 1, ..Default::default() });
        assert_eq!(c.world_states(w2, &p, &avail)[0], NodeState::UpNext, "last level of w1 is enough");
        assert!(NodeState::Later.playable() && !NodeState::ComingSoon.playable());
        assert_eq!(c.next_after("a", &p).unwrap().id, "boss1");
        assert_eq!(w1.stars(&p), (3, 9));
        assert!(!w1.done(&p));
    }

    #[test]
    fn summit_from_campaign() {
        let w = |id: &str, boss: &str| format!(r#"{{"id":"{id}","title":"{id}","color":"info","icon":"bolt","nodes":[{{"id":"l{id}","kind":"level"}},{{"id":"{boss}","kind":"boss"}}]}}"#);
        let d = GameData::load(&[
            ("campaign.json".into(), r#"{"worlds":["w1","w2"],"edges":[["w1","summit"],["w2","summit"]],"summit":{"node":"bionet.game.boss.finale_model_chooser","title":"The Summit","tagline":"t","suggest_after":["b1","b2"]}}"#.into()),
            ("worlds/w1.json".into(), w("w1", "bionet.game.boss.b1_x")),
            ("worlds/w2.json".into(), w("w2", "bionet.game.boss.b2_y")),
        ]);
        let c = Campaign::build(&d, &|_| Some(LessonInfo::default()));
        let s = c.world("summit").unwrap();
        assert_eq!(s.nodes[0].prereqs, vec![vec!["bionet.game.boss.b1_x".to_string()], vec!["bionet.game.boss.b2_y".to_string()]]);
        assert_eq!(boss_short_id("bionet.game.boss.finale_model_chooser", "summit"), "finale");
        assert_eq!(boss_short_id("bionet.lesson.06_wta", "practice"), "practice");
    }

    #[test]
    fn practice_fixture_resolves() {
        let d = practice_data();
        assert!(d.errors.is_empty(), "{:?}", d.errors);
        let c = Campaign::build(&d, &|id| Some(LessonInfo { title: id.into(), ..Default::default() }));
        let w = c.world("practice").unwrap();
        assert_eq!(w.levels().count(), 6);
        assert_eq!(w.boss().unwrap().id, "bionet.lesson.06_wta");
        assert_eq!(c.boss_ids().len(), 1);
    }
}
