//! Application state and the per-frame data flow shared by eframe and headless mode.
use crate::apply::{apply_actions, ApplyCtx, ApplyOutcome};
use crate::canvas::{canvas_ui, CanvasFrameState};
use crate::catalog::Catalog;
use crate::engine::{build_commands, on_command, on_event, probe_commands, probe_key, EngineClient, EngineStatus};
use crate::geom::ViewTransform;
use crate::docs_panel::DocsTarget;
use crate::examples::{load_examples, ExampleEntry};
use crate::filemenu::{DocState, FileWindow, MenuAction, PendingAction};
use crate::inspector::InspectLock;
use crate::layout::{apply_tidy, tidy, TidyAnim};
use crate::lesson::{load_lessons, tasks::UiCounters, LessonEntry, LessonEvent, LessonRun, LessonUiCtx};
use crate::library::ComponentLoadError;
use crate::problems::{apply_fix, check_network, Fix, Problem, ProblemCtx, Target};
use crate::settings::Settings;
use crate::sidedock::{sidedock_ui, DockTab, ProblemEvent, SidedockCtx};
use crate::storage::{Paths, Progress, Recent};
use crate::undo::{UndoKey, UndoStack};
use crate::ids::{NeuronRef, PopId, SelItem};
use crate::inspector::{param_outcome, InspectorCtx, InspectorEdit, ParamOutcome, ProjEdit};
use crate::interaction::{Action, InteractionState};
use crate::model::NetworkModel;
use crate::palette::{palette_ui, PaletteEvent};
use crate::perf::{overlay_ui, FrameStats};
use crate::plots::PlotsCtx;
use crate::recording::{ProbeLayout, SimHistory};
use crate::selection::{ProbeSet, Selection};
use crate::shortcuts::{collect_shortcuts, AppCommand};
use crate::transport::{transport_commands, TransportCmd, TransportInfo, TransportState};
use bionet_proto::{Command, Event, PROTOCOL_VERSION};
use std::collections::{BTreeSet, VecDeque};
use std::time::Instant;

pub const KEY_ZOOM_STEP: f32 = 1.25;
pub const MAX_EVENTS_PER_FRAME: u32 = 512;
pub const EVENT_TIME_BUDGET_MS: f64 = 4.0;
const SENT_LOG_CAP: usize = 256;
const ERROR_CAP: usize = 20;
/// Run and Step on a guess step before Lock in.
pub const GUESS_FIRST: &str = "Lock in your guess first. Then Run shows what happens.";
/// The Scope's time window outside lesson runs.
pub const DEFAULT_WINDOW_MS: f64 = 500.0;

/// Engine protocol errors a learner can do nothing about (a live setting racing a rebuild): logged, not toasted.
/// A probe on a network that did not build (it follows the build error) is one of them.
fn quiet_for_learners(code: &str) -> bool {
    matches!(code, "param_rejected" | "unknown_pop" | "unknown_proj" | "probe_failed")
}

/// The build failed only because a part needs the full engine: learners get one plain line instead of the code.
fn needs_full_engine(code: &str, message: &str) -> bool {
    code == "build_failed" && message.contains("not supported by the reference engine")
}
pub const FULL_ENGINE_READY: &str = "The full engine is ready: every example and Textbook lesson runs now.";
pub const NEEDS_FULL_ENGINE_TOAST: &str = "This network needs the full engine, which isn't running. Pick an example under \u{201c}Start here\u{201d}.";
pub const TOAST_SECONDS: f64 = 5.0;
/// Error toasts stay longer (A18); every toast can be clicked away.
pub const ERROR_TOAST_SECONDS: f64 = 12.0;
/// Expiry of a toast that stays until it is closed (the engine notice, A1).
pub const STICKY: f64 = f64::INFINITY;
/// Messages kept for Help > Recent messages.
pub const MESSAGE_LOG_CAP: usize = 30;
/// Buttons on a sticky toast.
pub const TOAST_DETAILS: &str = "Details";
pub const TOAST_CLOSE: &str = "Close";
/// Default dock width as a share of the window in Learn and Sandbox (Analyze keeps DOCK_DEFAULT_W for its five tab labels).
pub const DOCK_DEFAULT_FRACTION: f32 = 0.30;
/// While the dock has its default width, the canvas keeps at least this share of the window (A10).
pub const CANVAS_MIN_FRACTION: f32 = 0.40;
/// Left plus right inner margin of the central (canvas) panel.
pub const CANVAS_MARGIN_W: f32 = 16.0;

/// How long a toast with this text stays.
pub fn toast_seconds(text: &str) -> f64 {
    if crate::widgets::toast_kind(text) == crate::widgets::ToastKind::Error {
        ERROR_TOAST_SECONDS
    } else {
        TOAST_SECONDS
    }
}

/// The right dock never gets narrower than this (P0-2).
pub const DOCK_MIN_W: f32 = 280.0;
/// Starting width of the right dock, and the width after a reset: room for every tab label at once (Learn: Reference,
/// Lesson, Inspector, Docs; Research: Inspector, Run, Sweep, Log, Docs). The user's own width: `Settings::dock_width`
/// (see `dock.rs`). `widgets::tabs` drops labels from the right when they do not fit.
pub const DOCK_DEFAULT_W: f32 = 460.0;
/// Share of the window the right dock may take at most, so the canvas never vanishes (P0-2).
pub const DOCK_MAX_FRACTION: f32 = 0.45;

/// Widest the right dock may be in a window `screen_w` wide: 45 % of the window, never below `DOCK_MIN_W`.
pub fn dock_max_width(screen_w: f32) -> f32 {
    (screen_w * DOCK_MAX_FRACTION).max(DOCK_MIN_W)
}

/// True when the world rect `r` is on screen in `canvas`, above the Coach band.
fn in_view(view: &ViewTransform, canvas: egui::Rect, r: egui::Rect) -> bool {
    crate::geom::clear_area(canvas).contains_rect(view.w2s_rect(canvas.min, r))
}

/// Smallest cell diameter on screen the first part dropped on an empty bench refits to.
pub const MIN_CELL_PX: f32 = 72.0;

/// Tallest the Scope strip may be in a column `column_h` high: under half of it, so the canvas stays the bigger
/// part (D16); a short window keeps it the strip of `bench_layout`.
pub fn scope_max_h(column_h: f32, scope_h: f32) -> f32 {
    if scope_h <= crate::workspace::SHORT_SCOPE_H {
        scope_h + 28.0
    } else {
        (0.45 * column_h).max(160.0)
    }
}

/// The Path stage of a lesson id: `bionet.path.p2_1_…` and `bionet.path.c2_doorbell` are stage 2, the open project
/// is stage 6; None for every other lesson.
pub fn path_stage_of(lesson_id: &str) -> Option<u32> {
    let short = lesson_id.strip_prefix("bionet.path.")?;
    if short.starts_with("project") {
        return Some(6);
    }
    let mut c = short.chars();
    matches!(c.next(), Some('p' | 'c')).then_some(())?;
    c.next()?.to_digit(10)
}

/// Widest a left panel (palette, course map) may be: 30 % of the window, never below `min`.
pub fn side_max_width(screen_w: f32, min: f32) -> f32 {
    (screen_w * 0.30).max(min)
}

/// The two full-window places (D2). Lab tools is a layer of the bench, not a screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Screen {
    /// The launch screen (`home_ui`, drawn by the home lane).
    Home,
    /// The one workspace: guide or shelf, canvas, Scope, details.
    #[default]
    Bench,
}

/// Draws the whole Home screen below the title row.
pub type HomeUi = fn(&mut egui::Ui, &mut BioNetApp);
/// Remix of the running lesson ("Remix this" on the end card).
pub type RemixFn = fn(&mut BioNetApp);

pub struct BioNetApp {
    /// Home, the launch screen, and the My networks store (home lane).
    pub home: crate::home::HomeState,
    pub engine: Box<dyn EngineClient>,
    pub status: EngineStatus,
    pub loaded: BTreeSet<String>,
    pub built_hash: Option<u64>,
    /// (ns per neuron step, ns per synapse event, realtime factor) from the last Stats event.
    pub last_stats: Option<(f64, f64, f64)>,
    /// (code, message), newest last.
    pub errors: VecDeque<(String, String)>,
    pub catalog: Catalog,
    pub model: NetworkModel,
    pub view: ViewTransform,
    pub interaction: InteractionState,
    pub selection: Selection,
    pub probes: ProbeSet,
    pub probe_layout: ProbeLayout,
    /// Strength probes of the Learn links in the built network.
    pub weight_layout: crate::recording::WeightLayout,
    pub transport: TransportState,
    pub construction: crate::construction::ConstructionState,
    pub history: SimHistory,
    pub recording_origin: Option<crate::session::RecordingOrigin>,
    pub experiment_draft: Option<crate::session::ExperimentDraft>,
    pub window_ms: f64,
    pub perf: FrameStats,
    pub show_perf: bool,
    pub show_help: bool,
    pub outbox: Vec<Command>,
    pub sent_log: VecDeque<Command>,
    /// (text, expiry in ctx time seconds)
    pub toasts: VecDeque<(String, f64)>,
    /// Every toast text, newest last (Help > Recent messages; at most MESSAGE_LOG_CAP).
    pub message_log: VecDeque<String>,
    /// Help > Recent messages window.
    pub show_messages: bool,
    /// The "When your circuit doesn't work" card is open.
    pub show_fix_card: bool,
    /// The engine window (pill click, Simulation > Engine > About the engines, the notice's Details).
    pub show_engine_info: bool,
    pub canvas_rect: egui::Rect,
    /// Outer rect of the right dock last frame (tests; layout checks).
    pub dock_rect: egui::Rect,
    /// Outer rect of the guide / shelf column last frame (tests; layout checks).
    pub guide_rect: egui::Rect,
    pub preferred_synapse: String,
    /// The shelf's Inhibit is chosen: new links are brakes (with the Excite/Inhibit synapse).
    pub link_inhibit: bool,
    pub pending_fit: bool,
    pub now_s: f64,
    pub pump_limited: bool,
    pub catalog_errors: Vec<ComponentLoadError>,
    pub paths: Paths,
    pub settings: Settings,
    pub apply_settings_pending: bool,
    pub show_settings: bool,
    pub settings_confirm_reset: bool,
    pub progress: Progress,
    pub undo: UndoStack,
    drag_start_model: Option<NetworkModel>,
    pub tidy_anim: Option<TidyAnim>,
    pub problems: Vec<Problem>,
    pub problems_open: bool,
    /// The Problems panel was collapsed for the running lesson (P1-8).
    pub problems_lesson_mode: bool,
    pub highlight: Option<(Target, f64)>,
    pub dock_tab: DockTab,
    pub docs_target: DocsTarget,
    pub examples: Vec<ExampleEntry>,
    pub current_example: Option<usize>,
    pub show_watch_note: bool,
    pub show_gallery: bool,
    pub doc: DocState,
    pub recent: Recent,
    pub pending: Option<PendingAction>,
    pub file_window: Option<FileWindow>,
    pub save_then: Option<PendingAction>,
    pub restore_offer: bool,
    pub allow_close: bool,
    pub quit_requested: bool,
    pub autosave_due_s: f64,
    pub show_crash_log: bool,
    pub show_about: bool,
    /// Help -> Student/Teacher guide could not open the file: where to read it.
    pub guide_note: Option<String>,
    last_title: String,
    /// Title bar of this run (fixed at window creation; docs/plans/ui-titlebar.md). Headless runs use Custom.
    pub titlebar: crate::titlebar::TitlebarMode,
    /// `BIONET_SYSTEM_TITLEBAR` decided `titlebar` (the Settings window says so).
    pub titlebar_forced: bool,
    pub lessons: Vec<LessonEntry>,
    pub lesson: Option<LessonRun>,
    pub engine_name: Option<String>,
    /// Why the practice engine took over (the `engine_fallback` message); the engine pill's tooltip shows it.
    pub fallback_reason: Option<String>,
    pub counters: UiCounters,
    t_prev: f64,
    escape_this_frame: bool,
    pub anim_until: crate::anim::AnimUntil,
    pub plot_view: crate::plots::PlotView,
    pub instruments: crate::instruments::InstrumentsState,
    pub splash: Option<crate::splash::SplashState>,
    pub pop_colors: std::collections::BTreeMap<PopId, egui::Color32>,
    /// Neurons drawn in the brake colour last frame, and whether the student was told why once (DN8).
    brake_pops: std::collections::BTreeSet<PopId>,
    brake_told: bool,
    /// The parts of last frame (a part that arrives as a brake was not recoloured).
    known_pops: std::collections::BTreeSet<PopId>,
    pub last_system_theme: Option<egui::Theme>,
    /// The Tutorial (docs/plans/l-tutorial-ui.md).
    pub tutorial: crate::tutorial::TutorialState,
    /// Game layer (docs/plans/game.md): profile, campaign, screens.
    pub game: crate::game::GameState,
    /// Current workspace (from `settings.workspace` at startup; WP-A).
    pub workspace: crate::workspace::Workspace,
    /// Research panel state (WP-C).
    pub research: crate::research::ResearchState,
    /// Restart's test run on the free bench, while it plays.
    pub test_run: Option<crate::testrun::TestRun>,
    /// File > Export window and sweep-spec source (WP-B).
    pub export_ui: crate::export::ExportUi,
    /// VS Code / user component state (WP-D).
    pub editor: crate::editor::EditorState,
    /// `engine_version` from the last `Ready` event.
    pub engine_version: Option<String>,
    /// Sizes from the last `Built` event.
    pub last_built: Option<BuiltInfo>,
    /// Panel toggles, palette search, lesson return (WP-A).
    pub ws: crate::workspace::WorkspaceUi,
    /// Which full-window place is shown (`go_home`, `open_bench`); a lesson always shows the bench.
    pub screen: Screen,
    /// The Home screen; None until the home lane installs it (then Home shows the course map, `course_home`).
    pub home_ui: Option<HomeUi>,
    /// What "Remix this" does; None = `remix_on_bench` (the lesson's network on a free bench).
    pub remix: Option<RemixFn>,
}

/// The engine's `Built { neurons, synapses, bytes }` numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BuiltInfo {
    pub neurons: u64,
    pub synapses: u64,
    pub bytes: u64,
}

impl BioNetApp {
    pub fn new(engine: Box<dyn EngineClient>, catalog: Catalog) -> Self {
        let model = NetworkModel::new();
        let dt = model.dt_ms;
        let mut lessons = load_lessons(&catalog);
        crate::tutorial::avail::gate_builtin(&mut lessons);
        let game = crate::game::GameState::with_game_lessons(&mut lessons, &catalog);
        let mut tutorial = crate::tutorial::TutorialState::load();
        tutorial.n_builtin = lessons.len();
        let outbox = if engine.wants_hello() { vec![Command::Hello { protocol: PROTOCOL_VERSION }] } else { Vec::new() };
        BioNetApp {
            home: Default::default(),
            engine,
            status: EngineStatus::Handshaking,
            loaded: BTreeSet::new(),
            built_hash: None,
            last_stats: None,
            errors: VecDeque::new(),
            catalog,
            model,
            view: ViewTransform::default(),
            interaction: InteractionState::Idle,
            selection: Selection::default(),
            probes: ProbeSet::default(),
            probe_layout: ProbeLayout::new(),
            weight_layout: Default::default(),
            transport: TransportState::default(),
            construction: crate::construction::ConstructionState::default(),
            history: SimHistory::new(dt),
            recording_origin: None,
            experiment_draft: None,
            window_ms: DEFAULT_WINDOW_MS,
            perf: FrameStats::default(),
            show_perf: false,
            show_help: false,
            outbox,
            sent_log: VecDeque::new(),
            toasts: VecDeque::new(),
            message_log: VecDeque::new(),
            show_messages: false,
            show_fix_card: false,
            show_engine_info: false,
            canvas_rect: egui::Rect::ZERO,
            dock_rect: egui::Rect::ZERO,
            guide_rect: egui::Rect::ZERO,
            preferred_synapse: crate::builtin::EXP_COND_ID.to_string(),
            link_inhibit: false,
            pending_fit: true,
            now_s: 0.0,
            pump_limited: false,
            catalog_errors: Vec::new(),
            paths: Paths::default(),
            // tests and headless runs start in Lab; only a real first start reads Settings::default() (Learn)
            settings: Settings { workspace: crate::workspace::Workspace::Lab, ..Settings::default() },
            apply_settings_pending: true,
            show_settings: false,
            settings_confirm_reset: false,
            progress: Progress::default(),
            undo: UndoStack::default(),
            drag_start_model: None,
            tidy_anim: None,
            problems: Vec::new(),
            problems_open: true,
            problems_lesson_mode: false,
            highlight: None,
            dock_tab: DockTab::Inspector,
            docs_target: DocsTarget::Home,
            examples: load_examples(),
            current_example: None,
            show_watch_note: false,
            show_gallery: false,
            doc: DocState::default(),
            recent: Recent::default(),
            pending: None,
            file_window: None,
            save_then: None,
            restore_offer: false,
            allow_close: false,
            quit_requested: false,
            autosave_due_s: 0.0,
            show_crash_log: false,
            show_about: false,
            guide_note: None,
            last_title: String::new(),
            titlebar: crate::titlebar::TitlebarMode::Custom,
            titlebar_forced: false,
            lessons,
            lesson: None,
            engine_name: None,
            fallback_reason: None,
            counters: UiCounters::default(),
            t_prev: 0.0,
            escape_this_frame: false,
            anim_until: crate::anim::AnimUntil::default(),
            plot_view: crate::plots::PlotView::default(),
            instruments: crate::instruments::InstrumentsState::default(),
            splash: None,
            pop_colors: std::collections::BTreeMap::new(),
            brake_pops: std::collections::BTreeSet::new(),
            brake_told: false,
            known_pops: std::collections::BTreeSet::new(),
            last_system_theme: None,
            tutorial,
            game,
            workspace: crate::workspace::Workspace::default(),
            research: crate::research::ResearchState::default(),
            test_run: None,
            export_ui: crate::export::ExportUi::default(),
            editor: crate::editor::EditorState::default(),
            engine_version: None,
            last_built: None,
            ws: crate::workspace::WorkspaceUi::default(),
            screen: Screen::Bench,
            home_ui: None,
            remix: None,
        }
    }

    /// Home until the home lane installs `home_ui`: the course map (Textbook track) and a way to the bench.
    fn course_home(&mut self, ui: &mut egui::Ui) {
        let tk = crate::theme::tokens(ui.ctx());
        let narrow = ui.ctx().content_rect().width() < crate::tutorial::NARROW_W;
        let lab_rows = crate::tutorial::map::lab_rows(&self.lessons[..self.tutorial.n_builtin.min(self.lessons.len())], &self.progress);
        let content_engine = self.content_engine().map(str::to_owned);
        let mcx = crate::tutorial::map::MapCtx {
            progress: &self.progress,
            labs: &lab_rows,
            engine_name: content_engine.as_deref(),
            running: None,
            lesson_active: false,
            now_s: self.now_s,
            reduce_motion: self.settings.reduce_motion,
            home: false,
        };
        let mut bench = false;
        let st = &mut self.tutorial;
        let actions = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(tk.bg_base).inner_margin(egui::Margin::symmetric(24, 16)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(crate::theme::title("Textbook track"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        bench = crate::widgets::button_trailing(ui, crate::widgets::Kind::Secondary, "Open the bench", crate::icons::Icon::ArrowRight, true).clicked();
                    });
                });
                ui.add_space(crate::theme::SP_M);
                ui.set_max_width(760.0);
                crate::tutorial::map::map_ui(ui, st, &mcx, narrow)
            })
            .inner;
        crate::tutorial::apply_actions(self, actions);
        if bench {
            self.open_bench();
        }
    }

    /// ⌂ Home in the bench bar: the lesson is simply left (never a save question, D5) and Home opens.
    pub fn go_home(&mut self) {
        self.save_my_network_now();
        if self.lesson.is_some() {
            self.leave_lesson();
        }
        self.screen = Screen::Home;
    }

    /// Show the bench with whatever it holds (Home's "Open the bench and build", Continue on a free network).
    pub fn open_bench(&mut self) {
        self.screen = Screen::Bench;
    }

    /// A new empty network on the bench.
    pub fn bench_new(&mut self) {
        self.request(PendingAction::New);
        self.open_bench();
    }

    /// Lesson `entry` of `self.lessons` on the bench, opened on its first step.
    pub fn bench_lesson(&mut self, entry: usize) {
        self.request(PendingAction::StartLesson(entry));
        self.open_bench();
    }

    /// A Textbook-track (course) lesson by id on the bench.
    pub fn bench_course_lesson(&mut self, id: &str) {
        crate::tutorial::open_lesson(self, id, None);
        self.open_bench();
    }

    /// Example `i` of `self.examples` on the bench.
    pub fn bench_example(&mut self, i: usize) {
        self.request(PendingAction::OpenExample(i));
        self.open_bench();
    }

    /// "Remix this" on the end card: the home lane's remix (into My networks) when installed, else `remix_on_bench`.
    pub fn remix_lesson(&mut self) {
        match self.remix {
            Some(f) => f(self),
            None => self.remix_on_bench(),
        }
    }

    /// The running lesson's network, as it is now, on a free bench: the lesson ends, the parts stay, everything is editable.
    pub fn remix_on_bench(&mut self) {
        let Some(run) = self.lesson.as_ref() else { return };
        let title = format!("{} (remix)", run.lesson.title);
        let model = self.model.clone();
        let view = self.view;
        self.leave_lesson();
        self.model = model;
        self.reset_after_replace();
        self.view = view;
        self.pending_fit = false;
        self.doc.title = title;
        self.open_bench();
    }

    /// The real app: library catalog from the embedded `.bn` files, settings, progress and recent files from disk.
    pub fn startup(engine: Box<dyn EngineClient>, paths: Paths) -> Self {
        let (catalog, errs) = crate::library::load_catalog();
        let mut app = BioNetApp::new(engine, catalog);
        app.catalog_errors = errs;
        app.settings = crate::storage::read_json::<Settings>(paths.settings().as_deref()).sanitized();
        // Learn is retired: an old "learn" start opens the bench (D2)
        app.workspace = if app.settings.workspace == crate::workspace::Workspace::Research { crate::workspace::Workspace::Research } else { crate::workspace::Workspace::Lab };
        app.progress = crate::storage::read_json(paths.progress().as_deref());
        app.recent = crate::storage::read_json(paths.recent().as_deref());
        app.tutorial.store_path = crate::tutorial::progress::store_path(paths.config.as_deref());
        app.tutorial.store = crate::tutorial::progress::TutorialStore::load(app.tutorial.store_path.as_deref());
        app.restore_offer = paths.autosave().is_some_and(|p| p.is_file());
        app.paths = paths;
        if app.restore_offer && !app.lab_tools() {
            // a learner's last network simply comes back (D5); Lab tools users are asked
            app.restore_offer = false;
            app.restore_autosave();
        }
        app.game_startup(None);
        crate::home::startup(&mut app);
        crate::tutorial::set_active(&mut app, true);
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        // learners go straight in (D8): the engine warms up in the background, no engine choice to make
        if app.lab_tools() {
            app.splash = Some(crate::splash::SplashState::new((secs / 7) as usize % crate::splash::FACTS.len()));
        }
        app
    }

    pub fn toast(&mut self, s: impl Into<String>) {
        let s = s.into();
        let exp = self.now_s + toast_seconds(&s);
        self.log_message(&s);
        self.toasts.push_back((s, exp));
    }

    /// A toast that stays until the student closes it; the same text is never shown twice at once.
    pub fn toast_sticky(&mut self, s: impl Into<String>) {
        let s = s.into();
        if self.toasts.iter().any(|(t, e)| *t == s && e.is_infinite()) {
            return;
        }
        self.log_message(&s);
        self.toasts.push_back((s, STICKY));
    }

    /// Select `item` and show it in Details, as a click on it does.
    pub fn inspect(&mut self, item: SelItem) {
        self.selection.select_only(item);
        self.ws.details_open = true;
    }

    /// What a new link drawn on the canvas is.
    pub fn new_link_kind(&self) -> crate::palette::LinkKind {
        crate::palette::link_kind_of(&self.preferred_synapse, self.link_inhibit)
    }

    /// New links excite again: a new network, a lesson or an example never inherits a brake (F16).
    pub(crate) fn reset_link_kind(&mut self) {
        self.preferred_synapse = crate::builtin::EXP_COND_ID.to_string();
        self.link_inhibit = false;
    }

    /// Which synapse new links get on the running engine.
    pub fn pairing(&self) -> crate::snap::Pairing {
        crate::snap::Pairing::for_engine(self.engine_name.as_deref())
    }

    /// Nothing runs: the engine may change under the student without them noticing.
    fn between_runs(&self) -> bool {
        !self.transport.running
            && self.test_run.is_none()
            && self.lesson.as_ref().is_none_or(|r| r.capture.is_none() && r.demo.is_none())
            && matches!(self.status, EngineStatus::Ready | EngineStatus::Built { .. })
    }

    /// The open content was calibrated on the built-in engine (D8): path lessons, challenges and the project, and a
    /// bench of built-in parts. Lab tools keep the full engine whenever it is ready.
    pub fn wants_builtin_engine(&self) -> bool {
        !self.lab_tools()
            && match &self.lesson {
                Some(run) => run.lesson.id.starts_with(crate::tutorial::data::PATH_PREFIX) && run.lesson.engine == bionet_lesson::Engine::Any,
                None => crate::problems::runs_on_builtin(&self.model),
            }
    }

    /// Between runs, run the open content on the engine it wants (`wants_builtin_engine`); the app calls it on every
    /// bench frame and once at lesson entry, so a lesson never changes engine.
    pub(crate) fn route_engine(&mut self) {
        if !self.between_runs() {
            return;
        }
        let switched = if self.wants_builtin_engine() {
            self.engine.use_builtin()
        } else if self.engine.full_engine_waiting() {
            self.engine.switch_to_full();
            true
        } else {
            false
        };
        if switched {
            eprintln!("bionet: switching to the {} engine for this content", if self.wants_builtin_engine() { "built-in" } else { "full" });
            // the next engine announces itself with its Ready; what the last one sent until then is stale
            self.status = EngineStatus::Handshaking;
            self.built_hash = None;
            self.loaded.clear();
        }
    }

    /// The engine content can count on: the running one, or the full engine while it waits beside the built-in one
    /// (Explore cards, Textbook availability, the shelf). The running engine is `engine_name`.
    pub fn content_engine(&self) -> Option<&str> {
        if self.engine.full_engine_waiting() {
            Some(crate::hostclient::FULL_ENGINE_NAME)
        } else {
            self.engine_name.as_deref()
        }
    }

    /// The built-in engine took over: Lab tools users get the sticky notice; learners are not asked to care (D8),
    /// the message stays in Help > Recent messages.
    fn engine_notice(&mut self, text: String) {
        if self.lab_tools() {
            self.toast_sticky(text);
        } else {
            self.log_message_only(text);
        }
    }

    /// The full engine came back: a toast with Lab tools, Help > Recent messages for learners (D8).
    fn engine_notice_brief(&mut self, text: &str) {
        if self.lab_tools() {
            self.toast(text);
        } else {
            self.log_message_only(text);
        }
    }

    /// A message for Help > Recent messages only, not shown as a toast.
    pub(crate) fn log_message_only(&mut self, s: impl Into<String>) {
        self.log_message(&s.into());
    }

    fn log_message(&mut self, s: &str) {
        self.message_log.push_back(s.to_string());
        while self.message_log.len() > MESSAGE_LOG_CAP {
            self.message_log.pop_front();
        }
    }

    /// Placeholder for features of later work packages: "<what>: coming soon".
    pub fn coming_soon(&mut self, what: &str) {
        self.toast(format!("{what}: coming soon"));
    }

    /// Lab tools (the researcher layer: Analyze tabs, full menus, status bar, save and replace guards) are on.
    pub fn lab_tools(&self) -> bool {
        self.workspace == crate::workspace::Workspace::Research
    }

    /// The Path stage of the open lesson or challenge (the open project counts as stage 6); None outside the Path.
    pub fn path_stage(&self) -> Option<u32> {
        path_stage_of(&self.lesson.as_ref()?.lesson.id)
    }

    /// The engine runs the model's current structure, so a live parameter can go straight to it (a part added
    /// since the last build is unknown to the engine until the next Run rebuilds).
    pub(crate) fn engine_has_model(&self) -> bool {
        self.status.is_built() && self.built_hash == Some(self.model.structure_hash(&self.catalog))
    }

    pub fn needs_build(&self) -> bool {
        matches!(self.status, EngineStatus::Ready | EngineStatus::Built { .. })
            && self.built_hash != Some(self.model.structure_hash(&self.catalog))
    }

    /// Replace the model with the demo network and fit the view on the next canvas frame.
    pub fn load_demo(&mut self) {
        self.finish_tidy();
        self.undo.record("Load demo", None, &self.model);
        self.model = NetworkModel::demo(&self.catalog);
        self.reset_after_replace();
        self.doc.recordings_dirty = false;
        self.transport.inspected_step = None;
        self.pending_fit = true;
    }

    /// Builds the command list for a (re)build and resets all app-side simulation state.
    pub fn do_build(&mut self) -> Vec<Command> {
        let mut cmds = build_commands(&self.model, &self.catalog, &self.loaded);
        for c in &cmds {
            if let Command::LoadComponent(ir) = c {
                self.loaded.insert(ir.id.clone());
            }
        }
        self.probes.prune(&self.model);
        self.selection.prune(&self.model);
        self.probes.sent.clear();
        let desired = self.probes.desired(&self.model, &self.catalog);
        let diff = self.probes.diff(&desired);
        cmds.extend(probe_commands(&diff, &self.model, &self.catalog));
        self.probes.mark_sent(&desired);
        let (weight_probes, weight_layout) = crate::engine::weight_probe_commands(&self.model);
        cmds.extend(weight_probes);
        self.weight_layout = weight_layout;
        let sizes: Vec<(PopId, u32)> = self.model.pops.values().map(|p| (p.id, p.size)).collect();
        self.history.reset(self.model.dt_ms, &sizes);
        self.doc.recordings_dirty = false;
        self.transport.inspected_step = None;
        self.transport.follow = true;
        self.probe_layout.clear();
        for (pop, neurons) in &desired {
            if let Some(state) = self.model.pops.get(pop).and_then(|p| self.catalog.first_probe_state(&p.component)) {
                self.probe_layout.insert(probe_key(*pop, state), (*pop, neurons.clone()));
            }
        }
        self.built_hash = Some(self.model.structure_hash(&self.catalog));
        self.recording_origin = Some(crate::session::RecordingOrigin::capture(self));
        self.experiment_draft = None;
        cmds
    }

    /// Sends the outbox in order; the only place (besides shutdown) that talks to the engine.
    pub fn flush(&mut self) {
        for cmd in std::mem::take(&mut self.outbox) {
            self.status = on_command(&self.status, &cmd);
            self.sent_log.push_back(cmd.clone());
            while self.sent_log.len() > SENT_LOG_CAP {
                self.sent_log.pop_front();
            }
            let cmd = self.lesson_command_out(cmd);
            self.engine.send(cmd);
        }
    }

    /// Drains engine events within the per-frame count and time budget. Returns the number processed.
    pub fn pump_engine(&mut self) -> u32 {
        let start = Instant::now();
        let mut n = 0;
        self.pump_limited = false;
        loop {
            if n >= MAX_EVENTS_PER_FRAME || start.elapsed().as_secs_f64() * 1000.0 > EVENT_TIME_BUDGET_MS {
                self.pump_limited = true;
                break;
            }
            let Some(ev) = self.engine.try_recv() else { break };
            let ev = self.lesson_event_in(ev);
            n += 1;
            let was_building = matches!(self.status, EngineStatus::Building { .. });
            self.capture_event(&ev);
            if let Event::Ready { engine_version, .. } = &ev {
                self.engine_version = Some(engine_version.clone());
            }
            if let Event::Built { neurons, synapses, bytes } = &ev {
                self.last_built = Some(BuiltInfo { neurons: *neurons, synapses: *synapses, bytes: *bytes });
            }
            if let Event::Ready { engine, .. } = &ev {
                let changed = self.engine_name.as_ref().is_some_and(|n| n != engine);
                if changed {
                    self.loaded.clear();
                    self.built_hash = None;
                    self.transport.running = false;
                }
                // a switch to the built-in engine is either a fallback (its event showed the notice) or the app's own
                // choice of engine for the content (`route_engine`), which needs no words
                if changed && engine != "bionet-ref" && self.fallback_reason.take().is_some() {
                    self.engine_notice_brief(FULL_ENGINE_READY);
                }
                self.engine_name = Some(engine.clone());
            }
            if matches!(&ev, Event::Error { code, message } if code == "engine_fallback") {
                if let Event::Error { message, .. } = &ev {
                    self.fallback_reason = Some(message.clone());
                    self.engine_notice(crate::hostclient::fallback_notice(message).to_string());
                }
                continue;
            }
            self.status = on_event(&self.status, &ev);
            // A failed Build (status left Building) must force a rebuild on the next Run/Step.
            if was_building && matches!(ev, Event::Error { .. }) && !matches!(self.status, EngineStatus::Building { .. }) {
                self.built_hash = None;
            }
            match ev {
                Event::Frame { step, spikes, probes, .. } => {
                    if self.built_hash.is_some() {
                        self.history.ingest_frame(step, &spikes, &probes, &self.probe_layout);
                        self.history.ingest_weights(step, &probes, &self.weight_layout);
                        self.doc.recordings_dirty = true;
                    }
                }
                Event::Stats { ns_per_neuron_step, ns_per_syn_event, realtime_factor } => {
                    self.last_stats = Some((ns_per_neuron_step, ns_per_syn_event, realtime_factor));
                }
                Event::Error { code, message } => {
                    self.game_emit(crate::game::GameEvent::EngineError { code: code.clone() });
                    let text = format!("The engine reported a problem: {message} (code {code}).");
                    if !self.lab_tools() && needs_full_engine(&code, &message) {
                        self.log_message(&text);
                        self.toast(NEEDS_FULL_ENGINE_TOAST);
                    } else if self.lab_tools() || !quiet_for_learners(&code) {
                        self.toast(text);
                    } else {
                        self.log_message_only(text);
                    }
                    self.errors.push_back((code, message));
                    while self.errors.len() > ERROR_CAP {
                        self.errors.pop_front();
                    }
                }
                Event::ComponentLoaded { id, .. } => {
                    self.loaded.insert(id);
                }
                Event::Ready { .. } | Event::Built { .. } => {}
            }
        }
        n
    }

    pub(crate) fn run_transport(&mut self, cmd: TransportCmd) {
        if matches!(cmd, TransportCmd::SeekTo(_) | TransportCmd::ConfirmRewind(_)) && self.built_hash.is_none() {
            self.toast("Saved recordings can be reviewed, but cannot rewind a live engine. Start a new run to simulate this network.");
            return;
        }
        let starts = matches!(cmd, TransportCmd::Run | TransportCmd::Step | TransportCmd::Build)
            || matches!(cmd, TransportCmd::Toggle) && !self.transport.running && self.research.playback.is_none();
        if starts && self.lab_tools() && (self.needs_build() || matches!(cmd, TransportCmd::Build)) && self.doc.recordings_dirty && !self.transport.replacement_approved {
            self.transport.replacement = Some(crate::transport::RecordingReplacement::Transport(cmd));
            return;
        }
        if let TransportCmd::InspectAt(step) = cmd {
            let step = step.min(self.history.max_step_seen);
            self.transport.inspected_step = Some(step);
            self.transport.follow = false;
            // the Scope shows the moment picked and what follows it: Rewind to 0 ms shows the run's start (N6)
            let t = step as f64 * self.history.dt_ms;
            self.plot_view.t_end = t + self.window_ms;
            self.plot_view.review_t = Some(t);
            return;
        }
        if let TransportCmd::SeekTo(step) = cmd {
            if self.lab_tools() && step < self.history.latest_step.unwrap_or(0) {
                self.transport.pending_rewind = Some(step);
                return;
            }
        }
        if self.lesson_transport_intercept(cmd) {
            return;
        }
        if self.research_transport_intercept(cmd) || self.test_run_intercept(cmd) {
            return;
        }
        if !self.status.can_command() {
            return;
        }
        if let TransportCmd::SeekTo(s) | TransportCmd::ConfirmRewind(s) = cmd {
            self.history.truncate_after(s);
            self.transport.pending_rewind = None;
            self.transport.inspected_step = None;
            self.transport.follow = true;
        }
        let was_running = self.transport.running;
        match cmd {
            TransportCmd::Step => self.counters.steps += 1,
            TransportCmd::SpeedChanged => self.counters.speed_changes += 1,
            TransportCmd::Pause if was_running => self.counters.pauses += 1,
            TransportCmd::Toggle if was_running => self.counters.pauses += 1,
            _ => {}
        }
        let needs = self.needs_build();
        let mut st = self.transport.clone();
        let cmds = transport_commands(cmd, &mut st, needs, || self.do_build());
        self.transport = st;
        self.outbox.extend(cmds);
    }

    /// Writes the final positions of a running tidy animation into the model.
    pub fn finish_tidy(&mut self) {
        if let Some(a) = self.tidy_anim.take() {
            for (id, pos) in &a.to {
                if let Some(p) = self.model.pops.get_mut(id) {
                    p.pos = *pos;
                }
            }
            self.pending_fit = true;
        }
    }

    pub fn flip_selection(&mut self) {
        let pops = self.selection.pops();
        if pops.is_empty() {
            return;
        }
        self.undo.record("Flip", None, &self.model);
        for p in pops {
            if let Some(pop) = self.model.pops.get_mut(&p) {
                pop.flipped = !pop.flipped;
            }
        }
    }

    pub fn tidy_now(&mut self, animate: bool) {
        if self.model.pops.is_empty() {
            return;
        }
        self.finish_tidy();
        self.undo.record("Tidy", None, &self.model);
        let r = tidy(&self.model, &self.catalog);
        if animate && !self.settings.reduce_motion {
            for (id, f) in &r.flipped {
                if let Some(p) = self.model.pops.get_mut(id) {
                    p.flipped = *f;
                }
            }
            let from = self.model.pops.iter().map(|(id, p)| (*id, p.pos)).collect();
            self.tidy_anim = Some(TidyAnim { from, to: r.pos, start_s: self.now_s });
        } else {
            apply_tidy(&mut self.model, &r);
            self.pending_fit = true;
        }
    }

    pub fn do_undo(&mut self) {
        self.finish_tidy();
        let before = self.model.clone();
        if let Some(label) = self.undo.undo(&mut self.model) {
            self.sync_changed_live_parameters(&before);
            self.after_undo();
            self.toast(format!("Undid: {label}"));
        }
    }

    pub fn do_redo(&mut self) {
        self.finish_tidy();
        let before = self.model.clone();
        if let Some(label) = self.undo.redo(&mut self.model) {
            self.sync_changed_live_parameters(&before);
            self.after_undo();
            self.toast(format!("Redid: {label}"));
        }
    }

    fn after_undo(&mut self) {
        self.selection.prune(&self.model);
        self.probes.prune(&self.model);
        self.interaction = InteractionState::Idle;
    }

    fn sync_changed_live_parameters(&mut self, before: &NetworkModel) {
        if !self.status.is_built() || self.built_hash != Some(self.model.structure_hash(&self.catalog)) {
            return;
        }
        let restored_structure = self.built_hash != Some(before.structure_hash(&self.catalog));
        for pop in self.model.pops.values() {
            let Some(ir) = self.catalog.get(&pop.component) else { continue };
            for decl in ir.params.iter().filter(|decl| decl.live) {
                let value = self.model.param(pop.id, &decl.name).unwrap_or(decl.default);
                if restored_structure || before.param(pop.id, &decl.name) != Some(value) {
                    self.outbox.push(Command::SetParam { pop: pop.id.engine_id(), name: decl.name.clone(), value });
                }
            }
        }
    }

    pub fn delete_selection(&mut self) {
        self.lesson_delete_filter();
        if self.selection.items.is_empty() {
            return;
        }
        self.undo.record("Delete", None, &self.model);
        for p in self.selection.pops() {
            self.model.remove_pop(p);
        }
        for j in self.selection.projs() {
            self.model.remove_proj(j);
        }
        self.selection.clear();
        self.selection.prune(&self.model);
        self.probes.prune(&self.model);
    }

    pub fn apply_command(&mut self, c: AppCommand) {
        let size = self.canvas_rect.size();
        match c {
            AppCommand::ToggleRun => self.bench_run(),
            AppCommand::Step if self.guess_pending() => self.toast(GUESS_FIRST),
            AppCommand::Step => self.run_transport(TransportCmd::Step),
            AppCommand::Build => self.run_transport(TransportCmd::Build),
            AppCommand::SeekStart => self.run_transport(TransportCmd::SeekTo(0)),
            AppCommand::DeleteSelection => self.delete_selection(),
            AppCommand::Escape => {
                // the first Esc leaves a focused text box and arrives here as a shortcut: on the welcome card it still
                // means "not now" (A3)
                if matches!(self.game.screen, crate::game::GameScreen::Welcome(_)) {
                    crate::game::ui::apply(self, vec![crate::game::ui::Action::Profile(crate::game::ui::profile::ProfileAction::SkipWelcome)]);
                } else if self.ws.drawer.take().is_none() {
                    self.escape_this_frame = true;
                }
            }
            AppCommand::FitView => {
                let sel: Vec<_> = self.selection.pops().iter().filter_map(|p| self.model.body(*p)).collect();
                let bounds = sel.into_iter().reduce(|a, b| a.union(b)).or_else(|| self.model.bounds());
                self.view = ViewTransform::fit_clear(bounds, size);
            }
            AppCommand::ResetView => self.view = ViewTransform::reset_centered(size),
            AppCommand::ZoomIn => self.view.zoom_at(self.canvas_rect.min, self.canvas_rect.center(), KEY_ZOOM_STEP),
            AppCommand::ZoomOut => self.view.zoom_at(self.canvas_rect.min, self.canvas_rect.center(), 1.0 / KEY_ZOOM_STEP),
            AppCommand::SelectAll => {
                for id in self.model.pops.keys() {
                    self.selection.add(SelItem::Pop(*id));
                }
            }
            AppCommand::TogglePerf => self.show_perf = !self.show_perf,
            AppCommand::Undo => self.do_undo(),
            AppCommand::Redo => self.do_redo(),
            AppCommand::Flip => self.flip_selection(),
            AppCommand::Save => {
                if self.lesson.is_none() {
                    self.save();
                }
            }
            AppCommand::Open => {
                if self.lesson.is_none() {
                    self.apply_menu(MenuAction::Open);
                }
            }
            AppCommand::New => {
                if self.lesson.is_none() {
                    self.request(PendingAction::New);
                }
            }
            AppCommand::SaveAs => {
                if self.lesson.is_none() {
                    self.apply_menu(MenuAction::SaveAs);
                }
            }
            AppCommand::OpenExample => {
                if self.lesson.is_none() {
                    self.apply_menu(MenuAction::Examples);
                }
            }
            AppCommand::ExportSpikes => self.apply_menu(MenuAction::Export(crate::export::ExportKind::SpikesCsv)),
            AppCommand::Settings => self.apply_menu(MenuAction::Settings),
            AppCommand::Quit => self.apply_menu(MenuAction::Quit),
            AppCommand::WorkspaceLearn => self.go_home(),
            AppCommand::WorkspaceLab => self.set_lab_tools(false),
            AppCommand::WorkspaceResearch => self.set_lab_tools(true),
            AppCommand::RunToEnd => self.apply_menu(MenuAction::RunToEnd),
            AppCommand::ReloadComponents => self.apply_menu(MenuAction::ReloadComponents),
            AppCommand::Help => self.show_help = !self.show_help,
            AppCommand::NetworkActions => self.construction.open = true,
            AppCommand::CompleteCircuit => self.complete_circuit(),
        }
    }

    /// The first time a neuron the student already had turns into a brake (all its links inhibit), say why it
    /// changed colour (DN8).
    fn tell_brake_colour(&mut self) {
        let brakes: std::collections::BTreeSet<PopId> = self.model.pops.keys().copied().filter(|id| crate::colors::pop_role(&self.model, &self.catalog, *id) == crate::colors::PopRole::Inhibitory).collect();
        let turned = brakes.iter().find(|id| !self.brake_pops.contains(id) && self.known_pops.contains(id)).and_then(|id| self.model.pops.get(id)).map(|p| p.name.clone());
        if let Some(name) = turned.filter(|_| !self.brake_told) {
            self.brake_told = true;
            self.toast(format!("{name} only brakes now, so it turns pink: brake neurons are pink."));
        }
        self.brake_pops = brakes;
        self.known_pops = self.model.pops.keys().copied().collect();
    }

    /// The bench shows a cell smaller than `MIN_CELL_PX` (DN7).
    fn cells_too_small(&self) -> bool {
        self.model.pops.values().any(|p| crate::canvas::is_cell(&self.model, &self.catalog, p.id) && 2.0 * crate::paint::cell_radius(self.view.w2s_rect(egui::Pos2::ZERO, crate::geom::body_rect(p.pos, p.size))) < MIN_CELL_PX)
    }

    /// A part just added refits the view only when it would be off-screen (or under the Coach band), or when it is
    /// the first part and too small to read and turn (DN7); else nothing on the bench moves between gestures (L4).
    fn refit_for_new(&self, id: crate::ids::PopId, canvas: egui::Rect) -> bool {
        let first = self.model.pops.len() == 1 && self.cells_too_small();
        first || self.model.body(id).is_some_and(|b| !in_view(&self.view, canvas, crate::hit::part_extent(b)))
    }

    pub(crate) fn apply_palette(&mut self, events: Vec<PaletteEvent>) {
        let events = self.lesson_filter_palette(events);
        for e in events {
            match e {
                PaletteEvent::CreateAtCenter(id) => {
                    self.finish_tidy();
                    let mut w = self.view.s2w(self.canvas_rect.min, self.canvas_rect.center());
                    if let Some(bounds) = self.model.bounds().filter(|bounds| bounds.expand(24.0).intersects(crate::geom::body_rect(w, 100))) {
                        w = egui::pos2(bounds.right() + crate::geom::body_rect(w, 100).width() / 2.0 + 32.0, bounds.center().y);
                    }
                    self.undo.record(&format!("Add {}", part_word(&self.catalog, &id)), None, &self.model);
                    let wires = crate::hit::wire_polylines(&self.model, &self.catalog);
                    if let Some(p) = self.model.add_part(&self.catalog, &id, w) {
                        crate::hit::settle_part(&mut self.model, p, &wires, self.view.s2w_rect(self.canvas_rect.min, crate::geom::clear_area(self.canvas_rect)));
                        self.selection.select_only(SelItem::Pop(p));
                        if self.lab_tools() {
                            self.show_dock_tab(DockTab::Inspector);
                        }
                        self.pending_fit |= self.refit_for_new(p, self.canvas_rect);
                    }
                }
                PaletteEvent::LoadDemo => self.request(PendingAction::LoadDemo),
                PaletteEvent::PreferredSynapse(s) => {
                    self.preferred_synapse = s;
                    self.link_inhibit = false;
                }
                PaletteEvent::NewLinkKind(k) => {
                    self.preferred_synapse = crate::palette::link_synapse(k).to_string();
                    self.link_inhibit = k == crate::palette::LinkKind::Inhibit;
                }
                PaletteEvent::ShowDocs(id) => {
                    self.docs_target = DocsTarget::Component(id);
                    self.show_dock_tab(DockTab::Docs);
                }
                PaletteEvent::OpenGallery => self.show_gallery = true,
                PaletteEvent::Inject(id) => self.choose_electrode_target(id),
            }
        }
    }

    pub(crate) fn apply_edits(&mut self, edits: Vec<InspectorEdit>) {
        for e in edits {
            let Some(e) = self.lesson_filter_edit(e) else { continue };
            match e {
                InspectorEdit::Select(item) => {
                    self.show_target(&match item { SelItem::Pop(p) => Target::Pop(p), SelItem::Proj(j) => Target::Proj(j) });
                }
                InspectorEdit::LessonControl(pop, name, v) => self.set_lesson_control(&pop, &name, v),
                InspectorEdit::Flip => self.flip_selection(),
                InspectorEdit::OpenSource(id) => self.edit_component_source(Some(id)),
                InspectorEdit::Docs(t) => {
                    self.docs_target = t;
                    self.show_dock_tab(DockTab::Docs);
                }
                InspectorEdit::Rename(p, name) => {
                    self.undo.record("Rename", Some(UndoKey::Rename(p)), &self.model);
                    if let Some(pop) = self.model.pops.get_mut(&p) {
                        pop.name = name;
                    }
                }
                InspectorEdit::Size(p, n) => {
                    self.undo.record("Resize", Some(UndoKey::Size(p)), &self.model);
                    if let Some(pop) = self.model.pops.get_mut(&p) {
                        pop.size = n.max(1);
                    }
                    self.selection.prune(&self.model);
                    self.probes.prune(&self.model);
                }
                InspectorEdit::Param(p, name, value) => {
                    let decl = self
                        .model
                        .pops
                        .get(&p)
                        .and_then(|pop| self.catalog.get(&pop.component))
                        .and_then(|ir| ir.params.iter().find(|d| d.name == name))
                        .cloned();
                    if let Some(decl) = decl {
                        let word = self.model.pops.get(&p).map_or_else(|| name.clone(), |pop| param_word(&self.catalog, &pop.component, &name));
                        self.undo.record(&format!("Change {word}"), Some(UndoKey::Param(p, name.clone())), &self.model);
                        let (v, outcome) = param_outcome(p, &decl, value, self.engine_has_model());
                        self.model.set_param(p, &name, v);
                        if let ParamOutcome::SendLive(cmd) = outcome {
                            self.outbox.push(*cmd);
                        }
                    }
                }
                InspectorEdit::Proj(j, edit) => {
                    let (label, key) = match &edit {
                        ProjEdit::Weight(_) => ("Change link".to_string(), Some(UndoKey::Weight(j))),
                        ProjEdit::Delay(_) => ("Change link".to_string(), Some(UndoKey::Delay(j))),
                        ProjEdit::Param(n, _) => ("Change link".to_string(), Some(UndoKey::ProjParam(j, n.clone()))),
                        ProjEdit::Conn(_) | ProjEdit::Kind(_) => ("Change link".to_string(), None),
                    };
                    self.undo.record(&label, key, &self.model);
                    crate::inspector::apply_proj_edit(&mut self.model, &self.catalog, j, edit);
                }
                InspectorEdit::DeleteSelection => self.delete_selection(),
            }
        }
    }

    /// Sends probe changes to a built engine and keeps the probe layout in step. A part added since the build is
    /// unknown to the engine: its probe goes with the next build.
    pub(crate) fn sync_probes(&mut self) {
        if !matches!(self.status, EngineStatus::Built { .. } | EngineStatus::Building { .. }) || self.built_hash != Some(self.model.structure_hash(&self.catalog)) {
            return;
        }
        self.probes.prune(&self.model);
        let desired = self.probes.desired(&self.model, &self.catalog);
        let diff = self.probes.diff(&desired);
        if diff.is_empty() {
            return;
        }
        self.outbox.extend(probe_commands(&diff, &self.model, &self.catalog));
        for (pop, neurons) in &diff {
            let prefix = format!("{}.", pop.engine_id());
            self.probe_layout.retain(|k, _| !k.starts_with(&prefix));
            if neurons.is_empty() {
                continue;
            }
            if let Some(state) = self.model.pops.get(pop).and_then(|p| self.catalog.first_probe_state(&p.component)) {
                self.probe_layout.insert(probe_key(*pop, state), (*pop, neurons.clone()));
            }
        }
        self.probes.mark_sent(&desired);
    }

    pub(crate) fn apply_ui_actions(&mut self, actions: &[Action]) -> ApplyOutcome {
        let ctx = ApplyCtx { catalog: &self.catalog, origin: self.canvas_rect.min };
        let outcome = apply_actions(actions, &mut self.model, &mut self.selection, &mut self.probes, &mut self.view, &ctx);
        if self.lesson.is_none() && actions.iter().any(|a| matches!(a, Action::SelectOnly(_) | Action::FocusNeuron(_))) {
            self.show_dock_tab(DockTab::Inspector);
        }
        outcome
    }

    fn fix_touches_lesson_parts(&self, fix: &Fix) -> bool {
        match fix {
            Fix::SetParam { pop, .. } | Fix::ScaleExcitatoryWeightsInto { pop, .. } | Fix::AddRandomSpikes { pop } => self.lesson_pinned_pop(*pop),
            Fix::SetDelay { proj, .. } | Fix::MakeInhibitory { proj } | Fix::ConnectAll { proj } | Fix::SetStrength { proj, .. } | Fix::RemoveLink { proj } => self.lesson_pinned_proj(*proj),
            Fix::SetDt(_) => true,
        }
    }

    fn apply_problem_event(&mut self, e: ProblemEvent) {
        match e {
            ProblemEvent::ApplyFix(k) => {
                let Some((label, fix)) = self.problems.get(k).and_then(|p| p.fix.clone()) else { return };
                if self.lesson.is_some() {
                    // a lesson part changes only through the step's controls; the student's own parts are fixed freely
                    if let Fix::SetParam { pop, name, value } = &fix {
                        let lp = self.lesson.as_ref().and_then(|r| r.pop_map.iter().find(|(_, id)| *id == pop).map(|(k, _)| k.clone()));
                        if let Some(lp) = lp {
                            self.set_lesson_control(&lp, name, *value);
                            return;
                        }
                    }
                    if self.fix_touches_lesson_parts(&fix) {
                        self.toast("Locked during the lesson.");
                        return;
                    }
                }
                let before = self.model.clone();
                self.undo.record(&label, None, &before);
                let pairing = self.pairing();
                apply_fix(&fix, &mut self.model, &self.catalog, pairing);
                self.sync_changed_live_parameters(&before);
                self.toast(format!("Fixed: {label}"));
            }
            ProblemEvent::ShowMe(k) => {
                let Some(t) = self.problems.get(k).map(|p| p.target.clone()) else { return };
                self.show_target(&t);
                self.highlight = Some((t, self.now_s + 2.5));
            }
            ProblemEvent::LearnWhy(c) => {
                self.docs_target = DocsTarget::Concept(c);
                self.show_dock_tab(DockTab::Docs);
            }
        }
    }

    /// Select the target and pan so it is in view (zoom unchanged).
    fn show_target(&mut self, t: &Target) {
        let centre = match t {
            Target::Pop(p) => {
                self.selection.select_only(SelItem::Pop(*p));
                self.model.body(*p).map(|b| (b, b.center()))
            }
            Target::Proj(j) => {
                self.selection.select_only(SelItem::Proj(*j));
                crate::hit::link_geoms(&self.model, &self.catalog).get(j).map(|g| {
                    let r = egui::Rect::from_points(&g.pts);
                    (r, r.center())
                })
            }
            _ => None,
        };
        if let Some((rect, c)) = centre {
            let screen = self.view.w2s_rect(self.canvas_rect.min, rect);
            if !self.canvas_rect.contains_rect(screen) {
                let want = self.canvas_rect.center();
                let have = self.view.w2s(self.canvas_rect.min, c);
                self.view.pan(want - have);
            }
        }
    }

    pub fn apply_lesson_event(&mut self, e: LessonEvent) {
        match e {
            LessonEvent::Start(i) => self.request(PendingAction::StartLesson(i)),
            LessonEvent::Leave => self.request(PendingAction::LeaveLesson),
            LessonEvent::Restart => self.request(PendingAction::RestartLesson),
            LessonEvent::ShowFinished => self.show_finished(),
            LessonEvent::WatchDemo => self.start_demo(),
            LessonEvent::StopDemo => self.stop_demo(),
            LessonEvent::Next => self.lesson_next(),
            LessonEvent::Back => self.lesson_back(),
            LessonEvent::Goto(i) => self.lesson_goto(i),
            LessonEvent::RunExperiment if self.on_live_step() => {
                if !self.transport.running {
                    self.run_transport(TransportCmd::Run);
                }
            }
            LessonEvent::RunExperiment => {
                if crate::tutorial::experiments_allowed(self) {
                    self.start_experiment(false)
                } else {
                    self.toast(crate::tutorial::avail::READ_ONLY_TOAST);
                }
            }
            LessonEvent::StopExperiment => self.stop_experiment(),
            LessonEvent::FinishNow => {
                self.transport.speed_slider = 1.0;
                self.run_transport(TransportCmd::SpeedChanged);
            }
            LessonEvent::SetControl(p, n, v) => self.set_lesson_control(&p, &n, v),
            LessonEvent::SetProjControl(j, n, v) => self.set_lesson_proj_control(&j, &n, v),
            LessonEvent::Choose(k) => {
                if let Some(run) = self.lesson.as_mut() {
                    let c = run.current;
                    run.steps[c].draft_choice = Some(k);
                }
            }
            LessonEvent::SetNumeric(v) => {
                if let Some(run) = self.lesson.as_mut() {
                    let c = run.current;
                    run.steps[c].draft_numeric = v;
                    run.steps[c].numeric_touched = true;
                }
            }
            LessonEvent::LockGuess => self.lock_guess(),
            LessonEvent::SetText(t) => {
                if let Some(run) = self.lesson.as_mut() {
                    let c = run.current;
                    run.steps[c].draft_text = t;
                }
            }
            LessonEvent::SubmitReflection => self.submit_reflection(),
            LessonEvent::Pick(k) => self.pick_option(k),
            LessonEvent::ShowAnswer => self.show_answer(),
            LessonEvent::CompleteCircuit => self.complete_circuit(),
            LessonEvent::MoreHint => self.more_hint(),
            LessonEvent::OpenDocs(t) => {
                self.docs_target = t;
                self.show_dock_tab(DockTab::Docs);
            }
            LessonEvent::NextLesson if crate::tutorial::running_tutorial(self).is_some() => {
                crate::tutorial::apply_actions(self, vec![crate::tutorial::TutAction::NextLesson]);
            }
            LessonEvent::NextLesson => {
                if let Some(e) = self.lesson.as_ref().map(|r| r.entry) {
                    self.request(PendingAction::StartLesson(e + 1));
                }
            }
            LessonEvent::GoDeeper => {
                if let Some(id) = crate::tutorial::running_tutorial(self) {
                    crate::tutorial::open_reference(self, &id, None, None);
                }
            }
            LessonEvent::FixCard => self.show_fix_card = true,
        }
    }

    /// What the bench bar shows.
    pub(crate) fn bench_info(&self, mode: crate::workspace::BarMode) -> crate::ribbon::BenchInfo {
        use crate::ribbon::{Dot, LessonMenu};
        let (crumb, rename, dots, lesson, run_step) = match &self.lesson {
            Some(r) => {
                let crumb = self.lesson_crumb(r);
                let reach = r.first_not_done();
                let dots = r
                    .lesson
                    .steps
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let d = if i == r.current { Dot::Current } else if r.steps[i].done { Dot::Done } else if i <= reach { Dot::Open } else { Dot::Locked };
                        (d, s.title.clone())
                    })
                    .collect();
                let menu = LessonMenu { demo: !r.lesson.steps[r.current].demo.is_empty(), demo_running: r.demo.is_some(), answer: self.answer_offered(), complete: self.step_builds(), deeper: self.lesson_has_deeper() };
                (crumb, None, dots, Some(menu), !self.on_live_step() && crate::lesson::panel::step_runs(r))
            }
            None => {
                // just the network's name: "Rhythm maker", "My network 2", "My network" while unnamed (M6)
                let crumb = crate::filemenu::network_label(&self.doc.title).to_string();
                (crumb, Some(self.doc.title.clone()), Vec::new(), None, false)
            }
        };
        let mut transport = self.transport_info();
        if self.guess_pending() {
            transport.enabled = false;
            transport.disabled_tip = GUESS_FIRST;
        }
        crate::ribbon::BenchInfo { transport, mode, crumb, rename, dots, lab_tools: self.lab_tools(), run_step, lesson }
    }

    /// A lesson run step whose network can only stay silent: nothing pushes any neuron (Critic N9).
    pub(crate) fn lesson_needs_drive(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.capture.is_none() && crate::lesson::panel::step_runs(r)) && crate::problems::nothing_drives(&self.model, &self.catalog)
    }

    /// A guess step waits for its guess: running now would show the answer before Lock in (Critic N2).
    pub(crate) fn guess_pending(&self) -> bool {
        self.lesson.as_ref().is_some_and(|r| r.capture.is_none() && r.steps[r.current].answer.is_none() && matches!(r.lesson.steps[r.current].body, bionet_lesson::StepBody::Prediction { .. }))
    }

    /// The bench bar's breadcrumb of a lesson: "Spark \u{203a} 1.1 Make it fire", "Spark \u{203a} Challenge: Metronome",
    /// else "Textbook 2.3 \u{203a} title" (Textbook track), "Extra lab \u{203a} title".
    pub(crate) fn lesson_crumb(&self, r: &LessonRun) -> String {
        let short = r.lesson.id.strip_prefix(crate::tutorial::data::PATH_PREFIX);
        let path = &self.tutorial.data.path;
        if let Some(p) = path.project.as_ref().filter(|p| Some(p.id.as_str()) == short) {
            return format!("Open project \u{203a} {}", p.title);
        }
        let found = short.and_then(|id| path.stages.iter().find_map(|s| s.lessons.iter().find(|e| e.id == id).map(|e| (s, e))));
        match found {
            Some((stage, e)) => match (e.kind, e.number()) {
                (crate::tutorial::data::PathKind::Lesson, Some(n)) => format!("{} \u{203a} {n} {}", stage.title, e.title),
                (crate::tutorial::data::PathKind::Challenge, _) => format!("{} \u{203a} Challenge: {}", stage.title, e.title),
                _ => format!("{} \u{203a} {}", stage.title, e.title),
            },
            None => {
                let number = self.lessons.get(r.entry).map_or(r.entry + 1, |e| e.number);
                format!("{} \u{203a} {}", crate::lesson::text::place_label(&r.lesson.id, number), r.lesson.title)
            }
        }
    }

    /// Apply what was pressed in the bench bar.
    fn apply_bench_bar(&mut self, out: crate::ribbon::BenchOut) {
        use crate::ribbon::BarItem;
        if out.home {
            self.go_home();
        }
        if out.run {
            self.bench_run();
        }
        if out.restart {
            self.restart_run();
        }
        for c in out.cmds {
            self.run_transport(c);
        }
        if out.run_protocol {
            self.run_to_end();
        }
        for e in out.edits {
            match e {
                crate::transport::EditCmd::Undo => self.do_undo(),
                crate::transport::EditCmd::Redo => self.do_redo(),
                crate::transport::EditCmd::Tidy => self.tidy_now(true),
                crate::transport::EditCmd::Flip => self.flip_selection(),
            }
        }
        if let Some(i) = out.goto {
            self.lesson_goto(i);
        }
        if let Some(on) = out.lab_tools {
            self.set_lab_tools(on);
        }
        if let Some(name) = out.rename.filter(|n| !n.is_empty()) {
            self.doc.title = name;
        }
        match out.item {
            Some(BarItem::RestartLesson) => self.apply_lesson_event(LessonEvent::Restart),
            Some(BarItem::ExitLesson) => self.apply_lesson_event(LessonEvent::Leave),
            Some(BarItem::WatchDemo) => self.apply_lesson_event(LessonEvent::WatchDemo),
            Some(BarItem::StopDemo) => self.apply_lesson_event(LessonEvent::StopDemo),
            Some(BarItem::ShowAnswer) => self.apply_lesson_event(LessonEvent::ShowFinished),
            Some(BarItem::Complete) => self.apply_lesson_event(LessonEvent::CompleteCircuit),
            Some(BarItem::GoDeeper) => self.apply_lesson_event(LessonEvent::GoDeeper),
            Some(BarItem::Help) => self.show_help = true,
            Some(BarItem::Settings) => self.show_settings = true,
            None => {}
        }
    }

    /// Restart in the bench bar, without a question (F7): on the free bench a test run of a set length from 0 ms
    /// (N6); in lessons and with Lab tools a rebuild that runs on.
    pub fn restart_run(&mut self) {
        if self.restart_is_test_run() {
            self.start_test_run();
            return;
        }
        self.run_transport(TransportCmd::Build);
        self.run_transport(TransportCmd::Run);
    }

    fn restart_is_test_run(&self) -> bool {
        self.lesson.is_none() && !self.lab_tools()
    }

    /// Run in the bench bar and Space: on a lesson's run step the step's experiment (the card's Run, D9), while it
    /// plays pause and resume, otherwise run continuously.
    pub fn bench_run(&mut self) {
        if self.guess_pending() {
            self.toast(GUESS_FIRST);
            return;
        }
        let step_run = !self.on_live_step() && self.lesson.as_ref().is_some_and(|r| r.capture.is_none() && crate::lesson::panel::step_runs(r));
        if step_run && !self.transport.running {
            self.apply_lesson_event(LessonEvent::RunExperiment);
        } else {
            self.run_transport(TransportCmd::Toggle);
        }
    }

    /// The running lesson has reading for the Go deeper drawer (a Textbook-track lesson).
    fn lesson_has_deeper(&self) -> bool {
        crate::tutorial::running_tutorial(self).is_some()
    }

    /// A next lesson follows the running one.
    fn has_next_lesson(&self) -> bool {
        let Some(run) = self.lesson.as_ref() else { return false };
        if run.entry == self.tutorial.n_builtin && crate::tutorial::running_tutorial(self).is_some() {
            crate::tutorial::running_tutorial(self).and_then(|id| self.tutorial.next_lesson(&id)).is_some()
        } else {
            self.lessons.get(run.entry + 1).is_some_and(|e| e.lesson.is_ok())
        }
    }

    fn lesson_ui_ctx<'a>(&'a self, practice_note: Option<&'a str>, game: Option<&'a crate::game::ui::strip::GameStripCtx>) -> LessonUiCtx<'a> {
        LessonUiCtx {
            lessons: &self.lessons,
            progress: &self.progress,
            run: self.lesson.as_ref(),
            model: &self.model,
            catalog: &self.catalog,
            experiments_allowed: self.lesson_experiments_allowed() && crate::tutorial::experiments_allowed(self),
            game,
            engine_is_mock: self.engine_name.as_deref() == Some("mock"),
            practice_note,
            has_answer: self.has_answer(),
            answer_offered: self.answer_offered(),
            can_complete: self.step_builds(),
            deeper: self.lesson_has_deeper(),
            live_running: self.transport.running,
            nothing_drives: self.lesson_needs_drive(),
            bar_speed: crate::transport::speed_from_slider(self.transport.speed_slider),
            group_rates: self.test_step_rates(),
        }
    }

    /// Each neuron group's rate once the current written step's own run is over (M4); empty otherwise.
    fn test_step_rates(&self) -> Vec<(String, f64)> {
        let Some(run) = self.lesson.as_ref() else { return Vec::new() };
        let step = &run.lesson.steps[run.current];
        if !crate::lesson::run::reflection_runs(step) || run.capture.is_some() || !run.results.runs.contains_key(&step.id) {
            return Vec::new();
        }
        let rates = crate::canvas::group_rates(&self.model, &self.history, self.history.t_ms());
        let neuron = |p: &crate::model::Population| self.catalog.get(&p.component).is_some_and(|c| c.kind == bionet_core::ir::Kind::Neuron);
        self.model.pops.values().filter(|p| neuron(p)).map(|p| (p.name.clone(), rates.get(&p.id).copied().unwrap_or(0.0))).collect()
    }

    /// What the end card's buttons do.
    fn apply_end_card(&mut self, e: crate::lesson::CelebrateEvent) {
        use crate::lesson::CelebrateEvent as CE;
        let entry = self.lesson.as_ref().map(|r| r.entry);
        match e {
            CE::Replay => self.request(PendingAction::RestartLesson),
            CE::BackToLessons => self.go_home(),
            CE::Remix => self.remix_lesson(),
            CE::HandIn => self.hand_in_and_tell(None),
            CE::AskName => crate::home::open_name_prompt(self),
            CE::NextLesson if crate::tutorial::running_tutorial(self).is_some() => crate::tutorial::apply_actions(self, vec![crate::tutorial::TutAction::NextLesson]),
            CE::NextLesson => {
                if let Some(e) = entry {
                    self.request(PendingAction::StartLesson(e + 1));
                }
            }
        }
    }

    fn transport_info(&self) -> TransportInfo {
        TransportInfo {
            browsing: self.game_page_open(),
            status_label: self.status.label(),
            enabled: self.status.can_command() && !self.game_page_open(),
            t_ms: self.history.t_ms(),
            step: self.history.latest_step.unwrap_or(0),
            min_step: self.history.earliest_step(),
            max_step: self.history.max_step_seen,
            dt_ms: self.history.dt_ms,
            realtime: self.last_stats.map(|s| s.2),
            // only after a build, and only when the network changed since (P1-9)
            dirty: (self.built_hash.is_some() || self.history.latest_step.is_some()) && self.needs_build(),
            last_error: self.errors.back().cloned(),
            can_rewind: self.built_hash.is_some(),
            run_to_ms: self.test_run.as_ref().map(|r| r.target as f64 * self.model.dt_ms),
            restart_ms: self.restart_is_test_run().then(|| crate::testrun::length_ms(&self.model)),
            protocol: (self.lab_tools() && self.lesson.is_none()).then(|| crate::transport::ProtocolInfo {
                duration_ms: self.doc.extras.protocol.duration_ms,
                timed_changes: self.doc.extras.protocol.steps.len(),
                running: self.research.playback.is_some(),
                enabled: self.status.can_command() && !self.model.pops.is_empty() && !self.game_page_open(),
            }),
            edit: Some(crate::transport::EditInfo {
                can_undo: self.undo.can_undo(),
                can_redo: self.undo.can_redo(),
                undo_tip: format!("Undo: {} (Ctrl+Z)", self.undo.undo_label().unwrap_or("")),
                redo_tip: format!("Redo: {} (Ctrl+Y)", self.undo.redo_label().unwrap_or("")),
                can_tidy: !self.model.pops.is_empty() && self.lesson.is_none(),
                can_flip: !self.selection.pops().is_empty(),
            }),
            disabled_tip: if self.game_page_open() { "Close the game page first." } else { match self.status {
                EngineStatus::Handshaking => "The engine is still starting. You can already build your network.",
                EngineStatus::Failed(_) => "The engine stopped. Click the engine label at the top right for details.",
                EngineStatus::Disconnected => "No engine is connected.",
                _ => "",
            } },
        }
    }

    /// The whole UI for one frame. Used by eframe and by headless mode.
    pub fn frame(&mut self, ui: &mut egui::Ui, cpu_usage_s: Option<f32>) {
        let t0 = Instant::now();
        let ctx = ui.ctx().clone();
        self.now_s = ctx.input(|i| i.time);
        if self.settings.theme == crate::theme::ThemeChoice::System {
            let sys = ctx.system_theme();
            if sys != self.last_system_theme {
                self.last_system_theme = sys;
                self.apply_settings_pending = true;
            }
        }
        if self.apply_settings_pending {
            crate::settings::apply_to_ctx(&ctx, &self.settings);
            ui.set_style(ctx.global_style());
            self.apply_settings_pending = false;
        }

        // engine events, lesson bookkeeping, simulated time
        let events = self.pump_engine();
        self.perf.events_last_frame = events;
        if self.pump_limited {
            ctx.request_repaint();
        }
        if let Some(s) = self.splash.as_mut() {
            let settled = matches!(self.status, EngineStatus::Ready | EngineStatus::Built { .. } | EngineStatus::Building { .. } | EngineStatus::Failed(_));
            s.update(self.now_s, settled);
        }
        if !self.lab_tools() && self.offer_practice_engine() {
            // D8: learners never choose an engine; a slow start simply uses the built-in one
            self.engine.fall_back_now();
        }
        if self.lesson.is_none() {
            self.route_engine();
        }
        self.lesson_tick();
        self.research_tick();
        self.test_run_tick();
        crate::tutorial::tick(self);
        crate::mynetworks::tick(self);
        crate::handin::tick(self);
        self.editor_poll();
        let t_now = self.history.t_ms();
        if self.transport.running {
            self.counters.sim_ms_run += (t_now - self.t_prev).max(0.0);
        }
        self.t_prev = t_now;
        if let Some(a) = self.tidy_anim.take() {
            let (m, fin) = a.at(self.now_s);
            for (id, pos) in m {
                if let Some(p) = self.model.pops.get_mut(&id) {
                    p.pos = pos;
                }
            }
            if fin {
                self.pending_fit = true;
            } else {
                self.tidy_anim = Some(a);
            }
        }
        // shortcuts, before any widget
        if self.screen == Screen::Bench && !self.show_gallery && !self.construction.open && self.transport.pending_rewind.is_none() && self.transport.replacement.is_none() {
            for c in collect_shortcuts(&ctx) {
                self.apply_command(c);
            }
        }
        // close request
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            if !self.lab_tools() {
                self.keep_student_network();
            } else if self.dirty() || self.doc.recordings_dirty {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pending = Some(PendingAction::Quit);
            }
        }
        if self.quit_requested {
            self.quit_requested = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // problems
        self.problems = check_network(&ProblemCtx {
            model: &self.model,
            catalog: &self.catalog,
            history: &self.history,
            running_or_ran: self.transport.running || self.history.latest_step.is_some(),
            built: self.status.is_built(),
            engine_name: self.content_engine(),
            load_errors: &self.catalog_errors,
        });
        // during a lesson: no hints that contradict the task, and the panel starts collapsed (P1-8)
        if let Some(run) = self.lesson.as_ref() {
            let pops: BTreeSet<PopId> = run.pop_map.values().copied().collect();
            self.problems = crate::problems::lesson_filter(std::mem::take(&mut self.problems), &pops);
        }
        let in_lesson = self.lesson.is_some();
        if in_lesson != self.problems_lesson_mode {
            self.problems_lesson_mode = in_lesson;
            self.problems_open = !in_lesson;
        }

        let bench = crate::theme::bench(&ctx);
        self.pop_colors = crate::colors::population_colors(&self.model, &self.catalog).into_iter().map(|(id, c)| (id, bench.ink(c))).collect();
        self.tell_brake_colour();
        let tk = crate::theme::tokens(&ctx);
        let top_frame = |m: egui::Margin| egui::Frame::new().fill(tk.bg_base).inner_margin(m);
        // panels first, central panel last
        let menu_margin = if self.titlebar == crate::titlebar::TitlebarMode::Custom { egui::Margin { left: 6, right: 0, top: 0, bottom: 0 } } else { egui::Margin::symmetric(10, 4) };
        // Home has no menus; with the system frame the row would be an empty strip, so it is left out (⚙ sits on Home)
        let title_row = !(self.screen == Screen::Home && self.titlebar == crate::titlebar::TitlebarMode::System);
        let menu = if title_row { egui::Panel::top("menu").exact_size(crate::theme::TOPBAR_MENU_H).frame(top_frame(menu_margin)).show(ui, |ui| self.menu_bar(ui)).inner } else { Vec::new() };
        if self.screen == Screen::Home && !menu.is_empty() {
            self.open_bench();
        }
        for a in menu {
            self.apply_menu(a);
        }
        if self.lesson.is_some() {
            // whatever opened a lesson, it runs on the bench
            self.screen = Screen::Bench;
        }
        match self.screen {
            Screen::Home => {
                match self.home_ui {
                    Some(home) => {
                        egui::CentralPanel::default().frame(top_frame(egui::Margin::ZERO)).show(ui, |ui| home(ui, self));
                    }
                    None => self.course_home(ui),
                }
                self.settings_ui(&ctx);
                self.file_windows_ui(&ctx);
            }
            Screen::Bench => self.bench_frame(ui, &ctx),
        }
        self.autosave_tick();
        if ctx.input(|i| i.pointer.any_released()) {
            self.undo.seal();
        }
        let title = self.window_title();
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        self.flush();

        // toasts (extend `anim_until` while they move), then the repaint policy
        self.toasts.retain(|(_, exp)| *exp > self.now_s);
        self.toasts_ui(&ctx);
        let anim_active = self.anim_until.active(self.now_s);
        let animating = self.lesson.as_ref().is_some_and(|r| r.demo.is_some() || r.capture.is_some() || r.celebrate.is_some())
            || self.tidy_anim.is_some()
            || self.highlight.is_some();
        if self.transport.running || anim_active || animating || matches!(self.status, EngineStatus::Handshaking | EngineStatus::Building { .. }) {
            ctx.request_repaint();
        }
        if self.show_help {
            let mut open = true;
            egui::Window::new(crate::theme::b("Help").size(18.0))
                .default_width(600.0)
                .max_height((ctx.content_rect().height() - 64.0).max(160.0))
                .vscroll(true)
                .open(&mut open)
                .show(&ctx, help_ui);
            if !open {
                self.show_help = false;
            }
        }
        self.rewind_confirmation_ui(&ctx);
        self.recording_replacement_ui(&ctx);
        self.construction_ui(&ctx);
        self.splash_ui_frame(&ctx);
        if self.titlebar == crate::titlebar::TitlebarMode::Custom {
            crate::titlebar::resize_edges_ui(&ctx);
        }
        self.perf.record(t0.elapsed().as_secs_f32() * 1000.0, cpu_usage_s.map(|s| s * 1000.0));
        if self.show_perf {
            overlay_ui(&ctx, &self.perf);
        }
    }

    /// The bench: bench bar, guide or shelf, Details, Scope and canvas, then everything drawn over the canvas.
    fn bench_frame(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let ctx = ctx.clone();
        let tk = crate::theme::tokens(&ctx);
        let top_frame = |m: egui::Margin| egui::Frame::new().fill(tk.bg_base).inner_margin(m);
        let screen_w = ctx.content_rect().width();
        let edit_locked = self.lesson_edit_locked();
        let layout = crate::workspace::bench_layout(screen_w, ctx.content_rect().height());
        let binfo = self.bench_info(layout.bar);
        let bar = egui::Panel::top("bench_bar").exact_size(crate::ribbon::BENCH_BAR_H).frame(top_frame(egui::Margin::symmetric(10, 6))).show(ui, |ui| crate::ribbon::bench_bar_ui(ui, &mut self.transport, &binfo)).inner;
        self.apply_bench_bar(bar);
        let panels = self.panels();
        if panels.status_bar && self.lab_tools() {
            let sb_frame = egui::Frame::new().fill(tk.bg_base).inner_margin(egui::Margin::symmetric(10, 2));
            egui::Panel::bottom("status_bar").exact_size(crate::workspace::STATUS_BAR_H).frame(sb_frame).show(ui, |ui| crate::workspace::status_bar_ui(ui, self));
        }
        if panels.components {
            self.guide_column(ui, &ctx, layout);
        }
        let right = self.right_tab();
        let column = right.is_some() && (self.lab_tools() || layout.details == crate::workspace::DetailsMode::Column);
        if column {
            self.right_column(ui, &ctx, layout, screen_w);
        } else {
            self.dock_rect = egui::Rect::NOTHING;
        }
        self.scope_strip(ui, layout);
        if right.is_some() && !column {
            self.details_sheet(&ctx, layout);
        }
        let before_canvas = self.model.clone();
        let coach_accent = self.lesson_needs_drive();
        if self.highlight.as_ref().is_some_and(|(_, until)| *until <= self.now_s) {
            self.highlight = None;
        }
        let phase = self.highlight.as_ref().map(|(t, _)| (t.clone(), (self.now_s % 1.0) as f32));
        let offer_learn = self.offer_learn();
        let (pairing, link_kind, fit_extra, rate_badges) = (self.pairing(), self.new_link_kind(), self.lesson_ghost_bounds(), self.rate_badges_shown().then(|| self.transport.inspected_step.map_or(self.history.t_ms(), |k| k as f64 * self.history.dt_ms)));
        let link_delays = self.lab_tools() || self.path_stage().is_none_or(|s| s >= 5);
        let out = {
            let mut st = CanvasFrameState {
                model: &mut self.model,
                catalog: &self.catalog,
                view: &mut self.view,
                interaction: &mut self.interaction,
                selection: &mut self.selection,
                probes: &mut self.probes,
                history: &self.history,
                preferred_synapse: &self.preferred_synapse,
                link_kind,
                pairing,
                escape: self.escape_this_frame,
                pending_fit: &mut self.pending_fit,
                fit_extra,
                prev_rect: self.canvas_rect,
                look: self.settings.look(),
                highlight: phase,
                locked: edit_locked,
                pop_colors: &self.pop_colors,
                now_s: self.now_s,
                problems: &self.problems,
                coach_accent,
                dials: crate::dial::DialAccess::for_lesson(self.lesson.as_ref()),
                rate_badges,
                link_delays,
                offer_learn,
                covered: self.dock_rect,
            };
            egui::CentralPanel::default_margins().show(ui, |ui| canvas_ui(ui, &mut st)).inner
        };
        self.paint_lesson_ghosts(&ctx, out.rect); // engine lane: E1 ghost slots
        self.escape_this_frame = false;
        self.apply_edits(out.edits.clone());
        if let Some(e) = out.coach.clone() {
            self.apply_problem_event(e);
        }
        self.show_fix_card |= out.fix_card;
        if out.actions.iter().any(|a| matches!(a, Action::CreateProjection { .. })) {
            self.undo.record("Connect", None, &before_canvas);
        }
        if out.actions.iter().any(|a| matches!(a, Action::MovePops { .. })) && self.drag_start_model.is_none() {
            self.drag_start_model = Some(before_canvas.clone());
        }
        let mut committed = false;
        if out.actions.iter().any(|a| matches!(a, Action::CommitMove { .. })) {
            if let Some(m) = self.drag_start_model.take() {
                self.undo.record("Move", None, &m);
            }
            committed = true;
        }
        if !committed && matches!(self.interaction, InteractionState::Idle) {
            self.drag_start_model = None;
        }
        if let Some((name, _)) = &out.dropped {
            if !edit_locked && out.outcome.structural_change {
                self.undo.record(&format!("Add {}", part_word(&self.catalog, name)), None, &before_canvas);
                if let Some(p) = self.selection.single_pop() {
                    self.pending_fit |= self.refit_for_new(p, out.rect);
                }
            }
        }
        // a new link whose curve leaves the view refits, so every wire stays in sight (Designer later 4)
        if out.actions.iter().any(|a| matches!(a, Action::CreateProjection { .. })) {
            let shown = |r: egui::Rect| in_view(&self.view, out.rect, r);
            if let Some(g) = self.selection.single_proj().and_then(|j| crate::hit::link_geoms(&self.model, &self.catalog).remove(&j)) {
                self.pending_fit |= !shown(egui::Rect::from_points(&crate::links::flatten(&g.pts, crate::links::LINK_SAMPLES)));
            }
        }
        self.counters.pans += out.actions.iter().filter(|a| matches!(a, Action::Pan(_))).count() as u64;
        self.canvas_rect = out.rect;
        // Details opens on a click on a part or a link, not when a part is added or linked (F15)
        let clicked = out.actions.iter().any(|a| matches!(a, Action::SelectOnly(_) | Action::ToggleSelect(_) | Action::FocusNeuron(_)));
        if clicked || (out.outcome.structural_change && self.lab_tools()) {
            self.show_dock_tab(DockTab::Inspector);
        }
        if self.selection.items.is_empty() {
            self.ws.details_open = false;
        }
        self.perf.drawn_neurons = out.drawn_neurons;
        self.perf.mesh_vertices = out.mesh_vertices;
        if let Some(t) = out.outcome.toast {
            self.toast(t);
        }
        self.overlays(&ctx);
        self.game_frame(&ctx);

        // probes follow the selection (never while an experiment is being captured)
        if self.lesson.as_ref().is_none_or(|r| r.capture.is_none()) {
            crate::instruments::sync_pins(&mut self.instruments, &self.model, &mut self.probes, self.lesson.is_some());
            self.sync_probes();
        }
    }


    /// The left column: the guide while a lesson runs (its end card once it is done), else the shelf. Narrow windows
    /// fold it to a rail that opens over the canvas.
    fn guide_column(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, layout: crate::workspace::BenchLayout) {
        let tk = crate::theme::tokens(ctx);
        let frame = egui::Frame::new().fill(tk.bg_base).inner_margin(egui::Margin::same(16));
        // a narrow window opens the folded guide on each new step, so its words are read before the canvas (D16)
        let step = self.lesson.as_ref().map(|r| (r.lesson.id.clone(), r.current));
        if layout.rail && step.is_some() && step != self.ws.rail_step {
            self.ws.rail_open = true;
            self.ws.rail_step = step;
        }
        if layout.rail && !self.ws.rail_open {
            let label = self.lesson.as_ref().map_or_else(|| "Parts".to_string(), |r| format!("{}/{}", r.current + 1, r.steps.len()));
            let open = egui::Panel::left("guide_rail").exact_size(crate::workspace::RAIL_W).frame(egui::Frame::new().fill(tk.bg_base).inner_margin(egui::Margin::symmetric(4, 12))).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let r = crate::widgets::icon_button(ui, crate::icons::Icon::ChevronRight, if self.lesson.is_some() { "Open the guide" } else { "Open the parts" }, true, false);
                    ui.label(crate::theme::muted(label, &tk).size(crate::theme::TYPE_EYEBROW));
                    r.clicked()
                }).inner
            }).inner;
            if open {
                self.ws.rail_open = true;
            }
            return;
        }
        let panel = egui::Panel::left("left_pane").exact_size(layout.guide_w).frame(frame);
        let mut close_rail = false;
        let mut events = Vec::new();
        let mut end_ev = None;
        let mut pal = Vec::new();
        let show = |this: &mut Self, ui: &mut egui::Ui, events: &mut Vec<LessonEvent>, end_ev: &mut Option<crate::lesson::CelebrateEvent>, pal: &mut Vec<PaletteEvent>, close_rail: &mut bool| {
            // the guide reads at the body size of the redesign (15 px; Designer 02 §6)
            ui.style_mut().text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(crate::theme::TYPE_BODY));
            if layout.rail && crate::widgets::button_small(ui, crate::widgets::Kind::Ghost, Some(crate::icons::Icon::ChevronLeft), "Hide", true).clicked() {
                *close_rail = true;
            }
            if let Some(mut c) = this.lesson.as_mut().and_then(|r| r.celebrate.take()) {
                let (lesson, has_next) = {
                    let run = this.lesson.as_ref().expect("lesson");
                    (run.lesson.clone(), this.has_next_lesson())
                };
                let ask_name = crate::home::ask_name_due(this, &crate::home::path_progress(this));
                let by_app = this.completed_by_app();
                *end_ev = crate::lesson::celebrate::end_card_ui(ui, &lesson, has_next, ask_name, by_app, &mut c);
                if let Some(run) = this.lesson.as_mut() {
                    run.celebrate = Some(c);
                }
            } else if this.lesson.is_some() {
                // a step that asks the student to add parts keeps the shelf reachable under the card (D4)
                // ... until its parts are in place: then the card gets the room back (DN4); a Learn link to build is
                // picked on the shelf (R3), other links snap to the lesson's kind
                let builds = this.lesson.as_ref().is_some_and(|r| {
                    let step = &r.lesson.steps[r.current];
                    let learn = |id: &str| r.lesson.network.projs.iter().any(|q| q.id == id && crate::defaults::is_learn_synapse(&q.synapse));
                    step.free_build.is_some()
                        || step.build.iter().any(|b| {
                            // a link drawn with the other kind keeps the strip, and its link kinds, until it is fixed (M1)
                            let shelf = match b {
                                bionet_lesson::BuildSlot::Pop(_) => true,
                                bionet_lesson::BuildSlot::Proj(id) => learn(id) || r.proj_map.get(id).is_some_and(|j| r.wrong_kind.contains(j)),
                            };
                            shelf && !r.ghosts.present(&this.model, b)
                        })
                });
                let w = ui.available_width();
                let total = ui.available_height();
                let ref_active = this.content_engine() == Some("bionet-ref");
                let allowed = this.lesson_allowed_parts();
                let needed = this.lesson_needed_parts();
                let shelf = crate::palette::ShelfCtx { catalog: &this.catalog, preferred_synapse: &this.preferred_synapse, link_kind: this.new_link_kind(), locked: this.lesson_edit_locked(), ref_active, allow: allowed.as_deref(), compact: true };
                // a build step's shelf is one compact strip of the parts it uses, so the card keeps its goals, Run and
                // result in view (D6, T2, ruling 4); other parts lists keep the full shelf under the card
                let strip = builds && crate::palette::strip_fits(&shelf);
                let card_h = match (builds, strip) {
                    (true, true) => (total - crate::palette::strip_height(&shelf, w) - 8.0).max(240.0).min(total),
                    (true, false) => (total * 0.58).max(240.0).min(total),
                    _ => total,
                };
                let note = crate::tutorial::practice_note(this);
                let game = this.game_strip_ctx();
                let cx = this.lesson_ui_ctx(note.as_deref(), game.as_ref());
                ui.allocate_ui(egui::vec2(w, card_h), |ui| {
                    ui.set_min_height(card_h);
                    events.extend(crate::lesson::lesson_tab_ui(ui, &cx));
                });
                if builds {
                    ui.separator();
                    if strip {
                        pal.extend(crate::palette::shelf_strip(ui, &shelf, &needed));
                    } else {
                        pal.extend(palette_ui(ui, &shelf, &mut this.ws.palette_search));
                    }
                }
            } else {
                let ref_active = this.content_engine() == Some("bionet-ref");
                let compact = this.lab_tools();
                let edit_locked = this.lesson_edit_locked();
                let allowed = this.lesson_allowed_parts();
                let shelf = crate::palette::ShelfCtx { catalog: &this.catalog, preferred_synapse: &this.preferred_synapse, link_kind: this.new_link_kind(), locked: edit_locked, ref_active, allow: allowed.as_deref(), compact };
                pal.extend(crate::dock::clipped_to_panel(ui, |ui| palette_ui(ui, &shelf, &mut this.ws.palette_search)));
            }
        };
        // the open guide pushes the canvas aside, also in a narrow window, so it never covers what it asks for (D4)
        let r = panel.show(ui, |ui| show(self, ui, &mut events, &mut end_ev, &mut pal, &mut close_rail));
        self.guide_rect = r.response.rect;
        if close_rail {
            self.ws.rail_open = false;
        }
        self.apply_palette(pal);
        for e in events {
            self.apply_lesson_event(e);
        }
        if let Some(e) = end_ev {
            self.apply_end_card(e);
        }
    }

    /// The right column: Lab tools tabs, or the learner's Details / Go deeper / part help with a close button.
    fn right_column(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, layout: crate::workspace::BenchLayout, screen_w: f32) {
        let tk = crate::theme::tokens(ctx);
        let top_frame = |m: egui::Margin| egui::Frame::new().fill(tk.bg_base).inner_margin(m);
        let lab = self.lab_tools();
        let dock_id = crate::dock::panel_id(ui);
        let dock_room = ui.available_rect_before_wrap().width();
        let dock_w = if lab {
            match self.settings.dock_width {
                Some(w) => crate::dock::shown_width(w, screen_w),
                None => crate::dock::default_width(self.workspace, screen_w, dock_room),
            }
        } else {
            layout.details_w
        };
        crate::dock::prime(ctx, dock_id, dock_w);
        let side = egui::Panel::right(crate::dock::PANEL_SALT)
            .resizable(lab)
            .default_size(dock_w)
            .size_range(egui::Rangef::new(if lab { DOCK_MIN_W } else { dock_w }, if lab { dock_max_width(screen_w) } else { dock_w }))
            .frame(top_frame(egui::Margin::symmetric(14, 10)))
            .show(ui, |ui| crate::dock::clipped_to_panel(ui, |ui| self.right_contents(ui)));
        self.dock_rect = side.response.rect;
        if lab {
            let ev = crate::dock::edge_event(ctx, dock_id, dock_w.min(dock_room), side.response.rect.width());
            self.dock_edge_event(ctx, ev, dock_id, screen_w);
        }
        self.apply_side(side.inner);
    }

    /// Details as a floating sheet over the canvas (1180: its right edge; 900: its bottom).
    fn details_sheet(&mut self, ctx: &egui::Context, layout: crate::workspace::BenchLayout) {
        let tk = crate::theme::tokens(ctx);
        let canvas = self.canvas_rect;
        let (pos, pivot, size) = match layout.details {
            crate::workspace::DetailsMode::Bottom => {
                let screen = ctx.content_rect();
                (egui::pos2(canvas.left(), screen.bottom()), egui::Align2::LEFT_BOTTOM, egui::vec2(canvas.width(), (screen.height() * 0.42).max(300.0)))
            }
            _ => (canvas.right_top() + egui::vec2(-10.0, 10.0), egui::Align2::RIGHT_TOP, egui::vec2(layout.details_w, (canvas.height() - 20.0).max(200.0))),
        };
        let out = egui::Area::new(egui::Id::unique("details_sheet")).order(egui::Order::Foreground).pivot(pivot).fixed_pos(pos).show(ctx, |ui| {
            crate::widgets::overlay_frame(&tk).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(size.x - 28.0);
                ui.set_height(size.y - 28.0);
                self.right_contents(ui)
            }).inner
        });
        self.dock_rect = out.response.rect;
        self.apply_side(out.inner);
    }

    fn right_contents(&mut self, ui: &mut egui::Ui) -> crate::sidedock::SidedockOut {
        let lab = self.lab_tools();
        let offer_learn = self.offer_learn();
        let tab = self.right_tab().unwrap_or(DockTab::Inspector);
        self.dock_tab = tab;
        let lock = self.lesson.as_ref().filter(|_| self.lesson_selection_pinned()).map(|run| InspectLock {
            changeable: run.lesson.steps[run.current]
                .controls
                .changeable
                .iter()
                .filter_map(|c| run.pop_map.get(&c.pop).map(|id| (*id, c.pop.clone(), c.name.clone())))
                .collect(),
            kind_open: self.selection.single_proj().is_some_and(|j| run.wrong_kind.contains(&j)),
        });
        let content_engine = self.content_engine().map(str::to_owned);
        let rcx = crate::tutorial::reader::ReaderCtx {
            run: self.lesson.as_ref(),
            catalog: &self.catalog,
            progress: &self.progress,
            engine_name: content_engine.as_deref(),
            now_s: self.now_s,
            reduce_motion: self.settings.reduce_motion,
        };
        let mut tut_actions = Vec::new();
        let mut tut_anim = None;
        let reader_on = self.tutorial.reader_lesson.is_some();
        let rst = &mut self.research;
        let mut research_tab = |ui: &mut egui::Ui, tab: DockTab| crate::research::tab_ui(ui, rst, tab);
        let tst = &mut self.tutorial;
        let mut reference = |ui: &mut egui::Ui| {
            let (a, anim) = crate::tutorial::reader::reference_ui(ui, tst, &rcx);
            tut_actions.extend(a);
            if anim.is_some() {
                tut_anim = anim;
            }
        };
        let mut cx = SidedockCtx {
            tab: &mut self.dock_tab,
            problems: &self.problems,
            problems_open: &mut self.problems_open,
            inspector: InspectorCtx {
                catalog: &self.catalog,
                model: &self.model,
                selection: &self.selection,
                history: &self.history,
                lock: lock.as_ref(),
                pop_colors: &self.pop_colors,
                offer_learn,
            },
            docs_target: &self.docs_target,
            catalog: &self.catalog,
            reference: if reader_on { Some(&mut reference) } else { None },
            research: if lab { Some(&mut research_tab) } else { None },
            tabs: crate::workspace::dock_tabs(self.workspace, false),
            lab,
        };
        let out = sidedock_ui(ui, &mut cx);
        if let Some(a) = tut_anim {
            self.anim_until.extend(a);
        }
        crate::tutorial::apply_actions(self, tut_actions);
        out
    }

    fn apply_side(&mut self, side: crate::sidedock::SidedockOut) {
        if side.close {
            self.ws.drawer = None;
            if self.ws.drawer.is_none() && self.dock_tab == DockTab::Inspector {
                self.selection.clear();
            }
        }
        self.apply_edits(side.inspector_edits);
        if let Some(t) = side.docs_nav {
            self.docs_target = t;
        }
        for e in side.problem_events {
            self.apply_problem_event(e);
        }
    }

    /// The Scope strip under the canvas (the canvas and its plots share a column). The rewind view sits on top of it
    /// while the run is paused with data.
    fn scope_strip(&mut self, ui: &mut egui::Ui, layout: crate::workspace::BenchLayout) {
        let tk = crate::theme::tokens(ui.ctx());
        if !self.panels().plots {
            return;
        }
        let tinfo = self.transport_info();
        let review = !self.transport.running && tinfo.max_step > 0 && self.lesson.as_ref().is_none_or(|r| r.capture.is_none());
        let mut tr = self.transport.clone();
        let lab_tools = self.lab_tools();
        let mut cx = PlotsCtx {
            model: &self.model,
            history: &self.history,
            catalog: &self.catalog,
            focus: self.selection.focus,
            window_ms: &mut self.window_ms,
            follow: &mut self.transport.follow,
            running: self.transport.running,
            view: &mut self.plot_view,
            pop_colors: &self.pop_colors,
            bench: crate::theme::bench(ui.ctx()),
            now_s: self.now_s,
            lab_tools,
            evidence: self.lesson.as_ref().map(|r| r.evidence()).unwrap_or_default(),
            watched: self.lesson.as_ref().and_then(|r| r.watched()),
            lesson_step: self.lesson.as_ref().map(|r| (r.entry, r.current)),
        };
        let live = crate::instruments::InstrumentsLive {
            model: &self.model,
            history: &self.history,
            catalog: &self.catalog,
            selection: &self.selection,
            running: self.transport.running,
            now_s: self.now_s,
            engine_name: self.engine_name.as_deref(),
        };
        let st = &mut self.instruments;
        // the rewind view sits in the Scope's own header row, so the plots keep their height (craft 11); with
        // instrument tabs in that row it keeps a row of its own
        let inline_review = review && st.panels.is_empty();
        let mut cmds = Vec::new();
        let focus_req = egui::Panel::bottom("plots")
            .resizable(true)
            .default_size(layout.scope_h + 28.0)
            .min_size(120.0)
            .max_size(scope_max_h(ui.available_height(), layout.scope_h))
            .frame(egui::Frame::new().fill(tk.bg_base).inner_margin(egui::Margin::symmetric(12, 8)))
            .show(ui, |ui| {
                if review && !inline_review {
                    cmds = crate::ribbon::review_scrubber(ui, &mut tr, &tinfo);
                }
                let top = ui.available_rect_before_wrap();
                let focus = crate::instruments::bottom_panel_ui(ui, &mut cx, st, &live);
                if inline_review {
                    let right = top.right() - if lab_tools { 110.0 } else { 0.0 };
                    let row = egui::Rect::from_min_max(egui::pos2(top.left() + 64.0, top.top()), egui::pos2(right, top.top() + crate::instruments::STRIP_H));
                    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::left_to_right(egui::Align::Center)));
                    cmds = crate::ribbon::review_scrubber(&mut child, &mut tr, &tinfo);
                }
                focus
            })
            .inner;
        if review {
            self.transport.scrub_target = tr.scrub_target;
            self.transport.inspected_step = tr.inspected_step;
            self.transport.follow |= tr.follow && tr.inspected_step.is_none();
        }
        for c in cmds {
            self.run_transport(c);
        }
        // an input's raster row selects it; it has no voltage to show (N8)
        let input = |n: &NeuronRef| self.model.pops.get(&n.pop).and_then(|p| self.catalog.get(&p.component)).is_some_and(|ir| ir.kind == bionet_core::ir::Kind::Input);
        if let Some(n) = focus_req {
            let a = if input(&n) { Action::SelectOnly(SelItem::Pop(n.pop)) } else { Action::FocusNeuron(n) };
            self.apply_ui_actions(&[a]);
        }
    }

    fn toasts_ui(&mut self, ctx: &egui::Context) {
        use crate::anim::{toast_phase, TOAST_IN_S, TOAST_OUT_S};
        use crate::icons::Icon;
        use crate::widgets::{self, Kind, Status, ToastKind};
        let rm = self.settings.reduce_motion;
        let now = self.now_s;
        let t = crate::theme::tokens(ctx);
        if self.toasts.is_empty() {
            return;
        }
        for (text, exp) in &self.toasts {
            if exp.is_infinite() {
                continue; // sticky: drawn still, needs no repaint
            }
            let created = *exp - toast_seconds(text);
            if rm {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((*exp - now).max(0.0)));
                continue;
            }
            if now < created + TOAST_IN_S {
                self.anim_until.extend(created + TOAST_IN_S);
            }
            if now >= *exp - TOAST_OUT_S {
                self.anim_until.extend(*exp);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64((*exp - TOAST_OUT_S - now).max(0.0)));
            }
        }
        let mut close: Vec<usize> = Vec::new();
        let mut details = false;
        egui::Area::new(egui::Id::unique("toasts"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(self.canvas_rect.left_bottom() + egui::vec2(16.0, -16.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for (k, (text, exp)) in self.toasts.iter().enumerate() {
                    let sticky = exp.is_infinite();
                    let (dx, op) = if sticky { (0.0, 1.0) } else { toast_phase(now, *exp, toast_seconds(text), rm) };
                    let kind = widgets::toast_kind(text);
                    let (st, col) = match kind {
                        ToastKind::Info => (Status::Info, t.info),
                        ToastKind::Success => (Status::Pass, t.success),
                        ToastKind::Warning => (Status::Warning, t.warning),
                        ToastKind::Error => (Status::Error, t.danger),
                    };
                    ui.horizontal(|ui| {
                        ui.add_space(16.0 + dx);
                        ui.scope(|ui| {
                            ui.set_opacity(op);
                            let out = widgets::overlay_frame(&t).show(ui, |ui| {
                                ui.set_min_width(240.0);
                                ui.set_max_width(380.0);
                                ui.horizontal_top(|ui| {
                                    ui.add_space(4.0);
                                    widgets::status_mark(ui, st, now, rm);
                                    ui.add(egui::Label::new(text.as_str()).wrap());
                                });
                                if sticky {
                                    ui.horizontal(|ui| {
                                        ui.add_space(28.0);
                                        if crate::hostclient::is_fallback_text(text) && widgets::button_small(ui, Kind::Secondary, None, TOAST_DETAILS, true).clicked() {
                                            details = true;
                                            close.push(k);
                                        }
                                        if widgets::button_small(ui, Kind::Ghost, None, TOAST_CLOSE, true).clicked() {
                                            close.push(k);
                                        }
                                    });
                                }
                            });
                            let r = out.response.rect;
                            let stripe = egui::Rect::from_min_max(r.min + egui::vec2(1.0, 1.0), egui::pos2(r.min.x + 4.0, r.max.y - 1.0));
                            ui.painter().rect_filled(stripe, egui::CornerRadius { nw: crate::theme::R_LG - 1, sw: crate::theme::R_LG - 1, ne: 0, se: 0 }, col);
                            // a timed toast goes away on a click (it has no buttons that the click could hide)
                            if !sticky && ui.interact(r, ui.scope_id().with_salt(egui::IdSalt::new(("toast", k))), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                close.push(k);
                            }
                        });
                    });
                }
            });
        for k in close {
            if let Some(entry) = self.toasts.get_mut(k) {
                entry.1 = now; // removed by the retain at the start of the next toast pass
            }
        }
        if details {
            self.show_engine_info = true;
        }
        let _ = Icon::Info;
    }

    fn splash_ui_frame(&mut self, ctx: &egui::Context) {
        let Some(mut s) = self.splash.take() else { return };
        let look = self.settings.look();
        let now = self.now_s;
        if s.visible(now, look.reduce_motion) {
            let offer = self.offer_practice_engine();
            match crate::splash::splash_ui(ctx, &mut s, now, look, offer) {
                crate::splash::SplashOut::Continue => s.dismiss(now),
                crate::splash::SplashOut::UseBuiltIn => {
                    s.dismiss(now);
                    self.apply_menu(MenuAction::UsePracticeEngine);
                }
                crate::splash::SplashOut::None => {}
            }
            if look.reduce_motion {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
            } else {
                self.anim_until.extend(now + 0.1);
            }
            self.splash = Some(s);
        }
    }

    /// Everything drawn on top of the canvas and the windows.
    /// The Settings window (bench and Home).
    fn settings_ui(&mut self, ctx: &egui::Context) {
        if self.show_settings {
            let mut open = true;
            let mut confirm = self.settings_confirm_reset;
            let mut s = self.settings.clone();
            let ws_before = self.settings.workspace;
            let mut gf = self.game.core.profile.settings.game_features;
            let student_choice = self.game.core.teacher.game_features == crate::game::profile::GameFeatures::StudentChoice;
            let game_on = self.game.enabled();
            let out = crate::settings::settings_window(ctx, &mut open, &mut s, &mut confirm, student_choice.then_some(&mut gf), self.titlebar_forced, game_on);
            self.game_set_features(gf);
            self.settings_confirm_reset = confirm;
            self.show_settings = open;
            if out.changed {
                let ws = s.workspace;
                self.settings = s;
                crate::settings::apply_to_ctx(ctx, &self.settings);
                crate::storage::write_json(self.paths.settings().as_deref(), &self.settings);
                // only a change of the start workspace itself switches; another setting never throws the student
                // out of a workspace a lesson or a menu opened for this run (D7)
                if ws != ws_before {
                    self.set_workspace(ws);
                }
            }
            if out.reset_progress {
                self.reset_all_progress();
            }
            if let Some(t) = out.restart_toast {
                self.toast(t);
            }
        }
    }

    fn overlays(&mut self, ctx: &egui::Context) {
        let canvas = self.canvas_rect;
        // empty canvas
        if self.model.pops.is_empty() && self.lesson.is_none() {
            match crate::onboarding::empty_canvas_ui(ctx, canvas, self.examples.len(), self.workspace, self.status == EngineStatus::Handshaking) {
                Some(crate::onboarding::EmptyEvent::Open) => self.apply_menu(MenuAction::Open),
                Some(crate::onboarding::EmptyEvent::NetworkActions) => self.construction.open = true,
                Some(crate::onboarding::EmptyEvent::LoadDemo) => self.request(PendingAction::LoadDemo),
                Some(crate::onboarding::EmptyEvent::BrowseExamples) => self.show_gallery = true,
                None => {}
            }
        }
        // one callout at the step's object and the demo caption (instructions live in the guide only, D9)
        let mut events = Vec::new();
        if let Some(run) = self.lesson.as_ref() {
            if run.celebrate.is_none() && run.demo.is_none() {
                crate::lesson::hud::callout(ctx, canvas, run, &self.model, &self.view);
            }
            if let Some(cap) = run.demo.as_ref().and_then(|d| d.caption.clone()) {
                egui::Area::new(egui::Id::unique("demo_caption"))
                    .order(egui::Order::Foreground)
                    .pivot(egui::Align2::CENTER_TOP)
                    .fixed_pos(canvas.center_top() + egui::vec2(0.0, 12.0))
                    .show(ctx, |ui| {
                        crate::widgets::overlay_frame(&crate::theme::tokens(ctx)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let tk = crate::theme::tokens(ctx);
                                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                                crate::icons::paint(ui.painter(), r.center(), 14.0, crate::icons::Icon::Play, tk.accent);
                                ui.label(format!("Demo: {cap}"));
                                if crate::widgets::button_small(ui, crate::widgets::Kind::Secondary, None, "Stop demo", true).clicked() {
                                    events.push(LessonEvent::StopDemo);
                                }
                            });
                        });
                    });
            }
        }
        for e in events {
            self.apply_lesson_event(e);
        }
        // examples note and gallery
        if self.show_watch_note {
            if let Some(ex) = self.current_example.and_then(|i| self.examples.get(i)).cloned() {
                let mut open = true;
                crate::examples::what_to_watch_note(ctx, canvas, &ex, &mut open);
                self.show_watch_note = open;
            }
        }
        if self.show_gallery {
            let mut open = true;
            let picked = crate::examples::gallery_window(ctx, &mut open, &self.examples);
            self.show_gallery = open;
            if let Some(i) = picked {
                self.show_gallery = false;
                self.request(PendingAction::OpenExample(i));
            }
        }
        self.settings_ui(ctx);
        self.file_windows_ui(ctx);
        if self.show_engine_info {
            let mut open = true;
            let out = {
                let cx = crate::splash::EngineInfoCtx {
                    status: &self.status,
                    engine_name: self.engine_name.as_deref(),
                    engine_version: self.engine_version.as_deref(),
                    fallback_reason: self.fallback_reason.as_deref(),
                    can_fall_back: self.status == EngineStatus::Handshaking && self.engine.can_fall_back(),
                    backend: self.settings.backend,
                };
                crate::splash::engine_info_window(ctx, &mut open, &cx)
            };
            self.show_engine_info = open;
            if out == crate::splash::EngineInfoOut::UseBuiltIn {
                self.apply_menu(MenuAction::UsePracticeEngine);
            }
        }
        self.workspace_windows(ctx);
        self.export_window_ui(ctx);
    }

    /// The one primary entry point (P1-5): the game's world map when the game layer is on, else the course map at
    /// the lesson to continue.
    pub fn start_learning(&mut self) {
        if self.game.enabled() {
            self.game.open(crate::game::GameScreen::Map);
        } else {
            crate::tutorial::apply_actions(self, vec![crate::tutorial::TutAction::Continue]);
        }
    }

    /// Settings > Reset all progress: the lessons finished (tours, game levels, course), the game profile's stars,
    /// XP, badges and streak. Kept: notes, profile name and avatar, network files (A2).
    pub fn reset_all_progress(&mut self) {
        self.game_reset_profile();
        self.progress = Progress::default();
        crate::storage::write_json(self.paths.progress().as_deref(), &self.progress);
        let st = &mut self.tutorial.store;
        st.lessons.clear();
        st.figures.clear();
        st.last = None;
        let p = self.tutorial.store_path.clone();
        self.tutorial.store.save(p.as_deref());
        self.toast("Progress reset. Your notes and saved networks are kept.");
    }

    /// Focus a neuron programmatically (used by tests and headless scripts).
    pub fn focus_neuron(&mut self, n: NeuronRef) {
        self.apply_ui_actions(&[Action::FocusNeuron(n)]);
    }
}

fn help_ui(ui: &mut egui::Ui) {
    ui.label(crate::theme::b("Build and edit"));
    for text in [
        "1. Drag a part from the shelf onto the canvas, or click it.",
        "2. Drag from a part's dot to another part to link them. Pick Excite, Inhibit or Learn on the shelf first.",
        "3. Click a part or a link to change it in Details. Click a number to type, or drag it.",
        "4. Press Run (Space) to run your network, or Step to move one step.",
        "With Lab tools on, Network actions (Ctrl+K) and the full menus offer more: electrodes, plots and other parts.",
    ] {
        ui.label(egui::RichText::new(text));
    }
    ui.separator();
    ui.label(crate::theme::b("Keyboard"));
    egui::Grid::new(egui::Id::unique("help_keys")).num_columns(2).spacing([16.0, 4.0]).show(ui, |ui| {
        for (keys, desc) in crate::shortcuts::help_rows() {
            ui.label(crate::theme::b(keys));
            ui.label(desc);
            ui.end_row();
        }
    });
    ui.separator();
    ui.label(crate::theme::b("Mouse"));
    ui.label("mouse wheel: zoom in or out at the pointer");
    ui.label("right-drag, middle-drag or Alt+left-drag: move around");
    ui.label("left-drag on empty canvas: select several groups (Shift or Ctrl adds to the selection)");
    ui.label("drag from an output dot to another group's input dot: make a link (the sides swap when a group is flipped)");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn path_stage_from_the_lesson_id() {
        assert_eq!(path_stage_of("bionet.path.p2_1_message_across_the_gap"), Some(2));
        assert_eq!(path_stage_of("bionet.path.c5_pavlov"), Some(5));
        assert_eq!(path_stage_of("bionet.path.project_open"), Some(6));
        assert_eq!(path_stage_of("bionet.tutorial.t02_05_if_neuron"), None);
    }
    use std::rc::Rc;

    struct ScriptedClient {
        inbox: Rc<RefCell<VecDeque<Event>>>,
        sent: Rc<RefCell<Vec<Command>>>,
        hello: bool,
    }
    impl EngineClient for ScriptedClient {
        fn send(&mut self, cmd: Command) {
            self.sent.borrow_mut().push(cmd);
        }
        fn try_recv(&mut self) -> Option<Event> {
            self.inbox.borrow_mut().pop_front()
        }
        fn wants_hello(&self) -> bool {
            self.hello
        }
    }

    type Inbox = Rc<RefCell<VecDeque<Event>>>;
    type Sent = Rc<RefCell<Vec<Command>>>;

    fn make(hello: bool) -> (BioNetApp, Inbox, Sent) {
        let inbox: Inbox = Rc::default();
        let sent: Sent = Rc::default();
        let client = ScriptedClient { inbox: inbox.clone(), sent: sent.clone(), hello };
        (BioNetApp::new(Box::new(client), Catalog::builtin()), inbox, sent)
    }

    fn ready() -> Event {
        Event::Ready { protocol: PROTOCOL_VERSION, engine: "t".into(), engine_version: "0".into() }
    }

    #[test]
    fn undo_redo_live_parameter_synchronizes_engine_without_rebuilding() {
        let (mut app, _, sent) = make(false);
        app.load_demo();
        app.undo.clear();
        app.built_hash = Some(app.model.structure_hash(&app.catalog));
        app.status = EngineStatus::Built { neurons: 1450, synapses: 3 };
        app.history.latest_step = Some(42);
        app.apply_edits(vec![InspectorEdit::Param(PopId(2), "tau_m".into(), 30.0)]);
        app.flush();
        sent.borrow_mut().clear();
        app.do_undo();
        app.flush();
        assert_eq!(app.model.param(PopId(2), "tau_m"), Some(20.0));
        assert!(matches!(sent.borrow().as_slice(), [Command::SetParam { pop, name, value }] if pop == "p2" && name == "tau_m" && *value == 20.0));
        assert!(!app.needs_build());
        assert_eq!(app.history.latest_step, Some(42));
        sent.borrow_mut().clear();
        app.do_redo();
        app.flush();
        assert_eq!(app.model.param(PopId(2), "tau_m"), Some(30.0));
        assert!(matches!(sent.borrow().as_slice(), [Command::SetParam { pop, name, value }] if pop == "p2" && name == "tau_m" && *value == 30.0));
        assert_eq!(app.history.latest_step, Some(42));
        sent.borrow_mut().clear();
        app.selection.select_only(SelItem::Pop(PopId(2)));
        app.flip_selection();
        app.do_undo();
        app.flush();
        assert!(sent.borrow().is_empty(), "layout undo must not overwrite timed engine parameter changes");
    }

    #[test]
    fn restoring_built_structure_resynchronizes_live_parameters() {
        let (mut app, _, sent) = make(false);
        app.load_demo();
        app.undo.clear();
        app.built_hash = Some(app.model.structure_hash(&app.catalog));
        app.status = EngineStatus::Built { neurons: 1450, synapses: 3 };
        app.apply_palette(vec![PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        app.apply_edits(vec![InspectorEdit::Param(PopId(2), "tau_m".into(), 30.0)]);
        app.flush();
        sent.borrow_mut().clear();
        app.do_undo();
        app.flush();
        assert!(app.needs_build());
        assert!(sent.borrow().is_empty());
        app.do_undo();
        app.flush();
        assert!(!app.needs_build());
        assert!(sent.borrow().iter().any(|cmd| matches!(cmd, Command::SetParam { pop, name, value } if pop == "p2" && name == "tau_m" && *value == 20.0)), "returning to the built structure must restore parameters changed while the draft differed");
        assert!(!sent.borrow().iter().any(|cmd| matches!(cmd, Command::Build(_))));
    }

    #[test]
    fn undo_live_parameters_does_not_target_an_unmatched_engine() {
        for built_hash in [None, Some(0)] {
            let (mut app, _, sent) = make(false);
            app.load_demo();
            app.undo.clear();
            app.status = EngineStatus::Ready;
            app.apply_edits(vec![InspectorEdit::Param(PopId(2), "tau_m".into(), 30.0)]);
            app.status = EngineStatus::Built { neurons: 1450, synapses: 3 };
            app.built_hash = built_hash;
            app.do_undo();
            app.flush();
            assert_eq!(app.model.param(PopId(2), "tau_m"), Some(20.0));
            assert!(sent.borrow().is_empty());
            assert!(app.needs_build());
        }
    }

    #[test]
    fn problem_parameter_fix_synchronizes_live_engine() {
        let (mut app, _, sent) = make(false);
        app.load_demo();
        app.built_hash = Some(app.model.structure_hash(&app.catalog));
        app.status = EngineStatus::Built { neurons: 1450, synapses: 3 };
        app.problems = vec![crate::problems::Problem {
            code: "test_fix", severity: crate::problems::Severity::Info,
            title: "Quiet neuron".into(), why: "Add current".into(),
            target: Target::Pop(PopId(2)), concept: None,
            fix: Some(("Add current".into(), Fix::SetParam { pop: PopId(2), name: "i_e".into(), value: 300.0 })),
        }];
        app.apply_problem_event(ProblemEvent::ApplyFix(0));
        app.flush();
        assert_eq!(app.model.param(PopId(2), "i_e"), Some(300.0));
        assert!(matches!(sent.borrow().as_slice(), [Command::SetParam { pop, name, value }] if pop == "p2" && name == "i_e" && *value == 300.0));
    }

    #[test]
    fn requesting_rewind_preserves_recordings_until_confirmed() {
        let (mut app, _, sent) = make(false);
        app.workspace = crate::workspace::Workspace::Research;
        app.status = EngineStatus::Ready;
        app.built_hash = Some(1);
        app.history.latest_step = Some(100);
        app.history.max_step_seen = 100;
        app.history.spikes.push_back(crate::recording::SpikeRec { step: 90, pop: PopId(1), idx: 0 });
        app.run_transport(TransportCmd::SeekTo(20));
        assert_eq!(app.history.latest_step, Some(100));
        assert_eq!(app.history.spikes.len(), 1);
        app.flush();
        assert!(!sent.borrow().iter().any(|c| matches!(c, Command::Seek { .. })));
        assert_eq!(app.transport.pending_rewind, Some(20));
        app.run_transport(TransportCmd::ConfirmRewind(20));
        app.flush();
        assert_eq!(app.history.latest_step, Some(20));
        assert!(app.history.spikes.is_empty());
        assert!(sent.borrow().iter().any(|c| matches!(c, Command::Seek { step: 20 })));
    }

    #[test]
    fn inspecting_recordings_keeps_engine_running_and_all_data() {
        let (mut app, _, sent) = make(false);
        app.status = EngineStatus::Ready;
        app.history.latest_step = Some(100);
        app.history.max_step_seen = 100;
        app.history.spikes.push_back(crate::recording::SpikeRec { step: 90, pop: PopId(1), idx: 0 });
        app.transport.running = true;
        app.run_transport(TransportCmd::InspectAt(20));
        app.flush();
        assert_eq!(app.history.latest_step, Some(100));
        assert_eq!(app.history.spikes.len(), 1);
        assert!(app.transport.running);
        assert!(!app.transport.follow);
        assert_eq!(app.transport.inspected_step, Some(20));
        // the Scope shows the picked moment and what follows it (N6)
        let t = 20.0 * app.history.dt_ms;
        assert!((app.plot_view.t_end - (t + app.window_ms)).abs() < 1e-9);
        assert_eq!(app.plot_view.review_t, Some(t));
        assert!(sent.borrow().is_empty());
    }

    #[test]
    fn rebuilding_waits_before_replacing_unpreserved_recordings() {
        let (mut app, _, sent) = make(false);
        app.workspace = crate::workspace::Workspace::Research;
        app.status = EngineStatus::Ready;
        app.load_demo();
        app.history.latest_step = Some(100);
        app.history.max_step_seen = 100;
        app.doc.recordings_dirty = true;
        app.run_transport(TransportCmd::Build);
        app.flush();
        assert_eq!(app.history.latest_step, Some(100));
        assert!(app.doc.recordings_dirty);
        assert!(!sent.borrow().iter().any(|c| matches!(c, Command::Build(_))));
    }

    #[test]
    fn learners_rebuild_and_rewind_without_a_question() {
        let (mut app, _, sent) = make(false);
        app.status = EngineStatus::Ready;
        app.load_demo();
        app.history.latest_step = Some(100);
        app.history.max_step_seen = 100;
        app.doc.recordings_dirty = true;
        app.run_transport(TransportCmd::Run);
        app.flush();
        assert!(app.transport.replacement.is_none());
        assert!(sent.borrow().iter().any(|c| matches!(c, Command::Build(_))), "a changed network just rebuilds");
        app.history.latest_step = Some(100);
        app.run_transport(TransportCmd::SeekTo(20));
        assert!(app.transport.pending_rewind.is_none());
        assert_eq!(app.history.latest_step, Some(20));
    }

    #[test]
    fn restart_runs_again_from_zero_without_a_question() {
        let (mut app, _, sent) = make(false);
        app.status = EngineStatus::Ready;
        app.load_demo();
        app.run_transport(TransportCmd::Run);
        app.flush();
        app.history.latest_step = Some(500);
        app.history.max_step_seen = 500;
        app.doc.recordings_dirty = true;
        sent.borrow_mut().clear();
        app.restart_run();
        app.flush();
        assert!(app.transport.replacement.is_none());
        assert_eq!(app.history.latest_step, None, "time is back at 0 ms");
        let s = sent.borrow();
        assert!(s.iter().any(|c| matches!(c, Command::Build(_))) && matches!(s.last(), Some(Command::Step { .. })), "a test run from 0 ms: {s:?}");
        assert!(app.transport.running && app.test_run.is_some());
    }

    #[test]
    fn loading_demo_stops_old_run_and_rejects_its_queued_frames() {
        let (mut app, inbox, sent) = make(false);
        app.status = EngineStatus::Ready;
        app.built_hash = Some(1);
        app.transport.running = true;
        app.history.latest_step = Some(100);
        app.research.playback = Some(crate::research::protocol::Playback { target: 500, sent: 100, schedule: vec![], next: 0 });
        app.load_demo();
        app.flush();
        assert!(!app.transport.running);
        assert!(app.research.playback.is_none());
        assert!(app.built_hash.is_none());
        assert!(sent.borrow().iter().any(|c| matches!(c, Command::Pause)));
        inbox.borrow_mut().push_back(Event::Frame { step: 101, t_ms: 10.1, spikes: vec![], probes: vec![] });
        app.pump_engine();
        assert!(app.history.latest_step.is_none());
        assert!(!app.doc.recordings_dirty);
    }

    #[test]
    fn hello_when_wanted() {
        let (mut app, _inbox, sent) = make(true);
        app.flush();
        assert!(matches!(sent.borrow().as_slice(), [Command::Hello { protocol }] if *protocol == PROTOCOL_VERSION));
        assert_eq!(app.status, EngineStatus::Handshaking);
    }

    #[test]
    fn no_hello_when_client_handshakes() {
        let (mut app, inbox, sent) = make(false);
        app.flush();
        assert!(sent.borrow().is_empty());
        assert!(!app.sent_log.iter().any(|c| matches!(c, Command::Hello { .. })));
        assert_eq!(app.status, EngineStatus::Handshaking);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        assert_eq!(app.status, EngineStatus::Ready);
    }

    /// Item 2 of the polish pass: the Julia engine starts, then stops; one friendly notice stays on screen, the raw
    /// reason is kept for the engine window, and no second built-in engine toast follows when the built-in engine says Ready.
    #[test]
    fn fallback_reason_reaches_toast_and_pill() {
        let (mut app, inbox, _sent) = make(false);
        app.workspace = crate::workspace::Workspace::Research;
        app.flush();
        inbox.borrow_mut().push_back(Event::Ready { protocol: PROTOCOL_VERSION, engine: "bionet-julia".into(), engine_version: "1".into() });
        app.pump_engine();
        let reason = crate::hostclient::stopped_text("engine exited with code 1");
        inbox.borrow_mut().push_back(Event::Error { code: "engine_fallback".into(), message: reason.clone() });
        inbox.borrow_mut().push_back(Event::Ready { protocol: PROTOCOL_VERSION, engine: "bionet-ref".into(), engine_version: "1".into() });
        app.pump_engine();
        let want = crate::hostclient::FALLBACK_NOTICE.to_string();
        let notices: Vec<&String> = app.toasts.iter().map(|t| &t.0).filter(|t| crate::hostclient::is_fallback_text(t)).collect();
        assert_eq!(notices, vec![&want], "one friendly notice, no raw reason: {:?}", app.toasts);
        assert!(app.toasts.iter().all(|(t, e)| !crate::hostclient::is_fallback_text(t) || e.is_infinite()), "the notice stays until closed");
        assert_eq!(app.fallback_reason.as_deref(), Some(reason.as_str()));
        assert_eq!(crate::splash::fallback_details(app.fallback_reason.as_deref()), reason);
        assert!(!crate::splash::fallback_details(None).contains("Julia not found"));
    }

    #[test]
    fn flip_one_undo_step() {
        let (mut app, _i, _s) = make(true);
        app.load_demo();
        app.undo.clear();
        app.selection.add(SelItem::Pop(PopId(2)));
        app.selection.add(SelItem::Pop(PopId(3)));
        app.flip_selection();
        assert!(app.model.pops[&PopId(2)].flipped && app.model.pops[&PopId(3)].flipped);
        assert_eq!(app.undo.undo_len(), 1);
        app.do_undo();
        assert!(!app.model.pops[&PopId(2)].flipped && !app.model.pops[&PopId(3)].flipped);
    }

    #[test]
    fn undo_restores_exact() {
        let (mut app, _i, _s) = make(true);
        app.load_demo();
        app.undo.clear();
        app.undo.record("Move", None, &app.model);
        app.model.pops.get_mut(&PopId(1)).unwrap().pos = egui::pos2(-123.5, 7.25);
        let before: Vec<_> = app.model.pops.values().map(|p| (p.pos, p.flipped)).collect();
        app.tidy_now(false);
        assert_ne!(before, app.model.pops.values().map(|p| (p.pos, p.flipped)).collect::<Vec<_>>());
        app.do_undo();
        assert_eq!(before, app.model.pops.values().map(|p| (p.pos, p.flipped)).collect::<Vec<_>>());
    }

    #[test]
    fn client_failure_is_failed() {
        let (mut app, inbox, _sent) = make(false);
        inbox.borrow_mut().push_back(ready());
        inbox.borrow_mut().push_back(Event::Error { code: "fatal".into(), message: "engine lost".into() });
        app.pump_engine();
        assert_eq!(app.status, EngineStatus::Failed("engine lost".into()));
    }

    #[test]
    fn failed_build_clears_hash() {
        let (mut app, inbox, _sent) = make(true);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        app.load_demo();
        let cmds = app.do_build();
        app.outbox.extend(cmds);
        app.flush();
        assert_eq!(app.status, EngineStatus::Building { prev: None });
        assert!(app.built_hash.is_some());
        inbox.borrow_mut().push_back(Event::Error { code: "build_failed".into(), message: "x".into() });
        app.pump_engine();
        assert_eq!(app.status, EngineStatus::Ready);
        assert_eq!(app.built_hash, None);
        assert!(app.needs_build());
    }

    #[test]
    fn error_toasts_stay_longer_and_every_toast_is_logged() {
        let (mut app, _i, _s) = make(true);
        app.now_s = 10.0;
        app.toast("Could not open \u{201c}x\u{201d}: gone.");
        app.toast("Saved x.bionet.json");
        assert_eq!(app.toasts[0].1, 10.0 + ERROR_TOAST_SECONDS);
        assert_eq!(app.toasts[1].1, 10.0 + TOAST_SECONDS);
        assert_eq!(app.message_log.len(), 2);
        for k in 0..40 {
            app.toast(format!("m{k}"));
        }
        assert_eq!(app.message_log.len(), MESSAGE_LOG_CAP);
        assert_eq!(app.message_log.back().map(String::as_str), Some("m39"));
        app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        assert_eq!(app.toasts.iter().filter(|(t, e)| t == crate::hostclient::FALLBACK_NOTICE && e.is_infinite()).count(), 1);
    }

    #[test]
    fn engine_errors_start_with_a_sentence() {
        let (mut app, inbox, _s) = make(true);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        inbox.borrow_mut().push_back(Event::Error { code: "build_failed".into(), message: "no group p9".into() });
        app.pump_engine();
        let t = &app.toasts.back().expect("toast").0;
        assert_eq!(t, "The engine reported a problem: no group p9 (code build_failed).");
        assert_eq!(crate::widgets::toast_kind(t), crate::widgets::ToastKind::Error);
    }

    #[test]
    fn a_live_setting_racing_a_rebuild_is_logged_not_toasted_for_learners() {
        let (mut app, inbox, _s) = make(true);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        let n = app.toasts.len();
        inbox.borrow_mut().push_back(Event::Error { code: "param_rejected".into(), message: "unknown population p1".into() });
        app.pump_engine();
        assert_eq!(app.toasts.len(), n, "{:?}", app.toasts);
        assert!(app.message_log.iter().any(|m| m.contains("unknown population p1")));
    }

    /// Critic M3: a learner opening a network the built-in engine can't run reads one plain line, no codes.
    #[test]
    fn a_part_for_the_full_engine_is_one_plain_line_for_learners() {
        let (mut app, inbox, _s) = make(true);
        inbox.borrow_mut().push_back(ready());
        app.pump_engine();
        let n = app.toasts.len();
        inbox.borrow_mut().push_back(Event::Error { code: "build_failed".into(), message: "component bionet.lif_curr is not supported by the reference engine".into() });
        inbox.borrow_mut().push_back(Event::Error { code: "probe_failed".into(), message: "unknown population p1".into() });
        app.pump_engine();
        let new: Vec<&String> = app.toasts.iter().skip(n).map(|(t, _)| t).collect();
        assert_eq!(new, [NEEDS_FULL_ENGINE_TOAST], "{new:?}");
        assert!(app.message_log.iter().any(|m| m.contains("lif_curr")), "the details stay in Recent messages");
    }
}

#[cfg(all(test, feature = "mock"))]
mod headless_tests {
    use crate::headless::Headless;
    use crate::shot::{collect_texts, visible_texts};

    #[test]
    fn help_window_uses_the_canvas_words() {
        let mut h = Headless::new();
        h.screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 600.0));
        h.frames(3);
        h.app.show_help = true;
        h.frames(3);
        let mut texts = collect_texts(&h.last_shapes);
        let help = visible_texts(&h.last_shapes, h.screen).into_iter()
            .find(|(text, _)| text == "Build and edit").expect("help introduction").1;
        h.hover(help.center());
        h.frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -5000.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        }]);
        h.frames(30);
        texts.extend(collect_texts(&h.last_shapes));
        assert!(texts.iter().any(|t| t.contains("make a link")), "{texts:?}");
        for bad in ["projection", "out port", "box select"] {
            assert!(!texts.iter().any(|t| t.contains(bad)), "{bad:?} in the help window: {texts:?}");
        }
    }

    #[test]
    fn engine_notice_stays_until_closed_and_details_open_the_engine_window() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.engine_name = Some("bionet-ref".into());
        h.app.fallback_reason = Some(crate::hostclient::TIMEOUT_TEXT.into());
        h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        h.time += 60.0;
        h.frames(3);
        assert!(h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE), "still there after a minute");
        let half = h.screen.height() / 2.0;
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::app::TOAST_DETAILS && r.min.y > half).expect("Details on the notice");
        h.click(r.center());
        h.frames(3);
        assert!(h.app.show_engine_info);
        assert!(!h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE), "Details also closes the notice");
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("work exactly as in the full engine")), "{texts:?}");
    }

    #[test]
    fn close_removes_the_notice() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.toast_sticky(crate::hostclient::FALLBACK_NOTICE);
        h.frames(3);
        let half = h.screen.height() / 2.0;
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::app::TOAST_CLOSE && r.min.y > half && r.max.x < h.screen.width() * 0.6).unwrap_or_else(|| panic!("Close on the notice: {:?}", visible_texts(&h.last_shapes, h.screen).iter().filter(|(t, _)| t == "Details" || t == "Close").collect::<Vec<_>>()));
        h.click(r.center());
        h.frames(3);
        assert!(!h.app.toasts.iter().any(|(t, _)| t == crate::hostclient::FALLBACK_NOTICE));
        assert!(!h.app.show_engine_info);
    }

    #[test]
    fn clicking_the_engine_pill_opens_the_engine_window() {
        let mut h = Headless::new();
        h.app.workspace = crate::workspace::Workspace::Research;
        h.frames(3);
        h.app.engine_name = Some("bionet-ref".into());
        h.frames(2);
        let (_, r) = visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == crate::splash::BUILTIN_NAME && r.max.y < crate::theme::TOPBAR_MENU_H).expect("pill");
        h.click(r.center());
        h.frames(2);
        assert!(h.app.show_engine_info);
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == crate::splash::BUILTIN_WHY_MISSING));
    }
}

/// A part as the undo toast names it: its shelf name ("Undid: Add Neuron"), else its short label.
fn part_word(catalog: &Catalog, component: &str) -> String {
    crate::palette::shelf_name(component).map_or_else(|| crate::palette::short_label(catalog.get(component).map_or(component, |c| c.name.as_str())), str::to_string)
}

/// A parameter as the undo toast names it: its plain name in Details ("Push"), else its friendly label.
pub(crate) fn param_word(catalog: &Catalog, component: &str, name: &str) -> String {
    let short = catalog.get(component).map_or("", |c| c.name.as_str());
    crate::inspector::key_params(short).iter().find(|(n, _, _)| *n == name).map_or_else(|| crate::docs_panel::friendly_param(component, name), |(_, l, _)| l.to_string())
}
