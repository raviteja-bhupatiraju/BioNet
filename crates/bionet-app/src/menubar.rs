//! The menu bar, driven by one table (`MENU`): File, Edit, View, Help (about 20 entries, `LEARNER_MENU`) while Lab
//! tools is off; with Lab tools also Simulation, Tools and Learn and every entry. Shortcut text comes from
//! `shortcuts::SHORTCUTS` through `cmd`, so menus never drift from the key handling.
use crate::app::BioNetApp;
use crate::export::ExportKind;
use crate::filemenu::MenuAction;
use crate::shortcuts::AppCommand;
use crate::workspace::{LearnPage, Panel, SpeedPreset};

/// The top-level menus, left to right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    File,
    Edit,
    View,
    Simulation,
    Tools,
    Learn,
    Help,
}

impl Menu {
    pub const ALL: [Menu; 7] = [Menu::File, Menu::Edit, Menu::View, Menu::Simulation, Menu::Tools, Menu::Learn, Menu::Help];
    pub fn label(self) -> &'static str {
        match self {
            Menu::File => "File",
            Menu::Edit => "Edit",
            Menu::View => "View",
            Menu::Simulation => "Simulation",
            Menu::Tools => "Tools",
            Menu::Learn => "Learn",
            Menu::Help => "Help",
        }
    }
}

/// Entries whose items are made at run time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dynamic {
    /// The recent files, then "Clear recent files" (`OpenRecent`, `ClearRecent`).
    RecentFiles,
    /// The stand-alone labs (`StartLesson`).
    StandaloneLabs,
    /// The instrument kinds (`AddInstrument`).
    Instruments,
    /// The engine's name and state (no action).
    EngineStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Action(MenuAction),
    Separator,
    Dynamic(Dynamic),
    /// A line of muted text.
    Note,
}

/// One row of the menu table. `sub` names the submenu the row sits in ("" = directly in the menu).
pub struct MenuSpec {
    pub menu: Menu,
    pub sub: &'static str,
    pub label: &'static str,
    pub item: Item,
    pub cmd: Option<AppCommand>,
    pub enabled_fn: fn(&BioNetApp) -> bool,
}

const QUIT_LABEL: &str = if cfg!(windows) { "Exit" } else { "Quit" };
/// Tools submenu for component authors (A16, D14): VS Code, generated Julia code, reload, drawing speed.
pub const ADVANCED: &str = "Advanced (for component authors)";

fn always(_: &BioNetApp) -> bool {
    true
}
fn not_in_lesson(a: &BioNetApp) -> bool {
    a.lesson.is_none()
}
fn can_undo(a: &BioNetApp) -> bool {
    a.undo.can_undo()
}
fn can_redo(a: &BioNetApp) -> bool {
    a.undo.can_redo()
}
fn has_sel(a: &BioNetApp) -> bool {
    !a.selection.pops().is_empty()
}
fn has_any_sel(a: &BioNetApp) -> bool {
    !a.selection.pops().is_empty() || !a.selection.items.is_empty()
}
fn has_pops(a: &BioNetApp) -> bool {
    !a.model.pops.is_empty()
}
/// The simulation can be driven: the engine takes commands and no game page covers the lab.
fn sim_ok(a: &BioNetApp) -> bool {
    a.status.can_command() && !a.game_page_open()
}
fn no_game_page(a: &BioNetApp) -> bool {
    !a.game_page_open()
}
fn sim_unlocked(a: &BioNetApp) -> bool {
    sim_ok(a) && a.lesson.is_none()
}
fn can_rewind(a: &BioNetApp) -> bool {
    sim_ok(a) && a.built_hash.is_some()
}
fn has_experiment_draft(a: &BioNetApp) -> bool {
    a.experiment_draft.is_some()
}
fn can_fall_back(a: &BioNetApp) -> bool {
    a.status == crate::engine::EngineStatus::Handshaking && a.engine.can_fall_back()
}
fn game_on(a: &BioNetApp) -> bool {
    a.game.enabled()
}
fn has_pops_unlocked(a: &BioNetApp) -> bool {
    has_pops(a) && a.lesson.is_none()
}

macro_rules! row {
    ($menu:ident, $sub:expr, $label:expr, $act:expr, $cmd:expr, $en:expr) => {
        MenuSpec { menu: Menu::$menu, sub: $sub, label: $label, item: Item::Action($act), cmd: $cmd, enabled_fn: $en }
    };
}
macro_rules! sep {
    ($menu:ident, $sub:expr) => {
        MenuSpec { menu: Menu::$menu, sub: $sub, label: "", item: Item::Separator, cmd: None, enabled_fn: always }
    };
}
macro_rules! dynamic {
    ($menu:ident, $sub:expr, $d:ident, $en:expr) => {
        MenuSpec { menu: Menu::$menu, sub: $sub, label: "", item: Item::Dynamic(Dynamic::$d), cmd: None, enabled_fn: $en }
    };
}
macro_rules! note {
    ($menu:ident, $sub:expr, $label:expr) => {
        MenuSpec { menu: Menu::$menu, sub: $sub, label: $label, item: Item::Note, cmd: None, enabled_fn: always }
    };
}

use AppCommand as C;
use MenuAction as A;

/// Every menu entry of the app, in display order.
pub static MENU: &[MenuSpec] = &[
    // ---- File
    row!(File, "", "New", A::New, Some(C::New), not_in_lesson),
    row!(File, "", "Open\u{2026}", A::Open, Some(C::Open), not_in_lesson),
    dynamic!(File, "Open recent", RecentFiles, not_in_lesson),
    row!(File, "", "Open example\u{2026}", A::Examples, Some(C::OpenExample), not_in_lesson),
    sep!(File, ""),
    row!(File, "", "Save network", A::Save, Some(C::Save), not_in_lesson),
    row!(File, "", "Save network as\u{2026}", A::SaveAs, Some(C::SaveAs), not_in_lesson),
    row!(File, "", "Save experiment / results\u{2026}", A::SaveExperiment, None, always),
    row!(File, "", "Restore saved draft", A::RestoreDraft, None, has_experiment_draft),
    sep!(File, ""),
    row!(File, "Export", "Spikes as CSV\u{2026}", A::Export(ExportKind::SpikesCsv), Some(C::ExportSpikes), always),
    row!(File, "Export", "Traces as CSV\u{2026}", A::Export(ExportKind::TracesCsv), None, always),
    row!(File, "Export", "Run result for the command-line tool (JSON)\u{2026}", A::Export(ExportKind::RunResult), None, always),
    row!(File, "Export", "Batch-run file for the command-line tool\u{2026}", A::Export(ExportKind::RunInput), None, always),
    row!(File, "Export", "Sweep file for the command-line tool\u{2026}", A::Export(ExportKind::SweepSpec), None, always),
    row!(File, "Export", "Sweep results as CSV\u{2026}", A::Export(ExportKind::SweepCsv), None, always),
    sep!(File, ""),
    row!(File, "", "Document properties", A::DocumentProperties, None, not_in_lesson),
    sep!(File, ""),
    row!(File, "", QUIT_LABEL, A::Quit, Some(C::Quit), always),
    // ---- Edit
    row!(Edit, "", "Undo", A::Undo, Some(C::Undo), can_undo),
    row!(Edit, "", "Redo", A::Redo, Some(C::Redo), can_redo),
    sep!(Edit, ""),
    row!(Edit, "", "Delete", A::DeleteSelection, Some(C::DeleteSelection), has_any_sel),
    row!(Edit, "", "Select all", A::SelectAll, Some(C::SelectAll), has_pops),
    sep!(Edit, ""),
    row!(Edit, "", "Flip selected groups", A::Flip, Some(C::Flip), has_sel),
    row!(Edit, "", "Tidy up network", A::Tidy, None, has_pops_unlocked),
    sep!(Edit, ""),
    row!(Edit, "", "Settings\u{2026}", A::Settings, Some(C::Settings), always),
    // ---- View
    row!(View, "", "Lab tools", A::ToggleLabTools, Some(C::WorkspaceResearch), always),
    sep!(View, ""),
    row!(View, "", "Zoom in", A::ZoomIn, Some(C::ZoomIn), always),
    row!(View, "", "Zoom out", A::ZoomOut, Some(C::ZoomOut), always),
    row!(View, "", "Fit everything", A::Fit, Some(C::FitView), always),
    row!(View, "", "Reset view", A::ResetView, Some(C::ResetView), always),
    sep!(View, ""),
    row!(View, "Panels", "Shelf", A::TogglePanel(Panel::Components), None, always),
    row!(View, "Panels", "Properties and help", A::TogglePanel(Panel::SidePanel), None, always),
    row!(View, "Panels", "Plots", A::TogglePanel(Panel::Plots), None, always),
    row!(View, "Panels", "Problems", A::TogglePanel(Panel::Problems), None, always),
    row!(View, "Panels", "Status bar", A::TogglePanel(Panel::StatusBar), None, always),
    sep!(View, "Panels"),
    row!(View, "Panels", "Reset Properties panel width", A::ResetDockWidth, None, always),
    row!(View, "", "Keep plots scrolled to now", A::ToggleFollow, None, always),
    row!(Edit, "", "Network actions\u{2026}", A::NetworkActions, Some(C::NetworkActions), always),
    // ---- Simulation
    row!(Simulation, "", "Run continuously / Pause", A::ToggleRun, Some(C::ToggleRun), sim_ok),
    row!(Simulation, "", "Step", A::Step, Some(C::Step), sim_ok),
    row!(Simulation, "", "Run protocol", A::RunToEnd, Some(C::RunToEnd), sim_unlocked),
    row!(Simulation, "", "Rewind to start", A::Rewind, Some(C::SeekStart), can_rewind),
    row!(Simulation, "", "Build / rebuild", A::Build, Some(C::Build), sim_ok),
    sep!(Simulation, ""),
    row!(Simulation, "Speed", "1/10\u{d7}", A::SetSpeed(SpeedPreset::Tenth), None, no_game_page),
    row!(Simulation, "Speed", "1\u{d7} (real time)", A::SetSpeed(SpeedPreset::One), None, no_game_page),
    row!(Simulation, "Speed", "10\u{d7}", A::SetSpeed(SpeedPreset::Ten), None, no_game_page),
    row!(Simulation, "Speed", "As fast as possible", A::SetSpeed(SpeedPreset::Max), None, no_game_page),
    row!(Simulation, "", "Time steps per press of Step\u{2026}", A::StepsPerStep, None, no_game_page),
    sep!(Simulation, ""),
    row!(Simulation, "", "Seed and time step", A::SeedAndDt, None, sim_unlocked),
    dynamic!(Simulation, "Engine", EngineStatus, always),
    row!(Simulation, "Engine", "Use the built-in engine now", A::UsePracticeEngine, None, can_fall_back),
    row!(Simulation, "Engine", "About the engines\u{2026}", A::EngineInfo, None, always),
    sep!(Simulation, "Engine"),
    note!(Simulation, "Engine", "Compute device (CPU or GPU): change it in Settings > Advanced"),
    // ---- Tools
    dynamic!(Tools, "Add a plot", Instruments, not_in_lesson),
    row!(Tools, "", "Parameter sweep", A::ParameterSweep, None, not_in_lesson),
    row!(Tools, "", "Experiment log", A::ExperimentLog, None, always),
    sep!(Tools, ""),
    row!(Tools, ADVANCED, "Edit component source in VS Code", A::EditComponentSource, None, always),
    row!(Tools, ADVANCED, "Show the Julia code BioNet makes for this component", A::ShowGeneratedJulia, None, always),
    row!(Tools, ADVANCED, "Open engine folder in VS Code", A::OpenEngineFolder, None, always),
    row!(Tools, ADVANCED, "Reload user components", A::ReloadComponents, Some(C::ReloadComponents), always),
    sep!(Tools, ADVANCED),
    row!(Tools, ADVANCED, "Show drawing speed (frame time)", A::TogglePerf, Some(C::TogglePerf), always),
    // ---- Learn
    row!(Learn, "", "Course", A::OpenLearnPage(LearnPage::Course), None, always),
    row!(Learn, "", "World map", A::Play, None, game_on),
    dynamic!(Learn, "Extra labs", StandaloneLabs, always),
    row!(Learn, "", "Glossary", A::OpenLearnPage(LearnPage::Glossary), None, always),
    row!(Learn, "", "Notes", A::OpenLearnPage(LearnPage::Notes), None, always),
    row!(Learn, "", "Progress", A::OpenLearnPage(LearnPage::BookMap), None, always),
    sep!(Learn, ""),
    row!(Learn, "", "Profile\u{2026}", A::OpenLearnPage(LearnPage::Profile), None, game_on),
    row!(Learn, "", "Teacher view (for instructors)\u{2026}", A::TeacherView, None, always),
    // ---- Help
    row!(Help, "", "Keyboard and mouse\u{2026}", A::Help, Some(C::Help), always),
    row!(Help, "", "Student guide", A::StudentGuide, None, always),
    row!(Help, "", "Teacher guide", A::TeacherGuide, None, always),
    row!(Help, "", "Analyze workspace guide", A::ResearchGuide, None, always),
    row!(Help, "", "Component docs", A::ComponentDocs, None, always),
    row!(Help, "", "Recent messages\u{2026}", A::RecentMessages, None, always),
    sep!(Help, ""),
    row!(Help, "", "Show the crash log", A::CrashLog, None, always),
    row!(Help, "", "About BioNet", A::About, None, always),
];

/// The menus a learner sees (Lab tools off).
pub const LEARNER_MENUS: [Menu; 4] = [Menu::File, Menu::Edit, Menu::View, Menu::Help];

/// The rows a learner sees (Lab tools off); every other row needs Lab tools.
fn learner_row(item: &Item) -> bool {
    matches!(
        item,
        Item::Action(
            A::New | A::Open | A::Examples | A::SaveAs | A::Quit | A::Undo | A::Redo | A::DeleteSelection | A::SelectAll | A::NetworkActions | A::Settings
                | A::ToggleLabTools | A::ZoomIn | A::ZoomOut | A::Fit | A::ResetView | A::Help | A::StudentGuide | A::TeacherGuide | A::RecentMessages | A::About
        )
    )
}

/// The row is shown in the menus now.
fn row_shown(app: &BioNetApp, spec: &MenuSpec) -> bool {
    app.lab_tools() || learner_row(&spec.item)
}

/// Shortcut text of a menu row: the first binding of its command in `SHORTCUTS`.
pub fn shortcut_text(cmd: Option<AppCommand>) -> Option<String> {
    let c = cmd?;
    crate::shortcuts::SHORTCUTS.iter().find(|s| s.2 == c).map(|s| crate::shortcuts::binding_label(s.0, s.1))
}

/// Check / radio state of an action, None = a plain button.
pub fn checked(app: &BioNetApp, a: &MenuAction) -> Option<bool> {
    match a {
        A::ToggleLabTools => Some(app.lab_tools()),
        A::TogglePanel(p) => Some(app.panel_visible(*p)),
        A::ToggleFollow => Some(app.transport.follow),
        A::TogglePerf => Some(app.show_perf),
        A::SetSpeed(p) => Some(app.speed_preset() == Some(*p)),
        _ => None,
    }
}

/// Label shown for a row (Undo and Redo name what they undo).
fn row_label(app: &BioNetApp, spec: &MenuSpec) -> String {
    match &spec.item {
        Item::Action(A::Undo) => app.undo.undo_label().map_or_else(|| spec.label.to_string(), |l| format!("Undo: {l}")),
        Item::Action(A::Redo) => app.undo.redo_label().map_or_else(|| spec.label.to_string(), |l| format!("Redo: {l}")),
        _ => spec.label.to_string(),
    }
}

const LOCKED_TIP: &str = "Leave the lesson first.";
const GAME_TIP: &str = "Close the game page first.";
pub const ENGINE_STARTING_TIP: &str = "The engine is still starting. Run, Step and Build turn on when it is ready.";
pub const ENGINE_STOPPED_TIP: &str = "The engine stopped. Click the engine label at the top right for details.";
pub const NO_ENGINE_TIP: &str = "No engine is connected.";

/// Rows that are off while a lesson runs.
fn locked_in_lesson(a: &MenuAction) -> bool {
    matches!(a, A::New | A::Open | A::Examples | A::Save | A::SaveAs | A::DocumentProperties | A::Tidy | A::RunToEnd | A::SeedAndDt | A::ParameterSweep)
}

/// Rows that need an engine that takes commands.
fn needs_engine(a: &MenuAction) -> bool {
    matches!(a, A::ToggleRun | A::Step | A::RunToEnd | A::Rewind | A::Build | A::SeedAndDt)
}

fn engine_tip(s: &crate::engine::EngineStatus) -> &'static str {
    match s {
        crate::engine::EngineStatus::Handshaking => ENGINE_STARTING_TIP,
        crate::engine::EngineStatus::Failed(_) => ENGINE_STOPPED_TIP,
        _ => NO_ENGINE_TIP,
    }
}

/// Why a disabled row is off, when the reason is one the student can act on (D12). Shown as a muted line at the top
/// of the menu (`menu_notes`) and as the row's disabled hover text.
fn disabled_reason(app: &BioNetApp, spec: &MenuSpec) -> Option<&'static str> {
    if (spec.enabled_fn)(app) {
        return None;
    }
    let Item::Action(a) = &spec.item else { return None };
    if app.lesson.is_some() && locked_in_lesson(a) {
        return Some(LOCKED_TIP);
    }
    if needs_engine(a) && !app.status.can_command() {
        return Some(engine_tip(&app.status));
    }
    None
}

/// The distinct reasons of the disabled rows of `menu` at level `sub`, in table order.
fn menu_notes(app: &BioNetApp, menu: Menu, sub: &str) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    for spec in MENU.iter().filter(|s| s.menu == menu && s.sub == sub && row_shown(app, s)) {
        if let Some(why) = disabled_reason(app, spec) {
            if !v.contains(&why) {
                v.push(why);
            }
        }
    }
    v
}

fn action_row(ui: &mut egui::Ui, app: &BioNetApp, spec: &MenuSpec, a: &MenuAction, out: &mut Vec<MenuAction>) {
    let enabled = (spec.enabled_fn)(app);
    let label = row_label(app, spec);
    // checked entries are drawn selected (highlighted), the unchecked ones of the same kind plain
    let mut b = egui::Button::new(label).selected(checked(app, a) == Some(true));
    if let Some(s) = shortcut_text(spec.cmd) {
        b = b.shortcut_text(s);
    }
    let r = ui.add_enabled(enabled, b);
    let r = match (enabled, disabled_reason(app, spec)) {
        (true, _) => r,
        (false, Some(why)) => r.on_disabled_hover_text(why),
        (false, None) if app.lesson.is_some() => r.on_disabled_hover_text(LOCKED_TIP),
        (false, None) if app.game_page_open() => r.on_disabled_hover_text(GAME_TIP),
        (false, None) => r,
    };
    if r.clicked() {
        out.push(a.clone());
        ui.close();
    }
}

fn dynamic_rows(ui: &mut egui::Ui, app: &BioNetApp, d: Dynamic, out: &mut Vec<MenuAction>) {
    let t = crate::theme::tokens(ui.ctx());
    match d {
        Dynamic::RecentFiles => {
            if app.recent.files.is_empty() {
                ui.add_enabled(false, egui::Button::new("(nothing yet)"));
            }
            for f in &app.recent.files {
                let name = std::path::Path::new(f).file_name().map_or_else(|| f.clone(), |n| n.to_string_lossy().into_owned());
                if ui.button(name).on_hover_text(f).clicked() {
                    out.push(A::OpenRecent(f.clone()));
                    ui.close();
                }
            }
            if !app.recent.files.is_empty() {
                ui.separator();
                if ui.button("Clear recent files").clicked() {
                    out.push(A::ClearRecent);
                    ui.close();
                }
            }
        }
        Dynamic::StandaloneLabs => {
            ui.label(crate::theme::muted("Hands-on labs that go with the course. Each card names the course lesson it goes with. Labs keep their own progress, apart from the course.", &t).size(12.0));
            for (i, e) in app.lessons.iter().enumerate().take(app.tutorial.n_builtin) {
                let (label, ok) = match &e.lesson {
                    Ok(l) => {
                        let done = app.progress.lessons.get(&l.id).is_some_and(|p| p.completed);
                        (format!("{}{}", l.title, if done { " \u{2014} done" } else { "" }), true)
                    }
                    Err(_) => (format!("Extra lab {}", e.number), false),
                };
                if ui.add_enabled(ok, egui::Button::new(label)).clicked() {
                    out.push(A::StartLesson(i));
                    ui.close();
                }
            }
        }
        Dynamic::Instruments => {
            // like the bottom panel's Add instrument: greyed out, with the reason, when no group fits
            let live = crate::instruments::InstrumentsLive {
                model: &app.model,
                history: &app.history,
                catalog: &app.catalog,
                selection: &app.selection,
                running: app.transport.running,
                now_s: app.now_s,
                engine_name: app.engine_name.as_deref(),
            };
            for (kind, label) in crate::instruments::spec::MENU {
                let why = crate::instruments::instrument_unfit_reason(&live, kind);
                let r = ui.add_enabled(why.is_none(), egui::Button::new(label)).on_hover_text(crate::instruments::spec::help(kind).0);
                let r = match why {
                    Some(w) => r.on_disabled_hover_text(w),
                    None => r,
                };
                if r.clicked() {
                    out.push(A::AddInstrument(kind));
                    ui.close();
                }
            }
        }
        Dynamic::EngineStatus => {
            let name = crate::splash::engine_display_name(app.engine_name.as_deref());
            let ver = app.engine_version.as_deref().map(|v| format!(" {v}")).unwrap_or_default();
            ui.label(crate::theme::muted(format!("{name}{ver}: {}", crate::splash::status_words(&app.status)), &t).size(12.0));
        }
    }
}

/// Draw the rows of `menu` in submenu `sub`; submenus open at the position of their first row.
fn rows(ui: &mut egui::Ui, app: &BioNetApp, menu: Menu, sub: &str, out: &mut Vec<MenuAction>) {
    let notes = menu_notes(app, menu, sub);
    if !notes.is_empty() {
        let t = crate::theme::tokens(ui.ctx());
        for why in &notes {
            ui.add(egui::Label::new(crate::theme::muted(*why, &t).size(12.0)).wrap());
        }
        ui.separator();
    }
    let mut subs_done: Vec<&str> = Vec::new();
    for spec in MENU.iter().filter(|s| s.menu == menu && row_shown(app, s)) {
        if spec.sub != sub {
            // a submenu of this level: open it where its first row sits
            if sub.is_empty() && !subs_done.contains(&spec.sub) {
                subs_done.push(spec.sub);
                let name = spec.sub;
                let enabled = (spec.enabled_fn)(app) || !matches!(spec.item, Item::Dynamic(_));
                ui.add_enabled_ui(enabled, |ui| {
                    ui.menu_button(name, |ui| rows(ui, app, menu, name, out));
                });
            }
            continue;
        }
        match &spec.item {
            Item::Action(a) => action_row(ui, app, spec, a, out),
            Item::Separator => {
                ui.separator();
            }
            Item::Dynamic(d) => dynamic_rows(ui, app, *d, out),
            Item::Note => {
                ui.label(crate::theme::muted(spec.label, &crate::theme::tokens(ui.ctx())).size(12.0));
            }
        }
    }
}

/// The seven menus, left to right.
/// The seven menus, left to right; `trailing` draws right after "Help" in the same row (the title block).
pub fn menus_ui(ui: &mut egui::Ui, app: &BioNetApp, trailing: impl FnOnce(&mut egui::Ui)) -> Vec<MenuAction> {
    let mut out = Vec::new();
    egui::MenuBar::new().ui(ui, |ui| {
        for m in Menu::ALL.into_iter().filter(|m| app.lab_tools() || LEARNER_MENUS.contains(m)) {
            let enabled = !(m == Menu::Simulation && app.game_page_open());
            let r = ui.add_enabled_ui(enabled, |ui| {
                ui.menu_button(m.label(), |ui| {
                    ui.set_min_width(220.0);
                    rows(ui, app, m, "", &mut out);
                })
            });
            if !enabled {
                r.response.on_disabled_hover_text(GAME_TIP);
            }
        }
        trailing(ui);
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::{binding_label, SHORTCUTS};

    /// Variants whose rows are made at run time, by the `Dynamic` entry that makes them.
    fn dynamic_of(name: &str) -> Option<Dynamic> {
        match name {
            "OpenRecent" | "ClearRecent" => Some(Dynamic::RecentFiles),
            "StartLesson" => Some(Dynamic::StandaloneLabs),
            "AddInstrument" => Some(Dynamic::Instruments),
            _ => None,
        }
    }

    /// Fails to compile when a variant is added without a decision here (no wildcard arm).
    fn sample(a: &MenuAction) -> Vec<MenuAction> {
        use crate::export::ExportKind as E;
        match a {
            A::Play | A::UsePracticeEngine | A::New | A::Open | A::ClearRecent | A::Save | A::SaveAs | A::Examples | A::Settings | A::Quit | A::Undo | A::Redo | A::Flip | A::Tidy | A::DeleteSelection | A::Fit | A::ResetView | A::TogglePerf | A::Help | A::TeacherView | A::CrashLog | A::About | A::StudentGuide | A::TeacherGuide | A::DocumentProperties | A::SelectAll | A::ZoomIn | A::ZoomOut | A::ToggleFollow | A::ToggleRun | A::Step | A::RunToEnd | A::Rewind | A::Build | A::StepsPerStep | A::SeedAndDt | A::ParameterSweep | A::ExperimentLog | A::EngineInfo | A::RecentMessages | A::EditComponentSource | A::ShowGeneratedJulia | A::OpenEngineFolder | A::ReloadComponents | A::ResearchGuide | A::ComponentDocs | A::ResetDockWidth | A::ToggleLabTools | A::OpenRecent(_) | A::StartLesson(_) | A::AddInstrument(_) => vec![a.clone()],
            A::SaveExperiment | A::NetworkActions | A::RestoreDraft => vec![a.clone()],
            A::Export(_) => [E::SpikesCsv, E::TracesCsv, E::RunResult, E::RunInput, E::SweepSpec, E::SweepCsv].map(A::Export).to_vec(),
            A::TogglePanel(_) => Panel::ALL.map(A::TogglePanel).to_vec(),
            A::SetSpeed(_) => SpeedPreset::ALL.map(A::SetSpeed).to_vec(),
            A::OpenLearnPage(_) => [LearnPage::Course, LearnPage::Glossary, LearnPage::Notes, LearnPage::BookMap, LearnPage::Profile].map(A::OpenLearnPage).to_vec(),
        }
    }

    fn all_actions() -> Vec<MenuAction> {
        let one_each = [
            A::Play, A::UsePracticeEngine, A::New, A::Open, A::OpenRecent(String::new()), A::ClearRecent, A::Save, A::SaveAs, A::SaveExperiment, A::NetworkActions, A::Examples, A::Settings, A::Quit, A::Undo, A::Redo, A::Flip, A::Tidy,
            A::DeleteSelection, A::Fit, A::ResetView, A::TogglePerf, A::StartLesson(0), A::Help, A::TeacherView, A::CrashLog, A::About, A::StudentGuide, A::TeacherGuide,
            A::Export(ExportKind::SpikesCsv), A::DocumentProperties, A::SelectAll, A::ToggleLabTools, A::ZoomIn, A::ZoomOut, A::TogglePanel(Panel::Plots), A::ToggleFollow,
            A::ToggleRun, A::Step, A::RunToEnd, A::Rewind, A::Build, A::SetSpeed(SpeedPreset::One), A::StepsPerStep, A::SeedAndDt, A::AddInstrument("trace"),
            A::ParameterSweep, A::ExperimentLog, A::EditComponentSource, A::ShowGeneratedJulia, A::OpenEngineFolder, A::ReloadComponents, A::OpenLearnPage(LearnPage::Notes),
            A::ResearchGuide, A::ComponentDocs, A::ResetDockWidth, A::EngineInfo, A::RecentMessages,
        ];
        let mut v: Vec<MenuAction> = one_each.iter().flat_map(sample).collect();
        v.dedup();
        v
    }

    fn variant_name(a: &MenuAction) -> String {
        let d = format!("{a:?}");
        d.split('(').next().unwrap_or("").to_string()
    }

    #[test]
    fn every_menu_action_listed_once() {
        for a in all_actions() {
            let name = variant_name(&a);
            let n = match dynamic_of(&name) {
                Some(d) => MENU.iter().filter(|s| s.item == Item::Dynamic(d)).count(),
                None => MENU.iter().filter(|s| s.item == Item::Action(a.clone())).count(),
            };
            assert_eq!(n, 1, "{a:?} is listed {n} times in the menu table");
        }
    }

    #[test]
    fn menu_shortcut_text_matches_table() {
        for s in MENU {
            let Some(c) = s.cmd else { continue };
            let text = shortcut_text(Some(c)).unwrap_or_else(|| panic!("{} has no binding for {c:?}", s.label));
            assert!(SHORTCUTS.iter().any(|b| b.2 == c && binding_label(b.0, b.1) == text), "{}: {text}", s.label);
        }
        // the shortcuts the design names
        let of = |label: &str| MENU.iter().find(|s| s.label == label).and_then(|s| shortcut_text(s.cmd));
        assert_eq!(of("Save network as\u{2026}").as_deref(), Some("Ctrl+Shift+S"));
        assert_eq!(of("Open example\u{2026}").as_deref(), Some("Ctrl+Shift+O"));
        assert_eq!(of("Spikes as CSV\u{2026}").as_deref(), Some("Ctrl+E"));
        assert_eq!(of("Settings\u{2026}").as_deref(), Some("Ctrl+,"));
        assert_eq!(of("Lab tools").as_deref(), Some("Ctrl+3"));
        assert_eq!(of("Run protocol").as_deref(), Some("Ctrl+F5"));
    }

    #[test]
    fn developer_tools_live_in_the_advanced_submenu() {
        for a in [A::EditComponentSource, A::ShowGeneratedJulia, A::OpenEngineFolder, A::ReloadComponents, A::TogglePerf] {
            let s = MENU.iter().find(|s| s.item == Item::Action(a.clone())).expect("listed");
            assert!(s.menu == Menu::Tools && s.sub == ADVANCED, "{a:?} is in {:?} / {:?}", s.menu, s.sub);
        }
        for s in MENU {
            for bad in ["bionet-cli", "Book map", "practice engine", "Stand-alone", "Research"] {
                assert!(!s.label.contains(bad) && !s.sub.contains(bad), "{:?} / {:?} contains {bad:?}", s.sub, s.label);
            }
        }
        for label in ["Parameter sweep", "Seed and time step", "Document properties"] {
            assert!(MENU.iter().any(|s| s.label == label), "{label}: no \u{2026}, it opens a tab, not a dialog");
        }
    }

    #[test]
    fn learner_menus_are_short() {
        let learner: Vec<&MenuSpec> = MENU.iter().filter(|s| LEARNER_MENUS.contains(&s.menu) && learner_row(&s.item)).collect();
        assert!((18..=24).contains(&learner.len()), "{} learner entries", learner.len());
        assert!(learner.iter().all(|s| s.sub.is_empty()), "no submenus for learners");
        for a in [A::New, A::Undo, A::ToggleLabTools, A::Help] {
            assert!(learner.iter().any(|s| s.item == Item::Action(a.clone())), "{a:?}");
        }
    }

    #[test]
    fn learn_menu_uses_the_course_words() {
        assert!(MENU.iter().any(|s| s.menu == Menu::Learn && s.sub == "Extra labs"), "Learn > Extra labs");
        assert!(MENU.iter().any(|s| s.menu == Menu::Learn && s.label == "Progress"), "Learn > Progress");
        for s in MENU {
            for bad in ["Quick tours", "Textbook map", "Tour "] {
                assert!(!s.label.contains(bad) && !s.sub.contains(bad), "{:?} / {:?} contains {bad:?}", s.sub, s.label);
            }
        }
    }

    #[cfg(feature = "mock")]
    #[test]
    fn disabled_rows_explain_why() {
        let mut h = crate::headless::Headless::silent();
        h.app.workspace = crate::workspace::Workspace::Research;
        h.frames(4);
        assert_eq!(h.app.status, crate::engine::EngineStatus::Handshaking);
        let run = MENU.iter().find(|s| s.item == Item::Action(A::ToggleRun)).expect("Run / Pause");
        assert_eq!(disabled_reason(&h.app, run), Some(ENGINE_STARTING_TIP));
        let undo = MENU.iter().find(|s| s.item == Item::Action(A::Undo)).expect("Undo");
        assert_eq!(disabled_reason(&h.app, undo), None, "nothing to undo is not an engine reason");
        let (_, r) = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == "Simulation" && r.min.y < crate::theme::TOPBAR_MENU_H).expect("Simulation menu");
        h.click(r.center());
        h.frames(2);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        assert_eq!(texts.iter().filter(|t| *t == ENGINE_STARTING_TIP).count(), 1, "one note at the top: {texts:?}");
    }

    /// The menu the user opens shows the same shortcut text as the table.
    #[cfg(feature = "mock")]
    #[test]
    fn open_file_menu_shows_shortcuts() {
        let mut h = crate::headless::Headless::new();
        h.frames(4);
        let file = crate::shot::visible_texts(&h.last_shapes, h.screen).into_iter().find(|(t, r)| t == "File" && r.min.y < crate::theme::TOPBAR_MENU_H).expect("File menu");
        h.click(file.1.center());
        h.frames(2);
        let texts = crate::shot::collect_texts(&h.last_shapes);
        for want in ["New", "Ctrl+N", "Save network as\u{2026}", "Ctrl+Shift+S", "Open example\u{2026}", "Ctrl+Shift+O", QUIT_LABEL, "Ctrl+Q"] {
            assert!(texts.iter().any(|t| t == want), "{want:?} not in the open File menu: {texts:?}");
        }
    }
}
