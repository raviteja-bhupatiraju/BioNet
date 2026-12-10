//! Scripted persona playthrough of the practice world (docs/plans/game.md §16.3): the three
//! learners on the seven builtin lessons, scored with the real campaign defaults, ranks and
//! badges. Expected numbers: crates/bionet-game-check/fixtures/personas.json (the same table
//! L-game-app's `game::playthrough` must reproduce through the runner).
use crate::common::*;
use crate::structure::game;
use bionet_game_check::data::*;
use bionet_game_check::repo;
use bionet_game_check::score::{self, LevelFacts, Profile, Rules};
use std::collections::{BTreeMap, BTreeSet};

fn fixture() -> (World, PersonaFile) {
    let d = repo::fixtures_dir();
    (repo::load(&d.join("practice_world.json")).unwrap_or_else(|e| panic!("{e}")), repo::load(&d.join("personas.json")).unwrap_or_else(|e| panic!("{e}")))
}

fn facts(world: &World) -> BTreeMap<String, LevelFacts> {
    let r = root();
    let m = manifest();
    world
        .nodes
        .iter()
        .map(|n| {
            let l = repo::node_lesson(&r, &m, &n.id).unwrap_or_else(|e| panic!("{e}")).unwrap_or_else(|| panic!("{} missing", n.id));
            (n.id.clone(), LevelFacts::from_lesson(&l))
        })
        .collect()
}

fn sections() -> Vec<Vec<String>> {
    let c = bionet_tutorial_check::repo::coverage(&root()).unwrap_or_else(|e| panic!("{e}"));
    c.sections.iter().map(|s| s.targets.iter().map(|t| format!("bionet.tutorial.{}", t.lesson)).collect()).collect()
}

#[test]
fn fixture_facts() {
    let (w, pf) = fixture();
    let f = facts(&w);
    let preds: Vec<&score::PredFact> = f.values().flat_map(|x| x.preds.iter()).collect();
    let got = FixtureFacts {
        predictions: preds.len() as u32,
        choice_predictions: preds.iter().filter(|p| p.choice).count() as u32,
        numeric_predictions: preds.iter().filter(|p| !p.choice).count() as u32,
        quiz: f.values().map(|x| x.quiz as u32).sum(),
        challenges_in: w.nodes.iter().filter(|n| !f[&n.id].challenges.is_empty()).map(|n| n.id.clone()).collect(),
        hints_in: w.nodes.iter().filter(|n| !f[&n.id].hints.is_empty()).map(|n| n.id.clone()).collect(),
    };
    assert_eq!(got, pf.facts, "facts of the fixture lessons changed (§16.3 table depends on them)");
    assert!(f.values().all(|x| x.has_misconception && !x.preds.is_empty()), "every fixture lesson has a misconception and a prediction");
}

#[test]
fn persona_playthrough() {
    let (w, pf) = fixture();
    let g = game();
    let f = facts(&w);
    let mut badges = g.badges.badges.clone();
    let titles: BTreeMap<String, String> = BTreeMap::from([("bionet.lesson.06_wta".to_string(), "Winner takes all".to_string())]);
    badges.extend(score::generated_badges(std::slice::from_ref(&w), &titles));
    let rules = Rules {
        defaults: &g.campaign.defaults,
        ranks: &g.ranks.ranks,
        badges,
        world_nodes: BTreeMap::from([(w.id.clone(), w.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Level | NodeKind::Boss)).map(|n| n.id.clone()).collect())]),
        sections: sections(),
        distractors: g.distractors.items.iter().map(|d| (d.lesson.clone(), d.step.clone())).collect(),
    };
    let day = pf.day;
    let mut p = Problems::default();
    let mut profiles: BTreeMap<String, Profile> = BTreeMap::new();
    for persona in &pf.personas {
        let id = &persona.id;
        let mut prof = Profile::default();
        let stars = score::play(&mut prof, &w, &f, &persona.policy, day, &rules);
        p.check(stars.len() == w.nodes.len(), || format!("{id}: every level completed"));
        p.check(stars == persona.stars, || format!("{id}: stars {stars:?}, want {:?}", persona.stars));
        let best: Vec<u8> = w.nodes.iter().map(|n| prof.levels[&n.id].best_stars).collect();
        p.check(best == persona.stars, || format!("{id}: best stars {best:?}"));
        p.check(prof.total_stars() == persona.total_stars, || format!("{id}: total stars {}", prof.total_stars()));
        let parts = prof.xp_parts(&rules);
        p.check(parts == persona.xp_parts, || format!("{id}: XP parts {parts:?}, want {:?}", persona.xp_parts));
        let xp = prof.xp(&rules);
        p.check(xp == persona.xp, || format!("{id}: XP {xp}, want {}", persona.xp));
        let rank = &rules.rank_of(xp).title;
        p.check(rank == &persona.rank, || format!("{id}: rank {rank}, want {}", persona.rank));
        let want: BTreeSet<String> = persona.badges.iter().cloned().collect();
        p.check(prof.badges == want, || format!("{id}: badges {:?}, want {want:?}", prof.badges));
        let d1 = prof.due_on(day + 1);
        let d3 = prof.due_on(day + 3);
        p.check(d1 == persona.deck_due_d1 && d3 == persona.deck_due_d3, || format!("{id}: deck due D+1 {d1}, D+3 {d3}; want {} / {}", persona.deck_due_d1, persona.deck_due_d3));
        let mut kinds: BTreeMap<String, u32> = BTreeMap::new();
        for c in prof.review.values().filter(|c| c.due == day + 1) {
            *kinds.entry(c.kind.to_string()).or_default() += 1;
        }
        p.check(kinds == persona.deck_kinds_d1, || format!("{id}: deck kinds due D+1 {kinds:?}, want {:?}", persona.deck_kinds_d1));
        p.check(prof.streak.current == 1, || format!("{id}: one day of learning = streak 1"));
        profiles.insert(id.clone(), prof);
    }
    // next day: daily practice for the struggling learner
    let nd = &pf.next_day;
    let prof = profiles.get_mut(&nd.persona).expect("persona");
    let xp0 = prof.xp(&rules);
    let items = prof.due_items(day + 1, rules.defaults.review_daily as usize);
    p.check(items.len() as u32 == nd.offered, || format!("{}: {} items offered, want {}", nd.persona, items.len(), nd.offered));
    for it in &items {
        prof.answer(it, true, day + 1, &rules);
    }
    let ch = prof.touch(day + 1, &rules);
    p.check(ch == score::StreakChange::Grew(nd.streak), || format!("{}: streak change {ch:?}, want Grew({})", nd.persona, nd.streak));
    for it in &items {
        let c = &prof.review[it];
        p.check(c.bx == nd.box_after && c.due == nd.due_after, || format!("{it}: box {} due {}, want box {} due {}", c.bx, c.due, nd.box_after, nd.due_after));
    }
    prof.award(&rules);
    let gain = prof.xp(&rules) - xp0;
    p.check(gain == nd.xp_gain, || format!("{}: daily practice XP +{gain}, want +{}", nd.persona, nd.xp_gain));
    // replay with wrong predictions: no farming, no loss
    let prof = profiles.get_mut(&nd.replay_persona).expect("persona");
    let xp0 = prof.xp(&rules);
    let node = w.nodes.iter().find(|n| n.id == nd.replay_level).expect("replay level");
    let st = score::replay_wrong(prof, node, &f[&node.id], day + 1, &rules);
    p.check(st < 3 && prof.levels[&node.id].best_stars == 3, || format!("replay: attempt stars {st}, best must stay 3"));
    let xp1 = prof.xp(&rules);
    p.check(xp1 == xp0, || format!("replay changed XP {xp0} -> {xp1}"));
    p.finish("persona_playthrough");
}
