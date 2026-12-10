//! Headless instrument scenes (feature `mock`): each instrument rendered alone into a 1200 x 700 frame with the CPU
//! rasterizer of `shot.rs`, plus one whole-app scene with an instrument tab. No window, no GPU.
use super::data::{InstrumentData, PopModel, SweepData};
use super::overlay::{locate_repo_root, RefStore};
use super::spec::*;
use super::{Env, InstrumentPanel};
use crate::shot::{collect_texts, encode_png, rasterize, Image};
use crate::theme::ThemeChoice;
use egui::{pos2, vec2, Rect};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

pub const SCENES: [&str; 13] = [
    "instr_phase_fhn",
    "instr_phase_izh",
    "instr_bifurcation",
    "instr_fi",
    "instr_isi",
    "instr_rate",
    "instr_space_time",
    "instr_profile",
    "instr_weights",
    "instr_difference",
    "instr_gating",
    "instr_overlay",
    "instr_app",
];

pub fn expected_texts(name: &str) -> &'static [&'static str] {
    if let Some((base, _)) = crate::settings::plot_text_scene(name) {
        return expected_texts(base);
    }
    match name {
        "instr_phase_fhn" => &["Phase plane", "paths spiral away from it (unstable spiral)", "x1 stops changing", "path (trajectory)", "cross: where a path starts", "hollow dot: unstable point"],
        "instr_phase_izh" => &["Phase plane", "no fixed point in view", "v (mV)", "reset (jump after a spike)"],
        "instr_bifurcation" => &["Bifurcation", "Hopf point (where rest and rhythm switch) at I"],
        "instr_fi" => &["f-I curve", "closed form", "cell measured", "first firing at 200 pA", "highest rate 135.14 Hz", "1 / mean gap between spikes (Hz)"],
        "instr_isi" => &["ISI histogram", "CV = ", "0 = clock-like", "time between spikes (ms)"],
        "instr_rate" => &["Group firing rate", "Hz per neuron", "spikes per neuron per second"],
        "instr_space_time" => &["Space-time", "400 neurons", " mV"],
        "instr_profile" => &["Voltage along the cable", "t = 5.0 ms", "v (mV)"],
        "instr_weights" => &["Weights", "ended strong", "each line = one synapse"],
        "instr_difference" => &["A - B", "largest gap", "mV"],
        "instr_gating" => &["Gating curves", "m open (steady)", "h open (steady)", "n open (steady)", "fraction open (0 to 1)"],
        "instr_overlay" => &["Traces", "textbook", "v (mV)"],
        "instr_app" => &["Scope", "Phase plane", "across", "up"],
        _ => &[],
    }
}

/// Deterministic uniform numbers in [0, 1) (SplitMix64).
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }
    pub fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Two action potentials entering a 4 mm axon of `n` compartments from both ends at 0.4 mm/ms and annihilating in the
/// middle (shape of Fig. 5.16; synthetic until L-cable lands).
pub fn colliding_aps(n: u32, dt: f64, t_end: f64) -> InstrumentData {
    let mut d = InstrumentData::new(dt);
    let steps = (t_end / dt).round() as usize;
    let len = 4.0;
    for c in 0..n {
        let x = len * c as f64 / (n - 1) as f64;
        let mut t = Vec::with_capacity(steps);
        let mut y = Vec::with_capacity(steps);
        for k in 1..=steps {
            let tt = k as f64 * dt;
            let mut v: f64 = -65.0;
            for dist in [x, len - x] {
                // each wave only travels to the middle (x = 2 mm), where it meets the other and both die
                if dist <= 2.0 + 1e-9 {
                    let lag = tt - 0.5 - dist / 0.4;
                    if lag > 0.0 {
                        // alpha-shaped AP (peak +40 mV at lag 0.4 ms) followed by a small after-hyperpolarisation
                        let ap = 105.0 * (lag / 0.4) * (1.0 - lag / 0.4).exp() - 8.0 * (1.0 - (-lag / 1.5).exp()) * (-lag / 4.0).exp();
                        v = v.max(-65.0 + ap);
                    }
                }
            }
            t.push(tt);
            y.push(v);
        }
        d.add_trace("axon", "v", c, t, y);
    }
    d
}

/// Data and specs of one standalone scene.
pub struct SceneSpec {
    pub spec: Instrument,
    pub data: InstrumentData,
    pub models: BTreeMap<String, PopModel>,
    pub sweep: Option<SweepData>,
    pub refs: RefStore,
}

fn catalog() -> crate::catalog::Catalog {
    crate::library::load_catalog().0
}

fn refs() -> RefStore {
    let mut r = RefStore::new(locate_repo_root());
    for p in ["book/reference/out/fig7_3.csv", "book/reference/out/fig4_11.csv"] {
        r.load(p);
    }
    r
}

fn model(id: &str) -> PopModel {
    PopModel::new(catalog().get(id).unwrap_or_else(|| panic!("component {id}")).clone())
}

pub fn scene_spec(name: &str) -> Result<SceneSpec, String> {
    let mut s = SceneSpec { spec: Instrument::Raster { title: None, pops: vec![] }, data: InstrumentData::new(0.1), models: BTreeMap::new(), sweep: None, refs: refs() };
    match name {
        "instr_phase_fhn" => {
            s.models.insert("osc".into(), model("book.fhn").with("I", -0.4));
            let ov = Overlay { csv: "book/reference/out/fig7_3.csv".into(), x_col: "x1_ic1".into(), y_col: "x2_ic1".into(), label: "textbook".into(), figure: Some("7.3".into()), at: None };
            s.spec = Instrument::Phase {
                title: None,
                x: TraceRef::pop("osc", "x1", 0),
                y: TraceRef::pop("osc", "x2", 0),
                nullclines: true,
                vector_field: true,
                fixed_points: true,
                overlays: vec![ov],
                x_range: Some([-2.5, 2.5]),
                y_range: Some([-1.5, 2.0]),
                seeds: vec![],
                hybrid: true,
            };
        }
        "instr_phase_izh" => {
            s.models.insert("rs".into(), model("book.izhikevich2007").with("i_e", 70.0));
            s.spec = Instrument::default_for("phase", "rs", &["v".into(), "u".into()], None).ok_or("phase")?;
        }
        "instr_bifurcation" => {
            s.models.insert("osc".into(), model("book.fhn"));
            s.spec = Instrument::Bifurcation { title: None, pop: "osc".into(), state: "x1".into(), window: None, param: Some("I".into()), range: Some(Range { from: -1.6, to: 0.2, n: 41 }), y: Some("x2".into()) };
        }
        "instr_fi" => {
            use bionet_proto::{NetworkSpec, PopSpec};
            let lif = crate::catalog::Catalog::builtin().get("bionet.lif").ok_or("lif")?.clone();
            s.models.insert("cell".into(), PopModel::new(lif.clone()));
            let req = super::sweep::SweepRequest {
                network: NetworkSpec { dt_ms: 0.1, seed: 1, pops: vec![PopSpec { id: "p1".into(), size: 1, component: "bionet.lif".into(), params: vec![] }], projs: vec![] },
                components: vec![lif],
                target: "p1".into(),
                param: "i_e".into(),
                values: (0..21).map(|k| 50.0 * k as f64).collect(),
                duration_ms: 600.0,
                window_from_ms: 100.0,
                measure: "p1".into(),
                measure_name: "cell".into(),
                label: "cell.i_e (pA)".into(),
            };
            s.sweep = Some(super::sweep::SweepJob::start(Box::new(super::sweep::RefBackend), req).wait());
            s.spec = Instrument::SweepCurve { title: None, overlays: vec![], pop: Some("cell".into()), name: Some("i_e".into()), values: None, range: None, measure: SweepMeasure::IsiRate, duration_ms: None, window_from_ms: Some(100.0) };
        }
        "instr_isi" | "instr_rate" => {
            let mut rng = Rng::new(7);
            let (n, dt, t_end) = (100u32, 0.5, 2000.0);
            let mut sp = Vec::new();
            for i in 0..n {
                let mut last = -10.0;
                for k in 1..=(t_end / dt) as usize {
                    let t = k as f64 * dt;
                    let r = if name == "instr_rate" { 20.0 + 15.0 * (2.0 * std::f64::consts::PI * t / 500.0).sin() } else { 25.0 };
                    if t - last > 2.0 && rng.uniform() < r * dt / 1000.0 {
                        sp.push((i, t));
                        last = t;
                    }
                }
            }
            s.data = InstrumentData::new(dt);
            s.data.add_pop("inputs", n, sp);
            s.data.t_end_ms = t_end;
            s.spec = if name == "instr_isi" {
                Instrument::Histogram { title: None, source: HistSource::Isi, pop: Some("inputs".into()), proj: None, state: None, bins: 40, window: None }
            } else {
                Instrument::Rate { title: None, pops: vec!["inputs".into()], bin_ms: 20.0 }
            };
        }
        "instr_space_time" | "instr_profile" => {
            s.data = colliding_aps(400, 0.025, 10.0);
            s.spec = if name == "instr_space_time" {
                Instrument::SpaceTime { title: None, pop: "axon".into(), state: "v".into() }
            } else {
                Instrument::Profile { title: None, pop: "axon".into(), state: "v".into(), t_ms: vec![2.0, 3.5, 5.0, 6.0] }
            };
        }
        "instr_weights" => {
            let mut rng = Rng::new(3);
            s.data = InstrumentData::new(10.0);
            for syn in 0..40u32 {
                let target = if rng.uniform() < 0.5 { 0.05 } else { 0.95 };
                let mut w = 0.5;
                let (mut t, mut y) = (Vec::new(), Vec::new());
                for k in 0..=200 {
                    t.push(k as f64 * 1000.0);
                    y.push(w);
                    w += 0.03 * (target - w) + 0.02 * (rng.uniform() - 0.5);
                }
                s.data.add_trace("inputs", "w", syn, t, y);
            }
            s.spec = Instrument::default_for("weights", "", &[], Some("inputs")).ok_or("weights")?;
        }
        "instr_difference" => {
            // Fig. 2.11: forward Euler vs exact (exponential Euler) for tau = 1 s, dt = 20 ms, charging to 1
            s.data = InstrumentData::new(20.0);
            let (tau, dt) = (1000.0, 20.0);
            let (mut t, mut fe, mut ee) = (Vec::new(), Vec::new(), Vec::new());
            let (mut v1, mut v2) = (0.0f64, 0.0f64);
            for k in 0..=150 {
                t.push(k as f64 * dt);
                fe.push(v1);
                ee.push(v2);
                v1 += dt / tau * (1.0 - v1);
                v2 = 1.0 + (v2 - 1.0) * (-dt / tau).exp();
            }
            s.data.add_trace("fe", "v", 0, t.clone(), fe);
            s.data.add_trace("ee", "v", 0, t, ee);
            s.spec = Instrument::Difference { title: None, a: TraceRef::pop("fe", "v", 0), b: TraceRef::pop("ee", "v", 0), abs: false };
        }
        "instr_gating" => {
            s.models.insert("hh".into(), model("bionet.hh"));
            s.spec = Instrument::Gating { title: None, pop: "hh".into(), x: None, x_range: None, tau: false };
        }
        "instr_overlay" => {
            // a simulated trace (here the reference itself, shifted by 0.3 mV so both stay visible) and the textbook CSV
            let ov = Overlay { csv: "book/reference/out/fig4_11.csv".into(), x_col: "t_ms".into(), y_col: "v".into(), label: "textbook".into(), figure: Some("4.11".into()), at: None };
            if let Some(Ok(c)) = s.refs.get(&ov.csv) {
                let (t, v) = (c.column("t_ms").unwrap_or_default(), c.column("v").unwrap_or_default());
                s.data = InstrumentData::new(0.02);
                s.data.add_trace("hh", "v", 0, t, v.iter().map(|x| x + 0.3).collect());
            } else {
                s.data = InstrumentData::new(0.1);
                let t: Vec<f64> = (0..1000).map(|k| k as f64 * 0.1).collect();
                let v: Vec<f64> = t.iter().map(|x| -65.0 + 90.0 * (-(x - 20.0).powi(2) / 2.0).exp()).collect();
                s.refs.insert_text(&ov.csv, &format!("t_ms,v\n{}", t.iter().zip(&v).map(|(a, b)| format!("{a},{b}")).collect::<Vec<_>>().join("\n")));
                s.data.add_trace("hh", "v", 0, t, v);
            }
            s.spec = Instrument::Trace { title: None, traces: vec![TraceSel { pop: Some("hh".into()), proj: None, state: "v".into(), neurons: None }], overlays: vec![ov] };
        }
        other => return Err(format!("unknown instrument scene {other}")),
    }
    Ok(s)
}

/// Minimal headless frame runner for standalone scenes (texture mirroring as in `headless.rs`).
pub struct Stage {
    pub ctx: egui::Context,
    pub screen: Rect,
    pub textures: HashMap<egui::TextureId, egui::ColorImage>,
    pub last_shapes: Vec<egui::epaint::ClippedShape>,
    pub last_ppp: f32,
    pub time: f64,
}

impl Stage {
    pub fn new(theme: ThemeChoice, w: f32, h: f32) -> Self {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, theme, 1.0, true);
        Stage { ctx, screen: Rect::from_min_size(pos2(0.0, 0.0), vec2(w, h)), textures: HashMap::new(), last_shapes: Vec::new(), last_ppp: 1.0, time: 0.0 }
    }

    pub fn frame(&mut self, mut f: impl FnMut(&mut egui::Ui)) {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput { screen_rect: Some(self.screen), time: Some(self.time), ..Default::default() };
        let ctx = self.ctx.clone();
        let mut out = ctx.run_ui(input, |ui| {
            ui.set_style(ctx.global_style());
            let t = crate::theme::tokens(&ctx);
            ui.painter().rect_filled(ui.max_rect(), 0.0, t.bg_base);
            f(ui)
        });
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
        out.textures_delta.clear();
    }

    pub fn render(&self) -> Image {
        let prims = self.ctx.tessellate(self.last_shapes.clone(), self.last_ppp);
        rasterize(&prims, &self.textures, self.last_ppp, (self.screen.width() * self.last_ppp) as usize, (self.screen.height() * self.last_ppp) as usize)
    }
}

/// Render a standalone scene; returns texts and the image.
pub fn render_scene(name: &str, theme: ThemeChoice) -> Result<(Vec<String>, Image), String> {
    // "instr_fi+large", "instr_app+xl": the scene at Plot text size Large / Extra large
    let (name, size) = crate::settings::plot_text_scene(name).unwrap_or((name, crate::settings::PlotTextSize::Normal));
    if name == "instr_app" {
        return render_app_scene(theme, size);
    }
    let s = scene_spec(name)?;
    let mut panel = InstrumentPanel::new(s.spec.clone());
    let colors = BTreeMap::new();
    let mut stage = Stage::new(theme, 1200.0, 700.0);
    crate::theme::set_plot_text(&stage.ctx, size.scale());
    for _ in 0..3 {
        stage.frame(|ui| {
            let env = Env { data: &s.data, models: &s.models, sweep: s.sweep.as_ref(), refs: &s.refs, pop_colors: &colors };
            panel.show(ui, Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)), &env, 1);
        });
    }
    Ok((collect_texts(&stage.last_shapes), stage.render()))
}

/// The whole app with a phase-plane instrument open in the bottom panel.
fn render_app_scene(theme: ThemeChoice, size: crate::settings::PlotTextSize) -> Result<(Vec<String>, Image), String> {
    let mut h = crate::headless::Headless::new().themed(theme);
    h.app.settings.plot_text = size;
    h.set_height(1100.0);
    h.frames(5);
    h.app.load_demo();
    h.frames(2);
    // a phase plane of a FitzHugh-Nagumo group added to the demo
    let cat = crate::library::load_catalog().0;
    let id = h.app.model.add_pop(&cat, "book.fhn", pos2(600.0, 300.0)).ok_or("add fhn")?;
    h.app.model.set_param(id, "I", -0.4);
    let name = h.app.model.pops[&id].name.clone();
    let spec = Instrument::default_for("phase", &name, &["x1".into(), "x2".into()], None).ok_or("phase")?;
    h.app.instruments.open(spec);
    h.settle(10, 60);
    let img = crate::shot::render(&h);
    Ok((collect_texts(&h.last_shapes), img))
}

fn differs_enough(img: &Image) -> bool {
    let first = img.px[0];
    img.px.iter().filter(|p| **p != first).count() * 100 >= img.px.len()
}

/// Render every scene in both themes into `dir/{dark,light}/`, checking expected texts. Returns failures.
pub fn write_all(dir: &Path) -> Vec<String> {
    let mut bad = Vec::new();
    for (theme, sub) in [(ThemeChoice::Dark, "dark"), (ThemeChoice::Light, "light")] {
        let d = dir.join(sub);
        let _ = std::fs::create_dir_all(&d);
        for name in SCENES {
            match render_scene(name, theme) {
                Err(e) => bad.push(format!("{sub} {name}: {e}")),
                Ok((texts, img)) => {
                    for want in expected_texts(name) {
                        if !texts.iter().any(|t| t.contains(want)) {
                            bad.push(format!("{sub} {name}: missing text {want:?} in {texts:?}"));
                        }
                    }
                    if !differs_enough(&img) {
                        bad.push(format!("{sub} {name}: blank"));
                    }
                    if let Err(e) = std::fs::write(d.join(format!("{name}.png")), encode_png(&img)) {
                        bad.push(format!("{sub} {name}: {e}"));
                    }
                }
            }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instrument_scenes() {
        let dir = std::env::var_os("BIONET_SHOTS_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| std::env::temp_dir().join("bionet-instrument-shots"));
        let bad = write_all(&dir);
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        println!("instrument scenes written to {}", dir.display());
    }

    #[test]
    fn space_time_400() {
        let s = scene_spec("instr_space_time").unwrap();
        let f = super::super::compute(&s.spec, &Env { data: &s.data, models: &s.models, sweep: None, refs: &s.refs, pop_colors: &BTreeMap::new() });
        let h = f.heatmap.as_ref().expect("heatmap");
        assert_eq!(h.ny, 400);
        assert!(h.hi > 0.0 && h.lo <= -65.0, "{} {}", h.lo, h.hi);
        // collision: the middle compartment is depolarised later than the ends, and the waves do not pass through
        let col_of = |row: usize| (0..h.nx).find(|c| h.values[row * h.nx + c] > 0.0);
        let (end, mid) = (col_of(0).unwrap(), col_of(200).unwrap());
        assert!(mid > end, "{mid} <= {end}");
        let (_, img) = render_scene("instr_space_time", ThemeChoice::Dark).unwrap();
        // the viridis top colour (depolarised) is on screen
        let top = crate::instruments::figure::viridis(1.0);
        let n = img.px.iter().filter(|p| (p[0] as i32 - top.r() as i32).abs() < 12 && (p[1] as i32 - top.g() as i32).abs() < 12 && (p[2] as i32 - top.b() as i32).abs() < 30).count();
        assert!(n > 200, "only {n} hot pixels");
    }

    /// Review D15: the "Hopf ≈ …" labels at the dashed lines are not under the readout box (top left of the plot).
    #[test]
    fn hopf_labels_clear_of_the_readout() {
        let s = scene_spec("instr_bifurcation").unwrap();
        let mut panel = InstrumentPanel::new(s.spec.clone());
        let colors = BTreeMap::new();
        let mut stage = Stage::new(ThemeChoice::Dark, 1200.0, 700.0);
        for _ in 0..3 {
            stage.frame(|ui| {
                let env = Env { data: &s.data, models: &s.models, sweep: s.sweep.as_ref(), refs: &s.refs, pop_colors: &colors };
                panel.show(ui, Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)), &env, 1);
            });
        }
        let mut readout: Option<Rect> = None;
        let mut labels = Vec::new();
        for c in &stage.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let r = Rect::from_min_size(t.pos, t.galley.size());
                let text = t.galley.text();
                if text.starts_with("Hopf point") {
                    readout = Some(readout.map_or(r, |o| o.union(r)));
                } else if text.starts_with("Hopf \u{2248}") {
                    labels.push((text.to_string(), r));
                }
            }
        }
        let box_r = readout.expect("readout lines");
        assert!(labels.len() >= 2, "{labels:?}");
        for (text, r) in labels {
            assert!(!r.intersects(box_r), "{text} at {r:?} is under the readout {box_r:?}");
        }
    }

    /// Review D15: the "Hopf ≈ …" labels at the dashed lines are not under the readout box (top left of the plot).
    #[test]
    fn hopf_labels_clear_at_every_plot_text_size() {
        for size in crate::settings::PlotTextSize::ALL {
            hopf_labels_clear(size);
        }
    }

    fn hopf_labels_clear(size: crate::settings::PlotTextSize) {
        let s = scene_spec("instr_bifurcation").unwrap();
        let mut panel = InstrumentPanel::new(s.spec.clone());
        let colors = BTreeMap::new();
        let mut stage = Stage::new(ThemeChoice::Dark, 1200.0, 700.0);
        crate::theme::set_plot_text(&stage.ctx, size.scale());
        for _ in 0..3 {
            stage.frame(|ui| {
                let env = Env { data: &s.data, models: &s.models, sweep: s.sweep.as_ref(), refs: &s.refs, pop_colors: &colors };
                panel.show(ui, Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)), &env, 1);
            });
        }
        let mut readout: Option<Rect> = None;
        let mut labels = Vec::new();
        for c in &stage.last_shapes {
            if let egui::Shape::Text(t) = &c.shape {
                let r = Rect::from_min_size(t.pos, t.galley.size());
                let text = t.galley.text();
                if text.starts_with("Hopf point") {
                    readout = Some(readout.map_or(r, |o| o.union(r)));
                } else if text.starts_with("Hopf \u{2248}") {
                    labels.push((text.to_string(), r));
                }
            }
        }
        let box_r = readout.expect("readout lines");
        assert!(labels.len() >= 2, "{labels:?}");
        for (text, r) in labels {
            assert!(!r.intersects(box_r), "{text} at {r:?} is under the readout {box_r:?}");
        }
    }

    /// One drawn text: (text, rect, clip, font size).
    type TextItem = (String, Rect, Rect, f32);

    /// Texts of one instrument at a Plot text size, the figure title and y label.
    fn figure_texts(name: &str, size: crate::settings::PlotTextSize, card: Rect) -> (Vec<TextItem>, String, String) {
        fn walk(s: &egui::Shape, clip: Rect, out: &mut Vec<TextItem>) {
            match s {
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, clip, out)),
                egui::Shape::Text(t) => out.push((t.galley.text().to_string(), Rect::from_min_size(t.pos, t.galley.size()), clip, t.galley.job.sections[0].format.font_id.size)),
                _ => {}
            }
        }
        let s = scene_spec(name).unwrap();
        let mut panel = InstrumentPanel::new(s.spec.clone());
        let colors = BTreeMap::new();
        let mut stage = Stage::new(ThemeChoice::Dark, 1200.0, 700.0);
        crate::theme::set_plot_text(&stage.ctx, size.scale());
        for _ in 0..3 {
            stage.frame(|ui| {
                let env = Env { data: &s.data, models: &s.models, sweep: s.sweep.as_ref(), refs: &s.refs, pop_colors: &colors };
                panel.show(ui, card, &env, 1);
            });
        }
        let mut out = Vec::new();
        for c in &stage.last_shapes {
            walk(&c.shape, c.clip_rect, &mut out);
        }
        let fig = panel.fig.as_ref().expect("figure");
        (out, fig.title.clone(), fig.y_label.clone())
    }

    /// Backlog-1 P: instrument titles scale, and no text is cut by its card or overlaps another at any Plot text size.
    #[test]
    fn instrument_text_fits_at_every_plot_text_size() {
        use crate::settings::PlotTextSize;
        let cards = [Rect::from_min_size(pos2(16.0, 16.0), vec2(1168.0, 668.0)), Rect::from_min_size(pos2(16.0, 16.0), vec2(788.0, 488.0))];
        let mut problems: Vec<String> = Vec::new();
        for name in ["instr_fi", "instr_isi", "instr_phase_fhn", "instr_gating", "instr_rate", "instr_space_time"] {
            for size in PlotTextSize::ALL {
                for card in cards {
                    let tag = format!("{name} {size:?} {}", card.width());
                    let (texts, title, ylabel) = figure_texts(name, size, card);
                    let k = size.scale();
                    if !texts.iter().any(|(t, _, _, fs)| *t == title && (fs - 12.0 * k).abs() < 0.01) {
                        problems.push(format!("{tag}: title {title:?} not at {}", 12.0 * k));
                    }
                    for (t, r, clip, _) in &texts {
                        if !card.expand(0.5).contains_rect(*r) || !clip.expand(0.5).contains_rect(*r) {
                            problems.push(format!("{tag}: {t:?} is cut: text {r:?}, card {card:?}, clip {clip:?}"));
                        }
                    }
                    for (a, (ta, ra, _, _)) in texts.iter().enumerate() {
                        for (tb, rb, _, _) in &texts[a + 1..] {
                            if !ra.shrink(0.5).intersects(rb.shrink(0.5)) {
                                continue;
                            }
                            // a y tick next to the y-axis label: known, not in scope
                            let tick_vs_label = (!ylabel.is_empty() && *ta == ylabel && tb.parse::<f64>().is_ok()) || (!ylabel.is_empty() && *tb == ylabel && ta.parse::<f64>().is_ok());
                            if !tick_vs_label {
                                problems.push(format!("{tag}: {ta:?} {ra:?} overlaps {tb:?} {rb:?}"));
                            }
                        }
                    }
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn four_plots_frame_time() {
        let names = ["instr_phase_fhn", "instr_space_time", "instr_rate", "instr_isi"];
        let specs: Vec<SceneSpec> = names.iter().map(|n| scene_spec(n).unwrap()).collect();
        let mut panels: Vec<InstrumentPanel> = specs.iter().map(|s| InstrumentPanel::new(s.spec.clone())).collect();
        let colors = BTreeMap::new();
        let mut stage = Stage::new(ThemeChoice::Dark, 1600.0, 1000.0);
        let run = |stage: &mut Stage, panels: &mut Vec<InstrumentPanel>| {
            stage.frame(|ui| {
                for (k, (p, s)) in panels.iter_mut().zip(&specs).enumerate() {
                    let r = Rect::from_min_size(pos2(8.0 + 796.0 * (k % 2) as f32, 8.0 + 496.0 * (k / 2) as f32), vec2(788.0, 488.0));
                    let env = Env { data: &s.data, models: &s.models, sweep: None, refs: &s.refs, pop_colors: &colors };
                    p.show(ui, r, &env, 1);
                }
            });
        };
        for _ in 0..3 {
            run(&mut stage, &mut panels);
        }
        let n = 30;
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            run(&mut stage, &mut panels);
            let _ = stage.ctx.tessellate(stage.last_shapes.clone(), stage.last_ppp);
        }
        let per = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!("four instruments: {per:.2} ms per frame (UI + tessellation)");
        #[cfg(not(debug_assertions))]
        assert!(per < 16.7, "{per:.2} ms per frame");
    }
}
