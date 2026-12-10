//! First-run help: the empty-canvas overlay and the nothing-selected tips.
use crate::colors;
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{Align2, Rect, RichText, Ui};


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyEvent {
    LoadDemo,
    NetworkActions,
    BrowseExamples,
    /// Research: File > Open.
    Open,
}

/// The learner's empty bench: one thing to do, named as on screen (Designer 02 §6).
pub const EMPTY_TITLE: &str = "Drag a part here to start";
pub const EMPTY_SUB: &str = "Pick a part on the left. A Neuron and some Random spikes make a good first network.";

/// Shown under the empty-canvas title while the engine is still starting (A11).
pub const ENGINE_STARTING_NOTE: &str = "The engine is still starting. You can already build a network; Run turns on when it is ready.";

/// Smallest canvas the empty-canvas overlay draws in; below it the overlay is skipped instead of spilling.
pub const MIN_OVERLAY: egui::Vec2 = egui::vec2(220.0, 140.0);

/// Painted illustration, 180 x 64: two cells, drawn as on the canvas, joined by a link.
fn illustration(ui: &mut Ui) {
    let b = theme::bench(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(180.0, 64.0), egui::Sense::hover());
    let p = ui.painter();
    let cell = |x: f32, col: egui::Color32, fill: f32| {
        let r = Rect::from_min_size(egui::pos2(rect.min.x + x, rect.min.y + 4.0), egui::vec2(64.0, 56.0));
        let look = crate::paint::CellLook { fill, flash: crate::paint::Flash::default(), color: b.ink(col), body_bg: b.card_body, flash_color: b.spike_flash, ring_color: b.card_sub, halo: false, flipped: false, double: false };
        crate::paint::paint_cell(p, r, &look);
        r
    };
    let a = cell(0.0, colors::SKY_BLUE, 0.7);
    let c = cell(116.0, colors::CYAN, 0.3);
    let (s0, s3) = (a.right_center(), c.left_center() - egui::vec2(6.0, 0.0));
    let pts = [s0, s0 + egui::vec2(30.0, 0.0), s3 - egui::vec2(30.0, 0.0), s3];
    p.add(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, egui::Color32::TRANSPARENT, egui::Stroke::new(2.0, b.link_exc)));
    p.add(egui::Shape::convex_polygon(vec![s3 + egui::vec2(6.0, 0.0), s3 + egui::vec2(-2.0, -4.0), s3 + egui::vec2(-2.0, 4.0)], b.link_exc, egui::Stroke::NONE));
}

/// Centred overlay on an empty canvas (no frame), clipped to the canvas so it never draws over the side panels.
/// Learners get one line to act on and the examples; Lab tools users can open files.
pub fn empty_canvas_ui(ctx: &egui::Context, canvas: Rect, n_examples: usize, ws: crate::workspace::Workspace, engine_starting: bool) -> Option<EmptyEvent> {
    use crate::workspace::Workspace;
    if canvas.width() < MIN_OVERLAY.x || canvas.height() < MIN_OVERLAY.y {
        return None;
    }
    let mut ev = None;
    let b = theme::bench(ctx);
    let max_w = (canvas.width() - 32.0).max(120.0);
    let lab = ws == Workspace::Research;
    let (title, sub) = if lab {
        ("Your canvas is empty", "Add a component, or open a saved network or experiment session.")
    } else {
        (EMPTY_TITLE, EMPTY_SUB)
    };
    egui::Area::new(egui::Id::unique("empty_canvas"))
        .pivot(Align2::CENTER_CENTER)
        .fixed_pos(canvas.center())
        .constrain_to(canvas)
        .show(ctx, |ui| {
            ui.set_clip_rect(canvas.intersect(ui.clip_rect()));
            ui.set_max_width(max_w);
            ui.vertical_centered(|ui| {
                if canvas.height() >= 300.0 {
                    illustration(ui);
                    ui.add_space(8.0);
                }
                ui.add(egui::Label::new(RichText::new(title).size(theme::TYPE_TITLE).family(theme::bold()).color(b.card_title)).wrap());
                ui.add(egui::Label::new(RichText::new(sub).size(theme::TYPE_BODY).color(b.card_sub)).wrap());
                if engine_starting {
                    ui.add(egui::Label::new(RichText::new(ENGINE_STARTING_NOTE).size(13.0).color(b.card_sub)).wrap());
                }
                ui.add_space(8.0);
                // centred under the text: last frame's row width sets the left space (egui rows do not centre)
                let row_id = egui::Id::unique("empty_canvas_row");
                let row_w: f32 = ui.data(|d| d.get_temp(row_id)).unwrap_or(0.0);
                ui.horizontal(|ui| {
                    ui.add_space(((ui.available_width() - row_w) / 2.0).max(0.0));
                    let start = ui.cursor().min.x;
                    match ws {
                        Workspace::Learn | Workspace::Lab => {
                            if n_examples > 0 && widgets::button(ui, Kind::Secondary, None, "Look at examples", true).clicked() {
                                ev = Some(EmptyEvent::BrowseExamples);
                            }
                            if widgets::button(ui, Kind::Ghost, None, "Load demo network", true).clicked() {
                                ev = Some(EmptyEvent::LoadDemo);
                            }
                        }
                        Workspace::Research => {
                            if widgets::button(ui, Kind::Secondary, None, "Add a component... (Ctrl+K)", true).clicked() {
                                ev = Some(EmptyEvent::NetworkActions);
                            }
                            if widgets::button(ui, Kind::Primary, None, "Open\u{2026}", true).on_hover_text("Open a saved network or experiment session (Ctrl+O)").clicked() {
                                ev = Some(EmptyEvent::Open);
                            }
                            if n_examples > 0 && widgets::button(ui, Kind::Secondary, None, "Open example\u{2026}", true).on_hover_text("Ctrl+Shift+O").clicked() {
                                ev = Some(EmptyEvent::BrowseExamples);
                            }
                            if widgets::button(ui, Kind::Ghost, None, "Load demo network", true).clicked() {
                                ev = Some(EmptyEvent::LoadDemo);
                            }
                        }
                    }
                    let w = ui.cursor().min.x - start - ui.spacing().item_spacing.x;
                    ui.data_mut(|d| d.insert_temp(row_id, w));
                });
            });
        });
    ev
}

/// Shown in the Inspector when nothing is selected.
pub fn nothing_selected_ui(ui: &mut Ui) {
    let t = theme::tokens(ui.ctx());
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
            icons::paint(ui.painter(), r.center(), 20.0, Icon::Sliders, t.text_muted);
            ui.label(theme::b("Nothing selected"));
        });
        ui.label("Click a part or a link on the canvas to see its settings here.");
    });
    ui.add_space(theme::SP_M);
    for text in [
        "1. Drag a part from the shelf onto the canvas.",
        "2. Drag from a part's dot to another part to link them.",
        "3. Press Run. Click a neuron to see its voltage below.",
    ] {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 18.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 3.0, t.accent);
            ui.add(egui::Label::new(text).wrap());
        });
    }
    ui.add_space(theme::SP_M);
    ui.label(theme::muted("Ctrl+K: network actions | F1: keyboard and mouse help", &t));
}
