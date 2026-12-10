//! The Open project checks the behaviour the student picked in Plan it (Critic N7). For every behaviour on the menu a
//! circuit a student builds from shelf parts (a few dials turned) passes, and a plausible wrong one fails on that
//! behaviour. The app grades its own run of the build step on the built-in engine, as for the student.
use super::playthrough::{app_with_ref, capture_none, drive};
use super::LessonEntry;
use crate::app::BioNetApp;
use crate::ids::{PopId, ProjId};
use crate::mock::ManualClock;
use crate::snap::PortRef;
use bionet_core::ports::PortDir;
use bionet_lesson::{ConditionReport, Lesson, Outcome, StepBody};

fn open_project(pick: &str) -> (BioNetApp, ManualClock) {
    let (mut app, clock) = app_with_ref();
    let lesson = Lesson::from_json(include_str!("../../../../tutorial/path/project_open/lesson.json")).unwrap_or_else(|e| panic!("{e}"));
    let plan = lesson.steps.iter().position(|s| s.choose.is_some()).expect("Plan it has the menu");
    let build = lesson.steps.iter().position(|s| s.id == "build_it").unwrap();
    let k = lesson.steps[plan].choose.as_ref().unwrap().options.iter().position(|o| o.label.to_lowercase().contains(&pick.to_lowercase())).unwrap_or_else(|| panic!("no option {pick:?}"));
    app.lessons.push(LessonEntry { dir: "project".into(), number: 1, lesson: Ok(lesson) });
    let e = app.lessons.len() - 1;
    app.transport.speed_slider = 1.0;
    app.start_lesson(e).expect("start");
    app.fast_forward_lesson(plan);
    app.pick_option(k);
    app.fast_forward_lesson(build);
    (app, clock)
}

fn part(app: &mut BioNetApp, comp: &str, x: f32) -> PopId {
    let id = app.model.add_part(&app.catalog, comp, egui::pos2(x, 0.0)).unwrap();
    app.reconcile_lesson_edits();
    id
}

fn neuron(app: &mut BioNetApp, push: f64, x: f32) -> PopId {
    let id = part(app, "bionet.lif", x);
    app.model.set_param(id, "i_e", push);
    id
}

fn link(app: &mut BioNetApp, a: PopId, b: PopId, synapse: &str) -> ProjId {
    let to = app.model.pops[&b].component.clone();
    let port = app.catalog.ports(&to, PortDir::In).first().map(|p| p.name.clone()).unwrap();
    let j = app.model.add_link(&app.catalog, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port, dir: PortDir::In }, synapse);
    app.reconcile_lesson_edits();
    j
}

fn excite(app: &mut BioNetApp, a: PopId, b: PopId) -> ProjId {
    link(app, a, b, "bionet.exp_cond")
}

fn inhibit(app: &mut BioNetApp, a: PopId, b: PopId) -> ProjId {
    let j = excite(app, a, b);
    assert!(crate::defaults::set_inhibit(&mut app.model, &app.catalog, j, true));
    j
}

fn strength(app: &mut BioNetApp, j: ProjId, w: f64) {
    crate::defaults::set_weight(&mut app.model, &app.catalog, j, w);
}

fn beat(app: &mut BioNetApp, rate_hz: f64, start: f64, stop: f64, x: f32) -> PopId {
    let id = part(app, "bionet.regular_input", x);
    for (n, v) in [("rate", rate_hz / 1000.0), ("t_start", start), ("t_stop", stop)] {
        app.model.set_param(id, n, v);
    }
    id
}

fn one_spike(app: &mut BioNetApp, at: f64, x: f32) -> PopId {
    let id = part(app, "bionet.single_spike", x);
    app.model.set_param(id, "t_spike", at);
    id
}

/// Run the build step; the reports of its goals and the line of the picked behaviour.
fn grade(app: &mut BioNetApp, clock: &ManualClock) -> (Outcome, ConditionReport) {
    app.start_experiment(false);
    assert!(app.lesson.as_ref().unwrap().capture.is_some(), "the experiment starts");
    drive(app, clock, capture_none, 400_000);
    let run = app.lesson.as_ref().unwrap();
    let rep = run.steps[run.current].report.clone().expect("a report");
    let behaviour = rep.conditions.last().cloned().unwrap();
    (rep.outcome, behaviour)
}

/// Build with `right` and `wrong` for the menu option `pick`: the right circuit passes, the wrong one fails on the
/// picked behaviour with a reason containing `why`.
fn tells_apart(pick: &str, right: impl Fn(&mut BioNetApp), wrong: impl Fn(&mut BioNetApp), why: &str) {
    let (mut app, clock) = open_project(pick);
    right(&mut app);
    let (outcome, line) = grade(&mut app, &clock);
    assert_eq!(outcome, Outcome::Passed, "{pick}: the right circuit passes: {line:?}");
    let (mut app, clock) = open_project(pick);
    wrong(&mut app);
    let (outcome, line) = grade(&mut app, &clock);
    assert!(outcome != Outcome::Passed && !line.passed, "{pick}: the wrong circuit fails: {line:?}");
    assert!(line.error.as_deref().is_some_and(|e| e.contains(why)), "{pick}: says why ({why:?}): {line:?}");
}

/// Two Tiring neurons with the Coach's pushes and Inhibit links both ways.
fn tiring_pair(app: &mut BioNetApp, pushes: (f64, f64)) {
    let a = part(app, "bionet.adaptive_lif", 0.0);
    let b = part(app, "bionet.adaptive_lif", 300.0);
    app.model.set_param(a, "i_e", pushes.0);
    app.model.set_param(b, "i_e", pushes.1);
    inhibit(app, a, b);
    inhibit(app, b, a);
}

#[test]
fn take_turns_is_checked_on_the_students_pair() {
    tells_apart("take turns", |app| tiring_pair(app, (300.0, 270.0)), |app| tiring_pair(app, (300.0, 300.0)), "same moments");
}

/// Two buttons pressed together ring the bell; a third pressed alone does not. Too strong links ring for one alone.
fn doorbell(app: &mut BioNetApp, w: f64) {
    let bell = neuron(app, 0.0, 300.0);
    let links: Vec<ProjId> = [(100.0, -100.0), (100.0, 0.0), (600.0, 100.0)]
        .into_iter()
        .map(|(at, y)| {
            let s = one_spike(app, at, 0.0);
            app.model.pops.get_mut(&s).unwrap().pos.y = y;
            excite(app, s, bell)
        })
        .collect();
    // the dials are turned once every link is there (a new link shares the default strength with the others)
    for j in links {
        strength(app, j, w);
    }
}

#[test]
fn coincidence_is_checked_on_the_students_doorbell() {
    tells_apart("two inputs arrive together", |app| doorbell(app, 15.0), |app| doorbell(app, 40.0), "One input alone");
}

#[test]
fn a_rhythm_is_the_circuits_own() {
    let pacemaker = |app: &mut BioNetApp| {
        let a = neuron(app, 300.0, 0.0);
        let b = neuron(app, 0.0, 300.0);
        excite(app, a, b);
    };
    let driven = |app: &mut BioNetApp| {
        let clock = beat(app, 20.0, 0.0, 1e7, 0.0);
        let a = neuron(app, 0.0, 300.0);
        let j = excite(app, clock, a);
        strength(app, j, 30.0);
    };
    tells_apart("keeps a rhythm", pacemaker, driven, "Steady beat");
}

/// A cue at 500 ms starts two neurons that keep each other firing; without the link back they stop.
fn reverberation(app: &mut BioNetApp, loop_back: bool) {
    let cue = one_spike(app, 500.0, 0.0);
    let a = neuron(app, 0.0, 300.0);
    let b = neuron(app, 0.0, 600.0);
    let j = excite(app, cue, a);
    strength(app, j, 40.0);
    let j = excite(app, a, b);
    strength(app, j, 40.0);
    if loop_back {
        let j = excite(app, b, a);
        strength(app, j, 40.0);
    }
}

#[test]
fn memory_is_checked_after_the_cue_stops() {
    tells_apart("remembers", |app| reverberation(app, true), |app| reverberation(app, false), "keeps firing");
}

/// A pushed neuron starts a chain of three; with a smaller push of their own the later ones fire in order too, but
/// by themselves.
fn chain(app: &mut BioNetApp, push_all: bool) {
    let a = neuron(app, 400.0, 0.0);
    let b = neuron(app, if push_all { 330.0 } else { 0.0 }, 300.0);
    let c = neuron(app, if push_all { 280.0 } else { 0.0 }, 600.0);
    excite(app, a, b);
    excite(app, b, c);
}

#[test]
fn a_wave_runs_down_the_students_chain() {
    tells_apart("wave", |app| chain(app, false), |app| chain(app, true), "own push");
}

/// A pushed neuron fires until a brake neuron, started by a beat at 1000 ms, inhibits it; a brake that is on from
/// the start shows nothing.
fn braked(app: &mut BioNetApp, start: f64) {
    let g = neuron(app, 300.0, 600.0);
    let clock = beat(app, 50.0, start, 1e7, 0.0);
    let brake = neuron(app, 0.0, 300.0);
    let j = excite(app, clock, brake);
    strength(app, j, 30.0);
    inhibit(app, brake, g);
}

#[test]
fn a_brake_is_seen_silencing_the_group() {
    tells_apart("brake", |app| braked(app, 1000.0), |app| braked(app, 0.0), "starts at once");
}

/// Pavlov: a bell all along, food from 1 s to 3 s; after training the bell alone makes the neuron fire. Food that
/// never stops leaves nothing to tell.
fn pavlov(app: &mut BioNetApp, food_stop: f64) {
    let bell = beat(app, 10.0, 0.0, 1e7, 0.0);
    app.model.pops.get_mut(&bell).unwrap().size = 10;
    app.model.set_param(bell, "phase0", 0.5);
    let food = beat(app, 10.0, 1000.0, food_stop, 0.0);
    app.model.set_param(food, "phase0", 0.45);
    let drool = neuron(app, 0.0, 300.0);
    let j = excite(app, food, drool);
    let l = link(app, bell, drool, "bionet.exp_cond_stdp");
    strength(app, j, 25.0);
    for (n, v) in [("a_plus", 0.2), ("a_minus", 0.24), ("w_max", 4.0)] {
        app.model.set_proj_param(l, n, v);
    }
    strength(app, l, 0.3);
}

#[test]
fn learning_is_checked_with_the_learned_link_alone() {
    tells_apart("learns", |app| pavlov(app, 3000.0), |app| pavlov(app, 1e7), "another Excite link");
}

/// Something else: the teacher reads the plan; the app still wants two linked neurons and a spike.
#[test]
fn something_else_needs_two_linked_neurons() {
    let (mut app, clock) = open_project("Something else");
    neuron(&mut app, 300.0, 0.0);
    let (outcome, line) = grade(&mut app, &clock);
    assert!(outcome != Outcome::Passed && !line.passed, "{line:?}");
    let run = app.lesson.as_ref().unwrap();
    assert!(matches!(run.lesson.steps[run.current].body, StepBody::Challenge { .. }));
}

/// A new pick after passing makes the build step to be tested again, for the new behaviour.
#[test]
fn a_new_pick_tests_again() {
    let (mut app, clock) = open_project("take turns");
    tiring_pair(&mut app, (300.0, 270.0));
    assert_eq!(grade(&mut app, &clock).0, Outcome::Passed);
    let run = app.lesson.as_ref().unwrap();
    let (plan, build) = (run.lesson.steps.iter().position(|s| s.choose.is_some()).unwrap(), run.current);
    app.lesson_goto(plan);
    app.pick_option(1);
    let run = app.lesson.as_ref().unwrap();
    assert!(!run.steps[build].done && run.steps[build].report.is_none());
    let says: Vec<&str> = run.lesson.steps[build].extra_conditions.iter().filter_map(|c| c.say()).collect();
    assert!(says.iter().any(|s| s.contains("two inputs arrive together")) && !says.iter().any(|s| s.contains("take turns")), "{says:?}");
}


/// "Complete the circuit" builds, for every pick in Plan it, an example circuit that passes the picked behaviour
/// (owner request, fix5); "Something else" gets the lesson's own example. The work says the app completed it.
#[test]
fn complete_builds_a_circuit_for_every_pick() {
    let lesson = Lesson::from_json(include_str!("../../../../tutorial/path/project_open/lesson.json")).unwrap();
    let options = lesson.steps.iter().find_map(|s| s.choose.clone()).unwrap().options;
    for o in &options {
        let (mut app, clock) = open_project(&o.label);
        app.complete_circuit();
        let parts = o.solution.as_ref().or(lesson.solution_network.as_ref()).unwrap().pops.len();
        assert_eq!(app.model.pops.len(), parts, "{}: the example circuit is on the bench", o.label);
        let (outcome, line) = grade(&mut app, &clock);
        assert_eq!(outcome, Outcome::Passed, "{}: {line:?}", o.label);
        assert!(app.current_work().unwrap().completed_by_app, "{}", o.label);
    }
}

/// A student who already put down a Tiring neuron keeps it: Complete uses it for one of the pair and adds the other.
#[test]
fn complete_keeps_the_students_part() {
    let (mut app, clock) = open_project("take turns");
    let mine = part(&mut app, "bionet.adaptive_lif", 40.0);
    app.complete_circuit();
    assert_eq!(app.model.pops.len(), 2);
    assert!(app.model.pops.contains_key(&mine), "the student's part stays");
    assert_eq!(app.model.pops[&mine].pos.x, 40.0, "where the student put it");
    assert_eq!(grade(&mut app, &clock).0, Outcome::Passed);
}
