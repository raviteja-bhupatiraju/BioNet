//! Drawing Home. One accent control per screen: the hero's Start / Continue (Designer 02 §2, §6).
use super::{HomeAction, HomeCtx, HomeState, HomeTab, Mark, NameDraft};
use crate::icons::{self, Icon};
use crate::mynetworks::{age_text, MyNetwork, TEMPLATES};
use crate::theme::{self, Tokens};
use crate::tutorial::avail::Availability;
use crate::tutorial::data::{PathEntry, PathKind, PathStage};
use crate::widgets::{self, Kind};
use egui::{pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui};

/// Widest content column.
pub const MAX_W: f32 = 1120.0;
/// Side gutter of the content column.
pub const GUTTER: f32 = 24.0;
pub const ROW_H: f32 = 30.0;
const STAGE_MIN_W: f32 = 320.0;
const GAP: f32 = 16.0;

fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

fn bold(size: f32) -> FontId {
    FontId::new(size, theme::bold())
}

fn columns(w: f32, min: f32) -> usize {
    (((w + GAP) / (min + GAP)).floor() as usize).max(1)
}

fn col_w(w: f32, cols: usize) -> f32 {
    (w - GAP * (cols as f32 - 1.0)) / cols as f32
}

/// The whole Home page. Returns the one thing the student asked for this frame.
pub fn home_ui(ui: &mut Ui, st: &mut HomeState, cx: &mut HomeCtx) -> Option<HomeAction> {
    let t = theme::tokens(ui.ctx());
    let mut out: Option<HomeAction> = None;
    let full = ui.available_width();
    let w = (full - 2.0 * GUTTER).clamp(320.0, MAX_W);
    let side = ((full - w) / 2.0).max(0.0);
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(side);
            ui.vertical(|ui| {
                ui.set_width(w);
                ui.add_space(theme::SP_XL);
                header(ui, &t, cx, &mut out);
                ui.add_space(theme::SP_XL);
                let compact = st.tab != HomeTab::Path || cx.path.walk().next().is_some_and(|e| cx.progress.done(&e.id));
                hero(ui, &t, cx, compact, &mut out);
                ui.add_space(theme::SP_M);
                more_links(ui, &t, &mut out);
                if cx.name_due {
                    ui.add_space(theme::SP_L);
                    name_card(ui, &t, st, &mut out);
                }
                ui.add_space(if compact { theme::SP_XL } else { theme::SP_XXL });
                tab_bar(ui, &t, st.tab, cx, &mut out);
                ui.add_space(theme::SP_XL);
                match st.tab {
                    HomeTab::Path => path_tab(ui, &t, cx, w, &mut out),
                    HomeTab::Challenges => challenges_tab(ui, &t, cx, w, &mut out),
                    HomeTab::MyNetworks => networks_tab(ui, &t, st, cx, w, &mut out),
                    HomeTab::Explore => explore_tab(ui, &t, st, cx, w, &mut out),
                    HomeTab::Textbook => textbook_tab(ui, &t, cx, w, &mut out),
                }
                ui.add_space(48.0);
            });
        });
    });
    if !cx.reduce_motion {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    out
}

fn set(out: &mut Option<HomeAction>, a: HomeAction) {
    if out.is_none() {
        *out = Some(a);
    }
}

// ---------------------------------------------------------------- header, hero, links

fn header(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, out: &mut Option<HomeAction>) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
        neuron_glyph(ui.painter(), r, t, 0.55, false);
        ui.label(RichText::new("BioNet").font(bold(20.0)).color(t.text));
        ui.add_space(theme::SP_M);
        ui.label(RichText::new("Build little brains. Watch them think.").font(font(15.0)).color(t.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            avatar_menu(ui, t, cx, out);
            if cx.settings_button && widgets::icon_button(ui, Icon::Settings, "Settings", true, false).clicked() {
                set(out, HomeAction::Settings);
            }
            ui.add_space(theme::SP_M);
            let mut theme_choice = cx.theme;
            let before = theme_choice;
            if widgets::segmented(ui, &mut theme_choice, &[(theme::ThemeChoice::Light, "Light"), (theme::ThemeChoice::Dark, "Dark")]) && theme_choice != before {
                set(out, HomeAction::SetTheme(theme_choice));
            }
        });
    });
}

fn avatar_menu(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, out: &mut Option<HomeAction>) {
    let name = if super::is_default_name(cx.nickname) { "Me".to_string() } else { cx.nickname.to_string() };
    let col = crate::game::icons::avatar_color(cx.avatar_color);
    let r = ui.menu_button(RichText::new(format!("     {name}      ")).color(t.text).font(font(14.0)), |ui| {
        ui.set_min_width(200.0);
        if ui.button("Profile").clicked() {
            set(out, HomeAction::Profile);
        }
        if ui.button(if super::is_default_name(cx.nickname) { "Add my name\u{2026}" } else { "Change my name\u{2026}" }).clicked() {
            set(out, HomeAction::AskName);
        }
        ui.separator();
        ui.label(theme::overline("FOR TEACHERS", t));
        teacher_items(ui, out);
        let mut on = cx.projector;
        if ui.checkbox(&mut on, "Projector mode (big text, light)").changed() {
            set(out, HomeAction::Projector(on));
        }
        ui.separator();
        if ui.button("Student guide").clicked() {
            set(out, HomeAction::StudentGuide);
        }
    });
    // the avatar dot in its colour
    let rect = r.response.rect;
    ui.painter().circle_filled(pos2(rect.min.x + 13.0, rect.center().y), 6.0, col);
    icons::paint(ui.painter(), pos2(rect.max.x - 14.0, rect.center().y), 12.0, Icon::ChevronDown, t.text_muted);
}

fn teacher_items(ui: &mut Ui, out: &mut Option<HomeAction>) {
    if ui.button("Teacher view (class progress)").clicked() {
        set(out, HomeAction::TeacherView);
    }
    if ui.button("Teacher guide").clicked() {
        set(out, HomeAction::TeacherGuide);
    }
}

/// A big accent button (the one next action on Home).
fn hero_button(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let f = bold(17.0);
    let g = ui.painter().layout_no_wrap(label.to_string(), f.clone(), t.on_accent);
    let size = vec2(g.size().x + 56.0 + 18.0, 46.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let fill = if resp.hovered() { t.accent_hover } else { t.accent };
    ui.painter().rect_filled(rect, CornerRadius::same(theme::R_LG), fill);
    let x = rect.center().x - (g.size().x + 18.0 + 10.0) / 2.0;
    ui.painter().galley(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), t.on_accent);
    icons::paint(ui.painter(), pos2(x + g.size().x + 10.0 + 9.0, rect.center().y), 16.0, Icon::Play, t.on_accent);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), CornerRadius::same(theme::R_LG + 2), Stroke::new(theme::FOCUS_W, t.accent), StrokeKind::Outside);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Title, subtitle and button label of the hero card.
pub fn hero_texts(cx: &HomeCtx) -> (String, String, String, Option<String>) {
    let entry = cx.continue_to.and_then(|id| cx.path.entry(id));
    match entry {
        Some((stage, e)) if cx.progress.returning => {
            let eyebrow = match stage {
                Some(s) => format!("CONTINUE \u{b7} STAGE {} \u{b7} {}", s.number, s.title.to_uppercase()),
                None => "CONTINUE \u{b7} OPEN PROJECT".to_string(),
            };
            (entry_title(e), minutes_text(e.minutes), "Continue".into(), Some(eyebrow))
        }
        Some(_) | None if !cx.progress.returning => ("Make your first neuron fire".into(), "about 5 minutes \u{b7} no science needed".into(), "Start".into(), None),
        _ => ("You finished the path".into(), "Now build your own networks. BioNet keeps every one for you.".into(), "Open the bench".into(), Some("WELL DONE".into())),
    }
}

/// The hero card: 330 px with the big neuron for a first start, 180 px once lesson 1.1 is done or on another tab,
/// so the Path stays above the fold.
fn hero(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, compact: bool, out: &mut Option<HomeAction>) {
    let (title, sub, button, eyebrow) = hero_texts(cx);
    let margin = if compact { 20 } else { 24 };
    let frame = Frame::new().fill(t.bg_raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(theme::R_XL)).inner_margin(Margin::same(margin));
    let (art, title_size, top) = match (compact, eyebrow.is_some()) {
        (true, _) => (vec2(150.0, 102.0), 28.0, 4.0),
        (false, true) => (vec2(220.0, 150.0), 30.0, 14.0),
        (false, false) => (vec2(220.0, 150.0), 36.0, 26.0),
    };
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(art, Sense::hover());
            hero_neuron(ui.painter(), r, t, cx.now_s, cx.reduce_motion);
            ui.add_space(if compact { theme::SP_XL } else { theme::SP_XXL });
            ui.vertical(|ui| {
                ui.add_space(top);
                if let Some(e) = &eyebrow {
                    ui.label(theme::overline(e, t));
                }
                ui.add(egui::Label::new(RichText::new(&title).font(bold(title_size)).color(t.text)).truncate());
                ui.label(RichText::new(&sub).font(font(15.0)).color(t.text_muted));
                ui.add_space(if compact { theme::SP_M } else { theme::SP_L });
                if hero_button(ui, t, &button).clicked() {
                    set(out, HomeAction::Continue);
                }
            });
        });
    });
}

/// A quiet text link: muted, underlined while hovered (Home's one accent is the hero button).
fn link(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let id = ui.next_auto_id();
    let hovered = ui.ctx().data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let mut rt = RichText::new(text).font(font(15.0)).color(if hovered { t.text } else { t.text_muted });
    if hovered {
        rt = rt.underline();
    }
    let r = ui.add(egui::Label::new(rt).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.ctx().data_mut(|d| d.insert_temp(id, r.hovered()));
    r
}

fn more_links(ui: &mut Ui, t: &Tokens, out: &mut Option<HomeAction>) {
    ui.horizontal(|ui| {
        ui.add_space(theme::SP_XL);
        ui.label(RichText::new("or").font(font(15.0)).color(t.text_muted));
        ui.add_space(theme::SP_S);
        if link(ui, t, "Open the bench and build").clicked() {
            set(out, HomeAction::OpenBench);
        }
        ui.label(RichText::new("\u{b7}").color(t.text_muted));
        if link(ui, t, "Look at examples").clicked() {
            set(out, HomeAction::Tab(HomeTab::Explore));
        }
        ui.label(RichText::new("\u{b7}").color(t.text_muted));
        let r = link(ui, t, "I'm a teacher");
        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(220.0);
            teacher_items(ui, out);
        });
    });
}

/// "Keep your progress under a name?" in one row; the class code waits behind "Have a class code?".
fn name_card(ui: &mut Ui, t: &Tokens, st: &mut HomeState, out: &mut Option<HomeAction>) {
    let draft = st.name_draft.get_or_insert_with(NameDraft::default);
    let frame = Frame::new().fill(t.bg_raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(theme::R_LG)).inner_margin(Margin::symmetric(16, 10));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Keep your progress under a name?").font(bold(15.0)).color(t.text)).on_hover_text("Your progress stays on this computer. A first name or a nickname is enough.");
            ui.add_space(theme::SP_S);
            let r = ui.add(egui::TextEdit::singleline(&mut draft.nickname).hint_text("Your name").char_limit(crate::game::profile::NICKNAME_MAX).desired_width(180.0));
            if !draft.focused {
                r.request_focus();
                draft.focused = true;
            }
            if draft.class_open {
                ui.add(egui::TextEdit::singleline(&mut draft.class_code).hint_text("Class code").char_limit(crate::game::profile::CLASS_CODE_MAX).desired_width(130.0));
            }
            let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let ok = !draft.nickname.trim().is_empty();
            if widgets::button(ui, Kind::Secondary, None, "Keep it", ok).clicked() || (enter && ok) {
                set(out, HomeAction::SaveName(draft.clone()));
            }
            if widgets::button(ui, Kind::Ghost, None, "Not now", true).clicked() {
                set(out, HomeAction::DismissName);
            }
            if !draft.class_open && link(ui, t, "Have a class code?").clicked() {
                draft.class_open = true;
            }
        });
    });
}

fn tab_bar(ui: &mut Ui, t: &Tokens, current: HomeTab, cx: &HomeCtx, out: &mut Option<HomeAction>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
    let mut x = rect.min.x;
    let (done, total) = cx.progress.path_counts(cx.path);
    for tab in HomeTab::ALL {
        let label = match tab {
            HomeTab::Path if cx.progress.returning => format!("Path \u{b7} {done} of {total}"),
            _ => tab.label().to_string(),
        };
        let on = tab == current;
        let f = if on { bold(16.0) } else { font(16.0) };
        let g = ui.painter().layout_no_wrap(label.clone(), f, if on { t.text } else { t.text_muted });
        let r = Rect::from_min_size(pos2(x, rect.min.y), vec2(g.size().x + 24.0, rect.height()));
        let resp = ui.interact(r, ui.scope_id().with(("home_tab", tab.label())), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, &label));
        if resp.hovered() && !on {
            ui.painter().rect_filled(r.shrink2(vec2(2.0, 4.0)), CornerRadius::same(theme::R_MD), t.bg_hover);
        }
        ui.painter().galley(pos2(r.min.x + 12.0, r.center().y - g.size().y / 2.0), g, t.text);
        if on {
            ui.painter().rect_filled(Rect::from_min_max(pos2(r.min.x + 8.0, r.max.y - 3.0), pos2(r.max.x - 8.0, r.max.y)), CornerRadius::same(1), t.text);
        }
        if resp.clicked() && !on {
            set(out, HomeAction::Tab(tab));
        }
        x = r.max.x + 4.0;
    }
    ui.painter().line_segment([pos2(rect.min.x, rect.max.y), pos2(rect.max.x, rect.max.y)], Stroke::new(1.0, t.line));
}

// ---------------------------------------------------------------- Path

fn entry_title(e: &PathEntry) -> String {
    match (e.kind, e.number()) {
        (PathKind::Lesson, Some(n)) => format!("{n} {}", e.title),
        _ => e.title.clone(),
    }
}

fn minutes_text(m: Option<u32>) -> String {
    m.map(|m| format!("about {m} minutes")).unwrap_or_default()
}

/// Done ✓, next ● (accent), started ◐, not yet ○.
fn paint_mark(p: &egui::Painter, c: egui::Pos2, mark: Mark, t: &Tokens) {
    match mark {
        Mark::Done => icons::paint2(p, c, 16.0, Icon::Success, t.success, t.bg_base),
        Mark::Next => {
            p.circle_filled(c, 7.0, t.accent);
            p.circle_filled(c, 2.5, t.on_accent);
        }
        Mark::Started => {
            p.circle_stroke(c, 6.5, Stroke::new(1.5, t.text_muted));
            p.add(egui::Shape::convex_polygon((0..=16).map(|k| c + 6.5 * egui::Vec2::angled(std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 16.0)).collect(), t.text_muted, Stroke::NONE));
        }
        Mark::NotYet => {
            p.circle_stroke(c, 6.5, Stroke::new(1.5, t.text_faint));
        }
    }
}

fn chip_text(p: &egui::Painter, right: egui::Pos2, text: &str, t: &Tokens) -> f32 {
    let g = p.layout_no_wrap(text.to_string(), bold(11.0), t.text_muted);
    let r = Rect::from_min_size(pos2(right.x - g.size().x - 14.0, right.y - 10.0), vec2(g.size().x + 14.0, 20.0));
    p.rect(r, CornerRadius::same(10), t.bg_sunken, Stroke::new(1.0, t.line), StrokeKind::Inside);
    p.galley(pos2(r.min.x + 7.0, r.center().y - g.size().y / 2.0), g, t.text_muted);
    r.width()
}

/// One clickable row of a stage card.
fn entry_row(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, e: &PathEntry, out: &mut Option<HomeAction>) {
    let s = cx.progress.state(&e.id);
    let soon = s.avail == Availability::ComingSoon;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), if soon { Sense::hover() } else { Sense::click() });
    let label = entry_title(e);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !soon, &label));
    let p = ui.painter();
    if resp.hovered() && !soon {
        p.rect_filled(rect.expand2(vec2(6.0, 0.0)), CornerRadius::same(theme::R_MD), t.bg_hover);
    }
    paint_mark(p, pos2(rect.min.x + 9.0, rect.center().y), s.mark, t);
    let mut right = rect.max.x;
    let tail = if soon {
        Some("Coming soon")
    } else if s.avail == Availability::NeedsJulia {
        Some("Full engine")
    } else {
        None
    };
    match tail {
        Some(c) => right -= chip_text(p, pos2(right, rect.center().y), c, t) + 8.0,
        None => {
            if let Some(m) = e.minutes {
                let g = p.layout_no_wrap(format!("{m} min"), font(12.0), t.text_faint);
                right -= g.size().x;
                p.galley(pos2(right, rect.center().y - g.size().y / 2.0), g, t.text_faint);
                right -= 8.0;
            }
        }
    }
    let x = rect.min.x + 26.0;
    let col = if soon { t.text_faint } else { t.text };
    let mut job = egui::text::LayoutJob::default();
    if let Some(n) = e.number().filter(|_| e.kind == PathKind::Lesson) {
        job.append(&format!("{n}  "), 0.0, egui::TextFormat::simple(font(13.0), t.text_muted));
    }
    if e.kind == PathKind::Challenge {
        job.append("Challenge: ", 0.0, egui::TextFormat::simple(font(14.0), t.text_muted));
    }
    let fmt = if s.mark == Mark::Next { bold(14.0) } else { font(14.0) };
    job.append(&e.title, 0.0, egui::TextFormat::simple(fmt, col));
    if e.optional {
        job.append("  optional", 0.0, egui::TextFormat::simple(font(12.0), t.text_faint));
    }
    job.wrap = egui::text::TextWrapping { max_width: (right - x).max(20.0), max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    let g = p.layout_job(job);
    p.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, col);
    let resp = if soon { resp.on_hover_text("This one is still being written.") } else { resp.on_hover_cursor(egui::CursorIcon::PointingHand) };
    if resp.clicked() {
        set(out, HomeAction::OpenEntry(e.id.clone()));
    }
}

/// Cards of one grid row share the tallest card's content height (measured last frame).
fn row_height(ui: &Ui, key: (usize, usize)) -> (egui::Id, f32) {
    let id = egui::Id::unique(("home_row_h", key));
    (id, ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0))
}

fn stage_card(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, s: &PathStage, h: f32, out: &mut Option<HomeAction>) -> f32 {
    let (done, total) = cx.progress.stage_counts(s);
    let highlighted = cx.highlight_stage == Some(s.id.as_str());
    let stroke = if highlighted { Stroke::new(2.0, t.info) } else { Stroke::new(1.0, t.line) };
    let frame = Frame::new().fill(t.bg_raised).stroke(stroke).corner_radius(CornerRadius::same(theme::R_LG)).inner_margin(Margin::same(16));
    let inner_w = ui.available_width() - 34.0;
    let r = frame.show(ui, |ui| {
        ui.set_width(inner_w);
        ui.set_min_height(h);
        let top = ui.cursor().top();
        let eyebrow = match s.minutes {
            Some(m) => format!("STAGE {} \u{b7} ABOUT {m} MIN", s.number),
            None => format!("STAGE {}", s.number),
        };
        ui.horizontal(|ui| {
            ui.label(theme::overline(&eyebrow, t));
            if highlighted {
                widgets::chip(ui, None, "Today in class", t.info, t.info_soft);
            }
        });
        ui.label(RichText::new(&s.title).font(bold(20.0)).color(t.text));
        if !s.subtitle.is_empty() {
            ui.add(egui::Label::new(RichText::new(&s.subtitle).font(font(14.0)).color(t.text_muted)).wrap());
        }
        ui.add_space(2.0);
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
        let track = Rect::from_min_size(pos2(bar.min.x, bar.center().y - 2.0), vec2(bar.width() - 80.0, 4.0));
        ui.painter().rect_filled(track, CornerRadius::same(2), t.bg_sunken);
        let frac = if total == 0 { 0.0 } else { done as f32 / total as f32 };
        if frac > 0.0 {
            ui.painter().rect_filled(Rect::from_min_size(track.min, vec2(track.width() * frac, 4.0)), CornerRadius::same(2), t.success);
        }
        ui.painter().text(pos2(bar.max.x, bar.center().y), Align2::RIGHT_CENTER, format!("{done} of {total} done"), font(12.0), t.text_muted);
        ui.add_space(theme::SP_S);
        for e in s.path_rows() {
            entry_row(ui, t, cx, e, out);
        }
        let more = s.challenges().count().saturating_sub(1);
        if more > 0 {
            let r = ui.add(egui::Label::new(RichText::new(format!("+ {more} more {}", if more == 1 { "challenge" } else { "challenges" })).font(font(13.0)).color(t.text_muted).underline()).sense(Sense::click()));
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                set(out, HomeAction::Tab(HomeTab::Challenges));
            }
        }
        ui.cursor().top() - top
    });
    r.inner
}

fn path_tab(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, w: f32, out: &mut Option<HomeAction>) {
    if cx.path.stages.is_empty() {
        ui.label(RichText::new("The path is not installed. Open Explore or the Textbook track.").color(t.text_muted));
        return;
    }
    let cols = columns(w, STAGE_MIN_W).min(3);
    let cw = col_w(w, cols);
    let rows: Vec<&[PathStage]> = cx.path.stages.chunks(cols).collect();
    // the project fills the free cell next to the last stage, else it gets its own row
    let in_grid = cols > 1 && rows.last().is_some_and(|r| r.len() < cols);
    for (k, chunk) in rows.iter().enumerate() {
        let (id, h) = row_height(ui, (k, cols));
        let mut tallest = 0.0f32;
        let project = cx.path.project.as_ref().filter(|_| in_grid && k + 1 == rows.len());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for s in chunk.iter() {
                ui.allocate_ui_with_layout(vec2(cw, h), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(cw);
                    tallest = tallest.max(stage_card(ui, t, cx, s, h, out));
                });
            }
            if let Some(p) = project {
                let pw = w - (cw + GAP) * chunk.len() as f32;
                ui.allocate_ui_with_layout(vec2(pw, h), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(pw);
                    project_card(ui, t, cx, p, h, true, out);
                });
            }
        });
        if (tallest - h).abs() > 0.5 {
            ui.ctx().data_mut(|d| d.insert_temp(id, tallest));
            ui.ctx().request_discard("home stage card heights");
        }
        ui.add_space(GAP);
    }
    if let Some(p) = cx.path.project.as_ref().filter(|_| !in_grid) {
        project_card(ui, t, cx, p, 0.0, false, out);
    }
}

/// The open project: a grid cell next to the last stage (`cell`, `h` tall) or a full-width row.
fn project_card(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, p: &PathEntry, h: f32, cell: bool, out: &mut Option<HomeAction>) {
    let s = cx.progress.state(&p.id);
    let soon = s.avail == Availability::ComingSoon;
    let frame = Frame::new().fill(t.bg_raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(theme::R_LG)).inner_margin(Margin::same(16));
    let buttons = |ui: &mut Ui, out: &mut Option<HomeAction>| {
        if widgets::button(ui, Kind::Secondary, None, if soon { "Coming soon" } else { "Open" }, !soon).clicked() {
            set(out, HomeAction::OpenEntry(p.id.clone()));
        }
        if cx.work.contains(&p.id) && widgets::button(ui, Kind::Secondary, None, "Hand in my work", true).on_hover_text("Write a file with your network and your answers for your teacher.").clicked() {
            set(out, HomeAction::HandIn(p.id.clone()));
        }
    };
    let text = |ui: &mut Ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            paint_mark(ui.painter(), r.center(), s.mark, t);
            ui.label(theme::overline("THE END OF THE PATH \u{b7} OPEN PROJECT", t));
        });
        ui.label(RichText::new(&p.title).font(bold(20.0)).color(t.text));
        if let Some(g) = &p.goal {
            ui.add(egui::Label::new(RichText::new(g).font(font(14.0)).color(t.text_muted)).wrap());
        }
    };
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if cell {
            ui.set_min_height(h);
            text(ui);
            ui.add_space(theme::SP_M);
            ui.horizontal(|ui| buttons(ui, out));
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 260.0).max(200.0));
                    text(ui);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| buttons(ui, out));
            });
        }
    });
}

// ---------------------------------------------------------------- Challenges

fn challenge_card(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, stage: &PathStage, e: &PathEntry, size: egui::Vec2, out: &mut Option<HomeAction>) {
    let s = cx.progress.state(&e.id);
    let soon = s.avail == Availability::ComingSoon;
    let (rect, resp) = ui.allocate_exact_size(size, if soon { Sense::hover() } else { Sense::click() });
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !soon, &e.title));
    let p = ui.painter();
    let stroke = if resp.hovered() && !soon { Stroke::new(1.5, t.line_strong) } else { Stroke::new(1.0, t.line) };
    p.rect(rect, CornerRadius::same(theme::R_LG), t.bg_raised, stroke, StrokeKind::Inside);
    let inner = rect.shrink(14.0);
    // every card here is a challenge: the corner says where on the Path it belongs
    let tag = p.text(pos2(inner.max.x, inner.min.y + 8.0), Align2::RIGHT_CENTER, format!("Stage {}", stage.number), font(12.0), t.text_faint);
    // one line: a long title ("Remember the winner") gets a smaller size rather than running into the dots below
    let room = inner.width() - tag.width() - 8.0;
    let ink = if soon { t.text_muted } else { t.text };
    let size = [16.0, 14.5, 13.0].into_iter().find(|s| p.layout_no_wrap(e.title.clone(), bold(*s), ink).size().x <= room).unwrap_or(13.0);
    let mut job = egui::text::LayoutJob::single_section(e.title.clone(), egui::TextFormat::simple(bold(size), ink));
    job.wrap = egui::text::TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    p.galley(pos2(inner.min.x, inner.min.y + (16.0 - size) / 2.0), p.layout_job(job), t.text);
    let dy = inner.min.y + 32.0;
    crate::examples::paint_difficulty(p, pos2(inner.min.x, dy), e.level.unwrap_or(1), t);
    if let Some(m) = e.minutes {
        p.text(pos2(inner.max.x, dy), Align2::RIGHT_CENTER, format!("{m} min"), font(12.0), t.text_faint);
    }
    if let Some(g) = &e.goal {
        let mut job = egui::text::LayoutJob::single_section(g.clone(), egui::TextFormat::simple(font(13.5), t.text_muted));
        job.wrap = egui::text::TextWrapping { max_width: inner.width(), max_rows: 3, break_anywhere: false, overflow_character: Some('\u{2026}') };
        p.galley(pos2(inner.min.x, inner.min.y + 46.0), p.layout_job(job), t.text_muted);
    }
    let foot = pos2(inner.min.x, inner.max.y - 8.0);
    // the Continue target is marked next, but work on it is still "Started"
    let started = s.mark == Mark::Started || (s.mark == Mark::Next && cx.work.contains(&e.id));
    match (if started { Mark::Started } else { s.mark }, soon) {
        (Mark::Done, _) => {
            icons::paint2(p, pos2(foot.x + 8.0, foot.y), 16.0, Icon::Success, t.success, t.bg_base);
            p.text(pos2(foot.x + 22.0, foot.y), Align2::LEFT_CENTER, "Solved", bold(13.0), t.success);
        }
        (Mark::Started, _) => {
            p.text(foot, Align2::LEFT_CENTER, "Started", font(13.0), t.text_muted);
        }
        _ => {}
    }
    if soon {
        chip_text(p, pos2(inner.max.x, foot.y), "Coming soon", t);
    }
    if !soon {
        p.text(pos2(inner.max.x, foot.y), Align2::RIGHT_CENTER, if s.mark == Mark::Done { "Play again \u{203a}" } else { "Try it \u{203a}" }, bold(13.0), t.text);
    }
    // only a solved challenge is handed in
    if s.mark == Mark::Done && cx.work.contains(&e.id) {
        let g = p.layout_no_wrap("Hand in".to_string(), bold(13.0), t.text);
        let x0 = foot.x + 82.0;
        let r = Rect::from_min_size(pos2(x0, foot.y - 11.0), vec2(g.size().x + 8.0, 22.0));
        let hr = ui.interact(r, ui.scope_id().with(("hand_in", &e.id)), Sense::click()).on_hover_text("Write a file with your circuit and your answers for your teacher.");
        p.galley(pos2(r.min.x + 4.0, foot.y - g.size().y / 2.0), g, t.text);
        p.line_segment([pos2(r.min.x + 4.0, foot.y + 8.0), pos2(r.max.x - 4.0, foot.y + 8.0)], Stroke::new(1.0, t.text));
        if hr.clicked() {
            set(out, HomeAction::HandIn(e.id.clone()));
            return;
        }
    }
    let resp = if soon { resp.on_hover_text("This challenge is still being written.") } else { resp.on_hover_cursor(egui::CursorIcon::PointingHand) };
    if resp.clicked() {
        set(out, HomeAction::OpenEntry(e.id.clone()));
    }
}

fn challenges_tab(ui: &mut Ui, t: &Tokens, cx: &HomeCtx, w: f32, out: &mut Option<HomeAction>) {
    let (solved, total) = cx.progress.challenge_counts(cx.path);
    ui.label(RichText::new(format!("Build puzzles: you get a goal and the parts, the circuit is yours. {solved} of {total} solved.")).font(font(15.0)).color(t.text_muted));
    ui.add_space(theme::SP_L);
    // one grid in Path order (4 columns at 1100 px and up): a stage of three no longer leaves a hole in each row
    let cols = columns(w, 250.0).min(4);
    let cw = col_w(w, cols);
    let all: Vec<(&PathStage, &PathEntry)> = cx.path.stages.iter().flat_map(|s| s.challenges().map(move |e| (s, e))).collect();
    for chunk in all.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (s, e) in chunk {
                challenge_card(ui, t, cx, s, e, vec2(cw, 150.0), out);
            }
        });
        ui.add_space(GAP);
    }
}

// ---------------------------------------------------------------- My networks

fn tile(ui: &mut Ui, t: &Tokens, size: egui::Vec2, title: &str, blurb: &str, glyph: impl FnOnce(&egui::Painter, Rect)) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let p = ui.painter();
    let stroke = if resp.hovered() { Stroke::new(1.5, t.line_strong) } else { Stroke::new(1.0, t.line) };
    p.rect(rect, CornerRadius::same(theme::R_LG), t.bg_raised, stroke, StrokeKind::Inside);
    let inner = rect.shrink(12.0);
    glyph(p, Rect::from_min_size(inner.min, vec2(inner.width(), 34.0)));
    let tg = p.layout(title.to_string(), bold(14.0), t.text, inner.width());
    let th = tg.size().y;
    p.galley(pos2(inner.min.x, inner.min.y + 42.0), tg, t.text);
    let mut job = egui::text::LayoutJob::single_section(blurb.to_string(), egui::TextFormat::simple(font(13.0), t.text_muted));
    job.wrap = egui::text::TextWrapping { max_width: inner.width(), max_rows: 3, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.galley(pos2(inner.min.x, inner.min.y + 44.0 + th), p.layout_job(job), t.text_muted);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn network_card(ui: &mut Ui, t: &Tokens, st: &HomeState, cx: &HomeCtx, n: &MyNetwork, size: egui::Vec2, out: &mut Option<HomeAction>) {
    let renaming = st.renaming.as_ref().filter(|(p, _)| *p == n.path).map(|(_, s)| s.clone());
    let (rect, resp) = ui.allocate_exact_size(size, if renaming.is_some() { Sense::hover() } else { Sense::click() });
    let on_bench = cx.bench_network == Some(n.path.as_path());
    let p = ui.painter().clone();
    let stroke = if resp.hovered() { Stroke::new(1.5, t.line_strong) } else { Stroke::new(1.0, t.line) };
    p.rect(rect, CornerRadius::same(theme::R_LG), t.bg_raised, stroke, StrokeKind::Inside);
    let inner = rect.shrink(14.0);
    neuron_glyph(&p, Rect::from_min_size(inner.min, vec2(30.0, 30.0)), t, 0.4, false);
    let when = age_text(n.modified, std::time::SystemTime::now());
    let sub = if on_bench { format!("On the bench \u{b7} {when}") } else { when };
    match renaming {
        Some(mut text) => {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(inner.min.x + 38.0, inner.min.y), inner.max)));
            let r = child.add(egui::TextEdit::singleline(&mut text).desired_width(inner.width() - 40.0));
            r.request_focus();
            if r.lost_focus() {
                if child.input(|i| i.key_pressed(egui::Key::Escape)) {
                    set(out, HomeAction::CancelRename);
                } else {
                    set(out, HomeAction::Rename(n.path.clone(), text.clone()));
                }
            } else if r.changed() {
                set(out, HomeAction::StartRename(n.path.clone(), text));
            }
        }
        None => {
            let mut job = egui::text::LayoutJob::single_section(n.title.clone(), egui::TextFormat::simple(bold(15.0), t.text));
            job.wrap = egui::text::TextWrapping { max_width: inner.width() - 40.0, max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };
            p.galley(pos2(inner.min.x + 40.0, inner.min.y + 2.0), p.layout_job(job), t.text);
        }
    }
    p.text(pos2(inner.min.x, inner.max.y), Align2::LEFT_BOTTOM, sub, font(12.0), t.text_muted);
    let resp = resp.on_hover_text("Click to open. Right-click to rename or delete.");
    resp.context_menu(|ui| {
        if ui.button("Rename\u{2026}").clicked() {
            set(out, HomeAction::StartRename(n.path.clone(), n.title.clone()));
            ui.close();
        }
        if ui.button("Delete").clicked() {
            set(out, HomeAction::DeleteNetwork(n.path.clone()));
            ui.close();
        }
    });
    if resp.clicked() {
        set(out, HomeAction::OpenNetwork(n.path.clone()));
    }
}

fn networks_tab(ui: &mut Ui, t: &Tokens, st: &HomeState, cx: &HomeCtx, w: f32, out: &mut Option<HomeAction>) {
    ui.label(RichText::new("Start something new").font(bold(16.0)).color(t.text));
    ui.label(RichText::new("Pick a starting point. Everything you build is kept here by itself: no saving needed.").color(t.text_muted));
    ui.add_space(theme::SP_M);
    let cols = columns(w, 190.0).min(4);
    let tw = col_w(w, cols);
    let mut items: Vec<(Option<usize>, &str, &str)> = vec![(None, "Empty bench", "Start from nothing and add parts yourself.")];
    items.extend(TEMPLATES.iter().enumerate().map(|(i, tp)| (Some(i), tp.title, tp.blurb)));
    for chunk in items.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (i, title, blurb) in chunk {
                let r = tile(ui, t, vec2(tw, 136.0), title, blurb, |p, r| match i {
                    None => {
                        let c = pos2(r.min.x + 16.0, r.center().y);
                        p.circle_stroke(c, 14.0, Stroke::new(1.5, t.text_muted));
                        p.line_segment([c - vec2(6.0, 0.0), c + vec2(6.0, 0.0)], Stroke::new(2.0, t.text_muted));
                        p.line_segment([c - vec2(0.0, 6.0), c + vec2(0.0, 6.0)], Stroke::new(2.0, t.text_muted));
                    }
                    Some(k) => template_glyph(p, r, t, *k),
                });
                if r.clicked() {
                    set(out, HomeAction::NewNetwork(*i));
                }
            }
        });
        ui.add_space(GAP);
    }
    ui.add_space(theme::SP_L);
    ui.label(RichText::new("Your networks").font(bold(16.0)).color(t.text));
    ui.add_space(theme::SP_M);
    if !cx.can_keep_networks {
        ui.label(RichText::new("This computer has no folder for your networks, so they cannot be kept.").color(t.text_muted));
        return;
    }
    if cx.networks.is_empty() {
        ui.label(RichText::new("Nothing here yet. Start one above, or press Remix at the end of a lesson.").color(t.text_muted));
        return;
    }
    let mut nets: Vec<&MyNetwork> = cx.networks.iter().collect();
    nets.sort_by_key(|n| cx.bench_network != Some(n.path.as_path()));
    let cols = columns(w, 250.0).min(4);
    let cw = col_w(w, cols);
    for chunk in nets.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for n in chunk {
                network_card(ui, t, st, cx, n, vec2(cw, 96.0), out);
            }
        });
        ui.add_space(GAP);
    }
}

// ---------------------------------------------------------------- Explore, Textbook

/// Topic chips shown before "More topics".
const TOPICS_SHOWN: usize = 8;

/// A topic chip; the selected one is neutral (text colour on the hover fill, 1 px text border), never the accent.
fn topic_chip(ui: &mut Ui, t: &Tokens, label: &str, on: bool) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), font(13.0), if on { t.text } else { t.text_muted });
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 20.0, 26.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
    let (fill, stroke) = match (on, resp.hovered()) {
        (true, _) => (t.bg_hover, Stroke::new(1.0, t.text)),
        (false, true) => (t.bg_hover, Stroke::new(1.0, t.line)),
        (false, false) => (Color32::TRANSPARENT, Stroke::new(1.0, t.line)),
    };
    ui.painter().rect(r, CornerRadius::same(13), fill, stroke, StrokeKind::Inside);
    ui.painter().galley(pos2(r.min.x + 10.0, r.center().y - g.size().y / 2.0), g, t.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Search, then the eight biggest topics (the rest behind "More topics").
fn explore_filters(ui: &mut Ui, t: &Tokens, st: &HomeState, cx: &HomeCtx, out: &mut Option<HomeAction>) {
    let mut f = st.explore.clone();
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut f.text).hint_text("Search examples").desired_width(340.0));
        if !f.text.is_empty() && widgets::button_small(ui, Kind::Ghost, None, "Clear", true).clicked() {
            f.text.clear();
        }
    });
    ui.add_space(theme::SP_S);
    let tags = crate::examples::tags_by_use(cx.examples);
    let shown = if st.more_topics { tags.len() } else { TOPICS_SHOWN.min(tags.len()) };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        if topic_chip(ui, t, "All topics", f.tag.is_none()).clicked() {
            f.tag = None;
        }
        for (tag, _) in &tags[..shown] {
            let on = f.tag.as_deref() == Some(tag.as_str());
            if topic_chip(ui, t, &crate::examples::tag_label(tag), on).clicked() {
                f.tag = if on { None } else { Some(tag.clone()) };
            }
        }
        if tags.len() > TOPICS_SHOWN {
            let label = if st.more_topics { "Fewer topics".to_string() } else { format!("More topics ({})", tags.len() - TOPICS_SHOWN) };
            if link(ui, t, &label).clicked() {
                set(out, HomeAction::MoreTopics(!st.more_topics));
            }
        }
    });
    if f != st.explore {
        set(out, HomeAction::Explore(f));
    }
}

/// The Explore lists: examples written for the path ("Start here", easiest first), then, while only the built-in
/// engine runs, the path examples whose parts it can't run, then the textbook's figures.
pub struct ExploreSections {
    pub start: Vec<usize>,
    pub needs_full: Vec<usize>,
    pub book: Vec<usize>,
}

pub fn explore_sections(examples: &[crate::examples::ExampleEntry], f: &crate::examples::GalleryFilter, full_engine: bool) -> ExploreSections {
    let (mut path, book): (Vec<usize>, Vec<usize>) = (0..examples.len()).filter(|i| crate::examples::matches(&examples[*i], f)).partition(|i| !examples[*i].slug.starts_with("book_"));
    path.sort_by_key(|i| (examples[*i].meta.difficulty, examples[*i].meta.title.clone()));
    let (start, needs_full) = path.into_iter().partition(|i| full_engine || crate::examples::runs_on_ref(&examples[*i]));
    ExploreSections { start, needs_full, book }
}

fn explore_tab(ui: &mut Ui, t: &Tokens, st: &HomeState, cx: &HomeCtx, w: f32, out: &mut Option<HomeAction>) {
    use crate::examples::{card_grid, CARD_GAP, CARD_W};
    ui.label(RichText::new("Finished networks to run, poke and take apart. Open one and press Run.").font(font(15.0)).color(t.text_muted));
    ui.add_space(theme::SP_M);
    explore_filters(ui, t, st, cx, out);
    ui.add_space(theme::SP_L);
    let s = explore_sections(cx.examples, &st.explore, cx.full_engine);
    if s.start.is_empty() && s.needs_full.is_empty() && s.book.is_empty() {
        ui.label(RichText::new("No example matches. Try another word or pick All topics.").color(t.text_muted));
        return;
    }
    let cols = crate::examples::columns_for(w + 2.0);
    let grid_w = cols as f32 * (CARD_W + CARD_GAP) - CARD_GAP;
    let sections = [
        ("Start here", "Small networks made for this app. Each one shows one idea.", &s.start, Some(Kind::Secondary)),
        ("Needs the full engine", "These use parts the built-in engine can't run. They open once the full engine is running.", &s.needs_full, None),
        ("From the textbook", "The book's figures, rebuilt. More numbers, more to read.", &s.book, Some(Kind::Secondary)),
    ];
    for (title, sub, list, open) in sections {
        if list.is_empty() {
            continue;
        }
        ui.label(RichText::new(title).font(bold(16.0)).color(t.text));
        ui.label(RichText::new(sub).font(font(13.0)).color(t.text_muted));
        ui.add_space(theme::SP_S);
        if let Some(i) = card_grid(ui, t, cx.examples, list, grid_w, open) {
            set(out, HomeAction::OpenExample(i));
        }
        ui.add_space(theme::SP_XL);
    }
}

fn textbook_tab(ui: &mut Ui, t: &Tokens, cx: &mut HomeCtx, w: f32, out: &mut Option<HomeAction>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("The full course that follows the textbook").font(font(15.0)).color(t.text_muted));
        ui.label(RichText::new("Brain Simulation").font(font(15.0)).italics().color(t.text_muted));
        ui.label(RichText::new("(A. S. Maida). You do not need the book. Optional: the Path covers the main ideas without it.").font(font(15.0)).color(t.text_muted));
    });
    if cx.reading > 0 {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{} lessons need the full engine: they open as reading.", cx.reading)).font(font(13.0)).color(t.text_muted));
            if link(ui, t, "How to add it \u{203a}").clicked() {
                set(out, HomeAction::StudentGuide);
            }
        });
    }
    ui.add_space(theme::SP_M);
    let h = (ui.ctx().content_rect().height() - 140.0).max(420.0);
    let acts = ui
        .allocate_ui_with_layout(vec2(w, h), Layout::top_down(Align::Min), |ui| {
            ui.set_width(w);
            ui.set_height(h);
            (cx.textbook)(ui)
        })
        .inner;
    if !acts.is_empty() {
        set(out, HomeAction::Tutorial(acts));
    }
}

// ---------------------------------------------------------------- pictures

/// A neuron drawn as a cell: dendrites, a body filled to `fill` (0..1), the firing ring and an axon.
pub fn neuron_glyph(p: &egui::Painter, r: Rect, t: &Tokens, fill: f32, flash: bool) {
    let s = r.height().min(r.width() * 0.75);
    let body_r = s * 0.28;
    let c = pos2(r.min.x + s * 0.55, r.center().y);
    let line = Stroke::new((s * 0.05).max(1.0), t.kind_neuron);
    for k in [-1.0f32, 0.0, 1.0] {
        p.line_segment([c, c + vec2(-s * 0.55, k * s * 0.32)], line);
    }
    p.line_segment([c, pos2(r.max.x - 2.0, c.y)], line);
    p.circle_filled(c, body_r, t.bg_sunken);
    let level = fill.clamp(0.0, 1.0);
    if level > 0.0 {
        // the body fills from the bottom like a bucket
        let top = c.y + body_r - 2.0 * body_r * level;
        let pts: Vec<egui::Pos2> = (0..=32).map(|k| c + body_r * egui::Vec2::angled(k as f32 * std::f32::consts::TAU / 32.0)).filter(|q| q.y >= top).collect();
        if pts.len() > 2 {
            p.add(egui::Shape::convex_polygon(pts, theme::alpha(t.kind_neuron, 200), Stroke::NONE));
        }
    }
    p.circle_stroke(c, body_r, Stroke::new((s * 0.05).max(1.0), if flash { Color32::WHITE } else { t.kind_neuron }));
    if flash {
        p.circle_filled(c, body_r * 0.9, Color32::WHITE);
    }
}

/// The hero's live mini canvas: one neuron filling, firing and resetting on a loop, a spike running down its axon.
fn hero_neuron(p: &egui::Painter, r: Rect, t: &Tokens, now_s: f64, still: bool) {
    p.rect_filled(r, CornerRadius::same(theme::R_LG), t.bg_sunken);
    let period = 1.4;
    let ph = if still { 0.7 } else { (now_s % period) / period } as f32;
    let charge = (ph / 0.78).min(1.0);
    let fill = 1.0 - (1.0 - charge).powf(1.6);
    let flash = (0.78..0.86).contains(&ph);
    let cell = Rect::from_min_max(r.min + vec2(18.0, 18.0), r.max - vec2(18.0, 40.0));
    neuron_glyph(p, cell, t, if ph >= 0.78 { 0.0 } else { fill }, flash);
    if ph >= 0.78 {
        let s = cell.height().min(cell.width() * 0.75);
        let x0 = cell.min.x + s * 0.55 + s * 0.28;
        let x = x0 + (cell.max.x - 2.0 - x0) * ((ph - 0.78) / 0.22);
        p.circle_filled(pos2(x, cell.center().y), 4.0, Color32::WHITE);
    }
    // a tiny voltage trace underneath: climb, spike, reset
    let tr = Rect::from_min_max(pos2(r.min.x + 14.0, r.max.y - 34.0), pos2(r.max.x - 14.0, r.max.y - 10.0));
    let mut pts = Vec::new();
    for k in 0..=120 {
        let u = k as f32 / 120.0;
        let local = ((u * 2.0 + if still { 0.0 } else { ph }) % 1.0) / 0.78;
        let y = if local >= 1.0 { if local < 1.03 { -0.2 } else { 1.0 } } else { 1.0 - (1.0 - (1.0 - local).powf(1.6)) * 0.8 };
        pts.push(pos2(tr.min.x + u * tr.width(), tr.min.y + y * tr.height()));
    }
    p.add(egui::Shape::line(pts, Stroke::new(1.5, t.kind_neuron)));
    let fy = tr.min.y + 0.2 * tr.height();
    p.add(egui::Shape::dashed_line(&[pos2(tr.min.x, fy), pos2(tr.max.x, fy)], Stroke::new(1.0, t.text_faint), 4.0, 4.0));
}

/// A small picture per template (parts in their canvas colours).
fn template_glyph(p: &egui::Painter, r: Rect, t: &Tokens, k: usize) {
    let dot = |c: egui::Pos2, col: Color32| p.circle_filled(c, 6.0, col);
    let arrow = |a: egui::Pos2, b: egui::Pos2, col: Color32| p.line_segment([a, b], Stroke::new(1.5, col));
    let y = r.center().y;
    let x = r.min.x + 8.0;
    let (n, inp, inh) = (t.kind_neuron, t.kind_input, t.kind_synapse);
    match k {
        0 => {
            neuron_glyph(p, Rect::from_min_size(pos2(x - 4.0, r.min.y), vec2(46.0, 34.0)), t, 0.6, false);
        }
        1 => {
            for i in 0..6 {
                p.circle_filled(pos2(x + i as f32 * 7.0, r.min.y + 4.0 + (i % 3) as f32 * 9.0), 2.0, inp);
            }
            dot(pos2(x + 56.0, y), n);
        }
        2 => {
            dot(pos2(x, y - 9.0), inp);
            dot(pos2(x, y + 9.0), inp);
            arrow(pos2(x + 6.0, y - 8.0), pos2(x + 30.0, y - 1.0), n);
            arrow(pos2(x + 6.0, y + 8.0), pos2(x + 30.0, y + 1.0), n);
            dot(pos2(x + 36.0, y), n);
        }
        3 => {
            for i in 0..4 {
                dot(pos2(x + i as f32 * 20.0, y), n);
                if i < 3 {
                    arrow(pos2(x + i as f32 * 20.0 + 6.0, y), pos2(x + i as f32 * 20.0 + 14.0, y), n);
                }
            }
        }
        4 => {
            for i in 0..3 {
                dot(pos2(x + i as f32 * 18.0, y - 8.0), n);
            }
            dot(pos2(x + 18.0, y + 10.0), inh);
        }
        _ => {
            for i in 0..8 {
                p.circle_filled(pos2(x + (i % 4) as f32 * 9.0, y - 6.0 + (i / 4) as f32 * 10.0), 3.0, n);
            }
            for i in 0..2 {
                p.circle_filled(pos2(x + 46.0, y - 6.0 + i as f32 * 10.0), 3.0, inh);
            }
        }
    }
}
