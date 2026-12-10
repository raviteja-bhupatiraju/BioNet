//! Headless scenes for docs/companion (the book companion): tutorial steps, book labs and examples run on the real
//! Julia engine (one engine process shared by all scenes of a `--shot comp_all` run), then rendered like every other
//! `--shot` scene. Scene names: `comp_<lesson>__<step>[__ref]` (a tutorial step; `__ref` shows the Reference reader
//! with the figure fit instead of the lesson card), `comp_lab_<dir>__<step>` (a book lab step),
//! `comp_ex_<slug>` (an example network run to its expected duration).
use crate::engine::EngineClient;
use crate::headless::Headless;
use crate::lesson::LessonEvent;
use crate::mock::ManualClock;
use crate::sidedock::DockTab;
use crate::theme::ThemeChoice;
use crate::transport::TransportCmd;
use crate::tutorial;
use bionet_lesson::{Answer, StepBody};
use bionet_proto::{Command, Event};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const SCENES: &[&str] = &[
    // chapter 1
    "comp_t01_01_computing_element__all_or_none",
    "comp_t01_06_population_code__adrian_curve",
    // chapter 2
    "comp_t02_04_rc_battery__charge_curve",
    "comp_t02_07_isi_fi__fi_sweep",
    "comp_t02_08_euler_methods__spike_times__ref",
    "comp_t02_10_izhikevich_model__ch__ref",
    "comp_t02_11_izh_program_stepsize__coarse_step__ref",
    "comp_t02_12_poisson_trains__poisson_stats",
    "comp_lab_10_book_ch2__rs_check",
    // chapter 3
    "comp_t03_03_alpha_conductance__alpha_peak",
    "comp_t03_05_temporal_summation__train_sum",
    "comp_t03_06_conductance_traces__three_methods",
    "comp_t03_12_stdp_rule__window_sweep",
    "comp_t03_15_nmda_plasticity__coincidence",
    "comp_t03_15_nmda_plasticity__early_late_lab",
    // chapter 4
    "comp_t04_03_ap_story__single_pulse__ref",
    "comp_t04_06_hh_numerics__book_vs_matlab__ref",
    "comp_t04_07_fi_type2__onset_jump__ref",
    "comp_lab_12_book_ch4_hh__steady_check",
    // chapter 5
    "comp_t05_03_length_constant__exp_decay",
    "comp_t05_05_fe_heat__fe_run",
    "comp_t05_06_stability__unstable",
    "comp_t05_08_cn_boundaries__cn_big",
    "comp_t05_10_constant_input__time_courses",
    "comp_t05_12_ap_propagation__annihilation__ref",
    "comp_lab_14_book_ch5_cable__speed_check",
    // chapter 6
    "comp_t06_04_active_compartments__same_speed__ref",
    "comp_t06_06_myelinated_axon__fig610",
    "comp_t06_08_branched_example__fig615",
    "comp_t06_10_whole_neuron__near_fires",
    // chapter 7
    "comp_t07_02_linear_oscillator__fig71_overlay",
    "comp_t07_03_van_der_pol__limit_cycle",
    "comp_t07_04_fhn_excitability__fire",
    "comp_t07_08_fhn_hopf__ramp__ref",
    "comp_lab_13_book_ch7_dynamics__observe_type2",
    // long runs last
    "comp_lab_16_book_ch3_plasticity__song",
    "comp_t03_14_stdp_many_inputs__balanced",
];

/// The engine of the current process, shared by the scenes; `Ready` is replayed to every new app.
struct Shared {
    inner: Box<dyn EngineClient>,
    ready: Option<Event>,
}

thread_local! {
    static SHARED: RefCell<Option<Rc<RefCell<Shared>>>> = const { RefCell::new(None) };
}

struct SharedEngine {
    s: Rc<RefCell<Shared>>,
    announced: bool,
}

impl EngineClient for SharedEngine {
    fn send(&mut self, cmd: Command) {
        if !matches!(cmd, Command::Hello { .. }) {
            self.s.borrow_mut().inner.send(cmd);
        }
    }
    fn try_recv(&mut self) -> Option<Event> {
        let mut s = self.s.borrow_mut();
        if !self.announced {
            if let Some(r) = s.ready.clone() {
                self.announced = true;
                return Some(r);
            }
        }
        let ev = s.inner.try_recv()?;
        if matches!(ev, Event::Ready { .. }) {
            s.ready = Some(ev.clone());
            if self.announced {
                return None;
            }
            self.announced = true;
        }
        Some(ev)
    }
    fn wants_hello(&self) -> bool {
        false
    }
}

#[cfg(feature = "julia")]
fn spawn() -> Result<Box<dyn EngineClient>, String> {
    let root = crate::hostclient::locate_engine_root().ok_or("engine-julia not found (run from the repository or set BIONET_ROOT)")?;
    Ok(Box::new(crate::hostclient::HostAdapter::spawn_julia(&root)))
}

#[cfg(not(feature = "julia"))]
fn spawn() -> Result<Box<dyn EngineClient>, String> {
    Err("built without the julia feature".into())
}

fn shared() -> Result<Rc<RefCell<Shared>>, String> {
    SHARED.with(|c| {
        if let Some(s) = c.borrow().as_ref() {
            return Ok(s.clone());
        }
        let s = Rc::new(RefCell::new(Shared { inner: spawn()?, ready: None }));
        *c.borrow_mut() = Some(s.clone());
        Ok(s)
    })
}

/// Frames (with a little wall time for the engine process) until `done` or `secs` elapse.
fn pump(h: &mut Headless, secs: f64, done: &dyn Fn(&Headless) -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        h.frame(Vec::new());
        if done(h) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    false
}

fn julia_headless(theme: ThemeChoice) -> Result<Headless, String> {
    let s = shared()?;
    // drop what the previous scene left in the pipe
    loop {
        let mut b = s.borrow_mut();
        match b.inner.try_recv() {
            Some(ev @ Event::Ready { .. }) => b.ready = Some(ev),
            Some(_) => {}
            None => break,
        }
    }
    let mut h = Headless::with_engine(Box::new(SharedEngine { s, announced: false }), ManualClock::new()).themed(theme);
    h.frames(5);
    if !pump(&mut h, 600.0, &|h| h.app.engine_name.as_deref().is_some_and(|n| n != "bionet-ref") && h.app.status == crate::engine::EngineStatus::Ready) {
        return Err(format!("the Julia engine did not become ready: {:?} {:?}", h.app.engine_name, h.app.status));
    }
    Ok(h)
}

/// y of the "Scope" header of the bottom instrument panel.
fn scope_y(h: &Headless) -> Option<f32> {
    crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().filter(|(t, _)| t == "Scope").map(|(_, r)| r.min.y).fold(None, |m: Option<f32>, y| Some(m.map_or(y, |m| m.max(y))))
}

/// Drag the top edge of the bottom instrument panel up so the plots get about half the window.
fn grow_plots(h: &mut Headless) {
    use egui::{pos2, Event, Modifiers, PointerButton};
    let x = h.app.canvas_rect.center().x;
    let target = h.screen.height() * 0.45;
    let btn = |p, pressed| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    for dy in [8.0f32, 10.0, 12.0, 14.0, 6.0, 16.0, 18.0, 20.0, 4.0, 22.0] {
        let Some(sy) = scope_y(h) else { return };
        if sy < target + 40.0 {
            break;
        }
        let y0 = sy - dy;
        let y1 = target - (sy - y0);
        h.frame(vec![Event::PointerMoved(pos2(x, y0))]);
        h.frame(vec![Event::PointerMoved(pos2(x, y0))]);
        h.frame(vec![btn(pos2(x, y0), true)]);
        for k in 1..=10 {
            h.frame(vec![Event::PointerMoved(pos2(x, y0 + (y1 - y0) * k as f32 / 10.0))]);
        }
        h.frame(vec![btn(pos2(x, y1), false)]);
        h.frame(vec![Event::PointerMoved(pos2(x - 300.0, 60.0))]);
        h.frames(3);
    }
}

fn run_done(h: &Headless) -> bool {
    h.app.lesson.as_ref().is_some_and(|r| r.capture.is_none()) && !h.app.transport.running
}

/// Enter step `sid` of the open lesson (earlier steps marked done), answer a prediction correctly, apply a
/// manipulation's solution, and run its experiment to the end.
fn run_step(h: &mut Headless, sid: &str) -> Result<(), String> {
    let (i, body) = {
        let run = h.app.lesson.as_ref().ok_or("the lesson did not start")?;
        let i = run.lesson.steps.iter().position(|s| s.id == sid).ok_or(format!("no step {sid}"))?;
        (i, run.lesson.steps[i].body.clone())
    };
    h.app.debug_mark_done_until(i);
    h.app.lesson_goto(i);
    h.frames(3);
    match &body {
        StepBody::Prediction { answer, .. } => {
            match answer {
                Answer::Choice { correct, .. } => h.app.apply_lesson_event(LessonEvent::Choose(*correct)),
                Answer::Numeric { value, .. } => h.app.apply_lesson_event(LessonEvent::SetNumeric(*value)),
            }
            h.app.apply_lesson_event(LessonEvent::LockGuess);
        }
        StepBody::Manipulation { .. } | StepBody::Challenge { .. } => h.app.show_answer(),
        _ => {}
    }
    h.frames(2);
    h.app.transport.speed_slider = 1.0;
    h.app.start_experiment(false);
    h.frames(2);
    if !pump(h, 300.0, &run_done) {
        return Err(format!("step {sid} did not finish"));
    }
    h.frames(10);
    Ok(())
}

fn build_step(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let rest = name.strip_prefix("comp_").unwrap_or(name);
    let parts: Vec<&str> = rest.split("__").collect();
    let (lesson, sid, reference) = match parts.as_slice() {
        [l, s] => (*l, *s, false),
        [l, s, "ref"] => (*l, *s, true),
        _ => return Err(format!("bad scene name {name}")),
    };
    let mut h = julia_headless(theme)?;
    tutorial::open_lesson(&mut h.app, lesson, None);
    pump(&mut h, 30.0, &|h| h.app.lesson.is_some());
    h.frames(5);
    if !tutorial::experiments_allowed(&h.app) {
        return Err(format!("{lesson}: experiments not allowed on {:?}", h.app.engine_name));
    }
    let short = lesson.to_string();
    let figs: Vec<String> = h.app.tutorial.data.meta(&short).and_then(|m| m.steps.get(sid)).map(|m| m.figures.clone()).unwrap_or_default();
    if let Some(f) = figs.first() {
        h.app.tutorial.pending_fit_step = Some((sid.to_string(), f.clone()));
    }
    run_step(&mut h, sid)?;
    if reference {
        h.app.show_dock_tab(DockTab::Reference);
        h.app.tutorial.reader_lesson = Some(short.clone());
        let anchor = h.app.tutorial.data.meta(&short).and_then(|m| m.steps.get(sid)).and_then(|m| m.reader_anchor.clone());
        h.app.tutorial.scroll_to = anchor;
    } else {
        h.app.dock_tab = DockTab::Lesson;
    }
    // let toasts and banners expire
    h.time += 12.0;
    h.app.game.core.banners.clear();
    h.app.game.banner = None;
    grow_plots(&mut h);
    h.frames(6);
    h.settle(6, 60);
    Ok(h)
}

fn build_lab(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let rest = name.strip_prefix("comp_lab_").unwrap_or(name);
    let (dir, sid) = rest.split_once("__").ok_or(format!("bad scene name {name}"))?;
    let mut h = julia_headless(theme)?;
    let entry = h.app.lessons.iter().position(|e| e.dir.ends_with(dir)).ok_or(format!("no lab {dir}"))?;
    h.app.start_lesson(entry)?;
    h.frames(5);
    run_step(&mut h, sid)?;
    h.app.dock_tab = DockTab::Lesson;
    // let toasts and banners expire
    h.time += 12.0;
    h.app.game.core.banners.clear();
    h.app.game.banner = None;
    grow_plots(&mut h);
    h.frames(6);
    h.settle(6, 60);
    Ok(h)
}

fn example_duration(slug: &str) -> Option<f64> {
    let root = crate::instruments::overlay::locate_repo_root()?;
    let text = std::fs::read_to_string(root.join("examples").join(slug).join("example.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("expected")?.get("duration_ms")?.as_f64()
}

fn build_example(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    let slug = name.strip_prefix("comp_ex_").unwrap_or(name);
    let mut h = julia_headless(theme)?;
    let i = h.app.examples.iter().position(|e| e.slug == slug).ok_or(format!("no example {slug}"))?;
    let dur = example_duration(slug).ok_or(format!("{slug}: no expected.duration_ms"))?;
    h.app.request(crate::filemenu::PendingAction::OpenExample(i));
    h.app.show_watch_note = false;
    h.frames(5);
    h.app.transport.speed_slider = 1.0;
    h.app.run_transport(TransportCmd::Run);
    h.frames(2);
    let reached = pump(&mut h, 300.0, &|h| h.app.history.t_ms() + 1e-6 >= dur || (!h.app.transport.running && h.app.history.t_ms() > 0.0));
    if h.app.transport.running {
        h.app.run_transport(TransportCmd::Pause);
    }
    if !reached {
        return Err(format!("example {slug} did not reach {dur} ms (at {} ms)", h.app.history.t_ms()));
    }
    // let toasts and banners expire
    h.time += 12.0;
    h.app.game.core.banners.clear();
    h.app.game.banner = None;
    grow_plots(&mut h);
    h.frames(6);
    h.settle(6, 60);
    Ok(h)
}

pub fn build(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    if name.starts_with("comp_lab_") {
        build_lab(name, theme)
    } else if name.starts_with("comp_ex_") {
        build_example(name, theme)
    } else {
        build_step(name, theme)
    }
}
