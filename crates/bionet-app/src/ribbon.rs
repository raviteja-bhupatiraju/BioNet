//! The bench bar (spec §3.3, Designer 02 §3a): one 48 px row in place of the old ribbon and review row.
//! `⌂ Home` · breadcrumb · step dots · Undo/Redo · Run/Pause · Step · speed · time · Lab tools · ⋯
//! Narrow windows keep Home, Run, Step, time and ⋯; the rest moves into ⋯ (Designer 02 §3c).
use crate::icons::Icon;
use crate::theme;
use crate::transport::{speed_from_slider, speed_label, EditCmd, TransportCmd, TransportInfo, TransportState};
use crate::widgets::{self, Kind};
use crate::workspace::{BarMode, SpeedPreset};
use egui::{Response, Ui};

pub const BENCH_BAR_H: f32 = 48.0;
/// Tooltip of Run outside a run step.
pub const RUN_TIP: &str = "Run the network (Space). A changed network starts again at 0 ms.";
/// Tooltip of Restart: a fresh run from 0 ms, no question asked (F7).
pub const RESTART_TIP: &str = "Start again from 0 ms with the network as it is now.";
/// Tooltip of Restart on the free bench: a test run of `ms` (N6).
pub fn test_run_tip(ms: f64) -> String {
    let s = crate::testrun::seconds(ms);
    format!("Start again from 0 ms and run for {s}, then stop, so you can look back over the whole run. Run keeps going after it.")
}
/// Tooltip of Run on a lesson's run step: the card's Run and this one are the same action (D9).
pub const RUN_STEP_TIP: &str = "Run this step's experiment (Space): the same as the Run button on the card.";

/// One step of the running lesson in the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dot {
    Done,
    Current,
    /// Reachable, not done yet.
    Open,
    Locked,
}

/// The lesson's entries in the ⋯ menu.
#[derive(Clone, Copy, Debug, Default)]
pub struct LessonMenu {
    pub demo: bool,
    pub demo_running: bool,
    pub answer: bool,
    /// The step builds: "Complete the circuit" in place of "Show the answer".
    pub complete: bool,
    pub deeper: bool,
}

/// What the bar shows.
#[derive(Clone, Debug)]
pub struct BenchInfo {
    pub transport: TransportInfo,
    pub mode: BarMode,
    /// "Spark › 1.1 Make it fire", "Textbook 1.3 › title" or "Rhythm maker".
    pub crumb: String,
    /// A free network: its name, editable from the breadcrumb.
    pub rename: Option<String>,
    /// The running lesson's steps with their titles.
    pub dots: Vec<(Dot, String)>,
    pub lab_tools: bool,
    /// Run triggers the lesson step's experiment.
    pub run_step: bool,
    pub lesson: Option<LessonMenu>,
}

/// Entries of the ⋯ menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarItem {
    RestartLesson,
    ExitLesson,
    WatchDemo,
    StopDemo,
    ShowAnswer,
    Complete,
    GoDeeper,
    Help,
    Settings,
}

/// What the user did in the bar this frame.
#[derive(Debug, Default)]
pub struct BenchOut {
    pub cmds: Vec<TransportCmd>,
    /// Run / Pause was pressed (the app decides: the step's experiment, or run continuously).
    pub run: bool,
    pub edits: Vec<EditCmd>,
    pub home: bool,
    pub goto: Option<usize>,
    pub lab_tools: Option<bool>,
    pub rename: Option<String>,
    pub item: Option<BarItem>,
    pub run_protocol: bool,
    /// Restart was pressed: run again from 0 ms.
    pub restart: bool,
}

fn divider(ui: &mut Ui) {
    let t = theme::tokens(ui.ctx());
    let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, 24.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0.0, t.line);
}

fn dots_ui(ui: &mut Ui, dots: &[(Dot, String)], out: &mut BenchOut) {
    let t = theme::tokens(ui.ctx());
    ui.spacing_mut().item_spacing.x = 4.0;
    for (k, (d, title)) in dots.iter().enumerate() {
        let sense = if matches!(d, Dot::Done | Dot::Open) { egui::Sense::click() } else { egui::Sense::hover() };
        let (r, resp) = ui.allocate_exact_size(egui::vec2(14.0, 20.0), sense);
        let c = r.center();
        let p = ui.painter();
        match d {
            Dot::Done => {
                p.circle_filled(c, 4.5, t.text_muted);
            }
            Dot::Current => {
                p.circle_filled(c, 5.5, t.accent);
                p.circle_stroke(c, 7.0, egui::Stroke::new(1.5, theme::alpha(t.accent, 90)));
            }
            Dot::Open => {
                p.circle_stroke(c, 4.0, egui::Stroke::new(1.5, t.text_muted));
            }
            Dot::Locked => {
                p.circle_stroke(c, 4.0, egui::Stroke::new(1.0, t.text_faint));
            }
        }
        let tip = format!("Step {}: {title}", k + 1);
        let resp = resp.on_hover_text(tip);
        if resp.clicked() {
            out.goto = Some(k);
        }
    }
}

fn crumb_ui(ui: &mut Ui, info: &BenchInfo, out: &mut BenchOut) {
    let t = theme::tokens(ui.ctx());
    match &info.rename {
        Some(name) => {
            let r = ui.menu_button(egui::RichText::new(&info.crumb).size(theme::TYPE_BODY), |ui| {
                ui.set_min_width(260.0);
                ui.label(theme::eyebrow("Name of this network", &t));
                let id = egui::Id::unique("bench_rename");
                let mut text = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| name.clone());
                let r = ui.add(egui::TextEdit::singleline(&mut text).desired_width(240.0));
                r.request_focus();
                let done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if done || widgets::button_small(ui, Kind::Secondary, None, "Rename", !text.trim().is_empty()).clicked() {
                    out.rename = Some(text.trim().to_string());
                    ui.data_mut(|d| d.remove::<String>(id));
                    ui.close();
                } else {
                    ui.data_mut(|d| d.insert_temp(id, text));
                }
            });
            r.response.on_hover_text("Rename this network. BioNet keeps it for you; there is nothing to save.");
        }
        None => {
            ui.add(egui::Label::new(egui::RichText::new(&info.crumb).size(theme::TYPE_BODY).color(t.text)).truncate()).on_hover_text(&info.crumb);
        }
    }
}

fn speed_menu(ui: &mut Ui, st: &mut TransportState, out: &mut BenchOut) {
    let label = speed_label(speed_from_slider(st.speed_slider));
    ui.menu_button(format!("Speed {label}"), |ui| speed_items(ui, st, out)).response.on_hover_text(crate::transport::SPEED_TIP);
}

fn speed_items(ui: &mut Ui, st: &mut TransportState, out: &mut BenchOut) {
    for (p, name) in [(SpeedPreset::Tenth, "Slow motion (1/10\u{d7})"), (SpeedPreset::One, "Real time (1\u{d7})"), (SpeedPreset::Ten, "Fast (10\u{d7})"), (SpeedPreset::Max, "As fast as possible")] {
        let on = (st.speed_slider - p.slider()).abs() < 1e-4;
        if ui.add(egui::Button::new(name).selected(on)).clicked() {
            st.speed_slider = p.slider();
            out.cmds.push(TransportCmd::SpeedChanged);
            ui.close();
        }
    }
}

fn icon_btn(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool) -> Response {
    widgets::icon_button_sized(ui, icon, tip, enabled, false, 32.0, 16.0)
}

fn run_ui(ui: &mut Ui, st: &TransportState, info: &BenchInfo, out: &mut BenchOut) {
    let ti = &info.transport;
    let running = st.running || ti.protocol.as_ref().is_some_and(|p| p.running);
    let (icon, label) = if running { (Icon::Pause, "Pause") } else { (Icon::Play, "Run") };
    let tip = if info.run_step && !running { RUN_STEP_TIP } else { RUN_TIP };
    if widgets::button(ui, Kind::Secondary, Some(icon), label, ti.enabled).on_hover_text(tip).on_disabled_hover_text(ti.disabled_tip).clicked() {
        out.run = true;
    }
    let step_tip = format!("Step forward {} ms (.)", f64::from(st.step_count) * ti.dt_ms);
    if icon_btn(ui, Icon::Step, &step_tip, ti.enabled).on_disabled_hover_text(ti.disabled_tip).clicked() {
        out.cmds.push(TransportCmd::Step);
    }
    // a run step's Run already starts at 0 ms; everywhere else a timed idea needs a way back to the start
    if !info.run_step && ti.t_ms > 0.0 {
        let (label, tip) = match ti.restart_ms {
            Some(ms) => (format!("Restart ({})", crate::testrun::seconds(ms)), test_run_tip(ms)),
            None => ("Restart".to_string(), RESTART_TIP.to_string()),
        };
        if widgets::button(ui, Kind::Ghost, None, &label, ti.enabled).on_hover_text(tip).on_disabled_hover_text(ti.disabled_tip).clicked() {
            out.restart = true;
        }
    }
}

fn more_menu(ui: &mut Ui, st: &mut TransportState, info: &BenchInfo, out: &mut BenchOut) {
    let r = ui.menu_button(egui::RichText::new("\u{22ef}").size(18.0), |ui| {
        ui.set_min_width(220.0);
        let mut picked = None;
        let mut item = |ui: &mut Ui, label: &str, enabled: bool, it: BarItem| {
            if ui.add_enabled(enabled, egui::Button::new(label)).clicked() {
                picked = Some(it);
                ui.close();
            }
        };
        if let Some(l) = info.lesson {
            item(ui, "Restart lesson", true, BarItem::RestartLesson);
            item(ui, "Exit lesson", true, BarItem::ExitLesson);
            if l.demo_running {
                item(ui, "Stop demo", true, BarItem::StopDemo);
            } else if l.demo {
                item(ui, "Watch a demo of this step", true, BarItem::WatchDemo);
            }
            if l.complete {
                item(ui, crate::lesson::complete::LABEL, true, BarItem::Complete);
            } else if l.answer {
                item(ui, "Show the answer", true, BarItem::ShowAnswer);
            }
            if l.deeper {
                item(ui, "Go deeper", true, BarItem::GoDeeper);
            }
            ui.separator();
        }
        if info.mode == BarMode::Minimal {
            if let Some(e) = &info.transport.edit {
                if ui.add_enabled(e.can_undo, egui::Button::new("Undo")).clicked() {
                    out.edits.push(EditCmd::Undo);
                    ui.close();
                }
                if ui.add_enabled(e.can_redo, egui::Button::new("Redo")).clicked() {
                    out.edits.push(EditCmd::Redo);
                    ui.close();
                }
            }
            ui.menu_button("Speed", |ui| speed_items(ui, st, out));
            let mut on = info.lab_tools;
            if ui.checkbox(&mut on, "Lab tools").changed() {
                out.lab_tools = Some(on);
                ui.close();
            }
            ui.separator();
        }
        item(ui, "Keyboard and mouse", true, BarItem::Help);
        item(ui, "Settings", true, BarItem::Settings);
        if picked.is_some() {
            out.item = picked;
        }
    });
    r.response.on_hover_text("More");
}

/// The bench bar. Returns what was pressed; the app applies it (`BioNetApp::apply_bench_bar`).
pub fn bench_bar_ui(ui: &mut Ui, st: &mut TransportState, info: &BenchInfo) -> BenchOut {
    let mut out = BenchOut::default();
    let mut left = BenchOut::default();
    let full = info.mode == BarMode::Full;
    let minimal = info.mode == BarMode::Minimal;
    ui.spacing_mut().item_spacing.x = theme::SP_M;
    egui::containers::Sides::new().shrink_left().height(BENCH_BAR_H - 12.0).show(
        ui,
        |ui| {
            if widgets::button(ui, Kind::Ghost, Some(Icon::Home), if minimal { "" } else { "Home" }, true).on_hover_text("Home: the path, your networks and examples").clicked() {
                left.home = true;
            }
            if minimal {
                return;
            }
            divider(ui);
            crumb_ui(ui, info, &mut left);
            if !info.dots.is_empty() {
                dots_ui(ui, &info.dots, &mut left);
            }
        },
        |ui| {
            more_menu(ui, st, info, &mut out);
            if !minimal {
                let mut on = info.lab_tools;
                if widgets::toggle(ui, &mut on, "Lab tools").on_hover_text("Lab tools: timed runs, sweeps, instruments, the run log, export and the full menus").changed() {
                    out.lab_tools = Some(on);
                }
                divider(ui);
            }
            let now = time_text(info.transport.t_ms);
            let time = info.transport.run_to_ms.map_or(now.clone(), |end| format!("{now} / {}", crate::testrun::seconds(end)));
            ui.label(theme::mono(time).size(theme::TYPE_SMALL)).on_hover_text("Simulated time");
            if info.transport.dirty && full {
                let text = if st.running { "Changed: press Restart to include it" } else { "Changed: restarts at 0 ms" };
                ui.label(theme::muted(text, &theme::tokens(ui.ctx()))).on_hover_text("The network changed since it was built. The next run starts again at 0 ms.");
            }
            if !minimal {
                speed_menu(ui, st, &mut out);
            }
            if let Some(p) = info.transport.protocol.as_ref().filter(|_| full) {
                let tip = format!("Timed run: {} ms with {} timed changes, from 0 ms at full speed (Lab tools > Setup).", p.duration_ms, p.timed_changes);
                if widgets::button(ui, Kind::Ghost, Some(Icon::FastForward), "Timed run", p.enabled && !p.running).on_hover_text(tip).clicked() {
                    out.run_protocol = true;
                }
            }
            run_ui(ui, st, info, &mut out);
            if !minimal {
                if let Some(e) = &info.transport.edit {
                    divider(ui);
                    if icon_btn(ui, Icon::Redo, &e.redo_tip, e.can_redo).clicked() {
                        out.edits.push(EditCmd::Redo);
                    }
                    if icon_btn(ui, Icon::Undo, &e.undo_tip, e.can_undo).clicked() {
                        out.edits.push(EditCmd::Undo);
                    }
                }
            }
        },
    );
    out.home = left.home;
    out.goto = left.goto;
    out.rename = left.rename;
    out
}

/// "412 ms", "1.25 s" past ten seconds.
pub fn time_text(t_ms: f64) -> String {
    if t_ms >= 10_000.0 {
        format!("{:.2} s", t_ms / 1000.0)
    } else {
        format!("{t_ms:.0} ms")
    }
}

/// The review scrubber of the Scope strip (paused with data): look back without changing the simulation.
pub fn review_scrubber(ui: &mut Ui, st: &mut TransportState, info: &TransportInfo) -> Vec<TransportCmd> {
    let mut cmds = Vec::new();
    ui.horizontal(|ui| {
        let t = theme::tokens(ui.ctx());
        ui.label(theme::muted("Rewind view", &t));
        ui.spacing_mut().slider_width = (ui.available_width() - 150.0).clamp(60.0, 2000.0);
        let mut step = st.scrub_target.or(st.inspected_step).unwrap_or(info.step).max(info.min_step);
        let r = ui.add(egui::Slider::new(&mut step, info.min_step..=info.max_step.max(info.min_step + 1)).show_value(false)).on_hover_text("Look at an earlier moment. Nothing is deleted and the simulation does not change.");
        if r.changed() {
            st.scrub_target = Some(step);
        }
        if r.drag_stopped() || (r.changed() && !r.dragged()) {
            cmds.push(TransportCmd::InspectAt(step));
            st.scrub_target = None;
        }
        let viewed = st.scrub_target.or(st.inspected_step).unwrap_or(info.step).max(info.min_step);
        ui.label(theme::mono(time_text(viewed as f64 * info.dt_ms)).size(theme::TYPE_SMALL));
        if info.min_step > 0 && viewed == info.min_step {
            ui.label(theme::muted("(the oldest BioNet still has)", &t)).on_hover_text("A long run keeps only its latest part. Restart runs a short test from 0 ms that you can look back over.");
        }
        if widgets::button_small(ui, Kind::Ghost, Some(Icon::Follow), "Now", st.inspected_step.is_some()).on_hover_text("Back to the newest moment").clicked() {
            st.follow = true;
            st.inspected_step = None;
        }
    });
    cmds
}

#[cfg(test)]
mod tests {
    #[test]
    fn time_reads_in_ms_then_seconds() {
        assert_eq!(super::time_text(0.0), "0 ms");
        assert_eq!(super::time_text(412.4), "412 ms");
        assert_eq!(super::time_text(12_500.0), "12.50 s");
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::headless::Headless;

    fn bar_button(h: &Headless, label: &str) -> egui::Pos2 {
        crate::shot::visible_texts(&h.last_shapes, h.screen)
            .into_iter()
            .find(|(text, rect)| text == label && rect.top() >= crate::theme::TOPBAR_MENU_H && rect.bottom() <= crate::theme::TOPBAR_MENU_H + super::BENCH_BAR_H)
            .unwrap_or_else(|| panic!("missing bench bar button {label}"))
            .1
            .center()
    }

    #[test]
    fn bar_run_and_pause_control_the_real_reference_worker() {
        use crate::engine::EngineClient;
        use bionet_proto::{Command, Event, PROTOCOL_VERSION};
        use std::cell::Cell;
        use std::rc::Rc;
        use std::time::{Duration, Instant};
        struct ObserveReady {
            inner: crate::refclient::ThreadedRefClient,
            count: Rc<Cell<usize>>,
        }
        impl EngineClient for ObserveReady {
            fn send(&mut self, cmd: Command) { self.inner.send(cmd); }
            fn try_recv(&mut self) -> Option<Event> {
                let event = self.inner.try_recv()?;
                if matches!(event, Event::Ready { .. }) { self.count.set(self.count.get() + 1); }
                Some(event)
            }
        }
        let ready_events = Rc::new(Cell::new(0));
        let mut h = Headless::with_engine(
            Box::new(ObserveReady { inner: crate::refclient::ThreadedRefClient::spawn(), count: ready_events.clone() }),
            crate::mock::ManualClock::new(),
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        while !h.app.status.can_command() {
            h.frames(1);
            assert!(Instant::now() < deadline, "engine handshake timed out");
        }
        h.app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        let pop = h.app.selection.single_pop().expect("neuron added");
        h.app.model.pops.get_mut(&pop).unwrap().size = 5000;
        h.app.transport.speed_slider = 1.0;
        for _ in 0..2 {
            h.frames(2);
            let before = h.app.history.latest_step.unwrap_or(0);
            let at = bar_button(&h, "Run");
            h.click(at);
            let deadline = Instant::now() + Duration::from_secs(10);
            while h.app.history.latest_step.unwrap_or(0) <= before {
                h.frames(1);
                assert!(Instant::now() < deadline, "simulation did not run or resume");
            }
            let at = bar_button(&h, "Pause");
            h.click(at);
            assert!(!h.app.transport.running);
            let before_barrier = ready_events.get();
            h.app.outbox.push(Command::Hello { protocol: PROTOCOL_VERSION });
            let deadline = Instant::now() + Duration::from_secs(2);
            while ready_events.get() == before_barrier {
                h.frames(1);
                assert!(Instant::now() < deadline, "bar Pause did not reach the worker");
            }
            let paused = h.app.history.latest_step;
            h.frames(20);
            assert_eq!(h.app.history.latest_step, paused, "simulation advanced after bar Pause");
            assert!(h.app.errors.is_empty(), "{:?}", h.app.errors);
        }
    }

    #[test]
    fn lab_tools_toggle_is_labelled_in_the_bar() {
        let mut h = Headless::new();
        h.frames(4);
        assert!(!h.app.lab_tools());
        let at = bar_button(&h, "Lab tools");
        h.click(at);
        h.frames(2);
        assert!(h.app.lab_tools(), "the toggle turns Lab tools on");
        let texts = crate::shot::collect_texts(&h.last_shapes);
        for want in ["Setup", "Sweep", "Log", "Simulation", "Tools"] {
            assert!(texts.iter().any(|t| t == want), "{want} with Lab tools on: {texts:?}");
        }
        let at = bar_button(&h, "Lab tools");
        h.click(at);
        h.frames(2);
        assert!(!h.app.lab_tools());
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t == "Sweep" || t == "Simulation"), "{texts:?}");
    }
}
