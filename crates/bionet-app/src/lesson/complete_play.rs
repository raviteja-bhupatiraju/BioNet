//! "Complete the circuit" on every path step that builds, through the real app path on the built-in engine: from an
//! empty bench and from a half-built one the completed circuit passes the step's check; nothing is duplicated; the
//! hand-in records it; Undo takes it back as one step.
use super::playthrough::{app_with_ref, capture_none, drive};
use super::panel::step_runs;
use super::LessonEntry;
use crate::app::BioNetApp;
use crate::mock::ManualClock;
use crate::palette::PaletteEvent;
use bionet_lesson::{BuildSlot, Lesson, Outcome};
use std::path::{Path, PathBuf};

fn lesson_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).expect("tutorial/path").filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            lesson_files(&p, out);
        } else if p.file_name().is_some_and(|n| n == "lesson.json") {
            out.push(p);
        }
    }
}

/// Every lesson of `tutorial/path/**` with the indices of its steps that build.
fn path_build_steps() -> Vec<(Lesson, Vec<usize>)> {
    let mut files = Vec::new();
    lesson_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tutorial/path"), &mut files);
    assert!(files.len() > 40, "the path lessons are found: {}", files.len());
    files
        .iter()
        .map(|f| Lesson::from_json(&std::fs::read_to_string(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display())))
        .map(|l| {
            let k = l.steps.iter().enumerate().filter(|(_, s)| super::complete::builds(s)).map(|(k, _)| k).collect();
            (l, k)
        })
        .filter(|(_, k): &(Lesson, Vec<usize>)| !k.is_empty())
        .collect()
}

fn open_at(lesson: &Lesson, step: usize) -> (BioNetApp, ManualClock) {
    let (mut app, clock) = app_with_ref();
    app.lessons.push(LessonEntry { dir: lesson.id.clone(), number: 1, lesson: Ok(lesson.clone()) });
    app.transport.speed_slider = 1.0;
    app.start_lesson(app.lessons.len() - 1).expect("start");
    app.fast_forward_lesson(step);
    app.lesson_tick();
    (app, clock)
}

/// What the student builds before pressing Complete: the first ghost, or one part of the solution's kind with the
/// shelf's settings.
fn half_build(app: &mut BioNetApp) {
    let run = app.lesson.as_ref().unwrap();
    let step = &run.lesson.steps[run.current];
    let comp = match (step.build.first(), &run.lesson.solution_network) {
        (Some(BuildSlot::Pop(id)), _) => run.lesson.network.pops.iter().find(|p| p.id == *id).map(|p| p.component.clone()),
        (Some(BuildSlot::Proj(_)), _) => None,
        (None, Some(sol)) => sol.pops.iter().find(|p| !run.pop_map.contains_key(&p.id)).map(|p| p.component.clone()),
        (None, None) => None,
    };
    if let Some(c) = comp {
        app.apply_palette(vec![PaletteEvent::CreateAtCenter(c)]);
        app.lesson_tick();
    }
}

/// The step's check after Complete: its run passes, or (a step without a run) every build goal ticks.
fn check_passes(app: &mut BioNetApp, clock: &ManualClock) -> Result<(), String> {
    app.lesson_tick();
    let run = app.lesson.as_ref().unwrap();
    if let Some(g) = run.live_goals.iter().find(|g| !g.passed) {
        return Err(format!("build goal open: {}", g.description));
    }
    if !step_runs(run) {
        return Ok(());
    }
    app.start_experiment(false);
    if app.lesson.as_ref().unwrap().capture.is_none() {
        return Err("the experiment did not start".into());
    }
    drive(app, clock, capture_none, 400_000);
    let run = app.lesson.as_ref().unwrap();
    let rep = run.steps[run.current].report.as_ref().ok_or("no report")?;
    match rep.outcome {
        Outcome::Passed => Ok(()),
        _ => Err(rep.conditions.iter().filter(|c| !c.passed).map(|c| format!("{} (measured {:?}) {:?}", c.description, c.measured, c.error)).collect::<Vec<_>>().join("; ")),
    }
}

fn complete_every_step(half: bool) {
    let mut failed = Vec::new();
    let mut n = 0;
    for (lesson, steps) in path_build_steps() {
        for k in steps {
            let (mut app, clock) = open_at(&lesson, k);
            if half {
                half_build(&mut app);
            }
            assert!(app.step_builds(), "{} {}: Complete is offered", lesson.id, lesson.steps[k].id);
            app.complete_circuit();
            n += 1;
            let pops = app.model.pops.len();
            if let Err(e) = check_passes(&mut app, &clock) {
                failed.push(format!("{} / {}: {e}", lesson.id, lesson.steps[k].id));
                continue;
            }
            let run = app.lesson.as_ref().unwrap();
            let free = run.lesson.steps[k].free_build.is_some() && run.lesson.steps.iter().all(|s| s.choose.is_none());
            if let Some(sol) = run.lesson.solution_network.as_ref().filter(|_| free) {
                assert_eq!(pops, sol.pops.len(), "{}: the student's part stands for a solution part", lesson.id);
            }
            // a second press adds nothing
            let before = app.model.to_spec();
            app.complete_circuit();
            assert!(before == app.model.to_spec(), "{}: Complete twice changes nothing", lesson.id);
        }
    }
    assert!(n >= 34, "every build step is tried: {n}");
    assert!(failed.is_empty(), "Complete did not pass {} of {n} steps:\n{}", failed.len(), failed.join("\n"));
}

#[test]
fn complete_passes_every_path_build_step_from_an_empty_bench() {
    complete_every_step(false);
}

#[test]
fn complete_passes_every_path_build_step_from_a_half_built_bench() {
    complete_every_step(true);
}

fn walker() -> Lesson {
    Lesson::from_json(include_str!("../../../../tutorial/path/s3_circuits/c3_walker/lesson.json")).unwrap()
}

/// Undo takes the whole completion back in one step; Redo puts it back.
#[test]
fn undo_takes_the_completion_back_in_one_step() {
    let lesson = walker();
    let k = lesson.steps.iter().position(|s| s.free_build.is_some()).unwrap();
    let (mut app, _clock) = open_at(&lesson, k);
    let before = app.model.to_spec();
    let depth = app.undo.undo_len();
    app.apply_command(crate::shortcuts::AppCommand::CompleteCircuit);
    let done = app.model.to_spec();
    assert!(done != before && done.pops.len() > before.pops.len(), "the shortcut completes the circuit");
    assert_eq!(app.undo.undo_len(), depth + 1);
    assert_eq!(app.undo.undo_label(), Some(super::complete::LABEL));
    app.do_undo();
    assert!(app.model.to_spec() == before, "one Undo restores the bench");
    app.do_redo();
    assert!(app.model.to_spec() == done);
}

/// The build slots of lesson 1.2: Complete fills the ghost and Next opens.
#[test]
fn a_ghost_step_completes_and_proceeds() {
    let lesson = Lesson::from_json(include_str!("../../../../tutorial/path/s1_spark/p1_2_louder_means_faster/lesson.json")).unwrap();
    let k = lesson.steps.iter().position(|s| !s.build.is_empty()).unwrap();
    let (mut app, _clock) = open_at(&lesson, k);
    assert!(!app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed));
    app.apply_lesson_event(super::LessonEvent::CompleteCircuit);
    app.lesson_tick();
    let run = app.lesson.as_ref().unwrap();
    assert!(run.live_goals.iter().all(|g| g.passed), "{:?}", run.live_goals);
    assert!(super::ghost::pending(run, &app.model, k).is_empty());
    assert!(!app.completed_by_app(), "a lesson keeps no record");
    app.lesson_next();
    assert_eq!(app.lesson.as_ref().unwrap().current, k + 1);
}

/// A challenge the app completed says so in its work and hand-in, keeps saying so after leaving and reopening, and a
/// fresh attempt (Now try it yourself) starts without the mark.
#[test]
fn a_completed_challenge_is_recorded_as_completed_by_the_app() {
    let d = std::env::temp_dir().join(format!("bionet-complete-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let lesson = walker();
    let k = lesson.steps.iter().position(|s| s.free_build.is_some()).unwrap();
    let (mut app, clock) = open_at(&lesson, k);
    app.paths.docs = Some(d.join("docs"));
    assert!(!app.current_work().unwrap().completed_by_app);
    app.complete_circuit();
    assert!(app.completed_by_app());
    check_passes(&mut app, &clock).unwrap();
    crate::handin::tick(&mut app);
    let w = app.current_work().unwrap();
    assert!(w.completed_by_app && w.answers_shown == 1, "the work says the app completed it");
    assert!(w.to_json().contains("\"completed_by_app\": true"));
    let p = app.hand_in(None).unwrap();
    assert!(crate::handin::HandIn::parse(&std::fs::read_to_string(p).unwrap()).unwrap().completed_by_app);
    // left and reopened: the mark comes back with the work
    app.leave_lesson();
    app.lessons.push(LessonEntry { dir: lesson.id.clone(), number: 1, lesson: Ok(lesson.clone()) });
    app.start_lesson(app.lessons.len() - 1).unwrap();
    app.home.restore_work = Some("c3_walker".into());
    crate::handin::tick(&mut app);
    assert!(app.model.pops.len() > lesson.network.pops.len(), "the circuit comes back");
    assert!(app.completed_by_app(), "the reopened work keeps the mark");
    app.restart_lesson();
    assert!(!app.completed_by_app(), "a fresh attempt starts unmarked");
    let _ = std::fs::remove_dir_all(&d);
}

/// On the Julia engine the built-in synapses cannot drive a Tiring neuron: Complete draws Walker's brakes as the canvas
/// would there (the engine's synapse, still Inhibit).
#[test]
fn complete_uses_the_links_this_engine_runs() {
    let lesson = walker();
    let k = lesson.steps.iter().position(|s| s.free_build.is_some()).unwrap();
    let (mut app, _clock) = open_at(&lesson, k);
    app.engine_name = Some("julia".into());
    app.complete_circuit();
    let pairing = app.pairing();
    assert_eq!(app.model.projs.len(), 2);
    for j in app.model.projs.values() {
        assert!(pairing.pairs(&j.synapse, &app.model.pops[&j.post].component), "{} runs on Julia", j.synapse);
        assert!(crate::links::is_inhibitory(j, &app.model), "still a brake");
    }
}

#[test]
fn the_shortcut_is_in_the_help() {
    assert!(crate::shortcuts::help_rows().iter().any(|(k, d)| k == "Ctrl+Shift+Enter" && d.starts_with(super::complete::LABEL)));
}
