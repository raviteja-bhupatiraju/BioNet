//! Menu bar, file windows (save as / open), unsaved-changes prompt, autosave and restore.
use crate::app::BioNetApp;
use crate::docio::{document_to_model, model_to_document, open_files, save_files, slug_file_name, DocExtras, Loaded};
use crate::storage::{view_path_for, write_json};
use crate::widgets::{self, Kind};
use egui::Id;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct DocState {
    pub path: Option<PathBuf>,
    pub title: String,
    pub saved_rev: u64,
    pub recordings_dirty: bool,
    pub saving_experiment: bool,
    pub extras: DocExtras,
}

impl Default for DocState {
    fn default() -> Self {
        DocState { path: None, title: "Untitled".into(), saved_rev: 0, recordings_dirty: false, saving_experiment: false, extras: DocExtras::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PendingAction {
    New,
    Open(PathBuf),
    OpenExample(usize),
    LoadDemo,
    StartLesson(usize),
    LeaveLesson,
    RestartLesson,
    RestoreDraft,
    TutorialLesson { id: String, step: Option<usize>, from_map: bool },
    GameLesson { id: String, step: Option<usize>, from: crate::game::LaunchFrom },
    Quit,
}

impl PendingAction {
    /// What the unsaved-changes prompt says the action is: "Save “Untitled” before {verb}?" (A9).
    pub fn verb(&self) -> &'static str {
        match self {
            PendingAction::New => "starting a new network",
            PendingAction::Open(_) => "opening another network",
            PendingAction::OpenExample(_) => "opening the example",
            PendingAction::LoadDemo => "loading the demo network",
            PendingAction::StartLesson(_) | PendingAction::TutorialLesson { .. } | PendingAction::GameLesson { .. } => "starting the lesson",
            PendingAction::LeaveLesson => "leaving the lesson",
            PendingAction::RestartLesson => "restarting the lesson",
            PendingAction::RestoreDraft => "restoring the edited draft",
            PendingAction::Quit => "closing BioNet",
        }
    }
}

/// Body of the unsaved-changes prompt.
pub const SAVE_PROMPT_BODY: &str = "It has changes that are not saved yet. If you choose Don't save, those changes are lost.";
/// The same when the last run's results would be lost.
pub const SAVE_RESULTS_BODY: &str = "The results of your last run are not saved yet. Save keeps them in a file with the network. If you choose Don't save, the results are lost.";

#[derive(Clone, Debug, PartialEq)]
pub enum FileWindow {
    Open { path_text: String },
    SaveAs { name: String, overwrite_confirm: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingChoice {
    Save,
    DontSave,
    Cancel,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    NetworkActions,
    /// Open the game's world map.
    Play,
    /// Stop waiting for the full engine and switch to the built-in engine (P2-20).
    UsePracticeEngine,
    New,
    Open,
    OpenRecent(String),
    ClearRecent,
    Save,
    SaveAs,
    SaveExperiment,
    RestoreDraft,
    Examples,
    Settings,
    Quit,
    Undo,
    Redo,
    Flip,
    Tidy,
    DeleteSelection,
    Fit,
    ResetView,
    TogglePerf,
    StartLesson(usize),
    Help,
    /// The game's teacher view (game plan 12.4).
    TeacherView,
    CrashLog,
    About,
    /// Open docs/html/student-guide.html (or say where to find it).
    StudentGuide,
    /// Open docs/html/teacher-guide.html.
    TeacherGuide,
    // ---- WP0 contract: menu redesign (ui_design.md section 2) ----
    /// File > Export > ... (WP-B).
    Export(crate::export::ExportKind),
    /// File > Document properties (opens the Analyze workspace's Run tab for this run; D7).
    DocumentProperties,
    SelectAll,
    /// View > Lab tools (the bench bar's toggle).
    ToggleLabTools,
    ZoomIn,
    ZoomOut,
    /// View > Panels checkboxes (WP-A).
    TogglePanel(crate::workspace::Panel),
    /// View > Panels > Reset side panel width (a double-click on the dock's edge does the same).
    ResetDockWidth,
    /// View > Keep plots scrolled to now.
    ToggleFollow,
    /// Simulation > Run / Pause.
    ToggleRun,
    /// Simulation > Step.
    Step,
    /// Simulation > Run the whole experiment (WP-C).
    RunToEnd,
    /// Simulation > Rewind to start.
    Rewind,
    /// Simulation > Build / rebuild.
    Build,
    /// Simulation > Speed (WP-A).
    SetSpeed(crate::workspace::SpeedPreset),
    /// Simulation > Time steps per press of Step (WP-A).
    StepsPerStep,
    /// Simulation > Seed and time step (Analyze's Run tab; D7).
    SeedAndDt,
    /// Tools > Add instrument, a kind from `instruments::spec::MENU` (WP-C).
    AddInstrument(&'static str),
    /// Tools > Parameter sweep (Analyze's Sweep tab; D7).
    ParameterSweep,
    /// Tools > Experiment log (Analyze's Log tab; D7).
    ExperimentLog,
    /// Tools > Advanced > Edit component source in VS Code (WP-D).
    EditComponentSource,
    /// Tools > Advanced > Show generated Julia code (WP-D).
    ShowGeneratedJulia,
    /// Tools > Advanced > Open engine folder in VS Code (WP-D).
    OpenEngineFolder,
    /// Tools > Advanced > Reload user components (WP-D).
    ReloadComponents,
    /// Learn > Glossary / Notes / Progress / Profile (WP-A).
    OpenLearnPage(crate::workspace::LearnPage),
    /// Help > Analyze workspace guide (docs/html/research-guide.html).
    ResearchGuide,
    /// Help > Component docs (Docs tab).
    ComponentDocs,
    /// Simulation > Engine > About the engines, the engine pill and the notice's Details (A1).
    EngineInfo,
    /// Help > Recent messages (A18).
    RecentMessages,
}

/// (year, month, day) from days since 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn date_text(t: std::time::SystemTime) -> String {
    let secs = t.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    let rem = secs.rem_euclid(86_400);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", rem / 3600, (rem % 3600) / 60)
}

fn file_name(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string())
}

/// The name a network goes by: its title, or "My network" while it has none of its own.
pub fn network_label(title: &str) -> &str {
    match title.trim() {
        "" | "Untitled" => "My network",
        t => t,
    }
}

impl BioNetApp {
    pub fn dirty(&self) -> bool {
        self.undo.rev != self.doc.saved_rev
    }

    /// Every action that replaces the model goes through here. Learners are never asked (D5): their network is kept
    /// and the action happens. With Lab tools on, unsaved networks and recordings ask first.
    pub fn request(&mut self, action: PendingAction) {
        // a path lesson or challenge is for the student: Lab tools go off and it opens without a question (M5)
        if self.lab_tools() && matches!(&action, PendingAction::TutorialLesson { id, .. } if self.tutorial.data.path.entry(id).is_some()) {
            self.set_lab_tools(false);
        }
        if !self.lab_tools() {
            self.keep_student_network();
            self.perform(action);
        } else if ((self.dirty() && self.lesson.is_none()) || self.doc.recordings_dirty) && !matches!(action, PendingAction::Quit if self.allow_close) {
            self.pending = Some(action);
        } else {
            self.perform(action);
        }
    }

    pub fn perform(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => self.new_network(),
            PendingAction::Open(p) => self.open_path(&p),
            PendingAction::OpenExample(i) => self.open_example(i),
            PendingAction::LoadDemo => {
                if self.lesson.is_some() {
                    self.leave_lesson();
                }
                self.current_example = None;
                self.doc = Default::default();
                self.load_demo();
                self.tidy_now(false);
                // an untouched demo has nothing to save: the next New, Open or lesson asks nothing (A9)
                self.doc.saved_rev = self.undo.rev;
            }
            PendingAction::StartLesson(i) => {
                self.reset_speed();
                if let Err(e) = self.start_lesson(i) {
                    self.toast(format!("Could not start the lesson: {e}"));
                }
            }
            PendingAction::LeaveLesson => self.leave_lesson(),
            PendingAction::RestartLesson => {
                self.reset_speed();
                self.restart_lesson();
            }
            PendingAction::RestoreDraft => {
                if let Err(error) = self.restore_experiment_draft() { self.toast(error); }
            }
            PendingAction::TutorialLesson { id, step, from_map } => crate::tutorial::open_lesson_now(self, &id, step, from_map),
            PendingAction::GameLesson { id, step, from } => self.game_open_lesson_now(&id, step, from),
            PendingAction::Quit => {
                self.allow_close = true;
                // a learner's unsaved network stays as the draft that opens next time
                if self.lab_tools() || !self.dirty() {
                    self.discard_autosave();
                }
                self.quit_requested = true;
            }
        }
    }

    pub fn resolve_pending(&mut self, choice: PendingChoice) {
        let Some(action) = self.pending.take() else { return };
        match choice {
            PendingChoice::Cancel => {}
            PendingChoice::DontSave => self.perform(action),
            PendingChoice::Save => {
                if self.doc.recordings_dirty {
                    self.save_then = Some(action);
                    self.doc.saving_experiment = true;
                    self.file_window = Some(FileWindow::SaveAs { name: self.doc.title.clone(), overwrite_confirm: false });
                } else if self.doc.path.is_some() {
                    if self.save() {
                        self.perform(action);
                    }
                } else {
                    self.save_then = Some(action);
                    self.file_window = Some(FileWindow::SaveAs { name: self.doc.title.clone(), overwrite_confirm: false });
                }
            }
        }
    }

    pub fn new_network(&mut self) {
        if self.lesson.is_some() {
            self.leave_lesson();
        }
        self.finish_tidy();
        self.model = crate::model::NetworkModel::new();
        self.reset_after_replace();
        self.reset_link_kind();
        self.doc = DocState::default();
        self.undo.clear();
        self.doc.saved_rev = self.undo.rev;
        self.current_example = None;
    }

    pub(crate) fn reset_after_replace(&mut self) {
        self.recording_origin = None;
        self.experiment_draft = None;
        if self.transport.running || self.research.playback.is_some() {
            self.outbox.push(bionet_proto::Command::Pause);
        }
        self.stop_playback("stopped because the network was replaced");
        self.transport.running = false;
        self.transport.inspected_step = None;
        self.transport.pending_rewind = None;
        self.transport.replacement = None;
        self.transport.scrub_target = None;
        self.transport.follow = true;
        self.selection = Default::default();
        self.probes = Default::default();
        self.probe_layout.clear();
        self.interaction = crate::interaction::InteractionState::Idle;
        self.history = crate::recording::SimHistory::new(self.model.dt_ms);
        self.built_hash = None;
        self.pending_fit = true;
    }

    pub(crate) fn install_loaded(&mut self, l: Loaded, path: Option<PathBuf>, title: String) {
        if self.lesson.is_some() {
            self.leave_lesson();
        }
        self.finish_tidy();
        self.model = l.model;
        self.reset_after_replace();
        self.reset_link_kind();
        self.undo.clear();
        if let Some(v) = l.view {
            self.view = v;
            self.pending_fit = false;
        }
        if l.needs_tidy {
            self.tidy_now(false);
            self.undo.clear();
        }
        self.doc = DocState { path, title, saved_rev: self.undo.rev, recordings_dirty: false, saving_experiment: false, extras: l.extras };
        self.current_example = None;
    }

    pub fn open_path(&mut self, path: &Path) {
        if path.to_string_lossy().ends_with(".experiment.json") {
            if let Err(e) = self.open_experiment(path) {
                self.toast(format!("Could not open experiment: {e}"));
            }
            return;
        }
        match open_files(path, &self.catalog) {
            Ok(l) => {
                let title = l.extras.meta.title.clone();
                self.install_loaded(l, Some(path.to_path_buf()), title);
                self.recent.push(&path.to_string_lossy());
                write_json(self.paths.recent().as_deref(), &self.recent);
            }
            Err(e) => self.toast(format!("Could not open \u{201c}{}\u{201d}: {e}. Check that it is a BioNet network (.bionet.json), or pick another file with File > Open.", file_name(path))),
        }
    }

    pub fn open_example(&mut self, i: usize) {
        let Some(ex) = self.examples.get(i).cloned() else { return };
        let doc = match &ex.doc {
            Ok(d) => d,
            Err(e) => {
                self.toast(format!("Could not open the example \u{201c}{}\u{201d}: {e}. Pick another example.", ex.meta.title));
                return;
            }
        };
        match document_to_model(doc, ex.view.as_ref(), &self.catalog) {
            Ok(l) => {
                self.install_loaded(l, None, ex.meta.title.clone());
                self.current_example = Some(i);
                self.show_watch_note = true;
                self.pending_fit = true;
            }
            Err(e) => self.toast(format!("Could not open the example \u{201c}{}\u{201d}: {e}. Pick another example.", ex.meta.title)),
        }
    }

    pub(crate) fn build_doc(&mut self) -> (bionet_doc::Document, bionet_doc::ViewState) {
        self.finish_tidy();
        let (doc, vs, pids, jids) = model_to_document(&self.model, &self.catalog, &self.view, &self.doc.title, &self.doc.extras);
        for (p, id) in pids {
            if let Some(pop) = self.model.pops.get_mut(&p) {
                pop.doc_id = Some(id);
            }
        }
        for (j, id) in jids {
            if let Some(proj) = self.model.projs.get_mut(&j) {
                proj.doc_id = Some(id);
            }
        }
        (doc, vs)
    }

    /// Save to the current path. Returns false when it fell back to the Save-as window or failed.
    pub fn save(&mut self) -> bool {
        let Some(path) = self.doc.path.clone() else {
            self.file_window = Some(FileWindow::SaveAs { name: self.doc.title.clone(), overwrite_confirm: false });
            return false;
        };
        self.save_to(&path)
    }

    fn save_to(&mut self, path: &Path) -> bool {
        let (doc, vs) = self.build_doc();
        match save_files(path, &doc, &vs) {
            Ok(()) => {
                self.doc.saved_rev = self.undo.rev;
                self.recent.push(&path.to_string_lossy());
                write_json(self.paths.recent().as_deref(), &self.recent);
                self.toast(format!("Saved {}", file_name(path)));
                true
            }
            Err(e) => {
                self.toast(format!("Could not save: {e}. Try File > Save as with another name."));
                false
            }
        }
    }

    /// Save under `name` in the docs folder (the Save-as window).
    pub fn save_as(&mut self, name: &str) -> bool {
        let Some(dir) = self.paths.docs.clone() else {
            self.toast("Could not save: there is no folder for your networks");
            return false;
        };
        let path = dir.join(slug_file_name(name));
        let previous_title = self.doc.title.clone();
        let previous_path = self.doc.path.clone();
        self.doc.title = name.trim().to_string();
        if self.doc.title.is_empty() {
            self.doc.title = "Untitled".into();
        }
        if self.save_to(&path) {
            self.doc.path = Some(path);
            true
        } else {
            self.doc.title = previous_title;
            self.doc.path = previous_path;
            false
        }
    }

    /// A learner leaves this network (New, an example, a lesson, quitting): write it to the recovery copy now, so
    /// nothing they built is lost without a save dialog.
    pub(crate) fn keep_student_network(&mut self) {
        if self.save_my_network_now() {
            return;
        }
        if self.lesson.is_none() && self.dirty() {
            self.autosave_due_s = self.now_s;
            self.autosave_tick();
        }
    }

    pub fn autosave_tick(&mut self) {
        if !self.settings.autosave || self.lesson.is_some() || !self.dirty() || self.now_s < self.autosave_due_s {
            return;
        }
        self.autosave_due_s = self.now_s + 10.0;
        let Some(path) = self.paths.autosave() else { return };
        let (doc, vs, _, _) = model_to_document(&self.model, &self.catalog, &self.view, &self.doc.title, &self.doc.extras);
        if let Err(e) = save_files(&path, &doc, &vs) {
            eprintln!("autosave failed: {e}");
        }
    }

    pub fn discard_autosave(&mut self) {
        if let Some(p) = self.paths.autosave() {
            let _ = std::fs::remove_file(&p);
            let _ = std::fs::remove_file(view_path_for(&p));
        }
    }

    pub fn restore_autosave(&mut self) {
        let Some(p) = self.paths.autosave() else { return };
        match open_files(&p, &self.catalog) {
            Ok(l) => {
                let title = l.extras.meta.title.clone();
                self.install_loaded(l, None, title);
                self.doc.saved_rev = u64::MAX;
            }
            Err(e) => self.toast(format!("Could not restore the recovery copy: {e}. Open a saved network with File > Open.")),
        }
    }

    /// The project part of the title and whether it has unsaved changes: during a lesson the bench bar's breadcrumb
    /// with dots ("Spark · 1.1 Make it fire", "Textbook 2.3 · title" on the Textbook track).
    pub fn title_parts(&self) -> (String, bool) {
        match &self.lesson {
            Some(r) => (self.lesson_crumb(r).replace(" \u{203a} ", " \u{b7} "), false),
            // Home names no network (it showed a stale "Untitled" or the last bench's name)
            None if self.screen == crate::app::Screen::Home => (String::new(), false),
            // learners never save by hand (their networks autosave), so no unsaved marker for them
            None => (network_label(&self.doc.title).to_string(), self.dirty() && self.lab_tools()),
        }
    }

    /// "Step 3 of 7" of the running lesson (the lesson HUD's numbering); None outside a lesson.
    pub fn title_step(&self) -> Option<String> {
        let r = self.lesson.as_ref()?;
        Some(format!("Step {} of {}", r.current + 1, r.steps.len()))
    }

    /// "Unit 1: The Brain as Computer" for a course lesson, from the course manifest; None for extra labs, bosses and
    /// outside a lesson.
    pub fn title_unit(&self) -> Option<String> {
        let r = self.lesson.as_ref()?;
        crate::lesson::text::course_number(&r.lesson.id)?;
        let (u, _) = self.tutorial.data.manifest.lesson(&r.lesson.id)?;
        Some(format!("Unit {}: {}", u.unit, u.title))
    }

    /// Tooltip of the custom title bar's title block: the window title, then the unit and the step with its title
    /// during a lesson, else the file of a saved network (backlog-1 T).
    pub fn title_tooltip(&self) -> String {
        let mut lines = vec![self.window_title()];
        match &self.lesson {
            Some(r) => {
                lines.extend(self.title_unit());
                if let Some(step) = self.title_step() {
                    match r.lesson.steps.get(r.current).map(|s| s.title.as_str()).filter(|t| !t.is_empty()) {
                        Some(title) => lines.push(format!("{step}: {title}")),
                        None => lines.push(step),
                    }
                }
            }
            None => lines.extend(self.doc.path.as_ref().map(|p| p.display().to_string())),
        }
        lines.join("\n")
    }

    pub fn window_title(&self) -> String {
        let (p, dirty) = self.title_parts();
        if p.is_empty() {
            return "BioNet".to_string();
        }
        format!("BioNet \u{2014} {p}{}", if dirty { " \u{2022}" } else { "" })
    }

    /// Project text of the custom title bar: the project part plus the unsaved marker.
    pub fn titlebar_project(&self) -> String {
        let (p, dirty) = self.title_parts();
        format!("{p}{}", if dirty { " \u{2022}" } else { "" })
    }

    pub fn apply_menu(&mut self, a: MenuAction) {
        match a {
            MenuAction::NetworkActions => self.construction.open = true,
            MenuAction::Play => self.game.open(crate::game::GameScreen::Map),
            MenuAction::UsePracticeEngine => self.engine.fall_back_now(),
            MenuAction::New => self.request(PendingAction::New),
            MenuAction::Open => self.file_window = Some(FileWindow::Open { path_text: String::new() }),
            MenuAction::OpenRecent(p) => self.request(PendingAction::Open(PathBuf::from(p))),
            MenuAction::ClearRecent => {
                self.recent.files.clear();
                write_json(self.paths.recent().as_deref(), &self.recent);
            }
            MenuAction::Save => {
                self.doc.saving_experiment = false;
                self.save();
            }
            MenuAction::SaveAs | MenuAction::SaveExperiment => {
                self.doc.saving_experiment = matches!(a, MenuAction::SaveExperiment);
                self.file_window = Some(FileWindow::SaveAs { name: self.doc.title.clone(), overwrite_confirm: false });
            }
            MenuAction::RestoreDraft => self.request(PendingAction::RestoreDraft),
            MenuAction::Examples => self.show_gallery = true,
            MenuAction::Settings => self.show_settings = true,
            MenuAction::Quit => self.request(PendingAction::Quit),
            MenuAction::Undo => self.do_undo(),
            MenuAction::Redo => self.do_redo(),
            MenuAction::Flip => self.flip_selection(),
            MenuAction::Tidy => self.tidy_now(true),
            MenuAction::DeleteSelection => self.delete_selection(),
            MenuAction::Fit => self.apply_command(crate::shortcuts::AppCommand::FitView),
            MenuAction::ResetView => self.apply_command(crate::shortcuts::AppCommand::ResetView),
            MenuAction::TogglePerf => self.show_perf = !self.show_perf,
            MenuAction::StartLesson(i) => self.request(PendingAction::StartLesson(i)),
            MenuAction::Help => self.show_help = true,
            MenuAction::TeacherView => self.game_open_teacher(),
            MenuAction::CrashLog => self.show_crash_log = true,
            MenuAction::About => self.show_about = true,
            MenuAction::StudentGuide => self.open_guide(crate::guide::STUDENT, crate::guide::locate(crate::guide::STUDENT)),
            MenuAction::TeacherGuide => self.open_guide(crate::guide::TEACHER, crate::guide::locate(crate::guide::TEACHER)),
            MenuAction::Export(k) => self.export(k),
            MenuAction::DocumentProperties | MenuAction::SeedAndDt => self.open_research_tab_from_menu(crate::sidedock::DockTab::Run),
            MenuAction::SelectAll => self.apply_command(crate::shortcuts::AppCommand::SelectAll),
            MenuAction::ToggleLabTools => self.set_lab_tools(!self.lab_tools()),
            MenuAction::ZoomIn => self.apply_command(crate::shortcuts::AppCommand::ZoomIn),
            MenuAction::ZoomOut => self.apply_command(crate::shortcuts::AppCommand::ZoomOut),
            MenuAction::TogglePanel(p) => self.toggle_panel(p),
            MenuAction::ResetDockWidth => self.reset_dock_width(),
            MenuAction::ToggleFollow => self.transport.follow = !self.transport.follow,
            MenuAction::ToggleRun => self.apply_command(crate::shortcuts::AppCommand::ToggleRun),
            MenuAction::Step => self.apply_command(crate::shortcuts::AppCommand::Step),
            MenuAction::RunToEnd => self.run_to_end(),
            MenuAction::Rewind => self.apply_command(crate::shortcuts::AppCommand::SeekStart),
            MenuAction::Build => self.apply_command(crate::shortcuts::AppCommand::Build),
            MenuAction::SetSpeed(p) => self.set_speed(p),
            MenuAction::StepsPerStep => self.open_steps_per_step(),
            MenuAction::AddInstrument(k) => self.add_instrument(k),
            MenuAction::ParameterSweep => self.open_research_tab_from_menu(crate::sidedock::DockTab::Sweep),
            MenuAction::ExperimentLog => self.open_research_tab_from_menu(crate::sidedock::DockTab::Log),
            MenuAction::EngineInfo => self.show_engine_info = true,
            MenuAction::RecentMessages => self.show_messages = true,
            MenuAction::EditComponentSource => self.edit_component_source(None),
            MenuAction::ShowGeneratedJulia => self.show_generated_julia(None),
            MenuAction::OpenEngineFolder => self.open_engine_folder(),
            MenuAction::ReloadComponents => self.reload_user_components(),
            MenuAction::OpenLearnPage(p) => self.open_learn_page(p),
            MenuAction::ResearchGuide => self.open_guide(crate::guide::RESEARCH, crate::guide::locate(crate::guide::RESEARCH)),
            MenuAction::ComponentDocs => self.show_dock_tab(crate::sidedock::DockTab::Docs),
        }
    }

    /// The menu row. Custom title bar (`TitlebarMode::Custom`): it is the window's title bar: the seven menus
    /// (`menubar::MENU`) leftmost, then the title block (logo, "BioNet", project), empty draggable room, the
    /// engine pill (Lab tools, or when the engine has a problem), the settings gear and the window buttons. System title bar: as before,
    /// without title block and window buttons (the OS title bar carries the name).
    pub fn menu_bar(&self, ui: &mut egui::Ui) -> Vec<MenuAction> {
        use crate::icons::Icon;
        use crate::theme;
        use crate::titlebar::{self, TitlebarMode};
        let custom = self.titlebar == TitlebarMode::Custom;
        let ctx = ui.ctx().clone();
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let active = ctx.input(|i| i.focused);
        if custom {
            let bar = ui.max_rect();
            let drag = titlebar::drag_region(ui, bar);
            titlebar::handle_drag_region(&ctx, &drag, maximized);
        }
        let project = self.titlebar_project();
        let tooltip = self.title_tooltip();
        let step = self.title_step();
        let compact = custom && ctx.content_rect().width() < theme::TITLEBAR_COMPACT_W;
        let height = if custom { theme::TOPBAR_MENU_H } else { theme::TOPBAR_MENU_H - 8.0 };
        let (mut out, right) = egui::containers::Sides::new().shrink_left().height(height).show(
            ui,
            |ui| {
                // Home has no IDE chrome: the title only (the menus belong to the bench)
                if self.screen == crate::app::Screen::Home {
                    if custom {
                        titlebar::title_block(ui, "", None, &tooltip, active);
                    }
                    return Vec::new();
                }
                crate::menubar::menus_ui(ui, self, |ui| {
                    if custom {
                        titlebar::title_block(ui, &project, step.as_deref(), &tooltip, active);
                    }
                })
            },
            |ui| {
                let mut out = Vec::new();
                if custom {
                    titlebar::window_buttons(ui, maximized, active);
                    ui.add_space(theme::SP_M);
                }
                ui.spacing_mut().item_spacing.x = 6.0;
                if widgets::icon_button(ui, Icon::Settings, "Settings (Ctrl+,)", true, false).clicked() {
                    out.push(MenuAction::Settings);
                }
                // narrow custom bar with the built-in engine offer: the pill shrinks to its icon so the menus keep their room;
                // learners see the engine only when something is wrong (Designer 02 §7)
                let offer = self.lab_tools() && self.offer_practice_engine();
                let pill = self.lab_tools() || matches!(self.status, crate::engine::EngineStatus::Failed(_) | crate::engine::EngineStatus::Disconnected);
                if pill && crate::splash::engine_pill_sized(ui, &self.status, self.engine_name.as_deref(), self.now_s, self.settings.look(), compact && offer) {
                    out.push(MenuAction::EngineInfo);
                }
                if offer {
                    let tip = "The full engine is taking a long time to start. The built-in engine starts right away with the simple components.";
                    let clicked = if compact {
                        widgets::icon_button(ui, Icon::FastForward, &format!("{}. {tip}", crate::hostclient::USE_PRACTICE_NOW), true, false).clicked()
                    } else {
                        widgets::button_small(ui, Kind::Secondary, None, crate::hostclient::USE_PRACTICE_NOW, true).on_hover_text(tip).clicked()
                    };
                    if clicked {
                        out.push(MenuAction::UsePracticeEngine);
                    }
                }
                out
            },
        );
        out.extend(right);
        out
    }

    /// Open the guide `name` found at `found` with the system's Markdown viewer; without a file (or when no program
    /// opens it) a small window says where the guide is.
    pub fn open_guide(&mut self, name: &str, found: Option<std::path::PathBuf>) {
        match found {
            Some(p) => match crate::guide::open_in_os(&p) {
                Ok(()) => self.toast(format!("Opened {}", p.display())),
                Err(e) => self.guide_note = Some(format!("Could not open the guide ({e}). It is here: {}", p.display())),
            },
            None => self.guide_note = Some(crate::guide::not_found_text(name)),
        }
    }

    /// Offer "Use the practice engine now": the engine is still starting after a few seconds and can fall back (P2-20).
    pub fn offer_practice_engine(&self) -> bool {
        self.status == crate::engine::EngineStatus::Handshaking && self.now_s >= crate::hostclient::FALLBACK_OFFER_S && self.engine.can_fall_back()
    }

    /// File > Document properties, Simulation > Seed and time step, Tools > Parameter sweep / Experiment log: the
    /// Lab tools tab (Lab tools turn on).
    pub fn open_research_tab_from_menu(&mut self, tab: crate::sidedock::DockTab) {
        if !self.lab_tools() {
            self.set_lab_tools(true);
        }
        self.show_dock_tab(tab);
    }

    /// Save-as and Open windows, unsaved prompt, restore offer, crash log and About.
    pub fn file_windows_ui(&mut self, ctx: &egui::Context) {
        // Save as
        if let Some(FileWindow::SaveAs { mut name, mut overwrite_confirm }) = self.file_window.clone() {
            let mut open = true;
            let mut action: Option<bool> = None; // Some(true)=save, Some(false)=cancel
            let docs = self.paths.docs.clone();
            egui::Window::new(crate::theme::b(if self.doc.saving_experiment { "Save experiment / results" } else { "Save network as" }).size(18.0)).collapsible(false).resizable(false).open(&mut open).show(ctx, |ui| {
                ui.label("Your networks are saved in:");
                ui.weak(docs.as_ref().map_or("(no folder)".to_string(), |d| d.display().to_string()));
                ui.horizontal(|ui| {
                    ui.label("Name");
                    let r = ui.text_edit_singleline(&mut name);
                    if r.changed() {
                        overwrite_confirm = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        action = Some(true);
                    }
                });
                let file = if self.doc.saving_experiment { crate::session::file_name(&name) } else { slug_file_name(&name) };
                ui.label(format!("File: {file}"));
                let exists = docs.as_ref().is_some_and(|d| d.join(&file).exists()) && self.doc.path.as_ref().and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).as_deref() != Some(file.as_str());
                if exists {
                    ui.label("There is already a network called this. Replace it?");
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Danger, None, "Replace", true).clicked() {
                            action = Some(true);
                        }
                        if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                            action = Some(false);
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        if widgets::button(ui, Kind::Primary, None, "Save", true).clicked() {
                            action = Some(true);
                        }
                        if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                            action = Some(false);
                        }
                    });
                }
                if exists && action == Some(true) && !overwrite_confirm {
                    // Enter on an existing name: ask first
                    action = None;
                    overwrite_confirm = true;
                }
            });
            if !open {
                action = Some(false);
            }
            match action {
                Some(true) => {
                    self.file_window = None;
                    let saved = if self.doc.saving_experiment { self.save_experiment_as(&name) } else { self.save_as(&name) };
                    self.doc.saving_experiment = false;
                    if saved {
                        if let Some(a) = self.save_then.take() {
                            self.perform(a);
                        }
                    } else {
                        self.save_then = None;
                    }
                }
                Some(false) => {
                    self.file_window = None;
                    self.save_then = None;
                    self.doc.saving_experiment = false;
                }
                None => self.file_window = Some(FileWindow::SaveAs { name, overwrite_confirm }),
            }
        }
        // Open
        if let Some(FileWindow::Open { mut path_text }) = self.file_window.clone() {
            let mut open = true;
            let mut chosen: Option<PathBuf> = None;
            let mut cancel = false;
            let mut files: Vec<(PathBuf, std::time::SystemTime)> = Vec::new();
            if let Some(dir) = &self.paths.docs {
                if let Ok(rd) = std::fs::read_dir(dir) {
                    for e in rd.filter_map(|e| e.ok()) {
                        let p = e.path();
                        if p.file_name().is_some_and(|n| n.to_string_lossy().ends_with(".bionet.json") || n.to_string_lossy().ends_with(".experiment.json")) {
                            let t = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                            files.push((p, t));
                        }
                    }
                }
            }
            files.sort_by_key(|f| std::cmp::Reverse(f.1));
            egui::Window::new(crate::theme::b("Open a network or experiment").size(18.0)).collapsible(false).resizable(false).open(&mut open).show(ctx, |ui| {
                if files.is_empty() {
                    ui.weak("No saved networks yet.");
                }
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for (p, t) in &files {
                        let stem = file_name(p).trim_end_matches(".bionet.json").to_string();
                        if ui.button(format!("{stem}    {}", date_text(*t))).clicked() {
                            chosen = Some(p.clone());
                        }
                    }
                });
                ui.label("Or type a full path:");
                ui.text_edit_singleline(&mut path_text);
                ui.horizontal(|ui| {
                    if widgets::button(ui, Kind::Primary, None, "Open", !path_text.trim().is_empty()).clicked() {
                        chosen = Some(PathBuf::from(path_text.trim()));
                    }
                    if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                        cancel = true;
                    }
                });
            });
            if let Some(p) = chosen {
                self.file_window = None;
                self.request(PendingAction::Open(p));
            } else if cancel || !open {
                self.file_window = None;
            } else {
                self.file_window = Some(FileWindow::Open { path_text });
            }
        }
        // unsaved prompt
        if let Some(a) = self.pending.clone() {
            let mut choice = None;
            let title = self.doc.title.clone();
            egui::Modal::new(Id::unique("unsaved")).frame(crate::widgets::overlay_frame(&crate::theme::tokens(ctx)).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.add(egui::Label::new(crate::theme::b(format!("Save \u{201c}{title}\u{201d} before {}?", a.verb())).size(18.0)).wrap());
                ui.add(egui::Label::new(if self.doc.recordings_dirty { SAVE_RESULTS_BODY } else { SAVE_PROMPT_BODY }).wrap());
                ui.horizontal(|ui| {
                    if widgets::button(ui, Kind::Primary, None, "Save", true).clicked() {
                        choice = Some(PendingChoice::Save);
                    }
                    if widgets::button(ui, Kind::Danger, None, "Don't save", true).clicked() {
                        choice = Some(PendingChoice::DontSave);
                    }
                    if widgets::button(ui, Kind::Secondary, None, "Cancel", true).clicked() {
                        choice = Some(PendingChoice::Cancel);
                    }
                });
            });
            if let Some(c) = choice {
                self.resolve_pending(c);
            }
        } else if self.restore_offer {
            let mut choice = None;
            egui::Modal::new(Id::unique("restore")).frame(crate::widgets::overlay_frame(&crate::theme::tokens(ctx)).inner_margin(egui::Margin::same(20))).show(ctx, |ui| {
                ui.set_width(380.0);
                ui.label(crate::theme::b("Pick up where you left off?").size(18.0));
                ui.label("BioNet kept a recovery copy of the network you were working on.");
                ui.horizontal(|ui| {
                    if widgets::button(ui, Kind::Primary, None, "Restore it", true).clicked() {
                        choice = Some(true);
                    }
                    if widgets::button(ui, Kind::Secondary, None, "Start fresh", true).clicked() {
                        choice = Some(false);
                    }
                });
            });
            if let Some(c) = choice {
                self.restore_offer = false;
                if c {
                    self.restore_autosave();
                } else {
                    self.discard_autosave();
                }
            }
        }
        if self.show_crash_log {
            let text = self
                .paths
                .crash_log()
                .and_then(|p| std::fs::read_to_string(p).ok())
                .map(|t| {
                    let lines: Vec<&str> = t.lines().collect();
                    lines[lines.len().saturating_sub(200)..].join("\n")
                })
                .unwrap_or_else(|| "No crash log: BioNet has not crashed on this computer.".to_string());
            let mut open = true;
            egui::Window::new(crate::theme::b("Crash log").size(18.0)).open(&mut open).show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| ui.monospace(&text));
            });
            self.show_crash_log = open;
        }
        if self.show_about {
            let mut open = true;
            egui::Window::new(crate::theme::b("About BioNet").size(18.0)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(crate::theme::b(format!("BioNet {}", env!("CARGO_PKG_VERSION"))));
                ui.label("A simulator for learning how real neurons work.");
            });
            self.show_about = open;
        }
        if self.show_fix_card {
            crate::helpcard::help_card_window(ctx, &mut self.show_fix_card);
        }
        if let Some(note) = self.guide_note.clone() {
            let mut open = true;
            egui::Window::new(crate::theme::b("Guide").size(18.0)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.set_max_width(420.0);
                ui.add(egui::Label::new(note).selectable(true).wrap());
            });
            if !open {
                self.guide_note = None;
            }
        }
        if self.show_messages {
            let mut open = true;
            let mut clear = false;
            egui::Window::new(crate::theme::b("Recent messages").size(18.0)).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.set_max_width(420.0);
                if self.message_log.is_empty() {
                    ui.weak("No messages yet.");
                }
                egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                    for m in self.message_log.iter().rev() {
                        ui.add(egui::Label::new(m.as_str()).selectable(true).wrap());
                        ui.separator();
                    }
                });
                if !self.message_log.is_empty() && widgets::button_small(ui, Kind::Secondary, None, "Clear", true).clicked() {
                    clear = true;
                }
            });
            if clear {
                self.message_log.clear();
            }
            self.show_messages = open;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;
    use crate::engine::EngineClient;
    use crate::settings::Settings;
    use crate::storage::Paths;
    use bionet_proto::{Command, Event};

    struct Null;
    impl EngineClient for Null {
        fn send(&mut self, _: Command) {}
        fn try_recv(&mut self) -> Option<Event> {
            None
        }
    }

    /// Polish item 4: Help -> Student guide opens the installed file, or says where the guide is.
    #[test]
    fn help_guides_open_or_explain() {
        let dir = tmp("guide");
        let mut a = app(&dir);
        a.apply_menu(MenuAction::StudentGuide);
        assert!(a.guide_note.is_none() && a.toasts.iter().any(|t| t.0.contains("student-guide.html")), "the repository guide opens: {:?} {:?}", a.guide_note, a.toasts);
        a.open_guide(crate::guide::TEACHER, None);
        assert!(a.guide_note.as_deref().is_some_and(|n| n.contains("docs/html/teacher-guide.html")), "{:?}", a.guide_note);
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-learn-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn app(dir: &Path) -> BioNetApp {
        let mut a = BioNetApp::new(Box::new(Null), Catalog::builtin());
        a.paths = Paths { config: Some(dir.join("cfg")), docs: Some(dir.join("docs")), profile: None };
        a
    }
    /// With Lab tools on: the researcher's save and replace guards.
    fn lab_app(dir: &Path) -> BioNetApp {
        let mut a = app(dir);
        a.workspace = crate::workspace::Workspace::Research;
        a
    }

    /// M5: with Lab tools on, a path lesson or challenge opens without a save question and turns Lab tools off;
    /// the network is kept in My networks.
    #[test]
    fn a_path_lesson_opens_without_asking_and_lab_tools_go_off() {
        let d = tmp("lab-path-lesson");
        let mut a = lab_app(&d);
        a.request(PendingAction::LoadDemo);
        let m = a.model.clone();
        a.undo.record("Move", None, &m);
        a.doc.recordings_dirty = true;
        let id = a.tutorial.data.path.entries().map(|(_, e)| e.id.clone()).find(|id| id.starts_with("c1_")).expect("a Stage 1 challenge");
        a.request(PendingAction::TutorialLesson { id, step: None, from_map: false });
        assert!(a.pending.is_none(), "no save dialog");
        assert!(!a.lab_tools(), "Lab tools are off in a path challenge");
        assert_eq!(crate::mynetworks::list(&d.join("docs")).len(), 1, "the network was kept in My networks");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn learners_are_never_asked_to_save() {
        let d = tmp("learner-no-dialogs");
        let mut a = app(&d);
        a.request(PendingAction::LoadDemo);
        let m = a.model.clone();
        a.undo.record("Move", None, &m);
        a.doc.recordings_dirty = true;
        a.request(PendingAction::StartLesson(0));
        assert!(a.pending.is_none());
        assert!(a.lesson.is_some(), "the lesson opens at once");
        assert_eq!(crate::mynetworks::list(&d.join("docs")).len(), 1, "the edited network was kept in My networks");
        a.doc.recordings_dirty = true;
        let ex = a.examples.iter().position(|e| e.doc.as_ref().is_ok_and(|d| document_to_model(d, None, &a.catalog).is_ok())).expect("an example the built-in catalog opens");
        for action in [PendingAction::RestartLesson, PendingAction::LeaveLesson, PendingAction::New, PendingAction::OpenExample(ex)] {
            a.request(action);
            assert!(a.pending.is_none());
        }
        assert_eq!(a.current_example, Some(ex), "{:?}", a.toasts);
        a.load_demo();
        a.request(PendingAction::Quit);
        assert!(a.pending.is_none() && a.quit_requested);
        let kept = crate::mynetworks::list(&d.join("docs"));
        assert_eq!(kept.len(), 2, "quitting keeps the unsaved network in My networks");
        let b = BioNetApp::startup(Box::new(Null), a.paths.clone());
        assert!(!b.restore_offer, "no restore question for learners");
        assert!(b.home.store.cache.is_none() && crate::mynetworks::list(&d.join("docs")).len() == 2, "it waits in My networks on Home");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lesson_navigation_cancel_preserves_recordings_and_discard_navigates() {
        let d = tmp("lesson-navigation");
        let mut a = lab_app(&d);
        a.start_lesson(0).unwrap();
        a.history.latest_step = Some(12);
        a.history.max_step_seen = 12;
        a.doc.recordings_dirty = true;
        let original_id = a.lesson.as_ref().unwrap().lesson.id.clone();
        for action in [PendingAction::LeaveLesson, PendingAction::RestartLesson] {
            a.request(action.clone());
            assert_eq!(a.pending, Some(action));
            a.resolve_pending(PendingChoice::Cancel);
            assert_eq!(a.lesson.as_ref().unwrap().lesson.id, original_id);
            assert_eq!(a.history.latest_step, Some(12));
            assert!(a.doc.recordings_dirty);
        }
        let reader = a.tutorial.reader_lesson.clone();
        crate::tutorial::open_lesson(&mut a, "t00_01_welcome", Some(1));
        assert!(matches!(a.pending, Some(PendingAction::TutorialLesson { .. })));
        a.resolve_pending(PendingChoice::Cancel);
        assert_eq!(a.tutorial.reader_lesson, reader);
        assert_eq!(a.history.latest_step, Some(12));
        a.game_open_lesson(&original_id, None, crate::game::LaunchFrom::Map);
        assert!(matches!(a.pending, Some(PendingAction::GameLesson { .. })));
        a.resolve_pending(PendingChoice::Cancel);
        assert_eq!(a.history.latest_step, Some(12));
        a.request(PendingAction::RestartLesson);
        a.resolve_pending(PendingChoice::DontSave);
        assert_eq!(a.lesson.as_ref().unwrap().lesson.id, original_id);
        assert!(a.history.latest_step.is_none());
        a.doc.recordings_dirty = true;
        a.request(PendingAction::LeaveLesson);
        a.resolve_pending(PendingChoice::DontSave);
        assert!(a.lesson.is_none());
        assert!(!a.doc.recordings_dirty);
    }

    #[test]
    fn lesson_recordings_save_snapshot_before_leaving() {
        let d = tmp("lesson-save");
        let mut a = lab_app(&d);
        a.start_lesson(0).unwrap();
        a.recording_origin = Some(crate::session::RecordingOrigin::capture(&a));
        let sizes: Vec<_> = a.model.pops.values().map(|p| (p.id, p.size)).collect();
        let pop = sizes.first().unwrap().0;
        a.history.reset(a.model.dt_ms, &sizes);
        a.history.ingest_frame(1, &[(pop.engine_id(), vec![0])], &[], &Default::default());
        a.doc.recordings_dirty = true;
        a.request(PendingAction::LeaveLesson);
        a.resolve_pending(PendingChoice::Save);
        assert!(a.lesson.is_some());
        assert!(a.doc.saving_experiment);
        assert_eq!(a.save_then, Some(PendingAction::LeaveLesson));
        let path = d.join("lesson.experiment.json");
        a.save_experiment(&path).unwrap();
        let action = a.save_then.take().unwrap();
        a.perform(action);
        assert!(a.lesson.is_none());
        a.open_experiment(&path).unwrap();
        assert_eq!(a.history.latest_step, Some(1));
        assert_eq!(a.history.spikes.len(), 1);
        assert_eq!(a.model.pops.len(), sizes.len());
    }

    #[test]
    fn replacing_network_stops_playback_and_resets_inspection() {
        let d = tmp("replacement-playback");
        let mut a = app(&d);
        a.transport.running = true;
        a.transport.inspected_step = Some(10);
        a.transport.pending_rewind = Some(5);
        a.transport.scrub_target = Some(8);
        a.transport.follow = false;
        a.research.playback = Some(crate::research::protocol::Playback {
            target: 100, sent: 20, schedule: vec![], next: 0,
        });
        a.new_network();
        assert!(!a.transport.running);
        assert_eq!(a.transport.inspected_step, None);
        assert_eq!(a.transport.pending_rewind, None);
        assert_eq!(a.transport.scrub_target, None);
        assert!(a.transport.follow);
        assert!(a.research.playback.is_none());
        assert!(matches!(a.outbox.last(), Some(Command::Pause)));
        assert!(a.built_hash.is_none());
    }

    #[test]
    fn recordings_guard_cancel_and_network_save() {
        let d = tmp("recordings-guard");
        let mut a = lab_app(&d);
        a.request(PendingAction::LoadDemo);
        a.doc.recordings_dirty = true;
        a.request(PendingAction::New);
        assert_eq!(a.pending, Some(PendingAction::New));
        a.resolve_pending(PendingChoice::Cancel);
        assert!(!a.model.pops.is_empty());
        assert!(a.doc.recordings_dirty);
        assert!(a.save_as("Network only"));
        assert!(a.doc.recordings_dirty);
        a.request(PendingAction::Quit);
        a.resolve_pending(PendingChoice::Save);
        assert!(!a.quit_requested);
        assert!(a.file_window.is_some());
        assert!(a.doc.recordings_dirty);
    }

    #[test]
    fn dirty_after_edit_clean_after_save() {
        let d = tmp("dirty");
        let mut a = lab_app(&d);
        assert!(!a.dirty());
        a.load_demo();
        assert!(a.dirty());
        assert!(a.save_as("My net"));
        assert!(!a.dirty());
        assert!(d.join("docs").join("my_net.bionet.json").is_file());
        a.apply_command(crate::shortcuts::AppCommand::SelectAll);
        a.delete_selection();
        assert!(a.model.pops.is_empty());
        assert!(a.dirty(), "deleting the final group is an unsaved edit");
        a.request(PendingAction::New);
        assert_eq!(a.pending, Some(PendingAction::New));
        a.resolve_pending(PendingChoice::Cancel);
        assert!(a.dirty());
        assert!(a.save());
        assert!(!a.dirty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn request_prompts_when_dirty() {
        let d = tmp("prompt");
        let mut a = lab_app(&d);
        a.request(PendingAction::LoadDemo);
        let m = a.model.clone();
        a.undo.record("Move", None, &m); // the student edits the demo
        a.request(PendingAction::New);
        assert_eq!(a.pending, Some(PendingAction::New));
        assert_eq!(a.model.pops.len(), 3);
        a.resolve_pending(PendingChoice::DontSave);
        assert!(a.model.pops.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn autosave_written_and_offered() {
        let d = tmp("autosave");
        let mut a = app(&d);
        a.load_demo();
        a.now_s = 11.0;
        a.autosave_tick();
        let p = a.paths.autosave().unwrap();
        assert!(p.is_file());
        let mut lab = Settings { workspace: crate::workspace::Workspace::Research, ..Settings::default() };
        write_json(a.paths.settings().as_deref(), &lab);
        let b = BioNetApp::startup(Box::new(Null), a.paths.clone());
        assert!(b.restore_offer, "Lab tools users are asked");
        lab.workspace = crate::workspace::Workspace::Lab;
        write_json(a.paths.settings().as_deref(), &lab);
        let b = BioNetApp::startup(Box::new(Null), a.paths.clone());
        assert!(!b.restore_offer && b.model.pops.len() == 3, "learners get their network back without a question");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn save_as_then_open_roundtrip() {
        let d = tmp("roundtrip");
        let mut a = app(&d);
        a.load_demo();
        assert!(a.save_as("Round trip"));
        let path = a.doc.path.clone().unwrap();
        let mut b = app(&d);
        b.open_path(&path);
        assert_eq!(b.model.pops.len(), 3);
        assert_eq!(b.doc.title, "Round trip");
        assert!(!b.dirty());
        assert_eq!(b.recent.files.len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }

    #[test]
    fn untouched_demo_is_clean() {
        let d = tmp("demo_clean");
        let mut a = lab_app(&d);
        a.request(PendingAction::LoadDemo);
        assert_eq!(a.model.pops.len(), 3);
        assert!(!a.dirty(), "an untouched demo has nothing to save");
        a.request(PendingAction::New);
        assert!(a.pending.is_none(), "no prompt for an untouched demo");
        assert!(a.model.pops.is_empty());
        a.request(PendingAction::LoadDemo);
        let m = a.model.clone();
        a.undo.record("Move", None, &m);
        assert!(a.dirty());
        a.request(PendingAction::New);
        assert_eq!(a.pending, Some(PendingAction::New), "an edited demo asks first");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn save_prompt_names_the_action() {
        assert_eq!(PendingAction::New.verb(), "starting a new network");
        assert_eq!(PendingAction::OpenExample(0).verb(), "opening the example");
        assert_eq!(PendingAction::LoadDemo.verb(), "loading the demo network");
        assert_eq!(PendingAction::StartLesson(0).verb(), "starting the lesson");
        assert_eq!(PendingAction::Quit.verb(), "closing BioNet");
    }

    #[test]
    fn open_error_names_the_file_and_a_next_step() {
        let d = tmp("open_err");
        let mut a = app(&d);
        a.open_path(&d.join("lost.bionet.json"));
        let t = &a.toasts.back().expect("toast").0;
        assert!(t.starts_with("Could not open \u{201c}lost.bionet.json\u{201d}") && t.contains("File > Open"), "{t}");
        assert_eq!(a.message_log.back(), Some(t));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(feature = "mock")]
    #[test]
    fn prompt_and_recent_messages_on_screen() {
        let mut h = crate::headless::Headless::new();
        h.app.workspace = crate::workspace::Workspace::Research;
        h.frames(3);
        h.app.request(PendingAction::LoadDemo);
        let m = h.app.model.clone();
        h.app.undo.record("Move", None, &m);
        h.app.request(PendingAction::OpenExample(0));
        h.frames(2);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert!(texts.iter().any(|t| t.contains("before opening the example?")), "{texts:?}");
        assert!(texts.iter().any(|t| t == SAVE_PROMPT_BODY), "{texts:?}");
        h.app.resolve_pending(PendingChoice::Cancel);
        h.app.toast("Saved a.bionet.json");
        h.app.apply_menu(MenuAction::RecentMessages);
        h.frames(2);
        assert!(crate::shot::collect_texts(&h.last_shapes).iter().any(|t| t == "Saved a.bionet.json"));
    }
}
