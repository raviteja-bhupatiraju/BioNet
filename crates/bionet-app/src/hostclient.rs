//! Engine selection helpers: the bionet-host adapter (feature `julia`) and the fallback wrapper that switches to
//! the in-process built-in engine when the real engine cannot run.
use crate::engine::EngineClient;
use bionet_proto::{Command, Event};
use std::collections::VecDeque;

/// Generic fallback reason (the engine window's Details before a reason is known, `--engine ref` starts).
pub const FALLBACK_TEXT: &str = "BioNet is using its built-in engine. It runs the leaky integrate-and-fire neuron, random spike inputs and the standard synapses; the greyed-out components need the full engine (Julia).";
/// No `engine-julia` folder was found next to the app, in $BIONET_ROOT or above the current folder.
pub const NO_ENGINE_FOLDER_TEXT: &str =
    "The full engine's files (the engine-julia folder) were not found next to BioNet, so BioNet is using its built-in engine. Reinstall BioNet with the standard installer to get the full engine.";
/// The handshake timed out.
pub const TIMEOUT_TEXT: &str = "The full engine did not start within a minute, so BioNet is using its built-in engine. Restart BioNet to try the full engine again.";
/// The student pressed "Use the built-in engine now".
pub const ASKED_TEXT: &str = "BioNet is using its built-in engine, as you asked. Restart BioNet to use the full engine again.";

/// True for every fallback message and notice: they all contain "BioNet is using its built-in engine".
pub fn is_fallback_text(text: &str) -> bool {
    text.contains("BioNet is using its built-in engine")
}

/// The fallback message for a fatal error of the Julia engine: Julia itself missing, or the engine stopping.
pub fn stopped_text(message: &str) -> String {
    if message.starts_with("cannot start engine program") {
        format!("Julia was not found on this computer ({message}), so BioNet is using its built-in engine. Install BioNet with the standard installer, which includes Julia, or see Help > Student guide.")
    } else {
        format!("The Julia engine stopped ({message}), so BioNet is using its built-in engine. Restart BioNet to try the full engine again.")
    }
}

/// What the full engine calls itself in its `Ready` (engine-julia/src/BioNetEngine.jl).
pub const FULL_ENGINE_NAME: &str = "bionet-julia";

/// The toast that stays until the student closes it when the built-in engine takes over (A1). The raw reason
/// (`FALLBACK_TEXT`, `TIMEOUT_TEXT`, ... ) goes to the engine window's Details, not to the toast.
pub const FALLBACK_NOTICE: &str = "The full engine (Julia) is not running, so BioNet is using its built-in engine. Simple neurons work; some components are greyed out until the full engine runs.";
/// The same after "Use the built-in engine now".
pub const ASKED_NOTICE: &str = "BioNet is using its built-in engine, as you asked. Simple neurons work; some components are greyed out until you restart BioNet with the full engine.";

/// The notice for a fallback reason.
pub fn fallback_notice(reason: &str) -> &'static str {
    if reason.contains("as you asked") {
        ASKED_NOTICE
    } else {
        FALLBACK_NOTICE
    }
}

/// The `BIONET_BACKEND` value for the engine process from the backend setting. A non-empty `BIONET_BACKEND` in
/// BioNet's own environment wins (the child inherits it), and `Auto` adds nothing.
pub fn backend_env(backend: crate::settings::Backend, inherited: Option<&str>) -> Option<(String, String)> {
    if inherited.is_some_and(|v| !v.trim().is_empty()) {
        return None;
    }
    backend.env_value().map(|v| ("BIONET_BACKEND".to_string(), v.to_string()))
}

/// [`backend_env`] for the settings saved on disk and the current environment.
pub fn backend_env_from_settings() -> Option<(String, String)> {
    let paths = crate::storage::Paths::from_env();
    let settings: crate::settings::Settings = crate::storage::read_json(paths.settings().as_deref());
    backend_env(settings.backend, std::env::var("BIONET_BACKEND").ok().as_deref())
}

#[cfg(feature = "julia")]
pub use julia::{bundled_julia, installed_julia, locate_engine_root, newest_julia_in, HostAdapter};

#[cfg(feature = "julia")]
mod julia {
    use super::*;
    use bionet_host::{ConnState, HostEvent};

    /// Adapter from bionet-host's client to the app's `EngineClient` (docs/plans/app.md section 17).
    pub struct HostAdapter {
        inner: Box<dyn bionet_host::EngineClient>,
        pending: VecDeque<Event>,
        announced_ready: bool,
    }

    impl HostAdapter {
        pub fn new(inner: Box<dyn bionet_host::EngineClient>) -> Self {
            HostAdapter { inner, pending: VecDeque::new(), announced_ready: false }
        }

        /// Spawn the Julia engine in `root` (the folder that contains `engine-julia/`).
        pub fn spawn_julia(root: &std::path::Path) -> Self {
            let mut cmd = bionet_host::EngineCommand::julia_default(root);
            // the installer's bundled runtime ({app}\julia) when BIONET_JULIA does not name another one (P1-3)
            if std::env::var_os("BIONET_JULIA").is_none_or(|v| v.is_empty()) {
                if let Some(j) = bundled_julia(root).or_else(installed_julia) {
                    cmd.program = j.to_string_lossy().into_owned();
                }
            }
            // the backend chosen in Settings, applied at engine start
            cmd.env.extend(backend_env_from_settings());
            let cfg = bionet_host::HostConfig::new(cmd);
            HostAdapter::new(Box::new(bionet_host::ProcessClient::spawn(cfg)))
        }

        fn ready_event(&mut self) -> Option<Event> {
            let info = self.inner.engine_info()?;
            self.announced_ready = true;
            Some(Event::Ready { protocol: info.protocol, engine: info.engine, engine_version: info.engine_version })
        }
    }

    impl EngineClient for HostAdapter {
        fn wants_hello(&self) -> bool {
            false
        }
        fn send(&mut self, cmd: Command) {
            if matches!(cmd, Command::Hello { .. }) {
                return;
            }
            if let Err(e) = self.inner.send(cmd) {
                self.pending.push_back(Event::Error { code: "host_send".into(), message: e.to_string() });
            }
        }
        fn try_recv(&mut self) -> Option<Event> {
            loop {
                if let Some(e) = self.pending.pop_front() {
                    return Some(e);
                }
                if !self.announced_ready {
                    if let Some(e) = self.ready_event() {
                        return Some(e);
                    }
                }
                match self.inner.try_recv()? {
                    HostEvent::Engine(ev) => return Some(ev),
                    HostEvent::State(ConnState::Ready) => {
                        if let Some(e) = self.ready_event() {
                            return Some(e);
                        }
                    }
                    HostEvent::EngineLost(e) => {
                        self.announced_ready = false;
                        return Some(Event::Error { code: "fatal".into(), message: e.to_string() });
                    }
                    HostEvent::Failed(e) => return Some(Event::Error { code: "fatal".into(), message: e.to_string() }),
                    HostEvent::Warning(w) => eprintln!("engine warning: {w}"),
                    HostEvent::Log { stream, line, .. } => eprintln!("[engine {stream:?}] {line}"),
                    HostEvent::State(_) | HostEvent::Restarted { .. } => {}
                }
            }
        }
    }

    /// The Julia runtime the installer bundles next to the app: `<root>/julia/bin/julia(.exe)`.
    pub fn bundled_julia(root: &std::path::Path) -> Option<std::path::PathBuf> {
        let p = root.join("julia").join("bin").join(format!("julia{}", std::env::consts::EXE_SUFFIX));
        p.is_file().then_some(p)
    }

    /// A Julia that winget or the official installer put in a per-user or per-machine folder, used only when `julia` is
    /// not on this process's PATH (a program started by the installer, right after Julia was installed, still has the
    /// old PATH). The newest version wins.
    pub fn installed_julia() -> Option<std::path::PathBuf> {
        if on_path("julia") {
            return None;
        }
        let dirs: Vec<std::path::PathBuf> =
            ["LOCALAPPDATA", "ProgramFiles"].iter().filter_map(std::env::var_os).map(|b| std::path::Path::new(&b).join("Programs")).chain(std::env::var_os("ProgramFiles").map(std::path::PathBuf::from)).collect();
        newest_julia_in(&dirs)
    }

    fn on_path(prog: &str) -> bool {
        let exe = format!("{prog}{}", std::env::consts::EXE_SUFFIX);
        std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(&exe).is_file()))
    }

    /// `<dir>/Julia-<version>/bin/julia(.exe)` with the highest version, over all `dirs`.
    pub fn newest_julia_in(dirs: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
        let key = |name: &str| -> Option<Vec<u32>> { name.strip_prefix("Julia-")?.split('.').map(|n| n.parse().ok()).collect() };
        dirs.iter()
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .flatten()
            .filter_map(|e| {
                let exe = e.path().join("bin").join(format!("julia{}", std::env::consts::EXE_SUFFIX));
                Some((key(&e.file_name().to_string_lossy())?, exe)).filter(|(_, x)| x.is_file())
            })
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, x)| x)
    }

    /// The folder that contains `engine-julia/src/main.jl`: $BIONET_ROOT, then each folder of
    /// [`crate::guide::search_starts`] (the executable's folder, a macOS bundle's `Contents/Resources`, the current
    /// folder) and its parents.
    pub fn locate_engine_root() -> Option<std::path::PathBuf> {
        let ok = |p: &std::path::Path| p.join("engine-julia").join("src").join("main.jl").is_file();
        if let Some(r) = std::env::var_os("BIONET_ROOT").map(std::path::PathBuf::from) {
            if ok(&r) {
                return Some(r);
            }
        }
        for s in crate::guide::search_starts() {
            let mut cur = Some(s.as_path());
            while let Some(d) = cur {
                if ok(d) {
                    return Some(d.to_path_buf());
                }
                cur = d.parent();
            }
        }
        None
    }
}

/// How long the primary engine may take to answer at all before the fallback takes over (P2-20).
pub const HANDSHAKE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(60);
/// Seconds after start from which the app offers "Use the built-in engine now" while the engine is still starting.
pub const FALLBACK_OFFER_S: f64 = 8.0;
/// Label of that button.
pub const USE_PRACTICE_NOW: &str = "Use the built-in engine now";

/// Wraps a primary engine (may be absent) and a fallback; a fatal error of the primary, no primary at all, or a primary
/// that does not answer within the handshake timeout switches to the fallback once, announced by an `engine_fallback`
/// event. `fall_back_now` switches on request.
///
/// A primary that was only slow keeps starting in the background; once it is ready, `switch_to_full` makes it the
/// engine (the app calls it between runs). The built-in engine is kept as the spare should the full one stop.
///
/// With the full engine ready, `use_builtin` runs the built-in engine and keeps the full one waiting, warm, so the
/// app can pick the engine per lesson (fix6): `switch_to_full` brings it back.
pub struct FallbackClient {
    primary: Option<Box<dyn EngineClient>>,
    make_fallback: Option<Box<dyn FnOnce() -> Box<dyn EngineClient>>>,
    active: Option<Box<dyn EngineClient>>,
    queue: VecDeque<Event>,
    started: std::time::Instant,
    timeout: std::time::Duration,
    answered: bool,
    warming: Option<Box<dyn EngineClient>>,
    warm_ready: Option<Event>,
    spare: Option<Box<dyn EngineClient>>,
    /// The full engine's `Ready` while it is the engine (kept for parking it with `use_builtin`).
    full_ready: Option<Event>,
}

impl FallbackClient {
    pub fn new(primary: Option<Box<dyn EngineClient>>, make_fallback: Box<dyn FnOnce() -> Box<dyn EngineClient>>) -> Self {
        FallbackClient {
            primary,
            make_fallback: Some(make_fallback),
            active: None,
            queue: VecDeque::new(),
            started: std::time::Instant::now(),
            timeout: HANDSHAKE_TIMEOUT,
            answered: false,
            warming: None,
            warm_ready: None,
            spare: None,
            full_ready: None,
        }
    }

    /// The same with another handshake timeout (tests).
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Switch to the fallback; `keep_warming`: the primary was only slow, so it goes on starting.
    fn switch(&mut self, message: String, keep_warming: bool) {
        self.full_ready = None;
        let primary = self.primary.take();
        if keep_warming {
            self.warming = primary;
        }
        if let Some(make) = self.make_fallback.take() {
            let mut fb = make();
            if fb.wants_hello() {
                fb.send(Command::Hello { protocol: bionet_proto::PROTOCOL_VERSION });
            }
            self.active = Some(fb);
            self.queue.push_back(Event::Error { code: "engine_fallback".into(), message });
        }
    }

    /// Read the warming primary until it is ready (its Ready is kept for the switch) or stops.
    fn poll_warming(&mut self) {
        if self.warm_ready.is_some() {
            return;
        }
        let Some(w) = self.warming.as_mut() else { return };
        while let Some(ev) = w.try_recv() {
            match ev {
                Event::Ready { .. } => {
                    self.warm_ready = Some(ev);
                    return;
                }
                Event::Error { code, .. } if code == "fatal" => {
                    self.warming = None;
                    return;
                }
                _ => {}
            }
        }
    }

    /// The full engine, switched to after a fallback, stopped: back to the spare built-in engine.
    fn back_to_spare(&mut self, message: &str) -> Option<Event> {
        let mut fb = self.spare.take()?;
        self.full_ready = None;
        if fb.wants_hello() {
            fb.send(Command::Hello { protocol: bionet_proto::PROTOCOL_VERSION });
        }
        self.active = Some(fb);
        Some(Event::Error { code: "engine_fallback".into(), message: stopped_text(message) })
    }
}

impl EngineClient for FallbackClient {
    fn full_engine_waiting(&self) -> bool {
        self.warm_ready.is_some()
    }
    fn switch_to_full(&mut self) {
        if let (Some(full), Some(ready)) = (self.warming.take(), self.warm_ready.take()) {
            self.spare = self.active.replace(full);
            self.full_ready = Some(ready.clone());
            self.queue.push_back(ready);
        }
    }
    fn use_builtin(&mut self) -> bool {
        let Some(ready) = self.full_ready.take() else { return false };
        let Some(mut builtin) = self.spare.take().or_else(|| self.make_fallback.take().map(|make| make())) else {
            self.full_ready = Some(ready);
            return false;
        };
        if builtin.wants_hello() {
            builtin.send(Command::Hello { protocol: bionet_proto::PROTOCOL_VERSION });
        }
        self.warming = self.active.replace(builtin).or_else(|| self.primary.take());
        self.warm_ready = Some(ready);
        true
    }
    fn wants_hello(&self) -> bool {
        self.primary.as_ref().is_some_and(|p| p.wants_hello())
    }
    fn can_fall_back(&self) -> bool {
        self.primary.is_some() && self.active.is_none() && self.make_fallback.is_some()
    }
    fn fall_back_now(&mut self) {
        if self.can_fall_back() {
            self.switch(ASKED_TEXT.into(), true);
        }
    }
    fn send(&mut self, cmd: Command) {
        if let Some(a) = self.active.as_mut() {
            if !matches!(cmd, Command::Hello { .. }) {
                a.send(cmd);
            }
        } else if let Some(p) = self.primary.as_mut() {
            p.send(cmd);
        }
    }
    fn try_recv(&mut self) -> Option<Event> {
        if self.primary.is_none() && self.active.is_none() {
            self.switch(NO_ENGINE_FOLDER_TEXT.to_string(), false);
        }
        if self.active.is_none() && !self.answered && self.started.elapsed() >= self.timeout {
            eprintln!("bionet: the Julia engine did not answer within {} s, switching to the built-in engine", self.timeout.as_secs());
            self.switch(TIMEOUT_TEXT.into(), true);
        }
        self.poll_warming();
        if let Some(e) = self.queue.pop_front() {
            return Some(e);
        }
        if let Some(a) = self.active.as_mut() {
            let ev = a.try_recv()?;
            if let Event::Error { code, message } = &ev {
                if code == "fatal" && self.spare.is_some() {
                    eprintln!("bionet: Julia engine failed, switching back to the built-in engine: {message}");
                    let m = message.clone();
                    return self.back_to_spare(&m);
                }
            }
            return Some(ev);
        }
        let ev = self.primary.as_mut()?.try_recv()?;
        self.answered = true;
        if matches!(ev, Event::Ready { .. }) {
            self.full_ready = Some(ev.clone());
        }
        if let Event::Error { code, message } = &ev {
            if code == "fatal" {
                eprintln!("bionet: Julia engine failed, switching to the built-in engine: {message}");
            }
        }
        if let Event::Error { code, message } = &ev {
            if code == "fatal" {
                let m = stopped_text(message);
                self.switch(m, false);
                return self.queue.pop_front();
            }
        }
        Some(ev)
    }
}

#[cfg(all(test, feature = "mock"))]
pub(crate) mod tests {
    use super::*;
    use crate::mock::ManualClock;

    const REF: &str = crate::refclient::REF_ENGINE_NAME;

    fn silent_with_ref(timeout: std::time::Duration) -> FallbackClient {
        let clock = ManualClock::new();
        FallbackClient::new(Some(Box::new(crate::headless::SilentEngine)), Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(clock))) as Box<dyn EngineClient>)).with_timeout(timeout)
    }

    fn drain(c: &mut FallbackClient) -> Vec<Event> {
        let mut v = Vec::new();
        for _ in 0..20 {
            if let Some(e) = c.try_recv() {
                v.push(e);
            }
        }
        v
    }

    #[test]
    fn backend_setting_becomes_an_env_var() {
        use crate::settings::Backend;
        assert_eq!(backend_env(Backend::Auto, None), None);
        assert_eq!(backend_env(Backend::Cpu, None), Some(("BIONET_BACKEND".into(), "cpu".into())));
        assert_eq!(backend_env(Backend::Gpu, Some("")), Some(("BIONET_BACKEND".into(), "gpu".into())));
        assert_eq!(backend_env(Backend::Gpu, Some("cpu")), None, "the user's own variable wins");
    }

    #[test]
    fn hung_engine_times_out_to_the_practice_engine() {
        let mut c = silent_with_ref(std::time::Duration::ZERO);
        assert!(c.can_fall_back());
        let ev = drain(&mut c);
        assert!(matches!(&ev[0], Event::Error { code, message } if code == "engine_fallback" && message.contains("did not start within a minute")), "{ev:?}");
        assert!(ev.iter().any(|e| matches!(e, Event::Ready { engine, .. } if engine == "bionet-ref")), "{ev:?}");
        assert!(!c.can_fall_back());
    }

    /// A full engine that needs `polls` reads before it is ready, then sends `then` (after its Ready).
    struct LateEngine {
        polls: usize,
        then: VecDeque<Event>,
    }
    impl LateEngine {
        fn boxed(polls: usize, after: Vec<Event>) -> Box<dyn EngineClient> {
            let ready = Event::Ready { protocol: bionet_proto::PROTOCOL_VERSION, engine: "bionet-julia".into(), engine_version: "1".into() };
            Box::new(LateEngine { polls, then: std::iter::once(ready).chain(after).collect() })
        }
    }
    impl EngineClient for LateEngine {
        fn wants_hello(&self) -> bool {
            false
        }
        fn send(&mut self, _cmd: Command) {}
        fn try_recv(&mut self) -> Option<Event> {
            if self.polls > 0 {
                self.polls -= 1;
                return None;
            }
            self.then.pop_front()
        }
    }

    /// A ready full engine (it runs nothing) beside the built-in engine on `clock`: Julia installed and warm.
    pub(crate) fn julia_ready_with_ref(clock: ManualClock) -> FallbackClient {
        FallbackClient::new(Some(LateEngine::boxed(0, vec![])), Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(clock))) as Box<dyn EngineClient>))
    }

    fn late_with_ref(polls: usize, after: Vec<Event>) -> FallbackClient {
        let clock = ManualClock::new();
        FallbackClient::new(Some(LateEngine::boxed(polls, after)), Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(clock))) as Box<dyn EngineClient>))
    }

    /// Critic N12/M3: after the built-in engine took over, the full engine goes on starting; once ready it becomes
    /// the engine on request, and should it stop, the built-in engine comes back.
    #[test]
    fn the_full_engine_keeps_warming_after_the_fallback() {
        let mut c = late_with_ref(30, vec![Event::Error { code: "fatal".into(), message: "engine exited with code 1".into() }]);
        c.fall_back_now();
        let ev = drain(&mut c);
        assert!(ev.iter().any(|e| matches!(e, Event::Ready { engine, .. } if engine == "bionet-ref")), "{ev:?}");
        assert!(!c.full_engine_waiting(), "still warming");
        drain(&mut c);
        assert!(c.full_engine_waiting());
        c.switch_to_full();
        assert!(!c.full_engine_waiting());
        let ev = drain(&mut c);
        assert!(matches!(&ev[0], Event::Ready { engine, .. } if engine == "bionet-julia"), "{ev:?}");
        assert!(matches!(&ev[1], Event::Error { code, .. } if code == "engine_fallback"), "the full engine stopped: {ev:?}");
        assert!(ev.iter().any(|e| matches!(e, Event::Ready { engine, .. } if engine == "bionet-ref")), "the built-in engine is back: {ev:?}");
    }

    /// The app switches to the warmed-up engine only between runs, never in a lesson, and says so once (a toast
    /// with Lab tools, which keep the full engine whenever it is ready).
    #[test]
    fn the_app_switches_to_the_full_engine_outside_lessons() {
        let mut h = crate::headless::Headless::with_engine(Box::new(late_with_ref(40, vec![])), ManualClock::new());
        h.app.set_lab_tools(true);
        h.app.engine.fall_back_now();
        h.frames(5);
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"));
        crate::tutorial::open_lesson(&mut h.app, "t02_05_if_neuron", None);
        h.frames(60);
        assert!(h.app.engine.full_engine_waiting());
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-ref"), "never mid-lesson");
        h.app.leave_lesson();
        h.frames(3);
        assert_eq!(h.app.engine_name.as_deref(), Some("bionet-julia"));
        assert!(h.app.toasts.iter().any(|(t, _)| t == crate::app::FULL_ENGINE_READY), "{:?}", h.app.toasts);
    }

    /// fix6: the built-in engine runs the ready full engine's place and gives it back, as often as asked.
    #[test]
    fn the_ready_full_engine_waits_beside_the_built_in_one() {
        let mut c = julia_ready_with_ref(ManualClock::new());
        assert!(!c.use_builtin(), "nothing to park before the full engine is ready");
        let ev = drain(&mut c);
        assert!(matches!(&ev[..], [Event::Ready { engine, .. }] if engine == "bionet-julia"), "{ev:?}");
        for _ in 0..2 {
            assert!(c.use_builtin() && !c.use_builtin(), "once");
            assert!(c.full_engine_waiting());
            let ev = drain(&mut c);
            assert!(matches!(&ev[..], [Event::Ready { engine, .. }] if engine == "bionet-ref"), "no notice, only the built-in Ready: {ev:?}");
            c.switch_to_full();
            assert!(!c.full_engine_waiting());
            let ev = drain(&mut c);
            assert!(matches!(&ev[..], [Event::Ready { engine, .. }] if engine == "bionet-julia"), "{ev:?}");
        }
    }

    fn engine_after(h: &mut crate::headless::Headless, frames: usize) -> String {
        h.frames(frames);
        assert!(matches!(h.app.status, crate::engine::EngineStatus::Ready | crate::engine::EngineStatus::Built { .. }), "the engine answered: {:?}", h.app.status);
        h.app.engine_name.clone().unwrap_or_default()
    }

    fn open(h: &mut crate::headless::Headless, id: &str) -> String {
        crate::tutorial::open_lesson(&mut h.app, id, None);
        let e = engine_after(h, 5);
        assert!(h.app.lesson.as_ref().is_some_and(|r| r.lesson.id.ends_with(id)), "{id} opened");
        e
    }

    /// fix6 / D8: with the full engine ready, what the path was calibrated on runs on the built-in engine, the rest on
    /// the full one; learners hear nothing about it; Lab tools keep the full engine.
    #[test]
    fn the_app_picks_the_engine_for_the_content() {
        let clock = ManualClock::new();
        let mut h = crate::headless::Headless::with_engine(Box::new(julia_ready_with_ref(clock.clone())), clock);
        assert_eq!(engine_after(&mut h, 5), REF, "an empty bench");
        assert_eq!(h.app.content_engine(), Some(FULL_ENGINE_NAME), "Julia-only content stays open");
        assert_eq!(h.app.pairing(), crate::snap::Pairing::BuiltIn);
        for id in ["p1_1_make_it_fire", "c3_walker", "project_open"] {
            assert_eq!(open(&mut h, id), REF, "{id}");
        }
        assert_eq!(open(&mut h, "t04_04_hh_circuit"), FULL_ENGINE_NAME, "a Textbook lesson that needs Julia");
        assert_eq!(open(&mut h, "c3_walker"), REF, "back at lesson entry");
        assert_eq!(open(&mut h, "t02_05_if_neuron"), FULL_ENGINE_NAME, "the Textbook track");
        h.app.leave_lesson();
        assert_eq!(engine_after(&mut h, 3), REF, "the bench of built-in parts");
        let hh = h.app.model.add_part(&h.app.catalog, "bionet.hh", egui::pos2(0.0, 0.0)).unwrap();
        assert_eq!(engine_after(&mut h, 3), FULL_ENGINE_NAME, "a part only the full engine runs");
        h.app.model.remove_pop(hh);
        assert_eq!(engine_after(&mut h, 3), REF);
        assert!(!h.app.toasts.iter().any(|(t, _)| t.to_lowercase().contains("engine")), "no engine words for learners: {:?}", h.app.toasts);
        assert!(!h.app.message_log.iter().any(|m| is_fallback_text(m)), "{:?}", h.app.message_log);
        h.app.set_lab_tools(true);
        assert_eq!(engine_after(&mut h, 3), FULL_ENGINE_NAME, "Lab tools: today's choice");
        assert_eq!(open(&mut h, "c3_walker"), REF, "a path lesson turns Lab tools off (M5)");
        h.app.set_lab_tools(true);
        assert_eq!(engine_after(&mut h, 3), REF, "never mid-lesson: the engine label names the engine Walker ran on");
    }

    /// Mid-run the engine stays: a part only the full engine runs waits for the run to end.
    #[test]
    fn the_engine_never_changes_mid_run() {
        let clock = ManualClock::new();
        let mut h = crate::headless::Headless::with_engine(Box::new(julia_ready_with_ref(clock.clone())), clock);
        h.app.load_demo();
        assert_eq!(engine_after(&mut h, 5), REF);
        h.app.run_transport(crate::transport::TransportCmd::Run);
        h.frames(3);
        assert!(h.app.transport.running);
        h.app.model.add_part(&h.app.catalog, "bionet.hh", egui::pos2(0.0, 0.0)).unwrap();
        h.frames(5);
        assert_eq!(h.app.engine_name.as_deref(), Some(REF), "still running on the built-in engine");
        h.app.run_transport(crate::transport::TransportCmd::Pause);
        assert_eq!(engine_after(&mut h, 3), FULL_ENGINE_NAME);
    }

    struct FatalEngine(Option<String>);
    impl EngineClient for FatalEngine {
        fn send(&mut self, _cmd: Command) {}
        fn try_recv(&mut self) -> Option<Event> {
            self.0.take().map(|m| Event::Error { code: "fatal".into(), message: m })
        }
    }

    fn first_fallback(primary: Option<Box<dyn EngineClient>>) -> String {
        let clock = ManualClock::new();
        let mut c = FallbackClient::new(primary, Box::new(move || Box::new(crate::refclient::RefClient::new(Box::new(clock))) as Box<dyn EngineClient>));
        drain(&mut c)
            .into_iter()
            .find_map(|e| match e {
                Event::Error { code, message } if code == "engine_fallback" => Some(message),
                _ => None,
            })
            .expect("a fallback event")
    }

    /// The fallback message names the real reason, never a blanket "Julia not found".
    #[test]
    fn fallback_message_names_the_real_reason() {
        let none = first_fallback(None);
        assert!(none.contains("engine-julia folder") && !none.contains("Julia not found"), "{none}");
        let missing = first_fallback(Some(Box::new(FatalEngine(Some("cannot start engine program julia: No such file".into())))));
        assert!(missing.starts_with("Julia was not found on this computer"), "{missing}");
        let stopped = first_fallback(Some(Box::new(FatalEngine(Some("engine exited with code 1".into())))));
        assert!(stopped.starts_with("The Julia engine stopped (engine exited with code 1)"), "{stopped}");
        for m in [none, missing, stopped, TIMEOUT_TEXT.to_string(), ASKED_TEXT.to_string()] {
            assert!(is_fallback_text(&m), "{m}");
        }
    }

    #[test]
    fn notices_are_fallback_texts() {
        for m in [FALLBACK_NOTICE, ASKED_NOTICE, FALLBACK_TEXT] {
            assert!(is_fallback_text(m), "{m}");
            assert!(!m.contains("practice"), "one name for the built-in engine: {m}");
        }
        assert_eq!(fallback_notice(ASKED_TEXT), ASKED_NOTICE);
        assert_eq!(fallback_notice(TIMEOUT_TEXT), FALLBACK_NOTICE);
        assert_eq!(fallback_notice(&stopped_text("engine exited with code 1")), FALLBACK_NOTICE);
    }

    #[test]
    fn no_timeout_before_the_limit_and_switch_on_request() {
        let mut c = silent_with_ref(HANDSHAKE_TIMEOUT);
        assert!(drain(&mut c).is_empty(), "still waiting for the primary");
        assert!(c.can_fall_back());
        c.fall_back_now();
        let ev = drain(&mut c);
        assert!(matches!(&ev[0], Event::Error { code, message } if code == "engine_fallback" && message.contains("as you asked")), "{ev:?}");
        assert!(ev.iter().any(|e| matches!(e, Event::Ready { engine, .. } if engine == "bionet-ref")));
        c.fall_back_now(); // a second press does nothing
        assert!(drain(&mut c).iter().all(|e| !matches!(e, Event::Error { .. })));
    }
}

#[cfg(all(test, feature = "julia"))]
mod installed_julia_tests {
    use super::*;

    #[test]
    fn newest_installed_julia_wins_numerically() {
        let base = std::env::temp_dir().join(format!("bionet-julia-find-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for v in ["Julia-1.9.9", "Julia-1.13.4", "Julia-1.12.1", "Other-2.0.0"] {
            let bin = base.join(v).join("bin");
            std::fs::create_dir_all(&bin).unwrap();
            std::fs::write(bin.join(format!("julia{}", std::env::consts::EXE_SUFFIX)), "").unwrap();
        }
        let found = newest_julia_in(std::slice::from_ref(&base)).unwrap();
        assert!(found.starts_with(base.join("Julia-1.13.4")), "{found:?}");
        assert!(newest_julia_in(&[base.join("nothing-here")]).is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
