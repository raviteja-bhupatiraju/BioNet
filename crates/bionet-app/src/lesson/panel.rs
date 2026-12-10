//! The guide column (Designer 02 §3a): one step card at a time (eyebrow, verb title, body, controls, one accent
//! action), Back / Next pinned at the bottom. The lesson lists live on Home.
use super::run::{LessonEntry, LessonRun};
use super::run::prediction_observes;
use super::text::{goal_texts, paragraphs};
use crate::app::BioNetApp;
use crate::catalog::Catalog;
use crate::icons::Icon;
use crate::theme;
use crate::widgets::{self, Kind, Status};
use crate::docs_panel::{friendly_param, DocsTarget};
use crate::inspector::display_scale;
use crate::model::NetworkModel;
use crate::storage::Progress;
use bionet_lesson::{Answer, LearnerAnswer, Outcome, StepBody};
use egui::{RichText, Sense, Ui};

#[derive(Clone, Debug, PartialEq)]
pub enum LessonEvent {
    Start(usize),
    Leave,
    Restart,
    ShowFinished,
    WatchDemo,
    StopDemo,
    Next,
    Back,
    Goto(usize),
    RunExperiment,
    StopExperiment,
    FinishNow,
    SetControl(String, String, f64),
    /// A projection knob (`controls.proj_changeable`): proj, name, value.
    SetProjControl(String, String, f64),
    Choose(usize),
    SetNumeric(f64),
    LockGuess,
    SetText(String),
    /// An option of the step's `choose` list.
    Pick(usize),
    SubmitReflection,
    ShowAnswer,
    /// "Complete the circuit" on a step that builds.
    CompleteCircuit,
    MoreHint,
    OpenDocs(DocsTarget),
    NextLesson,
    /// Open the Go deeper drawer (the reader) at this lesson.
    GoDeeper,
    /// Open the "When your circuit doesn't work" card.
    FixCard,
}

/// Above Run when nothing would fire (N9).

pub struct LessonUiCtx<'a> {
    pub lessons: &'a [LessonEntry],
    pub progress: &'a Progress,
    pub run: Option<&'a LessonRun>,
    pub model: &'a NetworkModel,
    pub catalog: &'a Catalog,
    pub experiments_allowed: bool,
    pub engine_is_mock: bool,
    /// Game level strip (None = not a campaign level or the game layer is off).
    pub game: Option<&'a crate::game::ui::strip::GameStripCtx>,
    /// What the running practice version does differently (None = not a practice version; backlog 3).
    pub practice_note: Option<&'a str>,
    /// The lesson can place its answer ("Show me the answer" at the end of the hints).
    pub has_answer: bool,
    /// ... and the student has earned it (a try and every hint in a challenge).
    pub answer_offered: bool,
    /// The step builds: "Complete the circuit" is offered, from the start.
    pub can_complete: bool,
    /// The lesson has reading for the Go deeper drawer.
    pub deeper: bool,
    /// The simulation runs freely (a live step is graded while it runs).
    pub live_running: bool,
    /// Nothing pushes any neuron yet: Run can only fail, so it gives the accent to the push (N9).
    pub nothing_drives: bool,
    /// The bench bar's speed (biological ms per wall ms, 0 = max).
    pub bar_speed: f64,
    /// After the run of a written step that runs (M4): each neuron group's spikes a second over the run's last second.
    pub group_rates: Vec<(String, f64)>,
}

/// Small status mark: Pass when done, otherwise a ring (with an optional number).
pub(super) fn circle_mark(ui: &mut Ui, done: bool, label: &str, current: bool) -> egui::Response {
    let t = theme::tokens(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
    let p = ui.painter();
    if done {
        widgets::paint_status(p, rect.center(), 18.0, Status::Pass, &t, 0.0, true);
    } else {
        let col = if current { t.accent } else { t.input_border };
        p.circle_stroke(rect.center(), 8.5, egui::Stroke::new(1.5, col));
        if !label.is_empty() {
            p.text(rect.center(), egui::Align2::CENTER_CENTER, label, egui::FontId::new(10.0, theme::bold()), col);
        }
    }
    resp
}

/// Mark of one condition: icon and colour together.
pub(super) fn cond_mark(ui: &mut Ui, state: Option<bool>, capturing: bool) {
    let rm = theme::reduce_motion(ui.ctx());
    let now = ui.ctx().input(|i| i.time);
    let s = match state {
        Some(true) => Status::Pass,
        // a goal not met yet keeps its neutral ring: its line says "Not yet" (no red cross for a student, D8)
        Some(false) => Status::Idle,
        None if capturing => Status::Pending,
        None => Status::Idle,
    };
    widgets::status_mark(ui, s, now, rm);
}

fn gradient_bar(ui: &mut Ui, frac: f32, colors3: [egui::Color32; 3], track: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2((ui.available_width() - 56.0).max(40.0), 6.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, track);
    let f = frac.clamp(0.0, 1.0);
    if f <= 0.0 {
        return;
    }
    let fw = rect.width() * f;
    let at = |x: f32| -> egui::Color32 {
        let u = (x / rect.width()).clamp(0.0, 1.0);
        if u < 0.5 {
            theme::mix(colors3[0], colors3[1], u * 2.0)
        } else {
            theme::mix(colors3[1], colors3[2], (u - 0.5) * 2.0)
        }
    };
    let mut xs = vec![0.0, fw];
    if fw > rect.width() * 0.5 {
        xs.insert(1, rect.width() * 0.5);
    }
    let mut mesh = egui::epaint::Mesh::default();
    for x in &xs {
        mesh.colored_vertex(egui::pos2(rect.min.x + x, rect.min.y), at(*x));
        mesh.colored_vertex(egui::pos2(rect.min.x + x, rect.max.y), at(*x));
    }
    for k in 0..xs.len() as u32 - 1 {
        let b = k * 2;
        mesh.add_triangle(b, b + 1, b + 2);
        mesh.add_triangle(b + 1, b + 3, b + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().circle_filled(rect.min + egui::vec2(3.0, 3.0), 3.0, colors3[0]);
}

fn pop_id(run: &LessonRun, pop: &str) -> Option<crate::ids::PopId> {
    run.pop_map.get(pop).copied()
}

fn comp_of<'a>(cx: &'a LessonUiCtx, run: &LessonRun, pop: &str) -> Option<&'a bionet_core::ir::ComponentIr> {
    let id = pop_id(run, pop)?;
    cx.catalog.get(&cx.model.pops.get(&id)?.component)
}

/// Name, display scale and unit of a projection parameter (`weight` = the projection weight).
fn proj_label(cx: &LessonUiCtx, run: &LessonRun, proj: &str, name: &str) -> Option<(String, f64, String, Option<crate::ids::ProjId>)> {
    let (text, scale, unit, id) = proj_label_default(cx, run, proj, name)?;
    let (text, scale, unit) = labelled(run, proj, name, text, scale, unit);
    Some((text, scale, unit, id))
}

/// Student name, display scale and unit of a parameter (E6): the lesson's label for `"<owner>.<name>"` (its own scale
/// and unit when given), else the defaults.
fn labelled(run: &LessonRun, owner: &str, name: &str, text: String, scale: f64, unit: String) -> (String, f64, String) {
    match run.lesson.label(&format!("{owner}.{name}")) {
        Some(l) => (l.text.clone(), l.scale.unwrap_or(scale), l.unit.clone().unwrap_or(unit)),
        None => (text, scale, unit),
    }
}

/// Label, display scale, unit and declaration of a population parameter (lesson label first).
fn pop_param_label<'a>(cx: &'a LessonUiCtx, run: &LessonRun, pop: &str, name: &str) -> Option<(String, f64, String, &'a bionet_core::ir::ParamDecl)> {
    let ir = comp_of(cx, run, pop)?;
    let decl = ir.params.iter().find(|d| d.name == name)?;
    let (t, s, u) = labelled(run, pop, name, friendly_param(&ir.id, name), display_scale(decl), decl.unit_label.clone());
    Some((t, s, u, decl))
}

fn proj_label_default(cx: &LessonUiCtx, run: &LessonRun, proj: &str, name: &str) -> Option<(String, f64, String, Option<crate::ids::ProjId>)> {
    let id = run.proj_map.get(proj).copied()?;
    if name == bionet_lesson::WEIGHT {
        return Some((format!("Synapse strength of {proj} (weight)"), 1.0, String::new(), Some(id)));
    }
    let syn = &cx.model.projs.get(&id)?.synapse;
    let ir = cx.catalog.get(syn)?;
    let decl = ir.params.iter().find(|d| d.name == name)?;
    Some((format!("{} of {proj}", friendly_param(&ir.id, name)), display_scale(decl), decl.unit_label.clone(), Some(id)))
}

/// Width from the cursor to the right edge of the visible (clip) rect, minus room for the scroll bar (usability C5).
pub(crate) fn visible_width(ui: &Ui) -> f32 {
    let right = ui.clip_rect().right().min(ui.max_rect().right());
    (right - ui.cursor().left() - 10.0).max(160.0)
}

/// Glossary words named in a step's text, as chips with the definition on hover (usability review E, section 3).
fn key_words(ui: &mut Ui, text: &str) {
    let found = crate::tutorial::glossary::terms_in(text, 6);
    if found.is_empty() {
        return;
    }
    let t = theme::tokens(ui.ctx());
    // one quiet line, each word explained on hover (craft 4: no orphan chip on a line of its own)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(theme::muted("Key words:", &t));
        ui.add_space(4.0);
        for (k, (term, short)) in found.into_iter().enumerate() {
            if k > 0 {
                ui.label(theme::muted(" \u{b7} ", &t));
            }
            ui.label(theme::muted(term, &t).underline()).on_hover_text(short);
        }
    });
}

/// The id of "the student opened the whole story" for a step.
fn more_id(run: &LessonRun) -> egui::Id {
    egui::Id::unique(("story_more", run.entry, run.current))
}

/// The story's short form when the card is too short for all of it (`collapsed`): two lines and "More ›", so the
/// goals, controls and Run stay in view (DN4). Returns false (draws nothing) otherwise.
fn short_story(ui: &mut Ui, run: &LessonRun, collapsed: bool, text: &str, bold: bool) -> bool {
    if !collapsed {
        return false;
    }
    let id = more_id(run);
    let font = egui::FontId::new(theme::TYPE_BODY, if bold { theme::bold() } else { egui::FontFamily::Proportional });
    let mut job = egui::text::LayoutJob::single_section(paragraphs(text).join(" "), egui::TextFormat::simple(font, ui.visuals().text_color()));
    job.wrap = egui::text::TextWrapping { max_width: ui.available_width(), max_rows: 2, break_anywhere: false, overflow_character: Some('\u{2026}') };
    ui.label(job);
    if ui.link("More \u{203a}").on_hover_text("Show the whole text").clicked() {
        ui.data_mut(|d| d.insert_temp(id, true));
    }
    true
}

/// The first of `labels` that fits the guide's width as a button with an icon (the last one always).
fn fitting_label<'a>(ui: &Ui, labels: &[&'a str]) -> &'a str {
    let room = ui.available_width();
    let w = |s: &str| ui.painter().layout_no_wrap(s.to_string(), egui::FontId::proportional(14.0), egui::Color32::WHITE).size().x + 52.0;
    labels.iter().copied().find(|s| w(s) <= room).unwrap_or(labels[labels.len() - 1])
}

fn value_text(v: f64, scale: f64, unit: &str) -> String {
    let x = v * scale;
    let s = if (x - x.round()).abs() < 1e-9 { format!("{x:.0}") } else { format!("{x:.2}") };
    if unit.is_empty() { s } else { format!("{s} {unit}") }
}

pub fn lesson_tab_ui(ui: &mut Ui, cx: &LessonUiCtx) -> Vec<LessonEvent> {
    // usability C5: never wider than what is visible. One wide child used to widen the scroll area, so step text and
    // the "Leave lesson" button ran past the dock's right edge.
    let w = visible_width(ui);
    ui.set_max_width(w);
    let mut ev = Vec::new();
    if let Some(run) = cx.run {
        active(ui, cx, run, &mut ev);
    }
    ev
}

/// Below this much room for the step (above Back / Next) nothing is pinned: the card is one scrolling column (M3).
const COMPACT_ROOM: f32 = 520.0;

/// Height kept for the Back / Next row pinned at the bottom of the guide.
const NAV_H: f32 = 44.0;

/// The step's own action is a run (the bench bar's Run triggers the same capture, D9).
pub fn step_runs(run: &LessonRun) -> bool {
    let step = &run.lesson.steps[run.current];
    match &step.body {
        StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. } => true,
        StepBody::Prediction { .. } => run.steps[run.current].answer.is_some() && prediction_observes(step),
        StepBody::Reflection { .. } => super::run::reflection_runs(step),
        StepBody::Narrative { .. } => false,
    }
}

/// Next may be pressed: the step is done (a narrative step once its tasks and its build are).
fn next_enabled(run: &LessonRun) -> bool {
    let st = &run.steps[run.current];
    let narrative = matches!(run.lesson.steps[run.current].body, StepBody::Narrative { .. });
    st.done || (narrative && st.tasks_done.iter().all(|d| *d) && build_ready(run))
}

/// Every build slot and structure goal of the step ticks (true when there are none).
fn build_ready(run: &LessonRun) -> bool {
    run.live_goals.iter().all(|g| g.passed)
}

/// Why Next is not open yet, in the student's words: the first unmet build goal, else the step's action.
fn next_blocked_text(run: &LessonRun) -> String {
    let open = build_goal_texts(run).into_iter().zip(&run.live_goals).find(|(_, g)| !g.passed).map(|(t, _)| t);
    match open {
        Some(t) => format!("{t} first"),
        None => "Finish this step first".to_string(),
    }
}

/// The step has an action that stays pinned above Back / Next.
fn has_action(step: &bionet_lesson::Step) -> bool {
    matches!(step.body, StepBody::Prediction { .. } | StepBody::Manipulation { .. } | StepBody::Challenge { .. } | StepBody::Checkpoint { .. }) || super::run::reflection_runs(step)
}

fn active(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, ev: &mut Vec<LessonEvent>) {
    let t = theme::tokens(ui.ctx());
    let i = run.current;
    let step = &run.lesson.steps[i];
    // one way to a hint: the inline "Need a hint?" under the story (N15)
    ui.label(theme::eyebrow(&format!("STEP {} OF {}", i + 1, run.steps.len()), &t));
    ui.label(theme::title(&step.title));
    ui.add_space(theme::SP_S);
    if let Some(n) = cx.practice_note {
        widgets::callout(ui, Status::Info, &format!("{}{n}", crate::tutorial::avail::PRACTICE_CARD_PREFIX));
    }
    if cx.engine_is_mock {
        widgets::callout(ui, Status::Warning, "Lessons need a real engine. You started BioNet in test mode (--engine mock); start it normally.");
    }
    // the step's action (Run / Lock in) and its latest result stay pinned above Back / Next (D6, T2); the story and
    // the checklist scroll above them. The pinned block's height is last frame's.
    let room = (ui.available_height() - NAV_H).max(160.0);
    // a short card (a 900x600 window) is one scrolling column instead: the action follows the story and its
    // controls, so nothing pinned covers them, and a new result scrolls into view (M3)
    let pinned = has_action(step) && room >= COMPACT_ROOM;
    let pinned_id = egui::Id::unique(("guide_pinned_h", run.entry, i));
    let pinned_h: f32 = if pinned { ui.data(|d| d.get_temp(pinned_id)).unwrap_or(0.0) } else { 0.0 };
    let body_h = (room - pinned_h).max(120.0);
    // the story folds to two lines when the whole card, measured unfolded, does not fit above the pinned block
    let full_id = egui::Id::unique(("guide_full_h", run.entry, i));
    let full_h: Option<f32> = ui.data(|d| d.get_temp(full_id));
    let opened = ui.data(|d| d.get_temp::<bool>(more_id(run))).unwrap_or(false);
    let collapsed = !opened && full_h.is_some_and(|h| h > body_h + 1.0);
    let out = egui::ScrollArea::vertical().id_salt(("guide_step", run.entry, i)).max_height(body_h).auto_shrink([false, false]).show(ui, |ui| {
        if super::brake_refresher::applies(step) {
            super::brake_refresher::ui(ui, &run.lesson.id, &step.id);
        }
        step_story(ui, cx, run, collapsed, ev);
        complete_ui(ui, cx, ev);
        if has_action(step) && !pinned {
            ui.add_space(theme::SP_S);
            let action = ui.scope(|ui| step_action(ui, cx, run, ev)).response;
            show_new_result(ui, run, &action);
        }
        under_the_hood_ui(ui, run);
        if let Some(g) = cx.game {
            crate::game::ui::strip::debrief_skip(ui, g);
        }
        hints_ui(ui, cx, run, ev);
        ui.add_space(theme::SP_L);
        // one folded row for the lesson's summary and its deeper reading (M3)
        egui::CollapsingHeader::new("About this lesson").id_salt(("about_lesson", run.entry)).default_open(false).show(ui, |ui| {
            ui.label(&run.lesson.summary);
            if !run.lesson.learning_goals.is_empty() {
                ui.label(theme::b("You will learn:"));
                for g in &run.lesson.learning_goals {
                    ui.label(format!("\u{2022} {g}"));
                }
            }
            if cx.deeper && ui.link("Go deeper \u{203a}").on_hover_text("The full explanation, with the maths, beside the canvas").clicked() {
                ev.push(LessonEvent::GoDeeper);
            }
        });
    });
    if !collapsed {
        ui.data_mut(|d| d.insert_temp(full_id, out.content_size.y));
    }
    if pinned {
        // under a hairline; it takes what a short story leaves, and at least 45 % of the card (55 % once the story is
        // folded), so a long story's goals and controls keep the rest (DN4)
        let floor = if collapsed { 0.55 } else { 0.45 };
        let pinned_max = (room - full_h.unwrap_or(room) - theme::SP_M).max(floor * room);
        let r = ui.scope(|ui| {
            ui.add_space(theme::SP_S);
            egui::ScrollArea::vertical().id_salt(("guide_action", run.entry, i)).max_height(pinned_max).auto_shrink([false, true]).show(ui, |ui| {
                // a result taller than the block scrolls into view: the verdict, not the Run button above it (L5)
                let action = ui.scope(|ui| step_action(ui, cx, run, ev)).response;
                show_new_result(ui, run, &action);
            });
            ui.add_space(theme::SP_S);
        });
        let top = r.response.rect.top();
        ui.painter().hline(r.response.rect.x_range(), top, egui::Stroke::new(1.0, t.line));
        let h = r.response.rect.height();
        if (h - pinned_h).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(pinned_id, h));
            ui.ctx().request_repaint();
        }
    }
    nav_row(ui, run, ev);
}

/// Scrolls the step's action block (`action`) so its bottom is in view once, when a new result arrives.
fn show_new_result(ui: &Ui, run: &LessonRun, action: &egui::Response) {
    let seen_id = egui::Id::unique(("guide_result_seen", run.entry, run.current));
    let reported = run.steps[run.current].report.is_some();
    if ui.data(|d| d.get_temp::<bool>(seen_id)) != Some(reported) {
        ui.data_mut(|d| d.insert_temp(seen_id, reported));
        if reported {
            action.scroll_to_me(Some(egui::Align::Max));
        }
    }
}

/// Back and Next (Finish on the last step), pinned under the step card. Next carries the accent once it is the
/// step's action.
fn nav_row(ui: &mut Ui, run: &LessonRun, ev: &mut Vec<LessonEvent>) {
    ui.add_space((ui.available_height() - theme::CONTROL_H - 2.0 * theme::SP_M).max(0.0));
    ui.horizontal(|ui| {
        if widgets::button(ui, Kind::Ghost, Some(Icon::ChevronLeft), "Back", run.current > 0).clicked() {
            ev.push(LessonEvent::Back);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let enabled = next_enabled(run);
            let kind = if enabled { Kind::Primary } else { Kind::Secondary };
            let last = run.current + 1 == run.steps.len();
            let r = if last { widgets::button(ui, kind, Some(Icon::Check), "Finish", enabled) } else { widgets::button_trailing(ui, kind, "Next", Icon::ArrowRight, enabled) };
            if r.on_disabled_hover_text(next_blocked_text(run)).clicked() {
                ev.push(LessonEvent::Next);
            }
        });
    });
}

/// "Complete the circuit" on every step that builds, from the first moment (owner request): a quiet button, never
/// the accent.
fn complete_ui(ui: &mut Ui, cx: &LessonUiCtx, ev: &mut Vec<LessonEvent>) {
    if !cx.can_complete {
        return;
    }
    ui.add_space(theme::SP_S);
    if widgets::button_small(ui, Kind::Secondary, None, super::complete::LABEL, true)
        .on_hover_text("Places every part and link that is still missing, so you can run it (Ctrl+Shift+Enter). Undo takes it back.")
        .clicked()
    {
        ev.push(LessonEvent::CompleteCircuit);
    }
}

/// The hint ladder of a challenge step (it used to live on the canvas card): hints one at a time, then the answer.
fn hints_ui(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, ev: &mut Vec<LessonEvent>) {
    let StepBody::Challenge { hints, .. } = &run.lesson.steps[run.current].body else { return };
    let st = &run.steps[run.current];
    for (k, h) in hints.iter().take(st.hints_shown).enumerate() {
        widgets::callout(ui, Status::Info, &format!("Hint {}: {h}", k + 1));
    }
    if st.report.as_ref().is_some_and(|r| r.outcome == Outcome::Passed) {
        return;
    }
    // every free build links the debugging checklist (fix2-learn, Teacher round 2)
    if run.lesson.steps[run.current].free_build.is_some() && ui.link(crate::helpcard::TITLE).clicked() {
        ev.push(LessonEvent::FixCard);
    }
    if st.hints_shown < hints.len() {
        if widgets::button_small(ui, Kind::Ghost, Some(Icon::Help), "Need a hint?", true).clicked() {
            ev.push(LessonEvent::MoreHint);
        }
    } else if cx.has_answer && !cx.answer_offered {
        ui.label(theme::muted("Run your circuit once. If it still does not work, you can see one answer here.", &theme::tokens(ui.ctx())));
    } else if cx.has_answer {
        ui.label(theme::muted("Still stuck? Show the answer, then try the step again on your own.", &theme::tokens(ui.ctx())));
        if widgets::button_small(ui, Kind::Secondary, None, "Show me the answer", true)
            .on_hover_text("Sets the answer for you so you can see how it works. You can still finish the step.")
            .clicked()
        {
            ev.push(LessonEvent::ShowAnswer);
        }
    }
}

/// A value the canvas already shows on the part: a one-cell neuron's Push dial (DN6).
fn on_a_dial(cx: &LessonUiCtx, id: crate::ids::PopId, name: &str) -> bool {
    name == crate::dial::PARAM && cx.model.pops.get(&id).is_some_and(|p| p.size == 1)
}

/// Read-only values of the step that the canvas does not show, each with the part it belongs to
/// ("Neuron A · Push 250 pA").
fn controls_ui(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun) {
    let step = &run.lesson.steps[run.current];
    let mut pops: Vec<(String, String)> = Vec::new();
    for v in step.controls.visible.iter().filter(|v| !step.controls.changeable.iter().any(|c| c.pop == v.pop && c.name == v.name)) {
        let (Some(id), Some((label, scale, unit, _))) = (pop_id(run, &v.pop), pop_param_label(cx, run, &v.pop, &v.name)) else { continue };
        let (Some(cur), Some(p)) = (cx.model.param(id, &v.name), cx.model.pops.get(&id)) else { continue };
        if !on_a_dial(cx, id, &v.name) {
            pops.push((p.name.clone(), format!("{label} {}", value_text(cur, scale, &unit))));
        }
    }
    // the part's name only when the values belong to more than one part
    let named = pops.iter().any(|(n, _)| *n != pops[0].0);
    let mut lines: Vec<String> = pops.into_iter().map(|(n, l)| if named { format!("{n} \u{b7} {l}") } else { l }).collect();
    for v in step.controls.proj_visible.iter().filter(|v| !step.controls.proj_changeable.iter().any(|c| c.proj == v.proj && c.name == v.name)) {
        let Some((label, scale, unit, Some(id))) = proj_label(cx, run, &v.proj, &v.name) else { continue };
        let Some(cur) = super::plan::proj_value(cx.model, id, &v.name) else { continue };
        lines.push(format!("{label}: {}", value_text(cur, scale, &unit)));
    }
    if lines.is_empty() {
        return;
    }
    widgets::section(ui, "IN THIS STEP");
    for l in lines {
        ui.weak(l);
    }
    ui.add_space(theme::SP_M);
}

fn sliders_ui(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, ev: &mut Vec<LessonEvent>) {
    let step = &run.lesson.steps[run.current];
    // a control on a part the student has not built yet waits (no empty "Your controls")
    let any = step.controls.changeable.iter().any(|c| pop_id(run, &c.pop).is_some_and(|id| cx.model.pops.contains_key(&id)))
        || step.controls.proj_changeable.iter().any(|c| run.proj_map.get(&c.proj).is_some_and(|id| cx.model.projs.contains_key(id)));
    if !any {
        return;
    }
    ui.label(crate::theme::b("Your controls"));
    for (pop, name) in &run.reset_controls {
        let (Some(id), Some((label, scale, unit, _))) = (pop_id(run, pop), pop_param_label(cx, run, pop, name)) else { continue };
        let Some(cur) = cx.model.param(id, name) else { continue };
        ui.label(theme::muted(format!("{label} starts at {} in this step.", value_text(cur, scale, &unit)), &theme::tokens(ui.ctx())));
    }
    for c in &step.controls.changeable {
        let (Some(id), Some(ir)) = (pop_id(run, &c.pop), comp_of(cx, run, &c.pop)) else { continue };
        let Some((label, scale, unit, decl)) = pop_param_label(cx, run, &c.pop, &c.name) else { continue };
        let cur = cx.model.param(id, &c.name).unwrap_or(decl.default);
        let mut v = cur * scale;
        ui.horizontal(|ui| {
            let text = if unit.is_empty() { label.clone() } else { format!("{label} ({unit})") };
            let link = ui.link(text);
            let link = match super::text::unit_gloss(&unit) {
                Some(g) => link.on_hover_text(g),
                None => link,
            };
            if link.clicked() {
                ev.push(LessonEvent::OpenDocs(DocsTarget::Param { component: ir.id.clone(), param: c.name.clone() }));
            }
        });
        // a typed number is taken on Enter: taken digit by digit, "1" snapped to the 10 pA step and ate the rest (R11)
        let slider = egui::Slider::new(&mut v, c.min * scale..=c.max * scale).step_by(c.step * scale).update_while_editing(false).suffix(if unit.is_empty() { String::new() } else { format!(" {unit}") });
        // an id of its own: a changed value can add or drop the "starts at" note above, which would move an automatic id
        if ui.push_id(("lesson_control", &c.pop, &c.name), |ui| ui.add(slider)).inner.changed() {
            ev.push(LessonEvent::SetControl(c.pop.clone(), c.name.clone(), v / scale));
        }
    }
    for c in &step.controls.proj_changeable {
        if is_sign_switch(c) {
            sign_switch_ui(ui, cx, run, c, ev);
            continue;
        }
        let Some((label, scale, unit, Some(id))) = proj_label(cx, run, &c.proj, &c.name) else { continue };
        let cur = super::plan::proj_value(cx.model, id, &c.name).unwrap_or(c.min);
        let mut v = cur * scale;
        let l = ui.label(if unit.is_empty() { label } else { format!("{label} ({unit})") });
        if let Some(g) = super::text::unit_gloss(&unit) {
            l.on_hover_text(g);
        }
        let slider = egui::Slider::new(&mut v, c.min * scale..=c.max * scale).step_by(c.step * scale).update_while_editing(false).suffix(if unit.is_empty() { String::new() } else { format!(" {unit}") });
        if ui.push_id(("lesson_proj_control", &c.proj, &c.name), |ui| ui.add(slider)).inner.changed() {
            ev.push(LessonEvent::SetProjControl(c.proj.clone(), c.name.clone(), v / scale));
        }
    }
}

fn experiment_block(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, label: &str, ev: &mut Vec<LessonEvent>) {
    let i = run.current;
    let l = &run.lesson;
    let step = &l.steps[i];
    let run_ms = l.run_ms(step);
    let n_points = step.sweep.as_ref().map(|s| s.points().len());
    let capturing = run.capture.as_ref().is_some_and(|c| c.step == i);
    if capturing {
        let cap = run.capture.as_ref().unwrap();
        let t = match cap.frames.last() {
            Some(bionet_proto::Event::Frame { t_ms, .. }) => *t_ms,
            _ => 0.0,
        };
        let fr = cap.progress() as f32;
        let tk = theme::tokens(ui.ctx());
        ui.horizontal(|ui| {
            gradient_bar(ui, fr, [tk.info, tk.info, tk.info], tk.bg_active);
            let text = match &cap.sweep {
                Some(sw) => format!("Run {} of {}\u{2026}", (sw.index() + 1).min(sw.points.len()), sw.points.len()),
                None => format!("Running\u{2026} {t:.0} / {run_ms:.0} ms"),
            };
            ui.add(egui::Label::new(theme::mono(text).size(12.0)).truncate());
        });
        let speed = cap.speed(cx.bar_speed);
        if speed > 0.0 && speed < cx.bar_speed {
            ui.label(theme::muted(format!("Slow motion: {run_ms:.0} ms takes {:.1} s.", run_ms / speed / 1000.0), &tk));
        }
        ui.horizontal(|ui| {
            if widgets::button_small(ui, Kind::Secondary, Some(Icon::FastForward), "Finish now", true).clicked() {
                ev.push(LessonEvent::FinishNow);
            }
            if widgets::button_small(ui, Kind::Secondary, Some(Icon::Stop), "Stop", true).clicked() {
                ev.push(LessonEvent::StopExperiment);
            }
        });
    } else if step.live.is_some() {
        // a live step runs freely from the moment it opens: no capture button, only a resume while paused (D1)
        if cx.live_running {
            ui.label(theme::muted("It is running now: change the dial and watch. The goal ticks by itself.", &theme::tokens(ui.ctx())));
        } else if widgets::button(ui, Kind::Secondary, Some(Icon::Play), "Run", cx.experiments_allowed).clicked() {
            ev.push(LessonEvent::RunExperiment);
        }
    } else {
        let full = match (label.is_empty(), n_points) {
            (true, _) => String::new(),
            (false, Some(n)) => format!("{label} ({} of {run_ms} ms)", super::text::count(n, "run", "runs")),
            (false, None) => format!("{label} ({run_ms:.0} ms)"),
        };
        // never wider than the guide (DN4): drop the length, then the words
        let text = fitting_label(ui, &[&full, label, "Run"]).to_string();
        // the accent is the first unmet thing (D5): the build first, then Run, then Next
        let kind = if !run.steps[i].done && build_ready(run) && !cx.nothing_drives { Kind::Primary } else { Kind::Secondary };
        if widgets::button(ui, kind, Some(Icon::Play), &text, cx.experiments_allowed).on_disabled_hover_text("The experiment cannot run yet: the engine is still starting, or this lesson needs the full engine. The note at the top of the Reference tab says which.").clicked() {
            ev.push(LessonEvent::RunExperiment);
        }
    }
    if let Some(sw) = step.sweep.as_ref().filter(|sw| sw.compare_voltage) {
        if !capturing {
            match run.results.sweeps.get(&step.id) {
                Some(runs) => voltage_comparison(ui, cx, run, sw, runs),
                None => { ui.label("Run both settings to compare the voltage and spike count."); }
            }
        }
    } else if let Some(sw) = &step.sweep {
        if !capturing {
            let who = match sw.target() {
                bionet_lesson::SweepTarget::Pop(p) => match comp_of(cx, run, p) {
                    Some(ir) => format!("{} ({}) of {p}", friendly_param(&ir.id, &sw.name), sw.name),
                    None => format!("{} of {p}", sw.name),
                },
                bionet_lesson::SweepTarget::Proj(p) => format!("{} of {p}", sw.name),
                bionet_lesson::SweepTarget::Global => sw.name.replace("dt_ms", "the time step dt (ms)"),
            };
            ui.label(theme::muted(format!("One run for each value of {who}: {}.", sw.label.clone().unwrap_or_else(|| "a curve".into())), &theme::tokens(ui.ctx())));
        }
        if let Some(curve) = run.steps[i].report.as_ref().and_then(|r| r.sweep.as_ref()) {
            curve_plot(ui, curve);
        }
    }
    // goals: body conditions, then extended conditions (or the curve conditions of a sweep)
    let marks = BioNetApp::live_marks(run);
    let rep = run.steps[i].report.as_ref();
    let goals = goal_texts(&run.lesson, step);
    let observation = matches!(step.body, StepBody::Prediction { .. });
    let n = goals.len();
    let measured: Vec<Option<Option<f64>>> = match (rep, &step.body) {
        (Some(r), StepBody::Prediction { .. }) => (0..n).map(|k| r.observed.get(k).map(|c| c.measured)).collect(),
        (Some(r), _) if r.conditions.len() >= n => r.conditions[r.conditions.len() - n..].iter().map(|c| Some(c.measured)).collect(),
        _ => vec![None; n],
    };
    let errors: Vec<Option<String>> = match rep {
        Some(r) if !matches!(step.body, StepBody::Prediction { .. }) && r.conditions.len() >= n => r.conditions[r.conditions.len() - n..].iter().map(|c| c.error.clone()).collect(),
        _ => vec![None; n],
    };
    let structure = structure_goal_indices(step);
    for (k, g) in goals.iter().enumerate() {
        if structure.contains(&k) {
            continue; // listed with the live goals (build_goals_ui)
        }
        let mark = marks.get(k).copied().flatten();
        let Some(mut t) = super::text::result_line(g, measured.get(k).cloned().flatten(), observation, mark) else { continue };
        ui.horizontal_wrapped(|ui| {
            // an observation is what happened, not a goal: no tick that could read as "your guess was right"
            if !observation {
                cond_mark(ui, mark, capturing);
            }
            if let Some(Some(e)) = errors.get(k) {
                if g.measure == super::text::Measure::Verdict {
                    t = format!("{t} \u{2014} {e}");
                } else if e.contains("not loaded") {
                    t.push_str(" (the published curve's data file is missing from this installation)");
                }
            }
            ui.label(t);
        });
    }
    // a failed integrity line (e.g. a sweep point with the wrong value) is shown once
    if let Some(r) = rep {
        let integrity = r.conditions.len().saturating_sub(n);
        if let Some(bad) = r.conditions[step.build.len().min(integrity)..integrity].iter().find(|c| !c.passed) {
            widgets::callout(ui, Status::Warning, &format!("The run did not use the step's settings: {}", bad.error.clone().unwrap_or_else(|| bad.description.clone())));
        }
    }
}

fn voltage_comparison(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, sweep: &bionet_lesson::Sweep, runs: &[bionet_lesson::SimResults]) {
    let [first, second] = runs else { return };
    let Some(pop) = sweep.pop.as_deref() else { return };
    let Some((_, scale, unit, _)) = pop_param_label(cx, run, pop, &sweep.name) else { return };
    let trial = |r: &'_ bionet_lesson::SimResults| {
        let label = value_text(r.param(pop, &sweep.name)?, scale, &unit);
        let index = r.probes.iter().position(|p| p.pop == pop && p.state == "v" && p.neuron == 0)?;
        Some((label, index))
    };
    let (Some((label_a, a)), Some((label_b, b))) = (trial(first), trial(second)) else { return };
    super::voltage_pair::plot(ui, [(&label_a, &first.probes[a].samples), (&label_b, &second.probes[b].samples)]);
    ui.label(format!("In {:.0} ms", first.duration_ms));
    ui.columns(2, |columns| {
        for (column, (label, r, index)) in columns.iter_mut().zip([(label_a, first, a), (label_b, second, b)]) {
            column.strong(label);
            column.label(super::text::count(r.spikes.get(pop).map_or(0, Vec::len), "spike", "spikes"));
            if let Some(top) = r.probes[index].samples.iter().map(|s| s.1).reduce(f32::max) {
                column.label(format!("Top: {top:.1} mV"));
            }
        }
    });
}

fn short_num(x: f64) -> String {
    let a = x.abs();
    if a != 0.0 && (a < 0.01 || a >= 1e5) {
        format!("{x:.3e}")
    } else {
        format!("{x:.2}")
    }
}

/// A small painted curve of a sweep: x against the measured y (undefined points left out).
fn curve_plot(ui: &mut Ui, c: &bionet_lesson::SweepReport) {
    let tk = theme::tokens(ui.ctx());
    let pts: Vec<(f64, f64)> = c.x.iter().zip(&c.y).filter_map(|(x, y)| y.map(|y| (*x, y))).collect();
    let w = ui.available_width().clamp(120.0, 360.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 110.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0, tk.bg_sunken);
    let inner = rect.shrink2(egui::vec2(10.0, 14.0));
    if !pts.is_empty() {
        let (x0, x1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.0), b.max(q.0)));
        let (y0, y1) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.1), b.max(q.1)));
        let sx = |x: f64| inner.min.x + if x1 > x0 { ((x - x0) / (x1 - x0)) as f32 * inner.width() } else { inner.width() * 0.5 };
        let sy = |y: f64| inner.max.y - if y1 > y0 { ((y - y0) / (y1 - y0)) as f32 * inner.height() } else { inner.height() * 0.5 };
        let line: Vec<egui::Pos2> = pts.iter().map(|q| egui::pos2(sx(q.0), sy(q.1))).collect();
        p.add(egui::Shape::line(line.clone(), egui::Stroke::new(1.5, tk.accent)));
        for q in line {
            p.circle_filled(q, 2.5, tk.accent);
        }
        let f = egui::FontId::new(10.0, egui::FontFamily::Monospace);
        p.text(rect.left_top() + egui::vec2(4.0, 2.0), egui::Align2::LEFT_TOP, format!("{} \u{2026} {}", short_num(y0), short_num(y1)), f.clone(), tk.text_muted);
        p.text(rect.right_bottom() - egui::vec2(4.0, 2.0), egui::Align2::RIGHT_BOTTOM, format!("x {} \u{2026} {}", short_num(x0), short_num(x1)), f, tk.text_muted);
    }
    ui.label(theme::muted(c.label.clone(), &tk).size(11.0));
}

/// The step's story (D6 order): the text, then YOUR CIRCUIT NEEDS, then the controls. The action is `step_action`.
fn step_story(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, collapsed: bool, ev: &mut Vec<LessonEvent>) {
    let i = run.current;
    let step = &run.lesson.steps[i];
    let st = &run.steps[i];
    match &step.body {
        StepBody::Narrative { text } => {
            if !short_story(ui, run, collapsed, text, false) {
                for p in paragraphs(text) {
                    ui.label(p);
                    ui.add_space(4.0);
                }
                key_words(ui, text);
            }
            build_goals_ui(ui, run, text);
            controls_ui(ui, cx, run);
            if !step.tasks.is_empty() {
                ui.label(crate::theme::b("Try these:"));
                for (k, t) in step.tasks.iter().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        circle_mark(ui, st.tasks_done[k], "", false);
                        ui.label(t.describe());
                    });
                }
                if st.tasks_done.iter().all(|d| *d) && build_ready(run) {
                    widgets::callout(ui, Status::Pass, "Great! Press Next \u{2192}");
                }
            }
        }
        StepBody::Prediction { prompt, answer, .. } => {
            if !short_story(ui, run, collapsed, prompt, false) {
                ui.label(prompt);
                key_words(ui, prompt);
            }
            build_goals_ui(ui, run, prompt);
            controls_ui(ui, cx, run);
            if st.answer.is_none() {
                match answer {
                    Answer::Choice { options, .. } => {
                        for (k, o) in options.iter().enumerate() {
                            if ui.radio(st.draft_choice == Some(k), o).clicked() {
                                ev.push(LessonEvent::Choose(k));
                            }
                        }
                    }
                    Answer::Numeric { unit, .. } => {
                        let mut v = st.draft_numeric;
                        if ui.add(egui::DragValue::new(&mut v).suffix(format!(" {unit}"))).changed() {
                            ev.push(LessonEvent::SetNumeric(v));
                        }
                    }
                }
            }
        }
        StepBody::Manipulation { instruction, expect_params, .. } => {
            if !short_story(ui, run, collapsed, instruction, false) {
                ui.label(instruction);
                key_words(ui, instruction);
            }
            build_goals_ui(ui, run, instruction);
            controls_ui(ui, cx, run);
            sliders_ui(ui, cx, run, ev);
            for p in expect_params {
                let (Some(id), Some((label, scale, unit, decl))) = (pop_id(run, &p.pop), pop_param_label(cx, run, &p.pop, &p.name)) else { continue };
                let cur = cx.model.param(id, &p.name).unwrap_or(decl.default);
                ui.horizontal_wrapped(|ui| {
                    circle_mark(ui, (cur - p.value).abs() <= p.tol, "", false);
                    ui.label(format!("Set {label} to {}", value_text(p.value, scale, &unit)));
                });
            }
            for p in &step.expect_proj {
                let Some((label, scale, unit, Some(id))) = proj_label(cx, run, &p.proj, &p.name) else { continue };
                let cur = super::plan::proj_value(cx.model, id, &p.name).unwrap_or(f64::NAN);
                ui.horizontal_wrapped(|ui| {
                    circle_mark(ui, (cur - p.value).abs() <= p.tol, "", false);
                    ui.label(format!("Set {label} to {}", value_text(p.value, scale, &unit)));
                });
            }
        }
        StepBody::Challenge { goal, .. } => {
            // the story reads in regular weight; only the last paragraph, the thing to do, is bold (Designer §3.3)
            let (story, action) = goal.rsplit_once("\n\n").unwrap_or(("", goal.as_str()));
            if !short_story(ui, run, collapsed, action, true) {
                if !story.is_empty() {
                    ui.label(story);
                }
                ui.label(crate::theme::b(action));
                key_words(ui, goal);
            }
            build_goals_ui(ui, run, goal);
            controls_ui(ui, cx, run);
            sliders_ui(ui, cx, run, ev);
        }
        StepBody::Checkpoint { watch, .. } => {
            if step.build.is_empty() {
                ui.label(super::text::watch_line(watch.as_deref()));
            }
            build_goals_ui(ui, run, "");
            controls_ui(ui, cx, run);
        }
        StepBody::Reflection { prompt, model_answer } => {
            super::choose::choose_ui(ui, step, st, ev);
            ui.label(prompt);
            if let Some([a, b]) = step.transfer.as_ref().and_then(|q| q.voltage_pair.as_ref()) {
                super::voltage_pair::plot(ui, [(&a.label, &a.samples), (&b.label, &b.samples)]);
            }
            key_words(ui, prompt);
            let mut t = st.draft_text.clone();
            if ui.add(egui::TextEdit::multiline(&mut t).hint_text("Type your answer here, in your own words.").desired_rows(4).desired_width(ui.available_width())).changed() {
                ev.push(LessonEvent::SetText(t.clone()));
            }
            if st.answer.is_none() {
                let picked = step.choose.is_none() || st.pick.is_some();
                let tip = if picked { "Type your answer first." } else { super::choose::PICK_FIRST };
                if widgets::button(ui, Kind::Primary, None, "Done", picked && !st.draft_text.trim().is_empty()).on_disabled_hover_text(tip).clicked() {
                    ev.push(LessonEvent::SubmitReflection);
                }
            } else {
                ui.label("One possible answer:");
                ui.label(RichText::new(model_answer).italics());
            }
        }
    }
}

/// The step's action and its latest result, pinned above Back / Next: Lock in my guess, or Run with the goals it
/// grades and what came out.
fn step_action(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, ev: &mut Vec<LessonEvent>) {
    let i = run.current;
    let step = &run.lesson.steps[i];
    let st = &run.steps[i];
    match &step.body {
        StepBody::Prediction { answer, explanation, option_why, .. } => match &st.answer {
            None => {
                let ready = match answer {
                    Answer::Choice { .. } => st.draft_choice.is_some(),
                    Answer::Numeric { .. } => st.numeric_touched,
                };
                if widgets::button(ui, Kind::Primary, None, "Lock in", ready).clicked() {
                    ev.push(LessonEvent::LockGuess);
                }
            }
            Some(given) => {
                let shown = match (given, answer) {
                    (LearnerAnswer::Choice(k), Answer::Choice { options, .. }) => options.get(*k).cloned().unwrap_or_default(),
                    (LearnerAnswer::Numeric(x), Answer::Numeric { unit, .. }) => format!("{x} {unit}"),
                    _ => String::new(),
                };
                let ran = st.report.is_some();
                let observes = prediction_observes(step);
                // a path guess without a run of its own is answered on a later card: no verdict yet
                let later = !observes && run.lesson.id.starts_with(crate::tutorial::data::PATH_PREFIX);
                if later {
                    widgets::callout(ui, Status::Info, &format!("Locked in: {shown}. Find out on the next card."));
                } else {
                    ui.label(format!("Your guess: {shown}"));
                }
                if observes {
                    experiment_block(ui, cx, run, "Run to see", ev);
                }
                if !later && (!observes || ran) {
                    if bionet_lesson::grade_answer(answer, given) {
                        widgets::callout(ui, Status::Pass, "You got it!");
                    } else {
                        // backlog 3: the misconception behind the picked option, when the lesson has one
                        let why = match given {
                            LearnerAnswer::Choice(k) => bionet_lesson::option_why::why_for(option_why, *k),
                            _ => None,
                        };
                        match why {
                            Some(w) => widgets::callout(ui, Status::Info, &format!("Not quite. {w}")),
                            None => widgets::callout(ui, Status::Info, "Not quite. Compare your guess with what we measured."),
                        }
                    }
                }
                if !observes || ran {
                    ui.label(explanation);
                }
            }
        },
        StepBody::Manipulation { explanation, .. } => {
            experiment_block(ui, cx, run, "Run the experiment", ev);
            result_text(ui, st, explanation, false, false, fail_hint(run));
        }
        StepBody::Challenge { explanation, .. } => {
            experiment_block(ui, cx, run, "Run the experiment", ev);
            for plan in run.lesson.steps.iter().filter(|s| s.choose.as_ref().is_some_and(|choice| choice.for_step == step.id)) {
                if let Some(LearnerAnswer::Text(text)) = run.results.answers.get(&plan.id) {
                    ui.label("Your plan");
                    ui.label(text);
                }
            }
            result_text(ui, st, explanation, true, super::complete::builds(step), fail_hint(run));
        }
        StepBody::Checkpoint { on_fail, explanation, .. } => {
            experiment_block(ui, cx, run, "Run the experiment", ev);
            match st.report.as_ref().map(|r| r.outcome) {
                Some(Outcome::Passed) => {
                    ui.label(explanation);
                }
                Some(_) => {
                    widgets::callout(ui, Status::Warning, on_fail);
                }
                None => {}
            }
        }
        StepBody::Reflection { .. } if super::run::reflection_runs(step) => {
            experiment_block(ui, cx, run, "Run the experiment", ev);
            for (name, hz) in &cx.group_rates {
                ui.label(format!("{name}: {} at the end of the run", super::text::value_words(super::text::Measure::Rate { each: false }, *hz)));
            }
        }
        StepBody::Narrative { .. } | StepBody::Reflection { .. } => {}
    }
}

/// The `hint` of the first body goal the last run missed (F19), if the lesson gives one.
fn fail_hint(run: &LessonRun) -> Option<&str> {
    let step = &run.lesson.steps[run.current];
    let conditions = match &step.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } if step.sweep.is_none() => conditions,
        _ => return None,
    };
    let rep = run.steps[run.current].report.as_ref()?;
    let n = goal_texts(&run.lesson, step).len();
    let body = rep.conditions.get(rep.conditions.len().checked_sub(n)?..)?;
    conditions.iter().zip(body).find(|(_, r)| !r.passed).and_then(|(c, _)| c.hint.as_deref())
}

fn result_text(ui: &mut Ui, st: &super::run::StepState, explanation: &str, challenge: bool, builds: bool, hint: Option<&str>) {
    match st.report.as_ref().map(|r| r.outcome) {
        Some(Outcome::Passed) => {
            if challenge && st.answer_shown && builds {
                widgets::callout(ui, Status::Pass, "It works. The app completed this circuit: try building it yourself next.");
            } else if challenge && st.answer_shown {
                widgets::callout(ui, Status::Pass, "Done (with help). Try again on your own later!");
            } else {
                widgets::callout(ui, Status::Pass, "Nice work!");
            }
            ui.label(explanation);
        }
        Some(_) => match hint {
            Some(h) => widgets::callout(ui, Status::Info, &format!("Not yet. {h}")),
            None => widgets::callout(ui, Status::Info, "Not yet. Look at the goals without a tick, change something, and run again."),
        },
        None => {}
    }
}

// ---- Building and student-facing extras (engine lane, redesign E1-E7). Placement and outer styling: shell lane. ----

/// Indices into `goal_texts(step)` of structure conditions (shown with the live goals, not after the run).
fn structure_goal_indices(step: &bionet_lesson::Step) -> Vec<usize> {
    let body = match &step.body {
        StepBody::Manipulation { conditions, .. } | StepBody::Challenge { conditions, .. } | StepBody::Checkpoint { conditions, .. } if step.sweep.is_none() => conditions.len(),
        _ => return vec![],
    };
    step.extra_conditions.iter().enumerate().filter(|(_, c)| c.is_structure()).map(|(k, _)| body + k).collect()
}

/// The texts of the step's build slots and structure conditions, in `run.live_goals` order.
fn build_goal_texts(run: &LessonRun) -> Vec<String> {
    let step = &run.lesson.steps[run.current];
    step.build
        .iter()
        .enumerate()
        .map(|(k, b)| run.live_goals.get(k).map_or_else(|| bionet_lesson::structure::add_goal(&run.lesson, b), |g| g.description.clone()))
        .chain(step.extra_conditions.iter().filter(|c| c.is_structure()).map(|c| super::text::say_xcondition(&run.lesson, c)))
        .collect()
}

/// "YOUR CIRCUIT NEEDS": the step's build slots and structure conditions, ticking live as the student edits; the
/// first unmet one carries the accent ring (D5). A short how-to follows unless the story already says it. The parts
/// themselves are on the shelf under the card. Behaviour goals stay with the step's Run.
fn build_goals_ui(ui: &mut Ui, run: &LessonRun, story: &str) {
    let step = &run.lesson.steps[run.current];
    if !super::structure::has_live_goals(step) {
        return;
    }
    let texts = build_goal_texts(run);
    if texts.is_empty() {
        return;
    }
    widgets::section(ui, "YOUR CIRCUIT NEEDS");
    let first_open = run.live_goals.iter().position(|g| !g.passed);
    for (k, t) in texts.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            circle_mark(ui, run.live_goals.get(k).is_some_and(|g| g.passed), "", first_open == Some(k));
            ui.label(t);
        });
    }
    let open: Vec<&bionet_lesson::BuildSlot> = step.build.iter().zip(&run.live_goals).filter(|(_, g)| !g.passed).map(|(b, _)| b).collect();
    let pops = open.iter().any(|b| matches!(b, bionet_lesson::BuildSlot::Pop(_)));
    let links = open.iter().any(|b| matches!(b, bionet_lesson::BuildSlot::Proj(_)));
    let tip = match (pops, links) {
        (true, true) => Some("Drop the part from the shelf onto its dashed outline, then drag the link along the dashed arrow."),
        (true, false) => Some("Drop the part from the shelf onto its dashed outline."),
        (false, true) => Some("Drag from the dot on the right of one part to the other part, along the dashed arrow."),
        (false, false) => None,
    };
    let said = ["outline", "dashed", "arrow"].iter().any(|w| story.to_lowercase().contains(w));
    if let Some(tip) = tip.filter(|_| !said) {
        ui.label(theme::muted(tip, &theme::tokens(ui.ctx())));
    }
}

/// A projection knob that is the link's sign: `e_rev` limited to exactly 0 and -80 mV (E7).
fn is_sign_switch(c: &bionet_lesson::ProjParamControl) -> bool {
    c.name == "e_rev" && c.min == -80.0 && c.max == 0.0 && c.step >= 80.0
}

/// `Excite | Inhibit` for a sign switch (E7); the value goes through the step's control like a slider's.
fn sign_switch_ui(ui: &mut Ui, cx: &LessonUiCtx, run: &LessonRun, c: &bionet_lesson::ProjParamControl, ev: &mut Vec<LessonEvent>) {
    let Some(&id) = run.proj_map.get(&c.proj) else { return };
    let cur = super::plan::proj_value(cx.model, id, &c.name).unwrap_or(0.0);
    let default = match run.lesson.network.projs.iter().find(|q| q.id == c.proj) {
        Some(q) => format!("Link from {} to {}", run.lesson.pop_name(&q.pre), run.lesson.pop_name(&q.post)),
        None => c.proj.clone(),
    };
    let label = run.lesson.label(&format!("{}.{}", c.proj, c.name)).map_or(default, |l| l.text.clone());
    ui.label(label);
    ui.horizontal(|ui| {
        for (text, v) in [("Excite", 0.0), ("Inhibit", -80.0)] {
            if ui.selectable_label(cur == v, text).clicked() && cur != v {
                ev.push(LessonEvent::SetProjControl(c.proj.clone(), c.name.clone(), v));
            }
        }
    });
}

/// The step's collapsed "Under the hood" text (E6).
fn under_the_hood_ui(ui: &mut Ui, run: &LessonRun) {
    let step = &run.lesson.steps[run.current];
    let Some(text) = step.under_the_hood.as_deref() else { return };
    egui::CollapsingHeader::new("Under the hood").id_salt(("under_the_hood", &step.id)).default_open(false).show(ui, |ui| {
        for p in paragraphs(text) {
            ui.label(p);
        }
    });
}
