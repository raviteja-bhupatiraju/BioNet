//! Headless screenshots: a CPU rasterizer of egui's tessellated meshes and a hand-written PNG encoder (feature `mock`).
use crate::headless::Headless;
use egui::epaint::{ClippedPrimitive, ClippedShape, Primitive};
use crate::ids::{NeuronRef, PopId, SelItem};
use crate::geom::ViewTransform;
use crate::splash::SplashState;
use crate::theme::ThemeChoice;
use egui::{pos2, ColorImage, Shape, TextureId};
use std::collections::HashMap;
use std::path::Path;

/// Premultiplied RGBA.
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

pub const SHOTS: [&str; 47] = [
    "empty", "lesson", "hud", "experiment", "problems", "docs", "concept", "celebration", "settings", "gallery", "save_prompt", "tidy", "high_contrast", "splash",
    "engine_starting", "canvas_close", "plots", "inspector", "toasts", "topbar_narrow", "lesson_picker", "ws_learn", "ws_lab", "ws_research", "ws_learn_1180",
    "ws_lab_1180", "ws_research_1180", "titlebar_1180", "titlebar_system", "engine_builtin", "lesson_why",
    "network_actions", "network_actions_narrow", "usability_review", "usability_rewind", "usability_restart",
    "bench_free", "bench_free_1180", "bench_free_900", "bench_lesson_1180",
    "bench_lesson_900", "bench_lab", "bench_lab_1180", "bench_end_card",
    "path_build", "path_free_build", "path_switch",
];

pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, slot) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *slot = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for b in data {
        c = table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFF_FFFF
}

pub fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for d in data {
        a = (a + *d as u32) % 65_521;
        b = (b + a) % 65_521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = ty.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

pub fn encode_png(img: &Image) -> Vec<u8> {
    let mut raw = Vec::with_capacity((img.w * 4 + 1) * img.h);
    for y in 0..img.h {
        raw.push(0);
        for x in 0..img.w {
            let [r, g, b, a] = img.px[y * img.w + x];
            let un = |c: u8| if a == 0 { 0 } else { (c as u32 * 255 / a as u32).min(255) as u8 };
            raw.extend_from_slice(&[un(r), un(g), un(b), a]);
        }
    }
    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65_535).peekable();
    if blocks.peek().is_none() {
        z.extend_from_slice(&[1, 0, 0, 0xFF, 0xFF]);
    }
    while let Some(b) = blocks.next() {
        let last = blocks.peek().is_none();
        z.push(last as u8);
        z.extend_from_slice(&(b.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(b.len() as u16)).to_le_bytes());
        z.extend_from_slice(b);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut out = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(img.w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(img.h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

/// Walk each shape recursively and collect the text of every text shape.
pub fn collect_texts(shapes: &[ClippedShape]) -> Vec<String> {
    fn walk(s: &Shape, out: &mut Vec<String>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            Shape::Text(t) => out.push(t.galley.text().to_string()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for c in shapes {
        walk(&c.shape, &mut out);
    }
    out
}

/// Texts drawn fully inside `screen` and inside their clip rect (what a learner can actually read), with their rects.
pub fn visible_texts(shapes: &[ClippedShape], screen: egui::Rect) -> Vec<(String, egui::Rect)> {
    fn walk(s: &Shape, clip: egui::Rect, screen: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, screen, out)),
            Shape::Text(t) => {
                let r = t.visual_bounding_rect();
                if r.is_positive() && screen.expand(1.0).contains_rect(r) && clip.expand(1.0).contains_rect(r) {
                    out.push((t.galley.text().to_string(), r));
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for c in shapes {
        walk(&c.shape, c.clip_rect, screen, &mut out);
    }
    out
}

/// Rasterize tessellated primitives onto an opaque black image of `w` x `h` pixels.
pub fn rasterize(prims: &[ClippedPrimitive], textures: &HashMap<TextureId, ColorImage>, ppp: f32, w: usize, h: usize) -> Image {
    let mut px = vec![[0u8, 0, 0, 255]; w * h];
    let white = ColorImage::new([1, 1], vec![egui::Color32::WHITE]);
    for prim in prims {
        let Primitive::Mesh(mesh) = &prim.primitive else { continue };
        let tex = textures.get(&mesh.texture_id).unwrap_or(&white);
        let (tw, th) = (tex.size[0].max(1), tex.size[1].max(1));
        let clip = prim.clip_rect;
        let (cx0, cy0) = ((clip.min.x * ppp).max(0.0), (clip.min.y * ppp).max(0.0));
        let (cx1, cy1) = ((clip.max.x * ppp).min(w as f32), (clip.max.y * ppp).min(h as f32));
        for tri in mesh.indices.as_chunks::<3>().0 {
            let v = [mesh.vertices[tri[0] as usize], mesh.vertices[tri[1] as usize], mesh.vertices[tri[2] as usize]];
            let p = [v[0].pos * ppp, v[1].pos * ppp, v[2].pos * ppp];
            let area = (p[1].x - p[0].x) * (p[2].y - p[0].y) - (p[1].y - p[0].y) * (p[2].x - p[0].x);
            if area == 0.0 || !area.is_finite() {
                continue;
            }
            let min_x = p.iter().map(|q| q.x).fold(f32::MAX, f32::min).max(cx0).floor().max(0.0) as usize;
            let max_x = p.iter().map(|q| q.x).fold(f32::MIN, f32::max).min(cx1).ceil().max(0.0) as usize;
            let min_y = p.iter().map(|q| q.y).fold(f32::MAX, f32::min).max(cy0).floor().max(0.0) as usize;
            let max_y = p.iter().map(|q| q.y).fold(f32::MIN, f32::max).min(cy1).ceil().max(0.0) as usize;
            let edge = |a: egui::Pos2, b: egui::Pos2, x: f32, y: f32| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
            for y in min_y..max_y.min(h) {
                for x in min_x..max_x.min(w) {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w0 = edge(p[1], p[2], fx, fy) / area;
                    let w1 = edge(p[2], p[0], fx, fy) / area;
                    let w2 = edge(p[0], p[1], fx, fy) / area;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let mut col = [0f32; 4];
                    for (k, c) in col.iter_mut().enumerate() {
                        let vc = |i: usize| v[i].color.to_array()[k] as f32;
                        *c = vc(0) * w0 + vc(1) * w1 + vc(2) * w2;
                    }
                    let u = v[0].uv.x * w0 + v[1].uv.x * w1 + v[2].uv.x * w2;
                    let vv = v[0].uv.y * w0 + v[1].uv.y * w1 + v[2].uv.y * w2;
                    let tx = ((u * tw as f32).floor().max(0.0) as usize).min(tw - 1);
                    let ty = ((vv * th as f32).floor().max(0.0) as usize).min(th - 1);
                    let t = tex.pixels[ty * tex.size[0] + tx].to_array();
                    let mut src = [0f32; 4];
                    for k in 0..4 {
                        src[k] = col[k] * t[k] as f32 / 255.0;
                    }
                    let inv = 1.0 - src[3] / 255.0;
                    let dst = &mut px[y * w + x];
                    for k in 0..4 {
                        dst[k] = (src[k] + dst[k] as f32 * inv).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    Image { w, h, px }
}

pub fn render(h: &Headless) -> Image {
    let prims = h.ctx.tessellate(h.last_shapes.clone(), h.last_ppp);
    let w = (h.screen.width() * h.last_ppp).round() as usize;
    let hh = (h.screen.height() * h.last_ppp).round() as usize;
    rasterize(&prims, &h.textures, h.last_ppp, w, hh)
}

pub fn build_scene(name: &str) -> Result<Headless, String> {
    build_scene_themed(name, ThemeChoice::Dark)
}

pub fn build_scene_themed(name: &str, theme: ThemeChoice) -> Result<Headless, String> {
    // "plots+large", "ws_lab+xl", ...: the scene at Plot text size Large / Extra large (backlog-1 P)
    if let Some((base, size)) = crate::settings::plot_text_scene(name) {
        let mut h = build_scene_themed(base, theme)?;
        h.app.settings.plot_text = size;
        h.app.apply_settings_pending = true;
        h.settle(10, 60);
        return Ok(h);
    }
    if name.starts_with("game_") {
        return crate::game::shots::build(name, theme);
    }
    if name.starts_with("comp_") {
        return crate::companion_shots::build(name, theme);
    }
    if name.starts_with("home_") {
        return crate::home::shots::build(name, theme);
    }
    if name.starts_with("fv_") {
        return crate::visual_shots::build(name, theme);
    }
    if name.starts_with("fs_") {
        return crate::see_shots::build(name, theme);
    }
    let ref_scene = matches!(name, "lesson" | "hud" | "experiment" | "celebration" | "lesson_picker" | "lesson_why") || name.starts_with("path_");
    let silent = matches!(name, "splash" | "engine_starting");
    let h = if ref_scene {
        Headless::with_ref()
    } else if silent {
        Headless::silent()
    } else {
        Headless::new()
    };
    let mut h = h.themed(theme);
    h.frames(5);
    match name {
        "empty" => {}
        "network_actions" | "network_actions_narrow" => {
            h.app.load_demo();
            if name.ends_with("_narrow") {
                h.screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(900.0, 600.0));
            }
            h.app.construction.open = true;
        }
        "usability_review" | "usability_rewind" | "usability_restart" => {
            h.app.workspace = crate::workspace::Workspace::Research;
            h.app.load_demo();
            h.app.focus_neuron(NeuronRef { pop: PopId(2), index: 0 });
            h.app.run_transport(crate::transport::TransportCmd::Run);
            h.frames(30);
            h.app.run_transport(crate::transport::TransportCmd::Pause);
            h.frames(3);
            let step = h.app.history.latest_step.unwrap_or(0) / 2;
            h.app.run_transport(crate::transport::TransportCmd::InspectAt(step));
            if name == "usability_rewind" {
                h.app.run_transport(crate::transport::TransportCmd::SeekTo(step));
            } else if name == "usability_restart" {
                h.app.run_transport(crate::transport::TransportCmd::Build);
            }
        }
        "lesson" => {
            h.app.start_lesson(0)?;
            h.app.lesson_next();
        }
        // engine lane: building inside path lessons (ghost link, free build, Excite | Inhibit switch)
        "path_build" | "path_free_build" | "path_switch" => {
            let (src, step) = match name {
                "path_build" => (include_str!("../../../tutorial/path/s2_connect/p2_1_message_across_the_gap/lesson.json"), 1),
                "path_free_build" => (include_str!("../../../tutorial/path/s2_connect/c2_domino_4/lesson.json"), 0),
                _ => (include_str!("../../../tutorial/path/s2_connect/p2_3_excite_or_inhibit/lesson.json"), 3),
            };
            let lesson = bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string())?;
            h.app.lessons.push(crate::lesson::LessonEntry { dir: name.into(), number: 1, lesson: Ok(lesson) });
            h.app.start_lesson(h.app.lessons.len() - 1)?;
            h.app.debug_mark_done_until(step);
            h.app.lesson_goto(step);
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
            h.frames(3);
        }
        "hud" => {
            h.app.start_lesson(1)?;
            h.app.debug_mark_done_until(11);
            h.app.lesson_goto(11);
        }
        "experiment" => {
            h.app.start_lesson(1)?;
            h.app.debug_mark_done_until(2);
            h.app.lesson_goto(2);
            h.app.transport.speed_slider = 1.0;
            h.frames(2);
            h.app.start_experiment(false);
            let mut n = 0;
            while h.app.lesson.as_ref().is_some_and(|r| r.capture.is_some()) {
                h.frames(1);
                n += 1;
                if n > 600 {
                    return Err("experiment did not finish".into());
                }
            }
            let ok = h.app.lesson.as_ref().and_then(|r| r.steps[2].report.as_ref()).is_some_and(|r| r.outcome == bionet_lesson::Outcome::Passed);
            if !ok {
                return Err("experiment step did not pass".into());
            }
        }
        "problems" => {
            h.app.set_lab_tools(true);
            h.app.load_demo();
            if let Some(j) = h.app.model.projs.get_mut(&crate::ids::ProjId(1)) {
                j.delay_ms = 0.04;
            }
        }
        "docs" => {
            h.set_height(1600.0);
            h.app.show_dock_tab(crate::sidedock::DockTab::Docs);
            h.app.docs_target = crate::docs_panel::DocsTarget::Component("bionet.lif".into());
        }
        "concept" => {
            h.app.show_dock_tab(crate::sidedock::DockTab::Docs);
            h.app.docs_target = crate::docs_panel::DocsTarget::Concept("spike");
        }
        "celebration" => {
            h.app.start_lesson(0)?;
            h.app.debug_mark_all_done();
            h.app.lesson_tick();
        }
        "settings" => h.app.show_settings = true,
        "titlebar_1180" => {
            h.set_width(1180.0);
            h.app.load_demo();
            h.app.doc.title = "Song learning in a balanced network, second attempt".into();
        }
        "titlebar_system" => {
            h.app.titlebar = crate::titlebar::TitlebarMode::System;
            h.app.load_demo();
        }
        "gallery" => h.app.show_gallery = true,
        "save_prompt" => {
            h.app.workspace = crate::workspace::Workspace::Research;
            h.app.load_demo();
            let m = h.app.model.clone();
            h.app.undo.record("x", None, &m);
            h.app.request(crate::filemenu::PendingAction::New);
        }
        "tidy" => {
            h.app.load_demo();
            h.app.tidy_now(false);
        }
        "high_contrast" => {
            h.app.settings.theme = ThemeChoice::HighContrast;
            h.app.settings.text_scale = 1.4;
            h.app.apply_settings_pending = true;
            h.app.load_demo();
        }
        "splash" => {
            h.app.splash = Some(SplashState::new(5));
            h.settle(10, 60);
            h.frames(120);
        }
        "engine_starting" => {
            h.app.splash = Some(SplashState::new(2));
            h.frames(200);
            let now = h.app.now_s;
            if let Some(s) = h.app.splash.as_mut() {
                s.dismiss(now);
            }
        }
        "canvas_close" => {
            h.app.load_demo();
            h.app.transport.speed_slider = 0.75;
            h.frames(2);
            h.app.run_transport(crate::transport::TransportCmd::Run);
            h.frames(40);
            h.app.run_transport(crate::transport::TransportCmd::Pause);
            h.frames(2);
            let e = h.app.model.pops.get(&PopId(2)).map(|p| p.pos).ok_or("no p2")?;
            h.app.inspect(SelItem::Pop(PopId(2)));
            h.app.view = ViewTransform { offset: h.app.canvas_rect.size() / 2.0 - e.to_vec2() * 3.0, zoom: 3.0 };
            h.frames(1);
            h.app.focus_neuron(NeuronRef { pop: PopId(2), index: 0 });
        }
        "plots" => {
            h.app.load_demo();
            h.app.focus_neuron(NeuronRef { pop: PopId(2), index: 0 });
            h.frames(2);
            h.app.run_transport(crate::transport::TransportCmd::Run);
            h.frames(120);
            h.app.run_transport(crate::transport::TransportCmd::Pause);
            h.frames(3);
            let c = h.app.canvas_rect;
            h.hover(pos2(c.max.x - 150.0, c.max.y + 100.0));
        }
        "inspector" => {
            h.app.load_demo();
            h.app.inspect(SelItem::Pop(PopId(2)));
            h.app.dock_tab = crate::sidedock::DockTab::Inspector;
        }
        "toasts" => {
            h.app.load_demo();
            h.app.toast("Saved demo.bionet.json");
            h.app.toast("Could not open: missing file");
            h.app.toast(crate::hostclient::FALLBACK_TEXT);
        }
        n if n.starts_with("bench_") => {
            let w = if n.ends_with("_1180") { 1180.0 } else if n.ends_with("_900") { 900.0 } else { 1440.0 };
            h.screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(w, 900.0));
            if n.starts_with("bench_lab") {
                h.app.set_lab_tools(true);
            }
            if n.starts_with("bench_lesson") || n == "bench_end_card" {
                h.app.start_lesson(0)?;
                h.app.lesson_next();
                if n == "bench_end_card" {
                    h.app.debug_mark_all_done();
                    h.app.lesson_tick();
                }
            } else {
                h.app.load_demo();
                h.app.inspect(SelItem::Pop(PopId(2)));
            }
        }
        "topbar_narrow" => {
            h.set_width(1024.0);
            h.app.load_demo();
            if let Some(p) = h.app.model.pops.get_mut(&PopId(2)) {
                p.size += 1;
            }
        }
        "engine_builtin" => {
            h.app.engine_name = Some("bionet-ref".into());
            h.app.fallback_reason = Some(crate::hostclient::TIMEOUT_TEXT.into());
            h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
            h.app.show_engine_info = true;
        }
        "lesson_picker" => h.app.go_home(),
        "lesson_why" => {
            // backlog 3: a wrong guess in the welcome lesson shows the line of the picked option
            crate::tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
            let i = h.app.lesson.as_ref().ok_or("t00_01_welcome did not start")?.lesson.steps.iter().position(|s| s.id == "predict_reading").ok_or("no predict_reading step")?;
            h.app.debug_mark_done_until(i);
            h.app.lesson_goto(i);
            h.app.apply_lesson_event(crate::lesson::LessonEvent::Choose(2));
            h.app.apply_lesson_event(crate::lesson::LessonEvent::LockGuess);
            h.app.dock_tab = crate::sidedock::DockTab::Lesson;
        }
        n if n.starts_with("ws_") => {
            use crate::workspace::Workspace;
            if n.ends_with("_1180") {
                h.screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1180.0, 800.0));
            }
            let ws = if n.starts_with("ws_learn") { Workspace::Learn } else if n.starts_with("ws_lab") { Workspace::Lab } else { Workspace::Research };
            if ws != Workspace::Learn {
                h.app.load_demo();
                h.app.inspect(SelItem::Pop(PopId(2)));
            }
            h.app.set_workspace(ws);
        }
        other => return Err(format!("unknown scene {other}")),
    }
    h.settle(10, 60);
    Ok(h)
}

pub fn expected_texts(name: &str) -> &'static [&'static str] {
    if let Some((base, _)) = crate::settings::plot_text_scene(name) {
        return expected_texts(base);
    }
    match name {
        n if n.starts_with("game_") => crate::game::shots::expected(n),
        n if n.starts_with("home_") => crate::home::shots::expected(n),
        "path_build" => &["YOUR CIRCUIT NEEDS", "Add the link from Sender to Listener", "Draw this link"],
        "path_free_build" => &["YOUR CIRCUIT NEEDS", "PARTS FOR THIS STEP", "Neuron", "Excite", "Run the experiment (1000 ms)"],
        "path_switch" => &["Excite", "Inhibit"],
        "empty" => &[crate::onboarding::EMPTY_TITLE, "Look at examples", "Load demo network", "Home", "Lab tools"],
        "lesson" => &["Meet BioNet: look, play, listen", "STEP 2 OF 7", "Look around", "Try these:", "Next", "Back"],
        "hud" => &["Need a hint?", "Cell a fires between 38 and 42 times a second (from 200 to 2000 ms)", "Your controls"],
        "experiment" => &["highest voltage is about -59.94 mV", "(from 0 to 20 ms): \u{2212}59.9 mV", "No spikes yet"],
        "problems" => &["Problems", "faster than one time step", "Set the delay to 0.1 ms", "Show me", "Learn why"],
        "docs" => &["What it does", "Myth:", "PART HELP"],
        "concept" => &["What is a spike?", "all-or-none"],
        "celebration" => &["LAB DONE", "Meet BioNet: look, play, listen", "You learned:", "Remember:", "QUICK CHECK", "1/3", "Next lesson", "Remix this"],
        "settings" => &["Settings", "Text size", "Reduce motion", "High contrast", "Theme", "Dark", "Light", "System", "standard window frame", "Reset all progress", "Advanced (compute device, code editor)"],
        "titlebar_1180" => &["File", "Help", "BioNet", "Lab tools"],
        "titlebar_system" => &["File", "Help", "Lab tools"],
        "gallery" => &["Examples"],
        "save_prompt" => &["before starting a new network?", "Don't save", "If you choose Don't save"],
        "tidy" | "high_contrast" => &["Home", "Lab tools"],
        "splash" => &["BioNet", "A simulator for learning how real neurons work.", "Starting the simulation engine", "The first start can take up to a minute", "while the full engine loads", "Did you know?"],
        "engine_starting" => &[crate::onboarding::EMPTY_TITLE, "Run turns on"],
        "canvas_close" => &["E"],
        "plots" => &[" ms", "firing line", "mV"],
        "inspector" => &["DETAILS", "WHAT MATTERS", "Push"],
        "toasts" => &["Saved demo.bionet.json", "Could not open", "built-in engine"],
        "engine_builtin" => &["Built-in engine", "work exactly as in the full engine", "is using its built-in engine", "Details", "Close"],
        "topbar_narrow" => &["Run", "Lab tools"],
        "lesson_picker" => &["Textbook track", "COURSE", "UNIT 0", "Open the bench"],
        "lesson_why" => &["Not quite. There are no videos here."],
        "ws_learn" | "ws_learn_1180" => &["File", "Home", "Run", "Lab tools"],
        "ws_lab" | "ws_lab_1180" => &["File", "DETAILS", "Name", "Lab tools"],
        "ws_research" | "ws_research_1180" => &["File", "Simulation", "Setup", "Sweep", "Log", "Problems"],
        "bench_free" | "bench_free_1180" => &["Home", "Run", "DETAILS"],
        "bench_free_900" => &["Run", "Parts", "DETAILS"],
        "bench_lesson_1180" => &["STEP 2 OF 7", "Look around", "Next"],
        // a narrow window opens the folded guide on each new step (D16)
        "bench_lesson_900" => &["STEP 2 OF 7", "Hide", "Run"],
        "bench_lab" => &["Details", "Setup", "Timed run", "Simulation"],
        "bench_lab_1180" => &["Details", "Setup", "Simulation"],
        "bench_end_card" => &["LAB DONE", "Next lesson", "Remix this"],
        _ => &[],
    }
}

/// Screen-space rects of the example cards (shapes of type Rect with size CARD_W x CARD_H, +-1 px).
pub fn card_rects(h: &Headless) -> Vec<egui::Rect> {
    fn walk(s: &Shape, out: &mut Vec<egui::Rect>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            Shape::Rect(r) => {
                let sz = r.rect.size();
                if (sz.x - crate::examples::CARD_W).abs() <= 1.0 && (sz.y - crate::examples::CARD_H).abs() <= 1.0 {
                    out.push(r.rect);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for c in &h.last_shapes {
        walk(&c.shape, &mut out);
    }
    out
}

fn differs_enough(img: &Image) -> bool {
    let first = img.px[0];
    img.px.iter().filter(|p| **p != first).count() * 100 >= img.px.len()
}

/// Write `<name>.png` for each shot into `out_dir`; prints one line per shot; returns the process exit code.
pub fn run_shots(names: &[String], out_dir: &Path) -> i32 {
    run_shots_themed(names, out_dir, "dark", false)
}

/// `theme`: dark | light | both. With `both` the PNGs go to `<out_dir>/dark/` and `<out_dir>/light/`.
pub fn run_shots_themed(names: &[String], out_dir: &Path, theme: &str, contact: bool) -> i32 {
    let list: Vec<String> = if names.iter().any(|n| n == "all") { SHOTS.iter().map(|s| s.to_string()).collect() } else { names.to_vec() };
    let list: Vec<String> = list.into_iter().flat_map(|n| if n == "game_all" { crate::game::shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "home_all" { crate::home::shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "fv_all" { crate::visual_shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "fs_all" { crate::see_shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "comp_all" { crate::companion_shots::SCENES.iter().map(|s| s.to_string()).collect() } else if n == "instr_all" { crate::instruments::shots::SCENES.iter().map(|s| s.to_string()).collect() } else { vec![n] }).collect();
    let runs: Vec<(&str, bool)> = match theme {
        "both" => vec![("dark", false), ("light", true)],
        "light" => vec![("light", true)],
        _ => vec![("dark", false)],
    };
    let mut failed = 0;
    for (tname, light) in runs {
        let dir = if theme == "dark" { out_dir.to_path_buf() } else { out_dir.join(tname) };
        let _ = std::fs::create_dir_all(&dir);
        let mut imgs = Vec::new();
        for name in &list {
            match shot_one_themed(name, &dir.join(format!("{name}.png")), light) {
                Ok(img) => {
                    println!("ok {tname} {name}");
                    imgs.push(img);
                }
                Err(e) => {
                    failed += 1;
                    println!("FAILED {tname} {name}: {e}");
                }
            }
        }
        if contact && !imgs.is_empty() {
            let small: Vec<Image> = imgs.iter().map(|i| fit_tile(i, 400, 250)).collect();
            let sheet = contact_sheet(&small, 4, 8);
            if let Err(e) = std::fs::write(out_dir.join(format!("contact-{tname}.png")), encode_png(&sheet)) {
                failed += 1;
                println!("FAILED contact sheet {tname}: {e}");
            }
        }
    }
    i32::from(failed > 0)
}

/// Box-filter downscale by an integer factor.
pub fn downscale(img: &Image, k: usize) -> Image {
    let (w, h) = (img.w / k, img.h / k);
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0u32; 4];
            for dy in 0..k {
                for dx in 0..k {
                    let p = img.px[(y * k + dy) * img.w + x * k + dx];
                    for c in 0..4 {
                        acc[c] += p[c] as u32;
                    }
                }
            }
            let n = (k * k) as u32;
            px.push([(acc[0] / n) as u8, (acc[1] / n) as u8, (acc[2] / n) as u8, (acc[3] / n) as u8]);
        }
    }
    Image { w, h, px }
}

/// Nearest-neighbour resample to exactly `w` x `h` (used for contact-sheet tiles of odd-sized scenes).
pub fn fit_tile(img: &Image, w: usize, h: usize) -> Image {
    if img.w == w * 4 && img.h == h * 4 {
        return downscale(img, 4);
    }
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            px.push(img.px[(y * img.h / h).min(img.h - 1) * img.w + (x * img.w / w).min(img.w - 1)]);
        }
    }
    Image { w, h, px }
}

/// Tiles in a grid with `cols` columns and `gap` px between them on a black background.
pub fn contact_sheet(imgs: &[Image], cols: usize, gap: usize) -> Image {
    let cols = cols.max(1);
    let tw = imgs.iter().map(|i| i.w).max().unwrap_or(0);
    let th = imgs.iter().map(|i| i.h).max().unwrap_or(0);
    let rows = imgs.len().div_ceil(cols);
    let w = cols * tw + (cols.saturating_sub(1)) * gap;
    let h = rows * th + rows.saturating_sub(1) * gap;
    let mut px = vec![[0u8, 0, 0, 255]; w * h];
    for (i, img) in imgs.iter().enumerate() {
        let (ox, oy) = ((i % cols) * (tw + gap), (i / cols) * (th + gap));
        for y in 0..img.h {
            for x in 0..img.w {
                px[(oy + y) * w + ox + x] = img.px[y * img.w + x];
            }
        }
    }
    Image { w, h, px }
}

/// Build one scene, check its texts and write it to `file`.
pub fn shot_one(name: &str, file: &Path) -> Result<(), String> {
    shot_one_themed(name, file, false).map(|_| ())
}

pub fn shot_one_themed(name: &str, file: &Path, light: bool) -> Result<Image, String> {
    if name.starts_with("instr_") {
        let (texts, img) = crate::instruments::shots::render_scene(name, if light { ThemeChoice::Light } else { ThemeChoice::Dark })?;
        for want in crate::instruments::shots::expected_texts(name) {
            if !texts.iter().any(|t| t.contains(want)) {
                return Err(format!("missing text {want:?}"));
            }
        }
        std::fs::write(file, encode_png(&img)).map_err(|e| e.to_string())?;
        return Ok(img);
    }
    let h = build_scene_themed(name, if light { ThemeChoice::Light } else { ThemeChoice::Dark })?;
    let texts = collect_texts(&h.last_shapes);
    for want in expected_texts(name) {
        if !texts.iter().any(|t| t.contains(want)) {
            return Err(format!("missing text {want:?}"));
        }
    }
    let img = render(&h);
    if !differs_enough(&img) {
        return Err("image is blank".into());
    }
    std::fs::write(file, encode_png(&img)).map_err(|e| e.to_string())?;
    Ok(img)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    use egui::{pos2, Color32, Rect};

    #[test]
    fn properties_primary_fields_fit_and_render_in_both_themes() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.omo/evidence/ide-review/shots");
        std::fs::create_dir_all(&dir).unwrap();
        for (theme, name) in [(ThemeChoice::Dark, "dark"), (ThemeChoice::Light, "light")] {
            for width in [900.0, 1600.0] {
                for link in [false, true] {
                    let mut h = Headless::new().themed(theme);
                    h.set_width(width);
                    h.set_height(if width < 1000.0 { 600.0 } else { 1000.0 });
                    h.frames(5);
                    h.app.load_demo();
                    h.app.problems_open = false;
                    h.app.inspect(if link { SelItem::Proj(crate::ids::ProjId(1)) } else { SelItem::Pop(PopId(2)) });
                    h.frames(8);
                    let image = render(&h);
                    std::fs::write(dir.join(format!("{name}-{width}-{}.png", if link { "connection" } else { "group" })), encode_png(&image)).unwrap();
                    let texts = visible_texts(&h.last_shapes, h.screen);
                    let required: &[&str] = if link { &["Excite", "Inhibit", "Strength", "nS"] } else { &["Name", "WHAT MATTERS", "Push", "How many", "pA"] };
                    for label in required {
                        assert!(texts.iter().any(|(text, rect)| text.trim() == *label && h.app.dock_rect.contains(rect.center())), "{name}/{width}/{link}: {label:?} must be visible in Properties: {:?}", texts.iter().filter(|(_, rect)| h.app.dock_rect.contains(rect.center())).collect::<Vec<_>>());
                    }
                }
            }
        }
    }

    fn run_all(theme: ThemeChoice, dir_name: &str) {
        let dir = std::env::temp_dir().join("bionet-ui-shots").join(dir_name);
        let _ = std::fs::create_dir_all(&dir);
        for name in SHOTS {
            let h = build_scene_themed(name, theme).unwrap_or_else(|e| panic!("{name}: {e}"));
            let texts = collect_texts(&h.last_shapes);
            for want in expected_texts(name) {
                assert!(texts.iter().any(|t| t.contains(want)), "{name}: missing {want:?}; texts: {texts:?}");
            }
            let img = render(&h);
            assert!(differs_enough(&img), "{name} is blank");
            std::fs::write(dir.join(format!("{name}.png")), encode_png(&img)).unwrap();
        }
    }

    /// D4: a free-build step keeps the shelf under the guide card, and its parts go onto the bench.
    #[test]
    fn build_steps_keep_the_shelf_under_the_guide() {
        let mut h = build_scene("path_free_build").unwrap();
        let before = h.app.model.pops.len();
        let tile = visible_texts(&h.last_shapes, h.screen)
            .into_iter()
            .filter(|(t, r)| t == "Neuron" && h.app.guide_rect.contains(r.center()))
            .last()
            .expect("the Neuron tile in the guide column")
            .1
            .center();
        h.click(tile);
        h.frames(3);
        assert_eq!(h.app.model.pops.len(), before + 1, "a click adds the part: {:?}", h.app.toasts);
    }

    #[test]
    fn all_scenes() {
        run_all(ThemeChoice::Dark, "dark");
    }

    #[test]
    fn all_scenes_light() {
        run_all(ThemeChoice::Light, "light");
    }

    fn px_at(img: &Image, x: usize, y: usize) -> [u8; 4] {
        img.px[y * img.w + x]
    }

    fn rgb(c: egui::Color32) -> [u8; 4] {
        [c.r(), c.g(), c.b(), 255]
    }

    fn share(img: &Image, c: egui::Color32) -> f64 {
        img.px.iter().filter(|p| **p == rgb(c)).count() as f64 / img.px.len() as f64
    }

    #[test]
    fn theme_pixels_present() {
        use crate::theme::{Bench, Tokens};
        for (theme, tk) in [(ThemeChoice::Dark, Tokens::DARK), (ThemeChoice::Light, Tokens::LIGHT)] {
            for name in ["empty", "problems", "inspector", "plots", "lesson"] {
                let h = build_scene_themed(name, theme).unwrap();
                let img = render(&h);
                let a = share(&img, Bench::of(crate::theme::resolve(theme, None)).canvas_bg);
                let b = share(&img, tk.bg_base);
                assert!(a >= 0.02, "{name} {theme:?}: canvas_bg share {a}");
                assert!(b >= 0.02, "{name} {theme:?}: bg_base share {b}");
            }
        }
        let img = render(&build_scene_themed("high_contrast", ThemeChoice::Dark).unwrap());
        assert!(share(&img, egui::Color32::BLACK) >= 0.02);
        assert_eq!(share(&img, Tokens::DARK.bg_base), 0.0);
    }

    #[test]
    fn opaque_rect_exact() {
        let quad = |r: Rect, c: Color32| {
            let mut mesh = Mesh::default();
            for (x, y) in [(r.min.x, r.min.y), (r.max.x, r.min.y), (r.max.x, r.max.y), (r.min.x, r.max.y)] {
                mesh.vertices.push(Vertex { pos: pos2(x, y), uv: WHITE_UV, color: c });
            }
            mesh.indices = vec![0, 1, 2, 0, 2, 3];
            ClippedPrimitive { clip_rect: Rect::from_min_max(pos2(0.0, 0.0), pos2(32.0, 32.0)), primitive: Primitive::Mesh(mesh) }
        };
        let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(32.0, 32.0));
        let small = Rect::from_min_max(pos2(10.0, 10.0), pos2(20.0, 20.0));
        let prims = [quad(full, Color32::from_rgb(255, 0, 0)), quad(small, Color32::from_rgb(0x1A, 0x20, 0x2C))];
        let img = rasterize(&prims, &HashMap::new(), 1.0, 32, 32);
        assert_eq!(img.px[15 * 32 + 15], [0x1A, 0x20, 0x2C, 255]);
    }

    #[test]
    fn gallery_is_opaque_modal() {
        use crate::theme::Tokens;
        for (theme, tk) in [(ThemeChoice::Dark, Tokens::DARK), (ThemeChoice::Light, Tokens::LIGHT)] {
            let g = render(&build_scene_themed("gallery", theme).unwrap());
            let e = render(&build_scene_themed("empty", theme).unwrap());
            let x = (g.w as f32 / 2.0 - (crate::examples::GALLERY_W + 40.0) / 2.0) as usize + 10;
            let y0 = (0..g.h).find(|y| px_at(&g, x, *y) == rgb(tk.bg_raised)).expect("modal top");
            assert!(y0 < g.h / 2, "{theme:?}: modal top {y0}");
            assert_eq!(px_at(&g, x, y0 + 40), rgb(tk.bg_raised), "{theme:?}");
            let lum = |p: [u8; 4]| p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11;
            assert!(lum(px_at(&g, 10, 500)) <= lum(px_at(&e, 10, 500)) * 0.7, "{theme:?}: backdrop not dimming");
        }
    }

    #[test]
    fn gallery_cards_layout() {
        let h = build_scene("gallery").unwrap();
        if h.app.examples.is_empty() {
            println!("no examples embedded");
            return;
        }
        let tags: Vec<String> = h.app.examples.iter().flat_map(|e| e.meta.tags.clone()).collect();
        let cards = card_rects(&h);
        assert!(!cards.is_empty(), "no card rects found");
        fn walk(s: &Shape, out: &mut Vec<(String, egui::Pos2, egui::Vec2)>) {
            match s {
                Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
                Shape::Text(t) => out.push((t.galley.text().to_string(), t.pos, t.galley.size())),
                _ => {}
            }
        }
        let mut texts = Vec::new();
        for c in &h.last_shapes {
            walk(&c.shape, &mut texts);
        }
        for (t, _, sz) in &texts {
            if tags.contains(t) {
                assert!(sz.y <= 1.5 * 12.0, "tag {t:?} wraps: height {}", sz.y);
            }
        }
        let opens: Vec<_> = texts.iter().filter(|(t, _, _)| t == "Open").collect();
        assert!(!opens.is_empty());
        for (_, pos, sz) in opens {
            let c = *pos + *sz / 2.0;
            let card = cards.iter().find(|r| r.contains(c)).expect("Open outside any card");
            assert!(c.x > card.center().x && c.y > card.center().y, "Open not in the bottom-right quadrant");
        }
    }

    fn topbar_scene(w: f32) -> Headless {
        let mut h = Headless::new().themed(ThemeChoice::Dark);
        h.frames(5);
        h.set_width(w);
        h.app.load_demo();
        if let Some(p) = h.app.model.pops.get_mut(&PopId(2)) {
            p.size += 1;
        }
        h.settle(10, 60);
        h
    }

    /// The user drags the right dock wider or narrower; running the simulation must keep that width.
    #[test]
    fn dock_keeps_dragged_width_while_running() {
        use crate::sidedock::DockTab;
        let mut report = Vec::new();
        for (scene, tab) in [("demo", DockTab::Inspector), ("demo", DockTab::Docs), ("lesson", DockTab::Reference), ("lesson", DockTab::Run)] {
            for delta in [-160.0f32, 90.0] {
                let mut h = Headless::new().themed(ThemeChoice::Dark);
                h.frames(5);
                h.app.set_lab_tools(true);
                h.set_width(1600.0);
                if scene == "demo" {
                    h.app.load_demo();
                    h.app.inspect(SelItem::Pop(PopId(2)));
                } else {
                    crate::tutorial::debug_open_lesson(&mut h.app, "t01_01_computing_element");
                }
                h.app.dock_tab = tab;
                h.settle(10, 60);
                let d = h.app.dock_rect;
                assert!(d.width() > 100.0, "{scene}/{tab:?}: no dock {d:?}");
                let w0 = h.drag_dock_edge(delta);
                assert!((w0 - d.width()).abs() > 20.0, "{scene}/{tab:?}/{delta}: drag did not resize the dock: {} -> {w0}", d.width());
                h.app.transport.running = true;
                let mut ws = Vec::new();
                for _ in 0..12 {
                    h.frames(10);
                    ws.push(h.app.dock_rect.width());
                }
                report.push(format!("{scene}/{tab:?}/{delta}: {} -> {w0} -> {ws:?}", d.width()));
                assert!(ws.iter().all(|w| (w - w0).abs() < 0.5), "dock width changed while running:\n{}", report.join("\n"));
                assert!((h.app.settings.dock_width.unwrap_or(0.0) - w0).abs() < 1.0, "{scene}/{tab:?}/{delta}: saved {:?} vs shown {w0}", h.app.settings.dock_width);
            }
        }
    }

    /// The menu row starts with the seven standard menus, File first; the custom bar then shows the title block,
    /// the system bar has no logo text.
    #[test]
    fn file_menu_is_first() {
        use crate::titlebar::TitlebarMode;
        for mode in [TitlebarMode::Custom, TitlebarMode::System] {
            for w in [1600.0, 1000.0, 900.0] {
                let mut h = Headless::new().themed(ThemeChoice::Dark);
                h.app.titlebar = mode;
                h.frames(5);
                h.set_width(w);
                h.app.load_demo();
                h.settle(6, 40);
                let mut row: Vec<(String, egui::Rect)> = visible_texts(&h.last_shapes, h.screen).into_iter().filter(|(_, r)| r.max.y < crate::theme::TOPBAR_MENU_H).collect();
                row.sort_by(|a, b| a.1.min.x.total_cmp(&b.1.min.x));
                let names: Vec<&str> = row.iter().map(|(t, _)| t.as_str()).collect();
                assert_eq!(&names[..4], &["File", "Edit", "View", "Help"], "{mode:?} width {w}: {names:?}");
                match mode {
                    TitlebarMode::System => assert!(!names.contains(&"BioNet"), "width {w}: logo text in the system-bar menu row: {names:?}"),
                    TitlebarMode::Custom if w >= 1600.0 => {
                        assert_eq!(names[4], "BioNet", "width {w}: {names:?}");
                        assert!(names[5].starts_with("My network"), "width {w}: an unnamed network is My network: {names:?}");
                    }
                    TitlebarMode::Custom => {
                        if let Some(i) = names.iter().position(|n| *n == "BioNet") {
                            assert_eq!(i, 4, "width {w}: {names:?}");
                        }
                    }
                }
                for ws in ["Learn", "Sandbox", "Analyze"] {
                    assert!(!names.contains(&ws), "{mode:?} width {w}: switcher segment {ws} still shown: {names:?}");
                }
                for (t, r) in &row {
                    assert!(r.max.x <= w + 0.5, "{mode:?} width {w}: {t:?} outside the window: {r:?}");
                }
                for i in 0..row.len() {
                    for j in i + 1..row.len() {
                        assert!(!row[i].1.shrink(0.5).intersects(row[j].1.shrink(0.5)), "{mode:?} width {w}: {:?} overlaps {:?}", row[i], row[j]);
                    }
                }
            }
        }
    }

    #[test]
    fn topbar_fits() {
        fn walk(s: &Shape, out: &mut Vec<(String, egui::Rect)>) {
            match s {
                Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
                Shape::Text(t) => out.push((t.galley.text().to_string(), t.visual_bounding_rect())),
                _ => {}
            }
        }
        for w in [1600.0, 1280.0, 1024.0, 900.0] {
         for workspace in [crate::workspace::Workspace::Lab, crate::workspace::Workspace::Research] {
          {
            let mut h = topbar_scene(w);
            h.app.set_workspace(workspace);
            h.frames(3);
            let mut texts = Vec::new();
            for c in &h.last_shapes {
                walk(&c.shape, &mut texts);
            }
            let limit = crate::theme::TOPBAR_MENU_H + crate::ribbon::BENCH_BAR_H + 4.0;
            let bar: Vec<_> = texts.into_iter().filter(|(_, r)| r.max.y < limit && r.min.y >= 0.0 && !r.is_negative()).collect();
            assert!(bar.len() > 5, "width {w}: only {} texts", bar.len());
            let dump: Vec<String> = bar.iter().map(|(t, r)| format!("{t:?} {:.0},{:.0}-{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y)).collect();
            for (t, r) in &bar {
                assert!(r.min.x >= -0.5 && r.max.x <= w + 0.5, "width {w}: {t:?} outside {r:?}\n{}", dump.join("\n"));
            }
            for i in 0..bar.len() {
                for j in i + 1..bar.len() {
                    assert!(!bar[i].1.shrink(0.5).intersects(bar[j].1.shrink(0.5)), "{workspace:?} width {w}: {:?} {:?} overlaps {:?} {:?}", bar[i].0, bar[i].1, bar[j].0, bar[j].1);
                }
            }
          }
         }
        }
    }

    #[test]
    fn idle_requests_no_repaint() {
        use std::time::Duration;
        let mut h = Headless::new();
        h.frames(5);
        h.app.load_demo();
        h.frames(120);
        assert!(h.last_repaint_delay > Duration::from_secs(1), "idle delay {:?}", h.last_repaint_delay);
        h.app.toast("Saved x");
        h.frames(2);
        assert!(h.last_repaint_delay <= Duration::from_secs_f64(5.0), "toast delay {:?}", h.last_repaint_delay);
        h.time += 6.0;
        h.frames(10);
        assert!(h.last_repaint_delay > Duration::from_secs(1), "after toast {:?}", h.last_repaint_delay);
    }

    #[test]
    fn running_requests_repaint() {
        let mut h = Headless::new();
        h.frames(5);
        h.app.load_demo();
        h.frames(2);
        h.app.run_transport(crate::transport::TransportCmd::Run);
        h.frames(3);
        assert_eq!(h.last_repaint_delay, std::time::Duration::ZERO);
    }

    #[test]
    fn reduce_motion_no_anim() {
        let mut h = Headless::new();
        h.app.settings.reduce_motion = true;
        h.app.apply_settings_pending = true;
        h.frames(2);
        h.app.toast("Saved x");
        h.frames(2);
        assert!(!h.app.anim_until.active(h.app.now_s + 0.01), "{:?}", h.app.anim_until);
    }

    #[test]
    fn panel_sizes_stable() {
        for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
            for name in ["plots", "empty"] {
                let mut h = build_scene_themed(name, theme).unwrap();
                let c0 = h.app.canvas_rect;
                h.frames(60);
                let c1 = h.app.canvas_rect;
                assert!((c0.min - c1.min).abs().max_elem() < 0.5 && (c0.max - c1.max).abs().max_elem() < 0.5, "{name} {theme:?}: {c0:?} -> {c1:?}");
            }
        }
    }

    #[test]
    fn contact_sheet_size() {
        let imgs: Vec<Image> = (0..21).map(|_| Image { w: 400, h: 250, px: vec![[0, 0, 0, 255]; 400 * 250] }).collect();
        let sheet = contact_sheet(&imgs, 4, 8);
        assert_eq!((sheet.w, sheet.h), (4 * 400 + 3 * 8, 6 * 250 + 5 * 8));
        let big = Image { w: 1600, h: 1000, px: vec![[1, 2, 3, 255]; 1600 * 1000] };
        let d = downscale(&big, 4);
        assert_eq!((d.w, d.h), (400, 250));
    }

    #[test]
    fn crc_vectors() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn png_layout() {
        let img = Image { w: 2, h: 1, px: vec![[255, 0, 0, 255], [0, 0, 255, 255]] };
        let p = encode_png(&img);
        assert_eq!(&p[..8], &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(&p[16..24], &[0, 0, 0, 2, 0, 0, 0, 1]);
        assert_eq!(&p[p.len() - 12..], &[0, 0, 0, 0, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82]);
    }

    #[test]
    fn raster_triangle() {
        let mut mesh = Mesh::default();
        for (x, y) in [(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)] {
            mesh.vertices.push(Vertex { pos: pos2(x, y), uv: WHITE_UV, color: Color32::from_rgb(255, 0, 0) });
        }
        mesh.indices = vec![0, 1, 2];
        let prim = ClippedPrimitive { clip_rect: Rect::from_min_max(pos2(0.0, 0.0), pos2(16.0, 16.0)), primitive: Primitive::Mesh(mesh) };
        let img = rasterize(&[prim], &HashMap::new(), 1.0, 16, 16);
        assert_eq!(img.px[2 * 16 + 2], [255, 0, 0, 255]);
        assert_eq!(img.px[12 * 16 + 12], [0, 0, 0, 255]);
    }
}
