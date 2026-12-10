//! Reference-solution playthroughs through the real app path: BioNetApp + lesson runner + RefClient + check().
use crate::app::BioNetApp;
use crate::lesson::LessonEvent;
use crate::mock::{ManualClock, MockEngine};
use crate::refclient::RefClient;
use crate::engine::EngineStatus;
use crate::transport::TransportCmd;
use bionet_lesson::{Answer, Outcome, ParamSet, StepBody};
use egui::{pos2, vec2, Rect};

fn pump_ready(app: &mut BioNetApp, clock: &ManualClock) {
    app.canvas_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
    for _ in 0..20 {
        app.flush();
        clock.advance(16.6667);
        app.pump_engine();
        if app.status == EngineStatus::Ready {
            return;
        }
    }
    panic!("engine never became ready: {:?}", app.status);
}

pub(crate) fn app_with_ref() -> (BioNetApp, ManualClock) {
    let clock = ManualClock::new();
    let engine = RefClient::new(Box::new(clock.clone()));
    let (cat, errs) = crate::library::load_catalog();
    assert!(errs.is_empty(), "{errs:?}");
    let mut app = BioNetApp::new(Box::new(engine), cat);
    pump_ready(&mut app, &clock);
    (app, clock)
}

pub(crate) fn drive(app: &mut BioNetApp, clock: &ManualClock, until: impl Fn(&BioNetApp) -> bool, max_iters: usize) {
    for _ in 0..max_iters {
        clock.advance(16.6667);
        app.pump_engine();
        app.lesson_tick();
        app.flush();
        if until(app) {
            return;
        }
    }
    panic!("drive: condition not reached");
}

pub(crate) fn capture_none(a: &BioNetApp) -> bool {
    a.lesson.as_ref().is_some_and(|r| r.capture.is_none())
}

fn play(entry: usize, fallback: &[(&str, Vec<ParamSet>)]) {
    let (mut app, clock) = app_with_ref();
    app.transport.speed_slider = 1.0;
    app.start_lesson(entry).expect("start");
    let lesson = app.lesson.as_ref().unwrap().lesson.clone();
    for (i, step) in lesson.steps.iter().enumerate() {
        assert_eq!(app.lesson.as_ref().unwrap().current, i, "step {}", step.id);
        match &step.body {
            StepBody::Narrative { .. } => {
                app.debug_complete_tasks();
                app.lesson_next();
            }
            StepBody::Prediction { answer, observe, .. } => {
                match answer {
                    Answer::Choice { correct, .. } => app.apply_lesson_event(LessonEvent::Choose(*correct)),
                    Answer::Numeric { value, .. } => app.apply_lesson_event(LessonEvent::SetNumeric(*value)),
                }
                app.apply_lesson_event(LessonEvent::LockGuess);
                if !observe.is_empty() {
                    app.start_experiment(false);
                    drive(&mut app, &clock, capture_none, 100_000);
                }
                assert!(app.lesson.as_ref().unwrap().steps[i].done, "step {} not done", step.id);
                app.lesson_next();
            }
            StepBody::Manipulation { .. } | StepBody::Challenge { .. } => {
                let mut overrides: Vec<ParamSet> = vec![];
                if !step.solution.is_empty() || matches!(step.body, StepBody::Manipulation { .. }) {
                    app.show_answer();
                }
                if let Some((_, vals)) = fallback.iter().find(|(id, _)| *id == step.id) {
                    for v in vals {
                        app.set_lesson_control(&v.pop, &v.name, v.value);
                    }
                }
                let run = app.lesson.as_ref().unwrap();
                for c in &step.controls.changeable {
                    let id = run.pop_map[&c.pop];
                    overrides.push(ParamSet { pop: c.pop.clone(), name: c.name.clone(), value: app.model.param(id, &c.name).unwrap() });
                }
                let net = lesson.network_for_step(step, &overrides);
                for ps in &net.pops {
                    let id = run.pop_map[&ps.id];
                    for (n, v) in &ps.params {
                        assert_eq!(app.model.param(id, n), Some(*v), "step {} {}.{}", step.id, ps.id, n);
                    }
                }
                app.start_experiment(false);
                drive(&mut app, &clock, capture_none, 100_000);
                finish_run_step(&mut app, i, &step.id);
                app.lesson_next();
            }
            StepBody::Checkpoint { .. } => {
                app.start_experiment(false);
                drive(&mut app, &clock, capture_none, 100_000);
                finish_run_step(&mut app, i, &step.id);
                app.lesson_next();
            }
            StepBody::Reflection { .. } => {
                app.apply_lesson_event(LessonEvent::SetText("a spike is a short pulse".into()));
                app.apply_lesson_event(LessonEvent::SubmitReflection);
                app.lesson_next();
            }
        }
    }
    let run = app.lesson.as_ref().unwrap();
    assert!(run.completed);
    assert!(app.progress.lessons[&lesson.id].completed);
    assert!(run.celebrate.is_some());
}

fn finish_run_step(app: &mut BioNetApp, i: usize, id: &str) {
    let rep = app.lesson.as_ref().unwrap().steps[i].report.clone().unwrap_or_else(|| panic!("no report for {id}"));
    if rep.outcome != Outcome::Passed {
        let mut msg = format!("step {id} failed:\n");
        for c in &rep.conditions {
            msg.push_str(&format!("  {} measured {:?} passed {}\n", c.description, c.measured, c.passed));
        }
        panic!("{msg}");
    }
    app.lesson_tick();
}

#[test]
fn lesson0_playthrough() {
    play(0, &[]);
}

#[test]
fn lesson1_playthrough() {
    play(1, &[]);
}

#[test]
fn lesson2_playthrough() {
    play(2, &[]);
}

#[test]
fn lesson3_playthrough() {
    play(3, &[]);
}

#[test]
fn lesson4_playthrough() {
    play(4, &[]);
}

#[test]
fn lesson5_playthrough() {
    play(5, &[]);
}

#[test]
fn lesson6_playthrough() {
    play(6, &[]);
}

#[test]
fn every_embedded_lesson_has_a_playthrough() {
    let (app, _) = app_with_ref();
    // Lessons 00-06 run on the in-process reference engine and each has a play() test here. Book lessons
    // (`1N_book_*`, docs/plans/book-gap.md section 7.4) use generated components, run on the Julia engine and are
    // graded by the L-harness book checker instead, so they are not counted here.
    // game bosses and labs (dir `game/...`) are played by the game checker (bionet-game-check), not here
    let core = app.lessons.iter().filter(|e| !e.dir.contains("_book_") && !e.dir.starts_with("game/")).count();
    assert_eq!(core, 7, "a new non-book lesson needs a play() test");
    // book lessons that use features the runner lacks are gated off (NEEDS LF3, tutorial::avail::gate_builtin)
    assert!(app.lessons.iter().filter(|e| !e.dir.contains("_book_")).all(|e| e.lesson.is_ok()), "{:?}", app.lessons.iter().map(|e| e.lesson.as_ref().err()).collect::<Vec<_>>());
}

#[test]
fn enter_step_resets_params() {
    let (mut app, _clock) = app_with_ref();
    app.start_lesson(1).unwrap();
    app.debug_mark_done_until(3);
    app.lesson_goto(3);
    app.set_lesson_control("cell_a", "c_m", 500.0);
    let id = app.lesson.as_ref().unwrap().pop_map["cell_a"];
    assert_eq!(app.model.param(id, "c_m"), Some(500.0));
    app.enter_step(6);
    assert_eq!(app.model.param(id, "c_m"), Some(250.0));
    assert_eq!(app.model.param(id, "i_e"), Some(0.0));
}

#[test]
fn control_change_stops_capture() {
    let (mut app, clock) = app_with_ref();
    app.transport.speed_slider = 0.75;
    app.start_lesson(1).unwrap();
    app.debug_mark_done_until(3);
    app.lesson_goto(3);
    app.start_experiment(false);
    drive(&mut app, &clock, |a| a.lesson.as_ref().unwrap().capture.as_ref().is_some_and(|c| c.armed), 100);
    app.set_lesson_control("cell_a", "c_m", 500.0);
    assert!(app.lesson.as_ref().unwrap().capture.is_none());
    assert_eq!(app.toasts.back().unwrap().0, "You changed a setting. Run the experiment again to check.");
}

#[test]
fn mock_engine_blocks_experiments() {
    let clock = ManualClock::new();
    let engine = MockEngine::new(Box::new(clock.clone()));
    let (cat, _) = crate::library::load_catalog();
    let mut app = BioNetApp::new(Box::new(engine), cat);
    pump_ready(&mut app, &clock);
    assert!(!app.lesson_experiments_allowed());
    app.start_lesson(1).unwrap();
    app.debug_mark_done_until(2);
    app.lesson_goto(2);
    app.start_experiment(false);
    assert!(app.lesson.as_ref().unwrap().capture.is_none());
}

#[test]
fn live_ticks_fill_in_order() {
    let (mut app, clock) = app_with_ref();
    app.start_lesson(1).unwrap();
    app.debug_mark_done_until(2);
    app.lesson_goto(2);
    app.transport.speed_slider = 0.75;
    app.start_experiment(false);
    let t_of = |a: &BioNetApp| match a.lesson.as_ref().unwrap().capture.as_ref().and_then(|c| c.frames.last()) {
        Some(bionet_proto::Event::Frame { t_ms, .. }) => *t_ms,
        _ => 0.0,
    };
    drive(&mut app, &clock, |a| t_of(a) > 20.05, 1000);
    let live = app.lesson.as_ref().unwrap().capture.as_ref().unwrap().live.clone();
    assert_eq!(live[0], Some(true));
    assert_eq!(live[1], None);
    drive(&mut app, &clock, capture_none, 1000);
    let rep = app.lesson.as_ref().unwrap().steps[2].report.clone().unwrap();
    assert_eq!(rep.outcome, Outcome::Passed);
}

// ---------------------------------------------------------------- L-runplan: every lessonfmt feature through the runner

use crate::lesson::run::prediction_observes;
use crate::lesson::LessonEntry;
use crate::tutorial::avail::{full_engine_needs, gate, GateEnv, INSTRUMENT_KINDS};
use bionet_lesson::{Engine, Lesson};

/// Append the gated (playable) copy of tutorial lesson `short` to `app.lessons`; returns its entry.
fn push_tutorial(app: &mut BioNetApp, short: &str) -> usize {
    let env = GateEnv { catalog: &app.catalog, instruments: &INSTRUMENT_KINDS, julia: true };
    let g = gate(&app.tutorial.data.lessons[short], &env);
    let lesson = g.lesson.unwrap_or_else(|| panic!("{short}: not playable: {:?} {:?}", g.error, g.unmet));
    app.lessons.push(LessonEntry { dir: format!("tutorial/{short}"), number: 1, lesson: Ok(lesson) });
    app.lessons.len() - 1
}

fn report_failure(step: &str, rep: Option<&bionet_lesson::StepReport>) -> String {
    match rep {
        None => format!("{step}: no report (the run did not start or finish)"),
        Some(r) => {
            let mut msg = format!("{step}: {:?}", r.outcome);
            for c in r.conditions.iter().filter(|c| !c.passed) {
                msg.push_str(&format!("\n    {} measured {:?} error {:?}", c.description, c.measured, c.error));
            }
            msg
        }
    }
}

/// The reference learner (solution / expected values, correct predictions) through the real runner. `drive` runs the
/// app until the experiment ended. Returns one message per step that did not pass.
fn play_reference(app: &mut BioNetApp, entry: usize, drive: &mut dyn FnMut(&mut BioNetApp)) -> Vec<String> {
    app.transport.speed_slider = 1.0;
    app.start_lesson(entry).expect("start");
    let lesson = app.lesson.as_ref().unwrap().lesson.clone();
    let mut fails = Vec::new();
    for (i, step) in lesson.steps.iter().enumerate() {
        if app.lesson.as_ref().unwrap().current != i {
            fails.push(format!("{}: runner stuck at step {}", step.id, app.lesson.as_ref().unwrap().current));
            break;
        }
        let run_it = |app: &mut BioNetApp, drive: &mut dyn FnMut(&mut BioNetApp)| {
            app.start_experiment(false);
            if app.lesson.as_ref().unwrap().capture.is_some() {
                drive(app);
            }
        };
        match &step.body {
            StepBody::Narrative { .. } => app.debug_complete_tasks(),
            StepBody::Prediction { answer, .. } => {
                match answer {
                    Answer::Choice { correct, .. } => app.apply_lesson_event(LessonEvent::Choose(*correct)),
                    Answer::Numeric { value, .. } => app.apply_lesson_event(LessonEvent::SetNumeric(*value)),
                }
                app.apply_lesson_event(LessonEvent::LockGuess);
                if prediction_observes(step) {
                    run_it(app, drive);
                }
                if !app.lesson.as_ref().unwrap().steps[i].done {
                    fails.push(report_failure(&step.id, app.lesson.as_ref().unwrap().steps[i].report.as_ref()));
                }
            }
            StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. } => {
                if app.step_builds() {
                    app.complete_circuit();
                } else if app.has_answer() {
                    app.show_answer();
                }
                run_it(app, drive);
                let st = &app.lesson.as_ref().unwrap().steps[i];
                if st.report.as_ref().map(|r| r.outcome) != Some(Outcome::Passed) {
                    fails.push(report_failure(&step.id, st.report.as_ref()));
                }
            }
            StepBody::Reflection { .. } => {
                app.apply_lesson_event(LessonEvent::SetText("my answer".into()));
                app.apply_lesson_event(LessonEvent::SubmitReflection);
            }
        }
        app.lesson_tick();
        if !app.lesson.as_ref().unwrap().steps[i].done {
            app.debug_mark_done_until(i + 1); // keep going to collect every failure
        }
        app.lesson_next();
    }
    fails
}

fn ref_drive(clock: &ManualClock) -> impl FnMut(&mut BioNetApp) + '_ {
    move |app: &mut BioNetApp| drive(app, clock, capture_none, 200_000)
}

fn step_report(app: &BioNetApp, id: &str) -> bionet_lesson::StepReport {
    let run = app.lesson.as_ref().unwrap();
    let i = run.lesson.steps.iter().position(|s| s.id == id).unwrap();
    run.steps[i].report.clone().unwrap_or_else(|| panic!("no report for {id}"))
}

#[test]
fn protocol_lesson_t03_07_plays_on_ref() {
    let (mut app, clock) = app_with_ref();
    let e = push_tutorial(&mut app, "t03_07_shunting");
    let fails = play_reference(&mut app, e, &mut ref_drive(&clock));
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    let run = app.lesson.as_ref().unwrap();
    let r = &run.results.runs["gaba_a_b"];
    assert_eq!(r.applied.len(), 2);
    assert!(r.applied.iter().all(|a| a.at_step == 300 && a.value == 0.0));
    assert_eq!(step_report(&app, "gaba_a_b").outcome, Outcome::Passed);
    // the sender fired once before 30 ms and never after its drive was switched off at the stamp
    let spikes: Vec<f64> = r.spikes.get("gaba_a").map(|v| v.iter().map(|s| s.1).collect()).unwrap_or_default();
    assert_eq!(spikes.len(), 1, "{spikes:?}");
    assert!(spikes[0] < 30.0);
    assert!(run.completed);
}

#[test]
fn sweep_lesson_t02_07_plays_on_ref() {
    let (mut app, clock) = app_with_ref();
    let e = push_tutorial(&mut app, "t02_07_isi_fi");
    app.start_lesson(e).unwrap();
    let pop = app.lesson.as_ref().unwrap().pop_map["cell_b"];
    let before = app.model.param(pop, "i_e");
    app.lesson.take();
    let fails = play_reference(&mut app, e, &mut ref_drive(&clock));
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    let run = app.lesson.as_ref().unwrap();
    assert_eq!(run.results.sweeps["fi_sweep"].len(), 10);
    let rep = step_report(&app, "fi_sweep");
    let sw = rep.sweep.as_ref().unwrap();
    assert_eq!(sw.x.first(), Some(&150.0));
    assert_eq!(sw.y.first(), Some(&Some(0.0)));
    assert!(sw.y[9].unwrap() > 300.0, "{sw:?}");
    // the swept value is put back afterwards
    assert_eq!(app.model.param(pop, "i_e"), before);
    // the step's sweep_curve instrument received the curve
    let p = app.instruments.panels.iter().find(|p| p.spec.kind() == "sweep_curve").expect("sweep_curve panel");
    assert_eq!(p.sweep.as_ref().unwrap().points.len(), 10);
}

#[test]
fn projection_knob_t01_02_plays_on_ref() {
    let (mut app, clock) = app_with_ref();
    let e = push_tutorial(&mut app, "t01_02_synapse_dale");
    let fails = play_reference(&mut app, e, &mut ref_drive(&clock));
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    let run = app.lesson.as_ref().unwrap();
    let s = run.lesson.steps.iter().find(|s| !s.controls.proj_changeable.is_empty()).expect("a projection knob step");
    let r = &run.results.runs[&s.id];
    let want = Lesson::learner_solution(s).projs;
    assert!(!want.is_empty());
    for w in want {
        assert_eq!(r.proj_param(&w.proj, &w.name), Some(w.value), "{}", s.id);
    }
}

#[test]
fn projection_controls_clamp_snap_and_stale_the_run() {
    let (mut app, clock) = app_with_ref();
    let e = push_tutorial(&mut app, "t01_02_synapse_dale");
    app.start_lesson(e).unwrap();
    let run = app.lesson.as_ref().unwrap();
    let i = run.lesson.steps.iter().position(|s| !s.controls.proj_changeable.is_empty()).unwrap();
    let c = run.lesson.steps[i].controls.proj_changeable[0].clone();
    let j = run.proj_map[&c.proj];
    app.debug_mark_done_until(i);
    app.lesson_goto(i);
    app.set_lesson_proj_control(&c.proj, &c.name, c.max + 100.0);
    assert_eq!(super::plan::proj_value(&app.model, j, &c.name), Some(c.max));
    app.start_experiment(false);
    drive(&mut app, &clock, |a| a.lesson.as_ref().unwrap().capture.as_ref().is_some_and(|c| c.armed), 100);
    app.apply_lesson_event(LessonEvent::SetProjControl(c.proj.clone(), c.name.clone(), c.min));
    assert!(app.lesson.as_ref().unwrap().capture.is_none());
    assert_eq!(app.toasts.back().unwrap().0, "You changed a setting. Run the experiment again to check.");
    // leaving the step puts the lesson's value back
    app.enter_step(0);
    let base = app.lesson.as_ref().unwrap().lesson.network.projs.iter().find(|q| q.id == c.proj).unwrap().clone();
    let want = if c.name == "weight" { Some(base.weight) } else { base.params.iter().find(|(n, _)| *n == c.name).map(|(_, v)| *v).or(super::plan::proj_value(&app.model, j, &c.name)) };
    assert_eq!(super::plan::proj_value(&app.model, j, &c.name), want);
}

#[test]
fn transport_pause_holds_the_player_and_stop_cancels_a_sweep() {
    let (mut app, clock) = app_with_ref();
    let e = push_tutorial(&mut app, "t02_07_isi_fi");
    app.start_lesson(e).unwrap();
    let i = app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "fi_sweep").unwrap();
    let pop = app.lesson.as_ref().unwrap().pop_map["cell_b"];
    let before = app.model.param(pop, "i_e");
    app.debug_mark_done_until(i);
    app.lesson_goto(i);
    app.transport.speed_slider = 0.75;
    app.start_experiment(false);
    drive(&mut app, &clock, |a| a.lesson.as_ref().unwrap().capture.as_ref().is_some_and(|c| c.received() > 50), 1000);
    app.run_transport(TransportCmd::Pause);
    assert!(!app.transport.running);
    let sent = app.lesson.as_ref().unwrap().capture.as_ref().unwrap().player.sent;
    for _ in 0..20 {
        clock.advance(16.6667);
        app.pump_engine();
        app.lesson_tick();
        app.flush();
    }
    assert_eq!(app.lesson.as_ref().unwrap().capture.as_ref().unwrap().player.sent, sent, "paused: no more steps");
    app.run_transport(TransportCmd::Run);
    assert!(app.transport.running);
    drive(&mut app, &clock, |a| a.lesson.as_ref().unwrap().capture.as_ref().is_some_and(|c| c.sweep.as_ref().is_some_and(|s| s.index() >= 1)), 100_000);
    assert_ne!(app.model.param(pop, "i_e"), before, "a later point is being run");
    app.apply_lesson_event(LessonEvent::StopExperiment);
    assert!(app.lesson.as_ref().unwrap().capture.is_none());
    assert_eq!(app.model.param(pop, "i_e"), before, "Stop puts the swept value back");
    assert!(!app.lesson.as_ref().unwrap().results.sweeps.contains_key("fi_sweep"));
}

#[test]
fn projection_probes_are_refused_on_the_practice_engine() {
    let (mut app, _clock) = app_with_ref();
    // short-term plasticity: the built-in engine records only a Learn link's strength
    let e = push_tutorial(&mut app, "t03_11_plasticity_types");
    app.start_lesson(e).unwrap();
    let i = app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.body.needs_run()).unwrap();
    app.debug_mark_done_until(i);
    app.lesson_goto(i);
    app.start_experiment(false);
    assert!(app.lesson.as_ref().unwrap().capture.is_none());
    let t = &app.toasts.back().unwrap().0;
    assert!(t.contains("needs the full engine") && t.contains("record synapse weights"), "{t}");
    assert!(!crate::tutorial::experiments_allowed(&app));
}

/// Every `engine: any` tutorial lesson (without full-engine features) passes with the reference learner on bionet-ref
/// through the real runner.
#[test]
fn every_practice_tutorial_lesson_plays_on_ref() {
    let (mut app, clock) = app_with_ref();
    let ids: Vec<String> = app.tutorial.data.lessons.keys().cloned().collect();
    let mut all = Vec::new();
    let mut played = 0;
    for id in ids {
        let env = GateEnv { catalog: &app.catalog, instruments: &INSTRUMENT_KINDS, julia: true };
        let Some(l) = gate(&app.tutorial.data.lessons[&id], &env).lesson else { continue };
        if l.engine != Engine::Any || !full_engine_needs(&l).is_empty() || !l.steps.iter().any(|s| s.body.needs_run() || prediction_observes(s)) {
            continue;
        }
        let e = push_tutorial(&mut app, &id);
        let fails = play_reference(&mut app, e, &mut ref_drive(&clock));
        played += 1;
        all.extend(fails.into_iter().map(|f| format!("{id}/{f}")));
        app.leave_lesson();
    }
    eprintln!("runplan: {played} practice-engine tutorial lessons played");
    assert!(played >= 5);
    assert!(all.is_empty(), "{}", all.join("\n"));
}

// ---------------------------------------------------------------- Julia engine (skipped without Julia or codegen)

#[cfg(feature = "julia")]
mod julia {
    use super::*;
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    fn julia_program() -> Option<String> {
        if let Some(j) = std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty()) {
            return Some(j);
        }
        let path = std::env::var_os("PATH")?;
        std::env::split_paths(&path).map(|d| d.join("julia")).find(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned())
    }

    fn codegen_program() -> Option<PathBuf> {
        if let Some(c) = std::env::var(bionet_host::CODEGEN_ENV).ok().filter(|s| !s.is_empty()) {
            return Some(PathBuf::from(c));
        }
        let exe = std::env::current_exe().ok()?;
        let name = format!("bionet-codegen-julia{}", std::env::consts::EXE_SUFFIX);
        let dir = exe.parent()?;
        [dir.join(&name), dir.parent()?.join(&name)].into_iter().find(|p| p.is_file())
    }

    /// The app on the Julia engine, or None (with a message) when Julia or the codegen CLI is unavailable.
    fn app_with_julia() -> Option<BioNetApp> {
        let (Some(program), Some(codegen)) = (julia_program(), codegen_program()) else {
            eprintln!("SKIP: Julia engine unavailable (set BIONET_JULIA and BIONET_CODEGEN_JULIA, or build bionet-codegen-julia)");
            return None;
        };
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().ok()?;
        let mut cmd = bionet_host::EngineCommand::julia_default(&root).with_codegen(codegen);
        cmd.program = program;
        let mut cfg = bionet_host::HostConfig::new(cmd);
        cfg.startup_timeout = Duration::from_secs(900);
        cfg.load_component_timeout = Duration::from_secs(900);
        cfg.build_timeout = Duration::from_secs(900);
        let engine = crate::hostclient::HostAdapter::new(Box::new(bionet_host::ProcessClient::spawn(cfg)));
        let (cat, errs) = crate::library::load_catalog();
        assert!(errs.is_empty(), "{errs:?}");
        let mut app = BioNetApp::new(Box::new(engine), cat);
        app.canvas_rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 600.0));
        let t0 = Instant::now();
        while app.status != EngineStatus::Ready {
            app.flush();
            app.pump_engine();
            assert!(!matches!(app.status, EngineStatus::Failed(_)), "{:?}", app.status);
            assert!(t0.elapsed() < Duration::from_secs(1200), "Julia did not start");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_ne!(app.engine_name.as_deref(), Some("bionet-ref"));
        Some(app)
    }

    fn julia_drive(app: &mut BioNetApp) {
        let t0 = Instant::now();
        loop {
            let n = app.pump_engine();
            app.lesson_tick();
            app.flush();
            if app.lesson.as_ref().is_some_and(|r| r.capture.is_none()) {
                return;
            }
            assert!(t0.elapsed() < Duration::from_secs(1800), "run did not finish");
            if n == 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    /// One engine for the representative Julia lessons: per-step dt and a dt sweep (t05_06), projection probes,
    /// a protocol and a projection knob (t03_10), an HH f-I sweep (t04_07).
    #[test]
    fn julia_feature_playthroughs() {
        let Some(mut app) = app_with_julia() else { return };
        let mut all = Vec::new();
        for id in ["t05_06_stability", "t03_10_hebb_ltp", "t04_07_fi_type2"] {
            let e = push_tutorial(&mut app, id);
            let t0 = Instant::now();
            let fails = play_reference(&mut app, e, &mut julia_drive);
            eprintln!("runplan julia: {id} played in {:.1} s, {} failures", t0.elapsed().as_secs_f64(), fails.len());
            let run = app.lesson.as_ref().unwrap();
            match id {
                "t05_06_stability" => {
                    let r = &run.results.runs["unstable"];
                    assert_eq!(r.dt_ms, Some(0.0013));
                    assert_eq!(run.results.sweeps.get("find_limit").map(|v| v.len()), Some(7));
                    let dts: Vec<Option<f64>> = run.results.sweeps["find_limit"].iter().map(|r| r.dt_ms).collect();
                    assert_eq!(dts[0], Some(0.0011));
                }
                "t03_10_hebb_ltp" => {
                    let r = &run.results.runs["tetanus"];
                    assert_eq!(r.applied.len(), 2);
                    assert!(r.probes.iter().any(|p| p.pop == "syn" && p.state == "w" && !p.samples.is_empty()), "projection probe recorded");
                    let rr = &run.results.runs["runaway"];
                    assert_eq!(rr.proj_param("hebb", "a_minus"), Some(0.0));
                }
                _ => {
                    assert!(run.results.sweeps.contains_key("fi_sweep"));
                }
            }
            all.extend(fails.into_iter().map(|f| format!("{id}/{f}")));
            app.leave_lesson();
        }
        app.engine.send(bionet_proto::Command::Shutdown);
        assert!(all.is_empty(), "{}", all.join("\n"));
    }

    /// Every playable Julia tutorial lesson with the reference learner (long; only with `BIONET_RUNPLAN_ALL=1`).
    #[test]
    fn every_julia_tutorial_lesson_plays() {
        if std::env::var("BIONET_RUNPLAN_ALL").ok().as_deref() != Some("1") {
            eprintln!("SKIP: set BIONET_RUNPLAN_ALL=1 to play every Julia tutorial lesson");
            return;
        }
        let Some(mut app) = app_with_julia() else { return };
        let ids: Vec<String> = app.tutorial.data.lessons.keys().cloned().collect();
        let (mut all, mut played) = (Vec::new(), 0);
        for id in ids {
            let env = GateEnv { catalog: &app.catalog, instruments: &INSTRUMENT_KINDS, julia: true };
            let Some(l) = gate(&app.tutorial.data.lessons[&id], &env).lesson else { continue };
            if l.engine != Engine::Julia && full_engine_needs(&l).is_empty() {
                continue;
            }
            let e = push_tutorial(&mut app, &id);
            let t0 = Instant::now();
            let fails = play_reference(&mut app, e, &mut julia_drive);
            eprintln!("runplan julia: {id}: {:.1} s, {} failures", t0.elapsed().as_secs_f64(), fails.len());
            played += 1;
            all.extend(fails.into_iter().map(|f| format!("{id}/{f}")));
            app.leave_lesson();
        }
        app.engine.send(bionet_proto::Command::Shutdown);
        eprintln!("runplan julia: {played} lessons played");
        assert!(all.is_empty(), "{}", all.join("\n"));
    }
}
