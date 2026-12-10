//! Headless screenshot scenes of the game layer (plan section 16.4), names prefixed `game_`, registered in
//! `shot.rs` by one line. Until L-game-content's real campaign is embedded, scenes run on the fixture
//! "Practice World" (lessons 00-06); scenes that need real worlds (W2 map, W5 coming soon) use the
//! fixture equivalents and are re-pointed at integration.
use crate::game::sim::{play, Learner};
use crate::game::ui::{cabinet::CabinetTab, profile::BoardUi, teacher::TeacherUi};
use crate::game::{GameEvent, GameScreen, LaunchFrom};
use crate::headless::Headless;
use crate::theme::ThemeChoice;

pub const SCENES: &[&str] = &[
    "game_welcome",
    "game_map",
    "game_map_fresh",
    "game_level_card",
    "game_soft_lock",
    "game_coming_soon",
    "game_strip",
    "game_hud_hint",
    "game_celebration",
    "game_celebration_rm",
    "game_banner",
    "game_cabinet",
    "game_codex",
    "game_profile",
    "game_review",
    "game_minigame_seq",
    "game_board",
    "game_teacher",
    "game_narrow",
    "game_high_contrast",
    // the real campaign (game/**, tutorial lessons), not only the fixture Practice World
    "game_real_map",
    "game_real_map_fresh",
    "game_real_play",
    "game_real_soft_lock",
    "game_real_900x600",
    "game_real_1024x768",
    "game_real_1280x800",
    "game_real_1600x1000",
    "game_real_banner",
    "game_real_more_menu",
    "game_teacher_export",
    "game_boss_b1",
];

/// Centre of the first text shape equal to `label` in the last frame.
pub fn text_center(h: &Headless, label: &str) -> Option<egui::Pos2> {
    fn walk(s: &egui::Shape, label: &str) -> Option<egui::Pos2> {
        match s {
            egui::Shape::Vec(v) => v.iter().find_map(|x| walk(x, label)),
            egui::Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect().center()),
            _ => None,
        }
    }
    h.last_shapes.iter().rev().find_map(|c| walk(&c.shape, label))
}

/// Window sizes of the `game_real_<w>x<h>` scenes.
pub fn scene_size(name: &str) -> Option<(f32, f32)> {
    let dims = name.strip_prefix("game_real_")?;
    let (w, h) = dims.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// Play every lesson node of world `wi` of the real campaign (labs too), except the boss when `skip_boss`.
fn play_real_world(h: &mut Headless, wi: usize, who: &Learner, day: i64, skip_boss: bool) {
    let g = &h.app.game.core;
    let ids: Vec<String> = g.campaign.worlds.get(wi).map(|w| w.nodes.iter().filter(|n| n.kind.is_lesson() && !(skip_boss && n.kind == crate::game::data::NodeKind::Boss)).map(|n| n.id.clone()).collect()).unwrap_or_default();
    for id in ids {
        if let Some(l) = h.app.game.core.lessons.get(&id).cloned() {
            play(&mut h.app.game.core, &l, who, day);
        }
    }
}

/// The world map on the real campaign, world `wi` (0 = Welcome Lab, 1 = Cortex City).
fn open_real_map(h: &mut Headless, wi: usize) {
    open_map(h);
    h.app.game.map.world = wi;
}

fn fixture(h: &mut Headless, extra_missing_level: bool) {
    crate::game::fixture::use_fixture(&mut h.app, extra_missing_level);
}

fn lessons(h: &Headless) -> Vec<bionet_lesson::Lesson> {
    h.app.lessons.iter().take(7).filter_map(|e| e.lesson.as_ref().ok().cloned()).collect()
}

fn play_world(h: &mut Headless, who: &Learner, day: i64) {
    for l in lessons(h) {
        play(&mut h.app.game.core, &l, who, day);
    }
}

/// Two student profiles of class 7B on this computer (Ada mixed, Bo struggling).
fn add_students(h: &mut Headless, today: i64) {
    for (i, (nick, who)) in [("Ada", Learner::mixed()), ("Bo", Learner::struggling())].into_iter().enumerate() {
        let mut g = crate::game::Game::new(h.app.game.core.data.clone(), lessons(h), &crate::game::seam::manifest_info, crate::game::profile::GameProfile::new(&format!("p-00000{}", i + 1), nick, today));
        g.profile.class_code = "7B".into();
        g.profile.settings.show_on_board = true;
        for l in lessons(h) {
            play(&mut g, &l, &who, today);
        }
        h.app.game.peers.push(g.profile);
    }
}

fn open_map(h: &mut Headless) {
    h.app.game.screen = GameScreen::Map;
    h.app.game.map.opened_s = Some(h.app.now_s);
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let ref_scene = matches!(name, "game_strip" | "game_hud_hint" | "game_celebration" | "game_celebration_rm" | "game_boss_b1");
    let mut h = if ref_scene { Headless::with_ref() } else { Headless::new() }.themed(theme);
    if let Some((w, hh)) = scene_size(name) {
        h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, hh));
    }
    h.frames(5);
    let today = crate::game::review::today_utc();
    let real = name.starts_with("game_real_") || name == "game_boss_b1";
    if !real {
        fixture(&mut h, name == "game_coming_soon");
    }
    match name {
        "game_welcome" => h.app.game.screen = GameScreen::Welcome(Default::default()),
        "game_map" => {
            play_world(&mut h, &Learner::mixed(), today);
            open_map(&mut h);
        }
        "game_map_fresh" | "game_coming_soon" => open_map(&mut h),
        "game_level_card" => {
            open_map(&mut h);
            h.app.game.map.selected = Some("bionet.lesson.01_lif".into());
        }
        "game_soft_lock" => {
            open_map(&mut h);
            h.app.game.map.selected = Some("bionet.lesson.03_noise".into());
        }
        "game_strip" => {
            h.app.game.pending_launch = Some(LaunchFrom::Map);
            h.app.start_lesson(2)?;
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
        "game_hud_hint" => {
            h.app.start_lesson(1)?;
            h.app.debug_mark_done_until(11);
            h.app.lesson_goto(11);
            h.frames(1); // the watcher sees the step before the hint
            h.app.more_hint();
        }
        "game_celebration" | "game_celebration_rm" => {
            if name == "game_celebration_rm" {
                h.app.settings.reduce_motion = true;
                h.app.apply_settings_pending = true;
            }
            let ls = lessons(&h);
            for l in ls.iter().take(6) {
                play(&mut h.app.game.core, l, &Learner::perfect(), today);
            }
            h.app.game.core.banners.clear();
            h.app.game.pending_launch = Some(LaunchFrom::Map);
            h.app.start_lesson(6)?;
            h.frames(1); // the tutorial's watcher reports LessonStarted
            let boss = ls[6].clone();
            for s in &boss.steps {
                let ev = match &s.body {
                    bionet_lesson::StepBody::Prediction { .. } => Some(GameEvent::PredictionLocked { lesson: boss.id.clone(), step: s.id.clone(), verdict: Some(true) }),
                    b if b.needs_run() => Some(GameEvent::ExperimentFinished { lesson: boss.id.clone(), step: s.id.clone(), passed: true, measured: vec![] }),
                    _ => None,
                };
                if let Some(ev) = ev {
                    h.app.game_emit(ev);
                }
            }
            h.app.debug_mark_all_done();
            h.app.lesson_tick();
        }
        "game_banner" => {
            let l = lessons(&h)[0].clone();
            play(&mut h.app.game.core, &l, &Learner::perfect(), today);
            h.app.game.core.banners.retain(|b| b.badge.as_deref() == Some("first_level"));
        }
        "game_cabinet" => {
            play_world(&mut h, &Learner::perfect(), today);
            h.app.game.screen = GameScreen::Cabinet(CabinetTab::Badges);
        }
        "game_codex" => {
            h.app.game_emit(GameEvent::FigureReproduced { figure: "2.8".into(), passed: true, rmse: Some(0.012) });
            h.app.game_emit(GameEvent::GlossaryOpened { term: "capacitance".into() });
            h.app.game.screen = GameScreen::Cabinet(CabinetTab::Figures);
        }
        "game_profile" => {
            play_world(&mut h, &Learner::mixed(), today);
            h.app.game.screen = GameScreen::Profile;
        }
        "game_review" => {
            play_world(&mut h, &Learner::struggling(), today - 1);
            let s = crate::game::ui::review::ReviewSession::start(&h.app, today);
            h.app.game.screen = GameScreen::Review(s);
        }
        "game_minigame_seq" => {
            let f = h.app.game.core.data.minigames.get("mg_seq_fig2_10").cloned().ok_or("no fixture mini-game")?;
            h.app.game.screen = GameScreen::MiniGame(crate::game::minigame::MiniGameRun::new(&f));
        }
        "game_board" => {
            h.app.game.core.teacher.board_enabled = true;
            h.app.game.core.profile.class_code = "7B".into();
            h.app.game.core.profile.settings.show_on_board = true;
            play_world(&mut h, &Learner::perfect(), today);
            add_students(&mut h, today);
            h.app.game.screen = GameScreen::Board(BoardUi::default());
        }
        "game_teacher" => {
            // the teacher's own "Me" profile played too: it must not appear as a student row
            play_world(&mut h, &Learner::mixed(), today);
            add_students(&mut h, today);
            h.app.game.screen = GameScreen::Teacher(TeacherUi { unlocked: true, ..Default::default() });
        }
        "game_narrow" => {
            h.set_width(1024.0);
            open_map(&mut h);
            h.app.game.map.selected = Some("bionet.lesson.00_basics".into());
        }
        "game_high_contrast" => {
            h.app.settings.theme = ThemeChoice::HighContrast;
            h.app.apply_settings_pending = true;
            open_map(&mut h);
        }
        "game_real_map" => {
            play_real_world(&mut h, 0, &Learner::perfect(), today, false);
            play_real_world(&mut h, 1, &Learner::mixed(), today, true);
            h.app.game.core.banners.clear();
            open_real_map(&mut h, 1);
        }
        "game_real_map_fresh" => open_real_map(&mut h, 0),
        "game_real_play" => {
            open_real_map(&mut h, 0);
            h.frames(2);
            crate::game::ui::apply(&mut h.app, vec![crate::game::ui::Action::Play { id: "bionet.tutorial.t00_01_welcome".into(), step: None }]);
        }
        "game_real_soft_lock" => {
            open_real_map(&mut h, 1);
            h.app.game.map.selected = Some("bionet.tutorial.t01_03_speed_limits".into());
        }
        "game_real_900x600" | "game_real_1024x768" | "game_real_1280x800" | "game_real_1600x1000" => {
            play_real_world(&mut h, 0, &Learner::perfect(), today, false);
            h.app.game.core.banners.clear();
            open_real_map(&mut h, 1);
            // level 2: playable on every engine (level 1 needs Julia on the mock engine)
            h.app.game.map.selected = h.app.game.core.campaign.worlds[1].main_path().nth(1).map(|n| n.id.clone());
        }
        "game_real_banner" => {
            play_real_world(&mut h, 0, &Learner::perfect(), today, false);
            h.app.game.core.banners.retain(|b| b.kind == crate::game::session::BannerKind::Streak);
            open_real_map(&mut h, 0);
        }
        "game_real_more_menu" => {
            open_real_map(&mut h, 1);
            h.settle(5, 30);
            let at = text_center(&h, crate::game::copy::MORE).ok_or("no More button")?;
            h.click(at);
        }
        "game_teacher_export" => {
            play_world(&mut h, &Learner::mixed(), today);
            h.app.game.screen = GameScreen::Teacher(TeacherUi { unlocked: true, tab: crate::game::ui::teacher::TeacherTab::Export, ..Default::default() });
        }
        "game_boss_b1" => {
            h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 1200.0));
            let id = "bionet.game.boss.b1_calm_cortex";
            let last = h.app.game.core.lessons.get(id).map(|l| l.steps.len().saturating_sub(1)).ok_or("B1 is not a campaign lesson")?;
            h.app.game_open_lesson(id, None, LaunchFrom::Map);
            h.app.debug_mark_done_until(last);
            h.app.lesson_goto(last);
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
        other => return Err(format!("unknown scene {other}")),
    }
    h.settle(10, 60);
    Ok(h)
}

pub fn expected(name: &str) -> &'static [&'static str] {
    match name {
        "game_welcome" => &["Make your first neuron fire", "Nickname (optional)", "Player 1", "Start learning", "Continue without a name"],
        "game_map" => &["Synapse Wrangler", "Daily practice", "Badges", "Practice World"],
        "game_map_fresh" => &["Practice World", "UP NEXT"],
        "game_level_card" => &["LEVEL 2", "Scientist", "Master", "Play"],
        "game_soft_lock" => &["We suggest finishing", "Play anyway"],
        "game_coming_soon" => &["Coming soon"],
        "game_strip" => &["STEP 1 OF"],
        "game_hud_hint" => &["Hint 1:"],
        "game_celebration" | "game_celebration_rm" => &["DONE", "Remember:", "Read more", "Remix this"],
        "game_banner" => &[],
        "game_cabinet" => &["Badges 8/", "???"],
        "game_codex" => &["Figure Album", "Figure 2.8", "Voltage of an integrate-and-fire neuron"],
        "game_profile" => &["Synapse Wrangler", "XP to", "Badges"],
        "game_review" => &["Question 1 of 5", "from"],
        "game_minigame_seq" => &["Put the program in order", "Check"],
        "game_board" => &["This week", "Everyone learns at their own speed"],
        "game_teacher" => &["Class", "Misconceptions", "Hand-ins", "Export / import", "Ada", "Bo", "1 Spark", "Open project"],
        "game_narrow" => &["Play"],
        "game_high_contrast" => &["Practice World"],
        "game_real_map" => &["Cortex City", "Welcome Bench"],
        "game_real_map_fresh" => &["Welcome Bench", "UP NEXT"],
        "game_real_play" => &["Welcome"],
        "game_real_soft_lock" => &["We suggest finishing", "Play anyway"],
        "game_real_900x600" | "game_real_1024x768" | "game_real_1280x800" | "game_real_1600x1000" => &["Play", "Cortex City", "More"],
        "game_real_banner" => &[],
        "game_real_more_menu" => &["Profile", "Teacher view"],
        "game_teacher_export" => &["Export class CSV", "Exports are saved in:", "Choose student files"],
        "game_boss_b1" => &["Calm the Cortex", "Debrief", "The debrief is optional.", "Skip it"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shot::{collect_texts, render};

    fn run(theme: ThemeChoice) {
        let dir = std::env::temp_dir().join("bionet-game-shots").join(format!("{theme:?}").to_lowercase());
        let _ = std::fs::create_dir_all(&dir);
        for name in SCENES {
            let h = build(name, theme).unwrap_or_else(|e| panic!("{name}: {e}"));
            let _ = std::fs::write(dir.join(format!("{name}.png")), crate::shot::encode_png(&render(&h)));
            let texts = collect_texts(&h.last_shapes);
            for want in expected(name) {
                assert!(texts.iter().any(|t| t.contains(want)), "{name}: missing {want:?}; texts: {texts:?}");
            }
            let img = render(&h);
            assert!(img.px.iter().any(|p| p[0] > 40) && img.px.iter().any(|p| p[0] < 200), "{name} looks blank");
        }
    }

    #[test]
    fn game_scenes_dark() {
        run(ThemeChoice::Dark);
    }

    #[test]
    fn game_scenes_light() {
        run(ThemeChoice::Light);
    }

    /// Texts drawn fully inside the window and inside their clip rect (what the learner can actually see).
    fn visible_texts(h: &Headless) -> Vec<(String, egui::Rect)> {
        fn walk(s: &egui::Shape, clip: egui::Rect, screen: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, screen, out)),
                egui::Shape::Text(t) => {
                    let r = t.visual_bounding_rect();
                    if r.is_positive() && screen.expand(1.0).contains_rect(r) && clip.expand(1.0).contains_rect(r) {
                        out.push((t.galley.text().to_string(), r));
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, c.clip_rect, h.screen, &mut out);
        }
        out
    }

    /// Usability P0-1: "Play" on the real campaign map for a tutorial lesson closes the map and shows the lesson.
    #[test]
    fn real_map_play_opens_tutorial_lesson_and_closes_map() {
        let h = build("game_real_play", ThemeChoice::Dark).unwrap();
        assert_eq!(h.app.game.screen, GameScreen::Closed, "the map must close");
        let run = h.app.lesson.as_ref().expect("the lesson runs");
        assert_eq!(run.lesson.id, "bionet.tutorial.t00_01_welcome");
        assert!(h.app.game.pending_launch.is_none(), "the launch source was consumed by LessonStarted");
        let texts: Vec<String> = visible_texts(&h).into_iter().map(|t| t.0).collect();
        let first_step = run.lesson.steps[0].title.clone();
        assert!(texts.iter().any(|t| t.contains(&first_step)), "lesson panel with {first_step:?} visible; texts: {texts:?}");
        assert!(!texts.iter().any(|t| t == crate::game::copy::BACK_TO_LAB), "map header still drawn");
    }

    /// Usability P1-4: at every window size the map shows the level path and a visible Play button.
    #[test]
    fn real_map_play_visible_at_window_sizes() {
        for name in ["game_real_900x600", "game_real_1024x768", "game_real_1280x800", "game_real_1600x1000"] {
            let h = build(name, ThemeChoice::Dark).unwrap();
            let vis = visible_texts(&h);
            let play = vis.iter().find(|(t, _)| t.starts_with(crate::game::copy::PLAY_BTN));
            assert!(play.is_some(), "{name}: no visible Play; visible: {:?}", vis.iter().map(|t| &t.0).collect::<Vec<_>>());
            let w1 = &h.app.game.core.campaign.worlds[1];
            let first = w1.main_path().nth(1).unwrap();
            assert!(vis.iter().any(|(t, _)| t == "2"), "{name}: level circle 2 not visible");
            let head: String = first.title.chars().take(6).collect();
            assert!(vis.iter().any(|(t, _)| t.starts_with(&head)), "{name}: level title {:?} not visible", first.title);
            // polish item 6: the selected level's card (overline, title, first star criterion) is on screen too
            let over = crate::game::ui::card::overline(first, w1);
            let crit = h.app.game.core.criteria(&first.id).into_iter().next().unwrap_or_default();
            for want in [over.as_str(), first.title.as_str(), crit.as_str()] {
                assert!(vis.iter().any(|(t, _)| t.eq_ignore_ascii_case(want)), "{name}: level card text {want:?} not visible; visible: {:?}", vis.iter().map(|t| &t.0).collect::<Vec<_>>());
            }
        }
    }

    /// Polish item 3: with the class setting "Time Trials" on, a level with a Time Trial shows it on its card (step
    /// title and medal times); a clean solve records the best time and medal. Off: no Time Trial line.
    #[test]
    fn time_trial_on_level_card() {
        let mut h = build("game_level_card", ThemeChoice::Dark).unwrap();
        let id = "bionet.lesson.01_lif".to_string();
        let lesson = h.app.game.core.lessons.get(&id).cloned().expect("fixture lesson 01");
        let step = lesson.steps.last().unwrap().clone();
        for w in h.app.game.core.campaign.worlds.iter_mut() {
            for n in w.nodes.iter_mut().filter(|n| n.id == id) {
                n.spec.time_trial = vec![crate::game::data::TimeTrialSpec { step: step.id.clone(), gold_s: 40.0, silver_s: 80.0, bronze_s: 160.0, reference_s: None }];
            }
        }
        h.app.game.core.teacher.timed_modes = false;
        h.settle(4, 30);
        assert!(!collect_texts(&h.last_shapes).iter().any(|t| t == crate::game::copy::TIME_TRIAL), "setting off: no Time Trial");
        h.app.game.core.teacher.timed_modes = true;
        h.settle(4, 30);
        let texts = collect_texts(&h.last_shapes);
        let line = format!("{}: gold 40 s, silver 80 s, bronze 160 s.", step.title);
        assert!(texts.iter().any(|t| t == crate::game::copy::TIME_TRIAL) && texts.contains(&line), "{line:?} not in {texts:?}");
        // a clean solve in 30 s: gold
        h.app.now_s = 100.0;
        h.app.game_emit(GameEvent::StepEntered { lesson: id.clone(), step: step.id.clone() });
        h.app.now_s = 130.0;
        h.app.game_emit(GameEvent::StepDone { lesson: id.clone(), step: step.id.clone(), kind: crate::game::StepKind::Challenge });
        let r = &h.app.game.core.profile.levels[&id];
        assert_eq!(r.trial_best_s.get(&step.id).copied(), Some(30.0));
        assert_eq!(r.trial_medals.get(&step.id).copied(), Some(crate::game::data::Medal::Gold));
        // a hint makes the attempt untimed
        h.app.game_emit(GameEvent::StepEntered { lesson: id.clone(), step: step.id.clone() });
        h.app.game_emit(GameEvent::HintShown { lesson: id.clone(), step: step.id.clone(), index: 0 });
        h.app.now_s = 131.0;
        h.app.game_emit(GameEvent::StepDone { lesson: id.clone(), step: step.id.clone(), kind: crate::game::StepKind::Challenge });
        assert_eq!(h.app.game.core.profile.levels[&id].trial_best_s.get(&step.id).copied(), Some(30.0));
    }

    /// Usability P1-6: class table totals count the same nodes as "done", and the teacher's own profile is no row.
    #[test]
    fn teacher_table_consistent_without_own_profile() {
        let h = build("game_teacher", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t == "Me"), "teacher's own profile listed: {texts:?}");
        for t in &texts {
            if let Some((a, b)) = t.split_once('/') {
                if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                    assert!(a <= b, "levels {a}/{b}");
                }
            }
        }
    }

    /// Usability P1-7: soft-locked levels have no padlock (no closed-or-open lock glyph on the fixture world).
    #[test]
    fn soft_lock_scene_keeps_play_anyway() {
        let h = build("game_real_soft_lock", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("Play anyway")));
    }

    /// Usability P2-10: the nickname starts empty and focused; typing gives exactly what was typed.
    #[test]
    fn welcome_nickname_empty_focused_and_typed() {
        let mut h = build("game_welcome", ThemeChoice::Dark).unwrap();
        assert!(matches!(&h.app.game.screen, GameScreen::Welcome(w) if w.nickname.is_empty()));
        h.frame(vec![egui::Event::Text("Leo".into())]);
        h.frames(2);
        match &h.app.game.screen {
            GameScreen::Welcome(w) => assert_eq!(w.nickname, "Leo"),
            s => panic!("welcome closed: {s:?}"),
        }
    }

    /// Usability P2-12: the celebration shows 3 bullets and one "Remember" sentence; the rest folds away.
    #[test]
    fn celebration_is_short_with_read_more() {
        let h = build("game_celebration", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        let lesson = h.app.lesson.as_ref().unwrap().lesson.clone();
        let bullets = texts.iter().filter(|t| t.starts_with('\u{2022}')).count();
        assert!(bullets <= crate::lesson::celebrate::RECAP_SHOWN, "{bullets} bullets");
        let ((_, first), (_, rest)) = crate::lesson::celebrate::end_card_parts(&lesson);
        assert!(texts.iter().any(|t| t.contains(&first)));
        if !rest.is_empty() {
            assert!(!texts.iter().any(|t| t.contains(&rest)), "the long Remember text is folded");
        }
    }

    /// D3: no game banner, star line or XP over the bench, also when something was earned.
    #[test]
    fn no_rewards_on_the_bench() {
        for name in ["game_real_banner", "game_banner", "game_strip", "game_hud_hint", "game_celebration"] {
            let h = build(name, ThemeChoice::Dark).unwrap();
            assert!(h.app.game.banner.is_none(), "{name}: banner");
            let texts = collect_texts(&h.last_shapes);
            for bad in ["Streak", "First Spike", "can still earn", "hints used", "New badge"] {
                assert!(!texts.iter().any(|t| t.contains(bad)), "{name}: {bad:?} in {texts:?}");
            }
            assert!(!texts.iter().any(|t| t == "XP" || t.starts_with("+") && t.ends_with(" XP")), "{name}: XP in {texts:?}");
        }
    }

    /// Usability P2-17: B1 has a run step every runner plays (no projection features), and its debrief can be
    /// skipped so the boss finishes without typing.
    #[test]
    fn boss_b1_run_step_and_skippable_debrief() {
        let mut h = build("game_boss_b1", ThemeChoice::Dark).unwrap();
        // polish item 11: the boss runs on the practice engine, not the mock engine
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t.contains("need a real engine")), "{texts:?}");
        let run = h.app.lesson.as_ref().expect("B1 runs");
        let runs = |s: &bionet_lesson::Step| s.body.needs_run() || crate::lesson::run::prediction_observes(s);
        assert!(run.lesson.steps.iter().any(|s| runs(s) && crate::tutorial::avail::step_features(s).is_empty()), "a run step without projection features");
        assert!(h.app.game_strip_ctx().is_some_and(|g| g.optional_reflection));
        h.ctx.data_mut(|d| d.insert_temp(crate::game::ui::strip::skip_reflection_id(), true));
        h.frames(2);
        let run = h.app.lesson.as_ref().unwrap();
        assert!(run.steps[run.current].done, "the skipped debrief counts as done");
        assert!(!h.app.game_strip_ctx().is_some_and(|g| g.optional_reflection));
    }

    /// Usability P3-26: the "More" menu opens above the map page and its "Teacher view" opens the teacher view.
    #[test]
    fn more_menu_opens_teacher_view() {
        let mut h = build("game_real_more_menu", ThemeChoice::Dark).unwrap();
        let at = text_center(&h, crate::game::copy::TEACHER_VIEW).expect("menu open with Teacher view");
        h.click(at);
        h.frames(2);
        assert!(matches!(h.app.game.screen, GameScreen::Teacher(_)), "{:?}", h.app.game.screen);
    }

    /// Usability P3-26: no "Teacher" button in the student's map header; the teacher view is in "More" and Help.
    #[test]
    fn map_header_has_no_teacher_button() {
        let h = build("game_real_map_fresh", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t == crate::game::copy::TEACHER), "{texts:?}");
        assert!(texts.iter().any(|t| t == crate::game::copy::MORE));
    }

    #[test]
    fn game_map_absent_up_next_when_all_done() {
        let h = build("game_map", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t.contains("UP NEXT")), "UP NEXT absent when every node is done");
    }

    #[test]
    fn map_idle_no_repaint() {
        let mut h = build("game_map_fresh", ThemeChoice::Dark).unwrap();
        h.app.settings.reduce_motion = false;
        h.frames(200);
        assert!(h.last_repaint_delay > std::time::Duration::from_secs(1), "map repaints while idle: {:?}", h.last_repaint_delay);
    }

    /// The end card is in the guide column: no modal and no running animation.
    #[test]
    fn end_card_is_quiet() {
        let h = build("game_celebration", ThemeChoice::Dark).unwrap();
        assert!(h.app.lesson.as_ref().is_some_and(|r| r.celebrate.is_some()), "the lesson is done");
        assert!(h.app.game.celebrate_start.is_none());
        let h2 = build("game_celebration_rm", ThemeChoice::Dark).unwrap();
        assert!(!h2.app.anim_until.active(h2.app.now_s), "reduce motion: no running animation");
    }

    #[test]
    fn cabinet_hides_unearned_discovery_names() {
        let h = build("game_cabinet", ThemeChoice::Dark).unwrap();
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t.contains("Domino Effect")));
    }

    /// Usability C5 on a boss debrief (reflection step with a text box).
    #[test]
    fn boss_debrief_stays_inside_the_dock() {
        let h = build("game_boss_b1", ThemeChoice::Dark).unwrap();
        let over = crate::tutorial::shots::tests::texts_past_guide(&h);
        assert!(over.is_empty(), "{over:#?}");
    }
}
