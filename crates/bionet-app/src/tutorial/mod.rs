//! The Tutorial in the app (lane L-tutorial-ui; docs/plans/tutorial.md §10, docs/plans/l-tutorial-ui.md).
//!
//! Workspace mode with the course map (left), the Reference reader (first side-dock tab), widgets, math, figure
//! mode, glossary and notes. Tutorial lessons run in learn's lesson runner (filtered to what it can grade, `avail`),
//! through one slot appended to `app.lessons`. The game layer reads `TutorialOut` and `LessonSignal` queues and
//! draws over the course map through `CourseDecor` (docs/plans/game.md §15).
pub mod avail;
pub mod coverage;
pub mod data;
pub mod decor;
pub mod events;
pub mod explain;
pub mod expr;
pub mod figure;
pub mod glossary;
pub mod map;
pub mod math;
pub mod notes;
pub mod progress;
pub mod reader;
#[cfg(feature = "mock")]
pub mod shots;
pub mod practice;
pub mod widgets;

use crate::app::BioNetApp;
use crate::filemenu::PendingAction;
use crate::lesson::LessonEntry;
use crate::sidedock::DockTab;
pub use avail::Availability;
use avail::{GateEnv, Gated, INSTRUMENT_KINDS};
pub use data::{FigureEntry, GlossaryEntry, TutorialData, TutorialManifest};
pub use decor::{CourseDecor, RowDecor, UnitDecor};
pub use events::{LessonSignal, LessonStats, TutorialOut};
use progress::{Debounce, TutorialStore};
use std::collections::{BTreeMap, BTreeSet};

/// Screen width below which the course map collapses to an icon rail (tutorial §10.1).
pub const NARROW_W: f32 = 1100.0;
pub const MAP_W: f32 = 280.0;
pub const RAIL_W: f32 = 44.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MapView {
    #[default]
    Lessons,
    BookMap,
    Glossary,
    Notes,
    Unit(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LeftTab {
    #[default]
    Map,
    Palette,
}

/// Actions produced by the tutorial panels, applied by `apply_actions` with full access to the app.
#[derive(Clone, Debug, PartialEq)]
pub enum TutAction {
    OpenLesson { id: String, step: Option<usize>, from_map: bool },
    Continue,
    GotoStep(String),
    RunStep(String),
    OpenExample(String),
    Reproduce(String),
    SetControl(String, String, f64),
    Highlight(String),
    Glossary(String),
    View(MapView),
    SelectUnit(u32),
    Left(LeftTab),
    ExportNotes,
    ToggleHard(String),
    OpenGameLevel(String),
    SaveFigure(String),
    Out(TutorialOut),
    NextLesson,
    Toggle,
    /// Start the extra lab at this index of `app.lessons` (Progress view, backlog 3).
    StartExtraLab(usize),
}

/// All tutorial state, owned by `BioNetApp`.
pub struct TutorialState {
    pub data: TutorialData,
    /// Short lesson id -> gating result (recomputed when the engine changes).
    pub gated: BTreeMap<String, Gated>,
    /// The engine name the gating was computed for.
    pub gated_for: Option<Option<String>>,
    pub active: bool,
    pub view: MapView,
    pub left: LeftTab,
    pub selected_unit: u32,
    pub search: String,
    /// Lesson shown in the Reference tab (short id).
    pub reader_lesson: Option<String>,
    /// Anchor to scroll the reader to on the next frame.
    pub scroll_to: Option<String>,
    /// Page to scroll to (first `:::book` range containing it).
    pub scroll_page: Option<u32>,
    /// (lesson id, step index) last seen, to follow the runner.
    pub follow: Option<(String, usize)>,
    pub saved_dock: Option<DockTab>,
    pub store: TutorialStore,
    pub store_path: Option<std::path::PathBuf>,
    pub debounce: Debounce,
    pub out: Vec<TutorialOut>,
    pub signals: Vec<LessonSignal>,
    pub watcher: events::LessonWatcher,
    /// Set by the game layer (docs/plans/game.md §15.1).
    pub decor: Option<CourseDecor>,
    /// (lesson, widget id) -> state.
    pub widgets: BTreeMap<String, BTreeMap<String, widgets::WidgetState>>,
    /// Equations with an open Explain card (key = lesson + equation key) and their slider values.
    pub explain: BTreeMap<String, explain::ExplainState>,
    pub fits: BTreeMap<String, figure::Fit>,
    pub glossary_open: Option<String>,
    pub viewed_figures: BTreeSet<String>,
    /// Number of builtin lessons in `app.lessons`; the tutorial slot is at this index.
    pub n_builtin: usize,
    /// Short id of the lesson in the slot.
    pub slot: Option<String>,
    pub figure_book_units: bool,
    pub notes_draft: BTreeMap<String, String>,
    pub example_titles: BTreeMap<String, String>,
    pub last_tick_s: f64,
    /// (step id, figure) whose finished run should be compared with the book.
    pub pending_fit_step: Option<(String, String)>,
    /// Parsed reader pages by lesson.
    pub reader_cache: BTreeMap<String, std::sync::Arc<Vec<reader::Node>>>,
    /// Narrow window: the map is shown expanded instead of the rail.
    pub rail_expanded: bool,
}

impl Default for TutorialState {
    fn default() -> Self {
        TutorialState::with_data(TutorialData::default())
    }
}

impl TutorialState {
    pub fn with_data(data: TutorialData) -> Self {
        glossary::publish(&data.glossary);
        let example_titles = crate::examples::load_examples().into_iter().map(|e| (e.slug.clone(), e.meta.title.clone())).collect();
        TutorialState {
            data,
            gated: BTreeMap::new(),
            gated_for: None,
            active: false,
            view: MapView::Lessons,
            left: LeftTab::Map,
            selected_unit: 0,
            search: String::new(),
            reader_lesson: None,
            scroll_to: None,
            scroll_page: None,
            follow: None,
            saved_dock: None,
            store: TutorialStore::default(),
            store_path: None,
            debounce: Debounce::default(),
            out: Vec::new(),
            signals: Vec::new(),
            watcher: events::LessonWatcher::default(),
            decor: None,
            widgets: BTreeMap::new(),
            explain: BTreeMap::new(),
            fits: BTreeMap::new(),
            glossary_open: None,
            viewed_figures: BTreeSet::new(),
            n_builtin: 0,
            slot: None,
            figure_book_units: false,
            notes_draft: BTreeMap::new(),
            example_titles,
            last_tick_s: 0.0,
            pending_fit_step: None,
            reader_cache: BTreeMap::new(),
            rail_expanded: false,
        }
    }

    /// Embedded data (or `$BIONET_TUTORIAL_DIR`).
    pub fn load() -> Self {
        TutorialState::with_data(TutorialData::load())
    }

    pub fn regate(&mut self, catalog: &crate::catalog::Catalog, engine_name: Option<&str>) {
        let env = GateEnv { catalog, instruments: &INSTRUMENT_KINDS, julia: julia_engine(engine_name) };
        self.gated = self.data.lessons.iter().map(|(id, f)| (id.clone(), avail::with_practice(avail::gate(f, &env), self.data.practice.get(id).map(|s| s.as_str()), f, &env))).collect();
        self.gated_for = Some(engine_name.map(String::from));
    }

    pub fn availability(&self, id: &str, engine_name: Option<&str>) -> Availability {
        self.gated.get(data::short_id(id)).map_or(Availability::ComingSoon, |g| g.availability(julia_engine(engine_name)))
    }

    /// Completed lessons (short ids) from learn's progress.
    pub fn done_set(&self, progress: &crate::storage::Progress) -> BTreeSet<String> {
        self.data.manifest.lessons().filter(|(_, l)| progress.lessons.get(&data::full_id(&l.id)).is_some_and(|p| p.completed)).map(|(_, l)| l.id.clone()).collect()
    }

    /// The lesson after `id`: the next entry on the main path for path lessons, else the next course lesson.
    pub fn next_lesson(&self, id: &str) -> Option<String> {
        if self.data.path.entry(id).is_some() {
            return self.data.path.next_after(id).map(|e| e.id.clone());
        }
        let pos = self.data.manifest.position(id)?;
        self.data.manifest.lessons().nth(pos + 1).map(|(_, l)| l.id.clone())
    }

    fn touch(&mut self, now: f64) {
        self.debounce.touch(now);
    }

    pub fn widget_states(&mut self, lesson: &str) -> &mut BTreeMap<String, widgets::WidgetState> {
        self.widgets.entry(lesson.to_string()).or_default()
    }
}

/// True when the engine runs `engine: julia` lessons (anything but the practice engine and the mock).
pub fn julia_engine(engine_name: Option<&str>) -> bool {
    !matches!(engine_name, Some("bionet-ref") | Some("mock"))
}

/// Short id of the tutorial (course or path) lesson that is running, if any.
pub fn running_tutorial(app: &BioNetApp) -> Option<String> {
    let run = app.lesson.as_ref()?;
    data::tutorial_short(&run.lesson.id).map(String::from)
}

/// The `note` of the practice version the running lesson plays, if it plays one (backlog 3).
pub fn practice_note(app: &BioNetApp) -> Option<String> {
    let id = running_tutorial(app)?;
    app.tutorial.gated.get(&id).filter(|g| g.practice).and_then(|g| g.practice_note.clone())
}

/// Experiments of the running lesson may start (Julia lessons never on bionet-ref, NEEDS LF3).
pub fn experiments_allowed(app: &BioNetApp) -> bool {
    app.lesson.as_ref().is_none_or(|r| avail::engine_allows(&r.lesson, app.content_engine()))
}

// ---------------------------------------------------------------- open API (game.md §15.3)

/// Open a tutorial lesson (and the workspace). `step` = 0-based index into the playable lesson.
pub fn open_lesson(app: &mut BioNetApp, id: &str, step: Option<usize>) {
    open_lesson_from(app, id, step, false);
}

fn open_lesson_from(app: &mut BioNetApp, id: &str, step: Option<usize>, from_map: bool) {
    app.request(PendingAction::TutorialLesson { id: id.to_string(), step, from_map });
}

pub(crate) fn open_lesson_now(app: &mut BioNetApp, id: &str, step: Option<usize>, from_map: bool) {
    let short = data::short_id(id).to_string();
    ensure_gated(app);
    set_active(app, true);
    app.tutorial.reader_lesson = Some(short.clone());
    app.tutorial.scroll_to = None;
    app.tutorial.out.push(TutorialOut::LessonOpened { lesson: short.clone(), from_map });
    app.tutorial.out.push(TutorialOut::ReferenceOpened { lesson: short.clone(), anchor: None });
    let lesson = app.tutorial.gated.get(&short).and_then(|g| g.lesson.clone());
    let Some(lesson) = lesson else {
        app.show_dock_tab(DockTab::Reference);
        app.toast("This lesson arrives in a later update. You can read about it now.");
        return;
    };
    let n = app.tutorial.n_builtin;
    app.lessons.truncate(n);
    let number = app.tutorial.data.manifest.lesson(&short).map_or(1, |(_, l)| l.number().max(1));
    app.lessons.push(LessonEntry { dir: format!("tutorial/{short}"), number, lesson: Ok(lesson) });
    app.tutorial.slot = Some(short.clone());
    if app.lesson.is_some() {
        app.leave_lesson();
    }
    app.perform(PendingAction::StartLesson(n));
    if app.lesson.as_ref().is_some_and(|r| r.entry == n) {
        if let Some(i) = step.filter(|i| *i > 0) {
            let max = app.lesson.as_ref().map_or(0, |r| r.steps.len().saturating_sub(1));
            let i = i.min(max);
            app.debug_mark_done_until(i);
            app.lesson_goto(i);
        }
        let rec = app.tutorial.store.lesson_mut(&short);
        if rec.state == progress::LessonState::NotStarted {
            rec.state = progress::LessonState::Started;
        }
        let now = app.now_s;
        app.tutorial.touch(now);
    }
}

/// Show the Reference for `lesson`, scrolled to `anchor` or to the section that contains `page`.
pub fn open_reference(app: &mut BioNetApp, lesson: &str, anchor: Option<&str>, page: Option<u32>) {
    set_active(app, true);
    let short = data::short_id(lesson).to_string();
    app.tutorial.reader_lesson = Some(short.clone());
    app.tutorial.scroll_to = anchor.map(String::from);
    app.tutorial.scroll_page = page;
    app.show_dock_tab(DockTab::Reference);
    app.open_bench();
    app.tutorial.out.push(TutorialOut::ReferenceOpened { lesson: short, anchor: anchor.map(String::from) });
}

/// Open the lesson that re-creates `figure` at its step (or the figure's example network).
pub fn open_figure(app: &mut BioNetApp, figure: &str) {
    let fig = app.tutorial.data.figure(figure).cloned();
    let Some(fig) = fig else {
        app.toast(format!("Figure {figure} is not in the course yet."));
        return;
    };
    app.tutorial.out.push(TutorialOut::FigureViewed { figure: fig.figure.clone() });
    if let Some(t) = fig.targets.first() {
        let short = data::short_id(&t.lesson).to_string();
        let step = figure_step(app, &short, &fig.figure);
        open_lesson(app, &short, step);
        if let Some(a) = step.and_then(|i| step_anchor(app, &short, i)) {
            app.tutorial.scroll_to = Some(a);
        }
    } else if let Some(ex) = fig.example.clone() {
        apply_actions(app, vec![TutAction::OpenExample(ex)]);
    }
}

pub fn lesson_availability(app: &BioNetApp, id: &str) -> Availability {
    app.tutorial.availability(id, app.content_engine())
}

pub fn glossary_terms(app: &BioNetApp) -> &[GlossaryEntry] {
    &app.tutorial.data.glossary.terms
}

pub fn figures(app: &BioNetApp) -> &[FigureEntry] {
    &app.tutorial.data.figures.figures
}

pub fn manifest(app: &BioNetApp) -> &TutorialManifest {
    &app.tutorial.data.manifest
}

pub fn next_lesson(app: &BioNetApp, id: &str) -> Option<String> {
    app.tutorial.next_lesson(id)
}

/// Index (in the playable lesson) of the first step that lists `figure` in its meta.
fn figure_step(app: &BioNetApp, short: &str, figure: &str) -> Option<usize> {
    let meta = app.tutorial.data.meta(short)?;
    let lesson = app.tutorial.gated.get(short)?.lesson.as_ref()?;
    let base = figure.trim_end_matches(|c: char| c.is_ascii_lowercase());
    lesson.steps.iter().position(|s| meta.steps.get(&s.id).is_some_and(|m| m.figures.iter().any(|f| f == figure || f == base)))
}

fn step_anchor(app: &BioNetApp, short: &str, i: usize) -> Option<String> {
    let lesson = app.tutorial.gated.get(short)?.lesson.as_ref()?;
    let id = &lesson.steps.get(i)?.id;
    app.tutorial.data.meta(short)?.steps.get(id)?.reader_anchor.clone()
}

/// Turn the course data on or off (reader lesson, gating, the progress store). The bench no longer has a Learn
/// workspace: this never changes `app.workspace` (D2).
pub fn set_active(app: &mut BioNetApp, on: bool) {
    if app.tutorial.active == on {
        return;
    }
    app.tutorial.active = on;
    if on {
        app.tutorial.saved_dock = Some(app.dock_tab);
        if app.tutorial.reader_lesson.is_none() {
            app.tutorial.reader_lesson = app.tutorial.store.last.as_ref().map(|l| l.lesson.clone()).or_else(|| app.tutorial.data.manifest.lessons().next().map(|(_, l)| l.id.clone()));
        }
        ensure_gated(app);
    } else {
        if app.dock_tab == DockTab::Reference {
            app.dock_tab = app.tutorial.saved_dock.filter(|d| *d != DockTab::Reference).unwrap_or(DockTab::Inspector);
        }
        let p = app.tutorial.store_path.clone();
        app.tutorial.store.save(p.as_deref());
    }
}

fn ensure_gated(app: &mut BioNetApp) {
    let name = app.content_engine().map(String::from);
    if app.tutorial.gated_for.as_ref() != Some(&name) {
        let st = &mut app.tutorial;
        st.regate(&app.catalog, name.as_deref());
    }
}

/// Once per frame, after `lesson_tick`: slot housekeeping, runner observation, availability, store writes.
pub fn tick(app: &mut BioNetApp) {
    let now = app.now_s;
    ensure_gated(app);
    // drop the slot when no tutorial lesson runs (keep it while a start is pending)
    let n = app.tutorial.n_builtin;
    let pending_slot = matches!(app.pending, Some(PendingAction::StartLesson(i)) if i == n);
    if app.lesson.as_ref().is_none_or(|r| r.entry != n) && !pending_slot && app.lessons.len() > n {
        app.lessons.truncate(n);
        app.tutorial.slot = None;
    }
    // observe the runner
    let sigs = app.tutorial.watcher.observe(app.lesson.as_ref(), now);
    for s in &sigs {
        record_signal(&mut app.tutorial, s, now);
    }
    // figure mode: compare finished runs of figure steps with the book
    for s in &sigs {
        if let LessonSignal::ExperimentFinished { lesson, step, .. } = s {
            let Some(short) = data::tutorial_short(lesson) else { continue };
            let mut figs: Vec<String> = app.tutorial.data.meta(short).and_then(|m| m.steps.get(step)).map(|m| m.figures.clone()).unwrap_or_default();
            if let Some((ps, pf)) = app.tutorial.pending_fit_step.take() {
                if &ps == step && !figs.contains(&pf) {
                    figs.push(pf);
                }
            }
            for f in figs {
                if app.tutorial.data.figure(&f).is_some_and(|e| !e.csv.is_empty()) {
                    figure::fit_now(app, &f, Some(step));
                }
            }
        }
    }
    app.tutorial.signals.extend(sigs);
    // follow the current step in the reader
    if let Some(short) = running_tutorial(app) {
        let cur = app.lesson.as_ref().map_or(0, |r| r.current);
        if app.tutorial.follow.as_ref() != Some(&(short.clone(), cur)) {
            app.tutorial.follow = Some((short.clone(), cur));
            if app.tutorial.reader_lesson.as_deref() == Some(short.as_str()) || app.tutorial.reader_lesson.is_none() {
                app.tutorial.reader_lesson = Some(short.clone());
                let step_id = app.lesson.as_ref().map(|r| r.lesson.steps[cur].id.clone());
                if let Some(a) = step_id.and_then(|s| app.tutorial.data.meta(&short).and_then(|m| m.steps.get(&s)).and_then(|m| m.reader_anchor.clone())) {
                    app.tutorial.scroll_to = Some(a);
                }
            }
        }
        let dt = (now - app.tutorial.last_tick_s).clamp(0.0, 1.0);
        app.tutorial.store.lesson_mut(&short).seconds += dt;
    } else {
        app.tutorial.follow = None;
    }
    app.tutorial.last_tick_s = now;
    if app.tutorial.debounce.due(now) {
        let p = app.tutorial.store_path.clone();
        app.tutorial.store.save(p.as_deref());
        app.tutorial.debounce.written(now);
    }
    // the outbound queues are bounded until a consumer (the game layer) drains them
    let cap = 256;
    if app.tutorial.out.len() > cap {
        let k = app.tutorial.out.len() - cap;
        app.tutorial.out.drain(..k);
    }
    if app.tutorial.signals.len() > cap {
        let k = app.tutorial.signals.len() - cap;
        app.tutorial.signals.drain(..k);
    }
}

fn record_signal(st: &mut TutorialState, s: &LessonSignal, now: f64) {
    let short = |l: &str| data::tutorial_short(l).map(String::from);
    match s {
        LessonSignal::StepEntered { lesson, step } => {
            if let Some(id) = short(lesson) {
                st.store.lesson_mut(&id).last_step = Some(step.clone());
                st.store.last = Some(progress::LastPlace { lesson: id, step: Some(step.clone()) });
                st.touch(now);
            }
        }
        LessonSignal::PredictionGraded { lesson, correct, .. } => {
            if let Some(id) = short(lesson) {
                let r = st.store.lesson_mut(&id);
                r.predictions_total += 1;
                r.predictions_right += *correct as u32;
                st.touch(now);
            }
        }
        LessonSignal::StepDone { lesson, .. } => {
            if let Some(id) = short(lesson) {
                st.store.lesson_mut(&id).steps_done += 1;
                st.touch(now);
            }
        }
        LessonSignal::LessonCompleted { lesson, .. } => {
            if let Some(id) = short(lesson) {
                st.store.lesson_mut(&id).state = progress::LessonState::Done;
                st.touch(now);
            }
        }
        LessonSignal::QuizAnswered { lesson, correct, .. } => {
            if let Some(id) = short(lesson) {
                st.store.lesson_mut(&id).quiz_score += *correct as u32;
                st.touch(now);
            }
        }
        _ => {}
    }
}

/// Apply panel actions.
pub fn apply_actions(app: &mut BioNetApp, actions: Vec<TutAction>) {
    for a in actions {
        match a {
            TutAction::OpenLesson { id, step, from_map } => open_lesson_from(app, &id, step, from_map),
            TutAction::Continue => {
                let last = app.tutorial.store.last.clone();
                match last {
                    Some(l) => {
                        let step = app.tutorial.gated.get(&l.lesson).and_then(|g| g.lesson.as_ref()).and_then(|les| l.step.as_ref().and_then(|s| les.steps.iter().position(|x| &x.id == s)));
                        open_lesson_from(app, &l.lesson, step, true);
                    }
                    None => {
                        let first = app.tutorial.data.manifest.lessons().next().map(|(_, l)| l.id.clone());
                        if let Some(f) = first {
                            open_lesson_from(app, &f, None, true);
                        }
                    }
                }
            }
            TutAction::GotoStep(sid) => {
                let i = app.lesson.as_ref().and_then(|r| r.lesson.steps.iter().position(|s| s.id == sid));
                match i {
                    Some(i) => {
                        let reachable = app.lesson.as_ref().is_some_and(|r| i <= r.first_not_done());
                        if reachable {
                            app.lesson_goto(i);
                        } else {
                            app.toast("Finish the steps before this one first.");
                        }
                    }
                    None => {
                        if let Some(l) = app.tutorial.reader_lesson.clone() {
                            if running_tutorial(app).as_deref() != Some(l.as_str()) {
                                open_lesson(app, &l, None);
                            } else {
                                app.toast("This part arrives in a later update.");
                            }
                        }
                    }
                }
            }
            TutAction::RunStep(sid) => {
                apply_actions(app, vec![TutAction::GotoStep(sid.clone())]);
                if app.lesson.as_ref().is_some_and(|r| r.lesson.steps.get(r.current).is_some_and(|s| s.id == sid)) {
                    if experiments_allowed(app) {
                        app.start_experiment(false);
                    } else {
                        app.toast(avail::READ_ONLY_TOAST);
                    }
                }
            }
            TutAction::OpenExample(slug) => {
                if let Some(i) = app.examples.iter().position(|e| e.slug == slug) {
                    app.request(PendingAction::OpenExample(i));
                } else {
                    app.toast(format!("The example {slug} arrives in a later update."));
                }
            }
            TutAction::Reproduce(fig) => figure::reproduce(app, &fig),
            TutAction::SetControl(p, n, v) => app.set_lesson_control(&p, &n, v),
            TutAction::Highlight(pop) => {
                let id = app.lesson.as_ref().and_then(|r| r.pop_map.get(&pop).copied());
                if let Some(id) = id {
                    app.highlight = Some((crate::problems::Target::Pop(id), app.now_s + 2.5));
                } else {
                    app.toast("Open the lesson to see this in the simulation.");
                }
            }
            TutAction::Glossary(term) => {
                app.tutorial.glossary_open = Some(term.clone());
                app.tutorial.view = MapView::Glossary;
                app.tutorial.left = LeftTab::Map;
                set_active(app, true);
                if app.lesson.is_none() {
                    app.go_home();
                }
                app.tutorial.out.push(TutorialOut::GlossaryOpened { term });
            }
            TutAction::View(v) => {
                app.tutorial.view = v;
                app.tutorial.left = LeftTab::Map;
                if let MapView::Unit(u) = v {
                    app.tutorial.selected_unit = u;
                }
            }
            TutAction::Left(l) => app.tutorial.left = l,
            TutAction::SelectUnit(u) => app.tutorial.selected_unit = u,
            TutAction::ExportNotes => {
                let ex = progress::export_notes_with(&app.tutorial.store, &app.tutorial.data.manifest, Some(&app.tutorial.data));
                match app.paths.docs.clone() {
                    Some(d) if !ex.is_empty() => {
                        let written = progress::write_notes(&d.join("notes"), &ex);
                        app.toast(format!("Saved {} to {}", crate::lesson::text::count(written.len(), "note file", "note files"), d.join("notes").display()));
                    }
                    Some(_) => app.toast("You have no notes yet."),
                    None => app.toast("Notes can be exported when BioNet runs with a documents folder."),
                }
            }
            TutAction::ToggleHard(step) => {
                if let Some(l) = app.tutorial.reader_lesson.clone() {
                    app.tutorial.store.toggle_hard(&l, &step);
                    let now = app.now_s;
                    app.tutorial.touch(now);
                }
            }
            TutAction::OpenGameLevel(id) => app.tutorial.out.push(TutorialOut::OpenGameLevel(id)),
            TutAction::SaveFigure(fig) => figure::save_figure(app, &fig),
            TutAction::Out(o) => app.tutorial.out.push(o),
            TutAction::NextLesson => {
                let cur = running_tutorial(app).or_else(|| app.tutorial.reader_lesson.clone());
                if let Some(next) = cur.and_then(|c| app.tutorial.next_lesson(&c)) {
                    open_lesson(app, &next, None);
                }
            }
            TutAction::Toggle => {
                let on = !app.tutorial.active;
                set_active(app, on);
            }
            TutAction::StartExtraLab(i) => app.request(crate::filemenu::PendingAction::StartLesson(i)),
        }
    }
}

/// Headless helpers (feature mock, game.md §15.7).
#[cfg(feature = "mock")]
pub fn debug_open_tutorial(app: &mut BioNetApp) {
    set_active(app, true);
    app.go_home();
}

#[cfg(feature = "mock")]
pub fn debug_open_lesson(app: &mut BioNetApp, id: &str) {
    open_lesson(app, id, None);
}

impl BioNetApp {
    /// Drain the tutorial's outbound events (the game layer forwards them, game.md §14.4).
    pub fn take_tutorial_out(&mut self) -> Vec<TutorialOut> {
        std::mem::take(&mut self.tutorial.out)
    }
    /// Drain the lesson-runner signals (lesson started, step done, prediction graded, ...).
    pub fn take_lesson_signals(&mut self) -> Vec<LessonSignal> {
        std::mem::take(&mut self.tutorial.signals)
    }
}
