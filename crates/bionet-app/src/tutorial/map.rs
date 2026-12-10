//! Course map panel (tutorial §10.2): units and lessons with status, pages and availability; book map; unit page;
//! search; glossary and notes views; the narrow icon rail. Never locks a lesson (T-D5, game G-D3).
use super::avail::Availability;
use super::coverage::{self, SectionState};
use super::data::{full_id, ManifestLesson, UnitEntry};
use super::{glossary, notes, MapView, TutAction, TutorialState};
use crate::storage::Progress;
use crate::theme;
use crate::widgets::{self, Kind, Status};
use egui::{pos2, vec2, Rect, RichText, Sense, Stroke, Ui};
use std::collections::BTreeSet;

pub struct MapCtx<'a> {
    pub progress: &'a Progress,
    /// The extra labs with their unit and progress (backlog 3); see `lab_rows`.
    pub labs: &'a [LabRow],
    pub engine_name: Option<&'a str>,
    /// Short id of the running tutorial lesson.
    pub running: Option<String>,
    pub lesson_active: bool,
    pub now_s: f64,
    pub reduce_motion: bool,
    /// Drawn on Home's Textbook tab: Home says what the course is and whether lessons open as reading.
    pub home: bool,
}

/// One extra lab as the course map shows it (backlog 3: one progress picture for course lessons and extra labs).
#[derive(Clone, Debug, PartialEq)]
pub struct LabRow {
    /// Index in `app.lessons` (for `TutAction::StartExtraLab`).
    pub entry: usize,
    pub title: String,
    pub unit: u32,
    /// Course number of the lesson it goes with, "2.12".
    pub course_no: String,
    pub done: bool,
    pub started: bool,
}

/// Hover text of the extra-lab counts.
pub const EXTRA_LABS_TIP: &str = "Extra labs are hands-on labs that go with the course. They keep their own progress, so they do not change the course numbers.";

/// The extra labs among `lessons` (the built-in entries of `app.lessons`) with unit and progress, from the same
/// progress file as the course. Labs with a file error or without a course lesson are left out.
pub fn lab_rows(lessons: &[crate::lesson::LessonEntry], progress: &Progress) -> Vec<LabRow> {
    lessons
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let l = e.lesson.as_ref().ok()?;
            let course = crate::lesson::text::extra_lab_course(&l.id)?;
            let p = progress.lessons.get(&l.id);
            Some(LabRow {
                entry: i,
                title: l.title.clone(),
                unit: crate::lesson::text::course_unit(course)?,
                course_no: crate::lesson::text::course_number(course)?,
                done: p.is_some_and(|p| p.completed),
                started: p.is_some_and(|p| p.steps_done > 0),
            })
        })
        .collect()
}

/// (done, all) extra labs of one unit, or of all units with `None`.
pub fn lab_counts(labs: &[LabRow], unit: Option<u32>) -> (usize, usize) {
    let v: Vec<&LabRow> = labs.iter().filter(|r| unit.is_none_or(|u| r.unit == u)).collect();
    (v.iter().filter(|r| r.done).count(), v.len())
}

/// The extra labs of one unit in the Progress view: mark, title, the course lesson it goes with, and a button that
/// starts it.
fn extra_labs_section(ui: &mut Ui, cx: &MapCtx, unit: u32, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    widgets::section(ui, "EXTRA LABS");
    let mut rows: Vec<&LabRow> = cx.labs.iter().filter(|r| r.unit == unit).collect();
    if rows.is_empty() {
        ui.label(theme::muted("No extra labs for this unit.", &t));
        return;
    }
    rows.sort_by_key(|r| (r.course_no.split('.').nth(1).and_then(|k| k.parse::<u32>().ok()).unwrap_or(0), r.entry));
    ui.add(egui::Label::new(theme::muted("Hands-on labs that go with this unit. They keep their own progress, so they do not change the course numbers above.", &t)).wrap());
    for r in rows {
        ui.horizontal(|ui| {
            status_mark(ui, r.done, false, r.started);
            ui.add(egui::Label::new(RichText::new(&r.title).size(13.0)).wrap());
        });
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            ui.label(theme::muted(format!("goes with lesson {}", r.course_no), &t));
            let label = if r.done { "Play again" } else { "Open" };
            if widgets::button_small(ui, Kind::Ghost, None, label, !cx.lesson_active).clicked() {
                out.push(TutAction::StartExtraLab(r.entry));
            }
        });
    }
}

/// Gradient progress bar (ui-polish §11.2 style), exact width.
pub fn progress_bar(ui: &mut Ui, w: f32, frac: f32) {
    let t = theme::tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(w.max(20.0), 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, t.bg_active);
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.0 {
        return;
    }
    let fw = rect.width() * f;
    let mut mesh = egui::epaint::Mesh::default();
    let at = |x: f32| {
        let u = (x / rect.width()).clamp(0.0, 1.0);
        if u < 0.5 {
            theme::mix(t.tab_lesson, t.warning, u * 2.0)
        } else {
            theme::mix(t.warning, t.success, (u - 0.5) * 2.0)
        }
    };
    let mut xs = vec![0.0, fw];
    if fw > rect.width() * 0.5 {
        xs.insert(1, rect.width() * 0.5);
    }
    for x in &xs {
        mesh.colored_vertex(pos2(rect.min.x + x, rect.min.y), at(*x));
        mesh.colored_vertex(pos2(rect.min.x + x, rect.max.y), at(*x));
    }
    for k in 0..xs.len() as u32 - 1 {
        let b = k * 2;
        mesh.add_triangle(b, b + 1, b + 2);
        mesh.add_triangle(b + 1, b + 3, b + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn lesson_done(p: &Progress, id: &str) -> bool {
    p.lessons.get(&full_id(id)).is_some_and(|x| x.completed)
}

fn unit_counts(u: &UnitEntry, p: &Progress) -> (usize, usize) {
    (u.lessons.iter().filter(|l| lesson_done(p, &l.id)).count(), u.lessons.len())
}

/// Lessons that open in reading mode with the engine running now, and all lessons (usability C7).
pub fn reading_mode_counts(st: &TutorialState, engine: Option<&str>) -> (usize, usize) {
    let ids: Vec<String> = st.data.manifest.lessons().map(|(_, l)| l.id.clone()).collect();
    (ids.iter().filter(|id| st.availability(id, engine) == Availability::NeedsJulia).count(), ids.len())
}

/// Course number of a lesson as the map shows it: "1.3".
fn course_no(l: &ManifestLesson) -> String {
    format!("{}.{}", l.id.get(1..3).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0), l.number())
}

/// Status mark of a lesson row: done (Pass), current (accent ring), not started (faint ring).
fn status_mark(ui: &mut Ui, done: bool, current: bool, started: bool) {
    let t = theme::tokens(ui.ctx());
    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    let p = ui.painter();
    if done {
        crate::icons::paint2(p, r.center(), 15.0, crate::icons::Icon::Success, t.success, t.bg_base);
    } else if current {
        p.circle_stroke(r.center(), 6.0, Stroke::new(2.4, t.accent));
        p.circle_filled(r.center(), 2.4, t.accent);
    } else if started {
        p.circle_stroke(r.center(), 6.0, Stroke::new(1.6, t.accent));
    } else {
        p.circle_stroke(r.center(), 6.0, Stroke::new(1.4, t.text_faint));
    }
}

fn lesson_row(ui: &mut Ui, st: &TutorialState, cx: &MapCtx, l: &ManifestLesson, done_set: &BTreeSet<String>, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let done = done_set.contains(&l.id);
    let current = cx.running.as_deref() == Some(l.id.as_str()) || (cx.running.is_none() && st.reader_lesson.as_deref() == Some(l.id.as_str()) && st.active);
    let started = st.store.lesson(&l.id).is_some_and(|r| r.state != super::progress::LessonState::NotStarted);
    let avail = st.availability(&l.id, cx.engine_name);
    let prereq: Vec<String> = super::avail::prerequisites(st.data.meta(&l.id)).into_iter().filter(|p| !done_set.contains(p)).collect();
    let muted = !prereq.is_empty() && !done;
    let decor = st.decor.as_ref().and_then(|d| d.row(&l.id));
    let row_w = ui.available_width();
    // two lines (P2-21): the title gets the full width (wrapping to two lines at most), the page refs, badge and
    // stars sit on their own line below, so a long title never runs into the page numbers
    let resp = ui
        .horizontal_top(|ui| {
            ui.set_width(row_w);
            status_mark(ui, done, current, started);
            let col = if muted || avail == Availability::ComingSoon { t.text_muted } else { t.text };
            ui.add(egui::Label::new(RichText::new(format!("{} ", course_no(l))).size(12.0).color(t.text_faint)).selectable(false));
            let col_w = ui.available_width().max(60.0);
            ui.vertical(|ui| {
                ui.set_width(col_w);
                ui.spacing_mut().item_spacing.y = 2.0;
                let mut job = egui::text::LayoutJob::single_section(l.title.clone(), egui::TextFormat::simple(egui::FontId::proportional(13.5), col));
                job.wrap = egui::text::TextWrapping { max_width: col_w, max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };
                let g = ui.painter().layout_job(job);
                ui.add(egui::Label::new(g).selectable(false));
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // no stars (redesign D3)
                    if let Some(c) = decor.and_then(|d| d.chip.as_ref()) {
                        widgets::tag_chip(ui, c);
                    }
                    if let Some(b) = avail.badge() {
                        let (fg, bg) = if avail == Availability::NeedsJulia { (t.info, t.info_soft) } else { (t.text_muted, t.bg_sunken) };
                        widgets::chip(ui, None, b, fg, bg);
                    }
                });
            });
        })
        .response
        .interact(Sense::click());
    let resp = if resp.hovered() {
        ui.painter().rect_filled(resp.rect.expand(2.0), 4.0, theme::alpha(t.bg_hover, 120));
        resp
    } else {
        resp
    };
    let mut tip = format!("{}\nTextbook section {} (optional reading)", l.title, l.book_ref);
    if muted {
        let titles: Vec<String> = prereq.iter().map(|p| st.data.manifest.lesson(p).map_or(p.clone(), |(_, x)| x.title.clone())).collect();
        tip = format!("{tip}\nWe suggest finishing {} first.", titles.join(", "));
    }
    match avail {
        Availability::ComingSoon => tip.push_str("\nComing in a later update. You can read about it now."),
        Availability::NeedsJulia => tip.push_str("\nReading mode here: the experiments need BioNet's full engine."),
        Availability::Available => {}
    }
    let resp = resp.on_hover_text(tip);
    if resp.clicked() {
        out.push(TutAction::OpenLesson { id: l.id.clone(), step: None, from_map: true });
    }
    resp.widget_info(|| {
        let state = if done { "done" } else if current { "current" } else { "not started" };
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Lesson {} {}, {state}", course_no(l), l.title))
    });
    if let Some(boss) = decor.and_then(|d| d.boss_after.clone()) {
        let id = decor.and_then(|d| d.boss_id.clone()).unwrap_or_else(|| boss.clone());
        ui.horizontal(|ui| {
            ui.add_space(20.0);
            if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Star), &boss, true).clicked() {
                out.push(TutAction::OpenGameLevel(id));
            }
        });
    }
}

fn unit_header(ui: &mut Ui, cx: &MapCtx, u: &UnitEntry, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let (d, n) = unit_counts(u, cx.progress);
    widgets::card(ui, |ui| {
        let over = if u.unit == 0 { "UNIT 0 \u{00B7} WELCOME".to_string() } else { format!("UNIT {}", u.unit) };
        ui.label(theme::overline(&over, &t)).on_hover_text(format!("Optional textbook reading: {}, pp. {}\u{2013}{}", u.chapter_title, u.pages[0], u.pages[1]));
        ui.add(egui::Label::new(RichText::new(&u.title).size(15.0).family(theme::bold())).wrap());
        // one name per lesson: no game world names or stars here (redesign D3, acceptance test 11)
        ui.horizontal(|ui| {
            ui.label(theme::muted(format!("Book chapter: {}", u.chapter_title), &t));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.label(theme::muted(format!("{d}/{n}"), &t)).on_hover_text("Course lessons done in this unit. Extra labs are counted on their own."));
        });
        let w = ui.available_width();
        progress_bar(ui, w, if n == 0 { 0.0 } else { d as f32 / n as f32 });
        // backlog 3: a finished extra lab shows up next to the course count (no extra line on a fresh profile)
        let (ld, ln) = lab_counts(cx.labs, Some(u.unit));
        if ld > 0 {
            ui.label(theme::muted(format!("Extra labs: {ld} of {ln} done"), &t)).on_hover_text(EXTRA_LABS_TIP);
        }
    });
    ui.horizontal(|ui| {
        if widgets::button_small(ui, Kind::Ghost, None, "Unit page", true).clicked() {
            out.push(TutAction::View(MapView::Unit(u.unit)));
        }
        if widgets::button_small(ui, Kind::Ghost, None, "Progress", true).clicked() {
            out.push(TutAction::SelectUnit(u.unit));
            out.push(TutAction::View(MapView::BookMap));
        }
    });
}

/// Horizontal strip of the chapter's pages with section segments coloured by completion. Click opens a lesson.
pub fn book_strip(ui: &mut Ui, st: &TutorialState, cx: &MapCtx, u: &UnitEntry, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let done = st.done_set(cx.progress);
    let rows = coverage::unit_sections(&st.data.coverage, &st.data.manifest, u.unit, &done);
    let w = ui.available_width().max(100.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 54.0), Sense::click());
    let p = ui.painter_at(rect);
    let (a, b) = (u.pages[0] as f32, (u.pages[1] + 1) as f32);
    let x_of = |pg: f32| rect.left() + (pg - a) / (b - a).max(1.0) * rect.width();
    let band = Rect::from_min_max(pos2(rect.left(), rect.top() + 6.0), pos2(rect.right(), rect.top() + 34.0));
    p.rect_filled(band, 4.0, t.bg_sunken);
    let mut hovered = None;
    // rows overlap (subsections inside sections): draw longer rows first, shorter on top in half height lanes
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|i, j| (rows[*j].pages[1] - rows[*j].pages[0]).cmp(&(rows[*i].pages[1] - rows[*i].pages[0])));
    for (lane, &i) in order.iter().enumerate() {
        let r = &rows[i];
        let x0 = x_of(r.pages[0] as f32);
        let x1 = x_of(r.pages[1] as f32 + 1.0).max(x0 + 2.0);
        let half = lane % 2;
        let seg = Rect::from_min_max(pos2(x0 + 0.5, band.top() + 2.0 + half as f32 * 13.0), pos2(x1 - 0.5, band.top() + 13.0 + half as f32 * 13.0));
        let col = match r.state {
            SectionState::Done => t.success,
            SectionState::Partial => t.accent_soft,
            SectionState::NotStarted => t.bg_active,
        };
        p.rect_filled(seg, 2.0, col);
        if r.reading_card {
            p.line_segment([seg.left_bottom(), seg.right_top()], Stroke::new(1.0, t.text_faint));
        }
        if resp.hover_pos().is_some_and(|q| seg.contains(q)) {
            hovered = Some(i);
            p.rect_stroke(seg, 2.0, Stroke::new(1.5, t.accent), egui::StrokeKind::Outside);
        }
    }
    let font = egui::FontId::proportional(10.5);
    let step = if b - a > 60.0 { 10 } else { 5 };
    let mut pg = (u.pages[0] / step + 1) * step;
    while pg <= u.pages[1] {
        let x = x_of(pg as f32);
        p.line_segment([pos2(x, band.bottom()), pos2(x, band.bottom() + 4.0)], Stroke::new(1.0, t.text_faint));
        p.text(pos2(x, band.bottom() + 5.0), egui::Align2::CENTER_TOP, pg.to_string(), font.clone(), t.text_muted);
        pg += step;
    }
    if let Some(i) = hovered {
        let r = &rows[i];
        let state = match r.state {
            SectionState::Done => "done",
            SectionState::Partial => "started",
            SectionState::NotStarted => "not started",
        };
        let tip = format!("Textbook section {}, pp. {}\u{2013}{} ({state}{})", r.key, r.pages[0], r.pages[1], if r.reading_card { ", reading card" } else { "" });
        let resp = resp.on_hover_text(tip);
        if resp.clicked() {
            if let Some(l) = r.lessons.first() {
                out.push(TutAction::OpenLesson { id: l.clone(), step: None, from_map: true });
            }
        }
    }
    let (dn, n) = coverage::unit_coverage(&st.data.coverage, &st.data.manifest, u.unit, &done);
    ui.label(theme::muted("Axis: textbook pages, for readers of the textbook.", &t));
    ui.label(theme::muted(format!("Unit {}: {dn} of {n} topics done", u.unit), &t));
}

fn search_results(ui: &mut Ui, st: &TutorialState, q: &str, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let ql = q.to_lowercase();
    let lessons: Vec<&ManifestLesson> = st.data.manifest.lessons().map(|(_, l)| l).filter(|l| l.title.to_lowercase().contains(&ql) || l.id.contains(&ql) || l.sections.iter().any(|s| s.starts_with(&ql))).collect();
    let sections: Vec<&super::data::SectionRow> = st.data.coverage.sections.iter().filter(|r| r.key.to_lowercase().contains(&ql)).take(12).collect();
    let terms: Vec<&super::data::GlossaryEntry> = st.data.glossary.terms.iter().filter(|g| g.term.to_lowercase().contains(&ql) || g.aliases.iter().any(|a| a.to_lowercase().contains(&ql))).take(12).collect();
    if lessons.is_empty() && sections.is_empty() && terms.is_empty() {
        ui.label(theme::muted("Nothing found. Try another word.", &t));
    }
    if !lessons.is_empty() {
        widgets::section(ui, "LESSONS");
        for l in lessons {
            if ui.add(egui::Button::new(RichText::new(format!("{}  {}", course_no(l), l.title)).size(13.0)).frame(false)).clicked() {
                out.push(TutAction::OpenLesson { id: l.id.clone(), step: None, from_map: true });
            }
        }
    }
    if !sections.is_empty() {
        widgets::section(ui, "TEXTBOOK SECTIONS");
        for r in sections {
            if ui.add(egui::Button::new(RichText::new(format!("{}  pp. {}\u{2013}{}", r.key, r.pages[0], r.pages[1])).size(13.0)).frame(false)).clicked() {
                if let Some(tg) = r.targets.first() {
                    out.push(TutAction::OpenLesson { id: super::data::short_id(&tg.lesson).to_string(), step: None, from_map: true });
                }
            }
        }
    }
    if !terms.is_empty() {
        widgets::section(ui, "GLOSSARY");
        for g in terms {
            if ui.add(egui::Button::new(RichText::new(&g.term).size(13.0)).frame(false)).clicked() {
                out.push(TutAction::Glossary(g.term.clone()));
            }
        }
    }
}

fn unit_page(ui: &mut Ui, st: &mut TutorialState, cx: &MapCtx, n: u32, out: &mut Vec<TutAction>) {
    let t = theme::tokens(ui.ctx());
    let Some(u) = st.data.manifest.unit(n).cloned() else { return };
    if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::ChevronLeft), "All units", true).clicked() {
        out.push(TutAction::View(MapView::Lessons));
    }
    ui.label(theme::overline(&format!("UNIT {}", u.unit), &t));
    ui.add(egui::Label::new(RichText::new(&u.title).size(17.0).family(theme::bold())).wrap());
    ui.label(theme::muted(format!("Optional textbook reading: {}, pp. {}\u{2013}{}", u.chapter_title, u.pages[0], u.pages[1]), &t));
    if let Some(f) = st.data.unit_file(&u).cloned() {
        ui.add(egui::Label::new(&f.summary).wrap());
        if !f.goals.is_empty() {
            widgets::section(ui, "GOALS");
            for g in &f.goals {
                ui.add(egui::Label::new(format!("\u{2022} {g}")).wrap());
            }
        }
        if !f.recap.is_empty() {
            widgets::section(ui, "RECAP");
            for g in &f.recap {
                ui.add(egui::Label::new(format!("\u{2022} {g}")).wrap());
            }
        }
    }
    widgets::section(ui, "PROGRESS");
    book_strip(ui, st, cx, &u, out);
    widgets::section(ui, "PRACTICE QUIZ");
    let mut any = false;
    for l in &u.lessons {
        let Some(lesson) = st.gated.get(&l.id).and_then(|g| g.lesson.as_ref()) else { continue };
        for (k, q) in lesson.quiz.iter().enumerate() {
            any = true;
            egui::CollapsingHeader::new(RichText::new(&q.question).size(13.0)).id_salt(("quiz", &l.id, k)).show(ui, |ui| {
                for (i, o) in q.options.iter().enumerate() {
                    let mark = if i == q.correct { "Answer: " } else { "" };
                    ui.label(if i == q.correct { RichText::new(format!("{mark}{o}")).color(t.success) } else { RichText::new(o.clone()).color(t.text_muted) });
                }
                ui.add(egui::Label::new(theme::muted(&q.why, &t)).wrap());
            });
        }
    }
    if !any {
        ui.label(theme::muted("The quizzes of this unit arrive with its lessons.", &t));
    }
    widgets::section(ui, "MY NOTES");
    let mut none = true;
    for l in &u.lessons {
        if let Some(nt) = st.store.notes.get(&l.id).filter(|s| !s.trim().is_empty()) {
            none = false;
            ui.label(theme::b(&l.title));
            ui.add(egui::Label::new(theme::muted(nt, &t)).wrap());
        }
    }
    if none {
        ui.label(theme::muted("No notes yet for this unit.", &t));
    }
}

/// The narrow-window rail: one round button per unit. Returns actions (a click expands the map).
pub fn rail_ui(ui: &mut Ui, st: &mut TutorialState, cx: &MapCtx) -> Vec<TutAction> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    ui.vertical_centered(|ui| {
        if widgets::icon_button(ui, crate::icons::Icon::ChevronRight, "Show the course map", true, false).clicked() {
            st.rail_expanded = true;
        }
        ui.add_space(theme::SP_M);
        for u in st.data.manifest.units.clone() {
            let (d, n) = unit_counts(&u, cx.progress);
            let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
            let full = n > 0 && d == n;
            ui.painter().circle_filled(r.center(), 14.0, if full { t.success_soft } else { t.bg_sunken });
            ui.painter().circle_stroke(r.center(), 14.0, Stroke::new(1.5, if st.selected_unit == u.unit { t.accent } else { t.line }));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, u.unit.to_string(), egui::FontId::proportional(13.0), t.text);
            if resp.on_hover_text(format!("Unit {}: {} ({d}/{n})", u.unit, u.title)).clicked() {
                st.selected_unit = u.unit;
                st.rail_expanded = true;
                out.push(TutAction::View(MapView::Unit(u.unit)));
            }
            ui.add_space(theme::SP_XS);
        }
    });
    out
}

/// "COURSE", the course title, what it follows and the reading-mode note (the bench's course map only).
fn course_header(ui: &mut Ui, st: &mut TutorialState, cx: &MapCtx, narrow: bool, t: &theme::Tokens) {
    ui.horizontal(|ui| {
        ui.label(theme::overline("COURSE", t));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if narrow && widgets::icon_button(ui, crate::icons::Icon::ChevronLeft, "Hide the course map", true, false).clicked() {
                st.rail_expanded = false;
            }
        });
    });
    ui.add(egui::Label::new(RichText::new(&st.data.manifest.title).size(15.0).family(theme::bold())).wrap());
    if !st.data.manifest.book.title.is_empty() {
        let short = st.data.manifest.book.title.split(':').next().unwrap_or("").trim();
        ui.label(theme::muted(format!("Follows the textbook {short} by {}. You do not need the book: each lesson explains what it uses.", st.data.manifest.book.author), t));
    }
    let (n_read, n_all) = reading_mode_counts(st, cx.engine_name);
    if n_read > 0 {
        widgets::callout(ui, Status::Info, &format!("The full engine is not running. {n_read} of {n_all} lessons open in reading mode; the rest run as usual. Help > Student guide explains how to add it."));
    }
    ui.add_space(theme::SP_XS);
}

/// The full course map panel; fills `ui`'s rect.
pub fn map_ui(ui: &mut Ui, st: &mut TutorialState, cx: &MapCtx, narrow: bool) -> Vec<TutAction> {
    let mut out = Vec::new();
    let t = theme::tokens(ui.ctx());
    if !cx.home {
        course_header(ui, st, cx, narrow, &t);
    }
    let label = if st.store.last.is_some() { "Continue learning" } else { "Start learning" };
    // secondary: on Home the hero's Start / Continue is the one accent action
    if widgets::button_trailing(ui, Kind::Secondary, label, crate::icons::Icon::ArrowRight, true).clicked() {
        out.push(TutAction::Continue);
    }
    ui.add_space(theme::SP_XS);
    ui.add(egui::TextEdit::singleline(&mut st.search).hint_text("Search lessons, sections, words").desired_width(f32::INFINITY));
    let mut view = match st.view {
        MapView::Unit(_) => MapView::Lessons,
        v => v,
    };
    let before = view;
    widgets::segmented(ui, &mut view, &[(MapView::Lessons, "Lessons"), (MapView::BookMap, "Progress"), (MapView::Glossary, "Glossary"), (MapView::Notes, "Notes")]);
    if view != before {
        st.view = view;
    }
    ui.add_space(theme::SP_S);
    let done_set = st.done_set(cx.progress);
    // authors (BIONET_TUTORIAL_DIR) see unreadable files; learners do not (they are logged at startup)
    if !st.data.errors.is_empty() && st.data.source != "embedded" {
        ui.label(theme::muted(format!("{} tutorial file(s) could not be read.", st.data.errors.len()), &t)).on_hover_text(st.data.errors.iter().take(8).map(|e| format!("{}: {}", e.path, e.message)).collect::<Vec<_>>().join("\n"));
    }
    egui::ScrollArea::vertical().id_salt("tutorial_map").auto_shrink([false, false]).show(ui, |ui| {
        let q = st.search.trim().to_string();
        if !q.is_empty() {
            search_results(ui, st, &q, &mut out);
            return;
        }
        match st.view {
            MapView::Lessons => {
                let units = st.data.manifest.units.clone();
                for u in &units {
                    unit_header(ui, cx, u, &mut out);
                    for l in &u.lessons {
                        lesson_row(ui, st, cx, l, &done_set, &mut out);
                    }
                    ui.add_space(theme::SP_M);
                }
            }
            MapView::BookMap => {
                let units = st.data.manifest.units.clone();
                ui.horizontal_wrapped(|ui| {
                    for u in &units {
                        if ui.selectable_label(st.selected_unit == u.unit, format!("Unit {}", u.unit)).clicked() {
                            st.selected_unit = u.unit;
                        }
                    }
                });
                if let Some(u) = st.data.manifest.unit(st.selected_unit).cloned() {
                    ui.label(theme::b(format!("Unit {}: {}", u.unit, u.title)));
                    book_strip(ui, st, cx, &u, &mut out);
                    let frac = coverage::book_fraction(&st.data.coverage, &done_set);
                    ui.label(theme::muted(format!("Whole course: {:.0} % of the topics done", frac * 100.0), &t));
                    let (ad, an) = lab_counts(cx.labs, None);
                    ui.label(theme::muted(format!("Extra labs: {ad} of {an} done in all units"), &t)).on_hover_text(EXTRA_LABS_TIP);
                    ui.horizontal_wrapped(|ui| {
                        widgets::chip(ui, None, "done", t.success, t.success_soft);
                        widgets::chip(ui, None, "started", t.accent, t.accent_soft);
                        widgets::chip(ui, None, "not started", t.text_muted, t.bg_active);
                    });
                    ui.add_space(theme::SP_S);
                    extra_labs_section(ui, cx, u.unit, &mut out);
                    ui.add_space(theme::SP_S);
                    for l in &u.lessons {
                        lesson_row(ui, st, cx, l, &done_set, &mut out);
                    }
                }
            }
            MapView::Glossary => out.extend(glossary::glossary_view(ui, st)),
            MapView::Notes => out.extend(notes::notes_view(ui, st, cx.now_s)),
            MapView::Unit(n) => unit_page(ui, st, cx, n, &mut out),
        }
    });
    let _ = Status::Info;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Backlog 3: a progress file written before this change loads unchanged, and its extra-lab records show up as
    /// extra labs with their unit; course counts ignore them.
    #[test]
    fn old_progress_file_shows_extra_labs() {
        let old = r#"{"lessons":{"bionet.lesson.00_basics":{"completed":true,"steps_done":7,"steps_total":7},"bionet.lesson.03_noise":{"completed":false,"steps_done":2,"steps_total":9},"bionet.tutorial.t00_01_welcome":{"completed":false,"steps_done":3,"steps_total":7}}}"#;
        let dir = std::env::temp_dir().join(format!("bionet-b3-progress-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("progress.json");
        std::fs::write(&f, old).unwrap();
        let p: Progress = crate::storage::read_json(Some(f.as_path()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(p.lessons.len(), 3, "the old file loads");
        let (cat, _) = crate::library::load_catalog();
        let lessons = crate::lesson::load_lessons(&cat);
        let rows = lab_rows(&lessons, &p);
        assert_eq!(rows.len(), lessons.iter().filter(|e| e.lesson.is_ok()).count(), "every extra lab goes with a course lesson");
        let basics = rows.iter().find(|r| r.course_no == "0.1").unwrap();
        assert!(basics.done && basics.unit == 0);
        assert!(rows.iter().any(|r| r.course_no == "2.12" && r.started && !r.done));
        assert_eq!(lab_counts(&rows, Some(0)), (1, 1));
        assert_eq!(lab_counts(&rows, None).0, 1);
        assert!(!p.lessons["bionet.tutorial.t00_01_welcome"].completed, "the course lesson is still not done");
    }
}
