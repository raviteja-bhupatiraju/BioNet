//! User components (`<config>/components/*.bn`): load, merge with the built-in catalog, reload. Owner: WP-D.
use crate::app::BioNetApp;
use crate::catalog::Catalog;
use crate::editor::OpenTarget;
use crate::library::{compile_one, merge_components, ComponentLoadError, UserComponent};
use bionet_core::ir::ComponentIr;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::SystemTime;

/// A `.bn` file BioNet reloads when it changes.
#[derive(Clone, Debug)]
pub struct Watched {
    pub path: PathBuf,
    /// (modified time, length) when last read; None = never read.
    pub stamp: Option<(Option<SystemTime>, u64)>,
    /// The last version that compiled (kept while the file has a mistake).
    pub good: Option<ComponentIr>,
    /// (line, message) of the current mistake.
    pub error: Option<(u32, String)>,
    /// A repository `components/` file: replaces the built-in with the same id.
    pub replaces_builtin: bool,
}

fn stamp(path: &std::path::Path) -> Option<(Option<SystemTime>, u64)> {
    std::fs::metadata(path).ok().map(|m| (m.modified().ok(), m.len()))
}

impl BioNetApp {
    /// Tools > Reload user components (Ctrl+R): look for new files and read every watched file again.
    pub fn reload_user_components(&mut self) {
        self.editor.started = true;
        self.scan_user_components();
        let changed = self.refresh_watched(true);
        let n = self.editor.watched.iter().filter(|w| w.good.is_some()).count();
        let bad = self.editor.watched.iter().filter(|w| w.error.is_some()).count();
        if self.editor.watched.is_empty() {
            self.toast("You have no components of your own yet. Choose Tools > Edit component source to make an editable copy.");
        } else if bad > 0 {
            self.toast(format!("Reloaded your components: {n} work, {bad} with a mistake (see Problems)."));
        } else if !changed {
            self.toast(format!("Reloaded your components ({n}); nothing changed."));
        }
    }

    /// Watch `path` (no-op when already watched).
    pub(crate) fn watch_file(&mut self, path: PathBuf, replaces_builtin: bool) {
        if !self.editor.watched.iter().any(|w| w.path == path) {
            self.editor.watched.push(Watched { path, stamp: None, good: None, error: None, replaces_builtin });
        }
    }

    /// Where `id` is edited, at the line of its current mistake.
    pub(crate) fn watched_target(&self, id: &str) -> Option<OpenTarget> {
        self.editor
            .watched
            .iter()
            .find(|w| w.good.as_ref().is_some_and(|g| g.id == id))
            .map(|w| OpenTarget::File(w.path.clone(), w.error.as_ref().map_or(1, |e| e.0)))
    }

    /// Add new `*.bn` files of the user folder; drop user files that were deleted.
    pub(crate) fn scan_user_components(&mut self) {
        let Some(dir) = self.paths.user_components() else { return };
        let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "bn") && p.is_file()).collect())
            .unwrap_or_default();
        found.sort();
        let before = self.editor.watched.len();
        self.editor.watched.retain(|w| w.replaces_builtin || !w.path.starts_with(&dir) || found.contains(&w.path));
        let removed = self.editor.watched.len() != before;
        for p in found {
            self.watch_file(p, false);
        }
        if removed {
            self.apply_user_catalog();
        }
    }

    /// Read watched files whose modified time or length changed (all with `force`); recompile and merge.
    /// Returns true when the catalog changed.
    pub(crate) fn refresh_watched(&mut self, force: bool) -> bool {
        let mut touched = false;
        let mut notes: Vec<String> = Vec::new();
        for w in &mut self.editor.watched {
            let now = stamp(&w.path);
            if !force && w.stamp.is_some() && now == w.stamp {
                continue;
            }
            let first = w.stamp.is_none();
            w.stamp = now;
            let Ok(src) = std::fs::read_to_string(&w.path) else { continue };
            let file = w.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match compile_one(&src) {
                Ok(ir) => {
                    let was_bad = w.error.take().is_some();
                    if w.good.as_ref() != Some(&ir) || was_bad {
                        if !first {
                            notes.push(format!("Reloaded {file}. Press Build to use the change."));
                        }
                        w.good = Some(ir);
                        touched = true;
                    }
                }
                Err((line, msg)) => {
                    if w.error.as_ref().map(|e| &e.1) != Some(&msg) {
                        let keep = if w.good.is_some() { " BioNet keeps the last working version." } else { "" };
                        notes.push(format!("{file} has a mistake at line {line}.{keep} See Problems."));
                        w.error = Some((line, msg));
                        touched = true;
                    }
                }
            }
        }
        for n in notes {
            self.toast(n);
        }
        if touched {
            self.apply_user_catalog()
        } else {
            false
        }
    }

    /// Rebuild the catalog: built-ins plus the last good version of every watched file. Changed components are
    /// dropped from `loaded` (the next Build sends `LoadComponent` again) and their generated code is rewritten.
    fn apply_user_catalog(&mut self) -> bool {
        let (base, base_errors) = self.editor.base.get_or_insert_with(|| (self.catalog.all().to_vec(), self.catalog_errors.clone())).clone();
        let user: Vec<UserComponent> = self
            .editor
            .watched
            .iter()
            .filter_map(|w| w.good.clone().map(|ir| UserComponent { file: w.path.display().to_string(), ir, replaces_builtin: w.replaces_builtin }))
            .collect();
        let (comps, merge_errs) = merge_components(&base, &user);
        let mut errors = base_errors;
        for w in &self.editor.watched {
            if let Some((_, msg)) = &w.error {
                errors.push(ComponentLoadError { file: w.path.display().to_string(), message: msg.clone() });
            }
        }
        errors.extend(merge_errs);
        let ids: BTreeSet<String> = comps.iter().map(|c| c.id.clone()).chain(self.catalog.all().iter().map(|c| c.id.clone())).collect();
        let changed: Vec<String> = ids.into_iter().filter(|id| self.catalog.get(id) != comps.iter().find(|c| &c.id == id)).collect();
        self.catalog = Catalog::new(comps);
        self.catalog_errors = errors;
        let used: BTreeSet<&str> =
            self.model.pops.values().map(|p| p.component.as_str()).chain(self.model.projs.values().map(|j| j.synapse.as_str())).collect();
        let gen_dir = self.paths.generated();
        for id in &changed {
            self.loaded.remove(id);
            if used.contains(id.as_str()) {
                self.built_hash = None;
            }
            if let Some(dir) = gen_dir.as_ref().filter(|d| d.join(format!("{id}.jl")).is_file()) {
                if let Err(e) = self.write_generated(id, dir) {
                    eprintln!("bionet: {e}");
                }
            }
        }
        !changed.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::app::BioNetApp;
    use crate::storage::Paths;
    use bionet_proto::Command;
    use std::path::PathBuf;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-userlib-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn app_in(d: &std::path::Path) -> BioNetApp {
        let (c, _) = crate::library::load_catalog();
        let mut app = BioNetApp::new(Box::new(crate::headless::SilentEngine), c);
        app.paths = Paths { config: Some(d.to_path_buf()), ..Default::default() };
        app.editor.dev_components = Some(None); // never the repository's components/ in tests
        app.editor.env_override = Some(crate::editor::EditorEnv { setting: "code".into(), ..Default::default() });
        app
    }

    fn bump(p: &std::path::Path, text: &str, secs: u64) {
        std::fs::write(p, text).unwrap();
        let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000 + secs);
        std::fs::File::options().write(true).open(p).unwrap().set_modified(t).unwrap();
    }

    fn loads(cmds: &[Command]) -> Vec<String> {
        cmds.iter().filter_map(|c| if let Command::LoadComponent(ir) = c { Some(ir.id.clone()) } else { None }).collect()
    }

    #[test]
    fn copy_edit_reload_and_rebuild() {
        let d = tmp("reload");
        let mut app = app_in(&d);
        app.editor_poll();
        app.edit_component_source(Some("bionet.lif".into()));
        let path = d.join("components").join("lif.bn");
        assert!(path.is_file());
        assert!(app.catalog.get("user.lif").is_some(), "the copy is in the catalog");
        let (prog, args) = app.editor.last_launch.clone().unwrap();
        assert_eq!(prog, "code");
        assert_eq!(args, vec!["--goto".to_string(), format!("{}:1", path.display())]);
        // use it and build: LoadComponent is sent once
        let id = app.model.add_pop(&app.catalog, "user.lif", egui::Pos2::ZERO).unwrap();
        assert!(loads(&app.do_build()).contains(&"user.lif".to_string()));
        assert!(!loads(&app.do_build()).contains(&"user.lif".to_string()), "already loaded");
        // edit the file: the next poll reloads it and the next build sends LoadComponent again
        let src = std::fs::read_to_string(&path).unwrap();
        let edited = src.replace("param tau_m   : ms = 20", "param tau_m   : ms = 25");
        assert_ne!(src, edited);
        bump(&path, &edited, 10);
        app.now_s += 2.0;
        app.editor_poll();
        let p = app.catalog.get("user.lif").unwrap().params.iter().find(|p| p.name == "tau_m").unwrap().default;
        assert_eq!(p, 25.0);
        assert!(app.built_hash.is_none(), "Build is offered again");
        assert!(loads(&app.do_build()).contains(&"user.lif".to_string()));
        // a syntax error: shown as a problem with the file and line, the old component is kept
        bump(&path, &edited.replace("param tau_m   : ms = 25", "param tau_m   : ms = "), 20);
        app.now_s += 2.0;
        app.editor_poll();
        assert_eq!(app.catalog.get("user.lif").unwrap().params.iter().find(|p| p.name == "tau_m").unwrap().default, 25.0);
        let err = app.catalog_errors.iter().find(|e| e.file.ends_with("lif.bn")).expect("load error");
        assert!(err.message.chars().next().unwrap().is_ascii_digit(), "{}", err.message);
        assert!(app.toasts.iter().any(|(t, _)| t.contains("mistake at line")));
        assert!(app.model.pops.contains_key(&id));
        let problems = crate::problems::check_network(&crate::problems::ProblemCtx {
            model: &app.model,
            catalog: &app.catalog,
            history: &app.history,
            running_or_ran: false,
            built: false,
            engine_name: None,
            load_errors: &app.catalog_errors,
        });
        assert!(problems.iter().any(|p| p.code == "P008" && p.title.contains("lif.bn")));
        // the editor opens the file at the error line
        assert!(matches!(app.watched_target("user.lif"), Some(crate::editor::OpenTarget::File(_, l)) if l > 1));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn user_files_load_at_start_and_duplicates_are_errors() {
        let d = tmp("start");
        let dir = d.join("components");
        std::fs::create_dir_all(&dir).unwrap();
        let (_, src) = crate::library::builtin_source("bionet.lif").unwrap();
        let (_, _, copy) = crate::library::user_copy(&src, "bionet.lif").unwrap();
        std::fs::write(dir.join("a.bn"), &copy).unwrap();
        std::fs::write(dir.join("b.bn"), &copy).unwrap();
        std::fs::write(dir.join("c.bn"), &src).unwrap();
        let mut app = app_in(&d);
        let n = app.catalog.all().len();
        app.editor_poll();
        assert_eq!(app.catalog.all().len(), n + 1);
        let errs: Vec<_> = app.catalog_errors.iter().map(|e| (e.file.rsplit(['/', '\\']).next().unwrap().to_string(), e.message.clone())).collect();
        assert!(errs.contains(&("b.bn".into(), "duplicate component id user.lif".into())), "{errs:?}");
        assert!(errs.contains(&("c.bn".into(), "duplicate component id bionet.lif".into())), "{errs:?}");
        // deleting a file removes it after the next scan
        std::fs::remove_file(dir.join("a.bn")).unwrap();
        app.reload_user_components();
        assert!(app.catalog.get("user.lif").is_some(), "b.bn now provides it");
        assert!(!app.catalog_errors.iter().any(|e| e.file.ends_with("b.bn")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
