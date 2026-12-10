//! WP-C acceptance tests: seed, Run to end, protocol playback, sweep, experiment log, status bar.
use super::protocol::{step_at, ProtoRow};
use super::ResearchAction;
use crate::app::BioNetApp;
use crate::headless::Headless;
use crate::mock::ManualClock;
use crate::refclient::RefClient;
use crate::storage::Paths;
use crate::transport::TransportCmd;
use bionet_proto::{Command, Event};
use std::cell::RefCell;
use std::rc::Rc;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bionet-wpc-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("docs")).unwrap();
    d
}

/// RefClient that records every command it gets.
struct Rec {
    inner: RefClient,
    log: Rc<RefCell<Vec<Command>>>,
}
impl crate::engine::EngineClient for Rec {
    fn send(&mut self, cmd: Command) {
        self.log.borrow_mut().push(cmd.clone());
        self.inner.send(cmd);
    }
    fn try_recv(&mut self) -> Option<Event> {
        self.inner.try_recv()
    }
}

fn recorded() -> (Headless, Rc<RefCell<Vec<Command>>>) {
    let clock = ManualClock::new();
    let log = Rc::new(RefCell::new(Vec::new()));
    let rec = Rec { inner: RefClient::new(Box::new(clock.clone())), log: log.clone() };
    let mut h = Headless::with_engine(Box::new(rec), clock);
    h.frames(3);
    (h, log)
}

fn built_demo(h: &mut Headless) {
    h.app.load_demo();
    h.app.run_transport(TransportCmd::Build);
    h.frames(3);
    assert!(h.app.status.is_built(), "{:?}", h.app.status);
}

fn act(h: &mut Headless, a: ResearchAction) {
    h.app.research.pending.push(a);
    h.frame(Vec::new());
}

#[test]
fn seed_edit_needs_rebuild_and_survives_save_load() {
    let (mut h, _) = recorded();
    built_demo(&mut h);
    assert!(!h.app.needs_build());
    act(&mut h, ResearchAction::SetSeed(4242));
    assert_eq!(h.app.model.seed, 4242);
    assert!(h.app.needs_build(), "a new seed must force a rebuild");
    assert!(h.app.dirty());
    act(&mut h, ResearchAction::SetDt(0.05));
    act(&mut h, ResearchAction::SetDuration(250.0));
    let d = tmp("seed");
    h.app.paths = Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
    assert!(h.app.save_as("Seed test"));
    let path = h.app.doc.path.clone().unwrap();
    h.app.new_network();
    assert_ne!(h.app.model.seed, 4242);
    h.app.open_path(&path);
    assert_eq!(h.app.model.seed, 4242);
    assert_eq!(h.app.model.dt_ms, 0.05);
    assert_eq!(h.app.doc.extras.protocol.duration_ms, 250.0);
}

/// Steps after the last Build, and (position, value) of each SetParam among them.
fn steps_after_build(log: &[Command]) -> (u64, Vec<(u64, f64)>) {
    let start = log.iter().rposition(|c| matches!(c, Command::Build(_))).expect("a build");
    let mut pos = 0;
    let mut sets = Vec::new();
    for c in &log[start..] {
        match c {
            Command::Step { steps } => pos += *steps as u64,
            Command::SetParam { value, .. } => sets.push((pos, *value)),
            _ => {}
        }
    }
    (pos, sets)
}

fn run_until_done(h: &mut Headless) {
    for _ in 0..400 {
        if h.app.research.playback.is_none() {
            break;
        }
        h.frame(Vec::new());
    }
    assert!(h.app.research.playback.is_none(), "Run to end did not finish");
    h.frames(2);
}

#[test]
fn run_to_end_sends_exact_steps() {
    let (mut h, log) = recorded();
    built_demo(&mut h);
    act(&mut h, ResearchAction::SetDuration(123.4));
    h.app.run_to_end();
    run_until_done(&mut h);
    let want = step_at(123.4, h.app.model.dt_ms);
    let (total, sets) = steps_after_build(&log.borrow());
    assert_eq!(total, want);
    assert!(sets.is_empty());
    assert_eq!(h.app.history.latest_step, Some(want));
}

#[test]
fn protocol_playback_sets_params_at_step_at() {
    let (mut h, log) = recorded();
    built_demo(&mut h);
    let e = h.app.model.pops.values().find(|p| p.name == "Excitatory (E)").map(|p| p.id).unwrap();
    let node = format!("@{}", e.engine_id());
    let rows = vec![
        ProtoRow { at_ms: 30.04, node: node.clone(), name: "i_e".into(), value: 400.0 },
        ProtoRow { at_ms: 0.0, node: node.clone(), name: "i_e".into(), value: 100.0 },
        ProtoRow { at_ms: 150.0, node, name: "i_e".into(), value: 0.0 },
    ];
    act(&mut h, ResearchAction::SetDuration(200.0));
    act(&mut h, ResearchAction::SetProtocol(rows));
    // the population got a document id, and the table is sorted by time
    let doc_id = h.app.model.pops[&e].doc_id.clone().expect("doc id allocated");
    let steps = &h.app.doc.extras.protocol.steps;
    assert_eq!(steps.iter().map(|s| s.at_ms).collect::<Vec<_>>(), vec![0.0, 30.04, 150.0]);
    assert!(steps.iter().all(|s| matches!(&s.action, bionet_doc::ProtocolAction::SetParam { node, .. } if *node == doc_id)));
    act(&mut h, ResearchAction::RunToEnd);
    run_until_done(&mut h);
    let dt = h.app.model.dt_ms;
    let (total, sets) = steps_after_build(&log.borrow());
    assert_eq!(total, step_at(200.0, dt));
    assert_eq!(sets, vec![(0, 100.0), (step_at(30.04, dt), 400.0), (step_at(150.0, dt), 0.0)]);
    assert!(!h.app.errors.iter().any(|(c, _)| c == "param_rejected"), "{:?}", h.app.errors);
}

#[test]
fn one_log_entry_per_run_and_sidecar_round_trip() {
    let (mut h, _) = recorded();
    let d = tmp("log");
    h.app.paths = Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
    built_demo(&mut h);
    act(&mut h, ResearchAction::SetSeed(7));
    h.app.run_transport(TransportCmd::Run);
    h.frames(20);
    h.app.run_transport(TransportCmd::Pause);
    h.frames(2);
    assert_eq!(h.app.research.log.entries.len(), 1);
    let e = &h.app.research.log.entries[0];
    assert_eq!(e.kind, "run");
    assert_eq!(e.seed, Some(7));
    assert!(e.changes.iter().any(|c| c == "Change seed"), "{:?}", e.changes);
    assert!(e.to_ms.unwrap() > e.from_ms.unwrap());
    assert_eq!(e.rates_hz.len(), 3);
    let line = super::log::entry_detail_line(e).expect("a detail line");
    assert!(line.contains("Built-in engine") && line.contains("time step "), "{line}");
    act(&mut h, ResearchAction::SetDuration(50.0));
    h.app.run_to_end();
    assert!(matches!(h.app.transport.replacement, Some(crate::transport::RecordingReplacement::Protocol)));
    assert_eq!(h.app.research.log.entries.len(), 1);
    h.app.transport.replacement = None;
    h.app.transport.replacement_approved = true;
    h.app.run_to_end();
    h.app.transport.replacement_approved = false;
    run_until_done(&mut h);
    assert_eq!(h.app.research.log.entries.len(), 2);
    assert_eq!(h.app.research.log.entries[1].kind, "run_to_end");
    assert_eq!(h.app.research.log.entries[1].to_ms, Some(50.0));
    act(&mut h, ResearchAction::AddNote("  baseline looks fine ".into()));
    assert_eq!(h.app.research.log.entries.len(), 3);
    // saving writes the in-memory log next to the document; it reads back equal
    assert!(h.app.save_as("Log test"));
    h.frame(Vec::new());
    let side = super::log::sidecar_path(h.app.doc.path.as_ref().unwrap());
    assert!(side.to_string_lossy().ends_with("log_test.bionet-log.jsonl"), "{side:?}");
    let back = super::log::read_log(&side);
    assert_eq!(back, h.app.research.log.entries);
    assert_eq!(back[2].text, "baseline looks fine");
    // reopening the document loads its log
    let path = h.app.doc.path.clone().unwrap();
    h.app.new_network();
    h.frame(Vec::new());
    assert!(h.app.research.log.entries.is_empty());
    h.app.open_path(&path);
    h.frame(Vec::new());
    assert_eq!(h.app.research.log.entries, back);
}

#[test]
fn sweep_on_practice_engine_gives_n_points_and_a_spec() {
    let cat = crate::catalog::Catalog::builtin();
    let mut app = BioNetApp::new(Box::new(RefClient::new(Box::new(ManualClock::new()))), cat);
    let id = app.model.add_pop(&app.catalog, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
    app.model.pops.get_mut(&id).unwrap().name = "cell".into();
    app.sweep_form_defaults();
    assert_eq!((app.research.sweep.pop.as_str(), app.research.sweep.param.as_str()), ("cell", "i_e"));
    let f = &mut app.research.sweep;
    (f.from, f.to, f.n, f.duration_ms, f.window_from_ms) = (300.0, 700.0, 5, 300.0, 50.0);
    app.start_sweep();
    assert_eq!(app.research.sweep.error, None);
    assert_eq!(app.research.sweep.result_label.0, "cell.i_e (pA)");
    let job = app.research.sweep.job.take().expect("a job");
    assert_eq!(job.backend, "built-in engine");
    let data = job.wait();
    app.research.sweep.set_result(data);
    let pts = &app.research.sweep.points;
    assert_eq!(pts.len(), 5);
    assert_eq!(pts.iter().map(|p| p.0).collect::<Vec<_>>(), vec![300.0, 400.0, 500.0, 600.0, 700.0]);
    assert!(pts.windows(2).all(|w| w[1].1.unwrap() >= w[0].1.unwrap()), "rate grows with the current: {pts:?}");
    assert!(pts[4].1.unwrap() > 0.0);
    let csv = app.research.sweep.csv();
    assert!(csv.starts_with("cell.i_e,rate_hz,error\n300,"), "{csv}");
    assert_eq!(csv.lines().count(), 6);
    let text = app.sweep_spec_text().unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["format"], "bionet-sweep/1");
    assert_eq!(v["axes"][0]["values"].as_array().unwrap().len(), 5);
    #[cfg(feature = "julia")]
    {
        let spec: bionet_host::SweepSpec = serde_json::from_str(&text).expect("a SweepSpec");
        spec.input.validate().unwrap();
        assert_eq!(bionet_host::sweep::expand(&spec).unwrap().len(), 5);
    }
}

#[test]
fn status_bar_shows_built_numbers() {
    let mut h = Headless::with_ref();
    h.frames(3);
    built_demo(&mut h);
    let b = h.app.last_built.expect("Built numbers kept");
    assert_eq!(b.neurons, 1450);
    let info = h.app.status_info();
    assert!(info.engine.starts_with("Built-in engine"), "{}", info.engine);
    let ctx = egui::Context::default();
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 40.0))), ..Default::default() };
    let app = &h.app;
    let mut out = ctx.run_ui(input, |ui| app.status_bar_ui(ui));
    let texts = crate::shot::collect_texts(&out.shapes);
    out.textures_delta.clear();
    let want = format!("1,450 neurons \u{b7} {} synapses", super::status::fmt_count(b.synapses));
    assert!(texts.iter().any(|t| t.starts_with(&want)), "{texts:?}");
    assert!(texts.iter().any(|t| t == "seed 1" || t.starts_with("seed ")), "{texts:?}");
    assert!(texts.iter().any(|t| t.starts_with("time step ")), "{texts:?}");
    assert!(texts.iter().any(|t| t == "CPU (built-in engine)"), "{texts:?}");
    // the full-window app shows the bar in the Research workspace
    h.app.workspace = crate::workspace::Workspace::Research;
    h.frames(2);
    let all = crate::shot::collect_texts(&h.last_shapes);
    assert!(all.iter().any(|t| t.contains("neurons")), "status bar missing in Research: {all:?}");
}

#[test]
fn tools_add_instrument_opens_a_panel() {
    let mut h = Headless::with_ref();
    h.frames(2);
    h.app.load_demo();
    let n = h.app.instruments.panels.len();
    for (kind, _) in crate::instruments::add_menu_entries().iter().filter(|(k, _)| *k == "rate" || *k == "histogram") {
        h.app.add_instrument(kind);
    }
    assert_eq!(h.app.instruments.panels.len(), n + 2);
    h.frame(Vec::new());
}

#[test]
fn transport_pause_stops_run_to_end() {
    let (mut h, _) = recorded();
    built_demo(&mut h);
    act(&mut h, ResearchAction::SetDuration(100_000.0));
    h.app.run_to_end();
    h.frames(2);
    assert!(h.app.research.playback.is_some());
    h.app.run_transport(TransportCmd::Toggle);
    assert!(h.app.research.playback.is_none());
    h.frames(3);
    assert_eq!(h.app.research.log.entries.len(), 1);
}

#[test]
fn research_tab_is_called_setup_and_all_tab_labels_fit() {
    let mut h = Headless::new();
    h.frames(3);
    h.app.workspace = crate::workspace::Workspace::Research;
    h.frames(3);
    let texts = crate::shot::collect_texts(&h.last_shapes);
    for tab in ["Details", "Setup", "Sweep", "Log", "Part help"] {
        assert!(texts.iter().any(|t| t == tab), "{tab} tab label not shown: {texts:?}");
    }
}

#[test]
fn sweep_failed_points_listed() {
    let cat = crate::catalog::Catalog::builtin();
    let mut app = BioNetApp::new(Box::new(RefClient::new(Box::new(ManualClock::new()))), cat);
    let id = app.model.add_pop(&app.catalog, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
    app.model.pops.get_mut(&id).unwrap().name = "cell".into();
    app.sweep_form_defaults();
    let f = &mut app.research.sweep;
    (f.from, f.to, f.n, f.duration_ms, f.window_from_ms) = (4000.0, 6000.0, 3, 50.0, 10.0);
    app.start_sweep();
    let job = app.research.sweep.job.take().expect("a job");
    app.research.sweep.set_result(job.wait());
    let rows = app.research.sweep.rows.clone();
    assert_eq!(rows.iter().map(|r| r.x).collect::<Vec<_>>(), vec![4000.0, 5000.0, 6000.0]);
    assert!(rows[2].y.is_none());
    assert!(rows[2].note.starts_with("failed: i_e = 6000 is outside the allowed range"), "{:?}", rows[2].note);
    assert!(!rows[2].note.contains('{') && !rows[2].note.contains("ParamOutOfRange"));
    assert_eq!(app.research.sweep.summary().as_deref(), Some("2 of 3 points worked. The Note column says why the others did not."));
    // the Sweep tab shows the failed row and the summary
    app.research_tick();
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx, crate::theme::ThemeChoice::Dark, 1.0, true);
    let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(600.0, 3000.0))), ..Default::default() };
    let st = &mut app.research;
    let mut out = ctx.run_ui(input, |ui| super::tab_ui(ui, st, crate::sidedock::DockTab::Sweep));
    let texts = crate::shot::collect_texts(&out.shapes);
    out.textures_delta.clear();
    assert!(texts.iter().any(|t| t.starts_with("failed: ")), "{texts:?}");
    assert!(texts.iter().any(|t| t.contains("2 of 3 points worked")), "{texts:?}");
    // Open as instrument puts the same result into an f-I tab
    app.research.pending.push(ResearchAction::OpenSweepInstrument);
    app.research_tick();
    let p = app.instruments.panels.last().expect("an instrument tab");
    assert_eq!(p.spec.kind(), "sweep_curve");
    assert!(p.sweep.is_some());
}

#[test]
fn sweep_exports_use_the_export_window_and_ask_before_overwrite() {
    use crate::export::ExportKind;
    let d = tmp("sweep-export");
    let mut h = Headless::with_ref();
    h.app.paths = Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
    h.frames(3);
    h.app.load_demo();
    h.frames(2);
    {
        let f = &mut h.app.research.sweep;
        f.result_label = ("E.i_e (pA)".into(), crate::instruments::spec::SweepMeasure::Rate);
        f.result_pop = "E".into();
        f.set_result(crate::instruments::SweepData { param: "E.i_e (pA)".into(), points: vec![], errors: vec![(100.0, "boom".into())] });
    }
    act(&mut h, ResearchAction::ExportSweepCsv);
    let w = h.app.export_ui.window.clone().expect("Export CSV opens the export window");
    assert_eq!(w.kind, ExportKind::SweepCsv);
    assert_eq!(std::path::PathBuf::from(&w.path_text), h.app.default_export_path(ExportKind::SweepCsv));
    let path = std::path::PathBuf::from(&w.path_text);
    h.app.export_to(ExportKind::SweepCsv, &path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "E.i_e,rate_hz,error\n100,,\"boom\"\n");
    // the second export finds the file and asks before replacing it, like every File > Export
    h.app.export_ui.window = None;
    act(&mut h, ResearchAction::ExportSweepCsv);
    h.frames(2);
    let vis = crate::shot::visible_texts(&h.last_shapes, h.screen);
    let (_, r) = vis.iter().find(|(t, _)| t == "Export").cloned().unwrap_or_else(|| panic!("no Export button: {vis:?}"));
    h.click(r.center());
    h.frames(1);
    let w = h.app.export_ui.window.clone().expect("still open");
    assert!(w.confirm_overwrite && w.done.is_none(), "{w:?}");
    let all = crate::shot::collect_texts(&h.last_shapes);
    assert!(all.iter().any(|t| t == "This file already exists. Replace it?"), "{all:?}");
    // the spec export goes through the same window and the same command
    h.app.export_ui.window = None;
    act(&mut h, ResearchAction::ExportSweepSpec);
    let w = h.app.export_ui.window.clone().expect("Export for the command-line tool opens the window");
    assert_eq!(w.kind, ExportKind::SweepSpec);
    let p = std::path::PathBuf::from(&w.path_text);
    let e = h.app.export_bytes(ExportKind::SweepSpec, &p);
    assert_eq!(e.command, Some(crate::export::sweep_command(&p, h.app.research.sweep.jobs)));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn add_instrument_without_fit_explains() {
    let mut h = Headless::with_ref();
    h.frames(2);
    h.app.load_demo();
    let n = h.app.instruments.panels.len();
    h.app.add_instrument("phase");
    assert_eq!(h.app.instruments.panels.len(), n, "no phase plane on an all-LIF network");
    let t = &h.app.toasts.back().expect("a toast").0;
    assert!(t.starts_with("Phase plane: ") && t.contains("two or more changing values"), "{t}");
    h.app.add_instrument("rate");
    assert_eq!(h.app.instruments.panels.len(), n + 1);
    h.frame(Vec::new());
    assert!(h.app.research.view.sweep_on_practice, "the demo sweeps on the practice engine");
}
