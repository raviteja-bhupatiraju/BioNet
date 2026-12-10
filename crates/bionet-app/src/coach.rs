//! Canvas overlays: the Coach line at the bottom edge (the top problem and one fix) and the link chip on a selected
//! link (`Excite | Inhibit | Learn` and Strength).
use crate::catalog::Catalog;
use crate::defaults::{can_learn, kind_of, sign_style, SignStyle};
use crate::palette::{LinkKind, SHELF_LINKS};
use crate::geom::ViewTransform;
use crate::ids::ProjId;
use crate::inspector::{InspectorEdit, ProjEdit};
use crate::model::NetworkModel;
use crate::problems::{Problem, Severity};
use crate::selection::Selection;
use crate::sidedock::ProblemEvent;
use crate::theme;
use crate::widgets;
use egui::{pos2, vec2, Pos2, Rect, Stroke, Ui};

const COACH_H: f32 = 36.0;
const CHIP_SIZE: egui::Vec2 = vec2(260.0, 62.0);
/// Below the link and the names of the cells it joins.
const CHIP_DROP: f32 = 52.0;
/// Gap between a link's middle and the bottom of a chip placed above it.
const CHIP_RISE: f32 = 16.0;
/// Gap between a link's middle and a chip placed beside it.
const CHIP_SIDE: f32 = 24.0;

/// Where the Coach line sits: along the canvas bottom edge.
pub fn coach_rect(canvas: Rect) -> Rect {
    let w = (canvas.width() - 24.0).clamp(120.0, 760.0);
    Rect::from_center_size(pos2(canvas.center().x, canvas.bottom() - 10.0 - COACH_H / 2.0), vec2(w, COACH_H))
}

/// The top problem in one line with its fix button. Returns the click (fix, or "show me" on the text).
pub fn coach_line(ui: &mut Ui, r: Rect, problems: &[Problem], accent: bool) -> Option<ProblemEvent> {
    let top = problems.first()?;
    let t = theme::tokens(ui.ctx());
    let tone = match top.severity {
        Severity::Error => t.danger,
        Severity::Warning => t.warning,
        Severity::Info => t.info,
    };
    let p = ui.painter();
    p.rect_filled(r, egui::CornerRadius::same(theme::R_MD), t.bg_raised);
    p.rect_stroke(r, egui::CornerRadius::same(theme::R_MD), Stroke::new(1.0, theme::mix(t.line, tone, 0.6)), egui::StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(r.min, vec2(4.0, r.height())), egui::CornerRadius { nw: theme::R_MD, sw: theme::R_MD, ne: 0, se: 0 }, tone);
    let mut out = None;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(12.0, 4.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    child.label(egui::RichText::new("Coach").strong().color(tone).size(12.5));
    let fix_w = top.fix.as_ref().map_or(0.0, |(l, _)| 24.0 + 7.5 * l.chars().count() as f32);
    let more = if problems.len() > 1 { format!("  (1 of {})", problems.len()) } else { String::new() };
    let text_w = (child.available_width() - fix_w - 8.0).max(40.0);
    child.add_space(6.0);
    let title = child
        .scope(|ui| {
            ui.set_max_width(text_w);
            ui.add(egui::Label::new(egui::RichText::new(format!("{}{more}", top.title)).color(t.text)).truncate().sense(egui::Sense::click()))
        })
        .inner
        .on_hover_text(format!("{}\nClick to see it on the canvas.", top.why));
    if title.clicked() {
        out = Some(ProblemEvent::ShowMe(0));
    }
    if let Some((label, _)) = &top.fix {
        // the accent only when the fix is the next thing to do (Critic 02 point 11, N9): else the step's action keeps it
        let kind = if accent { widgets::Kind::Primary } else { widgets::Kind::Secondary };
        let fix = child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| widgets::button_small(ui, kind, None, label, true)).inner;
        if fix.clicked() {
            out = Some(ProblemEvent::ApplyFix(0));
        }
    }
    out
}

/// When the Coach sees no problem in a circuit that has run, its place offers the debugging checklist instead.
pub const FIX_LINK: &str = "Circuit not doing its job? A checklist";

pub fn fix_link_rect(canvas: Rect) -> Rect {
    Rect::from_center_size(pos2(canvas.center().x, canvas.bottom() - 10.0 - COACH_H / 2.0), vec2(300.0_f32.min(canvas.width() - 24.0), COACH_H - 8.0))
}

/// The quiet checklist link in the Coach's place. True when clicked.
pub fn fix_link(ui: &mut Ui, r: Rect) -> bool {
    let t = theme::tokens(ui.ctx());
    ui.painter().rect_filled(r, egui::CornerRadius::same(theme::R_MD), t.bg_raised);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(10.0, 2.0))).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)));
    child.link(egui::RichText::new(FIX_LINK).size(12.5)).on_hover_text(crate::helpcard::TITLE).clicked()
}

/// Where the chip of the single selected link goes: near the link's middle on the side with the fewest wires and
/// parts under it (below first), never over the wire's middle (its "learns" mark and label), and always inside the
/// canvas above the Coach band and clear of `covered` (the Details sheet over the canvas) (M1), so a link along the
/// canvas edge can still be switched. None when the middle is off the canvas.
pub fn chip_anchor(model: &NetworkModel, catalog: &Catalog, sel: &Selection, view: &ViewTransform, origin: Pos2, canvas: Rect, covered: Rect) -> Option<Pos2> {
    let j = sel.single_proj()?;
    let geoms = crate::hit::link_geoms(model, catalog);
    let mid = view.w2s(origin, crate::links::cubic_point(&geoms.get(&j)?.pts, 0.5));
    if !canvas.contains(mid) {
        return None;
    }
    let wires: Vec<Vec<Pos2>> = geoms.values().map(|g| crate::links::flatten(&g.pts.map(|p| view.w2s(origin, p)), 48)).collect();
    let bodies: Vec<Rect> = model.pops.keys().filter_map(|p| model.body(*p)).map(|b| view.w2s_rect(origin, crate::hit::part_extent(b))).collect();
    let room = crate::geom::clear_area(canvas).shrink(8.0);
    chip_place(mid, if room.contains(mid) { room } else { canvas.shrink(8.0) }, &wires, &bodies, covered)
}

/// The chip's anchor for a link middle at `mid`, kept inside `room` (None when the chip is larger than the room): the
/// first of below, above, and the four corners beside the middle that covers the fewest `wires` (screen polylines)
/// and `bodies`, and neither the middle itself nor `covered`.
fn chip_place(mid: Pos2, room: Rect, wires: &[Vec<Pos2>], bodies: &[Rect], covered: Rect) -> Option<Pos2> {
    if room.width() < CHIP_SIZE.x || room.height() < CHIP_SIZE.y {
        return None;
    }
    let (half, side) = (CHIP_SIZE.x / 2.0, CHIP_SIZE.x / 2.0 + CHIP_SIDE);
    let candidates = [
        pos2(mid.x, mid.y + CHIP_DROP),
        pos2(mid.x, mid.y - CHIP_RISE - CHIP_SIZE.y),
        pos2(mid.x + side, mid.y + CHIP_SIDE),
        pos2(mid.x - side, mid.y + CHIP_SIDE),
        pos2(mid.x + side, mid.y - CHIP_SIDE - CHIP_SIZE.y),
        pos2(mid.x - side, mid.y - CHIP_SIDE - CHIP_SIZE.y),
    ]
    .map(|a| pos2(a.x.clamp(room.left() + half, room.right() - half), a.y.clamp(room.top(), room.bottom() - CHIP_SIZE.y)));
    let cost = |a: &Pos2| {
        let r = chip_rect(*a).expand(6.0);
        let on_wires = wires.iter().flatten().filter(|p| r.contains(**p)).count();
        let on_parts = bodies.iter().filter(|b| b.intersects(r)).count();
        let on_mid = r.expand(4.0).contains(mid);
        on_wires + 10 * on_parts + if on_mid { 1000 } else { 0 } + if covered.intersects(r) { 2000 } else { 0 }
    };
    candidates.into_iter().min_by_key(cost)
}

pub fn chip_rect(at: Pos2) -> Rect {
    Rect::from_min_size(pos2(at.x - CHIP_SIZE.x / 2.0, at.y), CHIP_SIZE)
}

/// The chip on a selected link: the `Excite | Inhibit | Learn` switch (Learn only when `offer_learn`) and a Strength
/// slider (D7). Edits go through the app.
pub fn link_chip(ui: &mut Ui, at: Pos2, model: &NetworkModel, catalog: &Catalog, j: ProjId, offer_learn: bool) -> Vec<InspectorEdit> {
    let mut edits = Vec::new();
    let Some(p) = model.projs.get(&j) else { return edits };
    let t = theme::tokens(ui.ctx());
    let r = chip_rect(at);
    ui.painter().rect_filled(r, egui::CornerRadius::same(theme::R_MD), t.bg_raised);
    ui.painter().rect_stroke(r, egui::CornerRadius::same(theme::R_MD), Stroke::new(1.0, t.line_strong), egui::StrokeKind::Inside);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(6.0)).layout(egui::Layout::top_down(egui::Align::Min)));
    child.spacing_mut().item_spacing.y = 4.0;
    child.horizontal(|ui| kind_switch(ui, model, catalog, j, offer_learn, &mut edits));
    let s = crate::links::strength(catalog, &p.synapse);
    child.horizontal(|ui| {
        ui.label("Strength");
        ui.spacing_mut().slider_width = 110.0;
        let mut w = p.weight.abs();
        let hi = s.max.abs().max(s.min.abs()).max(1.0);
        let slider = egui::Slider::new(&mut w, 0.0..=hi).logarithmic(true).smallest_positive(0.1).custom_formatter(|x, _| crate::inspector::format_sig(x, 3)).suffix(format!(" {}", s.unit));
        if ui.add(slider).on_hover_text("How strongly each spike on this link acts on the next cell.").changed() {
            let w = if p.weight < 0.0 { -w } else { w };
            edits.push(InspectorEdit::Proj(j, match &s.param {
                Some(name) => ProjEdit::Param(name.clone(), w),
                None => ProjEdit::Weight(w),
            }));
        }
    });
    edits
}

/// The link kind switch of the chip and of Details: Excite, Inhibit and Learn (R2), each with its shelf tip. Learn is
/// shown when `offer_learn` (the free bench, or a lesson that allows Learn links) or when the link learns already, and
/// is enabled for conductance links only.
pub fn kind_switch(ui: &mut Ui, model: &NetworkModel, catalog: &Catalog, j: ProjId, offer_learn: bool, edits: &mut Vec<InspectorEdit>) {
    let Some(p) = model.projs.get(&j) else { return };
    let current = kind_of(model, j);
    let switchable = sign_style(catalog, &p.synapse) != SignStyle::Fixed;
    for l in SHELF_LINKS.iter().filter(|l| l.kind != LinkKind::Learn || offer_learn || current == LinkKind::Learn) {
        let enabled = switchable && (l.kind != LinkKind::Learn || can_learn(model, catalog, j));
        let r = ui.add_enabled(enabled, egui::Button::selectable(current == l.kind, l.label)).on_hover_text(l.tip);
        if r.clicked() && current != l.kind {
            edits.push(InspectorEdit::Proj(j, ProjEdit::Kind(l.kind)));
        }
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use crate::headless::Headless;
    use crate::snap::PortRef;
    use bionet_core::ports::PortDir;
    use bionet_proto::Connectivity;

    fn click_text(h: &mut Headless, label: &str) {
        let rect = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, _)| t == label).unwrap_or_else(|| panic!("{label:?} must be visible")).1;
        h.click(rect.center());
        h.frames(3);
    }

    /// Two neurons, a link with almost no synapses: the Coach line names it and its button fixes it; the link chip
    /// switches it to Inhibit.
    #[test]
    fn coach_line_fixes_and_chip_switches() {
        let mut h = Headless::new();
        h.frames(5);
        let (c, m) = (&h.app.catalog, &mut h.app.model);
        let a = m.add_part(c, "bionet.lif", egui::pos2(0.0, 0.0)).unwrap();
        let b = m.add_part(c, "bionet.lif", egui::pos2(300.0, 0.0)).unwrap();
        m.set_param(a, "i_e", 400.0);
        let j = m.add_link(c, &PortRef { pop: a, port: "spikes".into(), dir: PortDir::Out }, &PortRef { pop: b, port: "i_syn".into(), dir: PortDir::In }, "bionet.exp_cond");
        m.projs.get_mut(&j).unwrap().conn = Connectivity::FixedProb(0.1);
        h.app.pending_fit = true;
        h.frames(5);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("has no synapses")), "{texts:?}");
        click_text(&mut h, "Connect every cell");
        assert!(matches!(h.app.model.projs[&j].conn, Connectivity::AllToAll));
        h.app.selection.select_only(crate::ids::SelItem::Proj(j));
        h.frames(5);
        let canvas = h.app.canvas_rect;
        let chip = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == "Inhibit" && canvas.contains(r.center())).expect("the link chip shows Inhibit").1;
        h.click(chip.center());
        h.frames(3);
        assert!(crate::defaults::is_inhibit(&h.app.model, j));
        assert_eq!(h.app.model.projs[&j].weight, 50.0);
        h.app.do_undo();
        assert!(!crate::defaults::is_inhibit(&h.app.model, j), "the switch is one undo step");
    }

    /// Designer later 13: the chip keeps off the wire's middle (its "learns" mark) and off a wire running under it.
    #[test]
    fn the_chip_keeps_off_other_wires() {
        let room = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let mid = egui::pos2(400.0, 200.0);
        let down: Vec<egui::Pos2> = (0..=40).map(|k| egui::pos2(400.0, 200.0 + 10.0 * k as f32)).collect();
        let r = super::chip_rect(super::chip_place(mid, room, std::slice::from_ref(&down), &[], egui::Rect::NOTHING).unwrap());
        assert!(!down.iter().any(|p| r.contains(*p)), "a wire down from the middle: {r:?}");
        assert!(!r.expand(10.0).contains(mid));
        let r = super::chip_rect(super::chip_place(mid, room, &[], &[], egui::Rect::NOTHING).unwrap());
        assert!(r.top() > mid.y, "nothing in the way: below");
        let sheet = egui::Rect::from_min_max(egui::pos2(0.0, 220.0), egui::pos2(800.0, 600.0));
        let r = super::chip_rect(super::chip_place(mid, room, &[], &[], sheet).unwrap());
        assert!(!r.intersects(sheet), "not under the Details sheet: {r:?}");
    }

    /// M1: a link along an edge of the canvas still gets its chip, inside the canvas (above the link at the bottom).
    #[test]
    fn the_chip_stays_inside_the_canvas() {
        let room = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(800.0, 600.0));
        let inside = |m: egui::Pos2| super::chip_place(m, room, &[], &[], egui::Rect::NOTHING).map(super::chip_rect).filter(|r| room.contains_rect(*r));
        let below = inside(egui::pos2(400.0, 200.0)).expect("room below");
        assert!(below.top() > 200.0);
        let above = inside(egui::pos2(400.0, 590.0)).expect("flipped above");
        assert!(above.bottom() < 590.0);
        assert!(inside(egui::pos2(5.0, 590.0)).is_some() && inside(egui::pos2(795.0, 2.0)).is_some(), "corners");
        assert!(super::chip_place(egui::pos2(100.0, 50.0), egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200.0, 100.0)), &[], &[], egui::Rect::NOTHING).is_none(), "no room at all");
    }
}
