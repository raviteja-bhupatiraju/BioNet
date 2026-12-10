//! Shared widgets: buttons, segmented control, tabs, cards, chips, status marks, callouts, toast classification.
use crate::anim::{self, easing};
use crate::icons::{self, Icon};
use crate::theme::{self, alpha, mix, Tokens, CONTROL_H, FOCUS_W, R_LG, R_MD, SMALL_CONTROL_H};
use egui::{pos2, vec2, Color32, CornerRadius, FontId, Frame, Margin, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Danger,
    Ghost,
}

/// Fill override for Run (success) and Pause (warning) buttons.
#[derive(Clone, Copy, Debug)]
pub struct Tint {
    pub fill: Color32,
    pub fg: Color32,
}

fn rr(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

fn text_w(ui: &Ui, text: &str, font: FontId) -> f32 {
    if text.is_empty() {
        0.0
    } else {
        ui.painter().layout_no_wrap(text.to_string(), font, Color32::WHITE).size().x
    }
}

pub(crate) fn focus_ring(p: &Painter, rect: Rect, t: &Tokens) {
    p.rect_stroke(rect.expand(2.0), rr(R_MD + 2), Stroke::new(FOCUS_W, t.accent), StrokeKind::Outside);
}

#[allow(clippy::too_many_arguments)]
fn button_impl(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str, trailing: bool, small: bool, enabled: bool, tint: Option<Tint>, min_w: f32) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let t = theme::tokens(ui.ctx());
        let rm = theme::reduce_motion(ui.ctx());
        let h = if small { SMALL_CONTROL_H } else { CONTROL_H };
        let size_pt = if small { 13.0 } else { 14.0 };
        let bold = matches!(kind, Kind::Primary | Kind::Danger) || tint.is_some();
        let font = if bold { FontId::new(size_pt, theme::bold()) } else { FontId::new(size_pt, egui::FontFamily::Proportional) };
        let pad = if kind == Kind::Primary { 14.0 } else { 12.0 };
        let isz = if small { 12.0 } else { 14.0 };
        let tw = text_w(ui, label, font.clone());
        let mut w = pad * 2.0 + tw;
        if icon.is_some() {
            w += isz + if label.is_empty() { 0.0 } else { 7.0 };
        }
        let w = w.max(min_w);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if ui.is_enabled() { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), label));
        let en = ui.is_enabled();
        let hk = ui.ctx().animate_bool_with_time_and_easing(resp.id, en && resp.hovered(), anim::dur(anim::HOVER_S, rm), easing::cubic_out);
        let down = en && resp.is_pointer_button_down_on();
        let (fill, stroke, fg) = if !en {
            match kind {
                Kind::Primary => (t.bg_active, Stroke::NONE, t.text_faint),
                Kind::Ghost => (Color32::TRANSPARENT, Stroke::NONE, t.text_faint),
                _ => (t.bg_raised, Stroke::new(1.0, t.line), t.text_faint),
            }
        } else if let Some(tn) = tint {
            let hov = if t.name == "light" { mix(tn.fill, Color32::BLACK, 0.10) } else { mix(tn.fill, Color32::WHITE, 0.12) };
            let f = if down { mix(tn.fill, Color32::BLACK, 0.15) } else { mix(tn.fill, hov, hk) };
            (f, Stroke::NONE, tn.fg)
        } else {
            match kind {
                Kind::Primary => {
                    let f = if down { mix(t.accent, t.on_accent, 0.15) } else { mix(t.accent, t.accent_hover, hk) };
                    (f, Stroke::NONE, t.on_accent)
                }
                Kind::Secondary => {
                    let f = if down { t.bg_active } else { mix(t.bg_raised, t.bg_hover, hk) };
                    (f, Stroke::new(1.0, mix(t.input_border, t.accent, hk)), t.text)
                }
                Kind::Danger => {
                    let f = if down { mix(t.danger_soft, t.danger, 0.2) } else { t.danger_soft };
                    (f, Stroke::new(1.0 + hk, t.danger), t.danger)
                }
                Kind::Ghost => {
                    let f = if down { t.bg_active } else { alpha(t.bg_hover, (255.0 * hk) as u8) };
                    (f, Stroke::NONE, mix(t.text_muted, t.text, hk))
                }
            }
        };
        let p = ui.painter();
        p.rect(rect, rr(R_MD), fill, stroke, StrokeKind::Inside);
        let galley = p.layout_no_wrap(label.to_string(), font, fg);
        let content_w = galley.size().x + if icon.is_some() { isz + if label.is_empty() { 0.0 } else { 7.0 } } else { 0.0 };
        let mut x = rect.center().x - content_w / 2.0;
        let cy = rect.center().y;
        if let (Some(i), false) = (icon, trailing) {
            icons::paint(p, pos2(x + isz / 2.0, cy), isz, i, fg);
            x += isz + if label.is_empty() { 0.0 } else { 7.0 };
        }
        p.galley(pos2(x, cy - galley.size().y / 2.0), galley.clone(), fg);
        if let (Some(i), true) = (icon, trailing) {
            icons::paint(p, pos2(x + galley.size().x + 7.0 + isz / 2.0, cy), isz, i, fg);
        }
        if resp.has_focus() {
            focus_ring(p, rect, &t);
        }
        resp
    })
    .inner
}

pub fn button(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str, enabled: bool) -> Response {
    button_impl(ui, kind, icon, label, false, false, enabled, None, 0.0)
}
/// Full-width button.
pub fn button_wide(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str) -> Response {
    let w = ui.available_width();
    button_impl(ui, kind, icon, label, false, false, true, None, w)
}
/// Full-width button, can be disabled.
pub fn button_wide_enabled(ui: &mut Ui, kind: Kind, label: &str, enabled: bool) -> Response {
    let w = ui.available_width();
    button_impl(ui, kind, None, label, false, false, enabled, None, w)
}
pub fn button_small(ui: &mut Ui, kind: Kind, icon: Option<Icon>, label: &str, enabled: bool) -> Response {
    button_impl(ui, kind, icon, label, false, true, enabled, None, 0.0)
}
pub fn button_trailing(ui: &mut Ui, kind: Kind, label: &str, icon: Icon, enabled: bool) -> Response {
    button_impl(ui, kind, Some(icon), label, true, false, enabled, None, 0.0)
}
/// A labelled on/off switch (the bench bar's Lab tools). Click anywhere on it to flip `on`.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let font = FontId::new(14.0, egui::FontFamily::Proportional);
    let tw = text_w(ui, label, font.clone());
    let (rect, mut resp) = ui.allocate_exact_size(vec2(34.0 + 8.0 + tw, CONTROL_H), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, label));
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let k = ui.ctx().animate_bool_with_time_and_easing(resp.id, *on, anim::dur(anim::HOVER_S, rm), easing::cubic_out);
    let track = Rect::from_min_size(pos2(rect.min.x, rect.center().y - 9.0), vec2(34.0, 18.0));
    let p = ui.painter();
    let fill = mix(t.bg_active, t.accent, k);
    p.rect(track, CornerRadius::same(9), fill, Stroke::new(1.0, mix(t.input_border, t.accent, k)), StrokeKind::Inside);
    let knob_x = track.min.x + 9.0 + 16.0 * k;
    p.circle_filled(pos2(knob_x, track.center().y), 6.5, if *on { t.on_accent } else { t.text_muted });
    let fg = if resp.hovered() { t.text } else { mix(t.text_muted, t.text, 0.6) };
    p.text(pos2(track.max.x + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, label, font, fg);
    if resp.has_focus() {
        focus_ring(p, rect, &t);
    }
    resp
}

/// Run (success) / Pause (warning) button: `warn` picks the colour.
pub fn run_button(ui: &mut Ui, icon: Icon, label: &str, warn: bool, enabled: bool) -> Response {
    let t = theme::tokens(ui.ctx());
    let fg = if t.name == "light" { Color32::WHITE } else { t.bg_base };
    let fill = if warn { t.warning } else { t.success };
    button_impl(ui, Kind::Primary, Some(icon), label, false, false, enabled, Some(Tint { fill, fg }), 96.0)
}

pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool, selected: bool) -> Response {
    icon_button_sized(ui, icon, tip, enabled, selected, 30.0, 16.0)
}

pub fn icon_button_sized(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool, selected: bool, size: f32, isz: f32) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        let t = theme::tokens(ui.ctx());
        let rm = theme::reduce_motion(ui.ctx());
        let (rect, resp) = ui.allocate_exact_size(vec2(size, size), if ui.is_enabled() { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), tip));
        let en = ui.is_enabled();
        let hk = ui.ctx().animate_bool_with_time_and_easing(resp.id, en && resp.hovered(), anim::dur(anim::HOVER_S, rm), easing::cubic_out);
        let down = en && resp.is_pointer_button_down_on();
        let fill = if selected {
            t.accent_soft
        } else if down {
            t.bg_active
        } else {
            alpha(t.bg_hover, (255.0 * hk) as u8)
        };
        let col = if !en {
            t.text_faint
        } else if selected {
            t.accent
        } else {
            mix(t.text_muted, t.text, hk)
        };
        let p = ui.painter();
        p.rect_filled(rect, rr(R_MD), fill);
        icons::paint(p, rect.center(), isz, icon, col);
        if resp.has_focus() {
            focus_ring(p, rect, &t);
        }
        resp
    })
    .inner
    .on_hover_text(tip)
    .on_disabled_hover_text(tip)
}

/// Returns true when the value changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let font_b = FontId::new(13.0, theme::bold());
    let font = FontId::new(13.0, egui::FontFamily::Proportional);
    let seg_w = options.iter().map(|(_, l)| text_w(ui, l, font_b.clone())).fold(0.0f32, f32::max) + 20.0;
    let total = seg_w * options.len() as f32 + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 28.0), Sense::hover());
    let id = ui.scope_id().with(("segmented", rect.min.x as i32, rect.min.y as i32));
    let mut changed = false;
    ui.painter().rect_filled(rect, rr(R_MD), t.bg_sunken);
    let sel_i = options.iter().position(|(v, _)| *v == *value).unwrap_or(0);
    let target_x = rect.min.x + 2.0 + seg_w * sel_i as f32;
    let x = ui.ctx().animate_value_with_time(id, target_x, anim::dur(anim::SEGMENT_S, rm));
    let sel_rect = Rect::from_min_size(pos2(x, rect.min.y + 2.0), vec2(seg_w, 24.0));
    let sel_fill = if t.dark { t.bg_hover } else { t.bg_raised };
    ui.painter().rect(sel_rect, rr(R_MD - 2), sel_fill, Stroke::new(1.0, t.line), StrokeKind::Inside);
    for (i, (v, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.min.x + 2.0 + seg_w * i as f32, rect.min.y + 2.0), vec2(seg_w, 24.0));
        let resp = ui.interact(r, id.with(i), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *v == *value, *label));
        let selected = *v == *value;
        let col = if selected || resp.hovered() {
            t.text
        } else {
            t.text_muted
        };
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, if selected { font_b.clone() } else { font.clone() }, col);
        if resp.clicked() && !selected {
            *value = *v;
            changed = true;
        }
        if resp.has_focus() {
            focus_ring(ui.painter(), r, &t);
        }
    }
    changed
}

/// Dock tabs. Items: (value, icon, label, tooltip, tab colour).
pub fn tabs<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, items: &[(T, Icon, &str, &str, Color32)]) -> bool {
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let font = FontId::new(14.0, egui::FontFamily::Proportional);
    let font_b = FontId::new(14.0, theme::bold());
    let avail = ui.available_width();
    let full: Vec<f32> = items.iter().map(|(_, _, l, _, _)| 10.0 + 14.0 + 6.0 + text_w(ui, l, font_b.clone()) + 10.0).collect();
    let widths: Vec<f32> = full.iter().map(|w| w.min(avail)).collect();
    let mut positions = Vec::with_capacity(items.len());
    let (mut x, mut y) = (0.0, 0.0);
    for width in &widths {
        if x > 0.0 && x + width > avail {
            x = 0.0;
            y += 34.0;
        }
        positions.push(vec2(x, y));
        x += width;
    }
    let (rect, _) = ui.allocate_exact_size(vec2(avail, y + 34.0), Sense::hover());
    let id = ui.scope_id().with("dock_tabs");
    let mut changed = false;
    let mut sel: Option<(f32, f32, f32, Color32)> = None;
    for (i, (v, icon, label, tip, col)) in items.iter().enumerate() {
        let r = Rect::from_min_size(rect.min + positions[i], vec2(widths[i], 32.0));
        let resp = ui.interact(r, id.with(i), Sense::click()).on_hover_text(*tip);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *v == *value, *label));
        let selected = *v == *value;
        let pill = r.shrink2(vec2(2.0, 3.0));
        if selected {
            ui.painter().rect_filled(pill, rr(R_MD), alpha(*col, 40));
            sel = Some((r.min.x + 6.0, r.width() - 12.0, r.max.y - 1.0, *col));
        } else if resp.hovered() {
            ui.painter().rect_filled(pill, rr(R_MD), t.bg_hover);
        }
        icons::paint(ui.painter(), pos2(r.min.x + 10.0 + 7.0, r.center().y), 14.0, *icon, *col);
        let tc = if selected { t.text } else { t.text_muted };
        ui.painter().text(pos2(r.min.x + 10.0 + 14.0 + 6.0, r.center().y), egui::Align2::LEFT_CENTER, label, if selected { font_b.clone() } else { font.clone() }, tc);
        if resp.has_focus() {
            focus_ring(ui.painter(), pill, &t);
        }
        if resp.clicked() && !selected {
            *value = *v;
            changed = true;
        }
    }
    ui.painter().line_segment([pos2(rect.min.x, rect.max.y - 1.0), pos2(rect.max.x, rect.max.y - 1.0)], Stroke::new(1.0, t.line));
    if let Some((ux, uw, uy, col)) = sel {
        let d = anim::dur(anim::TAB_S, rm);
        let ax = ui.ctx().animate_value_with_time(id.with("x"), ux, d);
        let aw = ui.ctx().animate_value_with_time(id.with("w"), uw, d);
        ui.painter().rect_filled(Rect::from_min_size(pos2(ax, uy), vec2(aw, 2.0)), rr(1), col);
    }
    changed
}

fn card_frame(t: &Tokens, stroke: Stroke) -> Frame {
    Frame::new().fill(t.bg_raised).stroke(stroke).corner_radius(rr(R_LG)).inner_margin(Margin::same(12))
}

pub fn card<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    let t = theme::tokens(ui.ctx());
    card_frame(&t, Stroke::new(1.0, t.line))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            f(ui)
        })
        .inner
}

pub fn card_accent<R>(ui: &mut Ui, accent: Color32, f: impl FnOnce(&mut Ui) -> R) -> R {
    let t = theme::tokens(ui.ctx());
    let out = card_frame(&t, Stroke::new(1.0, t.line))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            f(ui)
        });
    let r = out.response.rect;
    let stripe = Rect::from_min_max(r.min + vec2(1.0, 1.0), pos2(r.min.x + 4.0, r.max.y - 1.0));
    ui.painter().rect_filled(stripe, CornerRadius { nw: R_LG - 1, sw: R_LG - 1, ne: 0, se: 0 }, accent);
    out.inner
}

pub fn card_selected<R>(ui: &mut Ui, f: impl FnOnce(&mut Ui) -> R) -> R {
    let t = theme::tokens(ui.ctx());
    let out = card_frame(&t, Stroke::new(1.5, t.accent)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        f(ui)
    });
    ui.painter().rect_stroke(out.response.rect.expand(1.5), rr(R_LG + 2), Stroke::new(3.0, t.accent_soft), StrokeKind::Outside);
    out.inner
}

pub fn overlay_frame(t: &Tokens) -> Frame {
    let stroke = if t.name == "high_contrast" { Stroke::new(1.5, t.line_strong) } else { Stroke::new(1.0, t.line) };
    Frame::new().fill(t.bg_raised).stroke(stroke).corner_radius(rr(R_LG)).inner_margin(Margin::same(12)).shadow(theme::popup_shadow(t))
}

pub fn chip(ui: &mut Ui, icon: Option<Icon>, text: &str, fg: Color32, bg: Color32) -> Response {
    let font = FontId::new(12.0, theme::bold());
    let tw = text_w(ui, text, font.clone());
    let w = 16.0 + tw + icon.map_or(0.0, |_| 11.0 + 5.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, rr(10), bg);
    let mut x = rect.min.x + 8.0;
    if let Some(i) = icon {
        icons::paint(p, pos2(x + 5.5, rect.center().y), 11.0, i, fg);
        x += 16.0;
    }
    p.text(pos2(x, rect.center().y), egui::Align2::LEFT_CENTER, text, font, fg);
    resp
}

/// Neutral tag chip (gallery): text_muted on bg_sunken with a 1 px line.
pub fn tag_chip(ui: &mut Ui, text: &str) -> Response {
    let t = theme::tokens(ui.ctx());
    let font = FontId::new(12.0, theme::bold());
    let w = 16.0 + text_w(ui, text, font.clone());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
    ui.painter().rect(rect, rr(10), t.bg_sunken, Stroke::new(1.0, t.line), StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, font, t.text_muted);
    resp
}

pub fn swatch(ui: &mut Ui, c: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    ui.painter().rect_filled(rect, rr(3), c);
}

pub fn section(ui: &mut Ui, text: &str) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(theme::SP_L);
    ui.label(theme::overline(text, &t));
    ui.add_space(theme::SP_XS);
}

/// Section header with its own colour (inspector sections).
pub fn section_colored(ui: &mut Ui, text: &str, col: Color32) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(theme::SP_L);
    ui.label(theme::overline(text, &t).color(col));
    ui.add_space(theme::SP_XS);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Pending,
    Idle,
    Info,
    Warning,
    Error,
}

pub fn paint_status(p: &Painter, c: Pos2, size: f32, s: Status, t: &Tokens, now_s: f64, reduce_motion: bool) {
    match s {
        Status::Pass => icons::paint2(p, c, size, Icon::Success, t.success, t.bg_base),
        Status::Fail | Status::Error => icons::paint2(p, c, size, Icon::Error, t.danger, t.bg_base),
        Status::Pending => {
            if reduce_motion {
                icons::paint(p, c, size, Icon::Hourglass, t.info);
            } else {
                icons::paint_spinner(p, c, size, t.info, now_s);
            }
        }
        Status::Idle => icons::paint(p, c, size, Icon::Ring, t.text_faint),
        Status::Info => icons::paint(p, c, size, Icon::Info, t.info),
        Status::Warning => icons::paint(p, c, size, Icon::Warning, t.warning),
    }
}

pub fn status_mark(ui: &mut Ui, s: Status, now_s: f64, reduce_motion: bool) -> Response {
    let t = theme::tokens(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    paint_status(ui.painter(), rect.center(), 16.0, s, &t, now_s, reduce_motion);
    resp
}

pub fn status_color(s: Status, t: &Tokens) -> Color32 {
    match s {
        Status::Pass => t.success,
        Status::Fail | Status::Error => t.danger,
        Status::Pending | Status::Info => t.info,
        Status::Warning => t.warning,
        Status::Idle => t.text_faint,
    }
}

pub fn callout(ui: &mut Ui, s: Status, text: &str) {
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let now = ui.ctx().input(|i| i.time);
    let fill = match s {
        Status::Pass => t.success_soft,
        Status::Fail | Status::Error => t.danger_soft,
        Status::Warning => t.warning_soft,
        _ => t.info_soft,
    };
    Frame::new().fill(fill).corner_radius(rr(R_MD)).inner_margin(Margin::symmetric(10, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            status_mark(ui, s, now, rm);
            ui.add(egui::Label::new(egui::RichText::new(text).size(13.0).color(t.text)).wrap());
        });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

pub fn toast_kind(text: &str) -> ToastKind {
    let coded = text.split_once(": ").is_some_and(|(code, _)| !code.is_empty() && code.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') && code.chars().next().is_some_and(|c| c.is_ascii_lowercase()));
    if text.starts_with("Could not") || text.starts_with("The run did not start") || text.starts_with("The recording failed") || text.starts_with("The engine reported a problem") || coded {
        ToastKind::Error
    } else if text.starts_with("You changed a setting") || text.starts_with("You changed a parameter") {
        // the engine notice is neutral information (A1); only a changed lesson setting warns
        ToastKind::Warning
    } else if text.starts_with("Saved") || text.starts_with("Fixed:") || text.starts_with("Undid:") || text.starts_with("Redid:") {
        ToastKind::Success
    } else {
        ToastKind::Info
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_kinds() {
        assert_eq!(toast_kind("Could not save: x"), ToastKind::Error);
        assert_eq!(toast_kind("build_failed: boom"), ToastKind::Error);
        assert_eq!(toast_kind(crate::hostclient::FALLBACK_TEXT), ToastKind::Info);
        assert_eq!(toast_kind(crate::hostclient::TIMEOUT_TEXT), ToastKind::Info);
        assert_eq!(toast_kind(&crate::hostclient::stopped_text("boom")), ToastKind::Info);
        assert_eq!(toast_kind("Saved a.bionet.json"), ToastKind::Success);
        assert_eq!(toast_kind("Undid: Move"), ToastKind::Success);
        assert_eq!(toast_kind("Wait until the run is finished."), ToastKind::Info);
        assert_eq!(toast_kind(crate::hostclient::FALLBACK_NOTICE), ToastKind::Info);
        assert_eq!(toast_kind("The engine reported a problem: boom (code build_failed)."), ToastKind::Error);
        assert_eq!(toast_kind("You changed a setting. Run the experiment again to check."), ToastKind::Warning);
        assert_eq!(toast_kind("You changed a parameter. Run the experiment again to check."), ToastKind::Warning);
    }
}

