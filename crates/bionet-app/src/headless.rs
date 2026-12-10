//! Headless runner: drives the whole UI through `egui::Context::run_ui` with the mock engine. No window, no GPU.
use crate::app::BioNetApp;
use crate::engine::EngineStatus;
use crate::geom::grid_layout;
use crate::ids::PopId;
use crate::mock::{ManualClock, MockEngine};
use crate::refclient::RefClient;
use std::collections::HashMap;
use egui::{pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2, Rect};

pub struct Headless {
    pub ctx: egui::Context,
    pub app: BioNetApp,
    pub clock: ManualClock,
    pub time: f64,
    pub screen: Rect,
    pub frame_no: usize,
    /// Texture images mirrored from the texture deltas (keyed lookup only).
    pub textures: HashMap<egui::TextureId, egui::ColorImage>,
    pub last_shapes: Vec<egui::epaint::ClippedShape>,
    pub last_ppp: f32,
    pub last_repaint_delay: std::time::Duration,
    /// Viewport state given to egui each frame (tests set `maximized` / `fullscreen`).
    pub viewport_info: egui::ViewportInfo,
    /// Every viewport command the app sent, oldest first (tests clear it).
    pub commands: Vec<egui::ViewportCommand>,
    /// Cursor icon of the last frame.
    pub last_cursor: egui::CursorIcon,
}

/// Test engine: accepts commands, never answers.
pub struct SilentEngine;

impl crate::engine::EngineClient for SilentEngine {
    fn send(&mut self, _cmd: bionet_proto::Command) {}
    fn try_recv(&mut self) -> Option<bionet_proto::Event> {
        None
    }
    fn wants_hello(&self) -> bool {
        true
    }
}

impl Default for Headless {
    fn default() -> Self {
        Self::new()
    }
}

impl Headless {
    pub fn new() -> Self {
        let clock = ManualClock::new();
        let engine = Box::new(MockEngine::new(Box::new(clock.clone())));
        Self::with_engine(engine, clock)
    }

    /// Same, with the in-process BNSS-1 engine on the same manual clock.
    pub fn with_ref() -> Self {
        let clock = ManualClock::new();
        let engine = Box::new(RefClient::new(Box::new(clock.clone())));
        Self::with_engine(engine, clock)
    }

    pub fn with_engine(engine: Box<dyn crate::engine::EngineClient>, clock: ManualClock) -> Self {
        let ctx = egui::Context::default();
        let app = BioNetApp::new(engine, crate::library::load_catalog().0);
        Headless {
            ctx,
            app,
            clock,
            time: 0.0,
            screen: Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 1000.0)),
            frame_no: 0,
            textures: HashMap::new(),
            last_shapes: Vec::new(),
            last_ppp: 1.0,
            last_repaint_delay: std::time::Duration::MAX,
            viewport_info: egui::ViewportInfo::default(),
            commands: Vec::new(),
            last_cursor: egui::CursorIcon::Default,
        }
    }

    pub fn frame(&mut self, events: Vec<Event>) {
        self.time += 1.0 / 60.0;
        self.clock.advance(16.6667);
        self.frame_no += 1;
        let mut input = egui::RawInput { screen_rect: Some(self.screen), time: Some(self.time), events, ..Default::default() };
        input.viewports.insert(egui::ViewportId::ROOT, self.viewport_info.clone());
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui, None));
        // mirror the textures so the CPU rasterizer can sample them, then clear the deltas before the drop
        for (id, deltas) in out.textures_delta.set.iter() {
            for d in deltas.iter() {
                let egui::ImageData::Color(img) = &d.image;
                match d.pos {
                    None => {
                        self.textures.insert(*id, (**img).clone());
                    }
                    Some([x, y]) => {
                        if let Some(dst) = self.textures.get_mut(id) {
                            for row in 0..img.size[1] {
                                for col in 0..img.size[0] {
                                    let (dx, dy) = (x + col, y + row);
                                    if dx < dst.size[0] && dy < dst.size[1] {
                                        dst.pixels[dy * dst.size[0] + dx] = img.pixels[row * img.size[0] + col];
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for id in out.textures_delta.free.iter() {
            self.textures.remove(id);
        }
        self.last_shapes = std::mem::take(&mut out.shapes);
        self.last_ppp = out.pixels_per_point;
        self.last_repaint_delay = out.viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.repaint_delay).unwrap_or(std::time::Duration::MAX);
        if let Some(v) = out.viewport_output.get(&egui::ViewportId::ROOT) {
            self.commands.extend(v.commands.iter().cloned());
        }
        self.last_cursor = out.platform_output.cursor_icon;
        out.textures_delta.clear();
    }

    /// Primary button down at `p` (no release).
    pub fn press(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    }

    pub fn release(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    }

    pub fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    /// Run `min` frames, then frames until the app asks for no repaint within 500 ms, or `max` frames in total.
    pub fn settle(&mut self, min: usize, max: usize) {
        let mut n = 0;
        while n < max && (n < min || self.last_repaint_delay <= std::time::Duration::from_millis(500)) {
            self.frame(Vec::new());
            n += 1;
        }
    }

    pub fn hover(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
    }

    pub fn set_height(&mut self, hgt: f32) {
        self.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(self.screen.width(), hgt));
    }

    pub fn set_width(&mut self, w: f32) {
        self.screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(w, 1000.0));
    }

    /// Choose the theme; the app applies it on the next frame.
    pub fn themed(mut self, choice: crate::theme::ThemeChoice) -> Self {
        self.app.settings.theme = choice;
        self.app.apply_settings_pending = true;
        self
    }

    /// Headless with an engine that never answers (splash / engine-starting scenes).
    pub fn silent() -> Self {
        let clock = ManualClock::new();
        Self::with_engine(Box::new(SilentEngine), clock)
    }

    pub fn screen_of_world(&self, w: Pos2) -> Pos2 {
        self.app.view.w2s(self.app.canvas_rect.min, w)
    }

    pub fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        let btn = |pressed| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![btn(true)]);
        self.frame(vec![btn(false)]);
    }

    pub fn key(&mut self, k: Key) {
        let ev = |pressed| Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
        self.frame(vec![ev(true)]);
        self.frame(vec![ev(false)]);
    }

    /// Drag the right dock's resize edge (its left edge) by `delta` points, as a user does (negative = wider),
    /// release, move the pointer away, run 3 frames and return the dock's width.
    pub fn drag_dock_edge(&mut self, delta: f32) -> f32 {
        let d = self.app.dock_rect;
        let (y, x0) = (d.center().y, d.min.x);
        let x1 = x0 + delta;
        let mv = |x: f32| Event::PointerMoved(pos2(x, y));
        let btn = |x: f32, pressed: bool| Event::PointerButton { pos: pos2(x, y), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![mv(x0)]);
        self.frame(vec![btn(x0, true)]);
        for k in 1..=10 {
            self.frame(vec![mv(x0 + delta * k as f32 / 10.0)]);
        }
        self.frame(vec![btn(x1, false)]);
        self.frame(vec![mv(x1 - 300.0)]);
        self.frames(3);
        self.app.dock_rect.width()
    }

    /// Double-click the right dock's resize edge, move the pointer away and run 3 frames.
    pub fn double_click_dock_edge(&mut self) {
        let d = self.app.dock_rect;
        let p = pos2(d.min.x, d.center().y);
        let btn = |pressed| Event::PointerButton { pos: p, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![btn(true)]);
            self.frame(vec![btn(false)]);
        }
        self.frame(vec![Event::PointerMoved(pos2(p.x - 300.0, p.y))]);
        self.frames(3);
    }
}

/// Scripted session; prints one JSON line and returns the exit code.
pub fn run_cli(frames: usize) -> i32 {
    let mut h = Headless::new();
    h.frames(5);
    h.app.load_demo();
    h.frames(2);
    h.key(Key::Space);
    let e_pos = h.app.model.pops.get(&PopId(2)).map(|p| p.pos).unwrap_or(pos2(0.0, 0.0));
    while h.frame_no < frames {
        match h.frame_no {
            60 => {
                let c = h.app.canvas_rect.center();
                h.frame(vec![Event::PointerMoved(c), Event::Zoom(2.0)]);
            }
            120 => {
                let p = h.screen_of_world(grid_layout(e_pos, 1000).neuron_pos(0));
                h.click(p);
            }
            200 | 210 => h.key(Key::Space),
            _ => h.frame(Vec::new()),
        }
    }
    let app = &h.app;
    let status = if matches!(app.status, EngineStatus::Built { .. }) { "Built".to_string() } else { app.status.label() };
    let last_step = app.history.latest_step.unwrap_or(0);
    let spikes = app.history.spikes.len();
    let traces = app.history.traces.len();
    let errors = app.errors.len();
    println!(
        "{{\"frames\":{frames},\"ui_ms_p50\":{:.2},\"ui_ms_p95\":{:.2},\"ui_ms_max\":{:.2},\"last_step\":{last_step},\"spikes\":{spikes},\"traces\":{traces},\"errors\":{errors},\"status\":\"{status}\"}}",
        app.perf.ui_p50(),
        app.perf.ui_p95(),
        app.perf.ui_max()
    );
    if last_step == 0 || spikes == 0 || errors > 0 || status != "Built" {
        1
    } else {
        0
    }
}

/// Live session against a real engine (e.g. Julia): load the demo, wait for Built, press Run, keep running for
/// `seconds` of wall time, then print one JSON line (engine name, status, steps, spikes, every error) and exit.
pub fn run_live(engine: Box<dyn crate::engine::EngineClient>, seconds: f64) -> i32 {
    let mut h = Headless::with_engine(engine, ManualClock::new());
    let t0 = std::time::Instant::now();
    let tick = |h: &mut Headless| {
        h.frame(Vec::new());
        std::thread::sleep(std::time::Duration::from_millis(16));
    };
    h.frames(5);
    h.app.load_demo();
    while t0.elapsed().as_secs_f64() < 120.0 && h.app.engine_name.is_none() {
        tick(&mut h); // wait for the engine handshake
    }
    h.key(Key::Space); // Run (builds first)
    let t1 = std::time::Instant::now();
    while t1.elapsed().as_secs_f64() < seconds {
        tick(&mut h);
    }
    let app = &h.app;
    let status = if matches!(app.status, EngineStatus::Built { .. }) { "Built".to_string() } else { app.status.label() };
    let errs: Vec<String> = app.errors.iter().map(|e| format!("{e:?}").replace('"', "'")).collect();
    println!(
        "{{\"engine\":\"{}\",\"status\":\"{status}\",\"last_step\":{},\"spikes\":{},\"errors\":{:?}}}",
        app.engine_name.clone().unwrap_or_default(),
        app.history.latest_step.unwrap_or(0),
        app.history.spikes.len(),
        errs
    );
    if app.errors.is_empty() && app.history.latest_step.unwrap_or(0) > 0 { 0 } else { 1 }
}

/// Per-phase frame-time summary from [`bench`]: wall time of `run_ui` plus tessellation, in ms.
#[derive(Clone, Debug)]
pub struct BenchPhase {
    pub name: String,
    pub drawn_neurons: u32,
    pub mesh_vertices: u32,
    pub mean_ms: f32,
    pub p95_ms: f32,
    pub max_ms: f32,
    /// Frames whose output asked for an immediate repaint (`repaint_delay == 0`).
    pub busy_frames: usize,
    pub frames: usize,
}

impl Headless {
    /// One frame with wall timing that includes tessellation (what eframe pays per frame on the CPU).
    fn timed_frame(&mut self, events: Vec<Event>, samples: &mut Vec<f32>, busy: &mut usize) {
        let t0 = std::time::Instant::now();
        self.frame(events);
        let shapes = std::mem::take(&mut self.last_shapes);
        let prims = self.ctx.tessellate(shapes, self.last_ppp);
        std::hint::black_box(&prims);
        samples.push(t0.elapsed().as_secs_f32() * 1000.0);
        if self.last_repaint_delay.is_zero() {
            *busy += 1;
        }
    }
}

/// Frame-time benchmark on the example `slug`: idle, hover sweep, canvas pan, population drag, first stopped and
/// then with the mock engine running. `n` frames per phase.
pub fn bench(slug: &str, n: usize) -> Vec<BenchPhase> {
    let mut h = Headless::new();
    h.frames(5);
    let i = h.app.examples.iter().position(|e| e.slug == slug).unwrap_or(0);
    h.app.open_example(i);
    h.settle(10, 60);
    let mut out = Vec::new();
    for (running, zoomed) in [(false, false), (false, true), (true, false), (true, true)] {
        let pre = match (running, zoomed) {
            (false, false) => "",
            (false, true) => "zoom_",
            (true, false) => "run_",
            (true, true) => "run_zoom_",
        };
        h.app.pending_fit = true;
        h.frames(3);
        if zoomed {
            // close in on the first population so single neurons are drawn
            let e = h.app.model.pops.values().next().map(|p| p.pos).unwrap_or(pos2(0.0, 0.0));
            h.app.view = crate::geom::ViewTransform { offset: h.app.canvas_rect.size() / 2.0 - e.to_vec2() * 3.0, zoom: 3.0 };
            h.frames(3);
        }
        if running && !zoomed {
            h.key(Key::Space);
            // a probed neuron, as after clicking one: its voltage trace grows with the run
            let probed = h.app.model.pops.values().find(|p| h.app.catalog.first_probe_state(&p.component).is_some()).map(|p| p.id);
            if let Some(id) = probed {
                h.app.focus_neuron(crate::ids::NeuronRef { pop: id, index: 0 });
            }
            h.frames(60);
        }
        let rect = h.app.canvas_rect;
        let c = rect.center();
        let first = h.app.model.pops.values().next().map(|p| p.pos).unwrap_or(pos2(0.0, 0.0));
        let mut phase = |h: &mut Headless, name: &str, gen: &mut dyn FnMut(usize, &Headless) -> Vec<Event>| {
            let (mut s, mut busy) = (Vec::with_capacity(n), 0usize);
            for k in 0..n {
                let ev = gen(k, h);
                h.timed_frame(ev, &mut s, &mut busy);
            }
            let mean = s.iter().sum::<f32>() / s.len().max(1) as f32;
            out.push(BenchPhase {
                name: format!("{pre}{name}"),
                drawn_neurons: h.app.perf.drawn_neurons,
                mesh_vertices: h.app.perf.mesh_vertices,
                mean_ms: mean,
                p95_ms: crate::perf::percentile(&s, 0.95),
                max_ms: s.iter().copied().fold(0.0, f32::max),
                busy_frames: busy,
                frames: n,
            });
        };
        let sweep = |k: usize| {
            let t = (k as f32 * 0.07).sin();
            pos2(c.x + t * rect.width() * 0.4, c.y + (k as f32 * 0.05).cos() * rect.height() * 0.4)
        };
        phase(&mut h, "idle", &mut |_, _| Vec::new());
        phase(&mut h, "hover", &mut |k, _| vec![Event::PointerMoved(sweep(k))]);
        phase(&mut h, "pan", &mut |k, _| {
            let p = sweep(k);
            let btn = |pressed| Event::PointerButton { pos: p, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
            match k {
                0 => vec![Event::PointerMoved(p), btn(true)],
                k if k + 1 == n => vec![Event::PointerMoved(p), btn(false)],
                _ => vec![Event::PointerMoved(p)],
            }
        });
        phase(&mut h, "drag", &mut |k, h| {
            let start = h.screen_of_world(first);
            let p = start + vec2((k as f32 * 0.1).sin() * 60.0, (k as f32 * 0.13).cos() * 40.0);
            let btn = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            match k {
                0 => vec![Event::PointerMoved(start), btn(start, true)],
                k if k + 1 == n => vec![Event::PointerMoved(p), btn(p, false)],
                _ => vec![Event::PointerMoved(p)],
            }
        });
    }
    out
}

/// CLI wrapper around [`bench`]: prints one JSON line per phase.
pub fn run_bench(slug: &str, n: usize) -> i32 {
    for p in bench(slug, n) {
        println!(
            "{{\"phase\":\"{}\",\"neurons\":{},\"verts\":{},\"mean_ms\":{:.3},\"p95_ms\":{:.3},\"max_ms\":{:.3},\"busy_frames\":{},\"frames\":{}}}",
            p.name, p.drawn_neurons, p.mesh_vertices, p.mean_ms, p.p95_ms, p.max_ms, p.busy_frames, p.frames
        );
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::EngineStatus;
    use crate::geom::ViewTransform;
    use crate::ids::{NeuronRef, SelItem};
    use bionet_proto::Command;

    fn tag(c: &Command) -> &'static str {
        match c {
            Command::Hello { .. } => "hello",
            Command::LoadComponent(_) => "load",
            Command::Build(_) => "build",
            Command::Run { .. } => "run",
            Command::Pause => "pause",
            Command::Step { .. } => "step",
            Command::SetParam { .. } => "setparam",
            Command::Probe { .. } => "probe",
            Command::Checkpoint => "checkpoint",
            Command::Seek { .. } => "seek",
            Command::Shutdown => "shutdown",
        }
    }

    fn built_demo() -> Headless {
        let mut h = Headless::new();
        h.frames(5);
        h.app.load_demo();
        h.frames(2);
        h.key(Key::Space);
        h.frames(5);
        h
    }

    #[test]
    fn handshake_ready() {
        let mut h = Headless::new();
        h.frames(5);
        assert_eq!(h.app.status, EngineStatus::Ready);
        assert!(matches!(h.app.sent_log[0], Command::Hello { .. }));
    }

    #[test]
    fn demo_run_produces_frames() {
        let mut h = Headless::new();
        h.frames(5);
        h.app.load_demo();
        h.frames(2);
        h.key(Key::Space);
        h.frames(120);
        assert!(h.app.history.latest_step > Some(0));
        assert!(!h.app.history.spikes.is_empty());
        assert!(matches!(h.app.status, EngineStatus::Built { neurons: 1450, .. }), "{:?}", h.app.status);
        let tags: Vec<&str> = h.app.sent_log.iter().map(tag).filter(|t| *t != "hello").collect();
        assert_eq!(tags, vec!["load", "load", "load", "build", "run"]);
    }

    #[test]
    fn wheel_zoom_anchored() {
        let mut h = Headless::new();
        h.frames(3);
        let origin = h.app.canvas_rect.min;
        let c = h.app.canvas_rect.center() + vec2(300.0, 200.0); // away from the empty-canvas overlay
        let before = h.app.view.s2w(origin, c);
        h.frame(vec![Event::PointerMoved(c)]);
        h.frame(vec![Event::Zoom(2.0)]);
        assert!((h.app.view.zoom - 2.0).abs() < 1e-4, "zoom {}", h.app.view.zoom);
        let after = h.app.view.s2w(origin, c);
        assert!((after - before).length() < 1e-3);
    }

    #[test]
    fn click_selects_population() {
        let mut h = Headless::new();
        h.frames(5);
        h.app.load_demo();
        h.frames(3);
        h.app.dock_tab = crate::sidedock::DockTab::Docs;
        h.app.toggle_panel(crate::workspace::Panel::SidePanel);
        h.frames(3);
        h.app.view = ViewTransform { offset: h.app.canvas_rect.size() / 2.0, zoom: 0.4 };
        let e = h.app.model.pops[&PopId(2)].pos;
        let p = h.screen_of_world(e);
        h.click(p);
        let items: Vec<SelItem> = h.app.selection.items.iter().copied().collect();
        assert_eq!(items, vec![SelItem::Pop(PopId(2))]);
        assert_eq!(h.app.dock_tab, crate::sidedock::DockTab::Inspector);
        assert!(h.app.panel_visible(crate::workspace::Panel::SidePanel));
    }

    #[test]
    fn click_neuron_focuses_and_probes() {
        let mut h = built_demo();
        let e = h.app.model.pops[&PopId(2)].pos;
        h.app.view = ViewTransform { offset: h.app.canvas_rect.size() / 2.0 - e.to_vec2() * 2.0, zoom: 2.0 };
        h.frames(1);
        let p = h.screen_of_world(grid_layout(e, 1000).neuron_pos(0));
        h.click(p);
        assert_eq!(h.app.selection.focus, Some(NeuronRef { pop: PopId(2), index: 0 }));
        h.frames(3);
        assert!(h.app.sent_log.iter().any(|c| matches!(c, Command::Probe { pop, state, neurons } if pop == "p2" && state == "v" && neurons == &vec![0])));
        h.frames(20);
        let t = h.app.history.traces.get(&NeuronRef { pop: PopId(2), index: 0 }).expect("trace");
        assert!(!t.values.is_empty());
    }

    #[test]
    fn space_toggles() {
        let mut h = built_demo();
        assert!(h.app.transport.running);
        h.key(Key::Space);
        assert!(!h.app.transport.running);
        assert!(matches!(h.app.sent_log.back(), Some(Command::Pause)));
    }

    /// A loaded, stopped network must let the event loop sleep: no frame asks for an immediate repaint once the
    /// pointer rests (egui repaints on input by itself).
    #[test]
    fn idle_frames_do_not_spin() {
        let mut h = Headless::new();
        h.frames(5);
        let i = h.app.examples.iter().position(|e| e.slug == "book_ch03_song_balanced").expect("example");
        h.app.open_example(i);
        h.settle(10, 120);
        let c = h.app.canvas_rect.center();
        for k in 0..20 {
            h.hover(c + vec2(k as f32 * 7.0, 0.0));
        }
        h.settle(1, 120);
        for _ in 0..30 {
            h.frame(Vec::new());
            assert!(!h.app.transport.running);
            assert!(h.last_repaint_delay > std::time::Duration::from_millis(500), "idle frame asked for {:?}", h.last_repaint_delay);
        }
    }

    #[test]
    fn smoke_600() {
        assert_eq!(run_cli(600), 0);
    }
}
