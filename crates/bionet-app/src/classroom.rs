//! The Teacher view for the Path (Teacher 02 §6, 03 "what a classroom teacher would lose"): progress per student
//! per stage, lesson and challenge (done / solved, no stars), the path CSV and the hand-in reader.
use crate::app::BioNetApp;
use crate::game::profile::GameProfile;
use crate::game::teacher::csv_field;
use crate::handin::HandIn;
use crate::theme;
use crate::tutorial::data::{path_full_id, PathKind, PathManifest};
use crate::widgets::{self, Kind};
use egui::{RichText, Ui};
use std::collections::BTreeSet;

/// Path entries (short ids) a student finished: from their game record and their lesson progress (local file,
/// the running app's own progress, or an imported student file).
pub fn student_done(app: &BioNetApp, p: &GameProfile, imported: bool) -> BTreeSet<String> {
    let progress: serde_json::Value = if imported {
        app.game.imports.iter().find(|e| e.profile.id == p.id).map(|e| e.progress.clone())
    } else if p.id == app.game.core.profile.id {
        serde_json::to_value(&app.progress).ok()
    } else {
        app.game.store.as_ref().and_then(|s| std::fs::read_to_string(s.progress_path(&p.id)).ok()).and_then(|t| serde_json::from_str(&t).ok())
    }
    .unwrap_or_default();
    done_in(&app.tutorial.data.path, p, &progress)
}

/// `student_done` for one record (testable core).
pub fn done_in(path: &PathManifest, p: &GameProfile, progress: &serde_json::Value) -> BTreeSet<String> {
    path.entries()
        .filter(|(_, e)| {
            let full = path_full_id(&e.id);
            p.level_done(&full) || progress.pointer(&format!("/lessons/{full}/completed")).and_then(|v| v.as_bool()).unwrap_or(false)
        })
        .map(|(_, e)| e.id.clone())
        .collect()
}

/// (done, total) required lessons of a stage, and (solved, total) of its challenges.
fn stage_cells(path: &PathManifest, stage: usize, done: &BTreeSet<String>) -> ((usize, usize), (usize, usize)) {
    let s = &path.stages[stage];
    let done = |id: &str| done.contains(id);
    (s.walk_counts(done), s.challenge_counts(done))
}

/// The class CSV of the Path: one row per student and path entry (`bionet.path.*` ids), done or not.
pub fn path_csv(path: &PathManifest, students: &[(GameProfile, BTreeSet<String>)]) -> String {
    let mut out = String::from("class_code,profile_id,nickname,stage,lesson_id,title,kind,done\n");
    for (p, done) in students {
        for (stage, e) in path.entries() {
            let kind = match e.kind {
                PathKind::Lesson => "lesson",
                PathKind::Challenge => "challenge",
                PathKind::Project => "project",
            };
            let row = [csv_field(&p.class_code), csv_field(&p.id), csv_field(&p.nickname), stage.map(|s| s.number.to_string()).unwrap_or_default(), csv_field(&path_full_id(&e.id)), csv_field(&e.title), kind.to_string(), done.contains(&e.id).to_string()];
            out.push_str(&row.join(","));
            out.push('\n');
        }
    }
    out
}

/// The Class tab: one row per student, a cell per stage ("4 of 6 · challenges 1/3"), challenges solved, the project, last
/// active. A click on a name shows that student's lessons and challenges.
pub fn class_tab(ui: &mut Ui, app: &BioNetApp, ps: &[(GameProfile, bool)], row: &mut Option<String>) {
    let t = theme::tokens(ui.ctx());
    let path = &app.tutorial.data.path;
    let done: Vec<BTreeSet<String>> = ps.iter().map(|(p, imp)| student_done(app, p, *imp)).collect();
    egui::Grid::new("path_class_table").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
        ui.label(theme::b("Student"));
        for s in &path.stages {
            ui.label(theme::b(format!("{} {}", s.number, s.title))).on_hover_text("Path steps done (lessons and the stage's first challenge, as on the student's Home), then all challenges solved");
        }
        ui.label(theme::b("Open project"));
        ui.label(theme::b("Last active"));
        ui.end_row();
        for ((p, imported), d) in ps.iter().zip(&done) {
            let name = match (*imported, crate::game::ui::teacher::is_teacher_own(p, *imported)) {
                (true, _) => format!("{} (imported)", p.nickname),
                (false, true) => format!("{} (no name yet)", p.nickname),
                (false, false) => p.nickname.clone(),
            };
            if ui.selectable_label(row.as_deref() == Some(p.id.as_str()), name).clicked() {
                *row = Some(p.id.clone());
            }
            for k in 0..path.stages.len() {
                let ((ld, lt), (cd, ct)) = stage_cells(path, k, d);
                let col = if ld == lt && lt > 0 { t.success } else if ld > 0 { t.text } else { t.text_faint };
                ui.label(RichText::new(format!("{ld} of {lt}  \u{b7}  challenges {cd}/{ct}")).color(col));
            }
            let project = path.project.as_ref().is_some_and(|e| d.contains(&e.id));
            ui.label(if project { RichText::new("done").color(t.success) } else { RichText::new("not yet").color(t.text_faint) });
            ui.label(p.last_active_day().map(crate::game::review::iso_date).unwrap_or_default());
            ui.end_row();
        }
    });
    if ps.is_empty() {
        ui.label(theme::muted(crate::game::copy::NO_STUDENTS, &t));
    }
    let Some(k) = row.as_ref().and_then(|id| ps.iter().position(|(p, _)| p.id == *id)) else { return };
    ui.separator();
    ui.label(theme::b(format!("{}: lessons and challenges", ps[k].0.nickname)));
    for s in &path.stages {
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(egui::vec2(200.0, 18.0), egui::Label::new(format!("Stage {} \u{b7} {}", s.number, s.title)));
            for e in &s.lessons {
                let ok = done[k].contains(&e.id);
                let text = chip_label(e, ok);
                let col = if ok { t.success } else { t.text_faint };
                widgets::chip(ui, None, &text, col, if ok { t.success_soft } else { t.bg_sunken }).on_hover_text(&e.title);
            }
        });
    }
}

/// A student's chip for one path entry: "1.2 done", "Metronome done", "Doorbell".
fn chip_label(e: &crate::tutorial::data::PathEntry, ok: bool) -> String {
    match (e.kind, e.number()) {
        (PathKind::Lesson, Some(n)) if ok => format!("{n} done"),
        (PathKind::Lesson, Some(n)) => n,
        _ if ok => format!("{} done", e.title),
        _ => e.title.clone(),
    }
}

/// The Hand-ins tab: the files the teacher opened, one shown in full.
pub fn handins_tab(ui: &mut Ui, app: &BioNetApp, open_files: &mut bool) -> Option<HandinAction> {
    let t = theme::tokens(ui.ctx());
    let mut act = None;
    ui.label(theme::muted("Students hand in a file for a challenge or the open project (Hand in my work). Collect the Hand-ins folder of each computer, then open the files here.", &t));
    if widgets::button(ui, Kind::Secondary, None, "Open hand-in files\u{2026}", true).clicked() {
        *open_files = true;
    }
    ui.add_space(theme::SP_M);
    let list = &app.home.handins;
    if list.is_empty() {
        ui.label(theme::muted("No hand-ins open yet.", &t));
        return act;
    }
    egui::Grid::new("handin_list").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
        for h in ["Student", "Work", "Date", "Checks", "Written"] {
            ui.label(theme::b(h));
        }
        ui.end_row();
        for (i, (_, h)) in list.iter().enumerate() {
            if ui.selectable_label(app.home.handin_shown == Some(i), &h.student.nickname).clicked() {
                act = Some(HandinAction::Show(i));
            }
            ui.label(&h.title);
            ui.label(&h.date);
            let (ok, n) = h.checks_passed();
            let by_app = if h.completed_by_app { " (completed by the app)" } else { "" };
            ui.label(if n == 0 { "none".to_string() } else { format!("{ok} of {n} passed{by_app}") });
            ui.label(format!("{} of {} answered", h.answers.iter().filter(|a| !a.text.trim().is_empty()).count(), h.answers.len()));
            ui.end_row();
        }
    });
    if let Some((_, h)) = app.home.handin_shown.and_then(|i| list.get(i)) {
        ui.separator();
        if let Some(a) = handin_detail(ui, &t, h) {
            act = Some(a);
        }
    }
    act
}

#[derive(Clone, Debug, PartialEq)]
pub enum HandinAction {
    Show(usize),
    OpenNetwork(usize),
}

fn handin_detail(ui: &mut Ui, t: &theme::Tokens, h: &HandIn) -> Option<HandinAction> {
    let mut act = None;
    ui.horizontal(|ui| {
        ui.label(theme::b(format!("{}: {}", h.student.nickname, h.title)).size(16.0));
        if !h.student.class_code.is_empty() {
            widgets::tag_chip(ui, &h.student.class_code);
        }
        ui.label(theme::muted(format!("{} \u{b7} {}", h.date, if h.finished { "finished" } else { "not finished" }), t));
        if widgets::button_small(ui, Kind::Secondary, None, "Open the network", true).on_hover_text("Opens the student's circuit on the bench").clicked() {
            act = Some(HandinAction::OpenNetwork(usize::MAX));
        }
    });
    for a in &h.answers {
        ui.add_space(theme::SP_S);
        ui.label(theme::b(&a.prompt));
        if !a.choice.is_empty() {
            ui.label(format!("Picked: {}", a.choice));
        }
        ui.label(if a.text.trim().is_empty() { RichText::new("(no answer)").color(t.text_faint) } else { RichText::new(&a.text) });
    }
    if !h.checks.is_empty() {
        ui.add_space(theme::SP_S);
        ui.label(theme::b("Checks"));
        for c in &h.checks {
            ui.horizontal(|ui| {
                ui.label(if c.passed { RichText::new("passed").color(t.success) } else { RichText::new("not yet").color(t.warning) });
                ui.label(&c.text);
            });
        }
    }
    if h.completed_by_app {
        ui.label(RichText::new("Completed by the app: the student pressed Complete the circuit, so the app built this circuit.").color(t.warning));
    }
    if h.hints_used > 0 || h.answers_shown > 0 {
        ui.label(theme::muted(format!("Hints used: {}; answers shown: {}", h.hints_used, h.answers_shown), t));
    }
    act
}

impl BioNetApp {
    /// Read hand-in files into the Teacher view (newest first) and show the first.
    pub fn open_handins(&mut self, files: &[std::path::PathBuf]) {
        let (mut ok, bad) = crate::handin::read_all(files);
        ok.sort_by(|a, b| b.1.date.cmp(&a.1.date).then_with(|| a.1.student.nickname.cmp(&b.1.student.nickname)));
        let n = ok.len();
        for (p, h) in ok {
            match self.home.handins.iter_mut().find(|(q, _)| *q == p) {
                Some(slot) => slot.1 = h,
                None => self.home.handins.push((p, h)),
            }
        }
        self.home.handin_shown = (!self.home.handins.is_empty()).then_some(0);
        let mut msg = if n == 1 { "Opened 1 hand-in.".to_string() } else { format!("Opened {n} hand-ins.") };
        if !bad.is_empty() {
            msg.push_str(&format!(" Not hand-ins: {}.", bad.join("; ")));
        }
        self.toast(msg);
    }

    pub fn apply_handin_action(&mut self, a: HandinAction) {
        match a {
            HandinAction::Show(i) => self.home.handin_shown = Some(i),
            HandinAction::OpenNetwork(_) => {
                let Some(h) = self.home.handin_shown.and_then(|i| self.home.handins.get(i)).map(|(_, h)| h.clone()) else { return };
                match self.open_handin_network(&h) {
                    Ok(()) => self.game.open(crate::game::GameScreen::Closed),
                    Err(e) => self.toast(format!("Could not open the network: {e}")),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> PathManifest {
        serde_json::from_str(
            r#"{"stages":[{"id":"s1","number":1,"title":"Spark","lessons":[
                {"id":"p1_1_a","dir":"d","title":"A"},{"id":"p1_2_b","dir":"d","title":"B"},
                {"id":"c1_x","dir":"d","title":"X","kind":"challenge"}]}],
             "project":{"id":"project_open","dir":"d","title":"P","kind":"project"}}"#,
        )
        .unwrap()
    }

    #[test]
    fn done_comes_from_progress_or_game_record_and_goes_to_the_csv() {
        let m = manifest();
        let mut p = GameProfile { id: "p1".into(), nickname: "Ada".into(), class_code: "bio7".into(), ..Default::default() };
        p.sync_from_progress(["bionet.path.c1_x"], 0);
        let progress = serde_json::json!({"lessons": {"bionet.path.p1_1_a": {"completed": true}, "bionet.path.p1_2_b": {"completed": false}}});
        let done = done_in(&m, &p, &progress);
        assert_eq!(done.iter().map(String::as_str).collect::<Vec<_>>(), vec!["c1_x", "p1_1_a"]);
        assert_eq!(stage_cells(&m, 0, &done), ((2, 3), (1, 1)), "counted like Home: lessons and the stage's challenge");
        let csv = path_csv(&m, &[(p, done)]);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 5, "header + 4 entries");
        assert!(lines.contains(&"bio7,p1,Ada,1,bionet.path.p1_1_a,A,lesson,true"));
        assert!(lines.contains(&"bio7,p1,Ada,1,bionet.path.c1_x,X,challenge,true"));
        assert!(lines.contains(&"bio7,p1,Ada,,bionet.path.project_open,P,project,false"));
    }

    #[test]
    fn student_chips_name_the_challenges() {
        let m = manifest();
        let e = |id: &str| m.entry(id).unwrap().1.clone();
        assert_eq!(chip_label(&e("p1_1_a"), true), "1.1 done");
        assert_eq!(chip_label(&e("c1_x"), true), "X done");
        assert_eq!(chip_label(&e("c1_x"), false), "X");
    }
}
