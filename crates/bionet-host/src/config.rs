//! Host configuration.
use bionet_proto::Command;
use std::{
    fmt,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

/// Called by the supervisor thread after every event it pushes (e.g. egui `ctx.request_repaint()`).
/// Must be cheap and must not call back into the client.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// Name of the env var through which the engine finds the codegen CLI (julia-engine D12, loader contract).
pub const CODEGEN_ENV: &str = "BIONET_CODEGEN_JULIA";

/// Codegen CLI discovery for the child env:
/// `resolve_codegen(std::env::var(CODEGEN_ENV).ok().as_deref(), std::env::current_exe().ok().as_deref())`.
pub fn codegen_path() -> Option<PathBuf> {
    resolve_codegen(std::env::var(CODEGEN_ENV).ok().as_deref(), std::env::current_exe().ok().as_deref())
}

/// Pure, unit-testable core of `codegen_path()`:
///   1. env_value Some(v) with v non-empty -> Some(PathBuf::from(v)) (passed through as given, no existence check;
///      the engine checks isfile itself).
///   2. else exe Some(e): candidate = e.parent()/("bionet-codegen-julia" + EXE_SUFFIX); Some(candidate) if it is a file.
///   3. else None (the engine then falls back to PATH, then reports codegen_unavailable on non-builtin LoadComponent).
pub fn resolve_codegen(env_value: Option<&str>, exe: Option<&Path>) -> Option<PathBuf> {
    if let Some(v) = env_value.filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(v));
    }
    let candidate = exe?.parent()?.join(format!("bionet-codegen-julia{}", std::env::consts::EXE_SUFFIX));
    candidate.is_file().then_some(candidate)
}

#[derive(Clone, Debug, PartialEq)]
pub struct EngineCommand {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
}

impl Default for EngineCommand {
    /// program: value of env var BIONET_JULIA if set and non-empty, else "julia".
    /// args: ["--startup-file=no", "--project=engine-julia", "engine-julia/src/main.jl"]. cwd None.
    /// env: [("BIONET_CODEGEN_JULIA", p)] if codegen_path() is Some(p), else [].
    fn default() -> Self {
        let program = std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| "julia".to_string());
        let env = codegen_path().map(|p| vec![(CODEGEN_ENV.to_string(), p.to_string_lossy().into_owned())]).unwrap_or_default();
        EngineCommand {
            program,
            args: vec!["--startup-file=no".into(), "--project=engine-julia".into(), "engine-julia/src/main.jl".into()],
            cwd: None,
            env,
        }
    }
}

impl EngineCommand {
    /// Same as default() but cwd = Some(repo_root).
    pub fn julia_default(repo_root: impl Into<PathBuf>) -> Self {
        EngineCommand { cwd: Some(repo_root.into()), ..Default::default() }
    }

    /// Replace (or add) the BIONET_CODEGEN_JULIA entry of `env` with `path`. Used by the CLI flag --codegen.
    pub fn with_codegen(mut self, path: impl Into<PathBuf>) -> Self {
        let v = path.into().to_string_lossy().into_owned();
        match self.env.iter_mut().find(|(k, _)| k == CODEGEN_ENV) {
            Some(slot) => slot.1 = v,
            None => self.env.push((CODEGEN_ENV.to_string(), v)),
        }
        self
    }

    /// "program arg1 arg2" for logs.
    pub fn display(&self) -> String {
        let mut s = self.program.clone();
        for a in &self.args {
            s.push(' ');
            s.push_str(a);
        }
        s
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RestartPolicy {
    pub max_restarts: u32,
    pub window: Duration,
    /// attempt k uses backoff[min(k-1, len-1)]; empty = 0
    pub backoff: Vec<Duration>,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        RestartPolicy {
            max_restarts: 3,
            window: Duration::from_secs(120),
            backoff: vec![Duration::from_millis(0), Duration::from_millis(500), Duration::from_millis(2000)],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Limits {
    /// Kill + Failed(MemoryLimit) when the child process tree RSS exceeds this. Linux only; ignored elsewhere.
    pub max_rss_mb: Option<u64>,
}

#[derive(Clone)]
pub struct HostConfig {
    pub engine: EngineCommand,
    pub startup_timeout: Duration,
    pub connect_timeout: Duration,
    pub handshake_timeout: Duration,
    pub load_component_timeout: Duration,
    pub build_timeout: Duration,
    pub step_base_timeout: Duration,
    pub per_step_timeout: Duration,
    pub heartbeat_timeout: Duration,
    pub write_timeout: Duration,
    pub shutdown_grace: Duration,
    pub max_line_bytes: usize,
    pub max_bad_lines: u32,
    pub log_tail_lines: usize,
    pub restart: RestartPolicy,
    pub limits: Limits,
    pub waker: Option<Waker>,
}

impl Default for HostConfig {
    fn default() -> Self {
        HostConfig {
            engine: EngineCommand::default(),
            startup_timeout: Duration::from_secs(120),
            connect_timeout: Duration::from_secs(5),
            handshake_timeout: Duration::from_secs(30),
            load_component_timeout: Duration::from_secs(120),
            build_timeout: Duration::from_secs(60),
            step_base_timeout: Duration::from_secs(30),
            per_step_timeout: Duration::from_millis(5),
            heartbeat_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(5),
            shutdown_grace: Duration::from_secs(5),
            max_line_bytes: 64 * 1024 * 1024,
            max_bad_lines: 3,
            log_tail_lines: 200,
            restart: RestartPolicy::default(),
            limits: Limits::default(),
            waker: None,
        }
    }
}

impl fmt::Debug for HostConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostConfig")
            .field("engine", &self.engine)
            .field("startup_timeout", &self.startup_timeout)
            .field("connect_timeout", &self.connect_timeout)
            .field("handshake_timeout", &self.handshake_timeout)
            .field("load_component_timeout", &self.load_component_timeout)
            .field("build_timeout", &self.build_timeout)
            .field("step_base_timeout", &self.step_base_timeout)
            .field("per_step_timeout", &self.per_step_timeout)
            .field("heartbeat_timeout", &self.heartbeat_timeout)
            .field("write_timeout", &self.write_timeout)
            .field("shutdown_grace", &self.shutdown_grace)
            .field("max_line_bytes", &self.max_line_bytes)
            .field("max_bad_lines", &self.max_bad_lines)
            .field("log_tail_lines", &self.log_tail_lines)
            .field("restart", &self.restart)
            .field("limits", &self.limits)
            .field("waker", &if self.waker.is_some() { "Some(<fn>)" } else { "None" })
            .finish()
    }
}

impl HostConfig {
    /// Default with this engine.
    pub fn new(engine: EngineCommand) -> Self {
        HostConfig { engine, ..Default::default() }
    }

    /// Deadline for commands that have a response; None for fire-and-forget commands.
    /// `current_step` is accepted for future use and ignored now.
    pub fn timeout_for(&self, cmd: &Command, _current_step: u64) -> Option<Duration> {
        match cmd {
            Command::LoadComponent(_) => Some(self.load_component_timeout),
            Command::Build(_) => Some(self.build_timeout),
            Command::Step { steps } => Some(self.step_base_timeout + self.per_step_timeout.saturating_mul(*steps)),
            Command::Seek { step } => {
                let n = u32::try_from(*step).unwrap_or(u32::MAX);
                Some(self.step_base_timeout + self.per_step_timeout.saturating_mul(n))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::minimal_component;
    use bionet_core::ir::Kind;

    #[test]
    fn default_engine_command() {
        let c = EngineCommand::default();
        let prog = std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty()).unwrap_or("julia".into());
        assert_eq!(c.program, prog);
        assert_eq!(c.args, ["--startup-file=no", "--project=engine-julia", "engine-julia/src/main.jl"]);
        assert!(c.cwd.is_none());
        match codegen_path() {
            Some(p) => assert_eq!(c.env, vec![(CODEGEN_ENV.to_string(), p.to_string_lossy().into_owned())]),
            None => assert!(c.env.is_empty()),
        }
    }

    #[test]
    fn resolve_codegen_cases() {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("bionet-host-cg-{}-{}", std::process::id(), nanos));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("app");
        assert_eq!(resolve_codegen(Some("/x/cg"), None), Some(PathBuf::from("/x/cg")));
        assert_eq!(resolve_codegen(Some(""), None), None);
        assert_eq!(resolve_codegen(None, Some(&exe)), None);
        let cg = dir.join(format!("bionet-codegen-julia{}", std::env::consts::EXE_SUFFIX));
        std::fs::write(&cg, b"x").unwrap();
        assert_eq!(resolve_codegen(None, Some(&exe)), Some(cg.clone()));
        assert_eq!(resolve_codegen(Some(""), Some(&exe)), Some(cg));
        assert_eq!(resolve_codegen(Some("/x/cg"), Some(&exe)), Some(PathBuf::from("/x/cg")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn with_codegen_replaces() {
        let c = EngineCommand {
            program: "p".into(),
            args: vec![],
            cwd: None,
            env: vec![("A".into(), "1".into()), (CODEGEN_ENV.into(), "/old".into())],
        };
        let c = c.with_codegen("/new");
        assert_eq!(c.env, vec![("A".to_string(), "1".to_string()), (CODEGEN_ENV.to_string(), "/new".to_string())]);
        let e = EngineCommand { program: "p".into(), args: vec![], cwd: None, env: vec![] }.with_codegen("/n");
        assert_eq!(e.env, vec![(CODEGEN_ENV.to_string(), "/n".to_string())]);
    }

    #[test]
    fn timeout_for_values() {
        let cfg = HostConfig::default();
        assert_eq!(cfg.timeout_for(&Command::Step { steps: 100 }, 0), Some(Duration::from_millis(30_500)));
        assert_eq!(cfg.timeout_for(&Command::Seek { step: 2000 }, 0), Some(Duration::from_secs(40)));
        let lc = Command::LoadComponent(minimal_component("a", Kind::Neuron));
        assert_eq!(cfg.timeout_for(&lc, 0), Some(Duration::from_secs(120)));
        let net = crate::testing::sample_network(1);
        assert_eq!(cfg.timeout_for(&Command::Build(net), 0), Some(Duration::from_secs(60)));
        for c in [
            Command::Pause,
            Command::Run { speed: 1.0 },
            Command::SetParam { pop: "a".into(), name: "b".into(), value: 1.0 },
            Command::Probe { pop: "a".into(), state: "v".into(), neurons: vec![] },
            Command::Checkpoint,
        ] {
            assert_eq!(cfg.timeout_for(&c, 0), None);
        }
    }
}
