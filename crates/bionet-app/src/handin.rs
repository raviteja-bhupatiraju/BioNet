//! "Hand in my work" (Teacher 02 §5–6): a file a student gives the teacher for a challenge or the open project. It
//! holds the network, the student's written answers ("Explain it", the design sheet), which checks passed, the
//! profile name and the date. Students write it into `<documents>/Hand-ins/`; the Teacher view opens such files.
//!
//! While a challenge or the project runs, the work is also kept as a snapshot in the student's My networks folder,
//! so it can be handed in from Home after the lesson was left.
use crate::app::BioNetApp;
use bionet_lesson::{LearnerAnswer, StepBody};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "bionet-handin";
pub const VERSION: u32 = 1;
/// Folder under the documents folder that hand-ins are written to (one per computer, the teacher collects it).
pub const HANDIN_DIR: &str = "Hand-ins";
pub const EXT: &str = ".handin.json";
/// Sub-folder of a My networks folder with the latest work per challenge (not listed as a network).
pub const WORK_DIR: &str = ".work";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Student {
    pub id: String,
    pub nickname: String,
    pub class_code: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckLine {
    /// The step's title.
    pub step: String,
    pub text: String,
    pub passed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Written {
    pub step: String,
    pub prompt: String,
    pub text: String,
    /// The student pressed Done (else `text` is a draft).
    pub submitted: bool,
    /// What the student picked on this step (the Open project's behaviour), "" for none.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub choice: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HandIn {
    pub format: String,
    pub version: u32,
    /// Full lesson id (`bionet.path.c1_metronome`).
    pub lesson: String,
    pub title: String,
    /// "challenge", "project" or "lesson".
    pub kind: String,
    pub student: Student,
    /// YYYY-MM-DD.
    pub date: String,
    /// Every step of the lesson is done (challenge solved, design sheet filled in).
    pub finished: bool,
    pub checks: Vec<CheckLine>,
    pub answers: Vec<Written>,
    pub hints_used: u32,
    pub answers_shown: u32,
    /// The student let the app build the circuit ("Complete the circuit"); the Teacher view says so.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub completed_by_app: bool,
    /// Id of the step the student was on (the work reopens there).
    pub step: String,
    /// The student's network (a `.bionet.json` document).
    pub network: serde_json::Value,
    /// Where the student put each part (a `.view.json` view state), so the work reopens as it was laid out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view: Option<serde_json::Value>,
    /// The network as it is now, when it differs from `network` (the design of the last passing build run): what
    /// the student changed while testing a prediction. The work reopens with it. `view` places both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network_after_test: Option<serde_json::Value>,
}

impl HandIn {
    pub fn parse(text: &str) -> Result<HandIn, String> {
        let h: HandIn = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if h.format != FORMAT {
            return Err("this is not a BioNet hand-in file".into());
        }
        Ok(h)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// The student's layout, if the file has one (older hand-ins do not).
    pub fn layout(&self) -> Option<bionet_doc::ViewState> {
        serde_json::from_value(self.view.clone()?).ok()
    }

    /// The network the student left (after any test changes).
    fn latest(&self) -> &serde_json::Value {
        self.network_after_test.as_ref().unwrap_or(&self.network)
    }

    /// (passed, total) checks.
    pub fn checks_passed(&self) -> (usize, usize) {
        (self.checks.iter().filter(|c| c.passed).count(), self.checks.len())
    }

    /// `2026-11-27-ada-c1_metronome.handin.json`.
    pub fn file_name(&self) -> String {
        let nick = bionet_doc::slugify(&self.student.nickname, "student");
        let short = crate::tutorial::data::short_id(&self.lesson);
        format!("{}-{nick}-{short}{EXT}", self.date)
    }
}

/// Lessons a student hands in: the path's challenges and the open project.
pub fn hands_in(lesson_id: &str) -> bool {
    lesson_id.strip_prefix(crate::tutorial::data::PATH_PREFIX).is_some_and(|s| s == "project_open" || (s.starts_with('c') && s[1..].starts_with(|c: char| c.is_ascii_digit())))
}

fn kind_of(lesson_id: &str) -> &'static str {
    match crate::tutorial::data::short_id(lesson_id) {
        "project_open" => "project",
        _ if hands_in(lesson_id) => "challenge",
        _ => "lesson",
    }
}

fn today() -> String {
    crate::game::review::iso_date(crate::game::review::today_utc())
}

/// The graded goals of a step's report in the student's words (its `say`, else the beginner wording). Setup and
/// control-range lines are left out: they are the checker's bookkeeping, not the student's goals.
fn student_checks(lesson: &bionet_lesson::Lesson, step: &bionet_lesson::Step, r: &bionet_lesson::StepReport) -> Vec<CheckLine> {
    let goals = crate::lesson::text::goal_texts(lesson, step);
    let skip = r.conditions.len().saturating_sub(goals.len());
    r.conditions[skip..].iter().zip(goals).map(|(c, g)| CheckLine { step: step.title.clone(), text: g.text, passed: c.passed }).collect()
}

/// "Add the …" per build slot, then the structure conditions: the live goals as the card lists them.
fn live_texts(lesson: &bionet_lesson::Lesson, step: &bionet_lesson::Step) -> Vec<String> {
    step.build
        .iter()
        .map(|b| bionet_lesson::structure::add_goal(lesson, b))
        .chain(step.extra_conditions.iter().filter(|c| c.is_structure()).map(|c| crate::lesson::text::say_xcondition(lesson, c)))
        .collect()
}

/// Write the learner's control values into `model` (lesson ids through the run's maps).
fn apply_overrides(model: &mut crate::model::NetworkModel, run: &crate::lesson::run::LessonRun, ov: &bionet_lesson::Overrides) {
    for s in &ov.pops {
        if let Some(&id) = run.pop_map.get(&s.pop) {
            model.set_param(id, &s.name, s.value);
        }
    }
    for s in &ov.projs {
        if let Some(&id) = run.proj_map.get(&s.proj) {
            crate::lesson::plan::set_proj_value(model, id, &s.name, s.value);
        }
    }
}

impl BioNetApp {
    /// The running lesson's work as a hand-in (None outside a lesson). Checks read as the student read them; the
    /// network carries the control values of the last passing run (moving on to Explain it resets the dials).
    pub fn current_work(&self) -> Option<HandIn> {
        let run = self.lesson.as_ref()?;
        let mut checks: Vec<CheckLine> = Vec::new();
        let mut answers = Vec::new();
        for (step, st) in run.lesson.steps.iter().zip(&run.steps) {
            match &st.report {
                Some(r) => checks.extend(student_checks(&run.lesson, step, r)),
                None => checks.extend(self.restored_checks(&run.lesson.id, &step.title)),
            }
            if let StepBody::Reflection { prompt, .. } = &step.body {
                let (text, submitted) = match &st.answer {
                    Some(LearnerAnswer::Text(t)) => (t.clone(), true),
                    _ => (st.draft_text.trim().to_string(), false),
                };
                let choice = step.choose.as_ref().and_then(|c| c.options.get(st.pick?)).map(|o| o.label.clone()).unwrap_or_default();
                answers.push(Written { step: step.title.clone(), prompt: prompt.clone(), text, submitted, choice });
            }
        }
        if let Some(step) = run.lesson.steps.get(run.current) {
            let live = live_texts(&run.lesson, step).into_iter().zip(&run.live_goals).filter(|(t, _)| !checks.iter().any(|c| &c.text == t));
            checks.extend(live.map(|(text, g)| CheckLine { step: step.title.clone(), text, passed: g.passed }).collect::<Vec<_>>());
        }
        let (now, now_view) = self.network_json(&self.work_model(run), &run.lesson.title);
        let design = self.home.passing_design.as_ref().filter(|d| d.0 == run.lesson.id && d.2 != now);
        let (network, after) = match design {
            Some((_, _, n)) => (n.clone(), Some(now)),
            None => (now, None),
        };
        let p = &self.game.core.profile;
        Some(HandIn {
            format: FORMAT.into(),
            version: VERSION,
            lesson: run.lesson.id.clone(),
            title: run.lesson.title.clone(),
            kind: kind_of(&run.lesson.id).into(),
            student: Student { id: p.id.clone(), nickname: if p.nickname.trim().is_empty() { "Me".into() } else { p.nickname.clone() }, class_code: p.class_code.clone() },
            date: today(),
            finished: run.completed || run.steps.iter().all(|s| s.done),
            checks,
            answers,
            hints_used: run.steps.iter().map(|s| s.hints_shown as u32).sum(),
            answers_shown: run.steps.iter().filter(|s| s.answer_shown).count() as u32,
            completed_by_app: self.completed_by_app(),
            step: run.lesson.steps.get(run.current).map(|s| s.id.clone()).unwrap_or_default(),
            network,
            view: now_view,
            network_after_test: after,
        })
    }

    /// The bench's network with the control values of the last passing run.
    fn work_model(&self, run: &crate::lesson::run::LessonRun) -> crate::model::NetworkModel {
        let mut model = self.model.clone();
        if let Some((_, ov)) = self.home.passing_controls.as_ref().filter(|(id, _)| *id == run.lesson.id) {
            apply_overrides(&mut model, run, ov);
        }
        model
    }

    /// The checks of step `title` as the saved work had them: a step reported in an earlier session has no report now.
    fn restored_checks(&self, lesson: &str, title: &str) -> Vec<CheckLine> {
        let saved = self.home.restored_checks.as_ref().filter(|(id, _)| id == lesson);
        saved.map(|(_, c)| c.iter().filter(|c| c.step == title).cloned().collect()).unwrap_or_default()
    }

    /// A model as a document and its layout, as JSON values.
    fn network_json(&self, model: &crate::model::NetworkModel, title: &str) -> (serde_json::Value, Option<serde_json::Value>) {
        let (doc, view, _, _) = crate::docio::model_to_document(model, &self.catalog, &self.view, title, &self.doc.extras);
        (serde_json::from_str(&doc.to_json()).unwrap_or_default(), serde_json::to_value(&view).ok())
    }

    /// The saved work of a challenge or the project (`short` id), from the snapshot in My networks.
    pub fn saved_work(&self, short: &str) -> Option<HandIn> {
        let p = self.work_path(short)?;
        HandIn::parse(&std::fs::read_to_string(p).ok()?).ok()
    }

    fn work_path(&self, short: &str) -> Option<PathBuf> {
        Some(self.my_networks_dir()?.join(WORK_DIR).join(format!("{short}{EXT}")))
    }

    fn handin_dir(&self) -> Option<PathBuf> {
        Some(self.paths.docs.clone()?.join(HANDIN_DIR))
    }

    /// Write a hand-in file and say where it went. An earlier hand-in is never overwritten: a second one the same day
    /// gets `-2`, `-3`, … before the extension.
    fn write_handin(&mut self, mut h: HandIn) -> Result<PathBuf, String> {
        let dir = self.handin_dir().ok_or("This computer has no documents folder for hand-ins.")?;
        h.date = today();
        let name = h.file_name();
        let stem = name.strip_suffix(EXT).unwrap_or(&name);
        let path = std::iter::once(dir.join(&name)).chain((2..).map(|k| dir.join(format!("{stem}-{k}{EXT}")))).find(|p| !p.exists()).unwrap_or_else(|| dir.join(&name));
        crate::storage::write_atomic(&path, h.to_json().as_bytes()).map_err(|e| e.to_string())?;
        Ok(path)
    }

    /// "Hand in my work": the running lesson's work, else the saved work of path entry `short`.
    pub fn hand_in(&mut self, short: Option<&str>) -> Result<PathBuf, String> {
        let running = self.current_work().filter(|w| short.is_none_or(|s| crate::tutorial::data::short_id(&w.lesson) == s));
        let work = running.or_else(|| short.and_then(|s| self.saved_work(s))).ok_or("There is no work to hand in yet. Open the challenge and build first.")?;
        self.write_handin(work)
    }

    /// `hand_in` with a toast either way.
    pub fn hand_in_and_tell(&mut self, short: Option<&str>) {
        match self.hand_in(short) {
            Ok(p) => self.toast(format!("Handed in. Give your teacher the file {} (in {}).", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), p.parent().map(|d| d.display().to_string()).unwrap_or_default())),
            Err(e) => self.toast(e),
        }
    }

    /// Keep the saved work of the running challenge or project under a dated name before it starts over ("Do it
    /// again", Restart lesson), so the fresh attempt never replaces it.
    pub fn archive_work(&self) {
        let Some(run) = self.lesson.as_ref().filter(|r| hands_in(&r.lesson.id)) else { return };
        let short = crate::tutorial::data::short_id(&run.lesson.id);
        let (Some(from), Some(dir)) = (self.work_path(short), self.my_networks_dir()) else { return };
        if from.is_file() {
            let to = dir.join(WORK_DIR).join(format!("{short}-{}{EXT}", crate::runmeta::now_timestamp().replace(':', "")));
            let _ = std::fs::copy(&from, to);
        }
    }

    /// Open the network of a hand-in on the bench (the teacher looks at a student's circuit).
    pub fn open_handin_network(&mut self, h: &HandIn) -> Result<(), String> {
        let doc = bionet_doc::Document::from_json(&h.network.to_string()).map_err(|e| e.to_string())?;
        let l = crate::docio::document_to_model(&doc, h.layout().as_ref(), &self.catalog)?;
        self.install_loaded(l, None, format!("{}: {}", h.student.nickname, h.title));
        self.doc.saved_rev = u64::MAX;
        self.pending_fit = true;
        self.open_bench();
        Ok(())
    }
}

/// Read hand-in files (unreadable ones are reported, not fatal).
pub fn read_all(files: &[PathBuf]) -> (Vec<(PathBuf, HandIn)>, Vec<String>) {
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for f in files {
        match std::fs::read_to_string(f).map_err(|e| e.to_string()).and_then(|t| HandIn::parse(&t)) {
            Ok(h) => ok.push((f.clone(), h)),
            Err(e) => bad.push(format!("{}: {e}", f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())),
        }
    }
    (ok, bad)
}

/// The default folder the Teacher view opens hand-ins from.
pub fn default_dir(docs: Option<&Path>) -> PathBuf {
    docs.map(|d| d.join(HANDIN_DIR)).filter(|d| d.is_dir()).or_else(|| docs.map(Path::to_path_buf)).unwrap_or_else(|| PathBuf::from("."))
}

/// The student did something in the running lesson (a peek at a challenge leaves no work behind).
fn touched(app: &BioNetApp, run: &crate::lesson::run::LessonRun) -> bool {
    app.undo.can_undo() || run.steps.iter().any(|s| s.done || s.report.is_some() || !s.draft_text.trim().is_empty())
}

fn report_sig(r: &bionet_lesson::StepReport) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{:?}", r.conditions).hash(&mut h);
    h.finish()
}

/// Changes whenever the work worth keeping changes (step, edits, answers, results).
fn work_sig(app: &BioNetApp, run: &crate::lesson::run::LessonRun) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&run.lesson.id, run.current, run.completed, app.undo.rev).hash(&mut h);
    for s in &run.steps {
        (s.done, s.draft_text.len(), s.report.is_some(), matches!(&s.answer, Some(LearnerAnswer::Text(_))), s.pick).hash(&mut h);
    }
    h.finish()
}

/// Once per frame: put back saved work on reopen, remember the controls of a passing run, and keep a snapshot of a
/// running challenge or project whenever it changed (a few small writes per minute; nothing is lost when the
/// student leaves right after typing).
pub fn tick(app: &mut BioNetApp) {
    let Some(run) = app.lesson.as_ref().filter(|r| hands_in(&r.lesson.id)) else { return };
    let short = crate::tutorial::data::short_id(&run.lesson.id).to_string();
    if app.home.restore_work.take().is_some_and(|s| s == short) {
        if let Some(w) = app.saved_work(&short) {
            app.restore_work(&w);
        }
        return;
    }
    let Some(run) = app.lesson.as_ref() else { return };
    let sig = work_sig(app, run);
    if app.home.work_snapshot == Some(sig) || !touched(app, run) {
        return;
    }
    let st = &run.steps[run.current];
    let has_controls = !run.lesson.steps[run.current].controls.changeable.is_empty() || !run.lesson.steps[run.current].controls.proj_changeable.is_empty();
    if st.done && has_controls && st.report.as_ref().is_some_and(|r| r.outcome == bionet_lesson::Outcome::Passed) {
        let id = run.lesson.id.clone();
        app.home.passing_controls = Some((id, app.current_overrides()));
    }
    let builds = !run.lesson.steps[run.current].build.is_empty() || run.lesson.steps[run.current].free_build.is_some();
    if let Some(r) = st.report.as_ref().filter(|r| builds && r.outcome == bionet_lesson::Outcome::Passed) {
        let rsig = report_sig(r);
        if app.home.passing_design.as_ref().is_none_or(|d| d.0 != run.lesson.id || d.1 != rsig) {
            let (n, _) = app.network_json(&app.model, &run.lesson.title);
            app.home.passing_design = Some((run.lesson.id.clone(), rsig, n));
        }
    }
    app.home.work_snapshot = Some(sig);
    if let (Some(w), Some(p)) = (app.current_work(), app.work_path(&short)) {
        let _ = crate::storage::write_atomic(&p, w.to_json().as_bytes());
        app.home.store.cache = None;
    }
}

impl BioNetApp {
    /// Put saved work back into the freshly opened lesson: go to the step the student was on, add their parts and
    /// links where they left them (parts for the lesson's outlines snap to them as when they were built), set the
    /// step's controls and put back every written answer.
    pub fn restore_work(&mut self, w: &HandIn) {
        let Ok(doc) = bionet_doc::Document::from_json(&w.latest().to_string()) else { return };
        let Ok(saved) = crate::docio::document_to_model(&doc, w.layout().as_ref(), &self.catalog).map(|l| l.model) else { return };
        if w.network_after_test.is_some() {
            self.home.passing_design = Some((w.lesson.clone(), 0, w.network.clone()));
        }
        self.home.restored_checks = Some((w.lesson.clone(), w.checks.clone()));
        let Some(run) = self.lesson.as_ref() else { return };
        let at = run.lesson.steps.iter().position(|s| s.id == w.step).unwrap_or(0);
        if w.finished {
            self.debug_mark_done_until(run.steps.len());
            if let Some(run) = self.lesson.as_mut() {
                run.completed = true;
            }
        }
        if at > self.lesson.as_ref().map_or(0, |r| r.current) {
            self.debug_mark_done_until(at);
            self.lesson_goto(at);
        }
        let by_name = |m: &crate::model::NetworkModel, name: &str| m.pops.values().find(|p| p.name == name).map(|p| p.id);
        let missing: Vec<crate::model::Population> = saved.pops.values().filter(|p| by_name(&self.model, &p.name).is_none()).cloned().collect();
        for mut pop in missing {
            pop.id = self.model.alloc.pop();
            self.model.z_order.push(pop.id);
            self.model.pops.insert(pop.id, pop);
        }
        self.reconcile_lesson_edits();
        for j in saved.projs.values() {
            let (Some(pre), Some(post)) = (by_name(&self.model, &saved.pops[&j.pre].name), by_name(&self.model, &saved.pops[&j.post].name)) else { continue };
            if self.model.projs.values().any(|q| q.pre == pre && q.post == post) {
                continue;
            }
            let mut q = j.clone();
            (q.id, q.pre, q.post) = (self.model.alloc.proj(), pre, post);
            self.model.projs.insert(q.id, q);
        }
        self.reconcile_lesson_edits();
        let Some(run) = self.lesson.as_ref() else { return };
        let saved_value = |c: &bionet_lesson::ParamControl| {
            let name = &self.model.pops.get(run.pop_map.get(&c.pop)?)?.name;
            let v = saved.param(by_name(&saved, name)?, &c.name)?;
            Some(bionet_lesson::ParamSet { pop: c.pop.clone(), name: c.name.clone(), value: v })
        };
        let now: Vec<_> = run.lesson.steps[run.current].controls.changeable.iter().filter_map(saved_value).collect();
        let kept: Vec<_> = run.lesson.steps.iter().flat_map(|s| &s.controls.changeable).filter_map(saved_value).collect();
        let id = run.lesson.id.clone();
        for s in now {
            self.set_lesson_control(&s.pop, &s.name, s.value);
        }
        if !kept.is_empty() {
            self.home.passing_controls = Some((id, bionet_lesson::Overrides { pops: kept, projs: vec![] }));
        }
        self.restore_answers(&w.answers);
        if w.completed_by_app {
            self.mark_completed_by_app();
        }
        self.keep_passing_design(w);
        self.undo.clear();
        self.built_hash = None;
        self.pending_fit = true;
        if let Some(run) = self.lesson.as_ref() {
            self.home.work_snapshot = Some(work_sig(self, run));
        }
    }

    /// A design that passed a build step stays the hand-in's design whatever the student changes after reopening.
    fn keep_passing_design(&mut self, w: &HandIn) {
        let Some(run) = self.lesson.as_ref().filter(|_| w.network_after_test.is_none()) else { return };
        let builds = |title: &str| run.lesson.steps.iter().any(|s| s.title == title && (!s.build.is_empty() || s.free_build.is_some()));
        if w.checks.iter().any(|c| c.passed && builds(&c.step)) {
            let (now, _) = self.network_json(&self.work_model(run), &run.lesson.title);
            self.home.passing_design = Some((w.lesson.clone(), 0, now));
        }
    }

    /// The written answers back into their steps (by step title, else in order): a submitted one as the step's
    /// answer, every one as the text in its box.
    fn restore_answers(&mut self, answers: &[Written]) {
        let Some(run) = self.lesson.as_ref() else { return };
        let reflections: Vec<(usize, String)> = run.lesson.steps.iter().enumerate().filter(|(_, s)| matches!(s.body, StepBody::Reflection { .. })).map(|(i, s)| (i, s.title.clone())).collect();
        for (k, (i, title)) in reflections.into_iter().enumerate() {
            let Some(a) = answers.iter().find(|a| a.step == title).or_else(|| answers.get(k)) else { continue };
            let pick = self.lesson.as_ref().and_then(|r| r.lesson.steps[i].choose.as_ref()?.options.iter().position(|o| o.label == a.choice));
            if let Some(p) = pick {
                self.pick_option_at(i, p);
            }
            let Some(run) = self.lesson.as_mut().filter(|_| !a.text.is_empty()) else { continue };
            let st = &mut run.steps[i];
            st.draft_text = a.text.clone();
            if a.submitted || st.done {
                st.answer = Some(LearnerAnswer::Text(a.text.clone()));
                run.results.answers.insert(run.lesson.steps[i].id.clone(), LearnerAnswer::Text(a.text.clone()));
            }
        }
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;

    #[test]
    fn which_lessons_hand_in() {
        assert!(hands_in("bionet.path.c1_metronome") && hands_in("bionet.path.project_open"));
        assert!(!hands_in("bionet.path.p1_1_make_it_fire") && !hands_in("bionet.tutorial.t00_01_welcome") && !hands_in("bionet.path.cx"));
        assert_eq!(kind_of("bionet.path.project_open"), "project");
        assert_eq!(kind_of("bionet.path.c2_doorbell"), "challenge");
    }

    #[test]
    fn a_challenge_hands_in_its_network_answers_and_checks() {
        let d = std::env::temp_dir().join(format!("bionet-handin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut h = crate::headless::Headless::with_ref();
        h.app.paths.docs = Some(d.join("docs"));
        h.frames(3);
        h.app.game.core.profile.nickname = "Ada".into();
        crate::tutorial::open_lesson(&mut h.app, "c1_metronome", None);
        h.frames(3);
        let run = h.app.lesson.as_mut().expect("the challenge opens");
        let k = run.lesson.steps.iter().position(|s| matches!(s.body, StepBody::Reflection { .. })).expect("an Explain it step");
        run.steps[k].draft_text = "More push fills it faster.".into();
        let w = h.app.current_work().unwrap();
        assert_eq!(w.kind, "challenge");
        assert_eq!(w.student.nickname, "Ada");
        assert!(w.answers.iter().any(|a| a.text == "More push fills it faster."));
        assert!(w.network.get("populations").is_some(), "the network is inside");
        // the snapshot lets Home hand it in after the lesson was left
        tick(&mut h.app);
        h.app.leave_lesson();
        assert!(h.app.saved_work("c1_metronome").is_some());
        let p = h.app.hand_in(Some("c1_metronome")).unwrap();
        assert!(p.starts_with(d.join("docs").join(HANDIN_DIR)) && p.to_string_lossy().ends_with("-ada-c1_metronome.handin.json"));
        let (read, bad) = read_all(&[p.clone(), d.join("missing.json")]);
        assert_eq!(read.len(), 1);
        assert_eq!(bad.len(), 1);
        assert_eq!(read[0].1.answers, w.answers);
        // the teacher opens the student's network on the bench
        h.app.open_handin_network(&read[0].1).unwrap();
        assert!(h.app.doc.title.starts_with("Ada: "));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Teacher T5 and Critic F12: the hand-in keeps the push that passed (the Explain step resets the dial), its
    /// checks read as the card did, and reopening the challenge puts the work back where the student left it.
    #[test]
    fn a_solved_challenge_keeps_its_push_and_comes_back_on_reopen() {
        use crate::lesson::playthrough::{app_with_ref, capture_none, drive};
        let d = std::env::temp_dir().join(format!("bionet-handin-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (mut app, clock) = app_with_ref();
        app.paths.docs = Some(d.join("docs"));
        let start = |app: &mut BioNetApp| {
            let src = include_str!("../../../tutorial/path/s1_spark/c1_metronome/lesson.json");
            app.lessons.push(crate::lesson::LessonEntry { dir: "c1".into(), number: 1, lesson: bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string()) });
            let e = app.lessons.len() - 1;
            app.start_lesson(e).expect("start");
        };
        start(&mut app);
        tick(&mut app);
        assert!(app.saved_work("c1_metronome").is_none(), "a peek leaves no work");
        app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        app.lesson_tick();
        app.set_lesson_control("metronome", "i_e", 375.0);
        app.start_experiment(false);
        drive(&mut app, &clock, capture_none, 200_000);
        assert!(app.lesson.as_ref().unwrap().steps[0].done, "375 pA passes");
        tick(&mut app);
        app.lesson_next();
        tick(&mut app);
        let w = app.saved_work("c1_metronome").expect("the work is kept");
        assert_eq!(w.step, "explain_it");
        assert_eq!(w.network["populations"]["your_neuron"]["params"]["i_e"].as_f64(), Some(375.0), "{}", w.network);
        assert!(w.checks.iter().any(|c| c.text == "Your neuron ticks 45 to 55 times a second" && c.passed), "{:?}", w.checks);
        assert!(w.checks.iter().all(|c| !c.text.contains("control ") && !c.text.contains("mean_rate")), "{:?}", w.checks);
        // reopened later: the lesson comes back at Explain it with the neuron built
        app.leave_lesson();
        app.home.passing_controls = None;
        start(&mut app);
        app.home.restore_work = Some("c1_metronome".into());
        tick(&mut app);
        let run = app.lesson.as_ref().unwrap();
        assert_eq!(run.lesson.steps[run.current].id, "explain_it");
        assert!(run.steps[0].done);
        assert!(app.model.pops.values().any(|p| p.name == "Your neuron"));
        let again = app.current_work().unwrap();
        assert_eq!(again.network["populations"]["your_neuron"]["params"]["i_e"].as_f64(), Some(375.0));
        // Critic M1: the step that passed in the first session still counts in the hand-in
        assert_eq!(again.checks, w.checks, "the resumed work hands in its checks");
        let p = app.hand_in(None).unwrap();
        let handed = HandIn::parse(&std::fs::read_to_string(p).unwrap()).unwrap();
        assert!(handed.checks.iter().any(|c| c.text == "Your neuron ticks 45 to 55 times a second" && c.passed), "{:?}", handed.checks);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Critic M2: a finished challenge reopens with the student's work, later edits keep the passing design in the
    /// hand-in, a second hand-in never replaces the first, and Do it again keeps the old work under a dated name.
    #[test]
    fn a_finished_challenge_reopens_with_its_work_and_hand_ins_never_overwrite() {
        use crate::lesson::playthrough::{app_with_ref, capture_none, drive};
        let d = std::env::temp_dir().join(format!("bionet-handin-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (mut app, clock) = app_with_ref();
        app.paths.docs = Some(d.join("docs"));
        let start = |app: &mut BioNetApp| {
            let src = include_str!("../../../tutorial/path/s1_spark/c1_metronome/lesson.json");
            app.lessons.push(crate::lesson::LessonEntry { dir: "c1".into(), number: 1, lesson: bionet_lesson::Lesson::from_json(src).map_err(|e| e.to_string()) });
            let e = app.lessons.len() - 1;
            app.start_lesson(e).expect("start");
        };
        start(&mut app);
        app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        app.lesson_tick();
        app.set_lesson_control("metronome", "i_e", 375.0);
        app.start_experiment(false);
        drive(&mut app, &clock, capture_none, 200_000);
        tick(&mut app);
        app.lesson_next();
        app.debug_mark_all_done();
        tick(&mut app);
        let first = app.hand_in(Some("c1_metronome")).unwrap();
        let first_bytes = std::fs::read(&first).unwrap();
        app.leave_lesson();
        // Open on the finished challenge puts the work back, finished, with its checks
        start(&mut app);
        app.home.restore_work = Some("c1_metronome".into());
        tick(&mut app);
        let run = app.lesson.as_ref().unwrap();
        assert!(run.completed && run.steps.iter().all(|s| s.done), "the finished work comes back finished");
        assert!(app.model.pops.values().any(|p| p.name == "Your neuron"), "the student's neuron is back");
        // an edit after reopening: the hand-in keeps the design that passed and the circuit as it is now
        app.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
        tick(&mut app);
        let w = app.saved_work("c1_metronome").unwrap();
        assert!(w.finished && w.checks.iter().any(|c| c.passed), "{:?}", w.checks);
        assert_eq!(w.network["populations"].as_object().map(|p| p.len()), Some(1), "the passing design: {}", w.network);
        assert!(w.network_after_test.is_some(), "the edit is kept beside it");
        let second = app.hand_in(Some("c1_metronome")).unwrap();
        assert_ne!(second, first);
        assert!(second.to_string_lossy().ends_with("-c1_metronome-2.handin.json"), "{}", second.display());
        assert_eq!(std::fs::read(&first).unwrap(), first_bytes, "the first hand-in is untouched");
        // Do it again: the old work stays in .work under a dated name
        app.restart_lesson();
        let work = app.my_networks_dir().unwrap().join(WORK_DIR);
        let kept: Vec<_> = std::fs::read_dir(&work).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("c1_metronome-")).collect();
        assert_eq!(kept.len(), 1, "{kept:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
