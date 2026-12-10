# Plan: lane `app` (crate `crates/bionet-app`)

Executor: follow this file top to bottom. Every design decision is already made here. If something in this plan turns out to be impossible (an API does not exist or behaves differently), make the smallest change that keeps the behaviour described, and record it under "Deviations" at the end of `crates/bionet-app/README-lane.md` (create that one file only for this purpose). Do not touch any path outside `crates/bionet-app/` and `docs/NEEDS.md` of your lane copy.

Read before starting: `docs/CONTRACT.md`, `crates/bionet-core/src/*.rs`, `crates/bionet-proto/src/lib.rs` (frozen, never edit), `~/.claude/rules/rust-builds.md`.

---

## 0. Facts verified on 2026-11-13 (dn1, `cargo search` + downloaded sources)

| Item | Value |
|---|---|
| Toolchain on dn1 | cargo/rustc 1.99.1 |
| `eframe` | **=0.37.0** (rust-version 1.95). Default features include `wgpu`, `x11`, `wayland`, `default_fonts`, `accesskit`. Glow is NOT compiled unless the `glow` feature is enabled. |
| `egui` | **=0.37.0** |
| `egui_plot` | **=0.38.0**, depends on egui 0.37.0 (single egui in the tree, verified with `cargo tree -i egui`) |
| `egui-wgpu` | 0.37.0 (pulled in by eframe; not a direct dependency) |

API facts in these versions that differ from older egui (use exactly these):

- `eframe::App` has a required `fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame)` and an optional `fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame)` (no painting in `logic`). There is no `update`.
- `eframe::run_native(app_name: &str, NativeOptions, AppCreator)`, where `AppCreator = Box<dyn FnOnce(&CreationContext) -> Result<Box<dyn App>, DynError>>`. `NativeOptions { viewport: egui::ViewportBuilder, renderer: eframe::Renderer, .. }`. `ViewportBuilder::with_inner_size([w, h])`, `.with_title(..)`, `.with_min_inner_size(..)`. `cc.egui_ctx` is the context.
- `frame.info().cpu_usage: Option<f32>` (seconds of the previous frame, including tessellation and rendering).
- Panels: `egui::Panel::left(id_salt)`, `::right`, `::top`, `::bottom`, builder methods `.resizable(bool)`, `.default_size(f32)`, `.min_size(f32)`, `.exact_size(f32)`; shown with `.show(ui, |ui| ..)` (takes a `&mut Ui`, not a `Context`). `egui::CentralPanel::default_margins().show(ui, |ui| ..)`. Panels must be shown before the central panel.
- Input (inside `ctx.input(|i| ..)`): `i.smooth_scroll_delta: Vec2`, `i.zoom_delta() -> f32` (ctrl/cmd + wheel and pinch), `i.pointer.hover_pos()`, `i.pointer.interact_pos()`, `i.pointer.primary_pressed()`, `primary_released()`, `primary_down()`, `button_pressed(PointerButton)`, `button_released(..)`, `button_down(..)`, `i.modifiers` (`alt`, `ctrl`, `shift`, `mac_cmd`, `command`), `i.key_pressed(Key)`. `ctx.input_mut(|i| i.consume_key(Modifiers, Key) -> bool)`.
- `ctx.egui_wants_keyboard_input() -> bool`, `ctx.set_theme(egui::ThemePreference::Dark)`, `ctx.request_repaint()`, `ctx.request_repaint_after(Duration)`.
- Keys used here exist: `Key::Space, Period, Delete, Backspace, Escape, F, Num0, Plus, Equals, Minus, A, B, F12, Home`.
- Drag and drop: `ui.dnd_drag_source(id, payload, |ui| ..) -> InnerResponse`, `response.dnd_hover_payload::<T>() -> Option<Arc<T>>`, `response.dnd_release_payload::<T>() -> Option<Arc<T>>` (T: `Any + Send + Sync`).
- Painting: `ui.allocate_painter(size, Sense) -> (Response, Painter)`, `painter.add(impl Into<Shape>)`, `painter.extend(..)`, `painter.rect_filled(rect, corner_radius, color)`, `painter.rect_stroke(rect, corner_radius, stroke, egui::StrokeKind::Inside|Middle|Outside)` (the 4th arg is mandatory), `painter.circle_filled`, `painter.line_segment`, `painter.text`, `painter.with_clip_rect(rect)`. `Shape::Mesh(Arc<Mesh>)`; `Mesh::default()`, `mesh.colored_vertex(pos, color)`, `mesh.add_triangle(a, b, c)` (u32 indices), `mesh.reserve_vertices(n)`, `mesh.reserve_triangles(n)`, `mesh.add_colored_rect(rect, color)`. `epaint::CubicBezierShape { points: [Pos2; 4], closed, fill, stroke: PathStroke }` with `CubicBezierShape::from_points_stroke(points, closed, fill, stroke)`; `.sample(t)`.
- Widgets: `egui::DragValue::new(&mut v).range(a..=b).speed(s).suffix(..)`, `egui::Slider::new(&mut v, a..=b).logarithmic(bool).text(..)`, `Response::changed()`, `Response::drag_stopped()`, `egui::ComboBox::from_id_salt(..).selected_text(..)`.
- egui_plot 0.38: `Plot::new(id_salt)`, `.height(f32)`, `.allow_zoom(..)`, `.allow_drag(..)`, `.allow_scroll(..)`, `.include_y(..)`, `.auto_bounds(Vec2b)`, `.link_axis(group: Id, Vec2b)`, `.link_cursor(group, Vec2b)`, `.x_axis_label(..)`, `.y_axis_label(..)`, `.show(ui, |plot_ui| -> R) -> PlotResponse<R>` (`.inner`, `.response`, `.transform`). Items take a name first: `Points::new(name, series)`, `Line::new(name, series)`, `VLine::new(name, x)`, `HLine::new(name, y)`. `PlotPoints::from(Vec<[f64; 2]>)`. Item builders: `.color(..)`, `.radius(f32)`, `.width(f32)`, `.filled(bool)`, `.shape(MarkerShape)`, `.highlight(bool)`, `.allow_hover(bool)`, `.id(impl Hash)`. Inside the closure: `plot_ui.add(item)`, `plot_ui.pointer_coordinate() -> Option<PlotPoint>`, `plot_ui.set_plot_bounds_x(range)`, `plot_ui.response()`. The build closure has bound `FnOnce(&mut PlotUi<'a>) -> R + 'a`: build owned `Vec<[f64;2]>` series and return clicked coordinates through `R` instead of mutating app state inside the closure.
- Headless: `egui::Context::run_ui(&self, RawInput, impl FnMut(&mut Ui)) -> FullOutput` runs a full UI pass with no window or GPU. `RawInput { screen_rect: Option<Rect>, time: Option<f64>, events: Vec<egui::Event>, .. }`. `egui::Event::PointerMoved(Pos2)`, `Event::PointerButton { pos, button, pressed, modifiers }`, `Event::Zoom(f32)`, `Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }`.
- egui-wgpu custom painting seam (not used in this slice): `egui_wgpu::Callback::new_paint_callback(rect, impl egui_wgpu::CallbackTrait)`; `CallbackTrait: Send + Sync` with `prepare`, `finish_prepare`, `paint`.

## 1. Renderer decision

- Use eframe's **wgpu** renderer (its default in 0.37, and what CONTRACT names). Set `renderer: eframe::Renderer::Wgpu` explicitly.
- The vertical slice draws everything with the egui `Painter`: populations as rect shapes, all neuron dots of the frame batched into **one `Mesh` per layer** (one for dots/circles, one for spike flashes), links as `CubicBezierShape`. With the LOD budget below (max 150 000 drawn neurons per frame) this fits the 16.6 ms budget; no custom wgpu callback.
- The single seam for a future GPU path is `paint::submit_neurons(painter: &Painter, batch: &NeuronBatch)`. Later it becomes `painter.add(egui_wgpu::Callback::new_paint_callback(rect, NeuronInstanced { instances }))` where `NeuronInstanced: CallbackTrait` uploads instances in `prepare` and draws instanced quads in `paint`. Trigger for doing that (not in this lane): the perf overlay shows `cpu − ui > 8 ms` at budget, or users need more than 150 000 visible neurons.

## 2. Working directory and builds

- Lane copy: if `/mnt/c/code/BioNet-app` does not exist, create it: `cp -a /mnt/c/code/BioNet /mnt/c/code/BioNet-app` (then delete any `target/` and `dist/` inside the copy). All work happens in `/mnt/c/code/BioNet-app`. `dn1-build` maps it to `dn1:~/code/BioNet-app`.
- Do not edit the root `Cargo.toml` (shared). The workspace already has `members = ["crates/*"]`, so the new crate joins automatically. Put dependency versions in the crate's own `Cargo.toml`.
- Target dirs on dn1 (one per lane, never shared between check/clippy/test):
  - check / run: `~/code/BioNet-app/target` (what `dn1-build check` uses)
  - test: `~/code/targets/BioNet-app-test`
  - clippy: `~/code/targets/BioNet-app-clippy`
- Never start a GUI on dn1. The GUI is only run by the user on Windows. Everything the executor verifies is unit tests plus the headless mode.

### Verify commands (used by the steps below)

```bash
# V1: compile check (default features = gui + mock). Run from the lane copy.
cd /mnt/c/code/BioNet-app && dn1-build check

# V2: tests of this crate (after V1 has synced the source)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-app
export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-app-test cargo nextest run -p bionet-app 2>&1 | tail -40
EOF

# V2-filtered: a subset, e.g. only geom tests
#   ... cargo nextest run -p bionet-app geom::   (same preamble as V2)

# V3: feature-combination checks (after V1)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-app
cargo check -p bionet-app --all-targets --no-default-features --features mock --message-format=short 2>&1 | tail -20
cargo check -p bionet-app --all-targets --no-default-features --message-format=short 2>&1 | tail -20
EOF

# V4: clippy + full workspace tests together (end of the lane only)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-app
export PATH=$HOME/tools/nextest:$PATH
(CARGO_TARGET_DIR=~/code/targets/BioNet-app-clippy cargo clippy -p bionet-app --all-targets --message-format=short -- -D warnings > /tmp/bionet-app-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/bionet-app-clippy.log) &
(CARGO_TARGET_DIR=~/code/targets/BioNet-app-test cargo nextest run --workspace > /tmp/bionet-app-test.log 2>&1; echo "test exit $?" >> /tmp/bionet-app-test.log) &
wait
tail -25 /tmp/bionet-app-clippy.log; tail -25 /tmp/bionet-app-test.log
EOF

# V5: headless binary run (after V1)
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-app
cargo run -q -p bionet-app --no-default-features --features mock -- --headless --frames 600
echo "exit $?"
EOF
```

Rules: make a batch of edits, then run V1 once and fix all errors from that one run. Use V2-filtered for the module you just wrote. Run V4 once at the end. Summarize failures; never paste full logs.

---

## 3. Crate layout

```
crates/bionet-app/
  Cargo.toml
  src/
    main.rs          CLI: --headless [--frames N]; otherwise launches eframe
    lib.rs           module declarations + re-exports
    ids.rs           PopId, ProjId, NeuronRef, SelItem, IdAllocator, engine-id mapping
    colors.rs        Okabe-Ito palette and role colours
    geom.rs          ViewTransform, population grid layout, body rect, port positions, fit
    lod.rs           LOD enum, thresholds, budget assignment, culling, visible cell ranges
    links.rs         projection bezier geometry, fan offsets, self loops, width, point distance
    builtin.rs       built-in fallback ComponentIr set (lif, poisson, exp_cond) = refengine §5.2 fixtures, with full didactic text
    catalog.rs       Catalog (component lookup, palette entries, didactic completeness, ports)
    snap.rs          type-checked snapping for link creation
    model.rs         NetworkModel, Population, Projection, to_spec, structure_hash, demo network
    hit.rs           Hit enum, hit_test(), pops_in_rect()
    selection.rs     Selection, ProbeSet (MRU of probed neurons), probe diff
    interaction.rs   CanvasInput, InteractionState, Action, SceneQuery trait, step()
    apply.rs         apply_actions(): mutates model/selection/view from Actions
    engine.rs        EngineClient trait, EngineStatus, on_event(), build_commands(), probe_commands()
    mock.rs          [feature mock] MockEngine, MockClock, SystemClock, ManualClock, splitmix64
    recording.rs     SimHistory: spikes, traces, last-spike, seek truncation, activity
    transport.rs     TransportState, speed mapping, labels, transport commands
    inspector.rs     inspector UI + pure helpers (param edit outcome, drag speed, expr_to_text)
    palette.rs       palette UI (drag sources), PaletteDrag payload, drop_to_create()
    plots.rs         raster + voltage UI and pure helpers (row offsets, row_to_neuron, decimate_minmax, raster series)
    paint.rs         NeuronBatch, mesh builders (pure), submit_neurons(), canvas painting helpers
    canvas.rs        egui glue: gather CanvasInput, run step(), apply, paint, DnD drop
    shortcuts.rs     AppCommand, SHORTCUTS table, collect_shortcuts()
    perf.rs          FrameStats ring buffer, percentile(), overlay UI
    app.rs           BioNetApp (all state), frame(), pump_engine(), apply_command(), flush()
    eframe_app.rs    [feature gui] impl eframe::App for EframeApp(BioNetApp)
    headless.rs      [feature mock] headless runner + headless tests
```

All unit tests live in `#[cfg(test)] mod tests` inside each module (one test binary: the lib). No `tests/` directory.

### Cargo.toml

```toml
[package]
name = "bionet-app"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version = "1.95"

[lib]
name = "bionet_app"
path = "src/lib.rs"

[[bin]]
name = "bionet-app"
path = "src/main.rs"

[features]
default = ["gui", "mock"]
gui = ["dep:eframe"]
mock = []

[dependencies]
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }
egui = { version = "=0.37.0", default-features = false, features = ["default_fonts"] }
egui_plot = { version = "=0.38.0", default-features = false }
eframe = { version = "=0.37.0", optional = true }
```

eframe keeps its default features on purpose (turning off `winit/default` risks broken winit feature combinations; accesskit is a small cost). Do not add other dependencies. Use `std::sync::mpsc` nowhere in this crate (the mock is in-process; the host lane owns threads).

### lib.rs

```rust
pub mod ids; pub mod colors; pub mod geom; pub mod lod; pub mod links; pub mod builtin;
pub mod catalog; pub mod snap; pub mod model; pub mod hit; pub mod selection;
pub mod interaction; pub mod apply; pub mod engine; pub mod recording; pub mod transport;
pub mod inspector; pub mod palette; pub mod plots; pub mod paint; pub mod canvas;
pub mod shortcuts; pub mod perf; pub mod app;
#[cfg(feature = "mock")] pub mod mock;
#[cfg(feature = "mock")] pub mod headless;
#[cfg(feature = "gui")] pub mod eframe_app;
pub use app::BioNetApp;
pub use engine::EngineClient;
```

Tests that need `MockEngine` are `#[cfg(feature = "mock")]`. Everything else is feature-independent (uses `builtin.rs`).

---

## 4. Constants (put each in the module named; `pub const`)

| Const | Module | Value | Meaning |
|---|---|---|---|
| `MIN_ZOOM` | geom | 0.05 | |
| `MAX_ZOOM` | geom | 40.0 | |
| `FIT_MAX_ZOOM` | geom | 4.0 | fit never zooms in past this |
| `FIT_MARGIN_PX` | geom | 40.0 | |
| `NEURON_PITCH` | geom | 6.0 | world units between neuron centres (1 world unit = 1 screen point at zoom 1) |
| `BODY_PAD` | geom | 10.0 | world units around the grid |
| `BODY_MIN_SIZE` | geom | `vec2(80.0, 60.0)` | |
| `PORT_RADIUS_PX` | geom | 5.0 | drawn radius (screen) |
| `PORT_HIT_PX` | hit | 8.0 | port hit radius (screen) |
| `LINK_HIT_PX` | hit | 6.0 | |
| `SNAP_RADIUS_PX` | snap | 24.0 | |
| `DRAG_THRESHOLD_PX` | interaction | 4.0 | |
| `WHEEL_ZOOM_K` | interaction | 0.0015 | factor = exp(scroll_y * k) |
| `KEY_ZOOM_STEP` | app | 1.25 | |
| `LOD_DOTS_MIN_PITCH_PX` | lod | 3.0 | |
| `LOD_CIRCLES_MIN_PITCH_PX` | lod | 12.0 | |
| `LOD_INDEX_LABEL_MIN_PITCH_PX` | lod | 28.0 | |
| `NEURON_DRAW_BUDGET` | lod | 150_000 | neurons drawn per frame across all pops |
| `PORTS_MIN_BODY_PX` | lod | 24.0 | body screen height to show ports |
| `LABEL_MIN_BODY_PX` | lod | 40.0 | body screen width to show the name |
| `LINK_SAMPLES` | links | 24 | polyline segments for hit-testing |
| `FAN_SPACING` | links | 8.0 | world units between parallel projections |
| `MAX_EVENTS_PER_FRAME` | app | 512 | |
| `EVENT_TIME_BUDGET_MS` | app | 4.0 | |
| `MAX_SPIKES` | recording | 2_000_000 | |
| `MAX_TRACE_SAMPLES` | recording | 200_000 | per probed neuron |
| `FLASH_MS` | recording | 3.0 | neuron drawn as "just spiked" |
| `ACTIVITY_WINDOW_MS` | recording | 20.0 | blob brightness window |
| `MAX_PROBES` | selection | 8 | |
| `FRAME_BUDGET_MS` | perf | 16.6 | |
| `PERF_RING` | perf | 240 | |
| `MOCK_MAX_STEPS_PER_PUMP` | mock | 200 | |
| `DEFAULT_DT_MS` | model | 0.1 | |
| `DEFAULT_SEED` | model | 42 | |

---

## 5. IDs and ID stability (`ids.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct PopId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct ProjId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] pub struct NeuronRef { pub pop: PopId, pub index: u32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] pub enum SelItem { Pop(PopId), Proj(ProjId) }
#[derive(Clone, Debug, Default)] pub struct IdAllocator { next_pop: u32, next_proj: u32 }
impl IdAllocator { pub fn new() -> Self /* both start at 1 */; pub fn pop(&mut self) -> PopId; pub fn proj(&mut self) -> ProjId; }
impl PopId { pub fn engine_id(self) -> String /* "p{n}" */; pub fn from_engine(s: &str) -> Option<PopId>; pub fn egui_id(self) -> egui::Id /* Id::new(("pop", n)) */ }
impl ProjId { pub fn engine_id(self) -> String /* "j{n}" */; pub fn from_engine(s: &str) -> Option<ProjId>; pub fn egui_id(self) -> egui::Id /* Id::new(("proj", n)) */ }
```

Scheme:
- IDs are monotonic u32 from 1, never reused within a session, even after deletion. Model maps are `BTreeMap<PopId, _>` / `BTreeMap<ProjId, _>`, so iteration order (raster row order, build order) is creation order and stable.
- Engine-side string ids are derived (`p3`, `j7`) and never stored separately. Incoming `Frame` keys are parsed back with `from_engine`; unknown ids are counted and ignored.
- egui widget ids derive from the numeric id (`Id::new(("pop", n))`, inspector rows use `ui.push_id(("param", pop.0, name), ..)`), so widget state survives renames and reordering.
- Display names (`"LIF 3"`) are separate, editable, never used as keys.
- Draw order (z-order) is `NetworkModel::z_order: Vec<PopId>` (last = top). New pops are pushed to the end; `BringToFront` moves one to the end.
- When `bionet-doc` merges, its document ids replace these through a mapping table; this crate keeps PopId/ProjId as the UI-local key (recorded in NEEDS.md).

Tests (`ids::tests`):
- `alloc_monotonic`: new allocator, `pop()` x3 → `PopId(1), PopId(2), PopId(3)`; `proj()` → `ProjId(1)`.
- `engine_roundtrip`: `PopId(12).engine_id() == "p12"`; `PopId::from_engine("p12") == Some(PopId(12))`; `from_engine("j3") == None`; `from_engine("px") == None`; `from_engine("") == None`; `ProjId::from_engine("j3") == Some(ProjId(3))`.

---

## 6. Colours (`colors.rs`)

Okabe-Ito (colour-blind safe), dark theme forced (`ctx.set_theme(ThemePreference::Dark)` at creation and in headless setup).

```rust
pub const BLACK: Color32 = Color32::from_rgb(0x00,0x00,0x00);
pub const ORANGE: Color32 = Color32::from_rgb(0xE6,0x9F,0x00);
pub const SKY_BLUE: Color32 = Color32::from_rgb(0x56,0xB4,0xE9);
pub const BLUISH_GREEN: Color32 = Color32::from_rgb(0x00,0x9E,0x73);
pub const YELLOW: Color32 = Color32::from_rgb(0xF0,0xE4,0x42);
pub const BLUE: Color32 = Color32::from_rgb(0x00,0x72,0xB2);
pub const VERMILLION: Color32 = Color32::from_rgb(0xD5,0x5E,0x00);
pub const REDDISH_PURPLE: Color32 = Color32::from_rgb(0xCC,0x79,0xA7);
pub const SERIES: [Color32; 5] = [SKY_BLUE, ORANGE, BLUISH_GREEN, REDDISH_PURPLE, BLUE];
pub fn series(i: usize) -> Color32 { SERIES[i % SERIES.len()] }
pub fn kind_fill(kind: bionet_core::ir::Kind) -> Color32 // Neuron→BLUE, Input→ORANGE, everything else→REDDISH_PURPLE
pub fn port_type_color(t: PortType) -> Color32 // Spikes→YELLOW, Voltage→SKY_BLUE, Current→BLUISH_GREEN, Conductance→ORANGE, Rate→REDDISH_PURPLE, others→Color32::GRAY
pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 // per channel, t clamped to [0,1], alpha lerped too
```

Roles: selection outline YELLOW 2 px; hover outline SKY_BLUE 1.5 px; focused neuron ring VERMILLION 2 px; spike flash WHITE; excitatory link (`!links::is_inhibitory`) BLUISH_GREEN; inhibitory link (`links::is_inhibitory`, decided by the synapse's `e_rev`, never by the weight sign: weights are always ≥ 0) REDDISH_PURPLE; valid snap BLUISH_GREEN; invalid snap VERMILLION. Never rely on colour alone: invalid snap also draws a dashed preview (alternate 6 px on / 4 px off segments) and a text tooltip with the reason; inhibitory links end in a flat bar (perpendicular segment) instead of an arrowhead; port types show their type name on hover and in the inspector.

Tests: `lerp(BLACK, Color32::WHITE, 0.5) == Color32::from_rgba_unmultiplied(128,128,128,255)` (round half up: use `(a + (b-a)*t).round()`); `series(5) == SKY_BLUE`.

---

## 7. Geometry (`geom.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewTransform { pub offset: Vec2, pub zoom: f32 }   // offset = canvas-local screen pos of world origin
impl Default for ViewTransform { /* offset (0,0), zoom 1.0 */ }
impl ViewTransform {
  pub fn w2s(&self, origin: Pos2, w: Pos2) -> Pos2 { origin + self.offset + w.to_vec2() * self.zoom }
  pub fn s2w(&self, origin: Pos2, s: Pos2) -> Pos2 { ((s - origin - self.offset) / self.zoom).to_pos2() }
  pub fn w2s_rect(&self, origin: Pos2, r: Rect) -> Rect
  pub fn s2w_rect(&self, origin: Pos2, r: Rect) -> Rect
  pub fn pan(&mut self, delta_screen: Vec2) { self.offset += delta_screen }
  /// Zoom keeping the world point under `anchor` fixed on screen.
  pub fn zoom_at(&mut self, origin: Pos2, anchor: Pos2, factor: f32) {
      let w = self.s2w(origin, anchor);
      self.zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
      self.offset = (anchor - origin) - w.to_vec2() * self.zoom;
  }
  /// Fit world rect into a canvas of `size`; empty → reset_centered.
  pub fn fit(bounds: Option<Rect>, size: Vec2) -> ViewTransform {
      // zoom = min((size.x-2m)/bw, (size.y-2m)/bh).clamp(MIN_ZOOM, FIT_MAX_ZOOM), bw/bh at least 1.0
      // offset = size/2 - center*zoom
  }
  pub fn reset_centered(size: Vec2) -> ViewTransform { /* zoom 1, offset size/2 */ }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout { pub cols: u32, pub rows: u32, pub size: u32, pub grid_min: Pos2 /* world */ }
pub fn grid_cols(n: u32) -> u32          // smallest c with c*c >= n; n=0 → 1
pub fn grid_layout(center: Pos2, n: u32) -> GridLayout   // rows = ceil(n/cols); grid size = (cols*PITCH, rows*PITCH) centred on center
impl GridLayout {
  pub fn grid_rect(&self) -> Rect
  pub fn neuron_pos(&self, i: u32) -> Pos2     // grid_min + ((i%cols)+0.5, (i/cols)+0.5) * PITCH
  pub fn cell_at(&self, w: Pos2) -> Option<u32> // None outside grid or index >= size
}
pub fn body_rect(center: Pos2, n: u32) -> Rect // grid_rect expanded by BODY_PAD, then grown symmetrically to at least BODY_MIN_SIZE
pub fn port_pos(body: Rect, dir: PortDir, k: usize, count: usize) -> Pos2
    // In: x = body.left(); Out: x = body.right(); y = body.top() + body.height() * (k+1)/(count+1)
```

Population size is always ≥ 1 (enforced by the inspector DragValue range `1..=100_000` and by `Population::new`).

Tests (`geom::tests`, float compare with `|a-b| < 1e-4`):
- `zoom_at_anchor_origin0`: VT{offset (0,0), zoom 1}, origin (0,0), `zoom_at(anchor (100,100), 2.0)` → zoom 2, offset (−100,−100); `w2s((100,100)) == (100,100)`; `w2s((0,0)) == (−100,−100)`.
- `zoom_at_anchor_with_origin`: VT{offset (10,20), zoom 1}, origin (200,50); `s2w((260,120)) == (50,50)`; `zoom_at(anchor (260,120), 0.5)` → zoom 0.5, offset (35,45); `w2s((50,50)) == (260,120)`.
- `zoom_clamped`: zoom 30, `zoom_at(anchor (10,10), 2.0)` → zoom 40.0 and the anchor still maps to the same world point it mapped to before.
- `pan_adds`: pan((5,−3)) on offset (1,1) → (6,−2).
- `fit_small`: `fit(Some(Rect::from_min_max((−40,−40),(40,40))), (800,600))` → zoom 4.0 (capped), offset (400,300).
- `fit_large`: `fit(Some(Rect::from_min_max((0,0),(1000,500))), (800,600))` → zoom 0.72, offset (40,120).
- `fit_none`: `fit(None, (800,600))` → zoom 1, offset (400,300).
- `grid_cols_values`: 1→1, 50→8, 100→10, 250→16, 1000→32.
- `grid_100`: `grid_layout((0,0),100)`: cols 10, rows 10, grid_min (−30,−30); `neuron_pos(0)==(−27,−27)`, `neuron_pos(11)==(−21,−21)`, `neuron_pos(99)==(27,27)`.
- `grid_50`: cols 8, rows 7, grid_min (−24,−21); `neuron_pos(9)==(−15,−12)`; `cell_at((−21,18))==Some(48)`; `cell_at((−9,18))==None` (index 50 ≥ 50); `cell_at((35,0))==None`.
- `body_rects`: n=100 → (−40,−40)-(40,40); n=1 → (−40,−30)-(40,30); n=50 → (−40,−31)-(40,31); n=1000 → (−106,−106)-(106,106).
- `ports`: body (−40,−40)-(40,40): `port_pos(body, In, 0, 1)==(−40,0)`; `port_pos(body, Out, 0, 1)==(40,0)`; `port_pos(body, Out, 1, 2)` y = −40 + 80*2/3 = 13.3333.

---

## 8. Level of detail and culling (`lod.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Lod { Blob, Dots, Circles }
pub fn pitch_px(zoom: f32) -> f32 { NEURON_PITCH * zoom }
pub fn lod_for_zoom(zoom: f32) -> Lod
pub fn show_index_labels(zoom: f32) -> bool          // pitch_px >= 28
pub fn show_ports(body_screen: Rect) -> bool          // height >= 24
pub fn show_label(body_screen: Rect) -> bool          // width >= 40
pub fn is_visible(body_screen: Rect, clip: Rect) -> bool   // body_screen.expand(2.0).intersects(clip)
pub fn visible_cells(grid: &GridLayout, visible_world: Rect) -> (Range<u32>, Range<u32>)  // (cols, rows), clamped, empty = 0..0
pub fn visible_count(grid: &GridLayout, visible_world: Rect) -> u32  // cells in range that are < size
/// Assign a LOD to each visible population in draw order, honouring the global budget.
pub fn assign_lod(zoom: f32, visible_counts: &[u32]) -> Vec<Lod>
```

Thresholds table (all in egui logical points; HiDPI scaling is applied by egui after this, so thresholds mean the same visual size on any monitor):

| Neuron pitch on screen p = 6·zoom | Zoom range | LOD | What is drawn |
|---|---|---|---|
| p < 3 | zoom < 0.5 | Blob | Rounded rect (corner radius = min(w,h)/2 of body, i.e. a pill), fill = `lerp(kind_fill*0.35, kind_fill, min(1, activity*5))`; focused neuron (if in this pop) as one VERMILLION dot radius 3 px at its grid position |
| 3 ≤ p < 12 | 0.5 ≤ zoom < 2 | Dots | Body rect (fill kind_fill at alpha 40) + one axis-aligned square per visible neuron, side `max(1, 0.6p)` px |
| p ≥ 12 | zoom ≥ 2 | Circles | Body rect + an 8-segment triangle fan per visible neuron, radius `0.35p` px |
| p ≥ 28 | zoom ≥ 4.667 | Circles + index labels | as Circles, plus neuron index text (size 9) under each visible neuron |

Additional rules:
- Ports drawn when `show_ports(body_screen)` or while a link drag is in progress (always draw ports during `DraggingLink`).
- Population name drawn above the body when `show_label(body_screen)`; size shown as "N=100" next to the name.
- Budget: walk visible populations in z-order; keep a running total of `visible_count`; a population whose count would push the total above `NEURON_DRAW_BUDGET` is drawn as Blob (and does not add to the total). No hysteresis (LOD is a pure function of zoom; flicker cannot occur without zoom oscillation).
- Culling: population skipped entirely when `!is_visible`; inside a visible population only `visible_cells` are iterated (O(visible), never O(size)). Links are skipped when the bounding box of their 4 bezier control points (screen) expanded by 6 px does not intersect the clip rect.

Tests (`lod::tests`):
- `lod_thresholds`: zoom 0.25→Blob, 0.5→Dots, 1.999→Dots, 2.0→Circles, 5.0→Circles; `show_index_labels(4.6)==false`, `show_index_labels(4.7)==true`.
- `budget`: `assign_lod(1.0, &[100_000, 40_000, 20_000]) == [Dots, Dots, Blob]`; `assign_lod(0.25, &[10]) == [Blob]`; `assign_lod(3.0, &[10, 10]) == [Circles, Circles]`.
- `visible_cells_quadrant`: grid n=100 at (0,0), visible world rect (0,0)-(100,100) → `(5..10, 5..10)`; `visible_count == 25`.
- `visible_cells_outside`: visible world rect (500,500)-(600,600) → both ranges empty, count 0.
- `visible_count_partial_row`: n=50 at (0,0) (cols 8, rows 7), visible = whole grid → 50 (not 56).
- `culling`: clip (0,0)-(800,600): body screen (−40,−40)-(40,40) visible; (860,260)-(940,340) not visible.
- `ports_labels`: `show_ports(Rect from size (80, 23.9))==false`, `(80,24)==true`; `show_label(width 39.9)==false`.

---

## 9. Links (`links.rs`)

A projection is drawn as one "bundle": a single cubic bezier from the pre population's out port to the post population's in port, width encoding the estimated synapse count. Parallel projections between the same ordered pair (pre, post) fan out.

```rust
pub struct LinkGeom { pub pts: [Pos2; 4] }   // world space
pub fn link_geom(p0: Pos2, p3: Pos2, self_loop: bool, fan_index: usize, fan_count: usize) -> LinkGeom
//  not self loop: d = max(40, |p3.x - p0.x| * 0.5); p1 = p0 + (d, 0); p2 = p3 - (d, 0)
//  self loop:     p1 = p0 + (60, -80); p2 = p3 + (-60, -80)
//  fan: off = (fan_index as f32 - (fan_count as f32 - 1.0)/2.0) * FAN_SPACING;
//       dir = (p3 - p0).normalized() (if length < 1e-3 use (1,0)); perp = (-dir.y, dir.x);
//       p1 += perp*off; p2 += perp*off   (p0 and p3 unchanged)
pub fn cubic_point(pts: &[Pos2; 4], t: f32) -> Pos2        // standard Bernstein form
pub fn flatten(pts: &[Pos2; 4], n: usize) -> Vec<Pos2>      // n+1 points, t = i/n
pub fn dist_point_segment(p: Pos2, a: Pos2, b: Pos2) -> f32
pub fn dist_point_polyline(p: Pos2, poly: &[Pos2]) -> f32
pub fn synapse_estimate(conn: &Connectivity, pre: u32, post: u32) -> u64
//  AllToAll → pre*post; FixedProb(p) → round(p*pre*post); OneToOne → min(pre,post); FixedInDegree(k) → k*post
pub fn link_width_px(n_syn: u64) -> f32   // (1.0 + log10(1 + n)).clamp(1.0, 6.0)
pub fn fan_groups(projs: impl Iterator<Item=(ProjId, PopId, PopId)>) -> BTreeMap<ProjId, (usize, usize)> // (index, count) per ordered (pre,post), index by ProjId order
pub fn is_inhibitory(proj: &Projection, model: &NetworkModel) -> bool
//  conductance synapses: the projection has a param "e_rev" and e_rev < post pop's "v_th" param
//  (fallback -50.0 if the post pop or its v_th is missing). No "e_rev" param → false.
//  Weights are conductances (always >= 0; the engines reject weight < 0), so the sign never decides.
```

Drawing (in `canvas.rs` via `paint.rs`): `CubicBezierShape::from_points_stroke(screen_pts, false, Color32::TRANSPARENT, Stroke::new(width, color))`; arrowhead (filled triangle, 8 px long, 6 px wide, at p3 pointing along p3 − p2) when `!is_inhibitory`; flat bar (8 px perpendicular segment at p3) when `is_inhibitory`; arrow/bar only when the screen chord |p3 − p0| > 30 px. At Circles LOD also draw label text at `cubic_point(0.5)`: `"{conn_short} w={weight}"` where conn_short is `all`, `p=0.1`, `1:1`, `k=10`. Selected link: YELLOW stroke drawn under it with width + 4.

Tests (`links::tests`):
- `straight`: `link_geom((0,0),(100,0),false,0,1).pts == [(0,0),(50,0),(50,0),(100,0)]`; with p3 (30,0): d = 40 → p1 (40,0), p2 (−10,0).
- `self_loop`: `link_geom((40,0),(−40,0),true,0,1).pts == [(40,0),(100,−80),(−100,−80),(−40,0)]`.
- `fan`: `link_geom((0,0),(100,0),false,0,2)` → p1 (50,−4), p2 (50,−4); index 1 → (50,4).
- `distance`: polyline = `flatten(straight (0,0)->(100,0), 24)`; `dist_point_polyline((50,3), ..) ≈ 3.0`. Hit rule check: `3.0 * 1.0 <= LINK_HIT_PX` true; `3.0 * 3.0 <= LINK_HIT_PX` false.
- `cubic_endpoints`: `cubic_point(pts, 0.0) == p0`, `(1.0) == p3`.
- `estimates`: FixedProb(0.1),200,1000 → 20_000; AllToAll,10,10 → 100; OneToOne,50,80 → 50; FixedInDegree(10),_,1000 → 10_000.
- `widths`: `link_width_px(0) == 1.0`; `link_width_px(100) ≈ 3.00432`; `link_width_px(20_000) ≈ 5.30103`; `link_width_px(10u64.pow(9)) == 6.0`.
- `fan_groups_two`: projs [(j1,p1,p2),(j2,p1,p2),(j3,p2,p1)] → j1 (0,2), j2 (1,2), j3 (0,1).
- `inhibitory_by_e_rev`: demo model (§12): j1 and j2 (e_rev 0.0) → false; j3 (e_rev −80.0, post p2 v_th −50.0) → true; after `set_proj_param(j3, "e_rev", -40.0)` → false.

---

## 10. Built-in components (`builtin.rs`) and catalog (`catalog.rs`)

The `dsl` lane is not merged, so the palette uses three hand-built `ComponentIr` values. They are copies of the canonical builtin fixtures of `docs/plans/refengine.md` §5.2 (params, defaults, ranges and units from refengine §3.5; the same as `components/lif.bn`, `poisson.bn`, `exp_cond.bn` in `docs/plans/library.md` §3). The engines run their native BNSS-1 kernels for exactly these ids and validate params against exactly these names, so do not invent, rename, reorder or drop anything. They must have complete didactic halves (CONTRACT: unfinished components are refused by the palette).

`pub fn builtin_components() -> Vec<ComponentIr>` returns, in this order. Common fields: version "0.1.0", differentiable None, solver ExactLinear for all three, `name` = the last segment of the id (`"lif"`, `"poisson"`, `"exp_cond"`). Every ParamDecl has `live: true` (refengine §5.2), `doc` = one line.

1. `bionet.lif`, name "lif", kind Neuron, rung 4, max_dt_ms 0.5.
   params in this canonical order (name, dim, unit_label, default, [min, max]): `tau_m` TIME "ms" 20.0 [1,200]; `c_m` CAPACITANCE "pF" 250.0 [1,10000]; `v_rest` VOLTAGE "mV" −65.0 [−100,0]; `v_reset` VOLTAGE "mV" −70.0 [−100,0]; `v_th` VOLTAGE "mV" −50.0 [−100,20]; `t_ref` TIME "ms" 2.0 [0,50]; `i_e` CURRENT "pA" 0.0 [−5000,5000].
   states: `v` VOLTAGE "mV" init `Expr::Var("v_rest")`.
   ports: In `i_syn` Current; Out `spikes` Spikes.
   odes: `v`: `(v_rest - v)/tau_m + (i_syn + i_e)/c_m` built as `Bin(Add, Bin(Div, Bin(Sub, Var v_rest, Var v), Var tau_m), Bin(Div, Bin(Add, Var i_syn, Var i_e), Var c_m))`.
   events: `When(Ge(Var v, Var v_th))` → `[Assign{v, Var v_reset}, Emit{spikes}, Refractory{Var t_ref}]`.
2. `bionet.poisson`, name "poisson", kind Input, rung 1, max_dt_ms 1.0. params: `rate` RATE "1/ms" default 0.01 (= 10 Hz) [0, 1]. states: none. ports: Out `spikes` Spikes. odes/events empty (Poisson is an engine intrinsic).
3. `bionet.exp_cond`, name "exp_cond", kind Synapse, rung 3, max_dt_ms 0.5. params in order: `tau_syn` TIME "ms" 5.0 [0.1,100]; `e_rev` VOLTAGE "mV" 0.0 [−100,50]. states: `g` CONDUCTANCE "nS" init `Num(0.0)`. ports: In `pre` Spikes; In `v_post` Voltage; Out `i_syn` Current. odes: `g`: `Neg(Var g) / tau_syn` → `Bin(Div, Neg(Var g), Var tau_syn)`. events: `OnPre` → `[AddTo{g, Var w}]`.

Excitation vs inhibition is set by `e_rev` (0 mV excitatory, −80 mV GABA-A-like inhibitory), never by the weight sign: `ProjSpec.weight` is a conductance in nS and the engines reject `weight < 0` (refengine §3.5 `InvalidWeight`). The app never produces a negative weight (inspector range §21).

Didactic text: use the refengine §5.2 "Didactic text" strings verbatim (one_sentence, paragraph, derivation, grounding, references, simplifies, elaborates, misconceptions, experiments, status "useful abstraction") for lif, poisson and exp_cond.

```rust
pub struct Catalog { comps: Vec<ComponentIr> }           // order = insertion order
impl Catalog {
  pub fn new(comps: Vec<ComponentIr>) -> Self
  pub fn builtin() -> Self                               // Catalog::new(builtin_components())
  pub fn get(&self, id: &str) -> Option<&ComponentIr>
  pub fn all(&self) -> &[ComponentIr]
  pub fn population_kinds(&self) -> impl Iterator<Item=&ComponentIr>  // kind Neuron | Input
  pub fn synapses(&self) -> impl Iterator<Item=&ComponentIr>          // kind Synapse
  pub fn port(&self, comp: &str, name: &str) -> Option<&PortDecl>
  pub fn ports(&self, comp: &str, dir: PortDir) -> Vec<&PortDecl>      // declaration order
  pub fn first_probe_state(&self, comp: &str) -> Option<&str>           // first StateDecl name
}
pub fn missing_didactic(d: &Didactic) -> Vec<&'static str>
// checks in this order, returns names of empty ones: "one_sentence","paragraph","derivation","grounding","references","status"
pub fn is_finished(d: &Didactic) -> bool { missing_didactic(d).is_empty() }
```

Tests (`catalog::tests`): `builtin_all_finished` (every builtin has `is_finished`); `missing_lists_fields` (`Didactic::default()` → all 6 names in order); `ports_lookup` (`ports("bionet.lif", In)` names == ["i_syn"], `port("bionet.exp_cond","i_syn").ty == Current`; `ports("bionet.exp_cond", In)` names == ["pre","v_post"]); `kinds` (population_kinds ids == ["bionet.lif","bionet.poisson"], synapses ids == ["bionet.exp_cond"]); `probe_state` (lif → Some("v"), poisson → None); `builtin_canonical` (lif param names == ["tau_m","c_m","v_rest","v_reset","v_th","t_ref","i_e"] with defaults [20,250,−65,−70,−50,2,0]; poisson `rate` default 0.01, unit_label "1/ms"; exp_cond param names == ["tau_syn","e_rev"] with defaults [5,0]; every ParamDecl `live == true`; every solver ExactLinear).

---

## 11. Snapping (`snap.rs`)

Rule (exact, follows CONTRACT "links require equal types; conversions are adapter components"): a projection goes pre out-port → synapse component → post in-port. Projections carry spikes: the pre port type must be `Spikes`. A synapse component S accepts those spikes iff `S.kind == Kind::Synapse` and S has an event rule with trigger `OnPre` (spike delivery is the engine's job; S does NOT need an In port of the pre port's type, and its other In ports such as exp_cond's `v_post: Voltage` are wired by the engine). S must have exactly one Out port, and that port's type must equal the post port type. The link is legal iff src is Spikes and such an S exists. Preferred synapse (chosen in the palette combo) is tried first, then catalog order.

```rust
#[derive(Clone, Debug, PartialEq, Eq)] pub struct PortRef { pub pop: PopId, pub port: String, pub dir: PortDir }
#[derive(Clone, Debug, PartialEq)] pub enum SnapTarget { Valid { to: PortRef, synapse: String }, Invalid { to: PortRef, reason: String } }
pub fn choose_synapse(catalog: &Catalog, preferred: &str, src: PortType, dst: PortType) -> Result<String, String>
//  candidates: Kind::Synapse, ≥1 event with Trigger::OnPre, exactly one Out port, out.ty == dst; requires src == Spikes
//  Err text exactly (for src != Spikes too): format!("no synapse converts {:?} to {:?}", src, dst)
pub fn evaluate(catalog: &Catalog, model: &NetworkModel, preferred: &str, from: &PortRef, to: &PortRef) -> SnapTarget
pub fn nearest_in_port(model: &NetworkModel, catalog: &Catalog, view: &ViewTransform, origin: Pos2, cursor: Pos2) -> Option<(PortRef, f32)>
//  all In ports of all pops (self included: recurrent projections are allowed), screen distance <= SNAP_RADIUS_PX, nearest wins, ties → lower PopId
pub fn snap(model, catalog, view, origin, preferred, from: &PortRef, cursor: Pos2) -> Option<SnapTarget>
```

Tests (`snap::tests`, model built with `NetworkModel::demo()` from §12 plus extra pops as needed):
- `lif_to_lif_valid`: `choose_synapse(builtin, "bionet.exp_cond", Spikes, Current) == Ok("bionet.exp_cond")` (its In ports `pre`/`v_post` play no part in the check).
- `preferred_fallback`: `choose_synapse(builtin, "does.not.exist", Spikes, Current) == Ok("bionet.exp_cond")`.
- `invalid_reason`: catalog = builtin + a test component `test.vclamp` (kind Neuron, In port `v_cmd: Voltage`); `choose_synapse(.., Spikes, Voltage) == Err("no synapse converts Spikes to Voltage")`.
- `non_spike_source`: `choose_synapse(builtin, "bionet.exp_cond", Voltage, Current) == Err("no synapse converts Voltage to Current")`.
- `skips_bad_synapses`: catalog = builtin with two test synapses inserted before exp_cond: `test.no_onpre` (Kind Synapse, Out `i: Current`, no events) and `test.two_out` (Kind Synapse, OnPre rule, Out `a: Current` and Out `b: Current`); `choose_synapse(.., "test.no_onpre", Spikes, Current) == Ok("bionet.exp_cond")`; same with preferred "test.two_out".
- `nearest_port`: demo model at view default, origin (0,0): cursor exactly at the LIF E pop's In port screen pos + (10,0) → returns that port with distance 10; cursor 30 px away from every port → None.
- `snap_valid_from_poisson`: from Poisson out `spikes` to LIF in `i_syn` → `Valid{synapse: "bionet.exp_cond"}`.

---

## 12. Network model (`model.rs`)

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct Population { pub id: PopId, pub name: String, pub component: String, pub size: u32, pub pos: Pos2 /* world centre */, pub params: Vec<(String, f64)> /* ParamDecl order */ }
#[derive(Clone, Debug)]
pub struct Projection { pub id: ProjId, pub pre: PopId, pub post: PopId, pub pre_port: String, pub post_port: String, pub synapse: String, pub conn: Connectivity, pub weight: f64, pub delay_ms: f64, pub params: Vec<(String, f64)> }
#[derive(Clone, Debug)]
pub struct NetworkModel { pub pops: BTreeMap<PopId, Population>, pub projs: BTreeMap<ProjId, Projection>, pub z_order: Vec<PopId>, pub dt_ms: f64, pub seed: u64, pub alloc: IdAllocator }
impl NetworkModel {
  pub fn new() -> Self                                        // empty, dt 0.1, seed 42
  pub fn add_pop(&mut self, catalog: &Catalog, component: &str, pos: Pos2) -> Option<PopId>
     // None if component unknown, not Neuron/Input, or !is_finished. size: Neuron 100, Input 50.
     // name = format!("{} {}", ir.name, id.0). params = all ParamDecl defaults in order. Pushed to z_order end.
  pub fn add_proj(&mut self, catalog: &Catalog, from: &PortRef, to: &PortRef, synapse: &str) -> ProjId
     // conn FixedProb(0.1), weight 1.0, delay_ms 1.5, params = synapse ParamDecl defaults
  pub fn remove_pop(&mut self, id: PopId)                     // also removes its projections and z_order entry
  pub fn remove_proj(&mut self, id: ProjId)
  pub fn proj_param(&self, proj: ProjId, name: &str) -> Option<f64>
  pub fn set_proj_param(&mut self, proj: ProjId, name: &str, v: f64)
  pub fn bring_to_front(&mut self, id: PopId)
  pub fn param(&self, pop: PopId, name: &str) -> Option<f64>
  pub fn set_param(&mut self, pop: PopId, name: &str, v: f64)
  pub fn bounds(&self) -> Option<Rect>                         // union of body rects
  pub fn row_offsets(&self) -> Vec<(PopId, u32, u32)>          // (id, first_row, size) in BTreeMap order
  pub fn to_spec(&self) -> NetworkSpec                         // pops in BTreeMap order with engine ids; projs in BTreeMap order
  pub fn structure_hash(&self, catalog: &Catalog) -> u64
     // std DefaultHasher over: dt_ms bits, seed, for each pop (id, component, size, non-live params name+bits),
     // for each proj (id, pre, post, synapse, conn variant + value bits, weight bits, delay bits, params).
     // Excludes: names, positions, z_order, live params.
  pub fn demo(catalog: &Catalog) -> Self
     // Poisson "Input" size 200 at (-300, 0); LIF "E" size 1000 at (0, 0); LIF "I" size 250 at (300, 0)
     // (sizes set after add_pop), projections: Input→E, E→I, I→E, all synapse exp_cond, ports spikes→i_syn,
     // default weight 1.0 except I→E weight 2.0 (always positive) with set_proj_param(j3, "e_rev", -80.0) (inhibitory).
     // Resulting ids: p1 Input, p2 E, p3 I; j1, j2, j3.
}
```

`Connectivity` in `bionet-proto` has no `PartialEq`; compare by `match` when needed.

Tests (`model::tests`):
- `add_pop_defaults`: `add_pop(builtin, "bionet.lif", (0,0))` → PopId(1), size 100, name "lif 1", params.len() == 7, params[0] == ("tau_m", 20.0), params[6] == ("i_e", 0.0), z_order == [p1]; `add_pop(.., "bionet.exp_cond", ..) == None`; `add_pop(.., "nope", ..) == None`.
- `remove_cascades`: demo; `remove_pop(PopId(3))` → projs left == [j1]; z_order == [p1, p2].
- `to_spec_demo`: demo `to_spec()`: pops ids ["p1","p2","p3"], sizes [200,1000,250], components ["bionet.poisson","bionet.lif","bionet.lif"]; projs ids ["j1","j2","j3"], j3.pre "p3", j3.post "p2", j3.weight 2.0, j3.params == [("tau_syn", 5.0), ("e_rev", -80.0)], j1.params == [("tau_syn", 5.0), ("e_rev", 0.0)], every weight ≥ 0, synapse "bionet.exp_cond", delay 1.5; dt 0.1; seed 42.
- `hash_sensitivity`: h0 = demo hash; moving p2 and renaming it → same hash; `set_param(p2, "tau_m", 30.0)` (live) → same; `set_param(p2, "c_m", 300.0)` (also live in the builtins) → same; size change → different; adding a projection → different; `set_proj_param(j3, "e_rev", -70.0)` → different (projection params are hashed).
- `hash_nonlive`: catalog = builtin with lif's `c_m` decl changed to `live: false`; demo from that catalog; `set_param(p2, "c_m", 300.0)` → different hash.
- `row_offsets_demo`: [(p1,0,200),(p2,200,1000),(p3,1200,250)].
- `bring_to_front`: z [p1,p2,p3] → bring_to_front(p1) → [p2,p3,p1].

---

## 13. Hit testing (`hit.rs`)

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum Hit { Port(PortRef), Neuron(NeuronRef), Pop(PopId), Link(ProjId), Background }
pub struct Scene<'a> { pub model: &'a NetworkModel, pub catalog: &'a Catalog, pub view: &'a ViewTransform, pub origin: Pos2, pub clip: Rect, pub preferred_synapse: &'a str }
pub fn hit_test(scene: &Scene, screen: Pos2) -> Hit
pub fn pops_in_rect(model: &NetworkModel, world: Rect) -> Vec<PopId>   // body rect intersects (not contains), BTreeMap order
```

Algorithm for `hit_test` (first match wins):
1. Ports: iterate pops in reverse z-order; skip culled pops; only when `show_ports(body_screen)`. For each port (In and Out) compute screen pos; hit if screen distance ≤ `PORT_HIT_PX`. Ports are tested before bodies because they sit on the body edge.
2. Pop bodies in reverse z-order: if world point inside `body_rect`: if `lod_for_zoom(zoom) != Blob` and `grid.cell_at(w)` is `Some(i)` → `Neuron(NeuronRef{pop, i})`; else `Pop(pop)`. (Budget-downgraded Blob pops still hit-test neurons; acceptable.)
3. Links in reverse ProjId order: `dist_point_polyline(world, flatten(geom, LINK_SAMPLES)) * zoom ≤ LINK_HIT_PX` → `Link(id)`.
4. `Background`.

`impl SceneQuery for Scene` (trait in §15).

Tests (`hit::tests`): model with one LIF pop n=100 at (0,0) (p1), view default, origin (0,0), clip (−1000,−1000)-(1000,1000):
- zoom 1: `(−27,−27)` → Neuron(p1,0); `(−21,−27)` → Neuron(p1,1); `(35,0)` → Pop(p1); `(−44,0)` → Port(p1,"i_syn",In); `(47,0)` → Port(p1,"spikes",Out); `(200,200)` → Background.
- zoom 0.25 (view.zoom = 0.25, offset 0): screen `(−6.75,−6.75)` (world (−27,−27)) → Pop(p1) (Blob LOD, and body screen height 20 < 24 so no ports).
- link: demo-like model with pops p1 at (0,0) and p2 at (300,0) and projection p1→p2: screen point at `cubic_point(geom, 0.5)` + (0,3) → Link(j1); + (0,10) → Background.
- z-order: two overlapping pops p1 at (0,0) and p2 at (20,0), both size 1 (no neuron cell at (10,0)? use a point inside both bodies but outside both grids, e.g. (10,25)) → Pop(p2); after `bring_to_front(p1)` → Pop(p1).
- `pops_in_rect`: demo, world rect (−350,−50)-(−250,50) → [p1]; rect (−10,−10)-(10,10) → [p2]; rect (−400,−200)-(400,200) → [p1,p2,p3].

---

## 14. Selection and probes (`selection.rs`)

```rust
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection { pub items: BTreeSet<SelItem>, pub focus: Option<NeuronRef> }
impl Selection {
  pub fn select_only(&mut self, it: SelItem); pub fn toggle(&mut self, it: SelItem); pub fn add(&mut self, it: SelItem);
  pub fn clear(&mut self)                 // clears items, keeps focus
  pub fn pops(&self) -> Vec<PopId>; pub fn projs(&self) -> Vec<ProjId>;
  pub fn contains(&self, it: SelItem) -> bool
  pub fn single_pop(&self) -> Option<PopId>; pub fn single_proj(&self) -> Option<ProjId>
  pub fn prune(&mut self, model: &NetworkModel)   // drop items/focus that no longer exist (focus also dropped if index >= size)
}
#[derive(Clone, Debug, Default)]
pub struct ProbeSet { pub mru: Vec<NeuronRef> /* front = most recent */, pub sent: BTreeMap<PopId, Vec<u32>> }
impl ProbeSet {
  pub fn touch(&mut self, n: NeuronRef)          // move/insert to front, truncate to MAX_PROBES
  pub fn desired(&self, model: &NetworkModel, catalog: &Catalog) -> BTreeMap<PopId, Vec<u32>>
     // only pops whose component has a probe state; indices sorted ascending, deduped
  pub fn diff(&self, desired: &BTreeMap<PopId, Vec<u32>>) -> Vec<(PopId, Vec<u32>)>
     // entries whose list differs from `sent`, plus pops in `sent` missing from desired → empty Vec; BTreeMap order
  pub fn mark_sent(&mut self, d: &BTreeMap<PopId, Vec<u32>>)
  pub fn prune(&mut self, model: &NetworkModel)
}
```

Linked selection: `Selection::focus` is the one "selected neuron". Setting it (from canvas click, raster click, or trace click) always also does `select_only(SelItem::Pop(focus.pop))` and `probes.touch(focus)`. Canvas, raster and voltage plot all read `selection.focus` when drawing (VERMILLION ring / horizontal band + larger markers / thick opaque trace).

Tests: `toggle` (toggle p1 twice → empty); `probe_mru` (touch 10 distinct neurons → mru len 8, front = last touched; touching an existing one moves it to front without growing); `probe_desired_diff` (demo; touch p2#5, p2#3, p1#0 → desired {p2: [3,5]} (p1 is Poisson: no state); diff vs empty sent → [(p2,[3,5])]; mark_sent; touch p2#3 again → diff empty; remove p2 from model then prune → desired {} → diff [(p2, [])]); `prune_focus` (focus p3#249, set p3 size 100, prune → focus None).

---

## 15. Interaction state machine (`interaction.rs`)

Pure: no egui context access. `canvas.rs` converts egui input into `CanvasInput` and calls `step`.

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mods { pub shift: bool, pub command: bool, pub alt: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum PanButton { Middle, Secondary, AltPrimary }
#[derive(Clone, Debug, Default)]
pub struct CanvasInput {
  pub pointer: Option<Pos2>,       // screen; None when pointer left the window
  pub over_canvas: bool,           // response.contains_pointer()
  pub primary_pressed: bool, pub primary_released: bool,
  pub middle_pressed: bool, pub middle_released: bool,
  pub secondary_pressed: bool, pub secondary_released: bool,
  pub scroll_y: f32,               // smooth_scroll_delta.y, only when over_canvas, else 0
  pub zoom_factor: f32,            // zoom_delta(), 1.0 when none or !over_canvas
  pub mods: Mods,
  pub escape: bool,                // set by app when the Escape shortcut fired this frame
}
pub trait SceneQuery {
  fn origin(&self) -> Pos2;
  fn zoom(&self) -> f32;
  fn s2w(&self, s: Pos2) -> Pos2;
  fn hit(&self, s: Pos2) -> Hit;
  fn snap(&self, from: &PortRef, s: Pos2) -> Option<SnapTarget>;
  fn pops_in_rect(&self, world: Rect) -> Vec<PopId>;
  fn selected_pops(&self) -> Vec<PopId>;
  fn is_selected(&self, it: SelItem) -> bool;
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum InteractionState {
  #[default] Idle,
  PressedOnItem { press_screen: Pos2, hit: Hit, additive: bool },
  DraggingPops { ids: Vec<PopId>, last_screen: Pos2, total_world: Vec2 },
  Panning { last_screen: Pos2, button: PanButton },
  BoxSelecting { start_world: Pos2, current_world: Pos2, additive: bool, start_screen: Pos2 },
  DraggingLink { from: PortRef, cursor_screen: Pos2, snap: Option<SnapTarget> },
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
  SelectOnly(SelItem), ToggleSelect(SelItem), ClearSelection,
  SetSelection { pops: Vec<PopId>, additive: bool },
  FocusNeuron(NeuronRef),
  BringToFront(PopId),
  MovePops { ids: Vec<PopId>, delta_world: Vec2 },
  CommitMove { ids: Vec<PopId>, total_world: Vec2 },     // hook for undo (doc lane); apply = no-op
  Pan(Vec2), ZoomAt { anchor: Pos2, factor: f32 },
  CreateProjection { from: PortRef, to: PortRef, synapse: String },
  RejectLink { reason: String },
}
pub fn step(state: &mut InteractionState, input: &CanvasInput, scene: &dyn SceneQuery) -> Vec<Action>
pub fn last_pointer(state: &InteractionState) -> Option<Pos2>   // for releases while pointer is None
```

Processing order inside `step`:
1. Zoom (any state): if `input.over_canvas` and pointer is Some: `factor = input.zoom_factor * (input.scroll_y * WHEEL_ZOOM_K).exp()`; if `(factor - 1.0).abs() > 1e-6` push `ZoomAt { anchor: pointer, factor }`. (Plain wheel and two-finger trackpad scroll zoom; ctrl/cmd+wheel and pinch arrive in `zoom_factor`.)
2. Let `p = input.pointer.or(last_pointer(state))`. If `p` is None, return.
3. State transitions per the table. Movement since press uses screen distance. World deltas during drags are `screen_delta / scene.zoom()`, using the zoom as passed in. `step` never mutates the view; the `ZoomAt` action is applied after `step` returns. During a simultaneous zoom and drag this drifts by at most one frame, which is acceptable.

Transition table (`p` = pointer screen pos, `w` = `scene.s2w(p)`, `moved` = `|p − press_screen| ≥ DRAG_THRESHOLD_PX`, `additive` = `mods.shift || mods.command`):

| From | Condition (checked top to bottom) | To | Actions emitted |
|---|---|---|---|
| Idle | `escape` | Idle | ClearSelection |
| Idle | `over_canvas && middle_pressed` | Panning{p, Middle} | – |
| Idle | `over_canvas && secondary_pressed` | Panning{p, Secondary} | – |
| Idle | `over_canvas && primary_pressed && mods.alt` | Panning{p, AltPrimary} | – |
| Idle | `over_canvas && primary_pressed`, hit = Port{dir: Out} | DraggingLink{from, p, snap: scene.snap(from,p)} | – |
| Idle | `over_canvas && primary_pressed`, hit = Port{dir: In, pop} | PressedOnItem{p, Hit::Pop(pop), additive} | – |
| Idle | `over_canvas && primary_pressed`, hit = Pop / Neuron / Link | PressedOnItem{p, hit, additive} | – |
| Idle | `over_canvas && primary_pressed`, hit = Background | BoxSelecting{w, w, additive, p} | – |
| PressedOnItem | `escape` | Idle | – |
| PressedOnItem | `primary_released` (any movement < threshold) | Idle | Click (see below) |
| PressedOnItem | `moved`, hit = Pop(x) or Neuron(n) (x = n.pop) | DraggingPops{ids, p, delta} | if `!is_selected(Pop x)`: additive ? ToggleSelect(Pop x) : SelectOnly(Pop x); BringToFront(x); MovePops{ids, (p − press)/zoom}. `ids` = `selected_pops()` plus x if it was just added (if it was just SelectOnly'd: `[x]`), sorted ascending |
| PressedOnItem | `moved`, hit = Link | BoxSelecting{start_world: s2w(press), current_world: w, additive, start_screen: press} | – |
| DraggingPops | `escape` | Idle | MovePops{ids, −total_world} |
| DraggingPops | `primary_released` | Idle | CommitMove{ids, total_world} |
| DraggingPops | pointer moved (p ≠ last) | same, last=p, total += d | MovePops{ids, d = (p − last)/zoom} |
| Panning | the starting button released (Middle→middle_released, Secondary→secondary_released, AltPrimary→primary_released) | Idle | – |
| Panning | p ≠ last | same, last=p | Pan(p − last) |
| BoxSelecting | `escape` | Idle | – |
| BoxSelecting | `primary_released` | Idle | if box screen size < threshold on both axes: (additive ? nothing : ClearSelection); else SetSelection{pops: pops_in_rect(Rect::from_two_pos(start_world, w)), additive} |
| BoxSelecting | otherwise | same, current_world = w | – |
| DraggingLink | `escape` | Idle | – |
| DraggingLink | `primary_released` | Idle | snap Valid → CreateProjection{from, to, synapse}; Invalid → RejectLink{reason}; None → – |
| DraggingLink | otherwise | same, cursor = p, snap = scene.snap(from, p) | – |

Click (PressedOnItem released): for `Pop(x)`: additive ? ToggleSelect(Pop x) : SelectOnly(Pop x); then BringToFront(x). For `Neuron(n)`: SelectOnly(Pop n.pop), FocusNeuron(n), BringToFront(n.pop) (additive ignored for neurons). For `Link(j)`: additive ? ToggleSelect(Proj j) : SelectOnly(Proj j).

Release events while in Idle are ignored. A press while not `over_canvas` is ignored (palette drags, panel resizes, popups).

Tests (`interaction::tests`) use `FakeScene { zoom: f32, hits: Vec<(Rect, Hit)> /* first containing rect wins, else Background */, selected: BTreeSet<SelItem>, rect_result: Vec<PopId>, snap_result: Option<SnapTarget> }` with origin (0,0) and `s2w(s) = s / zoom`. Helper `inp()` returns a default CanvasInput with `over_canvas: true, zoom_factor: 1.0`.
1. `click_pop`: hits [(rect around (100,100) r=20, Pop(p1))]; press at (100,100) → state PressedOnItem, actions []; release at (101,100) → actions `[SelectOnly(Pop p1), BringToFront(p1)]`, state Idle.
2. `drag_pop_unselected_zoom2`: zoom 2; press (100,100) on Pop(p1); move to (110,100) → `[SelectOnly(Pop p1), BringToFront(p1), MovePops{[p1], (5,0)}]`, state DraggingPops; move (120,100) → `[MovePops{[p1], (5,0)}]`; release → `[CommitMove{[p1], (10,0)}]`.
3. `drag_multi_selected`: selected {Pop p1, Pop p2}; press on Pop(p2), move (+10,0) at zoom 1 → `[BringToFront(p2), MovePops{[p1,p2], (10,0)}]`.
4. `box_select`: press (10,10) on Background → BoxSelecting{start_world (10,10)}; move (200,150); release at (200,150) with rect_result [p2,p3] → `[SetSelection{pops: [p2,p3], additive: false}]`.
5. `tiny_box_clears`: press and release at (10,10) on Background → `[ClearSelection]`; same with shift → `[]`.
6. `escape_reverts_drag`: press (100,100) Pop(p1), move (140,100) → MovePops (40,0) (plus select/front); then input with `escape: true` → `[MovePops{[p1], (−40,0)}]`, Idle.
7. `link_valid`: hits [(rect at (50,50) r=8, Port(PortRef{p1,"spikes",Out}))], snap_result Valid{to: PortRef{p2,"i_syn",In}, synapse "bionet.exp_cond"}; press (50,50) → state DraggingLink; move (300,100) → state's snap == Some(Valid..); release → `[CreateProjection{from: p1/spikes/Out, to: p2/i_syn/In, synapse: "bionet.exp_cond"}]`.
8. `link_invalid`: snap_result Invalid{reason: "no synapse converts Spikes to Voltage"} → release → `[RejectLink{reason: "no synapse converts Spikes to Voltage"}]`.
9. `pan_secondary`: secondary_pressed at (50,50) → Panning; move (70,40) → `[Pan((20,−10))]`; secondary_released → Idle, `[]`.
10. `wheel_zoom`: Idle, pointer (400,300), scroll_y 100 → `[ZoomAt{anchor (400,300), factor ≈ 1.161834}]`; scroll with `over_canvas: false` → `[]`.
11. `shift_click_toggles`: shift press/release on Pop(p1) → `[ToggleSelect(Pop p1), BringToFront(p1)]`.
12. `click_neuron`: hit Neuron(p2#7) → release → `[SelectOnly(Pop p2), FocusNeuron(p2#7), BringToFront(p2)]`.
13. `press_outside_canvas`: `over_canvas: false`, primary_pressed → state Idle, `[]`.
14. `in_port_is_body`: hit Port(PortRef{p1,"i_syn",In}) press/release → `[SelectOnly(Pop p1), BringToFront(p1)]`.
15. `click_link`: hit Link(j1) → `[SelectOnly(Proj j1)]`.
16. `release_without_pointer`: DraggingPops, input pointer None + primary_released → `[CommitMove{..}]` using last_screen.

---

## 16. Applying actions (`apply.rs`)

```rust
pub struct ApplyCtx<'a> { pub catalog: &'a Catalog, pub origin: Pos2 }
#[derive(Debug, Default, PartialEq)] pub struct ApplyOutcome { pub structural_change: bool, pub focus_changed: Option<NeuronRef>, pub toast: Option<String> }
pub fn apply_actions(actions: &[Action], model: &mut NetworkModel, sel: &mut Selection, probes: &mut ProbeSet, view: &mut ViewTransform, ctx: &ApplyCtx) -> ApplyOutcome
```

Semantics: SelectOnly/ToggleSelect/ClearSelection/SetSelection (additive → union; else replace; SetSelection selects pops only) on `sel`; FocusNeuron → `sel.focus = Some(n)`, `sel.select_only(Pop n.pop)`, `probes.touch(n)`, outcome.focus_changed; BringToFront → model; MovePops → add delta to each pop pos (positions are not structural); CommitMove → nothing; Pan → view.pan; ZoomAt → view.zoom_at(ctx.origin, anchor, factor); CreateProjection → `model.add_proj(..)`, select_only(Proj new), structural_change = true; RejectLink → toast = Some(reason).

Tests: `apply_move` (demo, MovePops{[p2], (5,5)} → p2.pos == (5,5), structural false); `apply_create_proj` (demo, CreateProjection p1→p3 → projs len 4, selection == {Proj j4}, structural true); `apply_focus` (FocusNeuron(p2#3) → focus Some, items {Pop p2}, probes.mru[0] == p2#3); `apply_reject_toast`; `apply_set_selection_additive` (sel {Pop p1}, SetSelection{[p2], additive true} → {p1,p2}; additive false → {p2}).

---

## 17. Engine access (`engine.rs`)

The host lane will export the client; until merged, this crate defines the trait itself with this exact shape:

```rust
/// Non-blocking engine connection. `send` never blocks (implementations queue); failures surface later as
/// `Event::Error` from `try_recv`. `try_recv` returns immediately.
pub trait EngineClient {
    fn send(&mut self, cmd: Command);
    fn try_recv(&mut self) -> Option<Event>;
    /// true (default): the app sends `Hello` itself and waits for `Ready` (MockEngine).
    /// false: the client performs the handshake (host's ProcessClient); the app must never send `Hello`.
    fn wants_hello(&self) -> bool { true }
}
```

The host lane's real trait (`docs/plans/host.md` §2.3) differs: `send` returns `Result<(), HostError>`, `try_recv` returns `Option<HostEvent>`, the host performs the Hello/Ready handshake itself (its handshake consumes the engine's `Ready`, so the app never sees an `Event::Ready`), and `wire::validate_command` rejects `Hello` with `InvalidCommand("Hello is sent by the host")`. The integration is a small adapter newtype, written when the host merges (not in this lane; this crate must not depend on `bionet-host`). Its exact behaviour, recorded in NEEDS.md:

```rust
// Integration sketch only (do not write in this lane):
pub struct HostAdapter { inner: Box<dyn bionet_host::EngineClient>, pending: VecDeque<Event>, announced_ready: bool }
impl EngineClient for HostAdapter {
    fn wants_hello(&self) -> bool { false }
    fn send(&mut self, cmd: Command) {
        // Hello is never forwarded (defensive: the app does not send it when wants_hello() == false).
        // Err(e) from inner.send → pending.push_back(Event::Error{code: "host_send".into(), message: e.to_string()}).
    }
    fn try_recv(&mut self) -> Option<Event> {
        // 1) pending first. 2) if !announced_ready and inner.engine_info() is Some(info): announced_ready = true,
        //    return Event::Ready{protocol: info.protocol, engine: info.engine, engine_version: info.engine_version}.
        // 3) map inner.try_recv():
        //    HostEvent::Engine(ev)                → Some(ev)
        //    HostEvent::State(ConnState::Ready)   → synthetic Event::Ready from engine_info() (sets announced_ready)
        //    HostEvent::EngineLost(e) | Failed(e) → Event::Error{code: "fatal", message: e.to_string()} (→ EngineStatus::Failed);
        //                                           EngineLost also sets announced_ready = false so the Ready after a
        //                                           successful restart is announced again
        //    State(other), Restarted, Log, Warning → skipped (eprintln for Warning), loop to the next event
    }
}
```

So the app maps `HostEvent::State(Ready)` / `engine_info()` to `EngineStatus::Ready` and `HostEvent::Failed` / `EngineLost` to `EngineStatus::Failed`, using only the existing `on_event` rules below.

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum EngineStatus { Disconnected, Handshaking, Ready,
    Building { prev: Option<(u64, u64)> /* None = was Ready; Some((neurons, synapses)) = was Built */ },
    Built { neurons: u64, synapses: u64 }, Failed(String) }
pub fn on_event(status: &EngineStatus, ev: &Event) -> EngineStatus
// Ready{protocol} == PROTOCOL_VERSION → Ready; != → Failed(format!("protocol mismatch: engine {p}, app {PROTOCOL_VERSION}"))
// Built{neurons, synapses, ..} → Built{..}; Error{code: "fatal", message} → Failed(message);
// any other Error while Building{prev} → back to the previous state: prev None → Ready, Some((n, s)) → Built{n, s}
//   (a failed Build leaves the engine's old network in place: julia-engine §3.3 "old network discarded only on success");
// everything else → unchanged
pub fn on_command(status: &EngineStatus, cmd: &Command) -> EngineStatus
// Hello → Handshaking (from Disconnected only); Build(_) from Ready → Building{prev: None},
// from Built{n, s} → Building{prev: Some((n, s))}, from Building{..} → unchanged; others unchanged
pub fn build_commands(model: &NetworkModel, catalog: &Catalog, loaded: &BTreeSet<String>) -> Vec<Command>
// LoadComponent(ir) for each component id used by pops and projs (synapses) and not in `loaded`,
// sorted by id ascending, then Build(model.to_spec())
pub fn probe_commands(diff: &[(PopId, Vec<u32>)], model: &NetworkModel, catalog: &Catalog) -> Vec<Command>
// Probe{pop: id.engine_id(), state: first_probe_state, neurons}; pops removed from the model are skipped
pub fn probe_key(pop: PopId, state: &str) -> String   // format!("{}.{}", pop.engine_id(), state), e.g. "p2.v"
```

Tests: `status_handshake` (Handshaking + Ready{1,..} → Ready; Ready{2,..} → Failed("protocol mismatch: engine 2, app 1")); `status_build` (Ready + on_command Build → Building{prev: None}; + Built{neurons 1450, synapses 5, bytes 0} → Built{1450, 5}); `status_build_error` (Ready + Build → Building{prev: None}; + Error{code "build_failed"} → Ready; Built{10, 2} + Build → Building{prev: Some((10, 2))}; + Error{code "unknown_component"} → Built{10, 2}; Building{prev: None} + Error{code "fatal", message "x"} → Failed("x"); Ready + Error{code "unknown_pop"} → Ready); `status_fatal`; `build_commands_demo` (demo, loaded empty → 4 commands: LoadComponent ids ["bionet.exp_cond","bionet.lif","bionet.poisson"] then Build with 3 pops; loaded = {"bionet.lif"} → 3 commands); `probe_key_format` ("p2.v").

---

## 18. Mock engine (`mock.rs`, feature `mock`)

In-process, single-threaded, deterministic, with an injectable clock. No threads: frames are generated lazily inside `try_recv`.

```rust
pub trait MockClock { fn now_ms(&self) -> f64; }
pub struct SystemClock { start: std::time::Instant }    // now_ms = start.elapsed() in ms
#[derive(Clone)] pub struct ManualClock(pub Rc<Cell<f64>>);   // tests/headless advance it explicitly
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
pub fn uniform(seed: u64, pop: u32, idx: u32, step: u64, stream: u64) -> f64
// splitmix64(seed ^ (stream << 56) ^ ((pop as u64) << 40) ^ ((idx as u64) << 20) ^ step) as f64 / 2^64
pub struct MockEngine { clock: Box<dyn MockClock>, outbox: VecDeque<Event>, comps: BTreeMap<String, ComponentIr>,
    spec: Option<NetworkSpec>, state: Option<SimState>, running: bool, speed: f64, last_ms: f64, due: f64,
    step: u64, probes: BTreeMap<String /* pop engine id */, (String /* state */, Vec<u32>)>, shutdown: bool }
impl MockEngine { pub fn new(clock: Box<dyn MockClock>) -> Self }
impl EngineClient for MockEngine { .. }
```

Command handling (`send`):
- `Hello{protocol}` → push `Ready{protocol: PROTOCOL_VERSION, engine: "mock".into(), engine_version: env!("CARGO_PKG_VERSION").into()}`.
- `LoadComponent(ir)` → store; push `ComponentLoaded{id, hash: format!("{:016x}", splitmix64(fnv1a64(id))), compile_ms: 0.0}` (write `fnv1a64` locally: offset 0xcbf29ce484222325, prime 0x100000001b3).
- `Build(spec)` → every pop/proj component must be loaded, else push `Error{code: "unknown_component", message: id}` and return. Every `ProjSpec.weight` must be finite and ≥ 0, else push `Error{code: "build_failed", message: format!("projection {id}: weight must be >= 0")}` and return (same rule as the real engines). Init SimState (per pop: `v: Vec<f64>` = v_rest param, `refr: Vec<u32>` = 0; per pop `last_spikes: Vec<u32>`), step = 0, running = false. Push `Built{neurons: Σsize, synapses: Σ synapse_estimate, bytes: Σsize * 16}`.
- `Run{speed}` → if not built push `Error{code: "not_built", ..}`; else running = true, speed, last_ms = clock.now_ms(), due = 0.
- `Pause` → running = false.
- `Step{steps}` → if built: simulate `steps` steps now, pushing a Frame for each.
- `SetParam{pop, name, value}` → find the pop's component; if the ParamDecl is not `live` push `Error{code: "param_not_live", message: name}` (julia-engine §13.1 code); else update the pop param in the stored spec.
- `Probe{pop, state, neurons}` → store (empty neurons removes the entry).
- `Checkpoint` → ignored.
- `Seek{step: target}` → if not built push `Error{code: "not_built", ..}`. If Σsize × target > 50_000_000 push `Error{code: "seek_failed", message: "seek too far"}` and do nothing. Else running = false (the engine pauses on Seek), re-init SimState and simulate `target` steps silently (no frames, no Stats), step = target, then push the acknowledgement `Frame{step: target, t_ms: target as f64 * dt, spikes: vec![], probes}` (probes = current values of the stored probes, as in a normal frame). Same shape as julia-engine §10.4: the Seek Frame always has empty spikes.
- `Shutdown` → shutdown = true; afterwards `try_recv` returns None.

`try_recv`: if outbox empty and running: `now = clock.now_ms(); elapsed = now − last_ms; last_ms = now; due += if speed == 0.0 { MOCK_MAX_STEPS_PER_PUMP as f64 } else { elapsed * speed / dt }; n = min(floor(due), MOCK_MAX_STEPS_PER_PUMP); due −= n;` simulate n steps pushing frames; every time `step % 100 == 0` also push `Stats{ns_per_neuron_step: 0.0, ns_per_syn_event: 0.0, realtime_factor: speed}`. Then `outbox.pop_front()`.

One simulation step (step counter s incremented first, so the first frame has step 1, `t_ms = s * dt`):
- Synaptic drive into each post pop from the previous step's spikes (crude conductance form, so inhibition comes from `e_rev`, not from the weight sign): for each projection: `k = pre.last_spikes.len()`; `g = weight * k * fan` where fan = AllToAll 1.0, FixedProb(p) p, FixedInDegree(m) m / pre_size, OneToOne: applied only to post neuron i if i is in pre.last_spikes, with fan 1.0 and k = 1; `e_rev` = the projection's `e_rev` from `ProjSpec.params`, else the synapse ParamDecl default, else 0.0. Keep per post pop a list of `(g, e_rev)` (per neuron for OneToOne). Post LIF neuron i receives `drive_pA = Σ 0.8 * g * (e_rev − v[i])` (0.8 makes weight 1 with e_rev 0 near rest ≈ 50 pA per spike).
- Poisson pop: neuron i spikes iff `uniform(seed, pop_idx, i, s, 0) < rate * dt` (rate is in 1/ms, default 0.01).
- LIF pop (params from spec, else defaults): if `refr[i] > 0` { refr −= 1; continue }; `I = 150.0 + 100.0 * uniform(seed, pop_idx, i, s, 1) + drive_pA + i_e`; `v += dt * ((v_rest − v)/tau_m + I/c_m)`; if `v >= v_th` { spike; v = v_reset; refr = round(t_ref/dt) }.
- `pop_idx` = position of the pop in `spec.pops`.
- Frame: `spikes` = for each pop with ≥1 spike, `(pop.id.clone(), indices ascending)`; `probes` = for each stored probe on a LIF pop, `(format!("{pop}.{state}"), values of v for those neurons as f32)` (order = the stored neuron list order).

Tests (`mock::tests`, all with ManualClock):
- `handshake`: send Hello → try_recv == Ready{protocol: 1, engine: "mock", ..}; then None.
- `build_requires_components`: Build(demo spec) without LoadComponent → Error{code: "unknown_component"}.
- `run_paced_by_clock`: load builtins, Build demo, drain; Run{speed: 1.0}; clock += 10 ms → drain all events: exactly 100 Frames (steps 1..=100) and 1 Stats; clock unchanged → next try_recv None.
- `max_speed_caps`: Run{speed: 0.0} → one drain yields 200 Frames.
- `deterministic_and_seek`: run 300 steps via Step{300}, record frames 201..=300 spikes; Seek{200} → exactly one event: `Frame{step: 200, t_ms: 20.0, spikes: [], ..}`; Step{100} → identical spike lists for 201..=300.
- `seek_pauses`: Run{speed: 1.0}; clock += 1 ms, drain; Seek{5} → drain yields the Seek Frame (step 5); clock += 10 ms → next try_recv None (no longer running).
- `seek_too_far`: demo (Σsize 1450), Seek{40_000} → Error{code: "seek_failed"}, no Frame.
- `set_param_not_live`: LoadComponent of the builtin lif with its `c_m` decl changed to `live: false` (plus the other builtins), Build demo; SetParam{pop "p2", name "c_m"} → Error{code: "param_not_live"}; SetParam tau_m → no event.
- `negative_weight_rejected`: demo spec with j3.weight = −2.0 → Build → Error{code: "build_failed"}.
- `probe_values`: Probe{pop "p2", state "v", neurons [3,5]}; Step{1} → frame probes == [("p2.v", vec of len 2)], both values in [−80, −40].
- `lif_fires`: Step{1000} on demo → total E spikes > 0 and < 1000 * 1000 (i.e. not every neuron every step).
- `splitmix_known`: `splitmix64(0) == 0xE220A8397B1DCDAF`.

---

## 19. Recording (`recording.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq)] pub struct SpikeRec { pub step: u64, pub pop: PopId, pub idx: u32 }
#[derive(Clone, Debug, Default)] pub struct Trace { pub steps: VecDeque<u64>, pub values: VecDeque<f32> }
#[derive(Clone, Debug)]
pub struct SimHistory {
  pub dt_ms: f64, pub latest_step: Option<u64>, pub max_step_seen: u64,
  pub spikes: VecDeque<SpikeRec>, pub traces: BTreeMap<NeuronRef, Trace>,
  pub last_spike: BTreeMap<PopId, Vec<u64>>,     // u64::MAX = never
  pub unknown_pop_events: u64, pub probe_mismatch: u64,
}
pub type ProbeLayout = BTreeMap<String /* probe_key */, (PopId, Vec<u32>)>;
impl SimHistory {
  pub fn new(dt_ms: f64) -> Self
  pub fn reset(&mut self, dt_ms: f64, sizes: &[(PopId, u32)])     // clears everything, sizes last_spike arrays
  pub fn ingest_frame(&mut self, step: u64, spikes: &[(String, Vec<u32>)], probes: &[(String, Vec<f32>)], layout: &ProbeLayout)
  // 1) regression = latest_step is Some(l) and step <= l (the Seek acknowledgement Frame, see §18/NEEDS 4):
  //    truncate_after(step) (keeps the stored data AT `step`), and SKIP the frame's spikes entirely (the Seek frame
  //    carries `spikes: []`, which must not erase the stored spikes of step `step`)
  // 2) spikes (only when not a regression): PopId::from_engine; unknown → unknown_pop_events += 1; idx >= last_spike len → ignored
  // 3) probes: look up key in layout; values.len() != neurons.len() → probe_mismatch += 1, skip; on a regression a
  //    sample is appended only to traces whose last stored step is < `step` (never a duplicate sample at `step`)
  // 4) latest_step = Some(step); max_step_seen = max; enforce MAX_SPIKES (pop_front) and MAX_TRACE_SAMPLES
  pub fn truncate_after(&mut self, step: u64)   // drop spikes/trace samples with step > `step`; last_spike entries > step → u64::MAX; latest_step = Some(step) (None if step == 0 and no data)
  pub fn t_ms(&self) -> f64                     // latest_step * dt (0 when None)
  pub fn spikes_in_window(&self, t_end_ms: f64, window_ms: f64) -> impl Iterator<Item=&SpikeRec>  // iterate from the back while t >= t_end - window
  pub fn recent_counts(&self, window_ms: f64) -> BTreeMap<PopId, u32>   // spikes per pop with t > t_now - window
  pub fn flashing(&self, pop: PopId, idx: u32) -> bool  // t_now - last_spike*dt < FLASH_MS
}
```

Activity for Blob fill: `recent_counts(ACTIVITY_WINDOW_MS)[pop] / size`. Inspector rate: `recent_counts(100.0)[pop] / (size * 0.1 s)` Hz.

Tests (`recording::tests`), dt 0.1, sizes [(p1,10),(p2,10)]:
- `ingest_basic`: frame step 1 spikes [("p1",[0,3]),("p9",[1])] → spikes len 2, unknown_pop_events 1, last_spike[p1][3] == 1.
- `ingest_probe`: layout {"p2.v": (p2,[3,5])}; frame step 1 probes [("p2.v",[−64.0,−60.0])] → traces[p2#3] == steps [1], values [−64.0]; traces[p2#5].values == [−60.0]; probes [("p2.v",[1.0,2.0,3.0])] → probe_mismatch 1.
- `replay_truncates`: frames 1..=10 each with spike ("p1",[0]); then the Seek frame step 5 with spikes `[]` → spikes steps == [1,2,3,4,5] (step 5's spike kept); last_spike[p1][0] == 5; latest 5; max_step_seen 10; then frame step 6 with spike ("p1",[0]) → steps [1,2,3,4,5,6].
- `seek_same_step`: frames 1..=3 each with spike ("p1",[0]); frame step 3 with spikes `[]` → spikes steps == [1,2,3], latest 3.
- `seek_probe_no_duplicate`: layout {"p2.v": (p2,[3])}; frames 1..=4 with probe values; Seek frame step 2 with probes [("p2.v",[−70.0])] → traces[p2#3].steps == [1,2] (value at 2 unchanged).
- `window`: frames 1..=100 one spike each; `spikes_in_window(10.0, 1.0)` yields steps 90..=100 (11 records, t from 9.0 to 10.0 inclusive).
- `flash`: spike at step 10 for p1#0; latest 30 → t diff 2.0 ms → flashing true; latest 40 → 3.0 ms → false.
- `cap`: with a test-only smaller cap argument is not possible on a const, so test `enforce_cap(&mut deque, cap)` helper directly: deque of 5, cap 3 → keeps last 3.

---

## 20. Transport (`transport.rs`)

```rust
#[derive(Clone, Debug)]
pub struct TransportState { pub running: bool, pub speed_slider: f32 /* 0..=1, default 0.75 */, pub step_count: u32 /* default 1 */, pub scrub_target: Option<u64>, pub follow: bool /* default true */ }
pub fn speed_from_slider(s: f32) -> f64   // s >= 1.0 → 0.0 (max); else 10^(−3 + 4s)
pub fn speed_label(speed: f64) -> String  // 0 → "max"; >= 1 → format!("{:.1}×", speed); else format!("1/{:.0}×", 1.0/speed)
pub fn transport_commands(cmd: TransportCmd, st: &mut TransportState, needs_build: bool, build: impl FnOnce() -> Vec<Command>) -> Vec<Command>
pub enum TransportCmd { Run, Pause, Toggle, Step, SpeedChanged, SeekTo(u64), Build }
```

`transport_commands` rules:
- Run (or Toggle while paused): if `needs_build` → `build()` followed by `Run{speed}`; else `Run{speed}`; running = true.
- Pause (or Toggle while running): `[Pause]`, running = false.
- Step: if running → `[Pause, Step{step_count}]` and running = false; else (needs_build → build() then) `[Step{step_count}]`.
- SpeedChanged: if running → `[Run{speed}]` else `[]`.
- SeekTo(s): `[Seek{step: s}]`, running = false (the engine pauses on Seek: julia-engine §10.4, host mock, MockEngine); the app truncates history immediately with `history.truncate_after(s)`. The engine's Seek Frame (step s, empty spikes) then arrives as a regression and is handled by `ingest_frame` rule 1.
- Build: `build()`; running = false.

`needs_build` = engine status is Ready/Built and (`built_hash != Some(model.structure_hash())`). Speed is `speed_from_slider(st.speed_slider)`.

UI (top panel `Panel::top("transport")`, horizontal): [Build] [▶ Run / ⏸ Pause] [Step] DragValue step_count 1..=10000 | "speed" Slider over `speed_slider` 0..=1 with `.show_value(false)` and a label `speed_label(..)` | scrub Slider over `u64` 0..=max_step_seen (custom: a local `let mut s = scrub_target.unwrap_or(latest)`; on `drag_stopped()` or (`changed()` && !dragged) → SeekTo(s)); while dragging show "→ t = {s*dt:.1} ms" | [Follow] toggle | right-aligned status: engine status text, `t = {:.1} ms`, `step {n}`, realtime factor from last Stats, dirty badge "⚠ network changed: will rebuild" (text, YELLOW), last error "error: {code}: {message}" (VERMILLION). Buttons are disabled (`ui.add_enabled`) when status is Disconnected/Handshaking/Failed.

Tests: `speed_mapping` (0.0 → 0.001; 0.5 → 0.1; 0.75 → 1.0; 1.0 → 0.0; all within 1e-9 relative); `labels` (0.0 → "max"; 1.0 → "1.0×"; 0.1 → "1/10×"; 0.001 → "1/1000×"; 3.1623 → "3.2×"); `run_needs_build` (needs_build true, build returns [Build(..)] → [Build, Run{1.0}], running true); `toggle_pauses`; `step_while_running` → [Pause, Step{1}]; `speed_change_paused` → []; `seek_pauses` (running true, SeekTo(50) → [Seek{step: 50}], running false).

---

## 21. Inspector (`inspector.rs`)

Right panel `Panel::right("inspector").resizable(true).default_size(320.0)` inside a vertical `ScrollArea`.

Content by selection:
- Single population: name `TextEdit::singleline`; component id + "rung {n}" + didactic one_sentence (italic); size `DragValue` 1..=100_000 (structural); "Parameters" grid (`egui::Grid::new(("params", pop.0))`, 3 columns): `"{name} ({unit_label})"`, DragValue (range if both min and max exist, speed = `drag_speed(decl)`), badge "live" (BLUISH_GREEN text) or "recompile" (ORANGE text); hover text = decl.doc. "State": latest probe value for the focused neuron if it belongs to this pop (`v = -61.2 mV`), rate in Hz from history. "Ports": one row per port: type colour chip (small filled rect) + `"{in|out} {name}: {PortType:?}"`. "Equations (rendered by bionet-dsl later)": monospace label per ODE `"d({state})/dt = {expr_to_text(rhs)}"`, per event rule `"on {trigger}: {effects}"` (trigger When(cond) → `cond_to_text`, OnPre → "pre", OnPost → "post"). [Delete] button.
- Single projection: "pre → post" names, synapse id, conn ComboBox (AllToAll, FixedProb, OneToOne, FixedInDegree) plus a DragValue for p (0..=1, speed 0.001) or k (1..=10_000), weight DragValue 0..=100 speed 0.05 suffix " nS" (never negative: the engines reject weight < 0), delay DragValue 0.1..=100 ms speed 0.05, then a synapse "Parameters" grid (`egui::Grid::new(("proj_params", proj.0))`, same row layout as the pop grid, from the synapse's ParamDecls; e.g. exp_cond `tau_syn`, `e_rev`) with a hint label under it: "inhibitory: e_rev below v_th (e.g. −80 mV)". All structural (projection params are part of `structure_hash`). [Delete].
- Multiple: "{n} populations, {m} projections selected", [Delete selected].
- Nothing: hint text "Select a population or projection. Drag components from the palette onto the canvas."

Inspector UI returns `Vec<InspectorEdit>`; the app applies them (no direct engine calls in UI code):
```rust
pub enum InspectorEdit { Rename(PopId, String), Size(PopId, u32), Param(PopId, String, f64), Proj(ProjId, ProjEdit), DeleteSelection }
pub enum ProjEdit { Conn(Connectivity), Weight(f64) /* clamped to [0, 100] */, Delay(f64), Param(String, f64) /* clamped to the decl range; set_proj_param */ }
pub enum ParamOutcome { SendLive(Command), MarkDirty }
pub fn param_outcome(pop: PopId, decl: &ParamDecl, new_value: f64, built: bool) -> (f64 /* clamped */, ParamOutcome)
// clamp to [min, max] when present; live && built → SendLive(SetParam{pop: engine id, name, value}); otherwise MarkDirty
// (a live param edited before any build only changes the model; structure_hash excludes live params, and the next
//  Build carries the new value via PopSpec.params)
pub fn drag_speed(decl: &ParamDecl) -> f64   // both bounds → (max-min)/200; else max(|default|*0.01, 0.01)
pub fn expr_to_text(e: &Expr) -> String
pub fn cond_to_text(c: &Cond) -> String
```

`expr_to_text` precedence: Add/Sub 1, Mul/Div 2, Pow 3, unary Neg 4, atoms 5. Child in parentheses if child prec < parent prec, or if it is the right child of Sub/Div/Pow with equal prec. Binary ops render with spaces: " + ", " - ", " * ", " / ", "^" (no spaces for Pow). Num: `format!("{}", f)` (20.0 → "20", 0.5 → "0.5"). Neg: "-" + child (parenthesize if child prec < 4). Call: `name(arg1, arg2)`. If: `(c ? a : b)`. Cond: Lt "<", Le "<=", Gt ">", Ge ">=", And " && ", Or " || ", Not "!(..)".

Tests: `expr_lif` (the LIF ODE rhs → "(v_rest - v) / tau_m + (i_syn + i_e) / c_m"); `expr_sub_right` (Sub(a, Sub(b, c)) → "a - (b - c)"); `expr_neg_div` (exp_cond rhs → "-g / tau_syn"); `expr_call` (Call("exp",[Neg(Var x)]) → "exp(-x)"); `cond_ge` ("v >= v_th"); `param_live_built` (tau_m 30 built → (30.0, SendLive(SetParam{pop: "p2", name: "tau_m", value: 30.0}))); `param_clamp` (tau_m 500 → 200.0); `param_recompile` (a copy of the lif `c_m` decl with `live: false`, built true → MarkDirty; all builtin params are live); `param_c_m_live` (builtin `c_m` 300, built → SendLive(SetParam{pop: "p2", name: "c_m", value: 300.0})); `param_unbuilt` (tau_m, built false → MarkDirty); `drag_speed_values` (tau_m → 0.995; a decl without bounds default −50 → 0.5).

---

## 22. Palette (`palette.rs`)

Left panel `Panel::left("palette").resizable(true).default_size(200.0)`.

```rust
#[derive(Clone, Debug, PartialEq)] pub struct PaletteDrag { pub component: String }
pub enum PaletteEvent { CreateAtCenter(String), LoadDemo, PreferredSynapse(String) }
pub fn palette_ui(ui: &mut Ui, catalog: &Catalog, preferred_synapse: &str) -> Vec<PaletteEvent>
pub fn drop_to_create(component: &str, drop_screen: Pos2, view: &ViewTransform, origin: Pos2) -> (String, Pos2 /* world */)
```

- Heading "Components". For each `catalog.population_kinds()` with `is_finished`: `ui.dnd_drag_source(Id::new(("palette", &ir.id)), PaletteDrag{component: ir.id.clone()}, |ui| ui.label(format!("{} {}", kind_glyph, ir.name)))` where glyph = "●" Neuron, "◆" Input (shape differs, not only colour); hover text = one_sentence; double-click on the drag-source response → `CreateAtCenter(id)`.
- Unfinished components: greyed label with `"(unfinished: {missing_didactic joined by ', '})"`, not draggable.
- "Synapse for new links": ComboBox over `catalog.synapses()` → `PreferredSynapse(id)`.
- [Load demo network] button → `LoadDemo` (replaces the model with `NetworkModel::demo`, fits view, marks dirty).
- Canvas side (in canvas.rs): while `response.dnd_hover_payload::<PaletteDrag>()` is Some and the pointer is over the canvas, draw a ghost body rect (kind fill, alpha 80) at the pointer; on `response.dnd_release_payload::<PaletteDrag>()` → `drop_to_create` → `model.add_pop` → select_only the new pop → structural change.

Test: `drop_world_pos` (view offset (100,50), zoom 2, origin (10,10), drop (210,110) → world (50,25), component returned unchanged).

---

## 23. Plots (`plots.rs`)

Bottom panel `Panel::bottom("plots").resizable(true).default_size(240.0)`; inside, `ui.columns(2, ..)`: left raster, right voltage. Both plots: `.link_axis(Id::new("bionet_time_axis"), Vec2b::new(true, false))`, `.link_cursor(same id, Vec2b::new(true, false))`, `.x_axis_label("t (ms)")`, `.allow_scroll(false)`. When `transport.follow && running` set `plot_ui.set_plot_bounds_x((t_now − window_ms)..=t_now)` each frame; otherwise the user may pan/zoom freely. A ComboBox above the raster chooses `window_ms` ∈ {100, 500, 2000} (default 500).

Raster: y = global row from `model.row_offsets()`, `y_axis_label("neuron (row)")`. One `Points` per population, colour `series(pop position in BTreeMap)`, radius 1.5, filled, `allow_hover(false)`; points = `raster_series(history, offsets, t_end, window)` capped at the newest 100 000 points. Focused neuron: `HLine::new("focus", row)` VERMILLION width 1 and its spikes as a separate `Points` radius 3 VERMILLION with `MarkerShape::Diamond` (shape cue). Closure returns `plot_ui.pointer_coordinate()`; after `show`, if `resp.response.clicked()` and a coordinate exists → `row_to_neuron(round(y), offsets)` → `FocusNeuron`.

Voltage: `y_axis_label("V (mV)")`, `.include_y(-70.0).include_y(-45.0)`. One `Line` per trace (`history.traces`), colour `series(i)`; focused trace width 2.5 full alpha, others width 1.0 and alpha 0.45 (`color.gamma_multiply(0.45)`). Points per trace: samples in the x window, then `decimate_minmax(xs, ys, buckets = plot width in points as usize)`. Empty state text: "Click a neuron (zoom in on a population) to probe its voltage." Click → `nearest_trace(traces_in_window, pointer, y_tolerance_mV = 2.0)` → FocusNeuron.

Pure helpers:
```rust
pub fn row_to_neuron(row: i64, offsets: &[(PopId, u32, u32)]) -> Option<NeuronRef>
pub fn neuron_row(n: NeuronRef, offsets: &[(PopId, u32, u32)]) -> Option<u32>
pub fn raster_series(h: &SimHistory, offsets: &[(PopId, u32, u32)], t_end: f64, window: f64, cap: usize) -> BTreeMap<PopId, Vec<[f64; 2]>>
pub fn decimate_minmax(xs: &[f64], ys: &[f64], buckets: usize) -> Vec<[f64; 2]>
// buckets == 0 or buckets*2 >= len → all points; else split indices into `buckets` contiguous chunks of
// ceil(len/buckets); per chunk emit min and max points ordered by x (if same index once)
pub fn nearest_trace(traces: &[(NeuronRef, Vec<[f64; 2]>)], p: [f64; 2], y_tol: f64) -> Option<NeuronRef>
// for each trace, the sample with the nearest x; pick the trace whose |y - p.y| is smallest and <= y_tol
```

Tests: `rows` (offsets [(p1,0,100),(p2,100,50)]: 0 → p1#0; 99 → p1#99; 100 → p2#0; 120 → p2#20; 149 → p2#49; 150 → None; −1 → None; `neuron_row(p2#20) == Some(120)`); `decimate_example` (xs 0..10, ys [0,5,1,4,2,9,3,8,7,6], 2 buckets → [[0,0],[1,5],[5,9],[6,3]]); `decimate_passthrough` (4 points, 10 buckets → same 4); `nearest_trace_pick` (two flat traces at y −60 and −50, p (5, −51) → second; p (5, −55) with tol 2 → None); `raster_cap` (cap 3 over 10 spikes → 3 newest).

---

## 24. Painting (`paint.rs`) and canvas glue (`canvas.rs`)

```rust
pub struct NeuronBatch { pub centers: Vec<Pos2> /* screen */, pub colors: Vec<Color32>, pub size_px: f32, pub shape: Lod /* Dots or Circles */ }
pub fn build_neuron_mesh(b: &NeuronBatch) -> Mesh
// Dots: per neuron 4 vertices + 2 triangles (square side = size_px centred);
// Circles: per neuron 1 centre + 8 rim vertices, 8 triangles (radius = size_px)
pub fn submit_neurons(painter: &Painter, b: &NeuronBatch)  // painter.add(Shape::mesh(build_neuron_mesh(b))) if non-empty  <- future wgpu seam
pub fn dashed_polyline(pts: &[Pos2], on: f32, off: f32) -> Vec<[Pos2; 2]>
```

Tests: `mesh_counts_dots` (25 neurons → 100 vertices, 150 indices); `mesh_counts_circles` (25 → 225 vertices, 600 indices); `mesh_empty` (0 → 0 vertices); `dashes` (straight polyline (0,0)→(20,0), on 6 off 4 → segments [(0,0)-(6,0)], [(10,0)-(16,0)], [(20,0)-(20,0)] is dropped (zero length) → exactly 2 segments).

`canvas.rs`:
```rust
pub struct CanvasOutput { pub actions: Vec<Action>, pub dropped: Option<(String, Pos2)>, pub rect: Rect, pub drawn_neurons: u32, pub mesh_vertices: u32 }
pub fn canvas_ui(ui: &mut Ui, st: &mut CanvasFrameState<'_>) -> CanvasOutput
```
where `CanvasFrameState` borrows model, catalog, view, interaction, selection, history, preferred_synapse, escape flag. Per frame:
1. `let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());` `origin = response.rect.min`; `painter = painter.with_clip_rect(response.rect)`; background fill `Color32::from_gray(18)` and a world grid of dots every 50 world units only when `50*zoom >= 12` px.
2. Build `CanvasInput` from `ui.input(|i| ..)`: pointer = `i.pointer.hover_pos()`, `over_canvas = response.contains_pointer()`, buttons via `button_pressed/released(PointerButton::Middle|Secondary)` and `primary_pressed/released`, `scroll_y = if over { i.smooth_scroll_delta.y } else { 0.0 }`, `zoom_factor = if over { i.zoom_delta() } else { 1.0 }`, mods from `i.modifiers` (`command` = `i.modifiers.command`), `escape` from the app flag.
3. `let actions = step(interaction, &input, &scene)`; return them (the app applies them right after with `apply_actions`, then paints; to keep painting consistent within the frame, `canvas_ui` calls `apply_actions` itself before painting and returns the outcome too).
4. Paint in this order: links (selected underlay, bundle, arrow/bar, labels); populations in z-order: body (Blob pill or rect), outlines (selected YELLOW, hovered SKY_BLUE), name label; neurons: collect one `NeuronBatch` for all non-blob visible pops (colour = flashing ? WHITE : kind_fill lightened 30%), submit once; focused neuron ring; ports (circle filled with `port_type_color`, radius PORT_RADIUS_PX; In ports hollow (stroke only), Out ports filled: shape cue); interaction overlays: box-select rect (SKY_BLUE stroke 1 px + fill alpha 20), link preview from the out port to cursor or snapped port (BLUISH_GREEN solid if Valid, VERMILLION dashed + tooltip-like text near cursor with the reason if Invalid, gray if None); DnD ghost.
5. Hover tooltip: when Idle and hit is Port → `response.on_hover_text(format!("{name}: {ty:?}"))`; when Neuron at Circles LOD → "#{i}".
6. Empty model: centered text "Drag a component from the palette, or press “Load demo network”".
7. Return `rect`, `drawn_neurons`, `mesh_vertices` for the perf overlay.

---

## 25. Shortcuts (`shortcuts.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppCommand { ToggleRun, Step, DeleteSelection, Escape, FitView, ResetView, ZoomIn, ZoomOut, SelectAll, Build, TogglePerf, SeekStart }
pub const SHORTCUTS: &[(Modifiers, Key, AppCommand, &str)] = &[
  (Modifiers::NONE, Key::Space, ToggleRun, "Run / pause"),
  (Modifiers::NONE, Key::Period, Step, "Step"),
  (Modifiers::NONE, Key::Delete, DeleteSelection, "Delete selection"),
  (Modifiers::NONE, Key::Backspace, DeleteSelection, "Delete selection"),
  (Modifiers::NONE, Key::Escape, Escape, "Cancel gesture / clear selection"),
  (Modifiers::NONE, Key::F, FitView, "Fit selection (or all)"),
  (Modifiers::NONE, Key::Num0, ResetView, "Reset view"),
  (Modifiers::NONE, Key::Plus, ZoomIn, "Zoom in"),
  (Modifiers::NONE, Key::Equals, ZoomIn, "Zoom in"),
  (Modifiers::NONE, Key::Minus, ZoomOut, "Zoom out"),
  (Modifiers::COMMAND, Key::A, SelectAll, "Select all"),
  (Modifiers::NONE, Key::B, Build, "Build / rebuild"),
  (Modifiers::NONE, Key::F12, TogglePerf, "Toggle frame-time overlay"),
  (Modifiers::NONE, Key::Home, SeekStart, "Seek to step 0"),
];
pub fn collect_shortcuts(ctx: &egui::Context) -> Vec<AppCommand>
// returns [] if ctx.egui_wants_keyboard_input(); else for each entry `ctx.input_mut(|i| i.consume_key(mods, key))`
```

`collect_shortcuts` runs at the start of the frame, before any widget, so consumed keys never reach a focused button (otherwise Space would both "click" the focused Run button and toggle). A "?" button in the transport bar opens an `egui::Window` listing `SHORTCUTS` (deduplicate descriptions) and the mouse bindings: wheel = zoom at cursor; right-drag / middle-drag / Alt+left-drag = pan; left-drag on background = box select (Shift/Ctrl adds); drag from an out port = create projection.

Test: `table_unique` (no two entries share the same (mods, key)); `every_command_bound` (every AppCommand variant appears at least once; enumerate variants in a local array).

App handling: ToggleRun/Step/Build/SeekStart → transport_commands; DeleteSelection → remove selected pops and projs, prune selection + probes, structural; Escape → sets the canvas escape flag for this frame (the state machine emits ClearSelection only from Idle); FitView → `ViewTransform::fit(bounds of selected pops, or model.bounds() if none, canvas size)`; ResetView → `reset_centered`; ZoomIn/Out → `zoom_at(origin, canvas centre, 1.25 / 0.8)`; SelectAll → all pops; TogglePerf.

---

## 26. Frame timing (`perf.rs`)

```rust
pub struct FrameStats { ui_ms: VecDeque<f32>, cpu_ms: VecDeque<f32> /* PERF_RING each */, pub drawn_neurons: u32, pub mesh_vertices: u32, pub events_last_frame: u32 }
impl FrameStats { pub fn record(&mut self, ui_ms: f32, cpu_ms: Option<f32>); pub fn ui_p50(&self) -> f32; pub fn ui_p95(&self) -> f32; pub fn ui_max(&self) -> f32; pub fn cpu_p95(&self) -> Option<f32> }
pub fn percentile(values: &[f32], p: f32) -> f32   // nearest rank: sort, idx = ceil(p*n) - 1 (clamped); empty → 0
pub fn overlay_ui(ctx: &egui::Context, s: &FrameStats)
```

How to measure the 16.6 ms budget:
- `ui_ms`: `Instant::now()` at the top of `BioNetApp::frame` to the end of it (event pump + layout + canvas mesh building). Recorded every frame.
- `cpu_ms`: `frame.info().cpu_usage * 1000` from eframe: the previous frame's total CPU time including egui tessellation and wgpu submission (excludes vsync wait). Passed into `frame()` as `Option<f32>`; None in headless.
- Overlay (F12, off by default): `egui::Area::new(Id::new("perf")).anchor(Align2::RIGHT_TOP, [-8, 40])` showing `ui {last:.1} ms · p95 {p95:.1} · max {max:.1} | cpu p95 {..} | budget 16.6 | neurons {drawn} | verts {v} | events {e}`. If `cpu p95` (or ui p95 when cpu is None) > 16.6 the line is prefixed with "OVER BUDGET" in VERMILLION (text, not colour alone). Also a 240-sample sparkline drawn with the painter (bars; height = ms scaled so 33 ms = full height; a horizontal line at 16.6 ms).
- `cpu − ui` approximates tessellation + render cost; this is the number that justifies a custom wgpu callback (§1).

Tests: `percentile_values` (1..=100 → p50 50, p95 95, p100 100; empty → 0); `ring_cap` (record 300 → len 240).

---

## 27. Application state and per-frame data flow (`app.rs`)

```rust
pub struct BioNetApp {
  pub engine: Box<dyn EngineClient>,
  pub status: EngineStatus,
  pub loaded: BTreeSet<String>,
  pub built_hash: Option<u64>,
  pub last_stats: Option<(f64, f64, f64)>,
  pub errors: VecDeque<(String, String)>,         // (code, message), cap 20
  pub catalog: Catalog,
  pub model: NetworkModel,
  pub view: ViewTransform,
  pub interaction: InteractionState,
  pub selection: Selection,
  pub probes: ProbeSet,
  pub probe_layout: ProbeLayout,
  pub transport: TransportState,
  pub history: SimHistory,
  pub window_ms: f64,
  pub perf: FrameStats, pub show_perf: bool, pub show_help: bool,
  pub outbox: Vec<Command>,
  pub sent_log: VecDeque<Command>,                // last 256 commands actually sent (debug + tests)
  pub toasts: VecDeque<(String, f64 /* expires at ctx time */)>,
  pub canvas_rect: Rect,
  pub preferred_synapse: String,                  // default "bionet.exp_cond"
  pub pending_fit: bool,                          // fit view on the next canvas frame
  escape_this_frame: bool,
}
impl BioNetApp {
  pub fn new(engine: Box<dyn EngineClient>, catalog: Catalog) -> Self
  // status Handshaking; if engine.wants_hello() push Hello{protocol: PROTOCOL_VERSION} to outbox, else push nothing
  // (the host client handshakes itself and delivers a synthetic Ready, §17)
  pub fn frame(&mut self, ui: &mut egui::Ui, cpu_usage_s: Option<f32>)  // the whole UI; used by eframe and headless
  pub fn pump_engine(&mut self) -> u32                                  // returns events processed
  pub fn apply_command(&mut self, c: AppCommand)
  pub fn needs_build(&self) -> bool
  pub fn do_build(&mut self) -> Vec<Command>
  // = build_commands(..) followed by probe_commands for ALL desired probes (a Build resets engine-side probes, so
  //   set probes.sent = empty, diff against it, then mark_sent); history.reset(dt, sizes); probe_layout rebuilt from
  //   desired; built_hash = Some(model.structure_hash()); loaded extended with the LoadComponent ids
  pub fn flush(&mut self)                       // send outbox in order via engine.send, update status with on_command, append to sent_log
}
```

`frame()` order (each frame):
1. `t0 = Instant::now()`.
2. `pump_engine()`: loop `engine.try_recv()` until None, `MAX_EVENTS_PER_FRAME` events, or `EVENT_TIME_BUDGET_MS` elapsed. Per event: `status = on_event(..)`; `Frame` → `history.ingest_frame(.., &probe_layout)`; `Stats` → last_stats; `Error` → errors push + toast `"{code}: {message}"`, and if the status was `Building{..}` before this event and is no longer `Building` after it (failed Build, §17), set `built_hash = None` so the next Run/Step rebuilds; `ComponentLoaded` → loaded insert; `Built` → nothing extra. If the loop stopped because of a limit (not None), `ctx.request_repaint()`.
3. Shortcuts: `for c in collect_shortcuts(ctx) { apply_command(c) }`.
4. Layout (panels before central): `Panel::top("transport")` → transport UI returns `Vec<TransportCmd>` (and the help toggle); `Panel::left("palette")` → `Vec<PaletteEvent>`; `Panel::right("inspector")` → `Vec<InspectorEdit>`; `Panel::bottom("plots")` → `Option<NeuronRef>` focus request; `CentralPanel::default_margins()` → `canvas_ui`. Each returned event list is applied immediately after its panel returns (so the canvas, drawn last, sees this frame's edits; the inspector reflects canvas selection changes on the next frame, one-frame lag accepted).
5. After the canvas: if `outcome.structural_change` nothing else is needed (needs_build is derived from the hash). If `focus_changed` or the selection/probes changed: compute `desired = probes.desired(..)`, `diff = probes.diff(&desired)`; if status is `Built{..}` or `Building{..}` push `probe_commands(diff)` to outbox, `probes.mark_sent(&desired)`, and rebuild `probe_layout` entries for changed pops (`probe_key(pop, state) → (pop, neurons)`).
6. Live param edits push `SetParam` to the outbox (via `param_outcome`).
7. `flush()`.
8. Repaint policy: if `transport.running` or `matches!(status, Handshaking | Building{..})` → `ctx.request_repaint()`; else nothing (egui repaints on input). Toast expiry: `request_repaint_after(remaining)`.
9. Toasts: `egui::Area` bottom-left of the canvas listing active toasts.
10. `perf.record(t0.elapsed() ms, cpu_usage_s.map(|s| s*1000.0))`; if `show_perf` draw overlay.

Threading model: everything runs on the UI thread. `EngineClient::try_recv` must be non-blocking (the host lane's client owns a reader thread and a channel; the mock is in-process). The event pump is bounded per frame (count and time), so a flood of frames delays history by a frame or two but never stalls rendering. No locks, no `Arc<Mutex>` in this crate. `send` never blocks (queues).

Tests (`app::tests`, feature-independent; no egui frame needed, call `pump_engine()` and `flush()` directly). Test helper `ScriptedClient { inbox: Rc<RefCell<VecDeque<Event>>>, sent: Rc<RefCell<Vec<Command>>>, hello: bool }` implementing `EngineClient` (`wants_hello` returns `hello`; the test keeps clones of the two `Rc`s):
- `hello_when_wanted`: hello true → after `new` + `flush()`, sent == [Hello{protocol: PROTOCOL_VERSION}], status Handshaking.
- `no_hello_when_client_handshakes`: hello false → after `new` + `flush()`, sent is empty and `sent_log` has no Hello; status Handshaking; push `Event::Ready{protocol: PROTOCOL_VERSION, ..}` into inbox, `pump_engine()` → status Ready.
- `client_failure_is_failed`: hello false, inbox [Ready, Error{code "fatal", message "engine lost"}] → `pump_engine()` → status Failed("engine lost").
- `failed_build_clears_hash`: hello true, inbox [Ready]; pump; `load_demo()`; `outbox.extend(do_build())`; flush → status Building{prev: None}, built_hash Some; inbox [Error{code "build_failed", ..}]; pump → status Ready, built_hash None, `needs_build()` true.

`EframeApp` (`eframe_app.rs`):
```rust
pub struct EframeApp { pub inner: BioNetApp }
impl eframe::App for EframeApp {
  fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) { let cpu = frame.info().cpu_usage; self.inner.frame(ui, cpu); }
  fn on_exit(&mut self) { self.inner.engine.send(Command::Shutdown); }
}
```
Use whichever `on_exit` signature compiles with the gui feature set (with `glow` off it is `fn on_exit(&mut self)`).

---

## 28. Main and headless mode (`main.rs`, `headless.rs`)

`main.rs`: parse `std::env::args()` by hand: `--headless`, `--frames N` (default 600), `--help`.
- `--headless`: `#[cfg(feature = "mock")]` → `std::process::exit(bionet_app::headless::run_cli(frames))`; without mock → eprintln "headless mode needs feature `mock`" and exit 1.
- otherwise: `#[cfg(all(feature = "gui", feature = "mock"))]`:
```rust
let options = eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default().with_title("BioNet").with_inner_size([1600.0, 1000.0]).with_min_inner_size([900.0, 600.0]),
    renderer: eframe::Renderer::Wgpu,
    ..Default::default()
};
eframe::run_native("BioNet", options, Box::new(|cc| {
    cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
    let engine = Box::new(bionet_app::mock::MockEngine::new(Box::new(bionet_app::mock::SystemClock::new())));
    Ok(Box::new(bionet_app::eframe_app::EframeApp { inner: bionet_app::BioNetApp::new(engine, bionet_app::catalog::Catalog::builtin()) }))
}))
```
On error print it and exit 1. Without gui+mock: eprintln "built without GUI or engine backend (enable features `gui` and `mock`)" and exit 1.

`headless.rs`:
```rust
pub struct Headless { pub ctx: egui::Context, pub app: BioNetApp, pub clock: ManualClock, pub time: f64, pub screen: Rect }
impl Headless {
  pub fn new() -> Self   // ctx = Context::default(); ctx.set_theme(Dark); ManualClock(0); app = BioNetApp::new(MockEngine(manual clock), Catalog::builtin()); screen 1600x1000
  pub fn frame(&mut self, events: Vec<egui::Event>)   // time += 1/60; clock += 16.6667 ms;
       // RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() };
       // ctx.run_ui(input, |ui| app.frame(ui, None))   (drop the FullOutput)
  pub fn frames(&mut self, n: usize)                    // n empty frames
  pub fn screen_of_world(&self, w: Pos2) -> Pos2        // app.view.w2s(app.canvas_rect.min, w)
  pub fn click(&mut self, p: Pos2)                      // frame([PointerMoved(p)]), frame([PointerButton{p, Primary, pressed: true, modifiers: NONE}]), frame([PointerButton{.., pressed: false, ..}])
  pub fn key(&mut self, k: Key)                         // frame([Key{key: k, physical_key: None, pressed: true, repeat: false, modifiers: NONE}]), frame([Key{.. pressed: false ..}])
}
pub fn run_cli(frames: usize) -> i32
```

`run_cli` script: `new()`; 5 frames (handshake); `app` load demo (`apply PaletteEvent::LoadDemo` path via a pub method `load_demo()`); 2 frames; `key(Space)` (Run → build + run); then until `frames`: at frame 60 `frame([PointerMoved(canvas centre), Zoom(2.0)])`; at frame 120 click on the E population's neuron 0 (`screen_of_world(grid_layout(E.pos, 1000).neuron_pos(0))`); at frame 200 key(Space) (pause) and at 210 key(Space) (resume); other frames empty. Measure `ui_ms` per frame from `app.perf`. Print exactly one line to stdout:
`{"frames":600,"ui_ms_p50":X,"ui_ms_p95":X,"ui_ms_max":X,"last_step":N,"spikes":N,"traces":N,"errors":N,"status":"Built"}` (built with `format!`). Exit code: 1 if `last_step == 0` or `spikes == 0` or any engine error was received or `status` is not Built; else 0. Timings are informational (debug build on a shared server); they do not affect the exit code.

Headless tests (`headless::tests`, cfg mock):
- `handshake_ready`: new + 5 frames → status Ready; `sent_log[0]` is Hello.
- `demo_run_produces_frames`: load_demo, key(Space), 120 frames → `history.latest_step > Some(0)`, spikes non-empty, status Built{neurons: 1450, ..}, `sent_log` contains (in order) LoadComponent x3, Build, Run.
- `wheel_zoom_anchored`: after 3 frames (canvas_rect known): `c = canvas_rect.center()`; `w_before = view.s2w(origin, c)`; `frame([PointerMoved(c)])`, `frame([Zoom(2.0)])` → `view.zoom == 2.0` and `view.s2w(origin, c) ≈ w_before` (1e-3).
- `click_selects_population`: load_demo, 3 frames (fit applied, canvas_rect known); then set `app.view = ViewTransform { offset: canvas_rect.size() / 2.0, zoom: 0.4 }` (Blob LOD, so a click on the body selects the population rather than a neuron); click at `screen_of_world(E.pos)` → `selection.items == {Pop(p2)}`.
- `click_neuron_focuses_and_probes`: demo, Built, set view zoom 2.0 centred on E (`offset = canvas_size/2 − E.pos*2`), click E neuron 0's screen pos → `selection.focus == Some(p2#0)`, next frames → `sent_log` contains `Probe{pop: "p2", state: "v", neurons: [0]}`; after 20 more running frames `history.traces` has key p2#0 with samples.
- `space_toggles`: Built + running; key(Space) → `transport.running == false`, sent_log last is Pause.
- `smoke_600`: `run_cli(600) == 0`.

---

## 29. Ordered steps (each ends with its check)

Each step: write code + its unit tests, then run the listed check. Fix all errors from one run before rerunning.

1. **Scaffold.** Create the lane copy (§2), `crates/bionet-app/Cargo.toml` (§3), `src/lib.rs` with all modules as empty files except `ids.rs`, `colors.rs`; stub `main.rs` (`fn main() {}`); `#![allow(dead_code)]` is NOT allowed; empty modules compile. Write `docs/NEEDS.md` (§31). Check: V1.
2. **Geometry core:** `ids.rs`, `colors.rs`, `geom.rs`, `lod.rs`, `links.rs` + tests §5–§9. Check: V1, then V2-filtered `ids:: colors:: geom:: lod:: links::`.
3. **Components and model:** `builtin.rs`, `catalog.rs`, `model.rs`, `snap.rs` + tests §10–§12. Check: V1, V2-filtered `catalog:: model:: snap::`.
4. **Hit testing, selection, interaction, apply:** `hit.rs`, `selection.rs`, `interaction.rs`, `apply.rs` + tests §13–§16. Check: V1, V2-filtered `hit:: selection:: interaction:: apply::`.
5. **Engine and mock:** `engine.rs`, `mock.rs` + tests §17–§18. Check: V1, V2-filtered `engine:: mock::`.
6. **Recording, transport, inspector helpers, plots helpers, paint, shortcuts, perf (pure parts):** + tests §19–§26 (pure functions only; UI functions can be stubs returning empty Vecs for now). Check: V1, V2-filtered `recording:: transport:: inspector:: plots:: paint:: shortcuts:: perf::`.
7. **UI glue:** `canvas.rs`, palette/inspector/transport/plots UI functions, `perf::overlay_ui`, `app.rs` (`frame`, `pump_engine`, `flush`, `apply_command`, `do_build`, `load_demo`) + `app::tests` (§27). Check: V1, V2-filtered `app::`.
8. **Headless + binary:** `headless.rs` + its tests, `main.rs`, `eframe_app.rs`. Check: V1, V2 (whole crate), V3, V5 (expect exit 0 and the JSON line; report the p95 number).
9. **Finish:** V4 (clippy `-D warnings` + whole-workspace tests together). Fix, rerun only what failed. Then walk the Definition of Done.

Do not run the GUI on dn1. If the user wants a visual check, they run it on Windows; `dn1-build release` produces a quick Windows binary in `dist/dn1/windows-release/` but only build it if the user asks.

---

## 30. Definition of done

- [ ] `crates/bionet-app` exists with the module layout of §3; nothing outside `crates/bionet-app/` and `docs/NEEDS.md` changed; frozen crates untouched.
- [ ] Dependencies pinned exactly: eframe =0.37.0, egui =0.37.0, egui_plot =0.38.0; no other new dependencies.
- [ ] V1 passes (default features). V3 passes (`--no-default-features --features mock` and `--no-default-features`).
- [ ] V2: every test named in §5–§28 exists and passes (`cargo nextest run -p bionet-app`).
- [ ] V4: clippy clean with `-D warnings`; workspace tests pass.
- [ ] V5: headless run exits 0 and prints the JSON line with `last_step > 0`, `spikes > 0`, `errors: 0`, `status: "Built"`.
- [ ] All engine access goes through `EngineClient`; grep confirms no `MockEngine` use outside `mock.rs`, `headless.rs`, `main.rs`.
- [ ] No UI code calls `engine.send` directly: only `BioNetApp::flush` (and `EframeApp::on_exit`).
- [ ] Every colour use comes from `colors.rs`; every colour-coded state has a non-colour cue (shape, dash, text) as listed in §6.
- [ ] `docs/NEEDS.md` lists the cross-lane questions of §31.
- [ ] Final report to the coordinator: test count, headless p50/p95/max ui ms, list of deviations (if any).

---

## 31. `docs/NEEDS.md` entries (write these in the lane copy)

1. **host:** the app's own trait is `trait EngineClient { fn send(&mut self, cmd: Command); fn try_recv(&mut self) -> Option<Event>; fn wants_hello(&self) -> bool { true } }` (non-blocking both ways). Integration with host's `EngineClient` (`send -> Result<(), HostError>`, `try_recv -> Option<HostEvent>`) is an adapter newtype written at merge time (sketch in `docs/plans/app.md` §17): `wants_hello() == false`, so the app never sends `Hello` (host does the handshake, consumes the engine's `Ready`, and `validate_command` rejects `Hello`); the adapter emits a synthetic `Event::Ready` from `engine_info()` / `HostEvent::State(ConnState::Ready)` (→ app status Ready); `HostEvent::Failed` / `EngineLost` become `Event::Error{code: "fatal"}` (→ app status Failed; a later successful restart announces Ready again); `send` errors become `Event::Error{code: "host_send"}`. Please confirm `engine_info()` is Some as soon as the state is Ready, including after a restart.
2. **host / julia-engine:** probe frame layout. The app assumes `Event::Frame.probes` entries are keyed `"{pop}.{state}"` (e.g. `"p2.v"`) and the `Vec<f32>` holds one sample per probed neuron for this frame's step, in the order of the neuron list of the latest `Probe` command for that pop/state, and that a new `Probe` for the same pop/state replaces the previous list (empty list = stop probing).
3. **host / julia-engine:** one `Frame` per simulation step (`spikes` = indices that spiked at `step`). If frames will batch several steps, the protocol needs per-step grouping; please flag before PROTOCOL_VERSION 2.
4. **host / julia-engine:** `Seek{T}` is acknowledged by one `Frame{step: T, t_ms: T*dt, spikes: [], probes: <current>}` and leaves the engine paused (julia-engine §10.4, §3.3). The app sets `running = false` on SeekTo, truncates history to T at once, and treats any `Frame` with `step <= latest` as that acknowledgement: `truncate_after(step)`, keep the stored spikes of step T (the ack's empty spike list is not ingested). Please keep the ack shape stable (in particular: never a Frame with `step <= latest` for any other reason).
5. **contract (`bionet-proto`):** `ProjSpec` has no port names. The app keeps `pre_port`/`post_port` locally and assumes a neuron has one spike out port and the synapse targets its single matching in port. Components with several in ports of the same type (e.g. separate excitatory/inhibitory current inputs) need `pre_port`/`post_port` fields in `ProjSpec`.
6. **contract:** `Run { speed }` semantics assumed: biological ms per wall-clock ms; 0 = as fast as possible. Step while running: the app sends `Pause` then `Step`.
7. **doc:** the app keeps its own `NetworkModel` (PopId/ProjId monotonic u32, never reused) until `bionet-doc` merges; `Action::CommitMove` and the structural edits are the hook points for the doc command log and undo.
8. **dsl / library / refengine:** the palette uses three built-in `ComponentIr` (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`) copied from the refengine §5.2 fixtures until components load from `components/*.bn`; ids, param names, order, defaults, ranges, units and `live` flags match refengine §3.5/§5.2 and library `lif.bn`/`poisson.bn`/`exp_cond.bn`. If refengine exports its fixture builders (`bionet_ref::builtin::all()`), the app could use them instead of its copy once a dependency is allowed.
9. **refengine / julia-engine / library:** inhibition is expressed as `exp_cond` with `e_rev = -80` mV and a positive weight; the app never sends `weight < 0` (inspector range 0..=100 nS) and colours a link inhibitory when `e_rev < v_th` of the post pop. Please confirm no engine expects negative weights for inhibition.

---

## 32. Pitfalls

- **egui API drift.** egui 0.37 changed `App::update` → `App::ui(&mut Ui, &mut Frame)`, panels to `egui::Panel::left(..).show(ui, ..)`, `rect_stroke` needs a `StrokeKind`, egui_plot items take a name as the first argument. Use §0, not memory. If something does not compile, grep the source on dn1: `ls ~/.cargo/registry/src/*/egui-0.37.0/src`.
- **egui_plot closure lifetime** (`FnOnce(&mut PlotUi<'a>) -> R + 'a`): build owned `Vec<[f64;2]>` before `show`, move them into the closure, and return the pointer coordinate as `R`. Do not mutate `self` inside the closure.
- **Plus key needs Shift on most layouts.** `Key::Equals` is bound to ZoomIn as well, so zoom-in works even if `consume_key(Modifiers::NONE, Key::Plus)` does not match a Shift+= press.
- **Space on focused buttons.** Consume shortcuts before drawing widgets (§25), or Space toggles twice.
- **`smooth_scroll_delta` is smoothed across frames:** a single wheel notch zooms over several frames. That is intended. Headless tests use `Event::Zoom` for an exact factor.
- **Gestures starting under popups/panels:** start gestures only when `response.contains_pointer()` at press time; keep the gesture until release even if the pointer leaves the canvas.
- **One-frame lag** of the inspector relative to canvas selection is by design (panels draw before the central panel).
- **Mesh size:** 150 000 Dots = 600 000 vertices (~19 MB) per frame. Keep the budget; do not raise it without measuring with the overlay.
- **Floating-point tests:** compare with tolerance 1e-4 (geometry) or 1e-9 relative (speed mapping); never `==` on computed f32.
- **`Connectivity` has no `PartialEq`;** compare with `match` in tests.
- **`DefaultHasher` is not stable across Rust versions:** `structure_hash` is only compared within one process; never persist it.
- **Mock vs real engine:** the mock accepts commands immediately and in order; the real engine may emit `Error` events asynchronously. The app must never assume a reply arrives in the same frame (it doesn't: status changes only through `on_event`).
- **Headless fonts:** text layout in `Context::run_ui` needs egui's `default_fonts` feature, which the Cargo.toml enables on `egui` directly so it also works without the `gui` feature.
- **wgpu compile time:** the first V1/V2 with default features compiles wgpu (several minutes; sccache caches it). For quick iteration on pure modules you may use `cargo nextest run -p bionet-app --no-default-features --features mock` in the test target dir; the final V2 must use default features.
- **dn1 is shared:** never `cargo clean` outside `~/code/BioNet-app` and `~/code/targets/BioNet-app-*`; do not start a second heavy cargo command while one runs in the same lane; never touch X displays.

## 33. Uncertainties (decided here; revisit when the named lane lands)

| Topic | Decision taken | Revisit when |
|---|---|---|
| Host's exact `EngineClient` signature | app trait `send(&mut self, Command)`, `try_recv(&mut self) -> Option<Event>`, `wants_hello()`; host adapter (§17) maps HostEvents, never sends Hello | host merges (adapter newtype per §17) |
| Probe key format and sample layout | `"p{n}.{state}"`, one sample per probed neuron per Frame, sorted indices | host/julia confirm (NEEDS 2) |
| Frame granularity | one step per Frame | NEEDS 3 |
| Seek acknowledgement | the Seek Frame (step T, empty spikes) detected as a step regression; history keeps step T's spikes | NEEDS 4 |
| Port names in ProjSpec | kept app-side only | contract change (NEEDS 5) |
| Synapse choice for links | any Synapse with an OnPre rule and a single Out port of the post port's type; preferred synapse from palette combo, fallback catalog order | library grows more synapses |
| Weight units / sign convention | weight = conductance in nS, always ≥ 0; `e_rev` (< post v_th) decides inhibitory colour and bar | NEEDS 9 |
| Document model | app-local `NetworkModel` | doc lane merges |
| GPU path for >150k neurons | not built; seam `paint::submit_neurons` | overlay shows cpu − ui > 8 ms |
| Mock dynamics | crude LIF + Poisson + mean-field drive, didactically plausible traces only | refengine lane provides the oracle |

## Deviations

(Executor: list any change from this plan here and in `crates/bionet-app/README-lane.md`, with the reason.)
