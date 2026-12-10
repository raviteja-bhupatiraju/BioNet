//! Scripted playthrough of the fixture "Practice World" through the real app path (plan section 16.3):
//! BioNetApp + learn's lesson runner + RefClient + check(), with the game hooks emitting the events.
//! The quick check is answered through `game_emit(QuizAnswered)` (the celebration card's click hook).
use crate::app::BioNetApp;
use crate::engine::EngineStatus;
use crate::game::sim::Learner;
use crate::game::{GameEvent, LaunchFrom};
use crate::lesson::LessonEvent;
use crate::mock::ManualClock;
use crate::refclient::RefClient;
use bionet_lesson::{Answer, Outcome, ParamSet, StepBody};
use egui::{pos2, vec2, Rect};

fn app_with_ref() -> (BioNetApp, ManualClock) {
    let clock = ManualClock::new();
    let engine = RefClient::new(Box::new(clock.clone()));
    let (cat, errs) = crate::library::load_catalog();
    assert!(errs.is_empty(), "{errs:?}");
    let mut app = BioNetApp::new(Box::new(engine), cat);
    app.canvas_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
    for _ in 0..20 {
        app.flush();
        clock.advance(16.6667);
        app.pump_engine();
        if app.status == EngineStatus::Ready {
            crate::game::fixture::use_fixture(&mut app, false);
            return (app, clock);
        }
    }
    panic!("engine never became ready");
}

/// What a frame does for the game: the tutorial's watcher diffs the runner, the game drains its signals.
fn sync(app: &mut BioNetApp) {
    crate::tutorial::tick(app);
    app.game_forward_tutorial();
}

fn drive(app: &mut BioNetApp, clock: &ManualClock) {
    for _ in 0..100_000 {
        clock.advance(16.6667);
        app.pump_engine();
        app.lesson_tick();
        sync(app);
        app.flush();
        sync(app);
        if app.lesson.as_ref().is_some_and(|r| r.capture.is_none()) {
            return;
        }
    }
    panic!("run did not finish");
}

fn set_values(app: &mut BioNetApp, vals: &[ParamSet]) {
    for v in vals {
        app.set_lesson_control(&v.pop, &v.name, v.value);
    }
}

/// One play of lesson `entry` by `who`, through the runner (the "launched from the map" path).
fn play(app: &mut BioNetApp, clock: &ManualClock, entry: usize, who: &Learner) {
    app.transport.speed_slider = 1.0;
    app.game.pending_launch = Some(LaunchFrom::Map);
    app.start_lesson(entry).expect("start");
    sync(app);
    let lesson = app.lesson.as_ref().unwrap().lesson.clone();
    let wrong = |step: &str| who.all_wrong || who.wrong.get(&lesson.id).is_some_and(|s| s.contains(step));
    for (i, step) in lesson.steps.iter().enumerate() {
        assert_eq!(app.lesson.as_ref().unwrap().current, i, "step {}", step.id);
        match &step.body {
            StepBody::Narrative { .. } => {
                app.debug_complete_tasks();
                app.lesson_next();
                sync(app);
            }
            StepBody::Prediction { answer, observe, .. } => {
                let w = wrong(&step.id);
                match answer {
                    Answer::Choice { correct, .. } => app.apply_lesson_event(LessonEvent::Choose(if w { usize::from(*correct == 0) } else { *correct })),
                    Answer::Numeric { value, tol, .. } => app.apply_lesson_event(LessonEvent::SetNumeric(if w { value + 10.0 * tol } else { *value })),
                }
                app.apply_lesson_event(LessonEvent::LockGuess);
                sync(app);
                if !observe.is_empty() {
                    app.start_experiment(false);
                    sync(app);
                    drive(app, clock);
                }
                app.lesson_next();
                sync(app);
            }
            StepBody::Manipulation { expect_params, .. } => {
                if who.show_answer {
                    app.show_answer();
                    sync(app);
                } else {
                    let vals: Vec<ParamSet> = if step.solution.is_empty() {
                        expect_params.iter().map(|p| ParamSet { pop: p.pop.clone(), name: p.name.clone(), value: p.value }).collect()
                    } else {
                        step.solution.clone()
                    };
                    set_values(app, &vals);
                    sync(app);
                }
                app.start_experiment(false);
                sync(app);
                drive(app, clock);
                assert_passed(app, i, &step.id);
                app.lesson_tick();
                sync(app);
                app.lesson_next();
                sync(app);
            }
            StepBody::Challenge { hints, .. } => {
                let n = if who.all_hints { hints.len() } else { who.hints.get(&(lesson.id.clone(), step.id.clone())).copied().unwrap_or(0) };
                for _ in 0..n {
                    app.apply_lesson_event(LessonEvent::MoreHint);
                    sync(app);
                }
                if who.show_answer {
                    app.show_answer();
                    sync(app);
                } else {
                    set_values(app, &step.solution);
                    sync(app);
                }
                app.start_experiment(false);
                sync(app);
                drive(app, clock);
                assert_passed(app, i, &step.id);
                app.lesson_tick();
                sync(app);
                app.lesson_next();
                sync(app);
            }
            StepBody::Checkpoint { .. } => {
                app.start_experiment(false);
                sync(app);
                drive(app, clock);
                assert_passed(app, i, &step.id);
                app.lesson_tick();
                sync(app);
                app.lesson_next();
                sync(app);
            }
            StepBody::Reflection { .. } => {
                app.apply_lesson_event(LessonEvent::SetText("a spike is a short pulse".into()));
                sync(app);
                app.apply_lesson_event(LessonEvent::SubmitReflection);
                sync(app);
                app.lesson_next();
                sync(app);
            }
        }
    }
    assert!(app.lesson.as_ref().unwrap().completed, "{} not completed", lesson.id);
    for k in 0..lesson.quiz.len() {
        if who.quiz_first_wrong {
            app.game_emit(GameEvent::QuizAnswered { lesson: lesson.id.clone(), index: k, correct: false });
        }
        app.game_emit(GameEvent::QuizAnswered { lesson: lesson.id.clone(), index: k, correct: true });
    }
    app.leave_lesson();
    sync(app);
}

fn assert_passed(app: &BioNetApp, i: usize, id: &str) {
    let rep = app.lesson.as_ref().unwrap().steps[i].report.clone().unwrap_or_else(|| panic!("no report for {id}"));
    assert_eq!(rep.outcome, Outcome::Passed, "step {id}: {:?}", rep.conditions);
}

fn run_world(who: &Learner) -> BioNetApp {
    let (mut app, clock) = app_with_ref();
    for entry in 0..7 {
        play(&mut app, &clock, entry, who);
    }
    app
}

fn stars(app: &BioNetApp) -> Vec<u8> {
    app.lessons.iter().take(7).map(|e| app.game.core.profile.best_stars(&e.lesson.as_ref().unwrap().id)).collect()
}

fn badges(app: &BioNetApp) -> Vec<String> {
    app.game.core.profile.badges.keys().cloned().collect()
}

fn sorted(v: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = v.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

const STRONG: &[&str] = &["first_level", "world:practice", "boss:practice", "boss_1", "shiny_5", "self_starter", "sharp_eye_10", "quiz_10"];

#[test]
fn runner_p1_perfect() {
    let app = run_world(&Learner::perfect());
    assert_eq!(stars(&app), vec![3; 7]);
    assert_eq!(app.game.core.xp(), 1130);
    assert_eq!(app.game.core.rank_title(app.game.core.rank()), "Synapse Wrangler");
    assert_eq!(badges(&app), sorted(STRONG));
    let today = crate::game::review::today_utc();
    let r = &app.game.core.profile.review;
    assert_eq!((r.values().filter(|c| c.due == today + 1).count(), r.values().filter(|c| c.due == today + 3).count()), (0, 18));
    assert!(app.lessons.iter().take(7).all(|e| app.progress.lessons[&e.lesson.as_ref().unwrap().id].completed), "learn's progress stays the truth");
}

#[test]
fn runner_p2_struggling() {
    let app = run_world(&Learner::struggling());
    assert_eq!(stars(&app), vec![1; 7]);
    assert_eq!(app.game.core.xp(), 340);
    assert_eq!(app.game.core.rank_title(app.game.core.rank()), "Membrane Tinkerer");
    assert_eq!(badges(&app), sorted(&["first_level", "world:practice", "boss:practice", "boss_1"]));
    assert_eq!(app.game.core.profile.review.len(), 39);
}

#[test]
fn runner_p3_mixed() {
    let app = run_world(&Learner::mixed());
    assert_eq!(stars(&app), vec![3, 3, 2, 1, 3, 3, 3]);
    assert_eq!(app.game.core.xp(), 1050);
    assert_eq!(badges(&app), sorted(STRONG));
}

#[test]
fn runner_game_off_records_without_banners() {
    let (mut app, clock) = app_with_ref();
    app.game.core.set_teacher(crate::game::profile::TeacherSettings { game_features: crate::game::profile::GameFeatures::Off, ..Default::default() });
    for entry in 0..7 {
        play(&mut app, &clock, entry, &Learner::perfect());
    }
    assert_eq!(app.game.core.total_stars(), 21);
    assert!(app.game.core.banners.is_empty());
    assert!(app.game_strip_ctx().is_none());
}

#[test]
fn hooks_emit_attempt_details() {
    let (mut app, clock) = app_with_ref();
    let mut who = Learner::perfect();
    who.hints.insert(("bionet.lesson.01_lif".into(), "hit_40hz".into()), 2);
    play(&mut app, &clock, 1, &who);
    let r = &app.game.core.profile.levels["bionet.lesson.01_lif"];
    assert_eq!(r.best_stars, 2, "two hints cost the Master star");
    let best = r.best.as_ref().unwrap();
    assert_eq!((best.hints_used, best.preds_right, best.preds_total), (2, 4, 4));
    assert!(best.runs_total >= 4, "manipulation, challenge and prediction runs counted");
    assert_eq!(r.attempts, 1);
}
