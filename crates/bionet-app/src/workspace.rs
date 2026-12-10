//! The bench's layers and layout (D2): the internal `Workspace` enum (Lab = the bench, Research = Lab tools on;
//! Learn is retired from the screen and read as Lab), panel toggles, the bench layout per window width, speed
//! presets and the status bar shell.
use crate::app::BioNetApp;
use crate::sidedock::DockTab;
use serde::{Deserialize, Serialize};

/// What the window shows by default; every tool stays reachable from the menus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Workspace {
    Learn,
    #[default]
    Lab,
    Research,
}

impl Workspace {
    pub const ALL: [Workspace; 3] = [Workspace::Learn, Workspace::Lab, Workspace::Research];
    pub fn label(self) -> &'static str {
        match self {
            Workspace::Learn => "Learn",
            Workspace::Lab => "Sandbox",
            Workspace::Research => "Analyze",
        }
    }
    /// Tooltip of the switcher segment.
    pub fn tip(self) -> &'static str {
        match self {
            Workspace::Learn => "Learn: the course and lessons, step by step (Ctrl+1)",
            Workspace::Lab => "Sandbox: build your own networks freely (Ctrl+2)",
            Workspace::Research => "Analyze: measurements, sweeps, a log of your runs and data export (Ctrl+3)",
        }
    }
    fn index(self) -> usize {
        match self {
            Workspace::Learn => 0,
            Workspace::Lab => 1,
            Workspace::Research => 2,
        }
    }
    /// The digit of its shortcut: Ctrl+1, Ctrl+2, Ctrl+3.
    pub fn shortcut_digit(self) -> usize {
        self.index() + 1
    }
}

/// View > Panels checkboxes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Components,
    SidePanel,
    Plots,
    Problems,
    StatusBar,
}

impl Panel {
    pub const ALL: [Panel; 5] = [Panel::Components, Panel::SidePanel, Panel::Plots, Panel::Problems, Panel::StatusBar];
}

/// Simulation > Speed presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeedPreset {
    Tenth,
    One,
    Ten,
    Max,
}

impl SpeedPreset {
    pub const ALL: [SpeedPreset; 4] = [SpeedPreset::Tenth, SpeedPreset::One, SpeedPreset::Ten, SpeedPreset::Max];
    /// Position of the toolbar's speed slider (`transport::speed_from_slider`).
    pub fn slider(self) -> f32 {
        match self {
            SpeedPreset::Tenth => 0.5,
            SpeedPreset::One => 0.75,
            // just below the right end, which means "as fast as possible"
            SpeedPreset::Ten => 0.99999,
            SpeedPreset::Max => 1.0,
        }
    }
}

/// Learn menu pages that are not lessons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LearnPage {
    /// The course map (Learn > Course).
    Course,
    Glossary,
    Notes,
    BookMap,
    Profile,
}

/// How the Details column is shown at a window width (Designer 02 §3c).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailsMode {
    /// A column right of the canvas.
    Column,
    /// A floating sheet over the canvas's right edge.
    Sheet,
    /// A sheet over the bottom of the canvas.
    Bottom,
}

/// How much the bench bar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BarMode {
    /// Home, Run, Step, time and the ⋯ menu only (Undo/Redo, speed and dots move into ⋯).
    Minimal,
    /// Everything, the breadcrumb truncated first.
    Compact,
    Full,
}

/// The bench's sizes at one window width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BenchLayout {
    /// Width of the guide / shelf column.
    pub guide_w: f32,
    /// The guide folds to a rail that opens over the canvas.
    pub rail: bool,
    pub details: DetailsMode,
    pub details_w: f32,
    /// Default height of the Scope strip.
    pub scope_h: f32,
    pub bar: BarMode,
}

/// Window width below which the guide folds to a rail.
pub const RAIL_BELOW_W: f32 = 1000.0;
/// Width of the folded guide rail.
pub const RAIL_W: f32 = 44.0;

/// Window height below which the Scope is a short strip with Spikes | Voltage tabs, so the canvas stays the stage.
pub const SHORT_BELOW_H: f32 = 700.0;
/// The short Scope strip's height without its 28 px margins: 190 px in all, so its tab row, rewind row and one
/// card fit and a 600 px window still gives the canvas the larger share.
pub const SHORT_SCOPE_H: f32 = 162.0;

/// The layout for a window `w` x `h` points: 1440 (column 320, Details column 340), 1180 (280, Details floating),
/// 900 (rail, Details at the bottom); below 700 high the Scope is a 190 px strip showing one card at a time.
pub fn bench_layout(w: f32, h: f32) -> BenchLayout {
    let l = bench_layout_w(w);
    if h < SHORT_BELOW_H { BenchLayout { scope_h: SHORT_SCOPE_H, ..l } } else { l }
}

fn bench_layout_w(w: f32) -> BenchLayout {
    if w >= 1300.0 {
        BenchLayout { guide_w: 320.0, rail: false, details: DetailsMode::Column, details_w: 340.0, scope_h: 240.0, bar: BarMode::Full }
    } else if w >= RAIL_BELOW_W {
        BenchLayout { guide_w: 280.0, rail: false, details: DetailsMode::Sheet, details_w: 320.0, scope_h: 200.0, bar: BarMode::Compact }
    } else {
        BenchLayout { guide_w: 260.0, rail: true, details: DetailsMode::Bottom, details_w: w, scope_h: 160.0, bar: BarMode::Minimal }
    }
}

/// Which panels are visible (one set per workspace).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelVis {
    pub components: bool,
    pub side: bool,
    pub plots: bool,
    pub status_bar: bool,
}

impl PanelVis {
    pub fn default_for(w: Workspace) -> Self {
        PanelVis { components: true, side: true, plots: true, status_bar: w == Workspace::Research }
    }
}

/// Workspace UI state kept on the app (`app.ws`).
#[derive(Clone, Debug)]
pub struct WorkspaceUi {
    /// Panel visibility per workspace (Learn, Lab, Research).
    pub panels: [PanelVis; 3],
    /// The palette's search text.
    pub palette_search: String,
    /// Simulation > Time steps per press of Step window.
    pub show_steps_window: bool,
    /// The right column's drawer while Lab tools is off: Go deeper (Reference) or part help (Docs).
    pub drawer: Option<DockTab>,
    /// Narrow window: the folded guide is open over the canvas.
    pub rail_open: bool,
    /// The learner clicked a part or a link: Details shows it (F15: adding or linking a part does not open Details).
    pub details_open: bool,
    /// The lesson step (lesson id, step) the rail last opened itself for: each new step opens it once (D16).
    pub rail_step: Option<(String, usize)>,
}

impl Default for WorkspaceUi {
    fn default() -> Self {
        WorkspaceUi {
            panels: Workspace::ALL.map(PanelVis::default_for),
            palette_search: String::new(),
            show_steps_window: false,
            drawer: None,
            rail_open: false,
            details_open: false,
            rail_step: None,
        }
    }
}

/// The right column's tabs with Lab tools on (`Research`); the learner's column has no tab strip. The current tab
/// is always shown too (`sidedock_ui` adds it).
pub fn dock_tabs(w: Workspace, _in_lesson: bool) -> Vec<DockTab> {
    use DockTab::*;
    match w {
        Workspace::Research => vec![Inspector, Run, Sweep, Log, Docs],
        Workspace::Learn | Workspace::Lab => vec![Inspector],
    }
}

impl BioNetApp {
    /// Lab tools on or off (the labelled toggle in the bench bar, View > Lab tools). The choice is saved.
    pub fn set_lab_tools(&mut self, on: bool) {
        self.set_workspace(if on { Workspace::Research } else { Workspace::Lab });
    }

    /// Switch workspace (Learn is retired and opens the bench). The choice is saved in the settings.
    pub fn set_workspace(&mut self, w: Workspace) {
        let w = if w == Workspace::Learn { Workspace::Lab } else { w };
        self.enter_workspace(w);
        if self.settings.workspace != w {
            self.settings.workspace = w;
            crate::storage::write_json(self.paths.settings().as_deref(), &self.settings);
        }
    }

    /// Switch without saving the choice.
    pub(crate) fn enter_workspace(&mut self, w: Workspace) {
        self.game.screen = crate::game::GameScreen::Closed;
        if self.workspace != w {
            self.workspace = w;
            self.workspace_defaults();
        }
    }

    /// The defaults of the workspace just entered: the Lab tools tabs, or the learner's drawer closed.
    pub(crate) fn workspace_defaults(&mut self) {
        self.problems_open = self.lab_tools();
        self.ws.drawer = None;
        if !dock_tabs(self.workspace, false).contains(&self.dock_tab) {
            self.dock_tab = DockTab::Inspector;
        }
    }

    /// What the right column shows, if anything: with Lab tools its tabs, else the open drawer, else Details while
    /// something is selected (Designer 02 §3a).
    pub fn right_tab(&self) -> Option<DockTab> {
        if self.lab_tools() {
            let tab = if self.dock_tab == DockTab::Lesson { DockTab::Inspector } else { self.dock_tab };
            return self.panels().side.then_some(tab);
        }
        self.ws.drawer.or_else(|| (self.ws.details_open && !self.selection.items.is_empty()).then_some(DockTab::Inspector))
    }

    pub fn panels(&self) -> PanelVis {
        self.ws.panels[self.workspace.index()]
    }

    pub fn panel_visible(&self, p: Panel) -> bool {
        let v = self.panels();
        match p {
            Panel::Components => v.components,
            Panel::SidePanel => v.side,
            Panel::Plots => v.plots,
            Panel::Problems => self.problems_open,
            Panel::StatusBar => v.status_bar,
        }
    }

    /// View > Panels.
    pub fn toggle_panel(&mut self, p: Panel) {
        let v = &mut self.ws.panels[self.workspace.index()];
        match p {
            Panel::Components => v.components = !v.components,
            Panel::SidePanel => v.side = !v.side,
            Panel::Plots => v.plots = !v.plots,
            Panel::Problems => {
                self.problems_open = !self.problems_open;
                if self.problems_open {
                    v.side = true;
                }
            }
            Panel::StatusBar => v.status_bar = !v.status_bar,
        }
    }

    /// Simulation > Speed.
    pub fn set_speed(&mut self, p: SpeedPreset) {
        self.transport.speed_slider = p.slider();
        self.run_transport(crate::transport::TransportCmd::SpeedChanged);
    }

    /// The preset the speed slider sits on, if any.
    pub fn speed_preset(&self) -> Option<SpeedPreset> {
        SpeedPreset::ALL.into_iter().find(|p| (p.slider() - self.transport.speed_slider).abs() < 1e-4)
    }

    /// Simulation > Time steps per press of Step.
    pub fn open_steps_per_step(&mut self) {
        self.ws.show_steps_window = true;
    }

    /// Learn > Course / Glossary / Notes / Progress / Profile.
    pub fn open_learn_page(&mut self, p: LearnPage) {
        use crate::tutorial::{MapView, TutAction};
        let view = match p {
            LearnPage::Course => MapView::Lessons,
            LearnPage::Glossary => MapView::Glossary,
            LearnPage::Notes => MapView::Notes,
            LearnPage::BookMap => MapView::BookMap,
            LearnPage::Profile => {
                if self.game.enabled() {
                    self.game.open(crate::game::GameScreen::Profile);
                } else {
                    self.toast("Profiles are part of the game features. You can turn them on in Settings.");
                }
                return;
            }
        };
        // the course, glossary and notes live on Home (Textbook track) now
        crate::tutorial::apply_actions(self, vec![TutAction::View(view)]);
        self.go_home();
    }

    /// The game page (world map, profile, ...) covers the lab: the Simulation menu and the toolbar are off.
    pub fn game_page_open(&self) -> bool {
        self.game.is_open() && !matches!(self.game.screen, crate::game::GameScreen::Welcome(_))
    }

    /// Windows of the workspace menus (Time steps per press of Step).
    pub(crate) fn workspace_windows(&mut self, ctx: &egui::Context) {
        if !self.ws.show_steps_window {
            return;
        }
        let mut open = true;
        let mut n = self.transport.step_count;
        egui::Window::new(crate::theme::b("Time steps per press of Step").size(18.0)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label("How many time steps one press of Step runs.");
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut n).range(1..=10_000));
                ui.label(format!("steps = {:.3} ms", n as f64 * self.model.dt_ms));
            });
        });
        self.transport.step_count = n;
        self.ws.show_steps_window = open;
    }
}

/// Height of the status bar.
pub const STATUS_BAR_H: f32 = 24.0;

/// The status bar shell (View > Panels > Status bar; on by default in Research). The research numbers in it
/// (engine version, `Built` sizes, history-full warning) belong to the Research panel (WP-C), which replaces
/// `status_bar_contents`.
pub fn status_bar_ui(ui: &mut egui::Ui, app: &BioNetApp) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        status_bar_contents(ui, app);
    });
}

fn status_bar_contents(ui: &mut egui::Ui, app: &BioNetApp) {
    crate::research::status::status_bar_contents(ui, &app.status_info());
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn layout_degrades_at_1180_and_900() {
        let wide = bench_layout(1440.0, 900.0);
        assert_eq!((wide.guide_w, wide.details, wide.bar, wide.rail), (320.0, DetailsMode::Column, BarMode::Full, false));
        let mid = bench_layout(1180.0, 800.0);
        assert_eq!((mid.guide_w, mid.details, mid.bar, mid.rail), (280.0, DetailsMode::Sheet, BarMode::Compact, false));
        let narrow = bench_layout(900.0, 800.0);
        assert_eq!((narrow.details, narrow.bar, narrow.rail), (DetailsMode::Bottom, BarMode::Minimal, true));
        assert!(narrow.scope_h < mid.scope_h && mid.scope_h < wide.scope_h);
        assert_eq!(bench_layout(900.0, 600.0).scope_h + 28.0, 190.0, "a short window keeps the Scope a strip");
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::headless::Headless;
    use crate::shot::collect_texts;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-ws-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn ctrl(h: &mut Headless, k: egui::Key) {
        let ev = |pressed| egui::Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::COMMAND };
        h.frame(vec![ev(true)]);
        h.frame(vec![ev(false)]);
    }

    #[test]
    fn lab_tools_round_trip() {
        let d = tmp("round");
        let mut h = Headless::new();
        h.app.paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        h.frames(4);
        assert!(!h.app.lab_tools());
        ctrl(&mut h, egui::Key::Num3);
        h.frames(2);
        assert!(h.app.lab_tools());
        assert_eq!(dock_tabs(h.app.workspace, false), vec![DockTab::Inspector, DockTab::Run, DockTab::Sweep, DockTab::Log, DockTab::Docs]);
        let texts = collect_texts(&h.last_shapes);
        for tab in ["Details", "Setup", "Sweep", "Log", "Part help"] {
            assert!(texts.iter().any(|t| t == tab), "{tab} tab not shown: {texts:?}");
        }
        assert!(h.app.panels().status_bar, "Lab tools show the status bar");
        let saved = std::fs::read_to_string(h.app.paths.settings().unwrap()).unwrap();
        assert!(saved.contains("\"research\""), "{saved}");
        let b = BioNetApp::startup(Box::new(crate::headless::SilentEngine), h.app.paths.clone());
        assert!(b.lab_tools(), "the choice comes back at the next start");
        ctrl(&mut h, egui::Key::Num2);
        h.frames(2);
        assert!(!h.app.lab_tools());
        let texts = collect_texts(&h.last_shapes);
        assert!(!texts.iter().any(|t| t == "Setup" || t == "mock 0.1.0"), "no Lab tools tabs or status bar: {texts:?}");
        // the retired Learn workspace opens the bench
        h.app.set_workspace(Workspace::Learn);
        assert_eq!(h.app.workspace, Workspace::Lab);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lessons_run_on_the_bench_and_keep_lab_tools() {
        let mut h = Headless::with_ref();
        h.frames(5);
        h.app.set_lab_tools(true);
        h.frames(2);
        h.app.start_lesson(0).unwrap();
        h.frames(3);
        assert!(h.app.lab_tools(), "a lesson does not switch workspaces");
        let texts = collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t == "STEP 1 OF 7"), "the guide is in the left column: {texts:?}");
        h.app.leave_lesson();
        h.frames(3);
        assert!(h.app.lab_tools());
    }

    #[test]
    fn panels_toggle_and_speed_presets() {
        let mut h = Headless::new();
        h.frames(3);
        h.app.set_lab_tools(true);
        h.app.load_demo();
        h.frames(2);
        assert!(h.app.dock_rect.width() > 100.0);
        h.app.apply_menu(crate::filemenu::MenuAction::TogglePanel(Panel::SidePanel));
        h.frames(2);
        assert!(!h.app.panel_visible(Panel::SidePanel));
        assert!(h.app.dock_rect.width() <= 0.0, "side panel hidden");
        h.app.apply_menu(crate::filemenu::MenuAction::TogglePanel(Panel::SidePanel));
        h.app.apply_menu(crate::filemenu::MenuAction::SetSpeed(SpeedPreset::Tenth));
        assert_eq!(h.app.speed_preset(), Some(SpeedPreset::Tenth));
        assert_eq!(crate::transport::speed_label(crate::transport::speed_from_slider(SpeedPreset::Ten.slider())), "10.0\u{d7}");
        assert_eq!(crate::transport::speed_from_slider(SpeedPreset::Max.slider()), 0.0);
    }

    /// Designer 02 §3a: Details only while something is selected; Esc or ✕ closes it; part help opens as a drawer.
    #[test]
    fn details_show_only_on_selection() {
        use crate::ids::{PopId, SelItem};
        let mut h = Headless::new();
        h.frames(3);
        h.app.load_demo();
        h.frames(3);
        assert!(h.app.dock_rect.width() <= 0.0, "nothing selected: no column");
        h.app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        h.frames(3);
        assert!(!h.app.selection.items.is_empty() && h.app.dock_rect.width() <= 0.0, "a new part is selected, Details stays closed (F15)");
        h.app.selection.clear();
        h.frames(2);
        let body = h.screen_of_world(h.app.model.body(PopId(2)).unwrap().center());
        h.click(body);
        h.frames(3);
        assert!(h.app.selection.items.iter().any(|i| *i == SelItem::Pop(PopId(2))), "{:?}", h.app.selection.items);
        assert!(h.app.dock_rect.width() > 200.0, "Details on a click");
        assert!(collect_texts(&h.last_shapes).iter().any(|t| t == "DETAILS"));
        h.app.selection.clear();
        h.app.show_dock_tab(DockTab::Docs);
        h.frames(3);
        assert_eq!(h.app.right_tab(), Some(DockTab::Docs), "part help is a drawer");
        h.app.apply_command(crate::shortcuts::AppCommand::Escape);
        h.frames(2);
        assert_eq!(h.app.right_tab(), None, "Esc closes the drawer");
    }

    /// A lesson opens on its step, never on the reading.
    #[test]
    fn lessons_open_on_the_step() {
        let mut h = Headless::with_ref();
        h.frames(3);
        crate::tutorial::debug_open_lesson(&mut h.app, "t00_01_welcome");
        h.frames(3);
        assert!(h.app.lesson.is_some());
        assert_eq!(h.app.right_tab(), None, "no reading drawer at the start");
        h.app.apply_lesson_event(crate::lesson::LessonEvent::GoDeeper);
        h.frames(2);
        assert_eq!(h.app.right_tab(), Some(DockTab::Reference), "Go deeper opens the drawer");
    }

    #[test]
    fn first_start_opens_the_bench() {
        let d = tmp("first_start");
        let paths = crate::storage::Paths { config: Some(d.join("cfg")), docs: Some(d.join("docs")), profile: None };
        let b = BioNetApp::startup(Box::new(crate::headless::SilentEngine), paths);
        assert_eq!(b.workspace, Workspace::Lab);
        assert!(!b.lab_tools());
        // an old "learn" start opens the bench; "research" keeps Lab tools
        let s: crate::settings::Settings = serde_json::from_str(r#"{"workspace":"learn"}"#).unwrap();
        assert_eq!(s.workspace, Workspace::Learn);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn analyze_menus_turn_lab_tools_on() {
        let mut h = Headless::new();
        h.frames(4);
        h.app.apply_menu(crate::filemenu::MenuAction::SeedAndDt);
        h.frames(2);
        assert!(h.app.lab_tools());
        assert_eq!(h.app.dock_tab, DockTab::Run);
    }
}
