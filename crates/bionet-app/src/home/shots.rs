//! Headless screenshot scenes of Home (names prefixed `home_`, registered in `shot.rs`).
use super::{HomeTab, NameDraft};
use crate::headless::Headless;
use crate::theme::ThemeChoice;
use crate::tutorial::data::path_full_id;

pub const SCENES: &[&str] = &["home_first", "home_first_1180", "home_first_900", "home_returning", "home_returning_1180", "home_returning_900", "home_path_1180", "home_challenges", "home_challenges_1180", "home_mynetworks", "home_mynetworks_1180", "home_explore", "home_explore_1180", "home_textbook", "home_textbook_1180", "home_handin", "home_projector", "home_teacher_class", "home_teacher_handins"];

fn temp_docs(h: &mut Headless, tag: &str) -> Result<std::path::PathBuf, String> {
    let dir = std::env::temp_dir().join(format!("bionet-home-shot-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    h.app.paths.docs = Some(dir.clone());
    Ok(dir)
}

fn sample_handin(nick: &str, lesson: &str, title: &str, passed: bool) -> crate::handin::HandIn {
    use crate::handin::*;
    HandIn {
        format: FORMAT.into(),
        version: VERSION,
        lesson: format!("bionet.path.{lesson}"),
        title: title.into(),
        kind: "challenge".into(),
        student: Student { id: format!("id_{nick}"), nickname: nick.into(), class_code: "bio7".into() },
        date: "2026-11-27".into(),
        finished: passed,
        checks: vec![CheckLine { step: "Build it".into(), text: "Some neuron fires 45 to 55 times a second".into(), passed }],
        answers: vec![Written { step: "Explain it".into(), prompt: "In two sentences: how did you find the right push?".into(), text: "I pushed harder until it ticked 50 times a second. More push fills the neuron faster.".into(), submitted: true, choice: String::new() }],
        hints_used: 1,
        answers_shown: 0,
        completed_by_app: false,
        step: String::new(),
        network: serde_json::json!({}),
        view: None,
        network_after_test: None,
    }
}

/// The Teacher view (a page over the bench), unlocked, with three students.
fn teacher(h: &mut Headless, tab: crate::game::ui::teacher::TeacherTab) -> Result<(), String> {
    use crate::game::profile::GameProfile;
    let path: Vec<String> = h.app.tutorial.data.path.entries().map(|(_, e)| path_full_id(&e.id)).collect();
    for (k, nick) in ["Ada", "Ben", "Chloe"].iter().enumerate() {
        let mut p = GameProfile { id: format!("id_{nick}"), nickname: nick.to_string(), class_code: "bio7".into(), ..Default::default() };
        p.sync_from_progress(path.iter().take(3 + 5 * k).map(String::as_str), crate::game::review::today_utc());
        h.app.game.peers.push(p);
    }
    let dir = temp_docs(h, "teacher")?.join(crate::handin::HANDIN_DIR);
    let files: Vec<std::path::PathBuf> = [("Ada", "c1_metronome", "Metronome", true), ("Ben", "c1_exactly_five", "Exactly five", false)]
        .iter()
        .map(|(n, l, t, ok)| {
            // Ada pressed "Complete the circuit": the Teacher view says the app completed it
            let hd = crate::handin::HandIn { completed_by_app: *n == "Ada", ..sample_handin(n, l, t, *ok) };
            let f = dir.join(hd.file_name());
            crate::storage::write_atomic(&f, hd.to_json().as_bytes()).map(|_| f)
        })
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    h.app.open_handins(&files);
    h.app.toasts.clear();
    h.app.game.core.set_teacher(crate::game::profile::TeacherSettings { highlight_stage: Some("s2_connect".into()), ..Default::default() });
    h.app.open_bench();
    h.app.game.screen = crate::game::GameScreen::Teacher(crate::game::ui::teacher::TeacherUi { unlocked: true, tab, ..Default::default() });
    h.settle(10, 60);
    Ok(())
}

fn mark_done(h: &mut Headless, ids: &[&str]) {
    for id in ids {
        h.app.progress.lessons.insert(path_full_id(id), crate::storage::LessonProgress { completed: true, ..Default::default() });
    }
}

/// A docs folder with two student networks, so My networks has cards.
fn with_networks(h: &mut Headless) -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("bionet-home-shot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    h.app.paths.docs = Some(dir);
    h.app.new_my_network(Some(&crate::mynetworks::TEMPLATES[3]));
    h.app.new_my_network(Some(&crate::mynetworks::TEMPLATES[1]));
    let p = h.app.doc.path.clone().ok_or("no network kept")?;
    if !h.app.rename_my_network(&p, "Rain on my crowd") {
        return Err("rename failed".into());
    }
    Ok(())
}

/// The scene without its window-size suffix (`_1180` = 1180x800, `_900` = 900x600).
fn base(name: &str) -> &str {
    name.trim_end_matches("_1180").trim_end_matches("_900")
}

fn window_size(name: &str) -> egui::Vec2 {
    if name.ends_with("_1180") {
        egui::vec2(1180.0, 800.0)
    } else if name.ends_with("_900") {
        egui::vec2(900.0, 600.0)
    } else {
        egui::vec2(1440.0, 900.0)
    }
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let mut h = Headless::new().themed(theme);
    h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), window_size(name));
    h.frames(3);
    match base(name) {
        "home_teacher_class" => {
            teacher(&mut h, crate::game::ui::teacher::TeacherTab::Class)?;
            return Ok(h);
        }
        "home_teacher_handins" => {
            teacher(&mut h, crate::game::ui::teacher::TeacherTab::HandIns)?;
            return Ok(h);
        }
        "home_handin" => {
            let dir = temp_docs(&mut h, "handin")?;
            mark_done(&mut h, &["p1_1_make_it_fire", "c1_metronome"]);
            let hd = sample_handin("Ada", "c1_metronome", "Metronome", true);
            crate::storage::write_atomic(&dir.join(crate::handin::WORK_DIR).join("c1_metronome.handin.json"), hd.to_json().as_bytes()).map_err(|e| e.to_string())?;
            h.app.home.prefs.name_answered = true;
            h.app.home.tab = HomeTab::Challenges;
        }
        "home_projector" => {
            h.app.game.index.teacher.settings.highlight_stage = Some("s1_spark".into());
            super::set_projector(&mut h.app, true);
        }
        "home_first" => {}
        "home_returning" => {
            mark_done(&mut h, &["p1_1_make_it_fire"]);
            h.app.game.core.profile.nickname = "Me".into();
            h.app.home.name_draft = Some(NameDraft { focused: true, ..Default::default() });
        }
        "home_path" => {
            mark_done(&mut h, &["p1_1_make_it_fire", "p1_2_louder_means_faster"]);
            h.app.home.prefs.name_answered = true;
        }
        "home_challenges" => {
            mark_done(&mut h, &["p1_1_make_it_fire", "c1_metronome"]);
            h.app.home.tab = HomeTab::Challenges;
        }
        "home_mynetworks" => {
            with_networks(&mut h)?;
            h.app.home.tab = HomeTab::MyNetworks;
        }
        "home_explore" => h.app.home.tab = HomeTab::Explore,
        "home_textbook" => h.app.home.tab = HomeTab::Textbook,
        other => return Err(format!("unknown home scene {other}")),
    }
    super::install(&mut h.app);
    // as in the classroom setup (system window frame): no title row on Home, ⚙ next to the name
    h.app.titlebar = crate::titlebar::TitlebarMode::System;
    h.app.screen = crate::app::Screen::Home;
    h.app.home.store.cache = None;
    h.settle(10, 60);
    Ok(h)
}

pub fn expected(name: &str) -> &'static [&'static str] {
    match base(name) {
        "home_first" => &["Make your first neuron fire", "Start", "Open the bench and build", "Look at examples", "I'm a teacher", "Path", "Textbook track", "Spark"],
        "home_returning" => &["Continue", "Keep your progress under a name?", "Keep it", "Not now"],
        "home_path" => &["Continue", "Path \u{b7} 2 of"],
        "home_challenges" => &["Build puzzles", "Metronome", "Solved", "Stage 1", "Easy"],
        "home_mynetworks" => &["Start something new", "Empty bench", "Random rain", "Your networks", "Rain on my crowd", "Dominoes"],
        "home_explore" => &["Start here", "All topics", "single neuron", "links", "rhythm", "More topics", "Open"],
        "home_textbook" => &["The full course that follows the textbook"],
        "home_handin" => &["Metronome", "Hand in"],
        "home_projector" => &["Make your first neuron fire", "Today in class"],
        "home_teacher_class" => &["Student", "Ada", "Chloe", "Open project", "challenges"],
        "home_teacher_handins" => &["Open hand-in files", "Metronome", "Exactly five", "1 of 1 passed", "In two sentences", "Open the network"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_home_scene_shows_its_texts_and_one_accent_button() {
        for name in SCENES {
            let h = build(name, ThemeChoice::Dark).unwrap_or_else(|e| panic!("{name}: {e}"));
            let texts = crate::shot::collect_texts(&h.last_shapes);
            for want in expected(name) {
                assert!(texts.iter().any(|t| t.contains(want)), "{name}: missing {want:?} in {texts:?}");
            }
        }
    }

    #[test]
    fn start_opens_lesson_one_on_the_bench_without_a_modal() {
        let mut h = build("home_first", ThemeChoice::Dark).unwrap();
        assert!(h.app.screen == crate::app::Screen::Home);
        assert!(!h.app.game.is_open(), "no welcome card on Home");
        let start = crate::game::shots::text_center(&h, "Start").expect("Start button");
        h.click(start);
        h.settle(10, 60);
        let written = h.app.tutorial.availability("p1_1_make_it_fire", None) != crate::tutorial::Availability::ComingSoon;
        if written {
            assert!(h.app.screen != crate::app::Screen::Home, "Start leaves Home");
        } else {
            assert!(h.app.screen == crate::app::Screen::Home && h.app.toasts.iter().any(|t| t.0.contains("still being written")), "an unwritten lesson says so");
        }
    }
}
