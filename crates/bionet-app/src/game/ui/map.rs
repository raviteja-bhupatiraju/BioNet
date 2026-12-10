//! World map (plan sections 3 and 14.5): world list, the level path as a snake, and the level card.
//! At >= 1100 px three columns; narrower, a chip row of worlds with the path and the card side by side (or, when
//! even that does not fit, one scrolling column with the card under the path). The map
//! never animates while idle; the `UP NEXT` pulse runs 2 s after opening (none with reduce motion).
use super::Action;
use crate::app::BioNetApp;
use crate::game::campaign::{Availability, CNode, CWorld, NodeState};
use crate::game::copy;
use crate::game::data::NodeKind;
use crate::game::icons::{self, GameIcon};
use crate::theme::{self, Tokens};
use egui::{pos2, vec2, Color32, Pos2, Rect, Sense, Stroke, Ui};

pub const PER_ROW: usize = 5;
/// Cell width range of the snake (it follows the column width; titles wrap to two lines inside a cell).
pub const CELL_W: (f32, f32) = (104.0, 150.0);
/// Margin left and right of the snake: the connector between two rows runs there, outside the end node.
pub const SIDE: f32 = 30.0;
/// Room above a row centre (the `UP NEXT` chip, the `Coming soon` label).
pub const TOP: f32 = 56.0;
/// Room below a row centre (stars and a two-line title).
pub const BELOW: f32 = 86.0;
/// Extra room under a row whose levels have labs or mini-games: they sit in a tray under their level.
pub const LANE: f32 = 52.0;
/// Radius of lab and mini-game nodes, and the spacing of nodes in a tray.
pub const SIDE_R: f32 = 14.0;
pub const SIDE_GAP: f32 = 34.0;
/// Lines of a node title before it ends with an ellipsis.
pub const TITLE_ROWS: usize = 2;
pub const WIDE_MIN: f32 = 1100.0;
/// Narrowest snake (minimum cell width).
pub const PATH_MIN_W: f32 = 2.0 * SIDE + PER_ROW as f32 * CELL_W.0;
/// Level card width when the path and the card share a narrow window (900 to 1100 px).
pub const SIDE_CARD_W: f32 = 260.0;
pub const PULSE_S: f64 = 2.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapUi {
    pub world: usize,
    pub selected: Option<String>,
    pub opened_s: Option<f64>,
    /// Keyboard focus along the main path.
    pub focus: usize,
}

/// Snake order: main-path index -> (row, column), odd rows reversed (PiSim quest.rs).
pub fn snake_cell(i: usize) -> (usize, usize) {
    let row = i / PER_ROW;
    let col = i % PER_ROW;
    (row, if row % 2 == 1 { PER_ROW - 1 - col } else { col })
}

/// Cell width for a path area `avail` px wide.
pub fn cell_width(avail: f32) -> f32 {
    ((avail - 2.0 * SIDE) / PER_ROW as f32).clamp(CELL_W.0, CELL_W.1)
}

pub fn radius(kind: NodeKind) -> f32 {
    match kind {
        NodeKind::Boss => 30.0,
        NodeKind::Level => 24.0,
        NodeKind::Lab | NodeKind::Minigame => SIDE_R,
    }
}

/// Node centres of a world (relative to the path origin) and the size of the path area. Main nodes follow the
/// snake; labs and mini-games sit in a tray centred under the level they attach to, below its title, so they
/// never sit on a path line or under another title (usability P2-16).
#[derive(Clone, Debug, PartialEq)]
pub struct MapLayout {
    pub pos: Vec<(f32, f32)>,
    pub row_y: Vec<f32>,
    pub cell_w: f32,
    pub size: (f32, f32),
    /// Tray rects (min x, min y, max x, max y) under levels with side nodes.
    pub trays: Vec<(f32, f32, f32, f32)>,
}

pub fn layout(w: &CWorld, cell_w: f32) -> MapLayout {
    let main: Vec<usize> = (0..w.nodes.len()).filter(|k| w.nodes[*k].kind.is_main()).collect();
    let rows = main.len().div_ceil(PER_ROW).max(1);
    // side nodes per main index (unattached ones hang under the last main node)
    let mut side: Vec<Vec<usize>> = vec![Vec::new(); main.len().max(1)];
    for (k, n) in w.nodes.iter().enumerate() {
        if !n.kind.is_main() {
            let a = n.attach_to.as_deref().and_then(|a| main.iter().position(|m| w.nodes[*m].id == a)).unwrap_or(main.len().saturating_sub(1));
            side[a].push(k);
        }
    }
    let row_has_side: Vec<bool> = (0..rows).map(|r| (0..main.len()).any(|i| snake_cell(i).0 == r && !side[i].is_empty())).collect();
    let mut row_y = Vec::with_capacity(rows);
    let mut y = TOP;
    for has_side in &row_has_side {
        row_y.push(y);
        y += BELOW + if *has_side { LANE } else { 0.0 } + TOP;
    }
    let mut pos = vec![(f32::NAN, f32::NAN); w.nodes.len()];
    let mut trays = Vec::new();
    for (i, k) in main.iter().enumerate() {
        let (r, c) = snake_cell(i);
        let p = (SIDE + c as f32 * cell_w + cell_w * 0.5, row_y[r]);
        pos[*k] = p;
        let m = side[i].len();
        if m > 0 {
            let cy = p.1 + BELOW + SIDE_R + 4.0;
            for (j, sk) in side[i].iter().enumerate() {
                pos[*sk] = (p.0 + (j as f32 - (m as f32 - 1.0) * 0.5) * SIDE_GAP, cy);
            }
            let half = (m as f32 - 1.0) * 0.5 * SIDE_GAP + SIDE_R + 6.0;
            trays.push((p.0 - half, cy - SIDE_R - 4.0, p.0 + half, cy + SIDE_R + 4.0));
        }
    }
    let height = row_y.last().copied().unwrap_or(TOP) + BELOW + if row_has_side.last().copied().unwrap_or(false) { LANE } else { 0.0 } + 8.0;
    MapLayout { pos, row_y, cell_w, size: (2.0 * SIDE + PER_ROW as f32 * cell_w, height), trays }
}

/// The path between two consecutive main nodes, from circle edge to circle edge: a straight line in a row, and
/// at a row end a bracket that runs outside the end column (never through titles, stars or trays).
pub fn connector(a: (f32, f32), ra: f32, b: (f32, f32), rb: f32, cell_w: f32) -> Vec<(f32, f32)> {
    if (a.1 - b.1).abs() < 1.0 {
        let s = (b.0 - a.0).signum();
        return vec![(a.0 + s * ra, a.1), (b.0 - s * rb, b.1)];
    }
    // same column, next row: go out to the side the snake turns on
    let right = a.0 > SIDE + 2.0 * cell_w;
    let s = if right { 1.0 } else { -1.0 };
    let x = a.0 + s * (cell_w * 0.5 + SIDE - 6.0);
    vec![(a.0 + s * ra, a.1), (x, a.1), (x, b.1), (b.0 + s * rb, b.1)]
}

/// What a node shows inside its ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Number,
    Crown,
    Flask,
    Medal,
    /// Only for technical blocks (not shipped, needs the full engine).
    LockClosed,
}

/// How a node's ring is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Solid,
    /// "Suggested later" (a soft lock): a dotted ring, never a padlock (game.md G-D3, usability P1-7).
    Dotted,
}

pub fn node_look(kind: NodeKind, state: NodeState) -> (Ring, Glyph) {
    let glyph = match (state, kind) {
        (NodeState::ComingSoon | NodeState::NeedsJulia, _) => Glyph::LockClosed,
        (_, NodeKind::Boss) => Glyph::Crown,
        (_, NodeKind::Level) => Glyph::Number,
        (_, NodeKind::Lab) => Glyph::Flask,
        (_, NodeKind::Minigame) => Glyph::Medal,
    };
    (if state == NodeState::Later { Ring::Dotted } else { Ring::Solid }, glyph)
}

fn state_words(state: NodeState) -> &'static str {
    if state == NodeState::Later {
        copy::SUGGESTED_LATER
    } else {
        state.name()
    }
}

fn node_label(n: &CNode, state: NodeState, stars: u8) -> String {
    let kind = match n.kind {
        NodeKind::Level => crate::lesson::text::course_number(&n.id).map_or_else(|| format!("Level {}", n.number), |k| format!("Lesson {k}")),
        NodeKind::Boss => "Boss".into(),
        NodeKind::Lab => "Extra lab".into(),
        NodeKind::Minigame => "Mini-game".into(),
    };
    format!("{kind}, {}, {}, {stars} of 3 stars", n.title, state_words(state))
}

/// Outline points of a node shape (closed).
fn outline(kind: NodeKind, c: Pos2, r: f32) -> Vec<Pos2> {
    match kind {
        NodeKind::Lab => vec![c + vec2(0.0, -r), c + vec2(r, 0.0), c + vec2(0.0, r), c + vec2(-r, 0.0)],
        NodeKind::Minigame => vec![c + vec2(-r, -r), c + vec2(r, -r), c + vec2(r, r), c + vec2(-r, r)],
        _ => (0..48).map(|i| c + egui::Vec2::angled(i as f32 / 48.0 * std::f32::consts::TAU) * r).collect(),
    }
}

/// Dots every ~`gap` px along a closed outline.
fn dotted(p: &egui::Painter, pts: &[Pos2], gap: f32, dot_r: f32, col: Color32) {
    let mut carry = 0.0;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        let len = (b - a).length();
        let mut d = carry;
        while d < len {
            p.circle_filled(a + (b - a) * (d / len), dot_r, col);
            d += gap;
        }
        carry = d - len;
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_node(p: &egui::Painter, c: Pos2, n: &CNode, state: NodeState, stars: u8, col: Color32, t: &Tokens, pulse: f32, focused: bool) {
    let r = radius(n.kind);
    let (ring, glyph) = node_look(n.kind, state);
    let ring_col = match state {
        NodeState::Done | NodeState::UpNext | NodeState::Suggested => col,
        NodeState::Later => t.text_muted,
        NodeState::ComingSoon | NodeState::NeedsJulia => t.text_faint,
    };
    let pts = outline(n.kind, c, r);
    // an opaque base first, so path lines never show through the (translucent) fill
    p.add(egui::Shape::convex_polygon(pts.clone(), t.bg_raised, Stroke::NONE));
    if state == NodeState::Done {
        p.add(egui::Shape::convex_polygon(pts.clone(), theme::alpha(col, 70), Stroke::NONE));
    }
    match ring {
        Ring::Solid => {
            let w = if n.kind.is_main() { 3.0 } else { 2.0 };
            p.add(egui::Shape::closed_line(pts.clone(), Stroke::new(w, ring_col)));
        }
        Ring::Dotted => dotted(p, &pts, 6.0, 1.6, ring_col),
    }
    if n.kind == NodeKind::Boss {
        p.circle_stroke(c, r - 5.0, Stroke::new(1.5, if state == NodeState::Later { t.text_faint } else { t.warning }));
    }
    if focused {
        p.circle_stroke(c, r + 5.0, Stroke::new(theme::FOCUS_W, t.accent));
    }
    if pulse > 0.0 {
        p.circle_stroke(c, r + 4.0 + 6.0 * pulse, Stroke::new(2.0, theme::alpha(col, ((1.0 - pulse) * 200.0) as u8)));
    }
    let glyph_col = match state {
        NodeState::Later => t.text_muted,
        NodeState::ComingSoon | NodeState::NeedsJulia => t.text_faint,
        _ => col,
    };
    match glyph {
        Glyph::LockClosed => icons::paint(p, c, r * 0.8, GameIcon::LockClosed, glyph_col),
        Glyph::Crown => icons::paint(p, c, r * 0.9, GameIcon::Crown, glyph_col),
        Glyph::Flask => icons::paint(p, c, r * 0.9, GameIcon::Flask, glyph_col),
        Glyph::Medal => icons::paint(p, c, r * 0.9, GameIcon::Medal, glyph_col),
        Glyph::Number => {
            let tc = if state == NodeState::Done { t.text } else { glyph_col };
            p.text(c, egui::Align2::CENTER_CENTER, n.number.to_string(), egui::FontId::new(15.0, theme::bold()), tc);
        }
    }
    if n.kind.is_lesson() && state == NodeState::Done {
        let (step, size) = if n.kind.is_main() { (14.0, 11.0) } else { (10.0, 8.0) };
        for i in 0..3u8 {
            let sc = c + vec2(-step + i as f32 * step, r + 4.0 + size * 0.5);
            icons::paint_star(p, sc, size, i < stars, t.warning, t.text_faint);
        }
    }
}

/// A node title wrapped to at most `TITLE_ROWS` lines of `width` px (the last line ends with an ellipsis).
pub fn title_galley(p: &egui::Painter, title: &str, width: f32, col: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(title.to_string(), egui::FontId::proportional(12.0), col, width);
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: TITLE_ROWS, break_anywhere: false, overflow_character: Some('\u{2026}') };
    job.halign = egui::Align::Center;
    p.layout_job(job)
}

/// (earned, max) stars of a world: its levels, boss *and labs* (the totals match the stars drawn on the map,
/// usability P2-16). Mini-games have no stars.
pub fn world_stars(w: &CWorld, p: &crate::game::profile::GameProfile) -> (u32, u32) {
    let nodes: Vec<&CNode> = w.nodes.iter().filter(|n| n.kind.is_lesson()).collect();
    (nodes.iter().map(|n| p.best_stars(&n.id) as u32).sum(), 3 * nodes.len() as u32)
}

fn world_list(ui: &mut Ui, app: &BioNetApp, acts: &mut Vec<Action>, narrow: bool) {
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let highlight = g.teacher.highlight_world.clone();
    let mut item = |ui: &mut Ui, i: usize, w: &CWorld| {
        let col = icons::world_color(&w.color, &t);
        let (earned, max) = world_stars(w, &g.profile);
        let sel = app.game.map.world == i;
        let frame = if sel { egui::Frame::new().fill(t.bg_active) } else { egui::Frame::new() };
        let resp = frame.corner_radius(egui::CornerRadius::same(theme::R_MD)).inner_margin(egui::Margin::same(6)).show(ui, |ui| {
            ui.horizontal(|ui| {
                super::game_icon(ui, icons::from_name(&w.icon), 22.0, col);
                ui.vertical(|ui| {
                    ui.label(theme::b(&w.title).size(14.0));
                    if !narrow {
                        ui.label(theme::muted(copy::fill(copy::STARS_OF, &[("a", &earned.to_string()), ("b", &max.to_string())]), &t).size(12.0));
                        super::bar(ui, if max > 0 { earned as f32 / max as f32 } else { 0.0 }, 160.0, col, &t);
                    }
                    if highlight.as_deref() == Some(w.id.as_str()) {
                        crate::widgets::chip(ui, None, copy::CLASS_HERE, t.accent, t.accent_soft);
                    }
                });
            });
        });
        let r = resp.response.interact(Sense::click());
        super::label_widget(&r, &format!("{}, {earned} of {max} stars", w.title));
        if r.clicked() {
            acts.push(Action::SelectWorld(i));
        }
    };
    if narrow {
        // one row of chips in a fixed-height strip: the path below must stay on screen at 900x600 (usability P1-4)
        let h = 58.0;
        ui.allocate_ui_with_layout(vec2(ui.available_width(), h), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_max_height(h);
            egui::ScrollArea::horizontal().id_salt("world_chips").max_height(h).auto_shrink([false, true]).show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                ui.horizontal(|ui| {
                    for (i, w) in g.campaign.worlds.iter().enumerate() {
                        item(ui, i, w);
                    }
                });
            });
        });
    } else {
        egui::ScrollArea::vertical().id_salt("world_list").show(ui, |ui| {
            for (i, w) in g.campaign.worlds.iter().enumerate() {
                item(ui, i, w);
            }
        });
    }
}

/// World heading, tagline and the level path. `scroll`: the path scrolls on its own (wide layout); the narrow
/// layout scrolls the whole column instead.
fn path_view(ui: &mut Ui, app: &BioNetApp, w: &CWorld, states: &[NodeState], acts: &mut Vec<Action>, scroll: bool) {
    let t = theme::tokens(ui.ctx());
    let col = icons::world_color(&w.color, &t);
    if let Some(u) = w.unit {
        let r = ui.label(theme::overline(&copy::fill(copy::UNIT_N, &[("n", &u.to_string())]), &t));
        if let Some([a, b]) = w.pages {
            r.on_hover_text(copy::fill(copy::TEXTBOOK_PP, &[("a", &a.to_string()), ("b", &b.to_string())]));
        }
    }
    ui.horizontal(|ui| {
        ui.label(theme::b(&w.title).size(20.0).color(col));
        if let Some(first) = w.levels().next() {
            if crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, Some(crate::icons::Icon::Book), copy::REFERENCE, true).clicked() {
                acts.push(Action::Reference { lesson: first.id.clone(), page: w.pages.map(|p| p[0]) });
            }
        }
    });
    if !w.tagline.is_empty() {
        ui.label(theme::muted(&w.tagline, &t));
    }
    ui.label(theme::muted(copy::MAP_LEGEND, &t));
    if w.done(&app.game.core.profile) {
        ui.label(egui::RichText::new(copy::WORLD_CLEARED).color(t.success));
    }
    if scroll {
        egui::ScrollArea::vertical().id_salt("world_path").show(ui, |ui| path_canvas(ui, app, w, states, acts));
    } else {
        path_canvas(ui, app, w, states, acts);
    }
    path_keys(ui, app, w, acts);
}

fn path_canvas(ui: &mut Ui, app: &BioNetApp, w: &CWorld, states: &[NodeState], acts: &mut Vec<Action>) {
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    let col = icons::world_color(&w.color, &t);
    let lay = layout(w, cell_width(ui.available_width()));
    let rm = app.settings.reduce_motion;
    let pulse_k = match app.game.map.opened_s {
        Some(s) if !rm && app.now_s - s < PULSE_S => {
            ui.ctx().request_repaint();
            ((app.now_s - s) % 1.0) as f32
        }
        _ => 0.0,
    };
    let (rect, _) = ui.allocate_exact_size(vec2(lay.size.0, lay.size.1), Sense::hover());
    let o = rect.min;
    let p = ui.painter_at(rect.expand(4.0));
    let at = |k: usize| pos2(o.x + lay.pos[k].0, o.y + lay.pos[k].1);
    // trays of labs and mini-games, then the path from circle edge to circle edge, then the nodes on top
    for (x0, y0, x1, y1) in &lay.trays {
        p.rect_filled(Rect::from_min_max(pos2(o.x + x0, o.y + y0), pos2(o.x + x1, o.y + y1)), 12.0, t.bg_sunken);
    }
    let main: Vec<usize> = (0..w.nodes.len()).filter(|k| w.nodes[*k].kind.is_main()).collect();
    for pair in main.windows(2) {
        let done = states[pair[0]] == NodeState::Done && states[pair[1]] == NodeState::Done;
        let stroke = if done { Stroke::new(4.0, col) } else { Stroke::new(3.0, t.line) };
        let pts: Vec<Pos2> = connector(lay.pos[pair[0]], radius(w.nodes[pair[0]].kind), lay.pos[pair[1]], radius(w.nodes[pair[1]].kind), lay.cell_w).into_iter().map(|(x, y)| pos2(o.x + x, o.y + y)).collect();
        p.add(egui::Shape::line(pts, stroke));
    }
    let focus_id = main.get(app.game.map.focus.min(main.len().saturating_sub(1))).map(|k| w.nodes[*k].id.clone());
    for (k, n) in w.nodes.iter().enumerate() {
        let c = at(k);
        let stars = g.profile.best_stars(&n.id);
        let pulse = if states[k] == NodeState::UpNext { pulse_k } else { 0.0 };
        let focused = focus_id.as_deref() == Some(n.id.as_str()) && ui.memory(|m| m.has_focus(egui::Id::unique("game_map_keys")));
        paint_node(&p, c, n, states[k], stars, col, &t, pulse, focused);
        if states[k] == NodeState::UpNext && n.kind.is_main() {
            let chip = Rect::from_center_size(c + vec2(0.0, -radius(n.kind) - 12.0), vec2(56.0, 16.0));
            p.rect_filled(chip, 8.0, col);
            p.text(chip.center(), egui::Align2::CENTER_CENTER, copy::UP_NEXT, egui::FontId::new(10.0, theme::bold()), t.bg_base);
        }
        if matches!(states[k], NodeState::ComingSoon | NodeState::NeedsJulia) && n.kind.is_main() {
            let txt = if states[k] == NodeState::ComingSoon { copy::COMING_SOON } else { copy::NEEDS_ENGINE };
            p.text(c + vec2(0.0, -radius(n.kind) - 10.0), egui::Align2::CENTER_CENTER, txt, egui::FontId::proportional(10.0), t.text_faint);
        }
        if n.kind.is_main() {
            let title_y = radius(n.kind) + if states[k] == NodeState::Done { 22.0 } else { 8.0 };
            let title_col = if states[k] == NodeState::Later { t.text_muted } else { t.text };
            let galley = title_galley(&p, &n.title, lay.cell_w - 8.0, title_col);
            let x = c.x - galley.rect.center().x;
            p.galley(pos2(x, c.y + title_y), galley, title_col);
        }
        let hit = Rect::from_center_size(c, vec2(2.0 * radius(n.kind) + 8.0, 2.0 * radius(n.kind) + 8.0));
        let resp = ui.interact(hit, egui::Id::unique(("game_node", &n.id)), Sense::click());
        super::label_widget(&resp, &node_label(n, states[k], stars));
        let resp = resp.on_hover_text(format!("{} \u{b7} {} \u{b7} {stars}/3", n.title, n.kind.name()));
        if resp.clicked() {
            acts.push(Action::SelectNode(Some(n.id.clone())));
        }
    }
}

/// Keyboard: arrows move the focus ring along the path, Enter opens the card, Space plays.
fn path_keys(ui: &mut Ui, app: &BioNetApp, w: &CWorld, acts: &mut Vec<Action>) {
    let main_ids: Vec<String> = w.main_path().map(|n| n.id.clone()).collect();
    let kid = egui::Id::unique("game_map_keys");
    if !main_ids.is_empty() && ui.memory(|m| m.has_focus(kid) || m.focused().is_none()) {
        let (right, left, enter, space) = ui.input(|i| (i.key_pressed(egui::Key::ArrowRight), i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Space)));
        let f = app.game.map.focus.min(main_ids.len() - 1);
        if right || left {
            ui.memory_mut(|m| m.request_focus(kid));
            let nf = if right { (f + 1).min(main_ids.len() - 1) } else { f.saturating_sub(1) };
            acts.push(Action::SelectNode(Some(main_ids[nf].clone())));
        }
        if enter {
            acts.push(Action::SelectNode(Some(main_ids[f].clone())));
        }
        if space && ui.memory(|m| m.has_focus(kid)) {
            acts.push(Action::Play { id: main_ids[f].clone(), step: None });
        }
    }
}

/// Height kept for the pinned play buttons under the card.
pub const PLAY_BAR_H: f32 = 44.0;

pub fn map_screen(ui: &mut Ui, app: &BioNetApp, acts: &mut Vec<Action>) {
    super::header(ui, app, acts);
    let g = &app.game.core;
    if g.campaign.worlds.is_empty() {
        ui.label(copy::COMING_SOON_CARD);
        return;
    }
    let wi = app.game.map.world.min(g.campaign.worlds.len() - 1);
    let w = &g.campaign.worlds[wi];
    let avail = |id: &str| -> Availability { app.game_availability(id) };
    let states = g.campaign.world_states(w, &g.profile, &avail);
    let selected = app.game.map.selected.clone().or_else(|| w.nodes.iter().zip(&states).find(|(_, s)| **s == NodeState::UpNext).map(|(n, _)| n.id.clone())).or_else(|| w.main_path().next().map(|n| n.id.clone()));
    let sel = selected.as_ref().and_then(|s| w.nodes.iter().position(|n| n.id == *s));
    let narrow = ui.available_width() < WIDE_MIN - 2.0 * theme::SP_XL;
    let side_by_side = narrow && ui.available_width() >= PATH_MIN_W + SIDE_CARD_W + theme::SP_M;
    if side_by_side {
        // 900-1100 px: world chips, then the path and the level card side by side, so the card's title and
        // goals stay on screen next to the path (polish item 6); Play stays pinned under the card
        world_list(ui, app, acts, true);
        ui.horizontal_top(|ui| {
            let card_w = (ui.available_width() - PATH_MIN_W - theme::SP_M).clamp(SIDE_CARD_W, 340.0);
            let path_w = ui.available_width() - card_w - theme::SP_M;
            ui.allocate_ui_with_layout(vec2(path_w, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(path_w);
                path_view(ui, app, w, &states, acts, true);
            });
            ui.separator();
            ui.allocate_ui_with_layout(vec2(card_w, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(card_w);
                if let Some(k) = sel {
                    let h = (ui.available_height() - PLAY_BAR_H).max(80.0);
                    egui::ScrollArea::vertical().id_salt("level_card").max_height(h).show(ui, |ui| super::card::card_body(ui, app, w, &w.nodes[k], states[k], acts));
                    super::card::play_row(ui, app, &w.nodes[k], states[k], acts);
                }
            });
        });
    } else if narrow {
        // world chips, then one scrolling column (path + card) and the play buttons pinned at the bottom, so
        // the map is never empty and Play never scrolls away (usability P1-4)
        world_list(ui, app, acts, true);
        let scroll_h = (ui.available_height() - PLAY_BAR_H - theme::SP_S).max(80.0);
        egui::ScrollArea::vertical().id_salt("narrow_map").max_height(scroll_h).auto_shrink([false, false]).show(ui, |ui| {
            path_view(ui, app, w, &states, acts, false);
            if let Some(k) = sel {
                crate::widgets::card(ui, |ui| super::card::card_body(ui, app, w, &w.nodes[k], states[k], acts));
            }
        });
        if let Some(k) = sel {
            ui.separator();
            super::card::play_row(ui, app, &w.nodes[k], states[k], acts);
        }
    } else {
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(260.0, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(260.0);
                world_list(ui, app, acts, false);
            });
            ui.separator();
            let mid = (ui.available_width() - 360.0).max(300.0);
            ui.allocate_ui_with_layout(vec2(mid, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(mid);
                path_view(ui, app, w, &states, acts, true);
            });
            ui.separator();
            ui.allocate_ui_with_layout(vec2(340.0, ui.available_height()), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(340.0);
                if let Some(k) = sel {
                    let h = (ui.available_height() - PLAY_BAR_H).max(80.0);
                    egui::ScrollArea::vertical().id_salt("level_card").max_height(h).show(ui, |ui| super::card::card_body(ui, app, w, &w.nodes[k], states[k], acts));
                    super::card::play_row(ui, app, &w.nodes[k], states[k], acts);
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::campaign::CNode;

    #[test]
    fn snake_rows_alternate() {
        assert_eq!(snake_cell(0), (0, 0));
        assert_eq!(snake_cell(4), (0, 4));
        assert_eq!(snake_cell(5), (1, 4), "row 2 starts under the end of row 1");
        assert_eq!(snake_cell(9), (1, 0));
    }

    fn node(id: String, kind: NodeKind, attach_to: Option<String>, number: usize) -> CNode {
        let spec = serde_json::from_value(serde_json::json!({"id": id, "kind": kind.name()})).unwrap();
        CNode { title: format!("A rather long title for {id}"), id, kind, world: "w".into(), attach_to, number, prereqs: vec![], spec, info: None }
    }

    fn world(main: usize, side: &[(usize, usize)]) -> CWorld {
        let mut nodes = Vec::new();
        for i in 0..main {
            nodes.push(node(format!("m{i}"), NodeKind::Level, None, i + 1));
        }
        for (anchor, n) in side {
            for j in 0..*n {
                nodes.push(node(format!("s{anchor}_{j}"), if j % 2 == 0 { NodeKind::Lab } else { NodeKind::Minigame }, Some(format!("m{anchor}")), 0));
            }
        }
        CWorld { id: "w".into(), unit: None, title: "W".into(), tagline: String::new(), story: String::new(), color: String::new(), icon: String::new(), pages: None, badge_title: None, reading_card: None, nodes }
    }

    /// Usability P2-16: side nodes never overlap a main node, a path line, a title block or each other, and
    /// nothing is drawn outside the path area (no clipped markers), at every cell width.
    #[test]
    fn layout_keeps_markers_off_paths_and_titles() {
        // Cortex City's shape: 8 main nodes, four side nodes under the 6th (the end of row 1 turns there)
        let w = world(14, &[(2, 1), (4, 4), (5, 4), (6, 1), (10, 2), (11, 3)]);
        for cell_w in [CELL_W.0, 120.0, CELL_W.1] {
            let lay = layout(&w, cell_w);
            let main: Vec<usize> = (0..w.nodes.len()).filter(|k| w.nodes[*k].kind.is_main()).collect();
            let segs: Vec<Vec<(f32, f32)>> = main.windows(2).map(|p| connector(lay.pos[p[0]], 24.0, lay.pos[p[1]], 24.0, cell_w)).collect();
            for (k, n) in w.nodes.iter().enumerate() {
                let (x, y) = lay.pos[k];
                let r = radius(n.kind);
                assert!(x - r >= 0.0 && x + r <= lay.size.0 && y - r >= 0.0 && y + r + 14.0 <= lay.size.1, "{} clipped at {cell_w}: {:?} in {:?}", n.id, (x, y), lay.size);
                if n.kind.is_main() {
                    continue;
                }
                for m in &main {
                    let (mx, my) = lay.pos[*m];
                    // the title block of a main node: two lines under its circle, one cell wide
                    let title = (mx - cell_w * 0.5 + 4.0, my + 24.0, mx + cell_w * 0.5 - 4.0, my + 24.0 + 22.0 + 2.0 * 15.0);
                    assert!(!(x + r > title.0 && x - r < title.2 && y + r > title.1 && y - r < title.3), "{} over the title of {} at {cell_w}", n.id, w.nodes[*m].id);
                    assert!(((x - mx).powi(2) + (y - my).powi(2)).sqrt() > r + 24.0, "{} on {}", n.id, w.nodes[*m].id);
                }
                for seg in &segs {
                    for ab in seg.windows(2) {
                        let ((x0, y0), (x1, y1)) = (ab[0], ab[1]);
                        let (lo_x, hi_x, lo_y, hi_y) = (x0.min(x1) - r, x0.max(x1) + r, y0.min(y1) - r, y0.max(y1) + r);
                        assert!(!(x > lo_x && x < hi_x && y > lo_y && y < hi_y), "{} on a path line at {cell_w}", n.id);
                    }
                }
                for (k2, n2) in w.nodes.iter().enumerate() {
                    if k2 != k && !n2.kind.is_main() {
                        let (x2, y2) = lay.pos[k2];
                        assert!(((x - x2).powi(2) + (y - y2).powi(2)).sqrt() >= 2.0 * SIDE_R, "{} overlaps {} at {cell_w}", n.id, n2.id);
                    }
                }
            }
        }
    }

    /// Path lines end at the circle edges: they never cross a level circle (usability P2-16).
    #[test]
    fn connectors_end_at_circle_edges() {
        let w = world(8, &[]);
        let lay = layout(&w, 120.0);
        for (i, pair) in (0..8).collect::<Vec<_>>().windows(2).enumerate() {
            let seg = connector(lay.pos[pair[0]], 24.0, lay.pos[pair[1]], 24.0, 120.0);
            for (k, c) in lay.pos.iter().enumerate() {
                for ab in seg.windows(2) {
                    let (a, b) = (ab[0], ab[1]);
                    // distance from the circle centre to the segment
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let tt = (((c.0 - a.0) * dx + (c.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                    let d = ((a.0 + tt * dx - c.0).powi(2) + (a.1 + tt * dy - c.1).powi(2)).sqrt();
                    assert!(d >= 24.0 - 0.01, "segment {i} enters circle {k} (distance {d})");
                }
            }
        }
    }

    /// Usability P1-7: a soft-locked level shows its number in a dotted ring, never a padlock; only technical
    /// blocks show the closed padlock.
    #[test]
    fn soft_lock_is_a_dotted_ring_not_a_padlock() {
        for kind in [NodeKind::Level, NodeKind::Boss, NodeKind::Lab, NodeKind::Minigame] {
            let (ring, glyph) = node_look(kind, NodeState::Later);
            assert_eq!(ring, Ring::Dotted);
            assert_ne!(glyph, Glyph::LockClosed);
        }
        assert_eq!(node_look(NodeKind::Level, NodeState::Later).1, Glyph::Number);
        assert_eq!(node_look(NodeKind::Level, NodeState::ComingSoon), (Ring::Solid, Glyph::LockClosed));
        assert_eq!(state_words(NodeState::Later), "suggested later");
    }

    #[test]
    fn world_stars_count_labs() {
        let w = world(2, &[(0, 2)]);
        let mut p = crate::game::profile::GameProfile::new("p-1", "A", 0);
        for id in ["m0", "s0_0"] {
            p.levels.insert(id.into(), crate::game::profile::LevelRecord { best_stars: 3, ..Default::default() });
        }
        // two levels and one lab have stars (the mini-game has none)
        assert_eq!(world_stars(&w, &p), (6, 9));
    }
}
