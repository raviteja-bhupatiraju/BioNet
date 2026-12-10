//! Building the way a student does (F1, F8, T2, T4): parts clicked on the shelf, links dragged on the canvas from
//! a dot onto the other neuron's body, pushes from the Coach line's fix button; then the app grades the run on the
//! built-in engine. Nothing here plays a stored solution.
use super::playthrough::{capture_none, drive};
use crate::headless::Headless;
use crate::ids::PopId;
use bionet_core::ports::{PortDir, PortType};
use bionet_lesson::Outcome;
use egui::vec2;

fn ready() -> Headless {
    let mut h = Headless::with_ref();
    h.frames(5);
    drive_frames(&mut h, |h| h.app.status == crate::engine::EngineStatus::Ready);
    h
}

fn drive_frames(h: &mut Headless, until: impl Fn(&Headless) -> bool) {
    for _ in 0..200 {
        if until(h) {
            return;
        }
        h.frames(1);
    }
    panic!("not reached");
}

fn texts(h: &Headless) -> Vec<(String, egui::Rect)> {
    crate::shot::visible_texts(&h.last_shapes, h.screen)
}

/// Click the shelf tile or link chip labelled `label` (left of the canvas).
fn click_shelf(h: &mut Headless, label: &str) {
    let left = h.app.canvas_rect.left();
    let rect = texts(h).into_iter().rfind(|(t, r)| t == label && r.center().x < left).unwrap_or_else(|| panic!("{label:?} must be on the shelf: {:?}", texts(h))).1;
    h.click(rect.center());
    h.frames(3);
}

/// Add a part from the shelf; returns the new group.
fn add(h: &mut Headless, label: &str) -> PopId {
    let before: Vec<PopId> = h.app.model.pops.keys().copied().collect();
    click_shelf(h, label);
    h.frames(3);
    *h.app.model.pops.keys().find(|p| !before.contains(p)).unwrap_or_else(|| panic!("{label} was not added"))
}

/// Drag from `from`'s output dot and drop on the middle of `to`'s body (T4).
fn drag_link(h: &mut Headless, from: PopId, to: PopId) {
    let target = if from == to {
        // a loop is dropped on the group's own input dot
        let port = h.app.catalog.ports(&h.app.model.pops[&to].component, PortDir::In)[0].name.clone();
        h.screen_of_world(h.app.model.port_world_pos(&h.app.catalog, to, &port, PortDir::In).expect("input dot"))
    } else {
        h.screen_of_world(h.app.model.body(to).expect("body").center())
    };
    let out = h.app.model.port_world_pos(&h.app.catalog, from, "spikes", PortDir::Out).expect("output dot");
    let start = h.screen_of_world(out);
    let n = h.app.model.projs.len();
    h.press(start);
    h.hover(start + vec2(14.0, 4.0));
    h.hover(target);
    h.release(target);
    h.frames(3);
    assert_eq!(h.app.model.projs.len(), n + 1, "a link dropped on the body connects ({start:?} -> {target:?})");
}

/// Drag from `g`'s output dot back onto its own input dot: a loop (4.3).
fn drag_loop(h: &mut Headless, g: PopId) {
    let comp = h.app.model.pops[&g].component.clone();
    let port = h.app.catalog.ports(&comp, PortDir::In)[0].name.clone();
    let (out, inp) = (h.app.model.port_world_pos(&h.app.catalog, g, "spikes", PortDir::Out).unwrap(), h.app.model.port_world_pos(&h.app.catalog, g, &port, PortDir::In).unwrap());
    let (start, target) = (h.screen_of_world(out), h.screen_of_world(inp));
    let n = h.app.model.projs.len();
    h.press(start);
    h.hover(start + vec2(14.0, 4.0));
    h.hover(target);
    h.release(target);
    h.frames(3);
    assert_eq!(h.app.model.projs.len(), n + 1, "a loop dropped on the group's own input dot connects");
}

/// Click the fix button of the Coach line (at the bottom of the canvas) whose label starts with `prefix`.
fn coach_fix(h: &mut Headless, prefix: &str) {
    h.frames(2);
    let canvas = h.app.canvas_rect;
    let rect = texts(h).into_iter().find(|(t, r)| t.starts_with(prefix) && canvas.contains(r.center())).unwrap_or_else(|| panic!("no Coach fix {prefix:?}: {:?}", h.app.problems.iter().map(|p| &p.title).collect::<Vec<_>>())).1;
    h.click(rect.center());
    h.frames(3);
}

/// Two Tiring neurons with Inhibit links both ways and the Coach's pushes, built on the canvas.
fn build_take_turns(h: &mut Headless) -> (PopId, PopId) {
    let a = add(h, "Tiring neuron");
    let b = add(h, "Tiring neuron");
    click_shelf(h, "Inhibit");
    drag_link(h, a, b);
    drag_link(h, b, a);
    for j in h.app.model.projs.values() {
        assert_eq!((j.synapse.as_str(), j.params.iter().find(|p| p.0 == "e_rev").map(|p| p.1)), ("bionet.exp_cond", Some(-80.0)), "a brake that stops at -80 mV (F8)");
    }
    // only brakes come in: the Coach offers a push for each, then tells them apart (P012, P013)
    coach_fix(h, "Give it a steady push");
    coach_fix(h, "Give it a steady push");
    coach_fix(h, "Give ");
    let push = |p| h.app.model.param(p, "i_e").unwrap();
    assert!(push(a) > 0.0 && push(b) > 0.0 && push(a) != push(b), "{} {}", push(a), push(b));
    assert!(h.app.problems.iter().all(|p| !["P012", "P013", "P014"].contains(&p.code)), "{:?}", h.app.problems);
    (a, b)
}

fn start(h: &mut Headless, src: &str) {
    let lesson = bionet_lesson::Lesson::from_json(src).unwrap_or_else(|e| panic!("{e}"));
    h.app.lessons.push(super::LessonEntry { dir: "path".into(), number: 1, lesson: Ok(lesson) });
    let e = h.app.lessons.len() - 1;
    h.app.transport.speed_slider = 1.0;
    h.app.start_lesson(e).expect("start");
    h.frames(5);
}

fn grade(h: &mut Headless) -> Outcome {
    let rep = run_report(h);
    assert_eq!(rep.outcome, Outcome::Passed, "{:#?}", rep.conditions);
    rep.outcome
}

/// Run the current step and return its report.
fn run_report(h: &mut Headless) -> bionet_lesson::StepReport {
    h.app.start_experiment(false);
    assert!(h.app.lesson.as_ref().unwrap().capture.is_some(), "the experiment did not start");
    let clock = h.clock.clone();
    drive(&mut h.app, &clock, capture_none, 400_000);
    h.frames(3);
    let run = h.app.lesson.as_ref().unwrap();
    run.steps[run.current].report.clone().expect("report")
}

/// Critic acceptance test 9 on the free bench: the circuit built from shelf defaults takes turns.
#[test]
fn take_turns_on_the_free_bench_through_the_canvas() {
    let mut h = ready();
    h.app.new_network();
    h.frames(3);
    build_take_turns(&mut h);
    let spec = h.app.model.to_spec();
    let mut eng = bionet_ref::RefEngine::build(&spec, &bionet_ref::builtin::all()).expect("the built-in engine runs it");
    eng.set_record_spikes(true);
    eng.run(30_000);
    let mut who: Vec<(u64, u32)> = eng.take_spikes().iter().filter(|s| s.step >= 2000).map(|s| (s.step, s.pop)).collect();
    who.sort();
    let switches = who.windows(2).filter(|w| w[0].1 != w[1].1).count();
    assert!(switches >= 4 && who.len() as f64 >= 2.5 * (switches + 1) as f64, "alternating bursts: {switches} switches, {} spikes", who.len());
}

/// F1: Walker (Hard challenge) is solvable through the canvas, and its card keeps Run in view with the strip (T2).
#[test]
fn walker_is_built_and_passed_through_the_canvas() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s3_circuits/c3_walker/lesson.json"));
    assert!(texts(&h).iter().any(|(t, _)| t == "PARTS FOR THIS STEP"), "the compact shelf");
    build_take_turns(&mut h);
    h.frames(3);
    let guide = h.app.guide_rect;
    let run_button = texts(&h).into_iter().find(|(t, _)| t.starts_with("Run the experiment")).expect("Run is on the card").1;
    assert!(guide.contains(run_button.center()) && run_button.bottom() <= h.screen.bottom(), "Run stays in view: {run_button:?} in {guide:?}");
    assert!(h.app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed));
    grade(&mut h);
}

#[test]
fn walker_brake_refresher_returns_to_the_same_build() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s3_circuits/c3_walker/lesson.json"));
    add(&mut h, "Tiring neuron");
    let before = h.app.model.to_spec();
    let click = |h: &mut Headless, label: &str| {
        let rect = texts(h).into_iter().find(|(t, _)| t == label).unwrap_or_else(|| panic!("missing {label}: {:?}", texts(h))).1;
        h.click(rect.center());
        h.frames(3);
    };
    click(&mut h, "Try one brake");
    let baseline = texts(&h).into_iter().find(|(t, _)| t.ends_with("spikes from the listener")).unwrap().0;
    click(&mut h, "Brake on");
    let inhibited = texts(&h).into_iter().find(|(t, _)| t.ends_with("spikes from the listener")).unwrap().0;
    assert_ne!(baseline, inhibited);
    click(&mut h, "Brake off");
    assert!(texts(&h).iter().any(|(t, _)| t == &baseline));
    click(&mut h, "Back to my circuit");
    assert!(texts(&h).iter().any(|(t, _)| t == "Try one brake"));
    assert!(!texts(&h).iter().any(|(t, _)| t == "Brake on"));
    let lesson = h.app.lesson.as_ref().unwrap();
    assert_eq!(lesson.lesson.steps[lesson.current].id, "build_it");
    assert_eq!(h.app.model.to_spec(), before);
}

/// fix6: with the full engine installed and ready, Walker still runs on the built-in engine, so its brakes are the
/// built-in ones and the pair takes turns, built by hand and by Complete the circuit.
#[test]
fn walker_passes_while_the_full_engine_is_ready() {
    let clock = crate::mock::ManualClock::new();
    let mut h = Headless::with_engine(Box::new(crate::hostclient::tests::julia_ready_with_ref(clock.clone())), clock);
    drive_frames(&mut h, |h| h.app.engine_name.as_deref() == Some("bionet-ref") && h.app.status == crate::engine::EngineStatus::Ready);
    let walker = include_str!("../../../../tutorial/path/s3_circuits/c3_walker/lesson.json");
    start(&mut h, walker);
    assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
    build_take_turns(&mut h);
    grade(&mut h);
    start(&mut h, walker);
    assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
    h.app.complete_circuit();
    h.frames(3);
    grade(&mut h);
}

/// F3: the Open project counts a design made of Tiring neurons.
#[test]
fn the_open_project_passes_with_tiring_neurons() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/project_open/lesson.json"));
    let k = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "build_it").unwrap();
    h.app.debug_mark_done_until(k);
    h.app.enter_step(k);
    h.frames(5);
    build_take_turns(&mut h);
    grade(&mut h);
}

fn pop_named(h: &Headless, lesson_id: &str) -> PopId {
    h.app.lesson.as_ref().unwrap().pop_map[lesson_id]
}

/// R1: Pavlov's bell from shelf defaults. A Learn link from the bell starts weak and learns within the run; an Excite
/// link from food fires the drool neuron (the Learn link takes no share of it). Nothing is tuned.
#[test]
fn pavlov_is_passed_with_shelf_links_through_the_canvas() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s5_learn/c5_pavlov/lesson.json"));
    let (bell, food, drool) = (pop_named(&h, "bell"), pop_named(&h, "food"), pop_named(&h, "drool"));
    click_shelf(&mut h, "Learn");
    drag_link(&mut h, bell, drool);
    click_shelf(&mut h, "Excite");
    drag_link(&mut h, food, drool);
    let m = &h.app.model;
    let learn = m.projs.values().find(|j| j.pre == bell).unwrap();
    let excite = m.projs.values().find(|j| j.pre == food).unwrap();
    assert_eq!((learn.synapse.as_str(), learn.weight), ("bionet.exp_cond_stdp", crate::defaults::LEARN_START_NS));
    assert_eq!((excite.synapse.as_str(), excite.weight), ("bionet.exp_cond", 25.0));
    let learn = learn.id;
    grade(&mut h);
    let (start_w, end_w) = h.app.history.weight_change(learn).expect("the Learn link's strength is recorded during the run");
    assert!((start_w - 0.3).abs() < 1e-3 && end_w > 1.0, "it grew: {start_w} -> {end_w}");
}

/// R3: in 5.4 the student wires the Learn link (a build step), from the shelf's dashed Learn link.
#[test]
fn teach_a_reflex_has_the_student_add_the_learn_link() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s5_learn/p5_4_teach_a_reflex/lesson.json"));
    let k = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "build_learn").unwrap();
    h.app.debug_mark_done_until(k);
    h.app.enter_step(k);
    h.frames(5);
    let (bell, drool) = (pop_named(&h, "bell"), pop_named(&h, "drool"));
    assert!(!h.app.model.projs.values().any(|j| j.pre == bell), "the bell is not linked yet");
    click_shelf(&mut h, "Learn");
    drag_link(&mut h, bell, drool);
    h.frames(5);
    let j = h.app.model.projs.values().find(|j| j.pre == bell).unwrap();
    assert_eq!((j.synapse.as_str(), j.weight), ("bionet.exp_cond_stdp", 0.3));
    assert!(h.app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed), "the build goal ticks");
}

/// Pattern detective (Stage 5) from shelf Learn links at their defaults: the pair's links grow, C's does not.
#[test]
fn pattern_detective_is_passed_with_shelf_learn_links() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s5_learn/c5_pattern_detective/lesson.json"));
    click_shelf(&mut h, "Learn");
    let listener = pop_named(&h, "listener");
    for x in ["a", "b", "c"] {
        let pre = pop_named(&h, x);
        drag_link(&mut h, pre, listener);
    }
    grade(&mut h);
    let grown = |x: &str| {
        let pre = pop_named(&h, x);
        let j = h.app.model.projs.values().find(|j| j.pre == pre).unwrap().id;
        h.app.history.weight_change(j).unwrap().1
    };
    assert!(grown("a") > 1.0 && grown("b") > 1.0 && grown("c") < 0.3, "{} {} {}", grown("a"), grown("b"), grown("c"));
}

/// Remember the winner (capstone): a loop dragged onto each choice passes at its shelf strength (a slow memory loop),
/// and the referee holds the winner to a calm rate, well under the Coach's "very fast".
#[test]
fn remember_the_winner_is_passed_with_three_loops() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s4_decide/c4_remember_the_winner/lesson.json"));
    for x in ["choice_a", "choice_b", "choice_c"] {
        let g = pop_named(&h, x);
        drag_loop(&mut h, g);
        let j = h.app.model.projs.values().find(|j| j.pre == g && j.post == g).unwrap().id;
        assert_eq!((h.app.model.projs[&j].weight, h.app.model.proj_param(j, "tau_syn")), (0.15, Some(crate::defaults::LOOP_TAU_SYN)));
    }
    h.frames(3);
    let rep = run_report(&mut h);
    assert_eq!(rep.outcome, Outcome::Passed, "{:#?}", rep.conditions);
    let a = rep.conditions.iter().find(|c| c.description.contains("choice_a in [700")).and_then(|c| c.measured).unwrap();
    assert!((20.0..100.0).contains(&a), "A remembers at a calm rate: {a}");
}

/// Light switch from its hints: a loop on the memory (shelf strength), an eraser of 10 neurons that OFF excites and
/// that inhibits the memory (shelf strengths). The given brake keeps the memory calm.
#[test]
fn light_switch_passes_from_its_hints_through_the_canvas() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s4_decide/c4_light_switch/lesson.json"));
    let (memory, off) = (pop_named(&h, "memory"), pop_named(&h, "off_cue"));
    // hint 1
    drag_loop(&mut h, memory);
    // hint 2
    let eraser = add(&mut h, "Neuron");
    h.app.apply_edits(vec![crate::inspector::InspectorEdit::Size(eraser, 10)]);
    click_shelf(&mut h, "Excite");
    drag_link(&mut h, off, eraser);
    click_shelf(&mut h, "Inhibit");
    drag_link(&mut h, eraser, memory);
    let rep = run_report(&mut h);
    assert_eq!(rep.outcome, Outcome::Passed, "{:#?}", rep.conditions);
    let on = rep.conditions.iter().find(|c| c.description.contains("[300, 600)")).and_then(|c| c.measured).unwrap();
    assert!((20.0..100.0).contains(&on), "the memory holds at a calm rate: {on}");
}

/// R4b and the checklist: after a run on the free bench every group shows its firing rate, and the Coach's place
/// offers "When your circuit doesn't work" when it sees no problem.
#[test]
fn free_bench_shows_rates_and_the_checklist_after_a_run() {
    let mut h = ready();
    h.app.new_network();
    h.frames(3);
    let r = add(&mut h, "Random spikes");
    let n = add(&mut h, "Neuron");
    drag_link(&mut h, r, n);
    assert!(!texts(&h).iter().any(|(t, _)| t.ends_with(" /s")), "no numbers before a run");
    h.app.run_transport(crate::transport::TransportCmd::Run);
    drive_frames(&mut h, |h| h.app.history.t_ms() > 1500.0);
    let canvas = h.app.canvas_rect;
    let badges: Vec<String> = texts(&h).into_iter().filter(|(t, r)| t.ends_with(" /s") && canvas.contains(r.center())).map(|(t, _)| t).collect();
    assert_eq!(badges.len(), 2, "one badge per group: {badges:?}");
    let hz: Vec<f64> = badges.iter().map(|b| b.trim_end_matches(" /s").parse().unwrap()).collect();
    assert!(hz.iter().any(|x| (12.0..=28.0).contains(x)) && hz.iter().any(|x| *x < 12.0), "Random spikes rain at about 20 a second, the neuron fires a few times: {badges:?}");
    let link = texts(&h).into_iter().find(|(t, _)| t == crate::coach::FIX_LINK).expect("the checklist link in the Coach's place").1;
    h.click(link.center());
    h.frames(3);
    assert!(h.app.show_fix_card && texts(&h).iter().any(|(t, _)| t == crate::helpcard::TITLE));
}

/// The checklist is linked from a free build's hint ladder (the project included), and guided lessons show no rates.
#[test]
fn the_project_links_the_checklist_and_guided_lessons_show_no_rates() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/project_open/lesson.json"));
    assert!(!h.app.rate_badges_shown(), "the brief is not a free build yet");
    let k = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "build_it").unwrap();
    h.app.debug_mark_done_until(k);
    h.app.enter_step(k);
    h.frames(5);
    assert!(h.app.rate_badges_shown());
    let link = texts(&h).into_iter().find(|(t, _)| t == crate::helpcard::TITLE).expect("the checklist on the card").1;
    h.click(link.center());
    h.frames(3);
    assert!(h.app.show_fix_card);
    h.app.leave_lesson();
    start(&mut h, include_str!("../../../../tutorial/path/s1_spark/p1_2_louder_means_faster/lesson.json"));
    assert!(!h.app.rate_badges_shown());
}

/// Two Tiring neurons with pushes and Inhibit links both ways, made as the canvas makes them (the drags are
/// `build_take_turns`).
fn pair_that_takes_turns(h: &mut Headless) -> (PopId, PopId) {
    let mut tiring = || {
        h.app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.adaptive_lif".into())]);
        h.frames(3);
        h.app.selection.single_pop().expect("added")
    };
    let (a, b) = (tiring(), tiring());
    for (x, y) in [(a, b), (b, a)] {
        let (port, ty) = h.app.catalog.ports("bionet.adaptive_lif", PortDir::In).first().map(|p| (p.name.clone(), p.ty)).unwrap();
        let from = crate::snap::PortRef { pop: x, port: "spikes".into(), dir: PortDir::Out };
        let syn = crate::snap::choose_synapse(&h.app.catalog, h.app.pairing(), "bionet.exp_cond", PortType::Spikes, ty, "bionet.adaptive_lif").unwrap();

        let j = h.app.model.add_link(&h.app.catalog, &from, &crate::snap::PortRef { pop: y, port, dir: PortDir::In }, &syn);
        assert!(crate::defaults::set_inhibit(&mut h.app.model, &h.app.catalog, j, true));
    }
    h.app.undo.record("Connect", None, &h.app.model);
    h.app.reconcile_lesson_edits();
    h.app.model.set_param(a, "i_e", 300.0);
    h.app.model.set_param(b, "i_e", 270.0);
    h.frames(3);
    (a, b)
}

/// The part names and where they sit on the canvas.
fn layout(h: &Headless) -> Vec<(String, [i32; 2])> {
    let mut v: Vec<(String, [i32; 2])> = h.app.model.pops.values().map(|p| (p.name.clone(), [p.pos.x.round() as i32, p.pos.y.round() as i32])).collect();
    v.sort();
    v
}

fn answers(h: &Headless) -> Vec<(Option<bionet_lesson::LearnerAnswer>, String)> {
    h.app.lesson.as_ref().unwrap().steps.iter().map(|s| (s.answer.clone(), s.draft_text.clone())).collect()
}

/// Critic N1 (P0): the student writes the design sheet, builds and passes, leaves for Home and comes back. The
/// answers, the draft and where every part sits come back as they were, the work file is not written over, and the
/// teacher's "Open the network" shows the same layout.
#[test]
fn the_open_project_comes_back_with_its_answers_and_layout() {
    use super::LessonEvent as E;
    let d = std::env::temp_dir().join(format!("bionet-project-resume-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let mut h = ready();
    h.app.paths.docs = Some(d.join("docs"));
    h.app.transport.speed_slider = 1.0;
    crate::home::apply(&mut h.app, crate::home::HomeAction::OpenEntry("project_open".into()));
    h.frames(5);
    h.app.apply_lesson_event(E::Next);
    for text in ["My two neurons take turns, like legs walking.", "Two Tiring neurons, each with a push; Inhibit links both ways. Closest: Walker."] {
        h.app.apply_lesson_event(E::Pick(0));
        h.app.apply_lesson_event(E::SetText(text.into()));
        h.app.apply_lesson_event(E::SubmitReflection);
        h.app.apply_lesson_event(E::Next);
        h.frames(2);
    }
    let (a, b) = pair_that_takes_turns(&mut h);
    h.app.model.pops.get_mut(&a).unwrap().pos = egui::pos2(-160.0, 40.0);
    h.app.model.pops.get_mut(&b).unwrap().pos = egui::pos2(190.0, -70.0);
    h.frames(2);
    grade(&mut h);
    h.app.apply_lesson_event(E::Next);
    h.app.apply_lesson_event(E::SetText("Each one brakes the other until it gets tired".into()));
    h.frames(3);
    let (laid_out, written) = (layout(&h), answers(&h));
    let file = h.app.my_networks_dir().unwrap().join(crate::handin::WORK_DIR).join("project_open.handin.json");
    let saved = std::fs::read_to_string(&file).expect("the work is kept");

    h.app.go_home();
    h.frames(3);
    crate::home::apply(&mut h.app, crate::home::HomeAction::Continue);
    h.frames(8);
    let run = h.app.lesson.as_ref().expect("Continue reopens the project");
    assert_eq!(run.lesson.steps[run.current].id, "how", "back at the step the student was on");
    assert_eq!(answers(&h), written, "every answer and the draft come back");
    let plan = run.lesson.steps.iter().position(|s| s.choose.is_some()).unwrap();
    assert_eq!(h.app.lesson.as_ref().unwrap().steps[plan].pick, Some(0), "the picked behaviour comes back");
    assert!(h.app.lesson.as_ref().unwrap().lesson.steps[run.current - 1].extra_conditions.iter().any(|c| matches!(c, bionet_lesson::XCondition::Behaviour { .. })), "and the build step checks it");
    assert_eq!(layout(&h), laid_out, "every part where the student put it");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), saved, "reopening does not write over the work");

    // Teacher T5: testing a prediction changes the circuit; the hand-in keeps the design that passed as well
    let first = *h.app.model.pops.keys().next().unwrap();
    h.app.model.set_param(first, "i_e", 0.0);
    h.app.undo.record("Push", None, &h.app.model);
    h.frames(3);
    // the teacher opens the hand-in: the student's layout, not a re-laid-out copy
    let w = h.app.saved_work("project_open").unwrap();
    assert!(w.network_after_test.is_some(), "the circuit after the test is kept too");
    assert!(w.answers.iter().filter(|a| a.submitted).count() == 2 && w.answers.iter().any(|a| a.text.starts_with("Each one brakes")), "{:?}", w.answers);
    assert!(w.answers.iter().any(|a| a.choice == "Two neurons take turns"), "the teacher sees the pick: {:?}", w.answers);
    h.app.go_home();
    h.app.open_handin_network(&w).unwrap();
    assert_eq!(layout(&h), laid_out, "Open the network shows the student's layout");
    assert!(h.app.model.pops.values().all(|p| h.app.model.param(p.id, "i_e").is_some_and(|v| v > 0.0)), "and the design that passed, not the tested change");
    let _ = std::fs::remove_dir_all(&d);
}

/// R5: Calm the crowd passes when the student follows its hints with shelf parts: a 100-cell brake group, the four
/// links the hints name (shelf strengths), then the one strength hint 3 gives. Shelf defaults alone keep a regular beat.
#[test]
fn calm_the_crowd_passes_from_its_hints_through_the_canvas() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s3_circuits/c3_calm_the_crowd/lesson.json"));
    let pop = |h: &Headless, name: &str| *h.app.model.pops.iter().find(|(_, p)| p.name == name).unwrap_or_else(|| panic!("{name}")).0;
    let (crowd, input) = (pop(&h, "Excite crowd"), pop(&h, "Input"));
    // hint 1
    let brakes = add(&mut h, "Neuron");
    h.app.apply_edits(vec![crate::inspector::InspectorEdit::Size(brakes, 100)]);
    drag_link(&mut h, crowd, brakes);
    click_shelf(&mut h, "Inhibit");
    drag_link(&mut h, brakes, crowd);
    // hint 2
    click_shelf(&mut h, "Excite");
    drag_link(&mut h, input, brakes);
    click_shelf(&mut h, "Inhibit");
    drag_link(&mut h, brakes, brakes);
    let link = |h: &Headless, pre, post| *h.app.model.projs.iter().find(|(_, j)| j.pre == pre && j.post == post).expect("drawn").0;
    let inhibits = |h: &Headless, pre, post| crate::defaults::is_inhibit(&h.app.model, link(h, pre, post));
    assert_eq!([inhibits(&h, crowd, brakes), inhibits(&h, input, brakes), inhibits(&h, brakes, crowd), inhibits(&h, brakes, brakes)], [false, false, true, true]);
    assert_ne!(run_report(&mut h).outcome, Outcome::Passed, "shelf strengths alone: hint 3 is needed");
    // hint 3
    let j = link(&h, input, brakes);
    h.app.apply_edits(vec![crate::inspector::InspectorEdit::Proj(j, crate::inspector::ProjEdit::Weight(1.0))]);
    grade(&mut h);
}


/// Click the middle of link `j` on the canvas (the student selects it again after pressing Escape).
fn click_link(h: &mut Headless, j: crate::ids::ProjId) {
    let g = crate::hit::link_geoms(&h.app.model, &h.app.catalog).remove(&j).expect("link geometry");
    let mid = h.screen_of_world(crate::links::cubic_point(&g.pts, 0.5));
    assert!(h.app.canvas_rect.contains(mid), "the link's middle is on the canvas");
    h.click(mid);
    h.frames(3);
    assert_eq!(h.app.selection.single_proj(), Some(j), "a click on the link selects it");
}

/// Draw every guided link of `step` with the other kind, then switch it through the chip (`chip`) or Details
/// (which a small window has no room for).
fn wrong_kinds_are_fixed(h: &mut Headless, lesson: &str, step: &str, chip: bool) {
    let k = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == step).unwrap_or_else(|| panic!("{lesson}: no step {step}"));
    h.app.debug_mark_done_until(k);
    h.app.enter_step(k);
    h.frames(5);
    let slots = h.app.lesson.as_ref().unwrap().lesson.steps[k].build.clone();
    for b in &slots {
        if let bionet_lesson::BuildSlot::Pop(id) = b {
            let comp = h.app.lesson.as_ref().unwrap().lesson.network.pops.iter().find(|p| p.id == *id).unwrap().component.clone();
            click_shelf(h, crate::palette::shelf_name(&comp).expect("a shelf part"));
        }
    }
    for b in &slots {
        let bionet_lesson::BuildSlot::Proj(id) = b else { continue };
        let run = h.app.lesson.as_ref().unwrap();
        let j = run.proj_map[id];
        let t = run.ghosts.template(j).expect("slot template").clone();
        let want = crate::links::is_inhibitory(&t, &h.app.model);
        let (pre, post) = (t.pre, t.post);
        h.app.link_inhibit = !want;
        // the student clicks away from the last link first, so its chip is closed
        h.app.selection.clear();
        h.frames(2);
        drag_link(h, pre, post);
        h.frames(3);
        let goal = |h: &Headless| h.app.lesson.as_ref().unwrap().live_goals.iter().find(|g| g.description.contains(" should ")).map(|g| g.description.clone());
        let fix = goal(h).unwrap_or_else(|| panic!("{lesson} {id}: no fix-the-kind goal"));
        assert!(fix.starts_with("The link from "), "{fix}");
        let kind = if want { "Inhibit" } else { "Excite" };
        let left = h.app.canvas_rect.left();
        assert!(texts(h).iter().any(|(t, r)| t == kind && r.center().x < left), "{lesson} {id}: the strip still offers {kind}");
        h.app.selection.clear();
        h.frames(3);
        click_link(h, j);
        let canvas = h.app.canvas_rect;
        let on = |r: &egui::Rect| if chip { canvas.contains(r.center()) } else { r.center().x > canvas.right() };
        let at = texts(h).into_iter().find(|(t, r)| t == kind && on(r)).unwrap_or_else(|| panic!("{lesson} {id}: no {kind} in the {}", if chip { "chip" } else { "Details" })).1;
        h.click(at.center());
        h.frames(3);
        assert_eq!(crate::defaults::is_inhibit(&h.app.model, j), want, "{lesson} {id}: switched");
        assert!(goal(h).is_none(), "{lesson} {id}: the goal ticks");
    }
    assert!(h.app.lesson.as_ref().unwrap().live_goals.iter().all(|g| g.passed), "{lesson}: every build goal ticks");
}

/// M1 (Teacher review 3, 4.1): a guided link drawn with the wrong kind can always be fixed, by the chip or in
/// Details, at a full and a small window, in every lesson that asks the student to pick the kind.
#[test]
fn every_guided_link_drawn_with_the_wrong_kind_can_be_fixed() {
    let lessons = [
        ("p3_1", include_str!("../../../../tutorial/path/s3_circuits/p3_1_knee_jerk/lesson.json")),
        ("p3_3", include_str!("../../../../tutorial/path/s3_circuits/p3_3_brakes_keep_it_calm/lesson.json")),
        ("p3_4", include_str!("../../../../tutorial/path/s3_circuits/p3_4_beat_from_a_pair/lesson.json")),
        ("p4_1", include_str!("../../../../tutorial/path/s4_decide/p4_1_referee/lesson.json")),
        ("p4_4", include_str!("../../../../tutorial/path/s4_decide/p4_4_on_off_switch/lesson.json")),
    ];
    for (size, chip) in [(vec2(1440.0, 900.0), false), (vec2(1180.0, 800.0), true)] {
        for (name, src) in lessons {
            let mut h = ready();
            h.screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            h.frames(3);
            start(&mut h, src);
            let steps: Vec<String> = h.app.lesson.as_ref().unwrap().lesson.steps.iter().filter(|s| s.build.iter().any(|b| matches!(b, bionet_lesson::BuildSlot::Proj(_)))).map(|s| s.id.clone()).collect();
            for s in steps {
                wrong_kinds_are_fixed(&mut h, name, &s, chip);
            }
        }
    }
}

/// M4: the project's Test a prediction runs the student's circuit for a fixed 4 s from the card, and then says each
/// group's rate, so the numbers before and after a change come from the same experiment.
#[test]
fn the_project_test_step_runs_four_seconds_and_says_the_rates() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/project_open/lesson.json"));
    let k = h.app.lesson.as_ref().unwrap().lesson.steps.iter().position(|s| s.id == "test").unwrap();
    h.app.debug_mark_done_until(k);
    h.app.enter_step(k);
    h.frames(5);
    let (a, _) = pair_that_takes_turns(&mut h);
    let name = h.app.model.pops[&a].name.clone();
    assert!(texts(&h).iter().any(|(t, _)| t == "Run the experiment (4000 ms)"), "the card has the fixed run: {:?}", texts(&h));
    run_report_free(&mut h);
    assert_eq!(h.app.history.latest_step, Some(40_000), "exactly 4 s at dt 0.1 ms");
    let line = texts(&h).into_iter().map(|(t, _)| t).find(|t| t.starts_with(&format!("{name}: "))).expect("a rate line per group");
    assert!(line.ends_with("times a second at the end of the run"), "{line}");
}

/// Run the current step's experiment to its end (a step with no goals has no report).
fn run_report_free(h: &mut Headless) {
    h.app.start_experiment(false);
    assert!(h.app.lesson.as_ref().unwrap().capture.is_some(), "the experiment did not start");
    let clock = h.clock.clone();
    drive(&mut h.app, &clock, capture_none, 400_000);
    h.frames(3);
}

/// Underdog from its hints: the lesson's links stay as they are (a second Input C → C link is refused), so the student
/// adds a relay group between Input C and Choice C; at shelf strengths it fails, hint 3's strengths pass.
#[test]
fn underdog_passes_from_its_hints_through_the_canvas() {
    let mut h = ready();
    start(&mut h, include_str!("../../../../tutorial/path/s4_decide/c4_underdog/lesson.json"));
    let pop = |h: &Headless, name: &str| *h.app.model.pops.iter().find(|(_, p)| p.name == name).unwrap_or_else(|| panic!("{name}")).0;
    let (input, choice) = (pop(&h, "Input C"), pop(&h, "Choice C"));
    let key = |j: &crate::model::Projection| (j.pre, j.post, j.synapse.clone(), j.weight, j.params.clone());
    let before: Vec<_> = h.app.model.projs.iter().map(|(id, j)| (*id, key(j))).collect();
    // hint 2
    let relay = add(&mut h, "Neuron");
    h.app.apply_edits(vec![crate::inspector::InspectorEdit::Size(relay, 20)]);
    drag_link(&mut h, input, relay);
    drag_link(&mut h, relay, choice);
    assert!(before.iter().all(|(id, k)| h.app.model.projs.get(id).map(key).as_ref() == Some(k)), "the lesson's links are untouched");
    assert_ne!(run_report(&mut h).outcome, Outcome::Passed, "shelf strengths alone: hint 3 is needed");
    // hint 3
    let link = |h: &Headless, pre, post| *h.app.model.projs.iter().find(|(_, j)| j.pre == pre && j.post == post).expect("drawn").0;
    let (j1, j2) = (link(&h, input, relay), link(&h, relay, choice));
    h.app.apply_edits(vec![crate::inspector::InspectorEdit::Proj(j1, crate::inspector::ProjEdit::Weight(10.0)), crate::inspector::InspectorEdit::Proj(j2, crate::inspector::ProjEdit::Weight(4.0))]);
    grade(&mut h);
}

/// Draw `links` (pre, post, inhibit) with the shelf; the run must fail at shelf strengths. Then set hint 3's strengths
/// (`tuned`: pre, post, strength) and the challenge passes.
fn passes_from_hints(src: &str, links: &[(&str, &str, bool)], tuned: &[(&str, &str, f64)]) -> bionet_lesson::StepReport {
    let mut h = ready();
    start(&mut h, src);
    for &(pre, post, inhibit) in links {
        click_shelf(&mut h, if inhibit { "Inhibit" } else { "Excite" });
        let (a, b) = (pop_named(&h, pre), pop_named(&h, post));
        drag_link(&mut h, a, b);
        assert_eq!(crate::defaults::is_inhibit(&h.app.model, h.app.model.projs.values().find(|j| j.pre == a && j.post == b).unwrap().id), inhibit);
    }
    let shelf = run_report(&mut h);
    assert_ne!(shelf.outcome, Outcome::Passed, "shelf strengths alone: hint 3 is needed {:#?}", shelf.conditions);
    let edits = tuned
        .iter()
        .map(|&(pre, post, w)| {
            let (a, b) = (pop_named(&h, pre), pop_named(&h, post));
            let j = h.app.model.projs.values().find(|j| j.pre == a && j.post == b).expect("drawn").id;
            crate::inspector::InspectorEdit::Proj(j, crate::inspector::ProjEdit::Weight(w))
        })
        .collect();
    h.app.apply_edits(edits);
    h.frames(3);
    let rep = run_report(&mut h);
    assert_eq!(rep.outcome, Outcome::Passed, "{:#?}", rep.conditions);
    rep
}

#[test]
fn count_to_two_passes_from_its_hints_through_the_canvas() {
    passes_from_hints(include_str!("../../../../tutorial/path/s2_connect/c2_count_to_two/lesson.json"), &[("tap", "output", false)], &[("tap", "output", 18.0)]);
}

#[test]
fn fast_drummer_passes_from_its_hints_through_the_canvas() {
    passes_from_hints(include_str!("../../../../tutorial/path/s2_connect/c2_fast_drummer/lesson.json"), &[("drum", "output", false)], &[("drum", "output", 17.0)]);
}

#[test]
fn heartbeat_passes_from_its_hints_through_the_canvas() {
    passes_from_hints(include_str!("../../../../tutorial/path/s3_circuits/c3_heartbeat/lesson.json"), &[("vagus", "heart", true)], &[("vagus", "heart", 3.5)]);
}

#[test]
fn attention_gate_passes_from_its_hints_through_the_canvas() {
    let links = [("message", "output", false), ("attention", "output", false)];
    passes_from_hints(include_str!("../../../../tutorial/path/s3_circuits/c3_attention_gate/lesson.json"), &links, &[("message", "output", 1.0)]);
}
