//! The right column. Lab tools: Details | Setup | Sweep | Log | Help tabs and the Problems section. Learners: one
//! surface at a time (Details on selection, the Go deeper drawer, part help) with a close button.
use crate::catalog::Catalog;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, Kind, Status};
use crate::docs_panel::{docs_tab_ui, DocsTarget};
use crate::inspector::{inspector_ui, InspectorCtx, InspectorEdit};
use crate::problems::{Problem, Severity, Target};
use egui::Ui;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockTab {
    /// The tutorial's Reference reader (shown only in the Tutorial workspace).
    Reference,
    Lesson,
    #[default]
    Inspector,
    Docs,
    /// Research: seed, dt, duration, protocol (WP-C).
    Run,
    /// Research: parameter sweep (WP-C).
    Sweep,
    /// Research: experiment log (WP-C).
    Log,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProblemEvent {
    ApplyFix(usize),
    ShowMe(usize),
    LearnWhy(&'static str),
}

/// Draws a Run / Sweep / Log tab body.
pub type ResearchTabFn<'a> = dyn FnMut(&mut Ui, DockTab) + 'a;

pub struct SidedockCtx<'a> {
    pub tab: &'a mut DockTab,
    pub problems: &'a [Problem],
    pub problems_open: &'a mut bool,
    pub inspector: InspectorCtx<'a>,
    pub docs_target: &'a DocsTarget,
    pub catalog: &'a Catalog,
    /// Lab tools: tabs and the Problems section; else a header with a close button.
    pub lab: bool,
    /// Tutorial workspace: draws the Reference tab (first tab) into the given ui.
    pub reference: Option<&'a mut dyn FnMut(&mut Ui)>,
    /// Draws the Run / Sweep / Log tab bodies. None = those tabs are not offered.
    pub research: Option<&'a mut ResearchTabFn<'a>>,
    /// The tabs of the workspace (`workspace::dock_tabs`), in order. The current tab is always shown too.
    pub tabs: Vec<DockTab>,
}

/// (icon, label, tooltip) of a tab.
fn tab_meta(tab: DockTab) -> (Icon, &'static str, &'static str) {
    match tab {
        DockTab::Reference => (Icon::Book, "Go deeper", "Go deeper: the full explanation, with equations and figures"),
        DockTab::Lesson => (Icon::Lesson, "Guide", "Guide: the lesson's steps"),
        DockTab::Inspector => (Icon::Sliders, "Details", "Details: change the selected part or link"),
        DockTab::Docs => (Icon::Book, "Part help", "Part help: what each part does and its settings"),
        DockTab::Run => (Icon::Target, "Setup", "Setup: title, seed, time step, run length and timed changes"),
        DockTab::Sweep => (Icon::Gauge, "Sweep", "Sweep: change one parameter step by step and measure"),
        DockTab::Log => (Icon::Lesson, "Log", "Log: one entry per run, plus your notes"),
    }
}

#[derive(Default)]
pub struct SidedockOut {
    /// The learner closed the column (✕).
    pub close: bool,
    pub inspector_edits: Vec<InspectorEdit>,
    pub docs_nav: Option<DocsTarget>,
    pub problem_events: Vec<ProblemEvent>,
}

fn sev_status(s: Severity) -> Status {
    match s {
        Severity::Error => Status::Error,
        Severity::Warning => Status::Warning,
        Severity::Info => Status::Info,
    }
}

pub fn sidedock_ui(ui: &mut Ui, cx: &mut SidedockCtx) -> SidedockOut {
    let mut out = SidedockOut::default();
    let t = theme::tokens(ui.ctx());
    let rm = theme::reduce_motion(ui.ctx());
    let now = ui.ctx().input(|i| i.time);
    let mut list = cx.tabs.clone();
    list.retain(|d| match d {
        DockTab::Reference => cx.reference.is_some(),
        DockTab::Run | DockTab::Sweep | DockTab::Log => cx.research.is_some(),
        _ => true,
    });
    let offered = |d: DockTab| match d {
        DockTab::Reference => cx.reference.is_some(),
        DockTab::Run | DockTab::Sweep | DockTab::Log => cx.research.is_some(),
        _ => true,
    };
    if !offered(*cx.tab) {
        *cx.tab = DockTab::Inspector;
    }
    if !list.contains(cx.tab) {
        list.push(*cx.tab);
    }
    let items: Vec<_> = list
        .iter()
        .map(|d| {
            let (icon, label, tip) = tab_meta(*d);
            let col = match d {
                DockTab::Reference | DockTab::Lesson => t.tab_lesson,
                DockTab::Docs => t.tab_docs,
                _ => t.tab_inspector,
            };
            (*d, icon, label, tip, col)
        })
        .collect();
    if cx.lab {
        widgets::tabs(ui, cx.tab, &items);
    } else {
        ui.horizontal(|ui| {
            ui.label(theme::eyebrow(tab_meta(*cx.tab).1, &t));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                out.close = widgets::icon_button_sized(ui, Icon::Close, "Close (Esc)", true, false, 26.0, 14.0).clicked();
            });
        });
    }
    ui.add_space(theme::SP_S);
    let n = cx.problems.len();
    // header 30 + rule 1 + spacing; the open body is the problem cards, or the two-line "No problems found" note
    let body = if n == 0 { 56.0 } else { 125.0 * n as f32 };
    let ph = if !cx.lab { 0.0 } else if *cx.problems_open { (40.0 + body).min(300.0) } else { 40.0 };
    let avail = (ui.available_height() - ph - 10.0).max(60.0);
    if *cx.tab == DockTab::Reference {
        let w = ui.available_width();
        if let Some(f) = cx.reference.as_mut() {
            ui.allocate_ui(egui::vec2(w, avail), |ui| {
                ui.set_min_size(egui::vec2(w, avail));
                f(ui)
            });
        }
    } else {
        // vertical only: the dock's width is the user's (dock.rs); wider content is clipped by the child ui in app.rs
        let tab = *cx.tab;
        egui::ScrollArea::vertical().id_salt("dock_tab").max_height(avail).auto_shrink([false, false]).show(ui, |ui| match tab {
            DockTab::Lesson => {}
            DockTab::Inspector => out.inspector_edits = inspector_ui(ui, &cx.inspector),
            DockTab::Docs => out.docs_nav = docs_tab_ui(ui, cx.docs_target, cx.catalog),
            DockTab::Reference => {}
            DockTab::Run | DockTab::Sweep | DockTab::Log => {
                if let Some(f) = cx.research.as_mut() {
                    f(ui, tab)
                }
            }
        });
    }
    if !cx.lab {
        return out;
    }
    let (line_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(line_rect, 0.0, t.line);
    let count = |s: Severity| cx.problems.iter().filter(|p| p.severity == s).count();
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.label(theme::b("Problems"));
        if n == 0 {
            widgets::status_mark(ui, Status::Pass, now, rm);
        }
        for (s, c, fg, bg) in [
            (Severity::Error, count(Severity::Error), t.danger, t.danger_soft),
            (Severity::Warning, count(Severity::Warning), t.warning, t.warning_soft),
            (Severity::Info, count(Severity::Info), t.info, t.info_soft),
        ] {
            if c > 0 {
                let icon = match s {
                    Severity::Error => Icon::Error,
                    Severity::Warning => Icon::Warning,
                    Severity::Info => Icon::Info,
                };
                widgets::chip(ui, Some(icon), &c.to_string(), fg, bg);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (icon, tip) = if *cx.problems_open { (Icon::ChevronDown, "Hide problems") } else { (Icon::ChevronRight, "Show problems") };
            if widgets::icon_button_sized(ui, icon, tip, true, false, 26.0, 14.0).clicked() {
                *cx.problems_open = !*cx.problems_open;
            }
        });
    });
    if *cx.problems_open {
        egui::ScrollArea::vertical().id_salt("dock_problems").max_height((ph - 40.0).max(40.0)).auto_shrink([false, true]).show(ui, |ui| {
            if cx.problems.is_empty() {
                ui.label(theme::b("No problems found"));
                ui.label(theme::muted("BioNet checks your network all the time.", &t));
            }
            for (k, p) in cx.problems.iter().enumerate() {
                let st = sev_status(p.severity);
                widgets::card_accent(ui, widgets::status_color(st, &t), |ui| {
                    ui.horizontal_top(|ui| {
                        widgets::status_mark(ui, st, now, rm);
                        ui.add(egui::Label::new(theme::b(&p.title).size(14.0)).wrap());
                    });
                    ui.add(egui::Label::new(theme::muted(&p.why, &t)).wrap());
                    ui.horizontal_wrapped(|ui| {
                        if let Some((label, _)) = &p.fix {
                            if widgets::button_small(ui, Kind::Primary, Some(Icon::Wrench), label, true).clicked() {
                                out.problem_events.push(ProblemEvent::ApplyFix(k));
                            }
                        }
                        if matches!(p.target, Target::Pop(_) | Target::Proj(_)) && widgets::button_small(ui, Kind::Secondary, Some(Icon::Target), "Show me", true).clicked() {
                            out.problem_events.push(ProblemEvent::ShowMe(k));
                        }
                        if let Some(c) = p.concept {
                            if widgets::button_small(ui, Kind::Ghost, Some(Icon::Book), "Learn why", true).clicked() {
                                out.problem_events.push(ProblemEvent::LearnWhy(c));
                            }
                        }
                    });
                });
                ui.add_space(theme::SP_M);
            }
        });
    }
    out
}
