//! "Open in VS Code": component sources, generated Julia, the engine folder. Owner: WP-D.
use crate::app::BioNetApp;
use crate::library::ComponentLoadError;
use bionet_core::ir::ComponentIr;
use std::path::{Path, PathBuf};

/// Editor launch state and watched files (`app.editor`).
#[derive(Clone, Debug, Default)]
pub struct EditorState {
    /// User components were scanned once (first `editor_poll`).
    pub(crate) started: bool,
    /// The catalog and its load errors before any user component was merged in.
    pub(crate) base: Option<(Vec<ComponentIr>, Vec<ComponentLoadError>)>,
    /// `.bn` files BioNet reloads when they change.
    pub(crate) watched: Vec<crate::userlib::Watched>,
    pub(crate) last_poll_s: f64,
    /// The last program started (or, in tests, that would have been started): (program, args).
    pub last_launch: Option<(String, Vec<String>)>,
    /// Repository `components/` folder of a developer install. None = not looked for yet; Some(None) = none.
    pub dev_components: Option<Option<PathBuf>>,
    /// Tests: use this instead of the real PATH, LOCALAPPDATA and the editor setting.
    pub env_override: Option<EditorEnv>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Os {
    Windows,
    Mac,
    #[default]
    Linux,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Mac
        } else {
            Os::Linux
        }
    }
}

/// Where to look for VS Code.
#[derive(Clone, Debug, Default)]
pub struct EditorEnv {
    /// `settings.editor_command`; empty = find VS Code automatically.
    pub setting: String,
    pub path_dirs: Vec<PathBuf>,
    pub local_app_data: Option<PathBuf>,
    pub mac_app: PathBuf,
    pub os: Os,
}

pub const MAC_VSCODE: &str = "/Applications/Visual Studio Code.app/Contents/Resources/app/bin/code";

impl EditorEnv {
    pub fn from_env(setting: &str) -> EditorEnv {
        EditorEnv {
            setting: setting.trim().to_string(),
            path_dirs: std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default(),
            local_app_data: std::env::var_os("LOCALAPPDATA").filter(|s| !s.is_empty()).map(PathBuf::from),
            mac_app: PathBuf::from(MAC_VSCODE),
            os: Os::current(),
        }
    }
}

/// The VS Code launcher: the setting if set; `code` (`code.cmd` on Windows) on PATH; then
/// `%LOCALAPPDATA%\Programs\Microsoft VS Code\bin\code.cmd` (Windows); then the macOS app bundle. None = not found.
pub fn find_vscode(env: &EditorEnv) -> Option<PathBuf> {
    if !env.setting.is_empty() {
        return Some(PathBuf::from(&env.setting));
    }
    let exe = if env.os == Os::Windows { "code.cmd" } else { "code" };
    if let Some(p) = env.path_dirs.iter().map(|d| d.join(exe)).find(|p| p.is_file()) {
        return Some(p);
    }
    if env.os == Os::Windows {
        if let Some(p) = env.local_app_data.as_ref().map(|l| l.join("Programs").join("Microsoft VS Code").join("bin").join("code.cmd")) {
            if p.is_file() {
                return Some(p);
            }
        }
    }
    (env.os == Os::Mac && env.mac_app.is_file()).then(|| env.mac_app.clone())
}

/// What to open.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenTarget {
    /// A file at a line (1-based).
    File(PathBuf, u32),
    /// A folder, in a new window.
    Folder(PathBuf),
}

impl OpenTarget {
    pub fn path(&self) -> &Path {
        match self {
            OpenTarget::File(p, _) | OpenTarget::Folder(p) => p,
        }
    }
}

/// (program, args). Files: `--goto file:line`; folders: `-n folder`. A Windows `.cmd` launcher is started directly:
/// Rust's `Command` runs `.cmd`/`.bat` files through `cmd.exe /c` with correct quoting, which a hand-built
/// `cmd /C` line gets wrong for paths with spaces (such as `Microsoft VS Code`).
pub fn command_line(program: &Path, target: &OpenTarget, _os: Os) -> (String, Vec<String>) {
    let args: Vec<String> = match target {
        OpenTarget::File(p, line) => vec!["--goto".into(), format!("{}:{}", p.display(), (*line).max(1))],
        OpenTarget::Folder(p) => vec!["-n".into(), p.display().to_string()],
    };
    (program.display().to_string(), args)
}

fn spawn(program: &str, args: &[String]) -> Result<(), String> {
    if cfg!(test) {
        return Ok(());
    }
    let mut cmd = std::process::Command::new(program);
    cmd.args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: no console flash for code.cmd
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Components the engines run with their own native code; their `.bn` file only gives parameters and ports.
pub const NATIVE_IDS: &[&str] =
    &["bionet.lif", "bionet.poisson", "bionet.exp_cond", "bionet.exp_cond_stdp", "bionet.cable", "bionet.cable_passive", "bionet.cable_hh"];

/// True for a native-code component whose copy could not run: the Julia engine loads user components only through
/// the code generator, and only for neurons, inputs, synapses and plasticity rules. Such built-ins open read-only.
/// (Computed once per id; only the few `NATIVE_IDS` are ever checked.)
pub fn copy_blocked(ir: &ComponentIr) -> bool {
    use bionet_core::ir::Kind;
    if !NATIVE_IDS.contains(&ir.id.as_str()) {
        return false;
    }
    static CACHE: std::sync::Mutex<Vec<(String, bool)>> = std::sync::Mutex::new(Vec::new());
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, b)) = cache.iter().find(|(id, _)| *id == ir.id) {
        return *b;
    }
    let blocked = ir.id.starts_with("bionet.cable")
        || !matches!(ir.kind, Kind::Neuron | Kind::Input | Kind::Synapse | Kind::Plasticity)
        || bionet_codegen_julia::generate(ir, &bionet_codegen_julia::GenOpts::default()).is_err();
    cache.push((ir.id.clone(), blocked));
    blocked
}

/// Shown when a native-code built-in is opened read-only.
pub const NATIVE_READ_ONLY_TEXT: &str = "This component runs as the engine's own native code, so it cannot be copied as your own component. Its source opened read-only, for reading.";

/// The header written above generated Julia code.
pub fn generated_header(ir: &ComponentIr) -> String {
    let mut h = format!(
        "# Generated by BioNet from component {} ({}). This file is regenerated: edits here are ignored.\n\
         # To change the model, edit the component's .bn source (Tools > Edit component source in VS Code).\n",
        ir.id, ir.name
    );
    if NATIVE_IDS.contains(&ir.id.as_str()) {
        h.push_str("# Note: the engine runs its own built-in code for this component; this is what the generator would make.\n");
    }
    h.push('\n');
    h
}

/// Header plus `bionet_codegen_julia::generate` output.
pub fn generated_file_text(ir: &ComponentIr) -> Result<String, String> {
    let m = bionet_codegen_julia::generate(ir, &bionet_codegen_julia::GenOpts::default()).map_err(|e| e.to_string())?;
    Ok(generated_header(ir) + &m.source)
}

/// The first candidate root that has `engine-julia/src/main.jl`.
pub fn engine_folder() -> Option<PathBuf> {
    crate::guide::roots().into_iter().map(|r| r.join("engine-julia")).find(|e| e.join("src").join("main.jl").is_file())
}

/// A source checkout's `components/` folder (developer install): the root also has `Cargo.toml` and `crates/`.
pub fn repo_components() -> Option<PathBuf> {
    crate::guide::roots()
        .into_iter()
        .find(|r| r.join("Cargo.toml").is_file() && r.join("crates").is_dir() && r.join("components").is_dir())
        .map(|r| r.join("components"))
}

impl BioNetApp {
    /// Called once per frame in `frame`: the first call loads user components, then watched files are checked
    /// about once a second.
    pub(crate) fn editor_poll(&mut self) {
        if !self.editor.started {
            self.editor.started = true;
            self.scan_user_components();
            self.refresh_watched(false);
            self.editor.last_poll_s = self.now_s;
            return;
        }
        if self.editor.watched.is_empty() && self.paths.user_components().is_none() {
            return;
        }
        if self.now_s - self.editor.last_poll_s >= 1.0 || self.now_s < self.editor.last_poll_s {
            self.editor.last_poll_s = self.now_s;
            self.scan_user_components();
            self.refresh_watched(false);
        }
    }

    /// Open `target` in VS Code, or with the system's default program when VS Code is not found.
    pub fn open_in_editor(&mut self, target: OpenTarget) -> bool {
        let env = self.editor.env_override.clone().unwrap_or_else(|| EditorEnv::from_env(&self.settings.editor_command));
        match find_vscode(&env) {
            Some(prog) => {
                let (p, a) = command_line(&prog, &target, env.os);
                let r = spawn(&p, &a);
                self.editor.last_launch = Some((p, a));
                match r {
                    Ok(()) => true,
                    Err(e) => {
                        self.toast(format!("Could not start VS Code ({e}). Check the editor setting in Settings."));
                        false
                    }
                }
            }
            None => {
                self.editor.last_launch = None;
                match crate::guide::open_in_os(target.path()) {
                    Ok(()) => {
                        self.toast("VS Code was not found, so the file opened with your system's default program.");
                        true
                    }
                    Err(e) => {
                        self.toast(format!("VS Code was not found and the file could not be opened ({e}): {}", target.path().display()));
                        false
                    }
                }
            }
        }
    }

    /// The component of the selected population (or the synapse of the selected projection).
    fn selected_component(&self) -> Option<String> {
        if let Some(p) = self.selection.single_pop().and_then(|p| self.model.pops.get(&p)) {
            return Some(p.component.clone());
        }
        self.selection.single_proj().and_then(|j| self.model.projs.get(&j)).map(|j| j.synapse.clone())
    }

    fn component_or_hint(&mut self, id: Option<String>, what: &str) -> Option<String> {
        let id = id.or_else(|| self.selected_component());
        if id.is_none() {
            self.toast(format!("Select a group or a link on the canvas first, then choose {what}."));
        }
        id
    }

    /// Tools > Edit component source in VS Code; Inspector "Edit source" (`InspectorEdit::OpenSource`).
    /// `None` = the component of the selected population. A user component opens directly; a built-in opens the
    /// repository file in a developer install, otherwise BioNet makes an editable copy first.
    pub fn edit_component_source(&mut self, id: Option<String>) {
        let Some(id) = self.component_or_hint(id, "Edit component source") else { return };
        if let Some(target) = self.watched_target(&id) {
            self.open_in_editor(target);
            return;
        }
        let Some((file, src)) = crate::library::builtin_source(&id) else {
            self.toast(format!("BioNet has no source file for {id}."));
            return;
        };
        if self.editor.dev_components.is_none() {
            self.editor.dev_components = Some(repo_components());
        }
        if let Some(path) = self.editor.dev_components.clone().flatten().map(|d| d.join(&file)).filter(|p| p.is_file()) {
            self.watch_file(path.clone(), true);
            if self.open_in_editor(OpenTarget::File(path, 1)) {
                self.toast(format!("Opened {file} from the source folder. Save it and BioNet reloads it; press Build to use it."));
            }
            return;
        }
        if self.catalog.get(&id).is_some_and(copy_blocked) {
            match self.write_read_only_source(&file, &src) {
                Ok(path) => {
                    if self.open_in_editor(OpenTarget::File(path, 1)) {
                        self.toast(NATIVE_READ_ONLY_TEXT);
                    }
                }
                Err(e) => self.toast(e),
            }
            return;
        }
        let Some(dir) = self.paths.user_components() else {
            self.toast("BioNet has no settings folder here, so it cannot save an editable copy.");
            return;
        };
        let Some((name, new_id, copy)) = crate::library::user_copy(&src, &id) else {
            self.toast(format!("BioNet could not make a copy of {id}."));
            return;
        };
        let path = dir.join(format!("{name}.bn"));
        let existed = path.is_file();
        if !existed {
            if let Err(e) = crate::storage::write_atomic(&path, copy.as_bytes()) {
                self.toast(format!("Could not save the copy {}: {e}", path.display()));
                return;
            }
        }
        self.watch_file(path.clone(), false);
        self.refresh_watched(false);
        let shown = crate::palette::display_name(&format!("my_{name}"));
        if self.open_in_editor(OpenTarget::File(path, 1)) {
            if existed {
                self.toast(format!("Opened your copy \"{shown}\" ({new_id}). Built-in components stay as they are."));
            } else {
                self.toast(format!(
                    "Made an editable copy \"{shown}\" ({new_id}). Put it on the canvas from Components; save in VS Code and press Build to use your change."
                ));
            }
        }
    }

    /// Tools > Show generated Julia code: writes `<config>/generated/<id>.jl` and opens it.
    pub fn show_generated_julia(&mut self, id: Option<String>) {
        let Some(id) = self.component_or_hint(id, "Show generated Julia code") else { return };
        let Some(dir) = self.paths.generated() else {
            self.toast("BioNet has no settings folder here, so it cannot write the generated code.");
            return;
        };
        match self.write_generated(&id, &dir) {
            Ok(path) => {
                self.open_in_editor(OpenTarget::File(path, 1));
            }
            Err(e) => self.toast(e),
        }
    }

    /// Write the generated Julia code of `id` to `<dir>/<id>.jl`.
    pub(crate) fn write_generated(&self, id: &str, dir: &Path) -> Result<PathBuf, String> {
        let ir = self.catalog.get(id).ok_or_else(|| format!("Unknown component {id}."))?;
        let text = generated_file_text(ir).map_err(|e| format!("BioNet cannot make Julia code for {}: {e}", ir.name))?;
        let path = dir.join(format!("{id}.jl"));
        crate::storage::write_atomic(&path, text.as_bytes()).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        Ok(path)
    }

    /// A read-only copy of a built-in source at `<config>/generated/source/<file>` (never watched or loaded).
    pub(crate) fn write_read_only_source(&self, file: &str, src: &str) -> Result<PathBuf, String> {
        let dir = self.paths.generated().ok_or("BioNet has no settings folder here, so it cannot show the source.")?.join("source");
        let path = dir.join(file);
        let text = format!("// Read-only: the source of a built-in component that runs as the engine's own native code.\n// Edits here are ignored.\n{src}");
        if let Ok(m) = std::fs::metadata(&path) {
            let mut perm = m.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            perm.set_readonly(false);
            let _ = std::fs::set_permissions(&path, perm);
        }
        crate::storage::write_atomic(&path, text.as_bytes()).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        if let Ok(m) = std::fs::metadata(&path) {
            let mut perm = m.permissions();
            perm.set_readonly(true);
            let _ = std::fs::set_permissions(&path, perm);
        }
        Ok(path)
    }

    /// Tools > Open engine folder in VS Code.
    pub fn open_engine_folder(&mut self) {
        match engine_folder() {
            Some(dir) => {
                if self.open_in_editor(OpenTarget::Folder(dir)) {
                    self.toast("Opened the engine folder. Changes to the Julia files apply after you restart BioNet.");
                }
            }
            None => self.toast("The engine folder (engine-julia) was not found next to BioNet."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bionet-editor-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn env(os: Os) -> EditorEnv {
        EditorEnv { setting: String::new(), path_dirs: vec![], local_app_data: None, mac_app: PathBuf::from("/no/such/code"), os }
    }

    #[test]
    fn finds_vscode_on_path_localappdata_setting_or_none() {
        let d = tmp("find");
        let bin = d.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("code"), "").unwrap();
        std::fs::write(bin.join("code.cmd"), "").unwrap();
        let mut e = env(Os::Linux);
        assert_eq!(find_vscode(&e), None);
        e.path_dirs = vec![d.join("empty"), bin.clone()];
        assert_eq!(find_vscode(&e), Some(bin.join("code")));
        let mut w = env(Os::Windows);
        w.path_dirs = vec![bin.clone()];
        assert_eq!(find_vscode(&w), Some(bin.join("code.cmd")));
        // LOCALAPPDATA fallback (Windows only)
        let lad = d.join("lad");
        let vs = lad.join("Programs").join("Microsoft VS Code").join("bin");
        std::fs::create_dir_all(&vs).unwrap();
        std::fs::write(vs.join("code.cmd"), "").unwrap();
        let mut w = env(Os::Windows);
        w.local_app_data = Some(lad.clone());
        assert_eq!(find_vscode(&w), Some(vs.join("code.cmd")));
        let mut l = env(Os::Linux);
        l.local_app_data = Some(lad);
        assert_eq!(find_vscode(&l), None);
        // macOS app bundle
        let mut m = env(Os::Mac);
        m.mac_app = bin.join("code");
        assert_eq!(find_vscode(&m), Some(bin.join("code")));
        // the setting wins
        let mut s = env(Os::Linux);
        s.path_dirs = vec![bin];
        s.setting = "/opt/codium/bin/codium".into();
        assert_eq!(find_vscode(&s), Some(PathBuf::from("/opt/codium/bin/codium")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn command_line_per_os() {
        let f = OpenTarget::File(PathBuf::from("/c/components/lif.bn"), 12);
        let dir = OpenTarget::Folder(PathBuf::from("/r/engine-julia"));
        assert_eq!(command_line(Path::new("/usr/bin/code"), &f, Os::Linux), ("/usr/bin/code".into(), vec!["--goto".into(), "/c/components/lif.bn:12".into()]));
        assert_eq!(command_line(Path::new(MAC_VSCODE), &dir, Os::Mac), (MAC_VSCODE.into(), vec!["-n".into(), "/r/engine-julia".into()]));
        let (p, a) = command_line(Path::new("C:/VS Code/bin/code.cmd"), &f, Os::Windows);
        assert_eq!(p, "C:/VS Code/bin/code.cmd");
        assert_eq!(a, vec!["--goto".to_string(), "/c/components/lif.bn:12".into()]);
        let (p, a) = command_line(Path::new("C:/tools/codium.exe"), &OpenTarget::File(PathBuf::from("x.bn"), 0), Os::Windows);
        assert_eq!((p.as_str(), a), ("C:/tools/codium.exe", vec!["--goto".to_string(), "x.bn:1".into()]));
    }

    #[test]
    fn no_editor_falls_back_to_the_os_handler() {
        let mut app = crate::app::BioNetApp::new(Box::new(crate::headless::SilentEngine), crate::catalog::Catalog::builtin());
        app.editor.env_override = Some(env(Os::Linux));
        assert!(app.open_in_editor(OpenTarget::File(PathBuf::from("/x/a.bn"), 3)));
        assert_eq!(app.editor.last_launch, None, "nothing started: the OS handler opened it");
        assert!(app.toasts.iter().any(|(t, _)| t.contains("VS Code was not found")));
        // the setting override names the program
        let mut e = env(Os::Linux);
        e.setting = "my-editor".into();
        app.editor.env_override = Some(e);
        assert!(app.open_in_editor(OpenTarget::Folder(PathBuf::from("/r/engine-julia"))));
        assert_eq!(app.editor.last_launch, Some(("my-editor".into(), vec!["-n".into(), "/r/engine-julia".into()])));
    }

    #[test]
    fn generated_file_is_generate_output_plus_header() {
        let (c, _) = crate::library::load_catalog();
        let ir = c.all().iter().find(|ir| bionet_codegen_julia::generate(ir, &Default::default()).is_ok() && !NATIVE_IDS.contains(&ir.id.as_str())).unwrap();
        let src = bionet_codegen_julia::generate(ir, &Default::default()).unwrap().source;
        let text = generated_file_text(ir).unwrap();
        assert_eq!(text, generated_header(ir) + &src);
        assert!(text.starts_with("# Generated by BioNet") && text.contains("edits here are ignored"));
        // written to <config>/generated/<id>.jl
        let d = tmp("gen");
        let app = crate::app::BioNetApp::new(Box::new(crate::headless::SilentEngine), crate::catalog::Catalog::new(c.all().to_vec()));
        let p = app.write_generated(&ir.id, &d.join("generated")).unwrap();
        assert_eq!(p, d.join("generated").join(format!("{}.jl", ir.id)));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), text);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn native_components_open_read_only_instead_of_a_copy() {
        let (c, _) = crate::library::load_catalog();
        let cable = c.all().iter().find(|ir| ir.id.starts_with("bionet.cable")).expect("a cable built-in").clone();
        assert!(copy_blocked(&cable));
        assert!(!copy_blocked(c.get("bionet.exp_curr").or_else(|| c.all().iter().find(|i| !NATIVE_IDS.contains(&i.id.as_str()))).unwrap()));
        let d = tmp("native");
        let mut app = crate::app::BioNetApp::new(Box::new(crate::headless::SilentEngine), crate::catalog::Catalog::new(c.all().to_vec()));
        app.paths = crate::storage::Paths { config: Some(d.clone()), ..Default::default() };
        app.editor.dev_components = Some(None);
        app.editor.env_override = Some(EditorEnv { setting: "code".into(), ..Default::default() });
        app.edit_component_source(Some(cable.id.clone()));
        assert!(!d.join("components").exists(), "no user copy");
        assert!(app.catalog.all().iter().all(|i| !i.id.starts_with("user.")));
        assert!(app.editor.watched.is_empty(), "read-only source is not watched");
        let (_, args) = app.editor.last_launch.clone().unwrap();
        let shown = args[1].trim_end_matches(":1").to_string();
        assert!(shown.contains("generated") && shown.ends_with(".bn"), "{shown}");
        assert!(std::fs::metadata(&shown).unwrap().permissions().readonly());
        assert!(app.toasts.iter().any(|(t, _)| t == NATIVE_READ_ONLY_TEXT));
        // opening it again overwrites the read-only file without error
        app.edit_component_source(Some(cable.id.clone()));
        assert!(app.editor.last_launch.is_some());
        let _ = std::fs::remove_dir_all(&d);
    }
}
