//! The fixture campaign "Practice World" (lessons 00-06, boss 06_wta; plan section 16.3), for the scripted
//! playthroughs and the headless scenes (feature `mock`). Files live in bionet-game-data/testdata.
use crate::app::BioNetApp;

pub fn sources(missing_level: bool) -> Vec<(String, String)> {
    let mut world = include_str!("../../../bionet-game-data/testdata/practice_world.json").to_string();
    if missing_level {
        // a level whose lesson file is not shipped: the map shows it as "Coming soon"
        world = world.replace(
            r#"{"id": "bionet.lesson.05_stdp", "kind": "level"},"#,
            r#"{"id": "bionet.lesson.05_stdp", "kind": "level"}, {"id": "bionet.lesson.99_cable_later", "kind": "level"},"#,
        );
    }
    vec![
        ("campaign.json".into(), include_str!("../../../bionet-game-data/testdata/practice_campaign.json").into()),
        ("worlds/practice.json".into(), world),
        ("badges.json".into(), include_str!("../../../bionet-game-data/testdata/badges.json").into()),
        ("ranks.json".into(), include_str!("../../../bionet-game-data/testdata/ranks.json").into()),
        ("minigames/mg_seq_fig2_10.json".into(), include_str!("../../../bionet-game-data/testdata/mg_seq_fig2_10.json").into()),
    ]
}

/// Replace the app's game data with the fixture world; the profile is kept.
pub fn use_fixture(app: &mut BioNetApp, missing_level: bool) {
    let data = bionet_game_data::GameData::load(&sources(missing_level));
    debug_assert!(data.errors.is_empty(), "{:?}", data.errors);
    let lessons: Vec<bionet_lesson::Lesson> = app.lessons.iter().filter_map(|e| e.lesson.as_ref().ok().cloned()).collect();
    let p = app.game.core.profile.clone();
    let t = app.game.core.teacher.clone();
    app.game.core = crate::game::Game::new(data, lessons, &crate::game::seam::manifest_info, p);
    app.game.core.set_teacher(t);
}
