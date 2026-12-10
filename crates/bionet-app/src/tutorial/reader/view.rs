//! Renders a lesson's reader page (tutorial §10.4): header "Maida, Brain Simulation, pp. X–Y", availability banner,
//! current-step strip, the reader.md tree (equations through `math`, figure cards, widgets, try chips, callouts,
//! glossary links), the current step's component equations with Explain, notes, next lesson.
use super::parse::{Inline, Node};
use crate::catalog::Catalog;
use crate::lesson::LessonRun;
use crate::storage::Progress;
use crate::theme;
use crate::tutorial::avail::Availability;
use crate::tutorial::data::short_id;
use crate::tutorial::{explain, figure, math, widgets as tw, TutAction, TutorialOut, TutorialState};
use crate::widgets::{self, Kind, Status};
use egui::{vec2, Align, RichText, Ui};
use std::collections::{BTreeMap, BTreeSet};

/// Text column width (about 70 characters at 15 px; tutorial §10.4).
pub const COLUMN_W: f32 = 620.0;
pub const BODY: f32 = 15.0;

pub struct ReaderCtx<'a> {
    pub run: Option<&'a LessonRun>,
    pub catalog: &'a Catalog,
    pub progress: &'a Progress,
    pub engine_name: Option<&'a str>,
    pub now_s: f64,
    pub reduce_motion: bool,
}

struct Walk<'a> {
    st: &'a mut TutorialState,
    lesson: String,
    names: Vec<(String, usize)>,
    used: BTreeSet<usize>,
    current_anchor: Option<String>,
    scroll_done: bool,
    out: Vec<TutAction>,
    anim: Option<f64>,
    cx: &'a ReaderCtx<'a>,
    changeable: Vec<(String, String)>,
    /// Counter for the ids of the horizontal guards of wide rows.
    guard: usize,
}

/// A wide row (equation, widget, figure) inside a horizontal scroller, so it never widens the dock (P0-2).
/// Text inside still wraps to the column; only content that cannot shrink scrolls sideways.
fn wide_row(ui: &mut Ui, w: &mut Walk, f: impl FnOnce(&mut Ui, &mut Walk)) {
    w.guard += 1;
    let id = ("reader_wide", w.lesson.clone(), w.guard);
    let width = ui.available_width();
    egui::ScrollArea::horizontal().id_salt(id).auto_shrink([false, true]).max_width(width).show(ui, |ui| {
        ui.set_max_width(width);
        f(ui, w)
    });
}

fn pages_text(p: (u32, u32)) -> String {
    if p.0 == p.1 {
        format!("p. {}", p.0)
    } else {
        format!("pp. {}\u{2013}{}", p.0, p.1)
    }
}

/// Inline content as a wrapped paragraph. Glossary terms are auto-linked once per section.
fn inline_ui(ui: &mut Ui, w: &mut Walk, inl: &[Inline], size: f32) {
    let t = theme::tokens(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for x in inl {
            match x {
                Inline::Text(s) => {
                    for (seg, link) in super::autolink(s, &w.names, &mut w.used) {
                        match link {
                            None => {
                                ui.label(RichText::new(seg).size(size));
                            }
                            Some(i) => glossary_link(ui, w, i, &seg, size),
                        }
                    }
                }
                Inline::Bold(s) => {
                    ui.label(RichText::new(s).size(size).family(theme::bold()));
                }
                Inline::Italic(s) => {
                    ui.label(RichText::new(s).size(size).italics());
                }
                Inline::Code(s) => {
                    ui.label(RichText::new(s).size(size - 1.0).monospace().background_color(t.bg_sunken));
                }
                Inline::Math(tex) => {
                    let r = math::math_ui(ui, tex, size, t.text);
                    hover_symbol(&r, w);
                }
                Inline::Link { text, url } => {
                    ui.hyperlink_to(RichText::new(text).size(size), url);
                }
                Inline::Glossary(term) => {
                    let idx = w.st.data.glossary.terms.iter().position(|g| g.term.eq_ignore_ascii_case(term) || g.aliases.iter().any(|a| a.eq_ignore_ascii_case(term)));
                    match idx {
                        Some(i) => glossary_link(ui, w, i, term, size),
                        None => {
                            ui.label(RichText::new(term).size(size));
                        }
                    }
                }
            }
        }
    });
}

fn hover_symbol(r: &math::MathResponse, w: &Walk) {
    if let Some(sym) = &r.hovered {
        let compact: String = sym.chars().filter(|c| !c.is_whitespace()).collect();
        if let Some(g) = w.st.data.glossary.terms.iter().find(|g| g.symbol.as_ref().is_some_and(|s| s.chars().filter(|c| !c.is_whitespace()).collect::<String>() == compact)) {
            let unit = g.unit.as_ref().map(|u| format!(" ({u})")).unwrap_or_default();
            r.response.clone().on_hover_text(format!("{}{unit}: {}", g.term, g.short));
        }
    }
}

fn glossary_link(ui: &mut Ui, w: &mut Walk, i: usize, text: &str, size: f32) {
    let t = theme::tokens(ui.ctx());
    let Some(g) = w.st.data.glossary.terms.get(i) else { return };
    let r = ui.add(egui::Label::new(RichText::new(text).size(size).color(t.accent).underline()).sense(egui::Sense::click()));
    let short = g.short.clone();
    let term = g.term.clone();
    let r = r.on_hover_text(short).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.clicked() {
        w.out.push(TutAction::Glossary(term));
    }
}

fn heading_ui(ui: &mut Ui, w: &mut Walk, level: usize, text: &str, anchor: &Option<String>) {
    let t = theme::tokens(ui.ctx());
    if level == 2 {
        w.used.clear();
        ui.add_space(theme::SP_L);
    } else {
        ui.add_space(theme::SP_M);
    }
    let size = if level <= 2 { 19.0 } else { 16.0 };
    let current = anchor.is_some() && *anchor == w.current_anchor;
    let r = ui.horizontal(|ui| {
        if current {
            let (rect, _) = ui.allocate_exact_size(vec2(3.0, size + 4.0), egui::Sense::hover());
            ui.painter().rect_filled(rect, 1.0, t.accent);
        }
        ui.add(egui::Label::new(RichText::new(text).size(size).family(theme::bold())).wrap());
    });
    if let Some(a) = anchor {
        if w.st.scroll_to.as_deref() == Some(a.as_str()) && !w.scroll_done {
            r.response.scroll_to_me(Some(Align::TOP));
            w.scroll_done = true;
        }
        if current {
            if let Some(run) = w.cx.run {
                let step = &run.lesson.steps[run.current];
                ui.horizontal_wrapped(|ui| {
                    widgets::chip(ui, Some(crate::icons::Icon::Lesson), &format!("Now: {}", step.title), t.tab_lesson, t.bg_sunken);
                });
            }
        }
    }
}

/// Room for the equation number and the Explain button right of a display equation.
pub const EQ_TAG_W: f32 = 150.0;
/// Display equation size, and the smallest it shrinks to so a wide formula fits the reader column.
pub const EQ_SIZE: (f32, f32) = (18.0, 11.0);

/// Font size of a display equation in a column `avail` px wide.
pub fn display_size(ctx: &egui::Context, tex: &str, avail: f32) -> f32 {
    math::math_width(ctx, tex, EQ_SIZE.0).map_or(EQ_SIZE.0, |w| math::fit_size(w, EQ_SIZE.0, EQ_SIZE.1, avail))
}

fn equation_ui(ui: &mut Ui, w: &mut Walk, tex: &str, eq: &Option<String>) {
    let t = theme::tokens(ui.ctx());
    ui.add_space(theme::SP_S);
    let key = format!("{}#{}", w.lesson, eq.clone().unwrap_or_else(|| tex.to_string()));
    let mut toggle = false;
    let reserve = if eq.is_some() { EQ_TAG_W } else { 0.0 };
    let size = display_size(ui.ctx(), tex, ui.available_width() - reserve);
    ui.horizontal(|ui| {
        let r = math::math_ui(ui, tex, size, t.text);
        hover_symbol(&r, w);
        if let Some(n) = eq {
            ui.add_space(theme::SP_L);
            ui.label(theme::muted(format!("({n})"), &t));
            ui.add_space(theme::SP_S);
            let open = w.st.explain.get(&key).is_some_and(|e| e.open);
            if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Info), if open { "Hide" } else { "Explain" }, true).clicked() {
                toggle = true;
            }
        }
    });
    if toggle {
        let e = w.st.explain.entry(key.clone()).or_default();
        e.open = !e.open;
        if e.open {
            w.out.push(TutAction::Out(TutorialOut::EquationExplained { eq: eq.clone().unwrap_or_default() }));
        }
    }
    if w.st.explain.get(&key).is_some_and(|e| e.open) {
        match explain::tex_to_expr(tex) {
            Some(te) => {
                let es = w.st.explain.get_mut(&key).unwrap();
                explain::tex_card(ui, es, &te, &w.st.data.glossary);
            }
            None => {
                explain::symbols_card(ui, tex, &w.st.data.glossary);
            }
        }
        // a same-lesson explorer gives live numbers
        let explorer = w.st.data.files(&w.lesson).and_then(|f| f.widgets.iter().find(|(_, x)| matches!(x, Ok(tw::spec::Widget::Explorer(_)))).map(|(id, _)| id.clone()));
        if let Some(id) = explorer {
            widget_ui(ui, w, &id);
        }
        if let Some(run) = w.cx.run.filter(|r| short_id(&r.lesson.id) == w.lesson) {
            if let Some(p) = run.lesson.network.pops.first() {
                if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::Target), "Show me in the simulation", true).clicked() {
                    w.out.push(TutAction::Highlight(p.id.clone()));
                }
            }
        }
    }
    ui.add_space(theme::SP_S);
}

fn widget_ui(ui: &mut Ui, w: &mut Walk, id: &str) {
    let lesson = w.lesson.clone();
    let st = &mut *w.st;
    let Some(files) = st.data.lessons.get(short_id(&lesson)) else { return };
    let (outs, anim) = match files.widgets.get(id) {
        Some(Ok(spec)) => {
            let cx = tw::WidgetCtx {
                lesson: &lesson,
                changeable: &w.changeable,
                assets: &files.assets,
                siblings: &files.widgets,
                example_titles: &st.example_titles,
                now_s: w.cx.now_s,
                reduce_motion: w.cx.reduce_motion,
            };
            let states = st.widgets.entry(lesson.clone()).or_default();
            tw::widget_card(ui, states, spec, &cx)
        }
        Some(Err(e)) => {
            widgets::callout(ui, Status::Warning, &format!("The interactive figure {id} could not be loaded ({e}). The rest of the page still works."));
            return;
        }
        None => {
            widgets::callout(ui, Status::Info, &format!("The widget {id} arrives in a later update."));
            return;
        }
    };
    if anim.is_some() {
        w.anim = anim;
    }
    for o in outs {
        match o {
            tw::WidgetOut::Answered { widget, correct } => w.out.push(TutAction::Out(TutorialOut::WidgetAnswered { lesson: lesson.clone(), widget, correct })),
            tw::WidgetOut::OpenExample(e) => w.out.push(TutAction::OpenExample(e)),
            tw::WidgetOut::SetControl(p, n, v) => w.out.push(TutAction::SetControl(p, n, v)),
            tw::WidgetOut::Glossary(g) => w.out.push(TutAction::Glossary(g)),
        }
    }
}

fn figure_ui(ui: &mut Ui, w: &mut Walk, id: &str) {
    let fig = w.st.data.figure(id).cloned();
    if w.st.viewed_figures.insert(format!("{}:{id}", w.lesson)) {
        w.out.push(TutAction::Out(TutorialOut::FigureViewed { figure: fig.as_ref().map_or(id.to_string(), |f| f.figure.clone()) }));
    }
    let step_here = w.cx.run.is_some_and(|r| short_id(&r.lesson.id) == w.lesson);
    let fit = fig.as_ref().and_then(|f| w.st.fits.get(&f.figure)).cloned();
    figure::figure_card(ui, id, fig.as_ref(), fit.as_ref(), step_here, &mut w.out);
}

fn block_ui(ui: &mut Ui, w: &mut Walk, name: &str, attrs: &BTreeMap<String, String>, children: &[Node], raw: &[String]) {
    let t = theme::tokens(ui.ctx());
    match name {
        "book" => {
            let pages = attrs.get("pages").and_then(|p| super::parse::parse_pages(p));
            if let (Some(pg), Some(want)) = (pages, w.st.scroll_page) {
                if pg.0 <= want && want <= pg.1 && !w.scroll_done {
                    ui.scroll_to_cursor(Some(Align::TOP));
                    w.scroll_done = true;
                }
            }
            widgets::card_accent(ui, t.tab_lesson, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                    crate::icons::paint(ui.painter(), r.center(), 16.0, crate::icons::Icon::Book, t.tab_lesson);
                    let raw = attrs.get("pages").cloned().unwrap_or_default();
                    let shown = if raw.contains(',') { format!("pp. {}", raw.replace(',', ", ").replace('-', "\u{2013}")) } else { pages.map(pages_text).unwrap_or_default() };
                    ui.label(theme::b(format!("Optional textbook reading: Maida, Brain Simulation, {shown}")));
                });
                nodes_ui(ui, w, children);
            });
        }
        "quote" => {
            widgets::card_accent(ui, t.line_strong, |ui| {
                let text: String = raw.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ");
                ui.add(egui::Label::new(RichText::new(format!("\u{201C}{}\u{201D}", text.trim())).size(BODY).italics()).wrap());
                ui.label(theme::muted(format!("Maida, Brain Simulation, p. {}", attrs.get("page").cloned().unwrap_or_default()), &t));
            });
        }
        "erratum" => {
            // Collapsed by default (backlog 2): a correction to the printed textbook matters only to its readers.
            let page: u32 = attrs.get("page").and_then(|p| p.parse().ok()).unwrap_or(0);
            egui::CollapsingHeader::new(theme::b(format!("For readers of the textbook: correction to p. {page}")))
                .id_salt(("erratum", &w.lesson, page))
                .default_open(false)
                .show(ui, |ui| {
                    if w.st.viewed_figures.insert(format!("{}:erratum:{page}", w.lesson)) {
                        w.out.push(TutAction::Out(TutorialOut::ErratumOpened { page }));
                    }
                    widgets::card_accent(ui, t.warning, |ui| {
                        ui.horizontal(|ui| {
                            widgets::status_mark(ui, Status::Warning, w.cx.now_s, w.cx.reduce_motion);
                            ui.label(theme::b("Correction"));
                        });
                        nodes_ui(ui, w, children);
                    });
                });
        }
        "note" => {
            widgets::card_accent(ui, t.info, |ui| nodes_ui(ui, w, children));
        }
        "optional" => {
            let title = attrs.get("title").map(|s| s.replace('_', " ")).unwrap_or_else(|| "Optional".into());
            egui::CollapsingHeader::new(theme::b(format!("{title} (optional)"))).id_salt(("optional", &w.lesson, raw.len(), title.clone())).show(ui, |ui| nodes_ui(ui, w, children));
        }
        "further" => {
            ui.label(theme::b("Further reading"));
            nodes_ui(ui, w, children);
        }
        "code" => {
            egui::Frame::new().fill(t.bg_sunken).corner_radius(theme::R_MD).inner_margin(8.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(raw.join("\n").trim_end()).monospace().size(13.0));
            });
        }
        _ => nodes_ui(ui, w, children),
    }
    ui.add_space(theme::SP_S);
}

fn nodes_ui(ui: &mut Ui, w: &mut Walk, nodes: &[Node]) {
    for n in nodes {
        match n {
            Node::Heading { level, text, anchor } => heading_ui(ui, w, *level, text, anchor),
            Node::Para(inl) => {
                inline_ui(ui, w, inl, BODY);
                ui.add_space(theme::SP_S);
            }
            Node::List { ordered, items } => {
                for (k, it) in items.iter().enumerate() {
                    ui.horizontal_top(|ui| {
                        let mark = if *ordered { format!("{}.", k + 1) } else { "\u{2022}".to_string() };
                        ui.add_sized([18.0, 20.0], egui::Label::new(RichText::new(mark).size(BODY)));
                        ui.vertical(|ui| inline_ui(ui, w, it, BODY));
                    });
                }
                ui.add_space(theme::SP_S);
            }
            Node::Equation { tex, eq } => wide_row(ui, w, |ui, w| equation_ui(ui, w, tex, eq)),
            Node::Figure(id) => wide_row(ui, w, |ui, w| figure_ui(ui, w, id)),
            Node::Widget(id) => wide_row(ui, w, |ui, w| widget_ui(ui, w, id)),
            Node::Try(step) => {
                let title = w.cx.run.and_then(|r| r.lesson.steps.iter().find(|s| s.id == *step)).map(|s| s.title.clone());
                let hidden = w.st.gated.get(&w.lesson).is_some_and(|g| g.hidden.iter().any(|h| h.id == *step));
                let label = match (&title, hidden) {
                    (_, true) => "Try it (arrives in a later update)".to_string(),
                    (Some(t), _) => format!("Try it: {t}"),
                    (None, _) => "Try it in the lesson".to_string(),
                };
                if widgets::button_small(ui, Kind::Secondary, Some(crate::icons::Icon::ArrowRight), &label, !hidden).clicked() {
                    w.out.push(TutAction::GotoStep(step.clone()));
                }
                ui.add_space(theme::SP_S);
            }
            Node::Block { name, attrs, children, raw } => block_ui(ui, w, name, attrs, children, raw),
        }
    }
}

/// Page shown when a lesson has no reader.md yet: title, summary, narrative texts, the book pages.
fn generated_nodes(st: &TutorialState, short: &str) -> Vec<Node> {
    let mut v = Vec::new();
    if let Some(src) = st.data.files(short).and_then(|f| f.lesson_json.as_ref()) {
        if let Ok(l) = serde_json::from_str::<serde_json::Value>(src) {
            if let Some(s) = l.get("summary").and_then(|s| s.as_str()) {
                v.push(Node::Para(super::parse::inlines(s)));
            }
            for step in l.get("steps").and_then(|s| s.as_array()).into_iter().flatten() {
                if let Some(text) = step.pointer("/body/text").and_then(|t| t.as_str()) {
                    if let Some(title) = step.get("title").and_then(|t| t.as_str()) {
                        v.push(Node::Heading { level: 3, text: title.to_string(), anchor: None });
                    }
                    for p in text.split("\n\n") {
                        v.push(Node::Para(super::parse::inlines(p.trim())));
                    }
                }
            }
        }
    }
    if v.is_empty() {
        v.push(Node::Para(vec![Inline::Text("The reading for this lesson arrives in a later update.".into())]));
    }
    v
}

/// The whole Reference tab inside `ui` (fills its rect). Returns actions and an animation end time.
pub fn reference_ui(ui: &mut Ui, st: &mut TutorialState, cx: &ReaderCtx) -> (Vec<TutAction>, Option<f64>) {
    let t = theme::tokens(ui.ctx());
    let Some(short) = st.reader_lesson.clone() else {
        ui.label(theme::muted("Pick a lesson in the course map to read about it here.", &t));
        return (Vec::new(), None);
    };
    let entry = st.data.manifest.lesson(&short).map(|(u, l)| (u.clone(), l.clone()));
    let running = cx.run.filter(|r| short_id(&r.lesson.id) == short);
    let avail = st.availability(&short, cx.engine_name);
    let mut out = Vec::new();
    // ---- header (fixed, above the scrolling text)
    let title = st.data.lesson_title(&short).unwrap_or_else(|| short.clone());
    ui.label(theme::overline("REFERENCE", &t).color(t.tab_lesson));
    ui.add(egui::Label::new(RichText::new(&title).size(18.0).family(theme::bold())).wrap());
    if let Some((u, l)) = &entry {
        let pages: Vec<String> = l.pages.iter().map(|p| pages_text((p[0], p[1]))).collect();
        ui.label(theme::muted(format!("Unit {} \u{00B7} {}", u.unit, u.title), &t));
        ui.label(theme::muted(format!("Optional textbook reading: Maida, Brain Simulation, {}", pages.join(", ")), &t));
    }
    match avail {
        Availability::NeedsJulia => widgets::callout(ui, Status::Info, crate::tutorial::avail::READ_ONLY_CALLOUT),
        Availability::ComingSoon => widgets::callout(ui, Status::Info, "This lesson arrives in a later update. You can read about it now."),
        Availability::Available if st.gated.get(&short).is_some_and(|g| g.practice) => widgets::callout(ui, Status::Info, &crate::tutorial::avail::practice_callout(st.gated.get(&short).and_then(|g| g.practice_note.as_deref()))),
        Availability::Available => {}
    }
    if let Some(g) = st.gated.get(&short) {
        if !g.hidden.is_empty() && g.lesson.is_some() {
            let n = g.hidden.len();
            let what = if n == 1 { "1 part of this lesson arrives".to_string() } else { format!("{n} parts of this lesson arrive") };
            egui::CollapsingHeader::new(theme::muted(format!("{what} in a later update"), &t)).id_salt(("hidden", &short)).show(ui, |ui| {
                for h in &g.hidden {
                    ui.label(theme::muted(format!("{} ({})", h.title, h.reason), &t));
                }
            });
        }
    }
    ui.horizontal_wrapped(|ui| {
        match running {
            Some(run) => {
                let step = &run.lesson.steps[run.current];
                ui.label(theme::b(format!("Step {} of {}: {}", run.current + 1, run.steps.len(), step.title)));
                let hard = st.store.is_hard(&short, &step.id);
                if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Lesson), "Go to the Lesson tab", true).clicked() {
                    out.push(TutAction::GotoStep(step.id.clone()));
                }
                if ui.selectable_label(hard, "Mark as hard (saved to Notes)").clicked() {
                    out.push(TutAction::ToggleHard(step.id.clone()));
                }
            }
            None => {
                let done = cx.progress.lessons.get(&st.data.progress_id(&short)).is_some_and(|p| p.completed);
                let label = if done { "Play again" } else { "Start this lesson" };
                if avail != Availability::ComingSoon && widgets::button_trailing(ui, Kind::Primary, label, crate::icons::Icon::ArrowRight, true).clicked() {
                    out.push(TutAction::OpenLesson { id: short.clone(), step: None, from_map: false });
                }
            }
        }
    });
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(line, 0.0, t.line);
    // ---- scrolling body
    if !st.reader_cache.contains_key(&short) {
        let nodes = match st.data.files(&short).and_then(|f| f.reader.as_ref()) {
            Some(src) => super::parse::parse(src).nodes,
            None => generated_nodes(st, &short),
        };
        st.reader_cache.insert(short.clone(), std::sync::Arc::new(nodes));
    }
    let nodes = st.reader_cache[&short].clone();
    let current_anchor = running.and_then(|r| st.data.meta(&short).and_then(|m| m.steps.get(&r.lesson.steps[r.current].id)).and_then(|m| m.reader_anchor.clone()));
    let changeable: Vec<(String, String)> = running.map(|r| r.lesson.steps[r.current].controls.changeable.iter().map(|c| (c.pop.clone(), c.name.clone())).collect()).unwrap_or_default();
    let names = super::link_names(&st.data.glossary);
    let mut anim = None;
    let scroll_page_pending = st.scroll_page.is_some();
    let scroll_pending = st.scroll_to.is_some();
    // `both`: text wraps to the column; anything that still cannot shrink scrolls instead of widening the dock (P0-2)
    egui::ScrollArea::both().id_salt(("reference", &short)).auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(COLUMN_W.min(ui.available_width()));
        let mut w = Walk { st, lesson: short.clone(), names, used: BTreeSet::new(), current_anchor, scroll_done: false, out: Vec::new(), anim: None, cx, changeable, guard: 0 };
        nodes_ui(ui, &mut w, &nodes);
        // the current step's component equations (lesson-format `equations`)
        if let Some(run) = running {
            let step = &run.lesson.steps[run.current];
            if !step.equations.is_empty() {
                ui.add_space(theme::SP_L);
                ui.label(RichText::new("Equations of this step").size(16.0).family(theme::bold()));
                for (k, e) in step.equations.iter().enumerate() {
                    let Some(ir) = cx.catalog.get(&e.component) else { continue };
                    let Some(oi) = e.ode else { continue };
                    let Some(ode) = ir.odes.get(oi as usize) else { continue };
                    if let Some(c) = &e.caption {
                        ui.label(theme::muted(c, &theme::tokens(ui.ctx())));
                    }
                    let key = format!("{}#step:{}:{k}", short, step.id);
                    let tex = bionet_dsl::render::ode_latex(ode);
                    let mut toggle = false;
                    let width = ui.available_width();
                    egui::ScrollArea::horizontal().id_salt(("step_eq", &key)).auto_shrink([false, true]).max_width(width).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            math::math_ui(ui, &tex, 17.0, theme::tokens(ui.ctx()).text);
                            if widgets::button_small(ui, Kind::Ghost, Some(crate::icons::Icon::Info), "Explain", true).clicked() {
                                toggle = true;
                            }
                        });
                    });
                    if toggle {
                        let es = w.st.explain.entry(key.clone()).or_default();
                        es.open = !es.open;
                        if es.open {
                            w.out.push(TutAction::Out(TutorialOut::EquationExplained { eq: format!("{}:{}", e.component, ode.state) }));
                        }
                    }
                    if w.st.explain.get(&key).is_some_and(|x| x.open) {
                        let pop = run.lesson.network.pops.iter().find(|p| p.component == e.component).map(|p| p.id.clone());
                        let params: BTreeMap<String, f64> = run.lesson.network.pops.iter().find(|p| p.component == e.component).map(|p| p.params.clone().into_iter().collect()).unwrap_or_default();
                        let changeable = w.changeable.clone();
                        let es = w.st.explain.get_mut(&key).unwrap();
                        explain::ode_card(ui, es, ir, ode, &params, &changeable, pop.as_deref(), &mut w.out);
                    }
                }
            }
        }
        // step widgets listed in meta for the current step but not placed in the reader text
        if let Some(run) = running {
            let sid = run.lesson.steps[run.current].id.clone();
            let mut placed: Vec<String> = Vec::new();
            super::parse::walk(&nodes, &mut |n| {
                if let Node::Widget(id) = n {
                    placed.push(id.clone());
                }
            });
            let extra: Vec<String> = w.st.data.meta(&short).and_then(|m| m.steps.get(&sid)).map(|m| m.widgets.iter().filter(|x| !placed.contains(x)).cloned().collect()).unwrap_or_default();
            for id in extra {
                ui.add_space(theme::SP_M);
                widget_ui(ui, &mut w, &id);
            }
        }
        // notes
        ui.add_space(theme::SP_XL);
        let tk = theme::tokens(ui.ctx());
        widgets::card(ui, |ui| {
            ui.label(theme::b("My notes"));
            let note = w.st.store.notes.entry(short.clone()).or_default();
            let r = ui.add(egui::TextEdit::multiline(note).desired_rows(3).desired_width(f32::INFINITY).hint_text("Write what you want to remember. Markdown works."));
            if r.changed() {
                w.st.debounce.touch(cx.now_s);
            }
            ui.label(theme::muted("Notes stay on this computer. Export them from the Notes view of the course map.", &tk));
        });
        if let Some(next) = w.st.next_lesson(&short) {
            let next_title = w.st.data.lesson_title(&next).unwrap_or_default();
            ui.add_space(theme::SP_M);
            if widgets::button_trailing(ui, Kind::Secondary, &format!("Next lesson: {next_title}"), crate::icons::Icon::ArrowRight, true).clicked() {
                w.out.push(TutAction::OpenLesson { id: next, step: None, from_map: false });
            }
        }
        ui.add_space(theme::SP_XL);
        if w.scroll_done || !scroll_pending {
            w.st.scroll_to = None;
        }
        if w.scroll_done || !scroll_page_pending {
            w.st.scroll_page = None;
        }
        out.extend(w.out);
        anim = w.anim;
    });
    (out, anim)
}
