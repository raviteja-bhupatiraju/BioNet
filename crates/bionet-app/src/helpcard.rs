//! "When your circuit doesn't work" (Teacher round 2, arc item 4): the four reasons a student's own circuit usually
//! fails, each with its fix. Opened from the Coach on the canvas and from the hint ladder of every free build.
use crate::theme;

pub const TITLE: &str = "When your circuit doesn't work";

/// What the student sees, and what to do about it.
pub const LINES: [(&str, &str); 4] = [
    ("Nothing fires", "give it a push or a stronger link."),
    ("Everything fires flat out", "add brakes (Inhibit links)."),
    ("A link does nothing", "make it stronger, or use more sender cells."),
    ("A Learn link already works before training", "start it weaker."),
];

/// The card as a small window; `open` turns false when the student closes it.
pub fn help_card_window(ctx: &egui::Context, open: &mut bool) {
    egui::Window::new(theme::b(TITLE).size(18.0)).open(open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).show(ctx, |ui| {
        ui.set_max_width(400.0);
        let t = theme::tokens(ui.ctx());
        ui.label(theme::muted("Run it, look at the spike rows and the numbers on the canvas, then find what you see:", &t));
        ui.add_space(theme::SP_S);
        for (seen, fix) in LINES {
            ui.horizontal_wrapped(|ui| {
                ui.label(theme::b(format!("{seen}:")));
                ui.label(fix);
            });
        }
        ui.add_space(theme::SP_S);
        ui.label(theme::muted("Change one thing at a time and run again.", &t));
    });
}
