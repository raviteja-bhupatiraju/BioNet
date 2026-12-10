//! Canvas glue: gathers input, runs the interaction state machine, applies actions, paints everything.
use crate::apply::{apply_actions, ApplyCtx, ApplyOutcome};
use crate::catalog::Catalog;
use crate::colors::{self, with_alpha};
use crate::geom::{body_rect, grid_layout, ViewTransform, BODY_MIN_SIZE, PORT_RADIUS_PX};
use crate::hit::{hit_test, link_geoms, Hit, Scene};
use crate::ids::{NeuronRef, PopId, SelItem};
use crate::interaction::{step, Action, CanvasInput, InteractionState, Mods, SelScene};
use crate::links::{cubic_point, flatten, link_width_px, synapse_estimate};
use crate::lod::{HEADER_PX, assign_lod, is_visible, pitch_px, show_index_labels, show_label, show_ports, visible_cells, visible_count, Lod};
use crate::model::NetworkModel;
use crate::paint::{dashed_polyline, submit_neurons, Flash, NeuronBatch};
use crate::palette::{drop_to_create, PaletteDrag};
use crate::problems::Target;
use crate::settings::Look;
use crate::theme;
use crate::recording::{SimHistory, ACTIVITY_WINDOW_MS};
use crate::selection::{ProbeSet, Selection};
use crate::snap::SnapTarget;
use bionet_core::ports::PortDir;
use egui::epaint::CubicBezierShape;
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};

pub struct CanvasOutput {
    pub actions: Vec<Action>,
    /// Link chip edits (Excite | Inhibit, Strength), applied by the app with undo like Details edits.
    pub edits: Vec<crate::inspector::InspectorEdit>,
    /// The Coach line's fix or "show me" click.
    pub coach: Option<crate::sidedock::ProblemEvent>,
    /// The Coach's checklist link was clicked ("When your circuit doesn't work").
    pub fix_card: bool,
    pub dropped: Option<(String, Pos2)>,
    pub rect: Rect,
    pub drawn_neurons: u32,
    pub mesh_vertices: u32,
    pub outcome: ApplyOutcome,
}

pub struct CanvasFrameState<'a> {
    pub model: &'a mut NetworkModel,
    pub catalog: &'a Catalog,
    pub view: &'a mut ViewTransform,
    pub interaction: &'a mut InteractionState,
    pub selection: &'a mut Selection,
    pub probes: &'a mut ProbeSet,
    pub history: &'a SimHistory,
    pub preferred_synapse: &'a str,
    /// What a new link is (the shelf's LINKS choice).
    pub link_kind: crate::palette::LinkKind,
    /// Which synapse a new link gets, by the engine that runs the network.
    pub pairing: crate::snap::Pairing,
    pub escape: bool,
    pub pending_fit: &'a mut bool,
    /// More world to include when fitting: the lesson's ghosts.
    pub fit_extra: Option<Rect>,
    /// The canvas rect of the last frame: when the panels around it change, the centre of the view stays put.
    pub prev_rect: Rect,
    pub look: Look,
    /// Highlighted target and the pulse phase in seconds.
    pub highlight: Option<(Target, f32)>,
    /// A lesson experiment is recording: no new links, no palette drops.
    pub locked: bool,
    pub pop_colors: &'a std::collections::BTreeMap<PopId, Color32>,
    pub now_s: f64,
    /// The Coach's problems, most important first: the first one is the Coach line at the bottom edge.
    pub problems: &'a [crate::problems::Problem],
    /// The Coach's fix is the next thing to do (a lesson run that cannot pass yet): it takes the accent.
    pub coach_accent: bool,
    /// Who may turn the Push dials (lesson controls).
    pub dials: crate::dial::DialAccess,
    /// Show each group's firing rate up to this moment (ms; the run's end or the rewound time), once it has run (R4b).
    pub rate_badges: Option<f64>,
    /// Link hovers say how late each spike arrives (hidden before Stage 5 of the Path, DN16).
    pub link_delays: bool,
    /// The link chip offers Learn (`BioNetApp::offer_learn`).
    pub offer_learn: bool,
    /// What lies over the canvas this frame (the floating Details sheet): the link chip keeps out from under it.
    pub covered: Rect,
}

/// Firing rates on the canvas are taken over the last second of the run (or the run so far).
pub const RATE_WINDOW_MS: f64 = 1000.0;

/// A firing rate in a badge, in whole numbers: "12 /s", "0 /s" (M4).
pub fn rate_label(hz: f64) -> String {
    format!("{:.0} /s", hz.max(0.0))
}

/// Spikes per second of each cell of every group over the `RATE_WINDOW_MS` up to `t_end` (or since the start). A
/// one-cell group that is still firing is timed by its spike intervals, so a steady 10 a second reads 10, not 9 or 10
/// by where the window happens to fall (M4).
pub fn group_rates(model: &NetworkModel, history: &SimHistory, t_end: f64) -> std::collections::BTreeMap<PopId, f64> {
    let window = RATE_WINDOW_MS.min(t_end).max(history.dt_ms);
    // per group: spikes in the window, its oldest and its newest spike time (newest come first)
    let mut seen: std::collections::BTreeMap<PopId, (u32, f64, f64)> = std::collections::BTreeMap::new();
    for s in history.spikes_in_window(t_end, window) {
        let t = s.step as f64 * history.dt_ms;
        let e = seen.entry(s.pop).or_insert((0, t, t));
        e.0 += 1;
        e.1 = t;
    }
    let rate = |size: u32, (n, first, last): (u32, f64, f64)| {
        let isi = (last - first) / n.saturating_sub(1).max(1) as f64;
        if size == 1 && n >= 3 && isi > 0.0 && t_end - last < 1.5 * isi {
            1000.0 / isi
        } else {
            n as f64 / (size.max(1) as f64 * window / 1000.0)
        }
    };
    model.pops.values().map(|p| (p.id, rate(p.size, seen.get(&p.id).copied().unwrap_or_default()))).collect()
}

/// The rate a badge shows: refreshed at most twice a second, so the number holds still while it is read (M4).
fn shown_rate(ctx: &egui::Context, pop: PopId, hz: f64) -> f64 {
    const HOLD_S: f64 = 0.5;
    let key = egui::Id::unique(("rate_badge", pop));
    let now = ctx.input(|i| i.time);
    match ctx.data(|d| d.get_temp::<(f64, f64)>(key)) {
        Some((shown, at)) if now - at < HOLD_S && now >= at => {
            if shown != hz {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(HOLD_S - (now - at)));
            }
            shown
        }
        _ => {
            ctx.data_mut(|d| d.insert_temp(key, (hz, now)));
            hz
        }
    }
}

/// Where a group's rate badge goes (M4): under a cell's name, or in its card's header after the name (beside the
/// card when the header has no room), never over a name.
#[derive(Clone, Copy, Debug)]
enum BadgeSpot {
    Under(Rect),
    After { from: Pos2, until: f32, beside: Pos2 },
}

impl BadgeSpot {
    /// The badge's rectangle for a badge of `size`.
    fn place(self, size: Vec2) -> Rect {
        match self {
            BadgeSpot::Under(name) => Rect::from_min_size(pos2(name.center().x - size.x / 2.0, name.bottom() + 2.0), size),
            BadgeSpot::After { from, until, beside } => {
                let at = if from.x + size.x <= until { from } else { beside };
                Rect::from_min_size(at - vec2(0.0, size.y / 2.0), size)
            }
        }
    }
}

/// The cells that show a Push dial this frame, with their screen bodies: big enough to grab, with a push to turn.
fn dial_cells(model: &NetworkModel, catalog: &Catalog, view: &ViewTransform, origin: Pos2, clip: Rect) -> Vec<(PopId, Rect)> {
    model
        .pops
        .values()
        .filter(|p| is_cell(model, catalog, p.id) && model.param(p.id, crate::dial::PARAM).is_some())
        .map(|p| (p.id, view.w2s_rect(origin, body_rect(p.pos, p.size))))
        .filter(|(_, b)| crate::paint::cell_radius(*b) >= DIAL_MIN_R && clip.intersects(*b))
        .collect()
}

/// A neuron group of one cell is drawn as a cell (Designer 5b); bigger groups and inputs as cards.
pub fn is_cell(model: &NetworkModel, catalog: &Catalog, id: PopId) -> bool {
    model.pops.get(&id).is_some_and(|p| p.size == 1 && catalog.get(&p.component).is_some_and(|c| c.kind == bionet_core::ir::Kind::Neuron))
}

/// A one-cell input (One spike, a one-cell Steady beat) is drawn as a compact source glyph, not a card.
pub fn is_source(model: &NetworkModel, catalog: &Catalog, id: PopId) -> bool {
    model.pops.get(&id).is_some_and(|p| p.size == 1 && catalog.get(&p.component).is_some_and(|c| c.kind == bionet_core::ir::Kind::Input))
}

/// A small group (2-12 cells) is drawn as a cluster: small cells for neurons, spike dots for inputs.
pub fn is_cluster(model: &NetworkModel, catalog: &Catalog, id: PopId) -> bool {
    use bionet_core::ir::Kind;
    model.pops.get(&id).is_some_and(|p| (2..=crate::geom::CLUSTER_MAX).contains(&p.size) && catalog.get(&p.component).is_some_and(|c| matches!(c.kind, Kind::Neuron | Kind::Input)))
}

/// The fill of a cell just below its firing line. Only a spike fills it to the line, so a cell resting near the line
/// keeps a visible gap and does not read as lit (Designer later 7).
pub const SUB_FILL_MAX: f32 = 0.85;

/// Voltage `v` between reset `lo` and the firing line `hi` as a fill from 0 up to `SUB_FILL_MAX`.
pub fn voltage_fill(v: f64, lo: f64, hi: f64) -> f32 {
    if hi <= lo {
        return 0.0;
    }
    SUB_FILL_MAX * ((v - lo) / (hi - lo)).clamp(0.0, 1.0) as f32
}

/// Voltage of a probed neuron as a fill (`voltage_fill`); 0 before any sample.
fn neuron_fill(model: &NetworkModel, history: &SimHistory, n: NeuronRef) -> f32 {
    let id = n.pop;
    let v = history.traces.get(&n).and_then(|t| t.values.back()).copied();
    let (Some(v), Some(lo), Some(hi)) = (v, model.param(id, "v_reset"), model.param(id, "v_th")) else { return 0.0 };
    voltage_fill(v as f64, lo, hi)
}

/// Simulated time (ms) since any cell of a group last fired.
fn newest_spike_age(history: &SimHistory, id: PopId) -> Option<f64> {
    let latest = history.latest_step?;
    let newest = history.last_spike.get(&id)?.iter().filter(|s| **s <= latest).max()?;
    Some((latest - newest) as f64 * history.dt_ms)
}

/// The brightest spike flash in a group (zoomed out, a crowd still flashes when it fires).
fn group_flash(history: &SimHistory, id: PopId) -> f32 {
    newest_spike_age(history, id).map_or(0.0, |age| (1.0 - age / crate::recording::FLASH_MS).clamp(0.0, 1.0) as f32)
}

/// Where a spike that left the sender `age` ms ago is along a link (0 = sender, 1 = receiver): it travels for the
/// link's delay, and at least as long as a flash lasts, so the eye can follow it from cause to effect.
pub fn spike_progress(age_ms: f64, delay_ms: f64) -> Option<f32> {
    let travel = delay_ms.max(crate::recording::FLASH_MS);
    (age_ms < travel).then(|| (age_ms / travel) as f32)
}

/// Left offset of the name in a card header (after the component icon).
pub const HEADER_NAME_X: f32 = 25.0;

/// How a card header shows the group name and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderLayout {
    /// Name on the left, "N=…" on the right.
    Full,
    /// No room for both: the whole name, the size only in the tooltip.
    NameOnly,
    /// Not even room for the name: a name tag above the card (P2-19).
    Above,
}

/// The header layout for a header `header_w` wide, a name `name_w` and a size label `n_w` wide. Names are never cut.
pub fn header_layout(header_w: f32, name_w: f32, n_w: f32) -> HeaderLayout {
    let room = header_w - HEADER_NAME_X - 6.0;
    if name_w + 12.0 + n_w <= room {
        HeaderLayout::Full
    } else if name_w <= room {
        HeaderLayout::NameOnly
    } else {
        HeaderLayout::Above
    }
}

#[allow(dead_code)]
fn elide(p: &egui::Painter, text: &str, font: FontId, color: Color32, max_w: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_string(), egui::TextFormat::simple(font, color));
    job.wrap = egui::text::TextWrapping { max_width: max_w, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

trait RectExt {
    fn expand_y_top(&self, d: f32) -> Rect;
}
impl RectExt for Rect {
    fn expand_y_top(&self, d: f32) -> Rect {
        Rect::from_min_max(self.min - vec2(0.0, d), self.max)
    }
}

pub fn canvas_ui(ui: &mut Ui, st: &mut CanvasFrameState<'_>) -> CanvasOutput {
    let size = ui.available_size();
    let resized = st.prev_rect.width() > 0.0 && st.prev_rect.size() != size;
    if *st.pending_fit || resized {
        // the groups, the loops of backward links (B1) and the ghosts still to fill (F4)
        let bounds = match (crate::hit::content_bounds(st.model, st.catalog), st.fit_extra) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (a, b) => a.or(b),
        };
        // Details, Lab tools or the guide opened or closed (D4): a view that showed everything shows everything
        // again, any other keeps the world point at the centre
        let showed_all = bounds.is_some_and(|b| Rect::from_min_size(Pos2::ZERO, st.prev_rect.size()).contains_rect(st.view.w2s_rect(Pos2::ZERO, b)));
        if *st.pending_fit || showed_all {
            *st.view = ViewTransform::fit_clear(bounds, size);
            *st.pending_fit = false;
        } else {
            st.view.offset += (size - st.prev_rect.size()) / 2.0;
        }
    }
    let (response, painter) = ui.allocate_painter(size, Sense::click_and_drag());
    let rect = response.rect;
    let origin = rect.min;
    let painter = painter.with_clip_rect(rect);
    let coach_rect = (!st.problems.is_empty()).then(|| crate::coach::coach_rect(rect));
    let fix_rect = (st.problems.is_empty() && st.rate_badges.is_some() && st.history.latest_step.is_some()).then(|| crate::coach::fix_link_rect(rect));
    let chip_at = if st.locked { None } else { crate::coach::chip_anchor(st.model, st.catalog, st.selection, st.view, origin, rect, st.covered) };
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let dials = dial_cells(st.model, st.catalog, st.view, origin, rect);
    let on_dial = |p: Pos2| dials.iter().any(|(id, b)| {
        let (c, r) = crate::dial::dial_center(*b, st.model.pops.get(id).is_some_and(|q| q.flipped));
        crate::dial::dial_rect(c, r).contains(p)
    });
    let on_overlay = pointer.is_some_and(|p| coach_rect.or(fix_rect).is_some_and(|r| r.contains(p)) || chip_at.is_some_and(|c| crate::coach::chip_rect(c).contains(p)) || on_dial(p));
    let over = response.contains_pointer() && !on_overlay;

    // 2. input
    let escape = st.escape;
    let input = ui.input(|i| CanvasInput {
        pointer: i.pointer.hover_pos(),
        over_canvas: over,
        primary_pressed: i.pointer.primary_pressed(),
        primary_released: i.pointer.primary_released(),
        middle_pressed: i.pointer.button_pressed(PointerButton::Middle),
        middle_released: i.pointer.button_released(PointerButton::Middle),
        secondary_pressed: i.pointer.button_pressed(PointerButton::Secondary),
        secondary_released: i.pointer.button_released(PointerButton::Secondary),
        scroll_y: if over { i.smooth_scroll_delta.y } else { 0.0 },
        zoom_factor: if over { i.zoom_delta() } else { 1.0 },
        mods: Mods { shift: i.modifiers.shift, command: i.modifiers.command, alt: i.modifiers.alt },
        escape,
    });

    // 3. interaction step and apply
    let mut actions = {
        let scene = SelScene {
            scene: Scene { model: st.model, catalog: st.catalog, view: st.view, origin, clip: rect, preferred_synapse: st.preferred_synapse, pairing: st.pairing },
            selection: st.selection,
        };
        step(st.interaction, &input, &scene)
    };
    if st.locked {
        for a in actions.iter_mut() {
            if matches!(a, Action::CreateProjection { .. }) {
                *a = Action::RejectLink { reason: "Wait until the run is finished.".to_string() };
            }
        }
    }
    let mut outcome = {
        let ctx = ApplyCtx { catalog: st.catalog, origin };
        apply_actions(&actions, st.model, st.selection, st.probes, st.view, &ctx)
    };
    // the shelf's Inhibit choice: a new link is a brake from the start
    if actions.iter().any(|a| matches!(a, Action::CreateProjection { .. })) && st.link_kind == crate::palette::LinkKind::Inhibit {
        if let Some(j) = st.selection.single_proj() {
            crate::defaults::set_inhibit(st.model, st.catalog, j, true);
        }
    }

    // a link that got another synapse than the checked one says so (B11)
    for a in &actions {
        if let Action::CreateProjection { synapse, .. } = a {
            if let Some(note) = crate::snap::substitution_note(st.catalog, st.preferred_synapse, synapse) {
                outcome.toast = Some(note);
            }
        }
    }

    // DnD drop from the palette
    let mut dropped = None;
    // by position, not hover: the empty-canvas overlay lies over the canvas and must not swallow the drop
    let over_rect = pointer.is_some_and(|p| rect.contains(p));
    let release = over_rect && ui.input(|i| i.pointer.any_released()) && egui::DragAndDrop::has_payload_of_type::<PaletteDrag>(ui.ctx());
    if let Some(payload) = release.then(|| egui::DragAndDrop::take_payload::<PaletteDrag>(ui.ctx())).flatten().filter(|_| !st.locked) {
        if let Some(pos) = ui.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())) {
            let (comp, world) = drop_to_create(&payload.component, pos, st.view, origin);
            if st.catalog.get(&comp).is_some_and(|c| crate::palette::is_electrode(&c.name)) {
                // an electrode goes onto a neuron group (B3)
                match st.model.drop_electrode(st.catalog, &comp, world) {
                    Ok((_, j)) => {
                        st.selection.select_only(SelItem::Proj(j));
                        outcome.structural_change = true;
                    }
                    Err(msg) => outcome.toast = Some(msg),
                }
            } else {
                let wires = crate::hit::wire_polylines(st.model, st.catalog);
                if let Some(id) = st.model.add_part(st.catalog, &comp, world) {
                    // off the wires already there and out of the Coach band (L4)
                    crate::hit::settle_part(st.model, id, &wires, st.view.s2w_rect(origin, crate::geom::clear_area(rect)));
                    st.selection.select_only(SelItem::Pop(id));
                    outcome.structural_change = true;
                }
            }
            dropped = Some((comp, pos));
        }
    }

    let view = *st.view;
    let model: &NetworkModel = st.model;
    let catalog = st.catalog;
    let history = st.history;
    let selection: &Selection = st.selection;
    let zoom = view.zoom;

    // hover (computed on the final state of this frame)
    let hover_hit = match (input.pointer, over, &*st.interaction) {
        (Some(p), true, InteractionState::Idle) => {
            hit_test(&Scene { model, catalog, view: &view, origin, clip: rect, preferred_synapse: st.preferred_synapse, pairing: st.pairing }, p)
        }
        _ => Hit::Background,
    };

    // 4. paint
    let look = st.look;
    let b = theme::bench(ui.ctx());
    let rm = look.reduce_motion;
    let pop_color = |id: &PopId| st.pop_colors.get(id).copied().unwrap_or(colors::POP_OTHER);
    painter.rect_filled(rect, 0.0, b.canvas_bg);
    {
        let w = view.s2w_rect(origin, rect);
        let (x0, x1) = ((w.min.x / 50.0).floor() as i32, (w.max.x / 50.0).ceil() as i32);
        let (y0, y1) = ((w.min.y / 50.0).floor() as i32, (w.max.y / 50.0).ceil() as i32);
        let show_minor = 50.0 * zoom >= 12.0;
        let show_major = 250.0 * zoom >= 24.0;
        if (show_minor || show_major) && ((x1 - x0) as i64) * ((y1 - y0) as i64) <= 20_000 {
            let mut mesh = egui::epaint::Mesh::default();
            for gx in x0..=x1 {
                for gy in y0..=y1 {
                    let major = gx.rem_euclid(5) == 0 && gy.rem_euclid(5) == 0;
                    let c = view.w2s(origin, pos2(gx as f32 * 50.0, gy as f32 * 50.0));
                    if major && show_major {
                        mesh.add_colored_rect(Rect::from_center_size(c, vec2(2.5, 2.5)), b.grid_major);
                    } else if show_minor {
                        mesh.add_colored_rect(Rect::from_center_size(c, vec2(1.5, 1.5)), b.grid_minor);
                    }
                }
            }
            painter.add(Shape::mesh(mesh));
        }
    }

    // links
    let geoms = link_geoms(model, catalog);
    for (id, g) in &geoms {
        let Some(j) = model.projs.get(id) else { continue };
        let s = g.pts.map(|p| view.w2s(origin, p));
        let bb = Rect::from_points(&s).expand(8.0);
        if !bb.intersects(rect) {
            continue;
        }
        let pre_n = model.pops.get(&j.pre).map(|p| p.size).unwrap_or(0);
        let post_n = model.pops.get(&j.post).map(|p| p.size).unwrap_or(0);
        let learn = crate::defaults::is_learn_synapse(&j.synapse);
        let grown = if learn { history.weight_change(*id) } else { None };
        // a Learn link thickens as it grows (R2); other links by their number of synapses
        let width = if learn {
            crate::links::learn_width_px(grown.map_or(j.weight, |g| g.1 as f64), model.proj_param(*id, "w_max").unwrap_or(crate::defaults::LEARN_PRESET[2].1))
        } else {
            link_width_px(synapse_estimate(&j.conn, pre_n, post_n))
        } + if look.high_contrast { 1.5 } else { 0.0 };
        let hovered = hover_hit == Hit::Link(*id);
        let excit = !crate::links::is_inhibitory(j, model);
        let base = if excit { b.link_exc } else { b.link_inh };
        let color = if hovered { colors::lerp(base, if b.light { colors::BLACK } else { colors::WHITE }, 0.25) } else { base };
        let width = if hovered { width + 1.0 } else { width };
        if let Some((Target::Proj(hj), phase)) = &st.highlight {
            if hj == id {
                let w = if rm { 4.0 } else { 3.0 + (phase * std::f32::consts::TAU).sin() };
                painter.add(CubicBezierShape::from_points_stroke(s, false, Color32::TRANSPARENT, Stroke::new(width + w + 2.0, b.highlight)));
            }
        }
        if selection.contains(SelItem::Proj(*id)) {
            painter.add(CubicBezierShape::from_points_stroke(s, false, Color32::TRANSPARENT, Stroke::new(width + 6.0, with_alpha(b.selection, 60))));
            painter.add(CubicBezierShape::from_points_stroke(s, false, Color32::TRANSPARENT, Stroke::new(width + 3.0, with_alpha(b.selection, 140))));
        }
        painter.add(CubicBezierShape::from_points_stroke(s, false, Color32::TRANSPARENT, Stroke::new(width + 3.0, with_alpha(b.canvas_bg, 200))));
        if learn {
            // dashed like its shelf picture, with a small "learns" mark (a ring with a plus) in the middle
            for seg in dashed_polyline(&flatten(&s, crate::links::LINK_SAMPLES * 2), 10.0, 6.0) {
                painter.line_segment(seg, Stroke::new(width, color));
            }
            let mid = cubic_point(&s, 0.5);
            painter.circle(mid, 7.0, b.canvas_bg, Stroke::new(2.0, color));
            painter.line_segment([mid - vec2(3.5, 0.0), mid + vec2(3.5, 0.0)], Stroke::new(2.0, color));
            painter.line_segment([mid - vec2(0.0, 3.5), mid + vec2(0.0, 3.5)], Stroke::new(2.0, color));
        } else {
            painter.add(CubicBezierShape::from_points_stroke(s, false, Color32::TRANSPARENT, Stroke::new(width, color)));
        }
        if let Some(t) = newest_spike_age(history, j.pre).filter(|_| !rm).and_then(|age| spike_progress(age, j.delay_ms)) {
            // a 12 px dot with a glow in the link colour: the spike on its way (D11)
            let dot = cubic_point(&s, t);
            painter.circle_filled(dot, 8.0, with_alpha(base, 90));
            painter.circle_filled(dot, 6.0, b.spike_flash);
            painter.circle_stroke(dot, 6.0, Stroke::new(2.0, base));
        }
        let chord = (s[3] - s[0]).length();
        if chord > 30.0 {
            let tangent = (s[3] - s[2]).normalized();
            let tangent = if tangent.is_finite() { tangent } else { vec2(1.0, 0.0) };
            let perp = vec2(-tangent.y, tangent.x);
            let tip = s[3] - tangent * PORT_RADIUS_PX;
            // Excite ends in an arrowhead, Inhibit in a bar (─┤): told apart by shape, not only by colour
            if excit {
                let len = 10.0 + 1.5 * width;
                let half = 5.0 + 0.75 * width;
                let base_pt = tip - tangent * len;
                painter.add(Shape::convex_polygon(vec![tip, base_pt + perp * half, base_pt - perp * half], color, Stroke::NONE));
            } else {
                let len = 12.0 + 2.0 * width;
                let c = tip - tangent * 2.0;
                painter.line_segment([c + perp * (len / 2.0), c - perp * (len / 2.0)], Stroke::new(4.0, color));
            }
        }
        // the wire says what it is in words, only while pointed at or selected (D11)
        if hovered || selection.contains(SelItem::Proj(*id)) {
            let kind = if excit { "Excite" } else { "Inhibit" };
            let words = if learn {
                crate::links::learn_words(grown, &crate::links::strength(catalog, &j.synapse).unit)
            } else {
                crate::links::strength_word(model, catalog, *id).map_or(kind.to_string(), |w| format!("{kind} \u{b7} {w}"))
            };
            let g = painter.layout_no_wrap(words, FontId::proportional(11.5), b.card_title);
            let c = cubic_point(&s, 0.5);
            let chip = Rect::from_center_size(c, g.size() + vec2(8.0, 4.0));
            painter.rect_filled(chip, 6.0, b.chip_bg);
            painter.galley(chip.center() - g.size() / 2.0, g, b.card_title);
        }
    }

    // populations: z-order, visible ones, LOD assignment under the global budget
    let visible_world = view.s2w_rect(origin, rect);
    let mut vis: Vec<(PopId, Rect)> = Vec::new();
    let mut counts: Vec<u32> = Vec::new();
    for id in &model.z_order {
        let Some(p) = model.pops.get(id) else { continue };
        let body_s = view.w2s_rect(origin, body_rect(p.pos, p.size));
        if !is_visible(body_s.expand_y_top(HEADER_PX), rect) {
            continue;
        }
        vis.push((*id, body_s));
        counts.push(visible_count(&grid_layout(p.pos, p.size), visible_world));
    }
    let lods = assign_lod(zoom, &counts);
    let recent = history.recent_counts(ACTIVITY_WINDOW_MS);
    let mut glow = NeuronBatch { centers: vec![], colors: vec![], size_px: 0.63 * pitch_px(zoom), shape: Lod::Circles };
    let mut dots = NeuronBatch { centers: vec![], colors: vec![], size_px: (0.6 * pitch_px(zoom)).max(1.0), shape: Lod::Dots };
    let mut circles = NeuronBatch { centers: vec![], colors: vec![], size_px: 0.35 * pitch_px(zoom), shape: Lod::Circles };
    let dragging_link = matches!(&*st.interaction, InteractionState::DraggingLink { .. });
    let hovered_pop = match &hover_hit {
        Hit::Pop(p) => Some(*p),
        Hit::Neuron(n) => Some(n.pop),
        _ => None,
    };
    let mut label_jobs: Vec<(Pos2, String)> = Vec::new();
    let mut badge_spots: std::collections::BTreeMap<PopId, BadgeSpot> = std::collections::BTreeMap::new();
    let r_card = (8.0 * zoom).clamp(3.0, 12.0).round() as u8;
    for ((id, body_s), lod) in vis.iter().zip(lods.iter()) {
        let Some(p) = model.pops.get(id) else { continue };
        let pc = pop_color(id);
        if is_cell(model, catalog, *id) {
            let k = ui.ctx().animate_bool_with_time(egui::Id::unique(("selglow", id.0)), selection.contains(SelItem::Pop(*id)), crate::anim::dur(crate::anim::SELECT_GLOW_S, rm));
            let pulse = match &st.highlight {
                Some((Target::Pop(hp), phase)) if hp == id => Some(if rm { 3.0 } else { 2.0 + 2.0 * (phase * std::f32::consts::TAU).sin() }),
                _ => None,
            };
            let seen = crate::light::seen_flash(ui.ctx(), history, *id, 0, rm);
            let fill = crate::light::seen_fill(ui.ctx(), *id, 0, neuron_fill(model, history, NeuronRef { pop: *id, index: 0 }), seen.fast);
            let name = draw_cell(&painter, *body_s, p, CellState { fill, flash: seen.flash, color: pc, selected: k, hovered: hovered_pop == Some(*id), pulse, halo: !rm, dial: model.param(*id, crate::dial::PARAM).is_some() }, &b);
            badge_spots.insert(*id, BadgeSpot::Under(name.unwrap_or(Rect::from_center_size(body_s.center_bottom(), Vec2::ZERO))));
            continue;
        }
        if is_source(model, catalog, *id) {
            let k = ui.ctx().animate_bool_with_time(egui::Id::unique(("selglow", id.0)), selection.contains(SelItem::Pop(*id)), crate::anim::dur(crate::anim::SELECT_GLOW_S, rm));
            let pulse = match &st.highlight {
                Some((Target::Pop(hp), phase)) if hp == id => Some(if rm { 3.0 } else { 2.0 + 2.0 * (phase * std::f32::consts::TAU).sin() }),
                _ => None,
            };
            let seen = crate::light::seen_flash(ui.ctx(), history, *id, 0, rm);
            let icon = catalog.get(&p.component).map_or(crate::icons::comp_icon(&p.component, bionet_core::ir::Kind::Input), |c| crate::icons::comp_icon(&c.id, c.kind));
            let cs = CellState { fill: 0.0, flash: seen.flash, color: pc, selected: k, hovered: hovered_pop == Some(*id), pulse, halo: !rm, dial: false };
            let name = draw_source(&painter, *body_s, p, icon, cs, &b);
            badge_spots.insert(*id, BadgeSpot::Under(name.unwrap_or(Rect::from_center_size(body_s.center_bottom(), Vec2::ZERO))));
            continue;
        }
        let grid = grid_layout(p.pos, p.size);
        let header_on = show_label(*body_s);
        let header = Rect::from_min_max(body_s.left_top() - vec2(0.0, HEADER_PX), body_s.right_top());
        let card_rect = if header_on { Rect::from_min_max(header.min, body_s.max) } else { *body_s };
        let hovered_card = hovered_pop == Some(*id);
        if body_s.width() >= 40.0 && !look.high_contrast {
            painter.add(theme::card_shadow().as_shape(card_rect, r_card));
        }
        let body_fill = if hovered_card { b.card_body_hover } else { b.card_body };
        let body_corner = if header_on { CornerRadius { nw: 0, ne: 0, sw: r_card, se: r_card } } else { CornerRadius::same(r_card) };
        let cluster = is_cluster(model, catalog, *id);
        match lod {
            Lod::Blob if !cluster => {
                let (full, busy) = crate::light::group_light(ui.ctx(), history, *id, history.activity(&recent, *id, p.size), rm);
                let fill = theme::mix(b.card_body, pc, 0.25 + 0.75 * busy);
                let fill = if full { colors::lerp(fill, b.spike_flash, 0.4 * group_flash(history, *id)) } else { fill };
                painter.rect_filled(*body_s, body_s.width().min(body_s.height()) / 2.0, fill);
                if let Some(f) = selection.focus.filter(|f| f.pop == *id) {
                    painter.circle_filled(view.w2s(origin, grid.neuron_pos(f.index)), 3.0, b.focus);
                }
            }
            _ => {
                painter.rect_filled(*body_s, body_corner, body_fill);
            }
        }
        if header_on {
            let tint = if look.high_contrast { b.card_body } else { theme::mix(b.card_body, pc, 0.30) };
            painter.rect_filled(header, CornerRadius { nw: r_card, ne: r_card, sw: 0, se: 0 }, tint);
            painter.rect_filled(Rect::from_min_max(header.min, pos2(header.max.x, header.min.y + 2.0)), CornerRadius { nw: r_card.min(2), ne: r_card.min(2), sw: 0, se: 0 }, pc);
            let (cid, ckind) = catalog.get(&p.component).map(|c| (c.id.clone(), c.kind)).unwrap_or((p.component.clone(), bionet_core::ir::Kind::Neuron));
            let icon_rect = Rect::from_min_size(pos2(header.min.x + 5.0, header.center().y - 7.0 + 1.0), vec2(14.0, 14.0));
            painter.extend(crate::icons::comp_icon_shapes(crate::icons::comp_icon(&cid, ckind), icon_rect, pc, tint));
            let ng = painter.layout_no_wrap(crate::inspector::count_text(p.size), FontId::proportional(11.0), b.card_title);
            let name_font = FontId::new(12.5, theme::bold());
            let name_w = painter.layout_no_wrap(p.name.clone(), name_font.clone(), b.card_title).size().x;
            let name_end = header.min.x + HEADER_NAME_X + name_w + 6.0;
            let beside = pos2(header.max.x + 4.0, header.center().y);
            match header_layout(header.width(), name_w, ng.size().x) {
                HeaderLayout::Full => {
                    badge_spots.insert(*id, BadgeSpot::After { from: pos2(name_end, header.center().y), until: header.max.x - 12.0 - ng.size().x, beside });
                    painter.galley(pos2(header.max.x - 6.0 - ng.size().x, header.center().y - ng.size().y / 2.0 + 1.0), ng.clone(), b.card_title);
                    let tg = painter.layout_no_wrap(p.name.clone(), name_font, b.card_title);
                    painter.galley(pos2(header.min.x + HEADER_NAME_X, header.center().y - tg.size().y / 2.0 + 1.0), tg, b.card_title);
                }
                HeaderLayout::NameOnly => {
                    badge_spots.insert(*id, BadgeSpot::After { from: pos2(name_end, header.center().y), until: header.max.x - 6.0, beside });
                    let tg = painter.layout_no_wrap(p.name.clone(), name_font, b.card_title);
                    painter.galley(pos2(header.min.x + HEADER_NAME_X, header.center().y - tg.size().y / 2.0 + 1.0), tg, b.card_title);
                }
                HeaderLayout::Above => {
                    // the card is too narrow for its name: a name tag above the card instead of "fe_st…" (P2-19)
                    let tg = painter.layout_no_wrap(p.name.clone(), FontId::new(11.5, theme::bold()), b.card_title);
                    let tag = Rect::from_min_size(pos2(header.min.x, header.min.y - tg.size().y - 7.0), tg.size() + vec2(10.0, 4.0));
                    painter.rect_filled(tag, CornerRadius::same(4), theme::mix(b.card_body, pc, 0.30));
                    badge_spots.insert(*id, BadgeSpot::After { from: pos2(tag.max.x + 4.0, tag.center().y), until: f32::INFINITY, beside });
                    painter.galley(tag.min + vec2(5.0, 2.0), tg, b.card_title);
                }
            }
        }
        painter.rect_stroke(card_rect, r_card, Stroke::new(if look.high_contrast { 1.5 } else { 1.0 }, b.card_border), StrokeKind::Inside);
        if cluster {
            for i in 0..p.size {
                let c = crate::geom::cluster_pos(*body_s, p.size, i);
                let r = crate::geom::cluster_radius(*body_s, p.size);
                let seen = crate::light::seen_flash(ui.ctx(), history, *id, i, rm);
                let flash = seen.flash;
                if catalog.get(&p.component).is_some_and(|ir| ir.kind == bionet_core::ir::Kind::Input) {
                    // only a full flash lights the dot; a fast one glows as a ring around it (M1)
                    let dot = 0.55 * r * (1.0 + 0.4 * flash.full);
                    painter.circle_filled(c, dot, colors::lerp(theme::mix(b.card_body, pc, 0.7), b.spike_flash, flash.full));
                    if flash.glow > 0.0 {
                        painter.circle_stroke(c, dot + 2.0, Stroke::new(2.0, with_alpha(crate::paint::glow_color(pc), (255.0 * flash.glow) as u8)));
                    }
                    continue;
                }
                let cell = Rect::from_center_size(c, vec2(2.8 * r, r / 0.3));
                let fill = crate::light::seen_fill(ui.ctx(), *id, i, neuron_fill(model, history, NeuronRef { pop: *id, index: i }), seen.fast);
                let look = crate::paint::CellLook { fill, flash, color: pc, body_bg: b.card_body, flash_color: b.spike_flash, ring_color: b.card_sub, halo: !rm, flipped: p.flipped, double: false };
                crate::paint::paint_cell(&painter, cell, &look);
            }
        } else if *lod != Lod::Blob {
            let (cols, rows) = visible_cells(&grid, visible_world);
            let batch = if *lod == Lod::Dots { &mut dots } else { &mut circles };
            let labels = *lod == Lod::Circles && show_index_labels(zoom);
            // a group firing in step faster than three times a second is a steady lit grid, not white pulses (M1)
            let (full, busy) = crate::light::group_light(ui.ctx(), history, *id, history.activity(&recent, *id, p.size), rm);
            let lit = if b.light { pc } else { crate::paint::glow_color(pc) };
            let idle = colors::lerp(theme::mix(b.card_body, pc, 0.55), lit, 0.6 * busy);
            for r in rows {
                for c in cols.clone() {
                    let idx = r * grid.cols + c;
                    if idx >= p.size {
                        continue;
                    }
                    let center = view.w2s(origin, grid.neuron_pos(idx));
                    batch.centers.push(center);
                    let level = if full { history.flash_level(*id, idx) } else { 0.0 };
                    batch.colors.push(if level > 0.0 { colors::lerp(idle, b.spike_flash, crate::anim::easing::cubic_out(level)) } else { idle });
                    if level > 0.3 && *lod == Lod::Circles {
                        glow.centers.push(center);
                        glow.colors.push(with_alpha(pc, (90.0 * level) as u8));
                    }
                    if labels {
                        label_jobs.push((center + vec2(0.0, 0.5 * pitch_px(zoom)), idx.to_string()));
                    }
                }
            }
        }
        if let Some((Target::Pop(hp), phase)) = &st.highlight {
            if hp == id {
                let w = if rm { 3.0 } else { 2.0 + 2.0 * (phase * std::f32::consts::TAU).sin() };
                painter.rect_stroke(card_rect.expand(6.0), r_card as f32 + 6.0, Stroke::new(w.max(0.5), b.highlight), StrokeKind::Outside);
            }
        }
        let selected = selection.contains(SelItem::Pop(*id));
        let k = ui.ctx().animate_bool_with_time(egui::Id::unique(("selglow", id.0)), selected, crate::anim::dur(crate::anim::SELECT_GLOW_S, rm));
        if k > 0.0 {
            let a = |base: u8| (base as f32 * k) as u8;
            let sel = b.selection;
            // one accent ring, a little apart from the card's own border
            let w = if look.high_contrast { 3.0 } else { 2.0 };
            painter.rect_stroke(card_rect.expand(3.0), r_card as f32 + 3.0, Stroke::new(w, with_alpha(sel, a(255))), StrokeKind::Outside);
        } else if hovered_card {
            painter.rect_stroke(card_rect, r_card, Stroke::new(if look.high_contrast { 2.5 } else { 1.5 }, with_alpha(b.selection, 140)), StrokeKind::Outside);
        }
    }
    let drawn_neurons = (dots.centers.len() + circles.centers.len()) as u32;
    let mesh_vertices = (dots.centers.len() * 4 + circles.centers.len() * (crate::paint::circle_segments(circles.size_px) + 1)) as u32;
    submit_neurons(&painter, &glow);
    submit_neurons(&painter, &dots);
    submit_neurons(&painter, &circles);
    for (pos, text) in label_jobs {
        painter.text(pos, Align2::CENTER_TOP, text, FontId::proportional(9.0), b.card_sub);
    }
    // each group's firing rate on its own part, in its kind colour, while it runs and after (R4b, M4)
    if let Some(t_end) = st.rate_badges.filter(|_| history.latest_step.is_some()) {
        let rates = group_rates(model, history, t_end);
        for (id, body_s) in &vis {
            let Some(hz) = rates.get(id).filter(|_| body_s.width() >= 24.0) else { continue };
            let col = pop_color(id);
            let g = painter.layout_no_wrap(rate_label(shown_rate(ui.ctx(), *id, *hz)), FontId::new(11.0, theme::bold()), col);
            let spot = badge_spots.get(id).copied().unwrap_or(BadgeSpot::After { from: pos2(body_s.right() + 4.0, body_s.top() + 10.0), until: f32::INFINITY, beside: pos2(body_s.right() + 4.0, body_s.top() + 10.0) });
            let pill = spot.place(g.size() + vec2(8.0, 4.0));
            painter.rect_filled(pill, 6.0, b.chip_bg);
            painter.galley(pill.min + vec2(4.0, 2.0), g, col);
        }
    }
    // focused neuron ring (dots / circles LODs)
    if let Some(f) = selection.focus {
        if let Some(p) = model.pops.get(&f.pop) {
            if is_cluster(model, catalog, f.pop) {
                let body_s = view.w2s_rect(origin, body_rect(p.pos, p.size));
                painter.circle_stroke(crate::geom::cluster_pos(body_s, p.size, f.index), 1.25 * crate::geom::cluster_radius(body_s, p.size), Stroke::new(2.0, b.focus));
            } else if vis.iter().zip(lods.iter()).any(|((id, _), l)| *id == f.pop && *l != Lod::Blob) {
                let c = view.w2s(origin, grid_layout(p.pos, p.size).neuron_pos(f.index));
                painter.circle_stroke(c, (0.5 * pitch_px(zoom)).max(3.0), Stroke::new(2.0, b.focus));
            }
        }
    }
    // ports: out ports filled, in ports hollow
    for ((id, body_s), _) in vis.iter().zip(lods.iter()) {
        if !(show_ports(*body_s) || dragging_link) {
            continue;
        }
        let Some(p) = model.pops.get(id) else { continue };
        let body = body_rect(p.pos, p.size);
        for dir in [PortDir::In, PortDir::Out] {
            let ports = catalog.ports(&p.component, dir);
            for (k, decl) in ports.iter().enumerate() {
                let c = view.w2s(origin, crate::geom::port_pos_flipped(body, dir, k, ports.len(), p.flipped));
                let col = b.ink(colors::port_type_color(decl.ty));
                let hov = matches!(&hover_hit, Hit::Port(pr) if pr.pop == *id && pr.port == decl.name && pr.dir == dir);
                let rad = PORT_RADIUS_PX + if hov { 2.0 } else { 0.0 };
                if hov {
                    painter.circle_filled(c, PORT_RADIUS_PX + 6.0, with_alpha(col, 50));
                }
                if look.high_contrast {
                    painter.circle_stroke(c, rad + 1.0, Stroke::new(1.0, colors::WHITE));
                }
                match dir {
                    PortDir::Out => {
                        painter.circle_filled(c, rad + 1.5, b.card_body);
                        painter.circle_filled(c, rad, col);
                    }
                    PortDir::In => {
                        painter.circle_filled(c, rad, b.canvas_bg);
                        painter.circle_stroke(c, rad, Stroke::new(2.0, col));
                    }
                }
            }
        }
    }
    // interaction overlays
    match &*st.interaction {
        InteractionState::BoxSelecting { start_world, current_world, .. } => {
            let r = Rect::from_two_pos(view.w2s(origin, *start_world), view.w2s(origin, *current_world));
            painter.rect_filled(r, 0.0, with_alpha(b.selection, 24));
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, b.selection), StrokeKind::Inside);
        }
        InteractionState::DraggingLink { from, cursor_screen, snap } => {
            if let Some(a) = model.port_world_pos(catalog, from.pop, &from.port, PortDir::Out) {
                let a_s = view.w2s(origin, a);
                let (target, color, invalid_reason) = match snap {
                    Some(SnapTarget::Valid { to, .. }) => {
                        let t = model.port_world_pos(catalog, to.pop, &to.port, PortDir::In).map(|w| view.w2s(origin, w)).unwrap_or(*cursor_screen);
                        (t, b.link_exc, None)
                    }
                    Some(SnapTarget::Invalid { reason, .. }) => (*cursor_screen, b.snap_invalid, Some(reason.clone())),
                    None => (*cursor_screen, b.card_sub, None),
                };
                let d = ((target.x - a_s.x).abs() * 0.5).max(40.0);
                let pts = [a_s, a_s + vec2(d, 0.0), target - vec2(d, 0.0), target];
                if let Some(reason) = invalid_reason {
                    for seg in dashed_polyline(&flatten(&pts, 24), 6.0, 4.0) {
                        painter.line_segment(seg, Stroke::new(2.0, color));
                    }
                    let g = painter.layout(reason, FontId::proportional(12.0), b.snap_invalid, 260.0);
                    let chip = Rect::from_min_size(target + vec2(12.0, 12.0), g.size() + vec2(10.0, 6.0));
                    painter.rect_filled(chip, 6.0, b.chip_bg);
                    painter.galley(chip.min + vec2(5.0, 3.0), g, b.snap_invalid);
                } else {
                    painter.add(CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(2.0, color)));
                }
            }
        }
        _ => {}
    }
    // DnD ghost: a card silhouette
    if let Some(payload) = egui::DragAndDrop::payload::<PaletteDrag>(ui.ctx()).filter(|_| over_rect) {
        if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
            let kind = catalog.get(&payload.component).map(|c| c.kind).unwrap_or(bionet_core::ir::Kind::Neuron);
            let role = match kind {
                bionet_core::ir::Kind::Input => colors::ORANGE,
                bionet_core::ir::Kind::Neuron => colors::SKY_BLUE,
                _ => colors::REDDISH_PURPLE,
            };
            let body = Rect::from_center_size(p, BODY_MIN_SIZE * zoom);
            painter.rect_filled(body, CornerRadius { nw: 0, ne: 0, sw: r_card, se: r_card }, with_alpha(b.card_body, 120));
            painter.rect_filled(Rect::from_min_max(body.left_top() - vec2(0.0, HEADER_PX), body.right_top()), CornerRadius { nw: r_card, ne: r_card, sw: 0, se: 0 }, with_alpha(role, 120));
        }
    }
    let mut edits = Vec::new();
    for (id, body_s) in &dials {
        let max = st.dials.lesson_max(*id).or_else(|| model.pops.get(id).and_then(|p| catalog.get(&p.component)).and_then(|c| c.params.iter().find(|d| d.name == crate::dial::PARAM)).and_then(|d| d.max)).unwrap_or(crate::dial::FULL_PA);
        let turn = st.dials.turn(*id, st.locked);
        edits.extend(crate::dial::dial_ui(ui, model, *id, *body_s, &turn, max, pop_color(id), &b));
    }
    if let (Some(at), Some(j)) = (chip_at, selection.single_proj()) {
        edits.extend(crate::coach::link_chip(ui, at, model, catalog, j, st.offer_learn));
    }
    let coach = coach_rect.and_then(|r| crate::coach::coach_line(ui, r, st.problems, st.coach_accent));
    let fix_card = fix_rect.is_some_and(|r| crate::coach::fix_link(ui, r));
    // 5. hover tooltips
    let tip = match &hover_hit {
        Hit::Link(j) => model.projs.get(j).map(|p| crate::links::link_readout(p, model, catalog, history, st.link_delays)),
        Hit::Port(pr) => Some(port_tip(pr.dir).to_string()),
        Hit::Neuron(n) => model.pops.get(&n.pop).map(|p| neuron_tip(p, n.index, is_cell(model, catalog, n.pop), on_firing_ring(model, n.pop, &view, origin, input.pointer))),
        Hit::Pop(p) => model.pops.get(p).filter(|p| catalog.get(&p.component).is_some_and(|ir| ir.kind == bionet_core::ir::Kind::Input)).map(input_tip),
        _ => None,
    };
    // at the pointer, not at the canvas corner where a big widget's tooltip goes by default (D13), and above it on a
    // part whose name is under it, so the tooltip never covers that name (Designer later 10)
    if let Some(t) = tip {
        let bare = |p: PopId| is_cell(model, catalog, p) || is_source(model, catalog, p);
        let above = match &hover_hit {
            Hit::Neuron(n) => bare(n.pop),
            Hit::Pop(p) => bare(*p),
            Hit::Port(pr) => bare(pr.pop),
            _ => false,
        };
        canvas_tip(&response, t, above);
    }

    CanvasOutput { actions, edits, coach, fix_card, dropped, rect, drawn_neurons, mesh_vertices, outcome }
}

/// A tooltip at the pointer: below it, or above it when `above`.
fn canvas_tip(response: &egui::Response, text: String, above: bool) {
    let mut tip = egui::Tooltip::for_enabled(response).at_pointer().gap(12.0);
    if above {
        tip.popup = tip.popup.align(egui::RectAlign::TOP_START).align_alternatives(&[egui::RectAlign::TOP_END]);
    }
    tip.show(|ui| {
        ui.set_max_width(ui.spacing().tooltip_width);
        ui.label(text);
    });
}

/// Port tooltips in plain words (D13).
fn port_tip(dir: PortDir) -> &'static str {
    match dir {
        PortDir::In => "in: inputs arrive here",
        PortDir::Out => "out: spikes leave here",
    }
}

/// The tooltip of a neuron under the pointer: a one-cell group by its name, a cell of a group by its number.
fn neuron_tip(p: &crate::model::Population, index: u32, single: bool, ring: bool) -> String {
    match (single, ring) {
        (true, true) => "firing line: when the voltage fills the body up to here, the neuron fires".to_string(),
        (true, false) => format!("{} \u{b7} click to see its voltage", p.name),
        (false, _) => format!("{} \u{b7} cell {index} \u{b7} click to see its voltage", p.name),
    }
}

/// The tooltip of an input part: it sends spikes and has no voltage to show (N8).
fn input_tip(p: &crate::model::Population) -> String {
    let n = if p.size == 1 { "1 source".to_string() } else { format!("{} sources", p.size) };
    format!("{} \u{b7} {n} of spikes \u{b7} click to select", p.name)
}

/// True when the pointer is on the dashed firing line of a one-cell neuron.
fn on_firing_ring(model: &NetworkModel, pop: PopId, view: &ViewTransform, origin: Pos2, pointer: Option<Pos2>) -> bool {
    let (Some(p), Some(at)) = (model.pops.get(&pop), pointer) else { return false };
    let body = view.w2s_rect(origin, body_rect(p.pos, p.size));
    let ring = crate::paint::firing_ring_radius(crate::paint::cell_radius(body));
    ring >= 8.0 && ((at - body.center()).length() - ring).abs() <= 3.0
}

/// What a cell shows this frame.
struct CellState {
    fill: f32,
    flash: Flash,
    color: Color32,
    /// Selection glow, 0..=1 (animated).
    selected: f32,
    hovered: bool,
    /// Highlight ring width while a lesson or the Coach points at it.
    pulse: Option<f32>,
    halo: bool,
    /// It has a Push dial (the name keeps clear of it).
    dial: bool,
}

/// A one-cell group: the cell, its name under it, and its selection, hover and highlight rings. Returns where the
/// name went.
fn draw_cell(painter: &egui::Painter, body_s: Rect, p: &crate::model::Population, cs: CellState, b: &theme::Bench) -> Option<Rect> {
    let double = colors::SECOND_OF_ROLE.iter().any(|c| b.ink(*c) == cs.color);
    let look = crate::paint::CellLook { fill: cs.fill, flash: cs.flash, color: cs.color, body_bg: b.card_body, flash_color: b.spike_flash, ring_color: b.card_sub, halo: cs.halo, flipped: p.flipped, double };
    crate::paint::paint_cell(painter, body_s, &look);
    let c = body_s.center();
    let r = crate::paint::cell_radius(body_s);
    // the rings stay outside a double outline
    let out = if double { 4.0 } else { 0.0 };
    if let Some(w) = cs.pulse {
        painter.circle_stroke(c, r + 9.0 + out, Stroke::new(w.max(0.5), b.highlight));
    }
    if cs.selected > 0.0 {
        painter.circle_stroke(c, r + 5.0 + out, Stroke::new(2.0, with_alpha(b.selection, (255.0 * cs.selected) as u8)));
    } else if cs.hovered {
        painter.circle_stroke(c, r + 3.0 + out, Stroke::new(1.5, with_alpha(b.selection, 140)));
    }
    if !show_label(body_s) {
        return None;
    }
    let g = painter.layout_no_wrap(p.name.clone(), FontId::new(12.5, theme::bold()), b.card_title);
    let dial = (cs.dial && r >= DIAL_MIN_R).then(|| crate::dial::dial_center(body_s, p.flipped));
    let at = pos2(name_left(c.x, g.size().x, dial, p.flipped), body_s.bottom() + 2.0);
    let rect = Rect::from_min_size(at, g.size());
    painter.galley(at, g, b.card_title);
    Some(rect)
}

/// The side of a source glyph in a body `body_s` (as wide as a cell is round there).
pub fn source_rect(body_s: Rect) -> Rect {
    let side = 2.0 * crate::paint::cell_radius(body_s);
    Rect::from_center_size(body_s.center(), vec2(side, side))
}

/// A one-cell input as a source glyph (Designer later 6): its icon in a rounded square that lights up on a spike, a
/// short axon to its out dot, its name under it, and the same rings as a cell. Returns where the name went.
fn draw_source(painter: &egui::Painter, body_s: Rect, p: &crate::model::Population, icon: crate::icons::CompIcon, cs: CellState, b: &theme::Bench) -> Option<Rect> {
    let g = source_rect(body_s);
    let corner = 0.25 * g.width();
    let w = (0.07 * body_s.height()).clamp(1.5, 4.0);
    let out_x = if p.flipped { body_s.left() } else { body_s.right() };
    let edge = if p.flipped { g.left() } else { g.right() };
    painter.line_segment([pos2(edge, g.center().y), pos2(out_x, g.center().y)], Stroke::new(w, cs.color));
    let flash = cs.flash.full.clamp(0.0, 1.0);
    if flash > 0.0 && cs.halo {
        painter.rect_filled(g.expand(0.2 * g.width() * (1.0 - flash)), corner * 1.4, with_alpha(cs.color, (90.0 * flash) as u8));
    }
    let bg = colors::lerp(b.card_body, b.spike_flash, flash);
    painter.rect_filled(g, corner, bg);
    let glow = cs.flash.glow.clamp(0.0, 1.0);
    let edge_color = colors::lerp(cs.color, crate::paint::glow_color(cs.color), glow);
    painter.rect_stroke(g, corner, Stroke::new(if glow > 0.0 { w.max(3.0) } else { w }, edge_color), StrokeKind::Inside);
    if g.width() >= 14.0 {
        painter.extend(crate::icons::comp_icon_shapes(icon, g.shrink(0.22 * g.width()), cs.color, bg));
    }
    if let Some(pw) = cs.pulse {
        painter.rect_stroke(g.expand(9.0), corner + 9.0, Stroke::new(pw.max(0.5), b.highlight), StrokeKind::Outside);
    }
    if cs.selected > 0.0 {
        painter.rect_stroke(g.expand(5.0), corner + 5.0, Stroke::new(2.0, with_alpha(b.selection, (255.0 * cs.selected) as u8)), StrokeKind::Outside);
    } else if cs.hovered {
        painter.rect_stroke(g.expand(3.0), corner + 3.0, Stroke::new(1.5, with_alpha(b.selection, 140)), StrokeKind::Outside);
    }
    if !show_label(body_s) {
        return None;
    }
    let ng = painter.layout_no_wrap(p.name.clone(), FontId::new(12.5, theme::bold()), b.card_title);
    let at = pos2(g.center().x - ng.size().x / 2.0, body_s.bottom() + 2.0);
    let rect = Rect::from_min_size(at, ng.size());
    painter.galley(at, ng, b.card_title);
    Some(rect)
}

/// Cells this small hide their Push dial (it could not be grabbed).
const DIAL_MIN_R: f32 = 10.0;

/// Left edge of a cell's name under its body: centred, moved aside to stay 8 px clear of the Push dial (DN7).
pub fn name_left(cx: f32, w: f32, dial: Option<(Pos2, f32)>, flipped: bool) -> f32 {
    let centred = cx - w / 2.0;
    match dial {
        Some((c, r)) if !flipped => centred.max(c.x + r + 8.0),
        Some((c, r)) => centred.min(c.x - r - 8.0 - w),
        None => centred,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_name_keeps_clear_of_its_dial() {
        // dial at x 100 with radius 20 on the left: the 80 px name centred at 110 moves right of 128
        assert_eq!(name_left(110.0, 80.0, Some((pos2(100.0, 0.0), 20.0)), false), 128.0);
        assert_eq!(name_left(300.0, 80.0, Some((pos2(100.0, 0.0), 20.0)), false), 260.0, "far enough: centred");
        assert_eq!(name_left(110.0, 80.0, None, false), 70.0);
        // a flipped cell has its dial on the right: the name ends 8 px before it
        assert_eq!(name_left(110.0, 80.0, Some((pos2(130.0, 0.0), 20.0)), true), 22.0);
    }

    #[test]
    fn a_cell_near_its_firing_line_is_not_full() {
        // reset -70, firing line -50: 2 mV below the line stays clearly under the ring, a fast-firing cell above it
        let near = voltage_fill(-52.0, -70.0, -50.0);
        assert!(near < crate::light::FAST_FILL - 0.1, "{near}");
        assert_eq!(voltage_fill(-50.0, -70.0, -50.0), SUB_FILL_MAX);
        assert_eq!(voltage_fill(-80.0, -70.0, -50.0), 0.0);
        assert!(voltage_fill(-60.0, -70.0, -50.0) > 0.4);
    }

    #[test]
    fn a_spike_runs_along_its_link_then_is_gone() {
        assert_eq!(spike_progress(0.0, 1.5), Some(0.0));
        assert_eq!(spike_progress(1.5, 1.5), Some(0.5), "short links still take a flash to cross");
        assert_eq!(spike_progress(5.0, 10.0), Some(0.5));
        assert_eq!(spike_progress(3.0, 1.5), None);
    }
}

#[cfg(all(test, feature = "mock"))]
mod bench_tests {
    use crate::headless::Headless;
    use crate::ids::SelItem;
    use crate::snap::PortRef;
    use bionet_core::ports::PortDir;
    use egui::{pos2, vec2};

    fn texts(h: &Headless) -> Vec<(String, egui::Rect)> {
        crate::shot::visible_texts(&h.last_shapes, h.screen)
    }

    /// Two linked neurons, fitted.
    fn linked_pair(h: &mut Headless) -> (crate::ids::PopId, crate::ids::PopId, crate::ids::ProjId) {
        h.frames(8);
        let (c, m) = (&h.app.catalog, &mut h.app.model);
        let a = m.add_part(c, "bionet.lif", pos2(0.0, 0.0)).unwrap();
        let b = m.add_part(c, "bionet.lif", pos2(400.0, 0.0)).unwrap();
        let j = m.add_link(c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In }, "bionet.exp_cond");
        h.app.pending_fit = true;
        h.frames(5);
        (a, b, j)
    }

    /// L4: a part dragged from the shelf onto a wire lands off it, and the view (so every other part) stays put.
    #[test]
    fn a_drop_on_a_wire_lands_off_it_and_nothing_else_moves() {
        let mut h = Headless::new();
        let (_, _, j) = linked_pair(&mut h);
        let wire = crate::links::flatten(&crate::hit::link_geoms(&h.app.model, &h.app.catalog)[&j].pts, 48);
        let view = h.app.view;
        let source = texts(&h).into_iter().find(|(t, r)| t == "Neuron" && r.center().x < h.app.canvas_rect.left()).expect("shelf tile").1.center();
        let target = h.screen_of_world(crate::links::cubic_point(&crate::hit::link_geoms(&h.app.model, &h.app.catalog)[&j].pts, 0.5));
        h.press(source);
        h.hover(source + vec2(15.0, 0.0));
        h.hover(target);
        h.release(target);
        h.frames(3);
        assert_eq!(h.app.model.pops.len(), 3);
        let new = h.app.selection.single_pop().expect("the dropped part is selected");
        let body = h.app.model.body(new).unwrap();
        assert!(!wire.iter().any(|p| body.contains(*p)), "the part covers the wire: {body:?}");
        assert_eq!(h.app.view, view, "the bench did not refit");
    }

    /// Designer later 10: a cell's tooltip opens above the pointer, clear of the cell's name under it.
    #[test]
    fn a_cell_tooltip_keeps_off_its_name() {
        let mut h = Headless::new();
        let (a, _, _) = linked_pair(&mut h);
        let name = h.app.model.pops[&a].name.clone();
        let at = h.screen_of_world(h.app.model.body(a).unwrap().center() + vec2(0.0, 12.0));
        h.hover(at);
        h.frames(50);
        let all = texts(&h);
        let tip = all.iter().find(|(t, _)| t.contains("click to see its voltage")).expect("the tooltip shows").1;
        let label = all.iter().filter(|(t, r)| *t == name && h.app.canvas_rect.contains(r.center())).map(|(_, r)| *r).next().expect("the name is on the canvas");
        assert!(!tip.intersects(label), "tooltip {tip:?} covers the name {label:?}");
        assert!(tip.bottom() <= at.y, "above the pointer: {tip:?}");
    }

    /// Designer later 6: a one-cell input is a compact glyph with its name under it, not a card with a header.
    #[test]
    fn a_one_cell_input_is_a_compact_glyph() {
        let mut h = Headless::new();
        h.frames(8);
        let (c, m) = (&h.app.catalog, &mut h.app.model);
        let s = m.add_part(c, "bionet.single_spike", pos2(0.0, 0.0)).unwrap();
        let n = m.add_part(c, "bionet.lif", pos2(300.0, 0.0)).unwrap();
        assert!(super::is_source(m, c, s) && !super::is_source(m, c, n));
        h.app.pending_fit = true;
        h.frames(5);
        let body = h.app.view.w2s_rect(h.app.canvas_rect.min, h.app.model.body(s).unwrap());
        let name = h.app.model.pops[&s].name.clone();
        let label = texts(&h).into_iter().find(|(t, r)| *t == name && h.app.canvas_rect.contains(r.center())).expect("the name shows").1;
        assert!(label.top() >= body.bottom() - 1.0, "the name is under the glyph: {label:?} {body:?}");
        let glyph = super::source_rect(body);
        assert!(glyph.width() < 0.8 * body.width(), "compact: {glyph:?} in {body:?}");
    }

    fn chip_texts(h: &Headless) -> Vec<String> {
        let canvas = h.app.canvas_rect;
        texts(h).into_iter().filter(|(_, r)| canvas.contains(r.center())).map(|(t, _)| t).collect()
    }

    /// Designer later 5: the free bench's link chip offers Learn; a Stage 2 lesson's does not, and its chip closes
    /// when the step changes.
    #[test]
    fn the_link_chip_offers_learn_only_where_learning_is_taught() {
        let mut h = Headless::new();
        let (_, _, j) = linked_pair(&mut h);
        h.app.selection.select_only(SelItem::Proj(j));
        h.frames(4);
        let free = chip_texts(&h);
        assert!(free.iter().any(|t| t == "Inhibit") && free.iter().any(|t| t == "Learn"), "{free:?}");

        let src = include_str!("../../../tutorial/path/s2_connect/p2_3_excite_or_inhibit/lesson.json");
        let lesson = bionet_lesson::Lesson::from_json(src).unwrap();
        h.app.lessons.push(crate::lesson::LessonEntry { dir: "p2_3".into(), number: 3, lesson: Ok(lesson) });
        h.app.start_lesson(h.app.lessons.len() - 1).expect("start");
        h.frames(5);
        assert!(!h.app.offer_learn());
        let link = *h.app.model.projs.keys().next().expect("the lesson has links");
        h.app.selection.select_only(SelItem::Proj(link));
        h.frames(4);
        let lesson_chip = chip_texts(&h);
        assert!(lesson_chip.iter().any(|t| t == "Inhibit") && !lesson_chip.iter().any(|t| t == "Learn"), "{lesson_chip:?}");
        let next = h.app.lesson.as_ref().unwrap().current + 1;
        h.app.enter_step(next);
        h.frames(2);
        assert!(h.app.selection.projs().is_empty(), "the chip closes on the next step");
    }
}
