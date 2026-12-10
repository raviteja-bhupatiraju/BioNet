//! Building inside a lesson through the real app path (E1 ghosts, E2 free build, pinned parts) on the built-in engine.
use super::playthrough::{app_with_ref, capture_none, drive};
use super::{LessonEntry, LessonEvent};
use crate::app::BioNetApp;
use crate::ids::SelItem;
use crate::inspector::InspectorEdit;
use crate::mock::ManualClock;
use crate::palette::PaletteEvent;
use crate::snap::PortRef;
use bionet_core::ports::PortDir;
use bionet_lesson::{Lesson, Outcome};

const LESSON: &str = r#"{
  "schema": 1, "id": "bionet.path.test_build", "title": "Build", "version": "0.1.0", "summary": "s",
  "misconception": {"statement": "m", "why_plausible": "w", "correct_view": "c", "how_attacked": "h"},
  "learning_goals": ["g"], "components": ["bionet.lif", "bionet.exp_cond"], "references": ["r"],
  "network": {"dt_ms": 0.1, "seed": 1,
    "pops": [{"id": "sender", "size": 1, "component": "bionet.lif", "params": [["i_e", 250.0]]},
             {"id": "listener", "size": 1, "component": "bionet.lif", "params": [["i_e", 0.0]]}],
    "projs": [{"id": "s_to_l", "pre": "sender", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
               "weight": 40.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]}]},
  "record": {"duration_ms": 60.0, "probes": [{"pop": "listener", "state": "v", "neurons": [0]}]},
  "layout": {"sender": [0.0, 0.0], "listener": [300.0, 0.0]},
  "labels": {"listener": {"text": "Listener"}},
  "solution_network": {"dt_ms": 0.1, "seed": 1,
    "pops": [{"id": "sender", "size": 1, "component": "bionet.lif", "params": [["i_e", 250.0]]},
             {"id": "listener", "size": 1, "component": "bionet.lif", "params": [["i_e", 0.0]]},
             {"id": "mine", "size": 1, "component": "bionet.lif", "params": [["i_e", 0.0]]}],
    "projs": [{"id": "s_to_l", "pre": "sender", "post": "listener", "synapse": "bionet.exp_cond", "conn": "AllToAll",
               "weight": 40.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]},
              {"id": "l_to_mine", "pre": "listener", "post": "mine", "synapse": "bionet.exp_cond", "conn": "AllToAll",
               "weight": 40.0, "delay_ms": 1.0, "params": [["tau_syn", 5.0], ["e_rev", 0.0]]}]},
  "steps": [
    {"id": "connect", "title": "Connect", "build": [{"proj": "s_to_l"}],
     "body": {"type": "checkpoint", "on_fail": "f", "explanation": "e",
       "conditions": [{"query": {"metric": "spike_count", "pop": "listener", "window": {"t_start_ms": 0.0, "t_end_ms": 60.0}},
                       "test": {"op": "ge", "value": 1.0}}]}},
    {"id": "extend", "title": "Extend", "free_build": {"allow": ["bionet.lif", "bionet.exp_cond"], "max_pops": 3},
     "body": {"type": "challenge", "goal": "Make a third neuron fire", "explanation": "e", "conditions": []},
     "extra_conditions": [
       {"kind": "metric", "query": {"metric": "spike_count", "pop_any": {"component": "bionet.lif", "exclude": ["sender", "listener"]},
                                    "window": {"t_start_ms": 0.0, "t_end_ms": 60.0}}, "test": {"op": "ge", "value": 1.0}},
       {"kind": "path_exists", "from": "sender", "to": {"component": "bionet.lif", "exclude": ["sender", "listener"]}, "min_len": 2}]}
  ]
}"#;

fn start(app: &mut BioNetApp) {
    let lesson = Lesson::from_json(LESSON).unwrap_or_else(|e| panic!("{e}"));
    assert!(bionet_lesson::validate_with_components(&lesson, app.catalog.all()).is_empty());
    app.lessons.push(LessonEntry { dir: "test".into(), number: 1, lesson: Ok(lesson) });
    let e = app.lessons.len() - 1;
    app.transport.speed_slider = 1.0;
    app.start_lesson(e).expect("start");
}

fn run_step(app: &mut BioNetApp, clock: &ManualClock) -> Outcome {
    app.start_experiment(false);
    assert!(app.lesson.as_ref().unwrap().capture.is_some(), "the experiment did not start");
    drive(app, clock, capture_none, 200_000);
    let run = app.lesson.as_ref().unwrap();
    run.steps[run.current].report.as_ref().expect("report").outcome
}

fn link(app: &mut BioNetApp, pre: &str, post: &str) {
    let run = app.lesson.as_ref().unwrap();
    let (a, b) = (run.pop_map[pre], run.pop_map[post]);
    let from = PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out };
    let to = PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In };
    app.model.add_proj(&app.catalog, &from, &to, "bionet.exp_cond");
}

#[test]
fn a_ghost_link_is_drawn_snapped_and_graded() {
    let (mut app, clock) = app_with_ref();
    start(&mut app);
    let jid = app.lesson.as_ref().unwrap().proj_map["s_to_l"];
    assert!(!app.model.projs.contains_key(&jid), "the ghost link starts absent");
    assert_eq!(super::ghost::shapes(app.lesson.as_ref().unwrap(), &app.model).len(), 1);
    app.lesson_tick();
    assert!(!app.lesson.as_ref().unwrap().live_goals[0].passed);
    // run before building: the build goal fails
    assert_eq!(run_step(&mut app, &clock), Outcome::Failed);
    let rep = app.lesson.as_ref().unwrap().steps[0].report.clone().unwrap();
    assert_eq!(rep.conditions[0].description, "Add the link from sender to Listener");
    // the student draws the link with the default strength: it snaps to the lesson's spec
    link(&mut app, "sender", "listener");
    app.lesson_tick();
    let j = &app.model.projs[&jid];
    assert_eq!(j.weight, 40.0);
    assert_eq!(app.model.projs.len(), 1);
    assert!(app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed));
    assert!(super::ghost::shapes(app.lesson.as_ref().unwrap(), &app.model).is_empty());
    assert_eq!(run_step(&mut app, &clock), Outcome::Passed);
}

#[test]
fn lesson_parts_are_pinned_and_student_parts_are_free() {
    let (mut app, _clock) = app_with_ref();
    start(&mut app);
    let sender = app.lesson.as_ref().unwrap().pop_map["sender"];
    assert!(app.lesson_filter_edit(InspectorEdit::Rename(sender, "x".into())).is_none());
    assert!(app.lesson_filter_edit(InspectorEdit::Size(sender, 9)).is_none());
    app.selection.select_only(SelItem::Pop(sender));
    app.delete_selection();
    assert!(app.model.pops.contains_key(&sender), "a pinned pop survives Delete");
    // a part the step does not offer is refused (the link step offers only the link); in the free-build step an
    // allowed part stays and can be edited
    for comp in ["bionet.poisson", "bionet.lif"] {
        app.apply_palette(vec![PaletteEvent::CreateAtCenter(comp.into())]);
        app.lesson_tick();
        assert_eq!(app.model.pops.len(), 2, "{comp}");
    }
    app.debug_mark_done_until(1);
    app.lesson_next();
    app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.poisson".into())]);
    app.lesson_tick();
    assert_eq!(app.model.pops.len(), 2);
    app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.lif".into())]);
    app.lesson_tick();
    assert_eq!(app.model.pops.len(), 3);
    let mine = *app.lesson.as_ref().unwrap().student_pops.iter().next().unwrap();
    assert!(app.lesson_filter_edit(InspectorEdit::Size(mine, 3)).is_some());
}

#[test]
fn free_build_merges_the_students_parts_and_show_the_answer_places_the_solution() {
    let (mut app, clock) = app_with_ref();
    start(&mut app);
    link(&mut app, "sender", "listener");
    app.lesson_tick();
    assert_eq!(run_step(&mut app, &clock), Outcome::Passed);
    app.lesson_next();
    assert_eq!(app.lesson.as_ref().unwrap().current, 1);
    // nothing built: the role match has no candidate and the path is missing
    app.lesson_tick();
    assert!(!app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed));
    assert_eq!(run_step(&mut app, &clock), Outcome::Failed);
    app.show_answer();
    app.lesson_tick();
    assert_eq!(app.model.pops.len(), 3);
    assert!(app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed), "{:?}", app.lesson.as_ref().unwrap().live_goals);
    let outcome = run_step(&mut app, &clock);
    let rep = app.lesson.as_ref().unwrap().steps[1].report.clone().unwrap();
    assert_eq!(outcome, Outcome::Passed, "{:#?}", rep.conditions);
    // the max_pops limit keeps a fourth group out
    app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.lif".into())]);
    app.lesson_tick();
    assert_eq!(app.model.pops.len(), 3);
}

/// The Critic's "take turns" acceptance test (D8) with shelf parts and the canvas defaults, on the built-in engine
/// with the app's own compiled components: two Tiring neurons, a steady push each, Inhibit links both ways.
#[test]
fn two_tiring_neurons_with_mutual_inhibit_links_take_turns() {
    use crate::catalog::Catalog;
    let (cat, errs) = crate::library::load_catalog();
    assert!(errs.is_empty(), "{errs:?}");
    let c: Catalog = cat;
    let mut m = crate::model::NetworkModel::new();
    let left = m.add_part(&c, "bionet.adaptive_lif", egui::pos2(0.0, 0.0)).unwrap();
    let right = m.add_part(&c, "bionet.adaptive_lif", egui::pos2(300.0, 0.0)).unwrap();
    m.set_param(left, "i_e", 400.0);
    m.set_param(right, "i_e", 380.0);
    let port = |m: &crate::model::NetworkModel, p| c.ports(&m.pops[&p].component, PortDir::In).first().map(|x| x.name.clone()).unwrap();
    for (a, b) in [(left, right), (right, left)] {
        let to = PortRef { pop: b, port: port(&m, b), dir: PortDir::In };
        let j = m.add_link(&c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &to, "bionet.exp_curr");
        assert_eq!(m.projs[&j].synapse, "bionet.exp_curr");
        assert!(crate::defaults::set_inhibit(&mut m, &c, j, true));
    }
    let spec = m.to_spec();
    let irs: Vec<_> = ["bionet.adaptive_lif", "bionet.exp_curr"].iter().map(|id| c.get(id).unwrap().clone()).collect();
    let mut eng = bionet_ref::RefEngine::build(&spec, &irs).expect("the built-in engine runs Tiring neurons and current links");
    eng.run(30_000);
    let mut who: Vec<(u64, u32)> = eng.spikes().iter().filter(|s| s.step >= 2000).map(|s| (s.step, s.pop)).collect();
    who.sort();
    let switches = who.windows(2).filter(|w| w[0].1 != w[1].1).count();
    let per = |p: u32| who.iter().filter(|w| w.1 == p).count();
    assert!(switches >= 4, "the neurons take turns: {switches} switches, {} and {} spikes", per(0), per(1));
    assert!(who.len() >= 3 * (switches + 1), "in bursts, not spike by spike: {} spikes, {switches} switches", who.len());
}

fn start_path_1_1(app: &mut BioNetApp) {
    let src = include_str!("../../../../tutorial/path/s1_spark/p1_1_make_it_fire/lesson.json");
    let lesson = Lesson::from_json(src).unwrap_or_else(|e| panic!("{e}"));
    app.lessons.push(LessonEntry { dir: "p1_1".into(), number: 1, lesson: Ok(lesson) });
    let e = app.lessons.len() - 1;
    app.transport.speed_slider = 1.0;
    app.start_lesson(e).expect("start");
}

/// Lesson 1.1 "Wake it up": entering the step starts free running by itself; turning the Push dial while the neuron
/// runs ticks the goal and passes the step, with no "Run to test" capture; a quiet neuron never passes, however long
/// it runs. The bar's Run pauses and resumes that free run, never a fixed capture.
#[test]
fn live_goal_passes_while_the_neuron_runs() {
    let (mut app, clock) = app_with_ref();
    start_path_1_1(&mut app);
    drive(&mut app, &clock, |a| a.transport.running, 100);
    assert!(app.transport.running, "the live step starts running on entry");
    app.bench_run();
    assert!(!app.transport.running && app.lesson.as_ref().unwrap().capture.is_none(), "bar Run pauses the free run");
    app.bench_run();
    assert!(app.transport.running && app.lesson.as_ref().unwrap().capture.is_none(), "bar Run resumes it, no capture");
    let quiet = |a: &BioNetApp| a.history.t_ms() > 1500.0;
    drive(&mut app, &clock, quiet, 200_000);
    let run = app.lesson.as_ref().unwrap();
    assert!(!run.steps[0].done && run.steps[0].report.is_none(), "no push, no pass");
    assert_eq!(BioNetApp::live_marks(run), vec![None], "an unmet live goal waits, never shows a cross");
    app.set_lesson_control("neuron", "i_e", 300.0);
    let done = |a: &BioNetApp| a.lesson.as_ref().unwrap().steps[0].done;
    drive(&mut app, &clock, done, 200_000);
    let run = app.lesson.as_ref().unwrap();
    assert!(run.capture.is_none());
    assert_eq!(run.steps[0].report.as_ref().unwrap().outcome, Outcome::Passed);
    assert_eq!(BioNetApp::live_marks(run), vec![Some(true)]);
    assert!(app.transport.running, "it keeps running after the goal ticks");
    // N5: when the neuron no longer meets the goal the tick goes and the count follows it; the step stays done
    app.set_lesson_control("neuron", "i_e", 0.0);
    drive(&mut app, &clock, |a| BioNetApp::live_marks(a.lesson.as_ref().unwrap()) == vec![None], 200_000);
    let run = app.lesson.as_ref().unwrap();
    assert!(run.steps[0].done);
    assert_eq!(run.steps[0].report.as_ref().unwrap().conditions.last().unwrap().measured, Some(0.0), "the number of now");
}

/// DN14: lesson 1.5's "Make it yours" tunes a number and checks a firing rate, so it grades live: turning the rest
/// after a spike to 5 ms while the neuron runs passes the step without a "Run to test" capture.
#[test]
fn a_tuning_challenge_passes_live() {
    let (mut app, clock) = app_with_ref();
    let src = include_str!("../../../../tutorial/path/s1_spark/p1_5_speed_limit/lesson.json");
    app.lessons.push(LessonEntry { dir: "p1_5".into(), number: 1, lesson: Ok(Lesson::from_json(src).unwrap()) });
    app.transport.speed_slider = 1.0;
    app.start_lesson(app.lessons.len() - 1).expect("start");
    let k = app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "move_ceiling").unwrap();
    app.fast_forward_lesson(k);
    drive(&mut app, &clock, |a| a.transport.running, 1000);
    assert!(app.transport.running, "the live step runs on entry");
    drive(&mut app, &clock, |a| a.history.t_ms() > 1200.0, 200_000);
    assert!(!app.lesson.as_ref().unwrap().steps[k].done, "the starting rest is too short");
    app.set_lesson_control("cell_a", "t_ref", 5.0);
    drive(&mut app, &clock, |a| a.lesson.as_ref().unwrap().steps[k].done, 200_000);
    let run = app.lesson.as_ref().unwrap();
    assert!(run.capture.is_none());
    assert_eq!(run.steps[k].report.as_ref().unwrap().outcome, Outcome::Passed);
}

/// Critic N2: on a guess step the bar Run, Space and Step wait for Lock in (running first would show the answer);
/// after Lock in the bar Run is the card's "Run to see".
#[test]
fn a_guess_step_runs_only_after_lock_in() {
    let (mut app, clock) = app_with_ref();
    start_path_1_1(&mut app);
    drive(&mut app, &clock, |a| a.status.is_built(), 10_000);
    let k = app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "predict_line").unwrap();
    app.fast_forward_lesson(k);
    app.run_transport(crate::transport::TransportCmd::Pause);
    let t = app.history.t_ms();
    app.bench_run();
    app.apply_command(crate::shortcuts::AppCommand::Step);
    let frames = std::cell::Cell::new(0);
    drive(&mut app, &clock, |_| { frames.set(frames.get() + 1); frames.get() > 50 }, 60);
    assert!(!app.transport.running && app.lesson.as_ref().unwrap().capture.is_none() && app.history.t_ms() == t, "nothing runs before Lock in");
    assert!(!app.bench_info(crate::workspace::BarMode::Full).transport.enabled, "the bar's Run is off until Lock in");
    app.apply_lesson_event(LessonEvent::Choose(0));
    app.apply_lesson_event(LessonEvent::LockGuess);
    assert!(app.bench_info(crate::workspace::BarMode::Full).transport.enabled);
    app.bench_run();
    assert!(app.lesson.as_ref().unwrap().capture.is_some(), "after Lock in the bar Run plays the step's experiment");
}

/// Critic N9: once the Metronome's neuron is in but nothing pushes it, Run cannot pass, so it gives up the accent
/// (the card points at the push); with a push, Run is the next thing again.
#[test]
fn run_gives_up_the_accent_while_nothing_drives_the_circuit() {
    let (mut app, _clock) = app_with_ref();
    let src = include_str!("../../../../tutorial/path/s1_spark/c1_metronome/lesson.json");
    app.lessons.push(LessonEntry { dir: "c1".into(), number: 1, lesson: Ok(Lesson::from_json(src).unwrap()) });
    let e = app.lessons.len() - 1;
    app.start_lesson(e).expect("start");
    app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.lif".into())]);
    app.lesson_tick();
    assert!(app.lesson_needs_drive(), "a neuron with no push and no input only stays silent");
    app.set_lesson_control("metronome", "i_e", 375.0);
    assert!(!app.lesson_needs_drive());
}

/// A Push change or a probe on a part the running engine does not know yet (added since the last build) is not sent
/// live: it goes with the next build, so no "unknown population" error reaches the learner (F2).
#[test]
fn a_new_part_is_not_sent_live_settings() {
    let (mut app, clock) = app_with_ref();
    start_path_1_1(&mut app);
    drive(&mut app, &clock, |a| a.status.is_built() && a.history.t_ms() > 50.0, 10_000);
    assert!(app.engine_has_model());
    let comp = app.model.pops.values().next().unwrap().component.clone();
    let id = app.model.add_pop(&app.catalog, &comp, egui::pos2(300.0, 0.0)).unwrap();
    assert!(!app.engine_has_model(), "the engine does not know the new part");
    app.outbox.clear();
    app.apply_edits(vec![crate::inspector::InspectorEdit::Param(id, "i_e".into(), 300.0)]);
    app.sync_probes();
    assert!(app.outbox.is_empty(), "no live setting and no probe for a part the engine does not know: {:?}", app.outbox);
    assert_eq!(app.model.param(id, "i_e"), Some(300.0));
}

/// R7: a ghost link drawn with the other kind connects but keeps its kind; the goal says the one click that fixes
/// it, and after the switch the link is the lesson's.
#[test]
fn a_ghost_link_drawn_with_the_other_kind_waits_for_the_switch() {
    let (mut app, _clock) = app_with_ref();
    start(&mut app);
    let jid = app.lesson.as_ref().unwrap().proj_map["s_to_l"];
    link(&mut app, "sender", "listener");
    let drawn = *app.model.projs.keys().next().unwrap();
    assert!(crate::defaults::set_inhibit(&mut app.model, &app.catalog, drawn, true));
    app.lesson_tick();
    app.lesson_tick();
    assert!(crate::defaults::is_inhibit(&app.model, jid), "connected as drawn");
    let goal = app.lesson.as_ref().unwrap().live_goals[0].clone();
    assert!(!goal.passed);
    assert_eq!(goal.description, "The link from sender to Listener should excite: click it and pick Excite.");
    let shapes = super::ghost::shapes(app.lesson.as_ref().unwrap(), &app.model);
    assert!(matches!(&shapes[..], [super::ghost::GhostShape::Proj { label, .. }] if label == "Click it, pick Excite"), "{shapes:?}");
    app.apply_edits(vec![InspectorEdit::Proj(jid, crate::inspector::ProjEdit::Kind(crate::palette::LinkKind::Excite))]);
    app.lesson_tick();
    app.lesson_tick();
    let j = &app.model.projs[&jid];
    assert_eq!((j.weight, j.params.iter().find(|p| p.0 == "e_rev").map(|p| p.1)), (40.0, Some(0.0)), "the lesson's link");
    assert!(app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed));
}
