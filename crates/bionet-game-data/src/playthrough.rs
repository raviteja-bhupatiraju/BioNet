//! Scripted playthrough of the fixture "Practice World" (lessons 00-06, boss 06_wta) driven by events
//! only (plan section 16.3, step 4 of section 17.3). The same learners run through the real lesson runner
//! in the app (`game::playthrough`, wave G1).
use crate::events::{GameEvent, LaunchFrom};
use crate::level::fixture_lessons;
use crate::profile::GameProfile;
use crate::review::StreakMsg;
use crate::session::{Game, Notice};
use crate::sim::{play, Learner};

pub(crate) const D: i64 = 20405;

pub(crate) fn new_game() -> Game {
    let data = crate::campaign::tests::practice_data();
    assert!(data.errors.is_empty(), "{:?}", data.errors);
    Game::new(data, fixture_lessons(), &|_| None, GameProfile::new("p-test01", "Tester", D))
}

fn play_world(g: &mut Game, who: &Learner) {
    for l in fixture_lessons() {
        play(g, &l, who, D);
    }
}

fn stars_per_level(g: &Game) -> Vec<u8> {
    fixture_lessons().iter().map(|l| g.profile.best_stars(&l.id)).collect()
}

fn badge_set(g: &Game) -> Vec<String> {
    g.profile.badges.keys().cloned().collect()
}

fn sorted(v: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

fn deck(g: &Game) -> (usize, usize) {
    let r = &g.profile.review;
    (r.values().filter(|c| c.due == D + 1).count(), r.values().filter(|c| c.due == D + 3).count())
}

const BASE_BADGES: &[&str] = &["first_level", "world:practice", "boss:practice", "boss_1"];
const STRONG_BADGES: &[&str] = &["first_level", "world:practice", "boss:practice", "boss_1", "shiny_5", "self_starter", "sharp_eye_10", "quiz_10"];

#[test]
fn event_only_p1_perfect() {
    let mut g = new_game();
    play_world(&mut g, &Learner::perfect());
    assert_eq!(stars_per_level(&g), vec![3, 3, 3, 3, 3, 3, 3]);
    assert_eq!(g.total_stars(), 21);
    assert_eq!(g.xp(), 420 + 180 + 180 + 50 + 300);
    assert_eq!(g.rank_title(g.rank()), "Synapse Wrangler");
    assert_eq!(badge_set(&g), sorted(STRONG_BADGES));
    assert_eq!(deck(&g), (0, 18));
    assert!(fixture_lessons().iter().all(|l| g.profile.levels[&l.id].completions == 1));
    assert!(g.banners.iter().any(|b| b.title == "Badge: First Spike"), "{:?}", g.banners);
    assert!(g.banners.iter().any(|b| b.title == "New rank: Synapse Wrangler"));
    assert_eq!(g.profile.xp_log[&D.to_string()], 1130, "xp_log stores the increase of the day");
    // P1 replays 03_noise with wrong predictions: best stars stay 3, XP unchanged (no farming, no loss).
    let noise = fixture_lessons().into_iter().find(|l| l.id == "bionet.lesson.03_noise").unwrap();
    let xp = g.xp();
    play(&mut g, &noise, &Learner::struggling(), D);
    assert_eq!(g.profile.best_stars(&noise.id), 3);
    assert_eq!(g.xp(), xp);
    assert_eq!(g.profile.levels[&noise.id].attempts, 2);
    assert!(g.profile.levels[&noise.id].best.as_ref().unwrap().master, "best attempt kept");
}

#[test]
fn event_only_p2_struggling_then_daily_practice() {
    let mut g = new_game();
    play_world(&mut g, &Learner::struggling());
    assert_eq!(stars_per_level(&g), vec![1, 1, 1, 1, 1, 1, 1], "stars never block completion");
    assert_eq!(g.xp(), 140 + 50 + 150);
    assert_eq!(g.rank_title(g.rank()), "Membrane Tinkerer");
    assert_eq!(badge_set(&g), sorted(BASE_BADGES));
    let r = &g.profile.review;
    assert_eq!(deck(&g), (39, 0));
    assert_eq!(r.keys().filter(|k| k.starts_with("quiz:")).count(), 18);
    assert_eq!(r.keys().filter(|k| k.starts_with("myth:")).count(), 7);
    assert_eq!(r.keys().filter(|k| k.starts_with("pred:")).count(), 14);
    // Next day: daily practice offers 5 items; all right -> box 1 due D+4, +25 XP, streak grows to 2.
    let day = D + 1;
    let items = g.due_review(day);
    assert_eq!(items.len(), 5);
    for it in &items {
        assert!(g.review_question(it, day).is_some(), "no question for {it}");
    }
    let xp = g.xp();
    let mut notices = Vec::new();
    for it in &items {
        notices.extend(g.emit(GameEvent::ReviewAnswered { item: it.clone(), correct: true }, 0.0, day));
    }
    notices.extend(g.emit(GameEvent::ReviewSessionEnded { answered: 5 }, 0.0, day));
    for it in &items {
        let c = &g.profile.review[it];
        assert_eq!((c.level, c.due), (1, D + 4), "{it}");
    }
    assert_eq!(g.xp(), xp + 25);
    assert!(notices.contains(&Notice::Streak(StreakMsg::Grew(2))), "{notices:?}");
    assert_eq!(g.profile.streak.current, 2);
}

#[test]
fn event_only_p3_mixed() {
    let mut g = new_game();
    play_world(&mut g, &Learner::mixed());
    assert_eq!(stars_per_level(&g), vec![3, 3, 2, 1, 3, 3, 3]);
    assert_eq!(g.total_stars(), 18);
    assert_eq!(g.xp(), 360 + 160 + 180 + 50 + 300);
    assert_eq!(g.rank_title(g.rank()), "Synapse Wrangler");
    assert_eq!(badge_set(&g), sorted(STRONG_BADGES));
    assert_eq!(deck(&g), (3, 18));
    assert!(g.profile.review.contains_key("myth:bionet.lesson.03_noise"));
    assert!(g.profile.review.contains_key("pred:bionet.lesson.03_noise:predict_twin"));
}

#[test]
fn playthrough_game_off() {
    let mut g = new_game();
    g.set_teacher(crate::profile::TeacherSettings { game_features: crate::profile::GameFeatures::Off, ..Default::default() });
    assert!(!g.enabled);
    play_world(&mut g, &Learner::perfect());
    assert_eq!(g.total_stars(), 21, "events are still recorded");
    assert!(g.banners.is_empty(), "no banner with the game layer off");
}

#[test]
fn strip_reachable_and_result() {
    let mut g = new_game();
    let ls = fixture_lessons();
    let syn = &ls[2];
    g.emit(GameEvent::LessonStarted { lesson: syn.id.clone(), from: LaunchFrom::Map }, 0.0, D);
    let m = g.level_meta(&syn.id).unwrap();
    assert_eq!(m.still, Some(3));
    assert_eq!(m.number, 3);
    assert_eq!(m.criteria[1], "Scientist: get 3 of 4 predictions right");
    assert_eq!(m.criteria[2], "Master: solve it yourself, at most 1 hint");
    g.emit(GameEvent::HintShown { lesson: syn.id.clone(), step: "goalkeeper".into(), index: 0 }, 1.0, D);
    g.emit(GameEvent::HintShown { lesson: syn.id.clone(), step: "goalkeeper".into(), index: 1 }, 2.0, D);
    assert_eq!(g.level_meta(&syn.id).unwrap().still, Some(2));
    assert_eq!(g.level_meta(&syn.id).unwrap().hints_used, 2);
    // finish the boss for the celebration result
    let mut g = new_game();
    for l in &ls {
        play(&mut g, l, &Learner::perfect(), D);
        let r = g.last_result.clone().unwrap();
        assert_eq!(r.lesson, l.id);
        assert_eq!(r.stars.count(), 3);
        assert_eq!(r.is_boss(), l.id.ends_with("06_wta"));
        if r.is_boss() {
            assert!(r.new_badges.contains(&"boss:practice".to_string()));
            assert!(r.xp_gained() >= 60 + 50 + 50);
            assert!(r.next.is_none(), "world done");
        }
    }
}

/// The checker's expected values (bionet-game-check fixtures/personas.json) agree with this crate.
#[test]
fn personas_fixture_agrees() {
    let v: serde_json::Value = serde_json::from_str(include_str!("../testdata/personas.json")).unwrap();
    for p in v["personas"].as_array().unwrap() {
        let who = match p["id"].as_str().unwrap() {
            "P1" => Learner::perfect(),
            "P2" => Learner::struggling(),
            _ => Learner::mixed(),
        };
        let mut g = new_game();
        play_world(&mut g, &who);
        let stars: Vec<u64> = stars_per_level(&g).into_iter().map(u64::from).collect();
        let want: Vec<u64> = p["stars"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        assert_eq!(stars, want, "{}", p["id"]);
        assert_eq!(g.xp() as u64, p["xp"].as_u64().unwrap(), "{}", p["id"]);
        assert_eq!(g.rank_title(g.rank()), p["rank"].as_str().unwrap());
        let mut b: Vec<String> = p["badges"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
        b.sort();
        assert_eq!(badge_set(&g), b);
        assert_eq!(deck(&g), (p["deck_due_d1"].as_u64().unwrap() as usize, p["deck_due_d3"].as_u64().unwrap() as usize));
    }
}
