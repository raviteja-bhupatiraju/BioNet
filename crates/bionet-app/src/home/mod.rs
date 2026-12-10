//! Home: the launch screen (redesign spec §3.1). One hero card (Start, or Continue for a returning student), then
//! the Path, Challenges, My networks, Explore and the Textbook track. Everything opens on the bench.
//!
//! `home_ui` draws and returns at most one `HomeAction`; `apply` performs it with full access to the app.
pub mod progress;
#[cfg(feature = "mock")]
pub mod shots;
pub mod view;

use crate::app::BioNetApp;
use crate::mynetworks::{MyNetwork, Store, TEMPLATES};
use crate::tutorial::data::{path_full_id, PathKind, PathManifest};
use crate::tutorial::progress::LessonState;
use crate::tutorial::TutAction;
pub use progress::{EntryState, Mark, PathProgress};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
pub use view::home_ui;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeTab {
    #[default]
    Path,
    Challenges,
    MyNetworks,
    Explore,
    Textbook,
}

impl HomeTab {
    pub const ALL: [HomeTab; 5] = [HomeTab::Path, HomeTab::Challenges, HomeTab::MyNetworks, HomeTab::Explore, HomeTab::Textbook];
    pub fn label(self) -> &'static str {
        match self {
            HomeTab::Path => "Path",
            HomeTab::Challenges => "Challenges",
            HomeTab::MyNetworks => "My networks",
            HomeTab::Explore => "Explore",
            HomeTab::Textbook => "Textbook track",
        }
    }
}

/// Short ids of the saved work snapshots in `dir`.
fn work_ids(dir: &std::path::Path) -> std::collections::BTreeSet<String> {
    std::fs::read_dir(dir).map(|rd| rd.filter_map(|e| e.ok()?.file_name().to_string_lossy().strip_suffix(crate::handin::EXT).map(String::from)).collect()).unwrap_or_default()
}

/// Remembered across starts (`<config>/home.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomePrefs {
    /// Projector mode is on: the theme and text size to go back to.
    pub projector: Option<(crate::theme::ThemeChoice, f32)>,
    /// Projector mode is on: the plot text size to go back to.
    pub projector_plot: Option<crate::settings::PlotTextSize>,
    /// "Keep your progress under a name?" was answered (a name given or "Not now").
    pub name_answered: bool,
    pub tab: HomeTab,
}

/// The name card's fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NameDraft {
    pub nickname: String,
    pub class_code: String,
    pub focused: bool,
    /// "Have a class code?" was clicked: the class code field shows.
    pub class_open: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HomeState {
    pub tab: HomeTab,
    pub prefs: HomePrefs,
    pub prefs_path: Option<PathBuf>,
    /// The name card was opened on purpose (avatar menu or the lesson's end card).
    pub name_draft: Option<NameDraft>,
    pub explore: crate::examples::GalleryFilter,
    /// Explore lists every topic chip, not only the eight biggest.
    pub more_topics: bool,
    /// (network file, new title) while a My networks card is being renamed.
    pub renaming: Option<(PathBuf, String)>,
    pub store: Store,
    /// Signature of the last snapshot of a running challenge or project (`handin::tick`).
    pub work_snapshot: Option<u64>,
    /// A challenge or the project (short id) whose saved work goes back on the bench once it has opened.
    pub restore_work: Option<String>,
    /// (lesson id, control values) of the last passing run of a challenge step: what a hand-in keeps.
    pub passing_controls: Option<(String, bionet_lesson::Overrides)>,
    /// (lesson id, report signature, network) when a step where the student builds last passed: the design a
    /// hand-in keeps, whatever the test step changed afterwards (Teacher T5).
    pub passing_design: Option<(String, u64, serde_json::Value)>,
    /// (lesson id, checks) of the saved work put back on reopen: steps that passed in an earlier session.
    pub restored_checks: Option<(String, Vec<crate::handin::CheckLine>)>,
    /// Hand-in files the Teacher view opened, and the one shown.
    pub handins: Vec<(PathBuf, crate::handin::HandIn)>,
    pub handin_shown: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HomeAction {
    Tab(HomeTab),
    /// The hero: Start (first lesson) or Continue (where the student left off).
    Continue,
    /// A path lesson, challenge or the project (entry id).
    OpenEntry(String),
    /// "Open the bench and build": an empty My network.
    OpenBench,
    /// New from template (index into `TEMPLATES`), or empty with None.
    NewNetwork(Option<usize>),
    OpenNetwork(PathBuf),
    StartRename(PathBuf, String),
    Rename(PathBuf, String),
    CancelRename,
    DeleteNetwork(PathBuf),
    OpenExample(usize),
    Explore(crate::examples::GalleryFilter),
    Tutorial(Vec<TutAction>),
    Profile,
    TeacherView,
    TeacherGuide,
    StudentGuide,
    SetTheme(crate::theme::ThemeChoice),
    AskName,
    SaveName(NameDraft),
    DismissName,
    /// "Hand in my work" for a challenge or the project (short id), from its saved work.
    HandIn(String),
    Projector(bool),
    Settings,
    /// Show the eight biggest topics on Explore, or all of them.
    MoreTopics(bool),
}

/// Everything `home_ui` reads (borrowed from the app for one frame).
pub struct HomeCtx<'a> {
    pub path: &'a PathManifest,
    pub progress: &'a PathProgress,
    /// The entry the hero's Continue opens.
    pub continue_to: Option<&'a str>,
    pub examples: &'a [crate::examples::ExampleEntry],
    pub networks: &'a [MyNetwork],
    /// Path of the network on the bench (shown first and marked "On the bench").
    pub bench_network: Option<&'a std::path::Path>,
    pub nickname: &'a str,
    pub avatar_color: u8,
    /// The "Keep your progress under a name?" card is shown.
    pub name_due: bool,
    pub can_keep_networks: bool,
    /// Path entries with saved work to hand in.
    pub work: &'a std::collections::BTreeSet<String>,
    /// The stage the teacher highlighted for the class.
    pub highlight_stage: Option<&'a str>,
    pub projector: bool,
    /// Textbook lessons that open as reading (the full engine is not running).
    pub reading: usize,
    /// The full engine runs (every example opens); not yet while an engine is still starting.
    pub full_engine: bool,
    /// ⚙ Settings on Home itself (the system window frame leaves no title row to put it in).
    pub settings_button: bool,
    pub theme: crate::theme::ThemeChoice,
    pub now_s: f64,
    pub reduce_motion: bool,
    /// The course map of the Textbook track (today's map, unchanged).
    pub textbook: &'a mut dyn FnMut(&mut egui::Ui) -> Vec<TutAction>,
}

/// A nickname the student has not chosen (the silent first profile is "Me").
pub fn is_default_name(n: &str) -> bool {
    let n = n.trim();
    n.is_empty() || n == "Me"
}

pub fn path_progress(app: &BioNetApp) -> PathProgress {
    let path = &app.tutorial.data.path;
    let done = |id: &str| app.progress.lessons.get(&path_full_id(id)).is_some_and(|p| p.completed);
    let started = |id: &str| app.tutorial.store.lessons.get(id).is_some_and(|r| r.state != LessonState::NotStarted);
    let avail = |id: &str| app.tutorial.availability(id, app.content_engine());
    let resume = app.tutorial.store.last.as_ref().map(|l| l.lesson.as_str()).filter(|id| resumable(app, path, id, &done));
    progress::compute(path, resume, done, started, avail)
}

/// The last opened entry is where Continue goes while it is not finished: a lesson, or a challenge or the project
/// the student worked on (a peek leaves no saved work, so it does not count).
fn resumable(app: &BioNetApp, path: &PathManifest, id: &str, done: &impl Fn(&str) -> bool) -> bool {
    let Some((_, e)) = path.entry(id) else { return false };
    !done(id) && (e.kind == PathKind::Lesson || app.home.store.work.contains(id) || app.home.store.cache.is_none() && app.saved_work(id).is_some())
}

/// True when Home should ask "Keep your progress under a name?": the first path lesson is done, no name was
/// given and the question was not answered yet (it replaces the old Welcome card, redesign §3.1).
pub fn ask_name_due(app: &BioNetApp, p: &PathProgress) -> bool {
    if app.home.name_draft.is_some() {
        return true;
    }
    let first = app.tutorial.data.path.walk().next().map(|e| e.id.clone());
    !app.home.prefs.name_answered && is_default_name(&app.game.core.profile.nickname) && first.is_some_and(|f| p.done(&f))
}

/// Show Home (the bench bar's Home button). The open My network is kept first, so nothing is lost.
pub fn show_home(app: &mut BioNetApp) {
    app.save_my_network_now();
    app.screen = crate::app::Screen::Home;
    app.home.store.cache = None;
}

/// Open the name card on Home (e.g. from the end card of lesson 1.1).
pub fn open_name_prompt(app: &mut BioNetApp) {
    app.go_home();
    app.home.store.cache = None;
    app.home.name_draft = Some(NameDraft::default());
}

/// The real start: Home opens, no modal. A first start makes the silent "Me" profile that the name card later
/// renames, so lesson progress is kept from the first click.
pub fn startup(app: &mut BioNetApp) {
    app.home.prefs_path = app.paths.home();
    app.home.prefs = crate::storage::read_json(app.home.prefs_path.as_deref());
    app.home.tab = app.home.prefs.tab;
    if app.game.store.is_some() && app.game.index.active.is_none() || matches!(app.game.screen, crate::game::GameScreen::Welcome(_)) {
        crate::game::ui::profile::apply(app, crate::game::ui::profile::ProfileAction::SkipWelcome);
        app.game.screen = crate::game::GameScreen::Closed;
    }
    install(app);
    app.screen = crate::app::Screen::Home;
}

/// Plug Home into the shell's screen switch and the end card's Remix.
pub fn install(app: &mut BioNetApp) {
    app.home_ui = Some(home_screen);
    app.remix = Some(remix);
}

/// Text size in projector mode.
pub const PROJECTOR_TEXT: f32 = 1.35;

/// Projector mode for teachers: light theme and large text, and back to what it was.
pub fn set_projector(app: &mut BioNetApp, on: bool) {
    match (on, app.home.prefs.projector) {
        (true, None) => {
            app.home.prefs.projector = Some((app.settings.theme, app.settings.text_scale));
            app.home.prefs.projector_plot = Some(app.settings.plot_text);
            app.settings.theme = crate::theme::ThemeChoice::Light;
            app.settings.text_scale = PROJECTOR_TEXT;
            // the Scope's labels grow with the text, the light bench comes with Light (T15)
            app.settings.plot_text = app.settings.plot_text.max(crate::settings::PlotTextSize::Large);
        }
        (false, Some((theme, scale))) => {
            app.home.prefs.projector = None;
            app.settings.theme = theme;
            app.settings.text_scale = scale;
            app.settings.plot_text = app.home.prefs.projector_plot.take().unwrap_or_default();
        }
        _ => return,
    }
    // the bigger text leaves the canvas less room: fit the network again so its cells stay as big as they can
    app.pending_fit = true;
    app.apply_settings_pending = true;
    crate::storage::write_json(app.paths.settings().as_deref(), &app.settings);
    save_prefs(app);
}

fn save_prefs(app: &BioNetApp) {
    crate::storage::write_json(app.home.prefs_path.as_deref(), &app.home.prefs);
}

/// Open a path entry on the bench (unwritten entries only say so).
fn open_entry(app: &mut BioNetApp, id: &str, step: Option<usize>) {
    if app.tutorial.availability(id, app.content_engine()) == crate::tutorial::Availability::ComingSoon {
        app.toast("This one is still being written. Pick another lesson for now.");
        return;
    }
    app.save_my_network_now();
    app.open_bench();
    app.home.restore_work = app.saved_work(id).is_some().then(|| id.to_string());
    crate::tutorial::open_lesson(app, id, step);
}

/// Where Continue goes (one rule): the last opened path entry at its step while it is not finished, otherwise the
/// next unfinished path item. `p.next` already applies the rule; the step comes from the last place.
pub fn continue_target(app: &BioNetApp, p: &PathProgress) -> Option<(String, Option<usize>)> {
    let next = p.next.clone()?;
    let last = app.tutorial.store.last.as_ref().filter(|l| l.lesson == next);
    let step = last.and_then(|l| {
        let les = app.tutorial.gated.get(&l.lesson).and_then(|g| g.lesson.as_ref())?;
        les.steps.iter().position(|x| Some(&x.id) == l.step.as_ref())
    });
    Some((next, step))
}

fn leaves_home(a: &TutAction) -> bool {
    matches!(a, TutAction::OpenLesson { .. } | TutAction::Continue | TutAction::NextLesson | TutAction::OpenExample(_) | TutAction::GotoStep(_) | TutAction::RunStep(_) | TutAction::Reproduce(_) | TutAction::StartExtraLab(_) | TutAction::OpenGameLevel(_))
}

pub fn apply(app: &mut BioNetApp, action: HomeAction) {
    match action {
        HomeAction::Tab(t) => {
            app.home.tab = t;
            app.home.prefs.tab = t;
            save_prefs(app);
        }
        HomeAction::Continue => {
            let p = path_progress(app);
            match continue_target(app, &p) {
                Some((id, step)) => open_entry(app, &id, step),
                None => app.new_my_network(None),
            }
        }
        HomeAction::OpenEntry(id) => open_entry(app, &id, None),
        HomeAction::OpenBench | HomeAction::NewNetwork(None) => {
            app.save_my_network_now();
            app.new_my_network(None);
        }
        HomeAction::NewNetwork(Some(i)) => {
            app.save_my_network_now();
            if let Some(t) = TEMPLATES.get(i) {
                app.new_my_network(Some(t));
            }
        }
        HomeAction::OpenNetwork(path) => {
            if app.doc.path.as_deref() != Some(path.as_path()) || app.lesson.is_some() {
                app.save_my_network_now();
                app.request(crate::filemenu::PendingAction::Open(path));
            }
            app.open_bench();
        }
        HomeAction::StartRename(path, title) => app.home.renaming = Some((path, title)),
        HomeAction::Rename(path, title) => {
            app.home.renaming = None;
            if !app.rename_my_network(&path, &title) {
                app.toast("Could not rename this network. Try another name.");
            }
        }
        HomeAction::CancelRename => app.home.renaming = None,
        HomeAction::DeleteNetwork(path) => app.delete_my_network(&path),
        HomeAction::OpenExample(i) => {
            app.save_my_network_now();
            app.request(crate::filemenu::PendingAction::OpenExample(i));
            app.open_bench();
        }
        HomeAction::Explore(f) => app.home.explore = f,
        HomeAction::Tutorial(acts) => {
            let leave = acts.iter().any(leaves_home);
            if leave {
                app.save_my_network_now();
            }
            crate::tutorial::apply_actions(app, acts);
            if leave {
                app.open_bench();
            }
        }
        HomeAction::Profile => {
            app.open_bench();
            app.game.open(crate::game::GameScreen::Profile);
        }
        HomeAction::TeacherView => {
            app.open_bench();
            app.apply_menu(crate::filemenu::MenuAction::TeacherView);
        }
        HomeAction::TeacherGuide => app.apply_menu(crate::filemenu::MenuAction::TeacherGuide),
        HomeAction::StudentGuide => app.apply_menu(crate::filemenu::MenuAction::StudentGuide),
        HomeAction::SetTheme(t) => {
            app.settings.theme = t;
            app.apply_settings_pending = true;
            crate::storage::write_json(app.paths.settings().as_deref(), &app.settings);
        }
        HomeAction::AskName => app.home.name_draft = Some(NameDraft::default()),
        HomeAction::SaveName(d) => {
            let nick = crate::game::profile::clean_nickname(&d.nickname);
            if nick.is_empty() {
                return;
            }
            let p = &mut app.game.core.profile;
            p.nickname = nick;
            if !d.class_code.trim().is_empty() {
                p.class_code = crate::game::profile::clean_class_code(&d.class_code);
            }
            app.game.core.dirty = true;
            app.game.save_now();
            app.rename_networks_folder();
            app.home.name_draft = None;
            app.home.prefs.name_answered = true;
            save_prefs(app);
            let name = app.game.core.profile.nickname.clone();
            app.toast(format!("Your progress is kept under \u{201c}{name}\u{201d}."));
        }
        HomeAction::HandIn(short) => app.hand_in_and_tell(Some(&short)),
        HomeAction::Projector(on) => set_projector(app, on),
        HomeAction::Settings => app.show_settings = true,
        HomeAction::MoreTopics(on) => app.home.more_topics = on,
        HomeAction::DismissName => {
            app.home.name_draft = None;
            app.home.prefs.name_answered = true;
            save_prefs(app);
        }
    }
}

/// Home for one frame, in place of the bench panels (the menu bar above stays).
pub fn frame(app: &mut BioNetApp, ui: &mut egui::Ui) {
    if app.home.store.cache.is_none() {
        let dir = app.my_networks_dir();
        app.home.store.cache = Some(dir.as_deref().map(crate::mynetworks::list).unwrap_or_default());
        app.home.store.work = dir.map(|d| work_ids(&d.join(crate::handin::WORK_DIR))).unwrap_or_default();
    }
    let progress = path_progress(app);
    let name_due = ask_name_due(app, &progress);
    let continue_to = continue_target(app, &progress).map(|t| t.0);
    let path = app.tutorial.data.path.clone();
    let networks = app.home.store.cache.clone().unwrap_or_default();
    let work = app.home.store.work.clone();
    let highlight = app.game.index.teacher.settings.highlight_stage.clone();
    let n = app.tutorial.n_builtin.min(app.lessons.len());
    let labs = crate::tutorial::map::lab_rows(&app.lessons[..n], &app.progress);
    let running = crate::tutorial::running_tutorial(app);
    let bench_network = app.doc.path.clone().filter(|_| app.lesson.is_none());
    let content_engine = app.content_engine().map(str::to_owned);
    let mcx = crate::tutorial::map::MapCtx {
        progress: &app.progress,
        labs: &labs,
        engine_name: content_engine.as_deref(),
        running,
        lesson_active: false,
        now_s: app.now_s,
        reduce_motion: app.settings.reduce_motion,
        home: true,
    };
    let reading = crate::tutorial::map::reading_mode_counts(&app.tutorial, app.content_engine()).0;
    let settings_button = app.titlebar == crate::titlebar::TitlebarMode::System;
    let st = &mut app.tutorial;
    let mut textbook = |ui: &mut egui::Ui| crate::tutorial::map::map_ui(ui, st, &mcx, false);
    let mut cx = HomeCtx {
        path: &path,
        progress: &progress,
        continue_to: continue_to.as_deref(),
        examples: &app.examples,
        networks: &networks,
        bench_network: bench_network.as_deref(),
        nickname: &app.game.core.profile.nickname,
        avatar_color: app.game.core.profile.avatar.color,
        name_due,
        can_keep_networks: app.paths.docs.is_some(),
        work: &work,
        highlight_stage: highlight.as_deref(),
        projector: app.home.prefs.projector.is_some(),
        reading,
        full_engine: content_engine.is_some() && crate::tutorial::julia_engine(content_engine.as_deref()),
        settings_button,
        theme: app.settings.theme,
        now_s: app.now_s,
        reduce_motion: app.settings.reduce_motion,
        textbook: &mut textbook,
    };
    // the start splash is drawn over Home without blocking clicks: Home takes none while it shows
    if app.splash.as_ref().is_some_and(|s| s.visible(app.now_s, app.settings.reduce_motion)) {
        ui.disable();
    }
    let action = home_ui(ui, &mut app.home, &mut cx);
    if let Some(a) = action {
        apply(app, a);
    }
}

/// The shell's `HomeUi` signature (`app.home_ui = Some(crate::home::home_screen)`).
pub fn home_screen(ui: &mut egui::Ui, app: &mut BioNetApp) {
    frame(app, ui);
}

/// The shell's `RemixFn` (`app.remix = Some(crate::home::remix)`): the end card's "Remix this".
pub fn remix(app: &mut BioNetApp) {
    app.remix_lesson_network();
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;

    fn app() -> BioNetApp {
        BioNetApp::new(Box::new(crate::headless::SilentEngine), crate::library::load_catalog().0)
    }

    #[test]
    fn projector_mode_makes_the_bench_light_and_big_then_restores() {
        use crate::settings::PlotTextSize;
        let mut a = app();
        a.settings.theme = crate::theme::ThemeChoice::Dark;
        a.pending_fit = false;
        set_projector(&mut a, true);
        assert_eq!((a.settings.theme, a.settings.text_scale, a.settings.plot_text), (crate::theme::ThemeChoice::Light, PROJECTOR_TEXT, PlotTextSize::Large));
        assert!(a.pending_fit, "the network is fitted again to the smaller canvas");
        set_projector(&mut a, false);
        assert_eq!((a.settings.theme, a.settings.plot_text), (crate::theme::ThemeChoice::Dark, PlotTextSize::Normal));
    }

    #[test]
    fn first_launch_starts_lesson_one_and_returning_continues() {
        let mut a = app();
        let p = path_progress(&a);
        assert!(!p.returning);
        let first = a.tutorial.data.path.walk().next().unwrap().id.clone();
        assert_eq!(continue_target(&a, &p).map(|t| t.0), p.next.clone());
        assert!(!ask_name_due(&a, &p));
        // lesson 1.1 done: Continue moves on and the name card appears
        a.progress.lessons.insert(path_full_id(&first), crate::storage::LessonProgress { completed: true, ..Default::default() });
        let p = path_progress(&a);
        assert!(p.returning && p.done(&first));
        assert_ne!(p.next.as_deref(), Some(first.as_str()));
        assert!(ask_name_due(&a, &p));
        apply(&mut a, HomeAction::DismissName);
        assert!(!ask_name_due(&a, &path_progress(&a)));
    }

    #[test]
    fn unwritten_lessons_stay_on_home() {
        let mut a = app();
        a.screen = crate::app::Screen::Home;
        apply(&mut a, HomeAction::OpenEntry("no_such_lesson".into()));
        assert!(a.screen == crate::app::Screen::Home && a.lesson.is_none());
        assert!(a.toasts.iter().any(|t| t.0.contains("still being written")));
    }

    #[test]
    fn naming_renames_the_silent_profile() {
        let mut a = app();
        a.game.core.profile.nickname = "Me".into();
        apply(&mut a, HomeAction::SaveName(NameDraft { nickname: "Ada".into(), class_code: "bio7".into(), focused: true, class_open: true }));
        assert_eq!(a.game.core.profile.nickname, "Ada");
        assert!(a.home.prefs.name_answered);
        assert!(!is_default_name("Ada") && is_default_name("Me") && is_default_name(" "));
    }

    fn bench() -> crate::headless::Headless {
        let mut h = crate::headless::Headless::with_ref();
        h.frames(3);
        h
    }

    fn open(h: &mut crate::headless::Headless, id: &str, step: usize) {
        open_entry(&mut h.app, id, None);
        h.frames(3);
        if step > 0 {
            h.app.debug_mark_done_until(step);
            h.app.lesson_goto(step);
            h.frames(3);
        }
    }

    #[test]
    fn continue_resumes_the_unfinished_lesson_at_its_step() {
        let mut h = bench();
        open(&mut h, "p2_3_excite_or_inhibit", 4);
        h.app.go_home();
        h.frames(2);
        apply(&mut h.app, HomeAction::Continue);
        h.frames(3);
        let run = h.app.lesson.as_ref().expect("Continue opens the lesson");
        assert_eq!(run.lesson.id, path_full_id("p2_3_excite_or_inhibit"));
        assert_eq!(run.current, 4, "the step the student left");
        assert!(run.steps[..4].iter().all(|s| s.done), "earlier steps are done");
        // after a restart (the tutorial store is what is kept on disk)
        let store = h.app.tutorial.store.clone();
        h.app.go_home();
        let mut h2 = bench();
        h2.app.tutorial.store = store;
        apply(&mut h2.app, HomeAction::Continue);
        h2.frames(3);
        assert_eq!(h2.app.lesson.as_ref().map(|r| r.current), Some(4));
    }

    #[test]
    fn a_peeked_challenge_is_not_where_continue_goes() {
        let mut h = bench();
        open(&mut h, "c3_walker", 0);
        h.app.go_home();
        h.frames(2);
        let p = path_progress(&h.app);
        let to = continue_target(&h.app, &p).map(|t| t.0);
        assert_eq!(to, p.next, "the first unfinished path item");
        assert_ne!(to.as_deref(), Some("c3_walker"));
        assert_eq!(p.state("c3_walker").mark, Mark::Started);
        let nexts = p.entries.values().filter(|e| e.mark == Mark::Next).count();
        assert_eq!(nexts, 1, "one next marker");
    }

    #[test]
    fn explore_starts_with_the_hand_made_examples_easiest_first() {
        let ex = crate::examples::load_examples();
        let s = view::explore_sections(&ex, &Default::default(), true);
        assert!(!s.start.is_empty() && !s.book.is_empty() && s.needs_full.is_empty());
        assert!(s.start.iter().all(|i| !ex[*i].slug.starts_with("book_")) && s.book.iter().all(|i| ex[*i].slug.starts_with("book_")));
        let d: Vec<u8> = s.start.iter().map(|i| ex[*i].meta.difficulty).collect();
        assert!(d.windows(2).all(|w| w[0] <= w[1]), "{d:?}");
        assert_ne!(ex[s.start[0]].slug, "adex_patterns");
    }

    /// Critic M3: on the built-in engine, "Start here" lists only examples it runs, and each one builds and runs
    /// with no engine error; the others wait under "Needs the full engine".
    #[test]
    fn start_here_examples_run_on_the_built_in_engine() {
        let ex = crate::examples::load_examples();
        let s = view::explore_sections(&ex, &Default::default(), false);
        assert!(!s.start.is_empty() && !s.needs_full.is_empty());
        assert!(s.needs_full.iter().any(|i| ex[*i].slug == "spike_frequency_adaptation"));
        for i in s.start {
            let mut h = crate::headless::Headless::with_ref();
            h.frames(3);
            h.app.open_example(i);
            h.frames(3);
            h.key(egui::Key::Space);
            h.frames(40);
            let slug = &ex[i].slug;
            assert!(h.app.errors.is_empty(), "{slug}: {:?}", h.app.errors);
            assert!(h.app.history.t_ms() > 0.0, "{slug} runs");
        }
    }

    #[test]
    fn tabs_and_templates() {
        let mut a = app();
        apply(&mut a, HomeAction::Tab(HomeTab::MyNetworks));
        assert_eq!(a.home.tab, HomeTab::MyNetworks);
        a.screen = crate::app::Screen::Home;
        apply(&mut a, HomeAction::NewNetwork(Some(0)));
        assert!(a.screen != crate::app::Screen::Home, "the template opens on the bench");
        assert!(!a.model.pops.is_empty());
        let (done, total) = path_progress(&a).path_counts(&a.tutorial.data.path);
        assert_eq!(done, 0);
        assert!(total >= 25, "{total}");
    }
}
