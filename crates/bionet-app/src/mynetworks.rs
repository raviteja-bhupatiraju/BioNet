//! My networks: the student's own networks, kept as `*.bionet.json` in the documents folder and saved silently a
//! moment after every change (redesign D5: no save dialogs for learners). Templates and lesson remixes start here.
use crate::app::BioNetApp;
use crate::docio::{save_files, slug_file_name};
use crate::filemenu::DocState;
use crate::storage::view_path_for;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Seconds between the last change and the silent save.
pub const AUTOSAVE_DELAY_S: f64 = 2.0;
/// Title of a network that has not been named yet ("My network 2", ...).
pub const DEFAULT_TITLE: &str = "My network";

/// One saved network in My networks.
#[derive(Clone, Debug, PartialEq)]
pub struct MyNetwork {
    pub path: PathBuf,
    pub title: String,
    pub modified: Option<SystemTime>,
}

/// A starting point under "New from a template": an engine-verified example (Teacher 03 §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Template {
    pub slug: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
}

pub const TEMPLATES: [Template; 6] = [
    Template { slug: "lif_fi_curve", title: "One neuron + push", blurb: "Neurons with a steady push each. Push harder, fire faster." },
    Template { slug: "poisson_drive", title: "Random rain", blurb: "A crowd of neurons in a storm of random spikes." },
    Template { slug: "coincidence_detector", title: "Two presses at once", blurb: "A neuron that fires only when two spikes arrive together." },
    Template { slug: "synfire_chain", title: "Dominoes", blurb: "A wave of spikes hops from group to group." },
    Template { slug: "winner_take_all", title: "Referee", blurb: "Three groups race; a shared brake picks one winner." },
    Template { slug: "brunel_ei_balance", title: "Excite & calm crowd", blurb: "Excitation and brakes keep a big crowd calm." },
];

/// Silent-save bookkeeping (lives in `HomeState`).
#[derive(Clone, Debug, Default)]
pub struct Store {
    /// When the pending change gets saved.
    pub due: Option<f64>,
    /// The list shown on Home (None = read it again).
    pub cache: Option<Vec<MyNetwork>>,
    /// Path entries (short ids) with saved work to hand in, read with `cache`.
    pub work: std::collections::BTreeSet<String>,
    /// (profile id, nickname, folder) of the active profile's My networks folder.
    pub dir: Option<(String, String, PathBuf)>,
}

/// Folder under the documents folder that holds one sub-folder per profile (shared class computers).
pub const PROFILES_DIR: &str = "My networks";
/// Marker file in a profile's folder: the id of the profile that owns it (so a rename finds it again).
pub const OWNER_FILE: &str = ".bionet-profile";

fn owner_of(dir: &Path) -> Option<String> {
    std::fs::read_to_string(dir.join(OWNER_FILE)).ok().map(|s| s.trim().to_string())
}

/// The folder of profile `id` already on disk (found by its marker).
fn owned_folder(docs: &Path, id: &str) -> Option<PathBuf> {
    let rd = std::fs::read_dir(docs.join(PROFILES_DIR)).ok()?;
    rd.filter_map(|e| e.ok().map(|e| e.path())).find(|p| p.is_dir() && owner_of(p).as_deref() == Some(id))
}

/// Where a folder named after `nickname` would go: `My networks/<name>`, or `<name>-<id>` when another student
/// (or something else) already has that name.
fn named_folder(docs: &Path, id: &str, nickname: &str) -> PathBuf {
    let name = bionet_doc::id::slugify(if nickname.trim().is_empty() { "Me" } else { nickname.trim() }, "student");
    let first = docs.join(PROFILES_DIR).join(&name);
    if !first.exists() || owner_of(&first).as_deref() == Some(id) {
        first
    } else {
        docs.join(PROFILES_DIR).join(format!("{name}-{id}"))
    }
}

/// The My networks folder of profile `id` under `docs`.
pub fn profile_folder(docs: &Path, id: &str, nickname: &str) -> PathBuf {
    owned_folder(docs, id).unwrap_or_else(|| named_folder(docs, id, nickname))
}

fn is_network_file(p: &Path) -> bool {
    p.file_name().is_some_and(|n| {
        let n = n.to_string_lossy();
        n.ends_with(".bionet.json") && !n.starts_with('.')
    })
}

/// The network's own title (`meta.title`), else its file name.
fn read_title(p: &Path) -> String {
    let from_file = std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).and_then(|v| v.pointer("/meta/title").and_then(|t| t.as_str()).map(str::to_string));
    from_file.filter(|t| !t.trim().is_empty()).unwrap_or_else(|| p.file_name().map(|n| n.to_string_lossy().trim_end_matches(".bionet.json").replace(['_', '-'], " ")).unwrap_or_default())
}

/// Every network in `dir`, most recently changed first.
pub fn list(dir: &Path) -> Vec<MyNetwork> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut v: Vec<MyNetwork> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && is_network_file(p))
        .map(|p| MyNetwork { title: read_title(&p), modified: std::fs::metadata(&p).and_then(|m| m.modified()).ok(), path: p })
        .collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.title.cmp(&b.title)));
    v
}

/// A file in `dir` for `title` that does not exist yet (`rhythm.bionet.json`, `rhythm-2.bionet.json`, ...).
pub fn unique_path(dir: &Path, title: &str) -> PathBuf {
    let first = dir.join(slug_file_name(title));
    if !first.exists() {
        return first;
    }
    let stem = slug_file_name(title).trim_end_matches(".bionet.json").to_string();
    (2..).map(|k| dir.join(format!("{stem}-{k}.bionet.json"))).find(|p| !p.exists()).expect("unbounded")
}

/// "My network", or "My network 2" when that title is taken.
pub fn fresh_title(taken: &[MyNetwork]) -> String {
    let used = |t: &str| taken.iter().any(|n| n.title.eq_ignore_ascii_case(t));
    if !used(DEFAULT_TITLE) {
        return DEFAULT_TITLE.to_string();
    }
    (2..).map(|k| format!("{DEFAULT_TITLE} {k}")).find(|t| !used(t)).expect("unbounded")
}

/// "just now", "5 minutes ago", "3 hours ago", "2 days ago".
pub fn age_text(modified: Option<SystemTime>, now: SystemTime) -> String {
    let Some(s) = modified.and_then(|m| now.duration_since(m).ok()).map(|d| d.as_secs()) else { return String::new() };
    let unit = |n: u64, one: &str| if n == 1 { format!("1 {one} ago") } else { format!("{n} {one}s ago") };
    match s {
        0..60 => "just now".into(),
        60..3600 => unit(s / 60, "minute"),
        3600..86400 => unit(s / 3600, "hour"),
        _ => unit(s / 86400, "day"),
    }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    canon(a) == canon(b)
}

impl BioNetApp {
    /// The My networks folder: one per profile, so students sharing a computer keep their own networks (None = no
    /// disk, e.g. tests and headless runs; without a profile, the documents folder itself).
    pub fn my_networks_dir(&self) -> Option<PathBuf> {
        let docs = self.paths.docs.clone()?;
        let Some(id) = self.paths.profile.as_deref() else { return Some(docs) };
        let nick = &self.game.core.profile.nickname;
        match &self.home.store.dir {
            Some((i, n, d)) if i == id && n == nick => Some(d.clone()),
            _ => Some(profile_folder(&docs, id, nick)),
        }
    }

    /// Remember the active profile's folder (read once per profile or name change, not every frame).
    fn refresh_networks_dir(&mut self) {
        let (Some(docs), Some(id)) = (self.paths.docs.clone(), self.paths.profile.clone()) else { return };
        let nick = self.game.core.profile.nickname.clone();
        if self.home.store.dir.as_ref().is_none_or(|(i, n, _)| *i != id || *n != nick) {
            self.home.store.dir = Some((id.clone(), nick.clone(), profile_folder(&docs, &id, &nick)));
            self.home.store.cache = None;
        }
    }

    /// After the student gives their name: the folder follows ("My networks/Me" becomes "My networks/Ada").
    pub fn rename_networks_folder(&mut self) {
        let (Some(docs), Some(id)) = (self.paths.docs.clone(), self.paths.profile.clone()) else { return };
        let Some(old) = owned_folder(&docs, &id) else { return };
        let new = named_folder(&docs, &id, &self.game.core.profile.nickname);
        if new == old || new.exists() || std::fs::rename(&old, &new).is_err() {
            return;
        }
        if let Some(rest) = self.doc.path.as_ref().and_then(|p| p.strip_prefix(&old).ok()) {
            self.doc.path = Some(new.join(rest));
        }
        self.home.store.dir = None;
        self.home.store.cache = None;
    }

    /// True when the open network belongs in My networks: outside a lesson, and either never saved or saved there.
    fn my_network_open(&self) -> bool {
        let Some(dir) = self.my_networks_dir() else { return false };
        self.lesson.is_none() && self.doc.path.as_ref().is_none_or(|p| p.parent().is_some_and(|d| same_dir(d, &dir)))
    }

    /// Save the open network into My networks now if it has changes worth keeping (a blank canvas is not kept).
    /// Returns true when it wrote the file.
    pub fn save_my_network_now(&mut self) -> bool {
        self.home.store.due = None;
        if !self.my_network_open() || !self.dirty() || (self.doc.path.is_none() && self.model.pops.is_empty()) {
            return false;
        }
        let Some(dir) = self.my_networks_dir() else { return false };
        if self.paths.profile.is_some() && std::fs::create_dir_all(&dir).is_ok() && owner_of(&dir).is_none() {
            let _ = crate::storage::write_atomic(&dir.join(OWNER_FILE), self.paths.profile.clone().unwrap_or_default().as_bytes());
        }
        if self.doc.path.is_none() {
            if self.doc.title.trim().is_empty() || self.doc.title == "Untitled" {
                self.doc.title = fresh_title(&list(&dir));
            }
            self.doc.path = Some(unique_path(&dir, &self.doc.title));
        }
        self.doc.extras.meta.title = self.doc.title.clone();
        let path = self.doc.path.clone().expect("set above");
        let (doc, vs) = self.build_doc();
        match save_files(&path, &doc, &vs) {
            Ok(()) => {
                self.doc.saved_rev = self.undo.rev;
                self.home.store.cache = None;
                true
            }
            Err(e) => {
                eprintln!("could not keep {}: {e}", path.display());
                self.home.store.due = Some(self.now_s + 10.0 * AUTOSAVE_DELAY_S);
                false
            }
        }
    }

    /// Start a new network from a template (or the empty bench with `None`) and keep it in My networks.
    pub fn new_my_network(&mut self, template: Option<&Template>) {
        let dir = self.my_networks_dir();
        let taken = dir.as_deref().map(list).unwrap_or_default();
        match template.and_then(|t| self.examples.iter().position(|e| e.slug == t.slug).map(|i| (t, i))) {
            Some((t, i)) => {
                self.perform(crate::filemenu::PendingAction::OpenExample(i));
                if self.current_example != Some(i) {
                    return;
                }
                self.doc.title = t.title.to_string();
                self.doc.saved_rev = u64::MAX;
                self.save_my_network_now();
            }
            None => {
                self.perform(crate::filemenu::PendingAction::New);
                self.doc.title = fresh_title(&taken);
            }
        }
        self.open_bench();
    }

    /// Copy the running lesson's network into My networks (title "<lesson title> remix"), leave the lesson and open
    /// the copy on a free bench. Returns false when no lesson runs.
    pub fn remix_lesson_network(&mut self) -> bool {
        let Some(title) = self.lesson.as_ref().map(|r| format!("{} remix", r.lesson.title)) else { return false };
        self.finish_tidy();
        let (model, view) = (self.model.clone(), self.view.clone());
        self.leave_lesson();
        self.model = model;
        self.view = view;
        self.reset_after_replace();
        self.pending_fit = false;
        self.undo.clear();
        self.current_example = None;
        self.doc = DocState { title: title.clone(), ..Default::default() };
        self.doc.extras.meta.title = title;
        self.doc.saved_rev = u64::MAX;
        self.save_my_network_now();
        self.open_bench();
        true
    }

    /// Give a My network a new title; its file follows the title.
    pub fn rename_my_network(&mut self, path: &Path, title: &str) -> bool {
        let title = title.trim();
        let Some(dir) = self.my_networks_dir().filter(|_| !title.is_empty()) else { return false };
        let new_path = if slug_file_name(title) == path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default() { path.to_path_buf() } else { unique_path(&dir, title) };
        if self.doc.path.as_deref() == Some(path) {
            self.doc.title = title.to_string();
            self.doc.path = Some(new_path.clone());
            self.doc.saved_rev = u64::MAX;
            if !self.save_my_network_now() {
                return false;
            }
        } else {
            let Some(mut v) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return false };
            v["meta"]["title"] = serde_json::Value::String(title.to_string());
            let view = std::fs::read(view_path_for(path)).ok();
            let written = serde_json::to_string_pretty(&v).map_err(std::io::Error::other).and_then(|text| crate::storage::write_atomic(&new_path, text.as_bytes()));
            if written.is_err() {
                return false;
            }
            if let Some(view) = view {
                let _ = crate::storage::write_atomic(&view_path_for(&new_path), &view);
            }
        }
        if new_path != path {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_file(view_path_for(path));
        }
        self.home.store.cache = None;
        true
    }

    /// Delete a network from My networks (the open one becomes an unsaved copy).
    pub fn delete_my_network(&mut self, path: &Path) {
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(view_path_for(path));
        if self.doc.path.as_deref() == Some(path) {
            self.doc.path = None;
        }
        self.home.store.cache = None;
    }
}

/// Once per frame: save the open My network a moment after its last change.
pub fn tick(app: &mut BioNetApp) {
    app.refresh_networks_dir();
    if !app.dirty() || !app.my_network_open() {
        app.home.store.due = None;
        return;
    }
    match app.home.store.due {
        None => app.home.store.due = Some(app.now_s + AUTOSAVE_DELAY_S),
        Some(t) if app.now_s >= t && app.interaction_idle() => {
            app.save_my_network_now();
        }
        Some(_) => {}
    }
}

impl BioNetApp {
    fn interaction_idle(&self) -> bool {
        matches!(self.interaction, crate::interaction::InteractionState::Idle)
    }
}

#[cfg(all(test, feature = "mock"))]
mod tests {
    use super::*;
    use crate::storage::Paths;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-mynet-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn app_in(d: &Path) -> BioNetApp {
        let mut a = BioNetApp::new(Box::new(crate::headless::SilentEngine), crate::library::load_catalog().0);
        a.paths = Paths { config: Some(d.join("config")), docs: Some(d.join("docs")), profile: None };
        a
    }

    fn add_neuron(a: &mut BioNetApp) {
        a.apply_palette(vec![crate::palette::PaletteEvent::CreateAtCenter("bionet.lif".into())]);
    }

    #[test]
    fn names_and_paths_never_collide() {
        let d = tmp("names");
        assert_eq!(unique_path(&d, "Rhythm maker"), d.join(slug_file_name("Rhythm maker")));
        std::fs::write(unique_path(&d, "Rhythm maker"), "{}").unwrap();
        let second = unique_path(&d, "Rhythm maker");
        assert!(second.to_string_lossy().ends_with("-2.bionet.json"), "{}", second.display());
        let taken = vec![MyNetwork { path: d.join("a"), title: "My network".into(), modified: None }];
        assert_eq!(fresh_title(&[]), "My network");
        assert_eq!(fresh_title(&taken), "My network 2");
        let now = SystemTime::now();
        assert_eq!(age_text(Some(now), now), "just now");
        assert_eq!(age_text(Some(now - std::time::Duration::from_secs(120)), now), "2 minutes ago");
        assert_eq!(age_text(Some(now - std::time::Duration::from_secs(3 * 86400)), now), "3 days ago");
    }

    #[test]
    fn a_new_network_is_kept_silently_once_it_has_a_part() {
        let d = tmp("autosave");
        let mut a = app_in(&d);
        a.new_my_network(None);
        a.now_s = 1.0;
        tick(&mut a);
        assert!(list(&d.join("docs")).is_empty(), "a blank bench is not kept");
        add_neuron(&mut a);
        assert!(a.dirty());
        tick(&mut a);
        a.now_s = 1.0 + AUTOSAVE_DELAY_S + 0.1;
        tick(&mut a);
        assert!(!a.dirty(), "saved without a dialog");
        assert!(a.pending.is_none() && a.file_window.is_none());
        let nets = list(&d.join("docs"));
        assert_eq!(nets.len(), 1);
        assert_eq!(nets[0].title, "My network");
        assert_eq!(a.doc.path.as_deref(), Some(nets[0].path.as_path()));
        // a second change goes to the same file
        add_neuron(&mut a);
        assert!(a.save_my_network_now());
        assert_eq!(list(&d.join("docs")).len(), 1);
        // New asks nothing now
        a.request(crate::filemenu::PendingAction::New);
        assert!(a.pending.is_none());
    }

    #[test]
    fn templates_open_as_named_copies() {
        let d = tmp("templates");
        let mut a = app_in(&d);
        for t in &TEMPLATES {
            assert!(a.examples.iter().any(|e| e.slug == t.slug && e.doc.is_ok()), "template {} is an example", t.slug);
        }
        a.screen = crate::app::Screen::Home;
        a.new_my_network(Some(&TEMPLATES[1]));
        assert!(a.screen != crate::app::Screen::Home);
        assert!(!a.dirty());
        assert!(!a.model.pops.is_empty());
        let nets = list(&d.join("docs"));
        assert_eq!(nets.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), vec!["Random rain"]);
        // renaming moves the file and keeps one copy
        let p = nets[0].path.clone();
        assert!(a.rename_my_network(&p, "Rain storm"));
        let nets = list(&d.join("docs"));
        assert_eq!(nets.iter().map(|n| n.title.as_str()).collect::<Vec<_>>(), vec!["Rain storm"]);
        assert_eq!(a.doc.title, "Rain storm");
        a.delete_my_network(&nets[0].path);
        assert!(list(&d.join("docs")).is_empty());
    }

    #[test]
    fn files_elsewhere_are_never_saved_silently() {
        let d = tmp("elsewhere");
        let mut a = app_in(&d);
        add_neuron(&mut a);
        a.doc.path = Some(d.join("elsewhere.bionet.json"));
        assert!(!a.save_my_network_now());
        assert!(!d.join("elsewhere.bionet.json").exists());
    }

    #[test]
    fn each_profile_keeps_its_own_folder_and_a_rename_moves_it() {
        let d = tmp("profiles");
        let mut a = app_in(&d);
        a.paths.profile = Some("p1".into());
        a.game.core.profile.nickname = "Me".into();
        a.new_my_network(Some(&TEMPLATES[0]));
        let me = d.join("docs").join(PROFILES_DIR).join("me");
        assert_eq!(list(&me).len(), 1, "kept under My networks/me");
        assert_eq!(owner_of(&me).as_deref(), Some("p1"));
        // a second student on the same computer, also called Me
        a.paths.profile = Some("p2".into());
        tick(&mut a);
        let other = a.my_networks_dir().unwrap();
        assert_ne!(other, me);
        assert!(list(&other).is_empty(), "the other student's folder is empty");
        // back to the first student, who gives a name: the folder follows
        a.paths.profile = Some("p1".into());
        tick(&mut a);
        assert_eq!(a.my_networks_dir().unwrap(), me);
        a.game.core.profile.nickname = "Ada".into();
        a.rename_networks_folder();
        tick(&mut a);
        let ada = a.my_networks_dir().unwrap();
        assert!(ada.ends_with("ada"), "{}", ada.display());
        assert_eq!(list(&ada).len(), 1);
        assert!(a.doc.path.as_ref().is_some_and(|p| p.starts_with(&ada)));
    }

    #[test]
    fn remix_puts_a_copy_of_the_lesson_network_in_my_networks() {
        let d = tmp("remix");
        let mut h = crate::headless::Headless::with_ref();
        h.app.paths = Paths { config: Some(d.join("config")), docs: Some(d.join("docs")), profile: None };
        h.frames(3);
        crate::tutorial::open_lesson(&mut h.app, "p1_1_make_it_fire", None);
        h.frames(3);
        let title = h.app.lesson.as_ref().expect("lesson 1.1 opens").lesson.title.clone();
        let pops = h.app.model.pops.len();
        assert!(h.app.remix_lesson_network());
        assert!(h.app.lesson.is_none() && h.app.model.pops.len() == pops, "the copy is on a free bench");
        let nets = list(&d.join("docs"));
        assert_eq!(nets.len(), 1);
        assert_eq!(nets[0].title, format!("{title} remix"));
        assert_eq!(h.app.doc.path.as_deref(), Some(nets[0].path.as_path()));
    }

    #[test]
    fn an_autosaved_network_comes_back_after_quitting() {
        let d = tmp("restart");
        let mut a = app_in(&d);
        a.new_my_network(None);
        add_neuron(&mut a);
        add_neuron(&mut a);
        a.now_s = 1.0;
        tick(&mut a);
        a.now_s = 1.0 + AUTOSAVE_DELAY_S + 0.1;
        tick(&mut a);
        add_neuron(&mut a); // changed again right before quitting
        a.keep_student_network();
        let paths = a.paths.clone();
        drop(a);
        let mut b = BioNetApp::startup(Box::new(crate::headless::SilentEngine), paths);
        let nets = list(&d.join("docs"));
        assert_eq!(nets.len(), 1, "one network, kept across the restart");
        crate::home::apply(&mut b, crate::home::HomeAction::OpenNetwork(nets[0].path.clone()));
        let pending = b.pending.take();
        if let Some(p) = pending {
            b.perform(p);
        }
        assert_eq!(b.model.pops.len(), 3, "all three neurons are back");
    }
}
