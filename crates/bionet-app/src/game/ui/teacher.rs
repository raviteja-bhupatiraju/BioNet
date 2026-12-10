//! Teacher view (plan section 12.4): PIN, class table, misconceptions, export/import, class settings.
//! Exports go to a folder the teacher picks and imports come from files picked in the same in-app folder browser
//! (no typed paths, usability P2-13).
use super::Action;
use crate::app::BioNetApp;
use crate::game::copy;
use crate::game::profile::{GameFeatures, GameProfile, TeacherSettings};
use crate::game::teacher as tx;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::Ui;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The class setting that points students at one stage of the Path (replaces "Highlight world").
pub const HIGHLIGHT_STAGE: &str = "Highlight stage";

/// Nickname of the profile created by "Skip" on the welcome card (and of the in-memory default profile).
pub const TEACHER_OWN_NICK: &str = "Me";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TeacherTab {
    #[default]
    Class,
    Misconceptions,
    HandIns,
    Export,
    Settings,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeacherUi {
    pub unlocked: bool,
    pub pin: String,
    pub wrong: bool,
    pub tab: TeacherTab,
    pub class_filter: String,
    pub row: Option<String>,
    /// The in-app folder browser of the Export / import tab, when open.
    pub picker: Option<FolderPicker>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PickMode {
    /// Choose the folder exports are written to.
    #[default]
    ExportFolder,
    /// Choose student files (`.json`) to import.
    ImportFiles,
    /// Choose hand-in files (`.handin.json`) to read.
    HandIns,
}

/// One entry of the folder browser.
#[derive(Clone, Debug, PartialEq)]
pub struct PickEntry {
    pub path: PathBuf,
    pub is_dir: bool,
}

/// A small in-app folder browser (like the File menu's Open window): sub-folders to walk into, `.json` files to
/// tick in import mode. The listing is read when the folder changes, not every frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FolderPicker {
    pub mode: PickMode,
    pub dir: PathBuf,
    pub entries: Vec<PickEntry>,
    pub selected: BTreeSet<PathBuf>,
}

impl FolderPicker {
    pub fn new(mode: PickMode, dir: PathBuf) -> FolderPicker {
        let mut p = FolderPicker { mode, dir, ..Default::default() };
        p.go(p.dir.clone());
        p
    }

    /// Show `dir`: sub-folders first, then (import mode) `.json` files, each sorted by name.
    pub fn go(&mut self, dir: PathBuf) {
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.filter_map(|e| e.ok()) {
                let path = e.path();
                let hidden = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
                if hidden {
                    continue;
                }
                if path.is_dir() {
                    dirs.push(PickEntry { path, is_dir: true });
                } else if self.mode != PickMode::ExportFolder && path.extension().is_some_and(|x| x == "json") {
                    files.push(PickEntry { path, is_dir: false });
                }
            }
        }
        dirs.sort_by(|a, b| a.path.cmp(&b.path));
        files.sort_by(|a, b| a.path.cmp(&b.path));
        dirs.extend(files);
        self.entries = dirs;
        self.dir = dir;
        self.selected.clear();
    }

    pub fn files(&self) -> Vec<PathBuf> {
        self.entries.iter().filter(|e| !e.is_dir).map(|e| e.path.clone()).collect()
    }
}

fn file_label(p: &Path) -> String {
    p.file_name().map_or_else(|| p.display().to_string(), |n| n.to_string_lossy().into_owned())
}

#[derive(Clone, Debug, PartialEq)]
pub enum TeacherAction {
    SetPin(String),
    Settings(TeacherSettings),
    ExportClassCsv(String),
    ExportSummaryCsv(String),
    ExportClassJson(String),
    /// Folder the exports are written to.
    SetExportDir(PathBuf),
    /// Student files picked in the folder browser.
    Import(Vec<PathBuf>),
    RemoveImported,
    /// The class CSV of the Path (`bionet.path.*` ids, done / solved).
    ExportPathCsv(String),
    OpenHandIns(Vec<PathBuf>),
    HandIn(crate::classroom::HandinAction),
}

/// The teacher's own local profile (the "Me" profile of "Skip"): not a student, so never a class row or export.
pub fn is_teacher_own(p: &GameProfile, imported: bool) -> bool {
    !imported && p.nickname == TEACHER_OWN_NICK && p.class_code.is_empty()
}

/// Student profiles of the class (local and imported), without the teacher's own profile.
fn profiles(app: &BioNetApp, class: &str) -> Vec<(GameProfile, bool)> {
    // an unnamed profile with path progress is a student who never added a name (Teacher R10)
    let own = |p: &GameProfile, imp: bool| is_teacher_own(p, imp) && crate::classroom::student_done(app, p, imp).is_empty();
    super::profile::class_profiles(app).into_iter().filter(|(p, imp)| !own(p, *imp) && (class.is_empty() || p.class_code == class)).collect()
}

/// (finished, total) campaign lesson nodes (levels, bosses and labs, as the `levels_done` badge counts them):
/// both numbers count the same nodes, so the table never shows more done than exist (usability P1-6).
pub fn levels_of(g: &crate::game::Game, p: &GameProfile) -> (u32, u32) {
    let nodes: Vec<&str> = g.campaign.worlds.iter().flat_map(|w| w.nodes.iter()).filter(|n| n.kind.is_lesson()).map(|n| n.id.as_str()).collect();
    (nodes.iter().filter(|id| p.level_done(id)).count() as u32, nodes.len() as u32)
}

/// Where exports go: the folder picked in this session, else the documents folder.
pub fn export_dir(app: &BioNetApp) -> PathBuf {
    app.game.export_dir.clone().or_else(|| app.paths.docs.clone()).unwrap_or_else(|| PathBuf::from("."))
}

fn picker_ui(ui: &mut Ui, picker: &mut FolderPicker, acts: &mut Vec<Action>) -> bool {
    let t = theme::tokens(ui.ctx());
    let mut close = false;
    let mut go: Option<PathBuf> = None;
    widgets::card(ui, |ui| {
        ui.label(theme::b(if picker.mode == PickMode::ExportFolder { copy::PICK_FOLDER_TITLE } else { copy::PICK_FILES_TITLE }).size(15.0));
        ui.label(theme::muted(picker.dir.display().to_string(), &t).size(12.0));
        let parent = picker.dir.parent().map(Path::to_path_buf);
        if widgets::button_small(ui, Kind::Ghost, None, copy::UP_FOLDER, parent.is_some()).clicked() {
            go = parent;
        }
        egui::ScrollArea::vertical().id_salt("teacher_picker").max_height(220.0).show(ui, |ui| {
            for e in &picker.entries {
                if e.is_dir {
                    if ui.selectable_label(false, format!("{}/", file_label(&e.path))).clicked() {
                        go = Some(e.path.clone());
                    }
                } else {
                    let mut on = picker.selected.contains(&e.path);
                    if ui.checkbox(&mut on, file_label(&e.path)).changed() {
                        if on {
                            picker.selected.insert(e.path.clone());
                        } else {
                            picker.selected.remove(&e.path);
                        }
                    }
                }
            }
            if picker.mode != PickMode::ExportFolder && picker.files().is_empty() {
                ui.label(theme::muted(copy::NO_STUDENT_FILES, &t));
            }
        });
        ui.horizontal_wrapped(|ui| {
            match picker.mode {
                PickMode::ExportFolder => {
                    if widgets::button(ui, Kind::Primary, None, copy::USE_THIS_FOLDER, true).clicked() {
                        acts.push(Action::Teacher(TeacherAction::SetExportDir(picker.dir.clone())));
                        close = true;
                    }
                }
                PickMode::HandIns => {
                    if widgets::button(ui, Kind::Primary, None, "Open selected", !picker.selected.is_empty()).clicked() {
                        acts.push(Action::Teacher(TeacherAction::OpenHandIns(picker.selected.iter().cloned().collect())));
                        close = true;
                    }
                    let all = picker.files();
                    if widgets::button(ui, Kind::Secondary, None, "Open the whole folder", !all.is_empty()).clicked() {
                        acts.push(Action::Teacher(TeacherAction::OpenHandIns(all)));
                        close = true;
                    }
                }
                PickMode::ImportFiles => {
                    if widgets::button(ui, Kind::Primary, None, copy::IMPORT_SELECTED, !picker.selected.is_empty()).clicked() {
                        acts.push(Action::Teacher(TeacherAction::Import(picker.selected.iter().cloned().collect())));
                        close = true;
                    }
                    let all = picker.files();
                    if widgets::button(ui, Kind::Secondary, None, copy::IMPORT_WHOLE_FOLDER, !all.is_empty()).clicked() {
                        acts.push(Action::Teacher(TeacherAction::Import(all)));
                        close = true;
                    }
                }
            }
            if widgets::button(ui, Kind::Ghost, None, copy::CANCEL, true).clicked() {
                close = true;
            }
        });
    });
    if let Some(d) = go {
        picker.go(d);
    }
    close
}

pub fn teacher_screen(ui: &mut Ui, app: &BioNetApp, tu: &mut TeacherUi, acts: &mut Vec<Action>) {
    let t = theme::tokens(ui.ctx());
    let g = &app.game.core;
    ui.horizontal(|ui| {
        ui.label(theme::b(copy::TEACHER_VIEW).size(18.0));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, Kind::Ghost, Some(crate::icons::Icon::Close), copy::CLOSE, true).clicked() {
                acts.push(Action::Close);
            }
        });
    });
    ui.separator();
    if !tu.unlocked {
        let has = app.game.index.teacher.has_pin();
        ui.label(if has { copy::PIN_ENTER } else { copy::PIN_SET });
        ui.add(egui::TextEdit::singleline(&mut tu.pin).password(true).char_limit(8).desired_width(120.0));
        ui.label(theme::muted(copy::PIN_NOTE, &t).size(12.0));
        if tu.wrong {
            widgets::callout(ui, widgets::Status::Warning, copy::PIN_WRONG);
        }
        if widgets::button(ui, Kind::Primary, None, copy::UNLOCK, true).clicked() {
            if has {
                tu.wrong = !app.game.index.teacher.verify(&tu.pin);
                tu.unlocked = !tu.wrong;
            } else if crate::game::profile::pin_valid(&tu.pin) {
                acts.push(Action::Teacher(TeacherAction::SetPin(tu.pin.clone())));
                tu.unlocked = true;
            } else {
                tu.wrong = true;
            }
            tu.pin.clear();
        }
        return;
    }
    widgets::segmented(ui, &mut tu.tab, &[(TeacherTab::Class, copy::CLASS_TAB), (TeacherTab::Misconceptions, copy::MISCONCEPTIONS_TAB), (TeacherTab::HandIns, "Hand-ins"), (TeacherTab::Export, copy::EXPORT_TAB), (TeacherTab::Settings, copy::SETTINGS_TAB)]);
    ui.horizontal(|ui| {
        ui.label(copy::CLASS_FILTER);
        ui.add(egui::TextEdit::singleline(&mut tu.class_filter).char_limit(12).desired_width(100.0));
    });
    let class = crate::game::profile::clean_class_code(&tu.class_filter);
    let ps = profiles(app, &class);
    egui::ScrollArea::both().id_salt("teacher").show(ui, |ui| match tu.tab {
        TeacherTab::Class => crate::classroom::class_tab(ui, app, &ps, &mut tu.row),
        TeacherTab::HandIns => {
            let mut open = false;
            if let Some(a) = crate::classroom::handins_tab(ui, app, &mut open) {
                acts.push(Action::Teacher(TeacherAction::HandIn(a)));
            }
            if open {
                tu.picker = Some(FolderPicker::new(PickMode::HandIns, crate::handin::default_dir(app.paths.docs.as_deref())));
            }
            if let Some(picker) = tu.picker.as_mut().filter(|p| p.mode == PickMode::HandIns) {
                if picker_ui(ui, picker, acts) {
                    tu.picker = None;
                }
            }
        }
        TeacherTab::Misconceptions => {
            let refs: Vec<&GameProfile> = ps.iter().map(|(p, _)| p).collect();
            let counts = tx::misconception_counts(&refs);
            if counts.is_empty() {
                ui.label(copy::MISC_EMPTY);
            }
            for (lesson, n) in counts {
                widgets::card(ui, |ui| {
                    let title = g.campaign.node(&lesson).map(|(_, x)| x.title.clone()).or_else(|| g.lessons.get(&lesson).map(|l| l.title.clone())).unwrap_or_else(|| lesson.clone());
                    ui.label(theme::b(title));
                    ui.label(copy::plural(n, copy::MISC_ROW_ONE, copy::MISC_ROW));
                    if let Some(l) = g.lessons.get(&lesson) {
                        ui.label(egui::RichText::new(&l.misconception.statement).italics());
                        ui.label(theme::muted(&l.misconception.correct_view, &t));
                        if let Some(p) = l.book.as_ref().and_then(|b| b.pages.first()) {
                            if ui.link(copy::fill(copy::REFERENCE_P, &[("a", &p.to_string())])).clicked() {
                                acts.push(Action::Reference { lesson: lesson.clone(), page: Some(*p) });
                            }
                        }
                    }
                });
            }
        }
        TeacherTab::Export => {
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, Kind::Secondary, None, "Export path progress CSV", true).on_hover_text("One row per student and path lesson or challenge: done or not").clicked() {
                    acts.push(Action::Teacher(TeacherAction::ExportPathCsv(class.clone())));
                }
                if widgets::button(ui, Kind::Secondary, None, copy::EXPORT_CLASS_CSV, true).clicked() {
                    acts.push(Action::Teacher(TeacherAction::ExportClassCsv(class.clone())));
                }
                if widgets::button(ui, Kind::Secondary, None, copy::EXPORT_SUMMARY_CSV, true).clicked() {
                    acts.push(Action::Teacher(TeacherAction::ExportSummaryCsv(class.clone())));
                }
                if widgets::button(ui, Kind::Secondary, None, copy::EXPORT_CLASS_JSON, true).clicked() {
                    acts.push(Action::Teacher(TeacherAction::ExportClassJson(class.clone())));
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(copy::EXPORT_FOLDER);
                ui.label(theme::muted(export_dir(app).display().to_string(), &t));
                if widgets::button_small(ui, Kind::Ghost, None, copy::CHANGE_FOLDER, true).clicked() {
                    tu.picker = Some(FolderPicker::new(PickMode::ExportFolder, export_dir(app)));
                }
            });
            ui.add_space(theme::SP_M);
            if widgets::button(ui, Kind::Secondary, None, copy::CHOOSE_FILES, true).clicked() {
                tu.picker = Some(FolderPicker::new(PickMode::ImportFiles, export_dir(app)));
            }
            if let Some(picker) = tu.picker.as_mut().filter(|p| p.mode != PickMode::HandIns) {
                if picker_ui(ui, picker, acts) {
                    tu.picker = None;
                }
            }
            if !app.game.imports.is_empty() && widgets::button(ui, Kind::Danger, None, copy::REMOVE_IMPORTED, true).clicked() {
                acts.push(Action::Teacher(TeacherAction::RemoveImported));
            }
        }
        TeacherTab::Settings => {
            let mut s = app.game.index.teacher.settings.clone();
            let mut changed = false;
            ui.label(copy::GAME_FEATURES);
            changed |= widgets::segmented(ui, &mut s.game_features, &[(GameFeatures::On, copy::GF_ON), (GameFeatures::Off, copy::GF_OFF), (GameFeatures::StudentChoice, copy::GF_CHOICE)]);
            changed |= ui.checkbox(&mut s.board_enabled, copy::BOARD_SETTING).changed();
            changed |= ui.checkbox(&mut s.show_streaks, copy::STREAKS_SETTING).changed();
            changed |= ui.checkbox(&mut s.timed_modes, copy::TIME_TRIALS_SETTING).changed();
            ui.horizontal(|ui| {
                ui.label(HIGHLIGHT_STAGE).on_hover_text("Students see this stage marked \u{201c}Today in class\u{201d} on Home.");
                let cur = s.highlight_stage.clone().unwrap_or_default();
                let stages = &app.tutorial.data.path.stages;
                let shown = stages.iter().find(|st| st.id == cur).map_or_else(|| copy::NONE.to_string(), |st| format!("Stage {} \u{b7} {}", st.number, st.title));
                egui::ComboBox::from_id_salt("hl_stage").selected_text(shown).show_ui(ui, |ui| {
                    if ui.selectable_label(cur.is_empty(), copy::NONE).clicked() {
                        s.highlight_stage = None;
                        changed = true;
                    }
                    for st in stages {
                        if ui.selectable_label(cur == st.id, format!("Stage {} \u{b7} {}", st.number, st.title)).clicked() {
                            s.highlight_stage = Some(st.id.clone());
                            changed = true;
                        }
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label(copy::DAILY_SIZE);
                changed |= ui.add(egui::Slider::new(&mut s.review_daily, 3..=10)).changed();
            });
            if changed {
                acts.push(Action::Teacher(TeacherAction::Settings(s)));
            }
        }
    });
}

fn write_out(app: &mut BioNetApp, name: &str, text: &str) {
    let path = export_dir(app).join(name);
    let msg = match crate::storage::write_atomic(&path, text.as_bytes()) {
        Ok(()) => copy::fill(copy::CLASS_EXPORTED_TO, &[("path", &path.display().to_string())]),
        Err(e) => copy::fill(copy::EXPORT_FAILED, &[("e", &e.to_string())]),
    };
    app.toast(msg);
}

fn csv_info(app: &BioNetApp) -> impl Fn(&str) -> tx::LevelCsvInfo + '_ {
    move |id: &str| {
        let g = &app.game.core;
        let (world, title, kind) = match g.campaign.node(id) {
            Some((w, n)) => (w.id.clone(), n.title.clone(), n.kind.name().to_string()),
            None => (String::new(), g.lessons.get(id).map(|l| l.title.clone()).unwrap_or_default(), "lesson".into()),
        };
        let s = g.shapes.get(id);
        tx::LevelCsvInfo { world, title, kind, preds_total: s.map_or(0, |s| s.count(crate::game::StepKind::Prediction)) as u32, quiz_total: s.map_or(0, |s| s.quiz_len) as u32 }
    }
}

pub fn apply(app: &mut BioNetApp, a: TeacherAction) {
    let today = crate::game::review::today_utc();
    let date = crate::game::review::iso_date(today);
    match a {
        TeacherAction::SetPin(pin) => {
            app.game.index.teacher.set_pin(&pin, crate::game::profile::now_ns());
            app.game.save_index();
        }
        TeacherAction::Settings(s) => {
            app.game.index.teacher.settings = s.clone();
            app.game.core.set_teacher(s);
            app.game.save_index();
        }
        TeacherAction::ExportClassCsv(class) => {
            let ps = profiles(app, &class);
            let refs: Vec<&GameProfile> = ps.iter().map(|(p, _)| p).collect();
            let text = tx::class_csv(&refs, &csv_info(app));
            write_out(app, &format!("class-{date}.csv"), &text);
        }
        TeacherAction::ExportSummaryCsv(class) => {
            let g = &app.game.core;
            let rows: Vec<tx::ProfileSummary> = profiles(app, &class)
                .iter()
                .map(|(p, imported)| {
                    let xp = g.xp_of(p);
                    let mut s = tx::summarize(p, xp, g.rank_title(crate::game::score::rank_of(xp, &g.ranks)), g.boss_ids(), today, &g.catalog);
                    s.imported = *imported;
                    s.levels_done = levels_of(g, p).0;
                    s
                })
                .collect();
            let text = tx::summary_csv(&rows);
            write_out(app, &format!("class-summary-{date}.csv"), &text);
        }
        TeacherAction::ExportClassJson(class) => {
            let students: Vec<tx::StudentExport> = profiles(app, &class).iter().map(|(p, _)| tx::student_export(p, &serde_json::json!({}), false, today)).collect();
            let c = tx::class_export(&class, students, today);
            let text = serde_json::to_string_pretty(&c).unwrap_or_default();
            write_out(app, &format!("class-{date}.json"), &text);
        }
        TeacherAction::SetExportDir(dir) => app.game.export_dir = Some(dir),
        TeacherAction::Import(files) => {
            let mut n = 0;
            for f in files {
                if let Ok(Ok(list)) = std::fs::read_to_string(&f).map(|s| tx::parse_import(&s)) {
                    for e in list {
                        if tx::merge_import(&mut app.game.imports, e) {
                            n += 1;
                        }
                    }
                }
            }
            app.toast(copy::plural(n, copy::IMPORTED_ONE, copy::IMPORTED_N));
        }
        TeacherAction::RemoveImported => app.game.imports.clear(),
        TeacherAction::ExportPathCsv(class) => {
            let rows: Vec<(GameProfile, BTreeSet<String>)> = profiles(app, &class).into_iter().map(|(p, imp)| {
                let d = crate::classroom::student_done(app, &p, imp);
                (p, d)
            }).collect();
            let text = crate::classroom::path_csv(&app.tutorial.data.path, &rows);
            write_out(app, &format!("class-path-{date}.csv"), &text);
        }
        TeacherAction::OpenHandIns(files) => app.open_handins(&files),
        TeacherAction::HandIn(a) => app.apply_handin_action(a),
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::game::profile::LevelRecord;

    fn app() -> BioNetApp {
        let mut h = crate::headless::Headless::new();
        h.frames(2);
        h.app
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-teacher-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Usability P1-6: done and total count the same campaign nodes; off-campaign lessons never push done
    /// above total; the teacher's own "Me" profile is not a student.
    #[test]
    fn levels_of_counts_the_same_nodes() {
        let mut app = app();
        crate::game::fixture::use_fixture(&mut app, false);
        let g = &app.game.core;
        let mut p = GameProfile::new("p-000001", "Ada", 0);
        let ids: Vec<String> = g.campaign.worlds.iter().flat_map(|w| w.nodes.iter()).filter(|n| n.kind.is_lesson()).map(|n| n.id.clone()).collect();
        for id in ids.iter().chain(std::iter::once(&"bionet.lesson.not_in_campaign".to_string())) {
            p.levels.insert(id.clone(), LevelRecord { best_stars: 2, ..Default::default() });
        }
        assert_eq!(levels_of(g, &p), (ids.len() as u32, ids.len() as u32));
        assert!(is_teacher_own(&GameProfile::new("p-000000", TEACHER_OWN_NICK, 0), false));
        assert!(!is_teacher_own(&GameProfile::new("p-000000", TEACHER_OWN_NICK, 0), true), "an imported file is a student");
        assert!(!is_teacher_own(&p, false));
    }

    /// Teacher R10: a student who never added a name ("Me") but has done path lessons is in the Class tab; the
    /// teacher's own unnamed, empty profile is not.
    #[test]
    fn an_unnamed_student_with_progress_is_listed() {
        let mut app = app();
        app.game.core.profile.nickname = TEACHER_OWN_NICK.into();
        app.game.core.profile.class_code.clear();
        assert!(profiles(&app, "").iter().all(|(p, _)| p.id != app.game.core.profile.id), "an empty unnamed profile is the teacher's");
        let first = app.tutorial.data.path.entries().next().map(|(_, e)| crate::tutorial::data::path_full_id(&e.id)).unwrap();
        app.game.core.profile.sync_from_progress([first.as_str()], 0);
        assert!(profiles(&app, "").iter().any(|(p, _)| p.id == app.game.core.profile.id), "a student who never added a name");
    }

    /// Usability P2-13: class exports go to the picked folder and say "class file"; imports come from files
    /// picked in the folder browser (no typed path).
    #[test]
    fn export_to_picked_folder_and_import_picked_files() {
        let mut app = app();
        let dir = temp("export");
        apply(&mut app, TeacherAction::SetExportDir(dir.clone()));
        let mut ada = GameProfile::new("p-000001", "Ada", 0);
        ada.class_code = "7B".into();
        ada.levels.insert("bionet.lesson.00_basics".into(), LevelRecord { best_stars: 2, attempts: 1, ..Default::default() });
        app.game.peers.push(ada.clone());
        apply(&mut app, TeacherAction::ExportClassCsv(String::new()));
        let msg = app.toasts.back().map(|t| t.0.clone()).unwrap_or_default();
        assert!(msg.contains("class file") && !msg.contains("progress"), "{msg}");
        let names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert!(names.iter().any(|n| n.starts_with("class-") && n.ends_with(".csv")), "{names:?}");
        assert!(std::fs::read_to_string(dir.join(names.iter().find(|n| n.ends_with(".csv")).unwrap())).unwrap().contains("Ada"));

        let inbox = dir.join("inbox");
        std::fs::create_dir_all(&inbox).unwrap();
        let mut bo = GameProfile::new("p-000002", "Bo", 0);
        bo.class_code = "7B".into();
        let e = tx::student_export(&bo, &serde_json::json!({}), false, 20000);
        std::fs::write(inbox.join(tx::student_export_file_name("Bo", 20000)), serde_json::to_string(&e).unwrap()).unwrap();
        std::fs::write(inbox.join("notes.txt"), "not a student file").unwrap();
        let mut picker = FolderPicker::new(PickMode::ImportFiles, dir.clone());
        assert!(picker.entries.iter().any(|e| e.is_dir && e.path == inbox), "sub-folders are listed");
        picker.go(inbox.clone());
        assert_eq!(picker.files().len(), 1, "only .json files are offered");
        apply(&mut app, TeacherAction::Import(picker.files()));
        assert_eq!(app.game.imports.len(), 1);
        assert_eq!(app.toasts.back().map(|t| t.0.as_str()), Some(copy::IMPORTED_ONE));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Usability P2-13: Help > Teacher view opens the teacher view (PIN first).
    #[test]
    fn help_menu_opens_teacher_view() {
        let mut app = app();
        app.apply_menu(crate::filemenu::MenuAction::TeacherView);
        assert!(matches!(&app.game.screen, crate::game::GameScreen::Teacher(t) if !t.unlocked));
    }
}
