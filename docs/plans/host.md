# Plan: lane `host` (crate `bionet-host`, binaries `bionet-cli` and `bionet-fake-engine`)

Executor: you are a Sonnet agent with no other context. Follow this plan exactly. All design decisions are made here. If something in this plan turns out to be impossible, stop and write the problem into `docs/NEEDS.md` of your lane copy instead of improvising a different design.

---

## 0. Ground rules

### 0.1 Read first (frozen, do not edit)
- `docs/CONTRACT.md`
- `crates/bionet-core/src/{lib,ir,ports,units}.rs`
- `crates/bionet-proto/src/lib.rs`

Facts from them that this plan depends on:
- `bionet_proto::PROTOCOL_VERSION == 1`.
- `Command` and `Event` derive only `Clone, Debug, Serialize, Deserialize` (no `PartialEq`). Tests must use `matches!` or compare fields, never `assert_eq!` on `Event`/`Command`.
- serde's default enum encoding is **externally tagged**: `Command::Pause` -> `"Pause"`, `Command::Hello{protocol:1}` -> `{"Hello":{"protocol":1}}`, `Command::LoadComponent(ir)` -> `{"LoadComponent":{...ir...}}`, `Event::Frame{..}` -> `{"Frame":{"step":3,"t_ms":3.0,"spikes":[["exc",[1,2]]],"probes":[]}}`. Tuples `(String, f64)` are JSON arrays.
- The protocol has **no request ids, no Ping, no ack for Checkpoint/Pause/SetParam/Probe/Run**. This forces the design choices in section 3 (FIFO response matching, heartbeat only while running, host-side checkpoint bookkeeping).

### 0.2 Lane directory
- Work in your own copy: `/mnt/c/code/BioNet-host`. If the coordinator gave you a different copy path, use it and substitute its basename for `BioNet-host` everywhere below. If the directory does not exist, create it:
  `rsync -a --exclude target/ --exclude dist/ /mnt/c/code/BioNet/ /mnt/c/code/BioNet-host/`
- You may create/modify only: `crates/bionet-host/**` and `docs/NEEDS.md` (in your copy). Do not touch the root `Cargo.toml` (the workspace glob `crates/*` already picks up the new crate; `serde` and `serde_json` are already workspace deps), `bionet-core`, `bionet-proto`, or any other lane's path.
- No installs. No `cargo clean` outside your own target dirs.

### 0.3 Build/verify rules (from ~/.claude/rules/rust-builds.md)
- Never compile locally. `dn1-build check` (run inside `/mnt/c/code/BioNet-host`) syncs the source to `dn1:~/code/BioNet-host` and runs `cargo check --workspace --all-targets`.
- Tests run over ssh in their own target dir `~/code/targets/BioNet-host-test`; clippy in `~/code/targets/BioNet-host-clippy`. Exact commands are in section 9.
- Batch edits; verify at the checkpoints named in section 8, not after every file. Use `--message-format=short` for check/clippy. Summarize failures, never paste full logs.

### 0.4 Dependencies (final, do not add others)
```
serde      (workspace)   derive for RunInput/RunResult
serde_json (workspace)   wire format + result file
bionet-core (path)
bionet-proto (path)
```
**Hashing: no crate.** Implement SHA-256 in-crate (`src/sha256.rs`, about 90 lines, verified against the FIPS 180-2 vectors in the tests). Justification: `sha2` 0.10 pulls `digest`, `crypto-common`, `generic-array`, `typenum`, `block-buffer`, `cpufeatures`, `cfg-if` (typenum alone is a noticeable compile cost); `blake3` needs the `cc` build dependency even with `pure`. Hashing here touches a few MB per run at most, so speed is irrelevant and zero added compile time wins. No tokio, no clap, no thiserror, no tempfile, no libc/windows-sys: std threads + `std::sync::mpsc` only.

---

## 1. Module layout

```
crates/bionet-host/
  Cargo.toml
  src/
    lib.rs                 re-exports, #![forbid(unsafe_code)], module docs (threading model summary)
    error.rs               HostError, Display, std::error::Error, is_recoverable/is_startup
    config.rs              EngineCommand, HostConfig, RestartPolicy, Limits, Waker, timeout_for()
    client.rs              trait EngineClient, HostEvent, ConnState, ReadyInfo, LogStream
    wire.rs                encode_command, decode_line, read_line_capped, parse_listening, validate_command
    sha256.rs              Sha256, sha256_hex, hash_string
    synth.rs               splitmix64, synth_spikes, synth_probe, estimate_synapses, SynthCore (shared by mock + fake)
    testing.rs             fixtures: minimal_component, sample_network, sample_run_input, expected_spikes
    mock.rs                MockEngine (in-process EngineClient), MockConfig
    replay.rs              ReplayLog (pure bookkeeping for restart replay)
    record.rs              RunInput, RunResult, PopSpikes, SpikeRecorder, input/content hashing
    limits.rs              RSS reading (Linux /proc), process-tree discovery, kill_tree, enforceability docs
    spawn.rs               spawn child, stdout/stderr drain threads, LogTail ring buffer
    supervisor.rs          ProcessClient (impl EngineClient) + supervisor thread, watchdog, restart, replay
    runner.rs              run_headless, RunOptions, RunError (shared by bionet-cli and tests)
    cli.rs                 CliArgs, parse_args, usage text, exit codes (logic of bionet-cli, unit-testable)
    fake.rs                scripted fake engine (FakeScenario, FakeArgs, run_fake_engine)
    bin/
      bionet-cli.rs        thin main: cli::main_with_args(std::env::args())
      bionet-fake-engine.rs thin main: fake::main_with_args(std::env::args())
  tests/
    it/
      main.rs              mod support; mod startup; mod session; mod restart; mod watchdog; mod protocol; mod shutdown; mod limits_it; mod cli;
      support.rs
      startup.rs
      session.rs
      restart.rs
      watchdog.rs
      protocol.rs
      shutdown.rs
      limits_it.rs
      cli.rs
```
One consolidated integration-test binary (`tests/it/main.rs`), per the user's rule.

### 1.1 Cargo.toml (exact)
```toml
[package]
name = "bionet-host"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Spawn and supervise the BioNet engine process; typed client; headless runner"

[lib]
path = "src/lib.rs"

[[bin]]
name = "bionet-cli"
path = "src/bin/bionet-cli.rs"
test = false

[[bin]]
name = "bionet-fake-engine"
path = "src/bin/bionet-fake-engine.rs"
test = false
doc = false

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
bionet-core = { path = "../bionet-core" }
bionet-proto = { path = "../bionet-proto" }
```
`bionet-fake-engine` is a test helper. It is a normal bin because integration tests locate it with `env!("CARGO_BIN_EXE_bionet-fake-engine")`. Note in `docs/NEEDS.md` that installers must not ship it.

### 1.2 lib.rs (exact exports)
```rust
#![forbid(unsafe_code)]
//! (module docs: what the crate does + the threading model of section 3, 10-20 lines)
pub mod cli;
pub mod client;
pub mod config;
pub mod error;
pub mod fake;
pub mod limits;
pub mod mock;
pub mod record;
pub mod replay;
pub mod runner;
pub mod sha256;
pub mod synth;
pub mod testing;
pub mod wire;
mod spawn;
mod supervisor;

pub use client::{ConnState, EngineClient, HostEvent, LogStream, ReadyInfo};
pub use config::{codegen_path, EngineCommand, HostConfig, Limits, RestartPolicy, Waker, CODEGEN_ENV};
pub use error::HostError;
pub use mock::{MockConfig, MockEngine};
pub use record::{PopSpikes, RunInput, RunResult, SpikeRecorder};
pub use runner::{run_headless, RunError, RunOptions};
pub use supervisor::ProcessClient;
```
Avoid Rust features newer than 1.75 (no let-chains, edition 2021).

---

## 2. Public API (full signatures)

### 2.1 error.rs
```rust
#[derive(Clone, Debug, PartialEq)]
pub enum HostError {
    /// Command::spawn failed (program not found, permission denied).
    Spawn { program: String, message: String },
    /// No `LISTENING <port>` line within startup_timeout.
    StartupTimeout { after_ms: u64, log_tail: Vec<String> },
    /// A stdout line started with "LISTENING" but the port was invalid.
    StartupFailed { message: String, log_tail: Vec<String> },
    /// Child exited (or closed stdout) before printing LISTENING.
    EngineExitedEarly { status: Option<i32>, log_tail: Vec<String> },
    Connect { port: u16, message: String },
    /// Ready.protocol != PROTOCOL_VERSION. Always fatal.
    VersionMismatch { host: u32, engine: u32, engine_name: String, engine_version: String },
    /// First message was not Ready (Error, other event, or unparsable). Always fatal.
    Handshake { message: String },
    /// A deadline expired. `command` is one of: "Hello", "LoadComponent", "Build", "Step", "Seek",
    /// "write", "heartbeat", "wait_ready".
    Timeout { command: String, after_ms: u64 },
    /// Child exited or the TCP connection closed while connected.
    Crashed { status: Option<i32>, log_tail: Vec<String> },
    /// Too many bad JSON lines, or a line longer than max_line_bytes.
    Protocol { message: String },
    /// Event::Error attributed to a command. Not fatal, no restart.
    EngineError { code: String, message: String },
    Io { message: String },
    /// More than max_restarts restarts within the window. Terminal.
    RestartLimit { restarts: u32, window_ms: u64, last: Box<HostError> },
    /// Child process tree RSS exceeded Limits::max_rss_mb (Linux only). Terminal.
    MemoryLimit { rss_mb: u64, limit_mb: u64 },
    /// Rejected before sending (see wire::validate_command).
    InvalidCommand { message: String },
    /// Client was shut down or the supervisor thread is gone.
    Closed,
}
impl HostError {
    /// Crashed | Timeout (except command == "wait_ready") | Protocol | Io  => true.
    pub fn is_recoverable(&self) -> bool;
    /// Spawn | StartupTimeout | StartupFailed | EngineExitedEarly | Connect | VersionMismatch | Handshake
    /// | Timeout{command == "Hello" or "wait_ready"} => true.
    pub fn is_startup(&self) -> bool;
}
impl std::fmt::Display for HostError { /* one line; include last 5 log_tail lines joined by " | " when non-empty */ }
// Required Display wording (tests grep for these substrings):
//   VersionMismatch -> "engine protocol version {engine} does not match host protocol version {host} ({engine_name} {engine_version})"
//   EngineError     -> "engine error {code}: {message}"
//   RestartLimit    -> "engine restart limit reached: {restarts} restarts within {window_ms} ms; last error: {last}"
//   Protocol        -> "protocol violation: {message}"
//   Timeout         -> "timeout waiting for {command} after {after_ms} ms"
//   Crashed         -> "engine crashed (exit status {status or "unknown"})"
//   MemoryLimit     -> "engine memory {rss_mb} MiB exceeds limit {limit_mb} MiB"
//   others: short lowercase sentence naming the variant's fields.
impl std::error::Error for HostError {}
```

### 2.2 config.rs
```rust
use std::{path::PathBuf, sync::Arc, time::Duration};

/// Called by the supervisor thread after every event it pushes (e.g. egui `ctx.request_repaint()`).
/// Must be cheap and must not call back into the client.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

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
    /// env: [("BIONET_CODEGEN_JULIA", p)] if codegen_path() is Some(p) (p via to_string_lossy), else [].
    fn default() -> Self;
}
impl EngineCommand {
    /// Same as default() but cwd = Some(repo_root).
    pub fn julia_default(repo_root: impl Into<PathBuf>) -> Self;
    /// Replace (or add) the BIONET_CODEGEN_JULIA entry of `env` with `path`. Used by the CLI flag --codegen.
    pub fn with_codegen(self, path: impl Into<PathBuf>) -> Self;
    /// "program arg1 arg2" for logs.
    pub fn display(&self) -> String;
}

/// Name of the env var through which the engine finds the codegen CLI (julia-engine D12, loader contract).
pub const CODEGEN_ENV: &str = "BIONET_CODEGEN_JULIA";
/// Codegen CLI discovery for the child env:
///   resolve_codegen(std::env::var(CODEGEN_ENV).ok().as_deref(), std::env::current_exe().ok().as_deref()).
pub fn codegen_path() -> Option<PathBuf>;
/// Pure, unit-testable core of codegen_path():
///   1. env_value Some(v) with v non-empty -> Some(PathBuf::from(v)) (passed through as given, no existence check;
///      the engine checks isfile itself).
///   2. else exe Some(e): candidate = e.parent()/("bionet-codegen-julia" + std::env::consts::EXE_SUFFIX);
///      Some(candidate) if candidate.is_file().
///   3. else None (the engine then falls back to PATH, then reports codegen_unavailable on non-builtin LoadComponent).
pub fn resolve_codegen(env_value: Option<&str>, exe: Option<&std::path::Path>) -> Option<PathBuf>;

#[derive(Clone, Debug, PartialEq)]
pub struct RestartPolicy {
    pub max_restarts: u32,        // default 3
    pub window: Duration,         // default 120 s
    pub backoff: Vec<Duration>,   // default [0 ms, 500 ms, 2000 ms]; attempt k uses backoff[min(k-1, len-1)]; empty = 0
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Limits {
    /// Kill + Failed(MemoryLimit) when the child process tree RSS exceeds this. Linux only; ignored elsewhere.
    pub max_rss_mb: Option<u64>,  // default None
}

#[derive(Clone)]
pub struct HostConfig {
    pub engine: EngineCommand,
    pub startup_timeout: Duration,        // 120 s  (Julia start + package load; first precompile can be slower)
    pub connect_timeout: Duration,        // 5 s
    pub handshake_timeout: Duration,      // 30 s
    pub load_component_timeout: Duration, // 120 s (codegen + JIT)
    pub build_timeout: Duration,          // 60 s
    pub step_base_timeout: Duration,      // 30 s
    pub per_step_timeout: Duration,       // 5 ms
    pub heartbeat_timeout: Duration,      // 10 s (only while Run is active)
    pub write_timeout: Duration,          // 5 s
    pub shutdown_grace: Duration,         // 5 s
    pub max_line_bytes: usize,            // 64 * 1024 * 1024
    pub max_bad_lines: u32,               // 3 per child session; the (max+1)-th bad line kills the session
    pub log_tail_lines: usize,            // 200
    pub restart: RestartPolicy,
    pub limits: Limits,
    pub waker: Option<Waker>,
}
impl Default for HostConfig { /* values in the comments above */ }
impl std::fmt::Debug for HostConfig { /* all fields except waker, which prints as "Some(<fn>)"/"None" */ }
impl HostConfig {
    pub fn new(engine: EngineCommand) -> Self; // Default with this engine
    /// Deadline for commands that have a response; None for fire-and-forget commands.
    /// LoadComponent -> load_component_timeout; Build -> build_timeout;
    /// Step{n} -> step_base + n * per_step; Seek{s} -> step_base + s * per_step (worst case: replay from 0);
    /// everything else -> None. `current_step` is accepted for future use and ignored now.
    pub fn timeout_for(&self, cmd: &bionet_proto::Command, current_step: u64) -> Option<Duration>;
}
```

### 2.3 client.rs
```rust
use bionet_proto::{Command, Event};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyInfo { pub protocol: u32, pub engine: String, pub engine_version: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogStream { Stdout, Stderr }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnState {
    Spawning,               // child started, waiting for LISTENING
    Connecting,
    Handshaking,            // Hello sent, waiting for Ready
    Replaying,              // re-sending LoadComponent/Build/Probe/SetParam/Seek after a restart
    Ready,
    Backoff { attempt: u32 },
    ShuttingDown,
    Stopped,                // terminal: shutdown() completed
    Failed,                 // terminal: fatal error (see HostEvent::Failed)
}

#[derive(Clone, Debug)]
pub enum HostEvent {
    /// Every engine event outside Replaying (Frames, Stats, responses, Errors). Errors that are not attributed to the
    /// pending request (code not in wire::error_codes_for(head command), or nothing pending) arrive only here.
    Engine(Event),
    State(ConnState),
    /// Session lost (crash/hang/protocol); a restart follows unless the limit is hit.
    EngineLost(HostError),
    /// Restart + replay completed; the engine now sits at `resumed_step`.
    Restarted { attempt: u32, resumed_step: u64, lost_steps: u64 },
    Log { stream: LogStream, line: String },
    Warning(String),
    /// Terminal error; state is Failed.
    Failed(HostError),
}

/// Object-safe; the app holds `Box<dyn EngineClient>`.
pub trait EngineClient: Send {
    /// Block until state is Ready (Ok) or Failed/Stopped (Err), at most `timeout`
    /// (Err(Timeout{command:"wait_ready"}) on expiry).
    fn wait_ready(&mut self, timeout: Duration) -> Result<ReadyInfo, HostError>;
    /// Non-blocking. Validates (wire::validate_command), then queues the command.
    /// Responses and errors arrive on the event stream. Command::Shutdown here == shutdown().
    fn send(&mut self, cmd: Command) -> Result<(), HostError>;
    /// Blocking. For LoadComponent/Build/Step/Seek waits for the response
    /// (ComponentLoaded / Built / final Frame / seek Frame) or an attributed Error (-> Err(EngineError); attributed =
    /// code in the julia §3.3 set of that command, see wire::error_codes_for),
    /// deadline expiry, crash, shutdown. For fire-and-forget commands returns Ok(None) once written.
    /// The response event is ALSO delivered on the event stream (before this returns).
    fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError>;
    /// Never blocks. egui: call in a loop each frame with a budget.
    fn try_recv(&mut self) -> Option<HostEvent>;
    /// Blocks at most `timeout`.
    fn recv_timeout(&mut self, timeout: Duration) -> Option<HostEvent>;
    fn state(&self) -> ConnState;
    fn engine_info(&self) -> Option<ReadyInfo>;
    /// Idempotent. Sends Shutdown, waits shutdown_grace, kills if needed. Ok if already stopped.
    fn shutdown(&mut self) -> Result<(), HostError>;
}
```

### 2.4 wire.rs
```rust
pub enum LineRead { Line, TooLong, Eof }
/// Encode as one JSON line: serde_json::to_vec(cmd) + b'\n'.
pub fn encode_command(cmd: &Command) -> Vec<u8>;
/// Blank/whitespace-only -> Ok(None). Invalid UTF-8 or JSON or wrong shape -> Err(description, max 200 chars of the line).
pub fn decode_line(line: &[u8]) -> Result<Option<Event>, String>;
/// Reads up to and including b'\n' into `buf` (cleared first), strips trailing "\n" and "\r".
/// If more than `cap` bytes precede the newline: consumes through the newline (or EOF), leaves buf empty, returns TooLong.
/// EOF with no bytes -> Eof; EOF after some bytes -> Line.
/// Implement with fill_buf/consume (never unbounded read_until).
pub fn read_line_capped<R: std::io::BufRead>(r: &mut R, cap: usize, buf: &mut Vec<u8>) -> std::io::Result<LineRead>;
/// Trim whitespace both sides; must be exactly "LISTENING " + decimal u16 in 1..=65535. Else None.
pub fn parse_listening(line: &str) -> Option<u16>;
/// line.trim_start().starts_with("LISTENING")
pub fn is_listen_attempt(line: &str) -> bool;
/// Hello -> InvalidCommand("Hello is sent by the host"); Step{0} -> InvalidCommand;
/// Run{speed} non-finite or < 0 -> InvalidCommand; SetParam{value} non-finite -> InvalidCommand;
/// everything else Ok. (NaN would serialize as JSON null and break the engine.)
pub fn validate_command(cmd: &Command) -> Result<(), HostError>;
/// "Hello", "LoadComponent", "Build", "Run", "Pause", "Step", "SetParam", "Probe", "Checkpoint", "Seek", "Shutdown".
pub fn command_name(cmd: &Command) -> &'static str;
/// Error codes the engine can emit for `cmd` (copied from julia-engine.md §3.3; keep in sync):
///   Hello         -> ["protocol_mismatch"]
///   LoadComponent -> ["bad_command", "ir_invalid", "unsupported", "codegen_unavailable", "codegen_error",
///                     "codegen_bad_input", "kernel_compile", "kernel_mismatch", "kernel_alloc", "kernel_runtime"]
///   Build         -> ["unknown_component", "build_failed", "unsupported", "codegen_unavailable", "codegen_error",
///                     "codegen_bad_input", "kernel_compile", "kernel_mismatch", "kernel_alloc", "kernel_runtime"]
///   Run           -> ["not_built", "bad_value"]
///   Pause         -> []
///   Step          -> ["not_built", "kernel_runtime", "nonfinite_state"]
///   SetParam      -> ["not_built", "unknown_pop", "unknown_param", "param_not_live", "param_out_of_range", "bad_value"]
///   Probe         -> ["not_built", "unknown_pop", "unknown_state", "bad_neuron_index", "probe_too_large"]
///   Checkpoint    -> ["not_built"]
///   Seek          -> ["not_built", "seek_failed"]
///   Shutdown      -> []
/// Codes that belong to no specific command (`bad_json`, `unknown_command`, `internal`, and `protocol_mismatch`
/// after the handshake) are in no set except as listed, so they are never attributed (section 3.2).
pub fn error_codes_for(cmd: &Command) -> &'static [&'static str];
/// error_codes_for(cmd).contains(&code)
pub fn error_belongs_to(cmd: &Command, code: &str) -> bool;
```

### 2.5 sha256.rs
```rust
pub struct Sha256 { /* state [u32;8], buffer [u8;64], buf_len usize, total_len u64 */ }
impl Sha256 {
    pub fn new() -> Self;
    pub fn update(&mut self, data: &[u8]);
    pub fn finalize(self) -> [u8; 32];
}
impl Default for Sha256 { fn default() -> Self { Self::new() } }
pub fn sha256_hex(data: &[u8]) -> String;      // lowercase hex, 64 chars
pub fn hash_string(data: &[u8]) -> String;     // "sha256:" + sha256_hex(data)
```
Standard FIPS 180-4 algorithm (K constants, big-endian words, padding 0x80 + zeros + 64-bit big-endian bit length).

### 2.6 synth.rs (deterministic synthetic engine core; used by MockEngine and the fake engine)
```rust
pub const SYNTH_RATE_HZ: f64 = 20.0;
pub fn splitmix64(z: u64) -> u64;
/// z += 0x9E3779B97F4A7C15; z = (z ^ (z>>30)) * 0xBF58476D1CE4E5B9; z = (z ^ (z>>27)) * 0x94D049BB133111EB; z ^ (z>>31)
/// (wrapping ops).

/// Sorted ascending. Neuron i spikes at `step` iff (h >> 11) < threshold, where
/// p = (rate_hz * dt_ms / 1000.0).clamp(0.0, 1.0), threshold = (p * 2^53) as u64,
/// h = splitmix64(seed ^ splitmix64(((pop_index as u64) << 32) ^ (i as u64)) ^ step.wrapping_mul(0xD1B54A32D192ED03)).
pub fn synth_spikes(seed: u64, pop_index: u32, size: u32, step: u64, rate_hz: f64, dt_ms: f64) -> Vec<u32>;
/// (-65.0 + 5.0 * (2π * t_ms / 50.0 + neuron as f64 * 0.3).sin()) as f32
pub fn synth_probe(t_ms: f64, neuron: u32) -> f32;
/// Sum over projections: AllToAll pre*post; FixedProb(p) (p*pre*post).round(); OneToOne min(pre,post);
/// FixedInDegree(k) k*post. Unknown pop ids count as size 0.
pub fn estimate_synapses(net: &NetworkSpec) -> u64;
/// FNV-1a 64: h = 0xcbf29ce484222325; for each byte: h ^= byte; h = h.wrapping_mul(0x100000001b3).
pub fn fnv1a64(data: &[u8]) -> u64;

pub struct SynthCore {
    engine: String, engine_version: String, rate_hz: f64,
    components: Vec<ComponentIr>,              // upsert by id
    net: Option<NetworkSpec>,
    step: u64,
    probes: Vec<(String, String, Vec<u32>)>,   // upsert by (pop, state)
    checkpoints: Vec<u64>,
    running: bool,
    frames_since_stats: u32,
}
impl SynthCore {
    pub fn new(engine: &str, engine_version: &str, rate_hz: f64) -> Self;
    /// Hello{protocol} -> [Ready{protocol: PROTOCOL_VERSION, engine, engine_version}]
    /// LoadComponent(ir) -> upsert; [ComponentLoaded{id, hash: format!("{:016x}", fnv1a64(&serde_json::to_vec(&ir).unwrap())),
    ///   compile_ms: 0.0}]   (16 lowercase hex chars: same format as the engines' ComponentLoaded.hash, julia D13)
    /// Build(net) -> if any pop.component or proj.synapse not loaded: [Error{code:"unknown_component", message}]
    ///   else net stored, step = 0, probes cleared, checkpoints = [0], running=false;
    ///   [Built{neurons: sum sizes, synapses: estimate_synapses, bytes: neurons*64 + synapses*16}]
    /// Step{n} -> not built: [Error{code:"not_built"}]; else running=false, n frames (make_frame for step+1..=step+n), then
    ///   one Stats{ns_per_neuron_step:1.0, ns_per_syn_event:1.0, realtime_factor:1.0}  (the Stats always follows a Step,
    ///   like the real engine; the supervisor resolves Steps issued while running on it, section 3.2)
    /// Seek{s} -> not built: Error not_built; else step = s, running=false;
    ///   [Frame{step: s, t_ms: s*dt, spikes: [], probes: probe values at s}]
    /// Run{..} -> not built: Error not_built; else running = true; []
    /// Pause -> running = false; []
    /// SetParam{pop,..} -> pop unknown or not built: [Error{code:"unknown_pop"}]; else []
    /// Probe{pop,state,neurons} -> pop unknown: [Error{code:"unknown_pop"}]; else upsert; []
    /// Checkpoint -> push step; []
    /// Shutdown -> []   (the wrapper exits / stops)
    pub fn handle(&mut self, cmd: &Command) -> Vec<Event>;
    /// If running: up to `max_frames` frames (advancing step), plus a Stats after every 10th frame. Else [].
    pub fn tick(&mut self, max_frames: usize) -> Vec<Event>;
    pub fn step(&self) -> u64;
    pub fn is_running(&self) -> bool;
    pub fn dt_ms(&self) -> Option<f64>;
}
/// make_frame(k): Frame{step:k, t_ms: k as f64 * dt, spikes: for each pop (index j, in net order) with non-empty
/// synth_spikes(net.seed, j, size, k, rate_hz, dt): (pop.id, list); probes: for each probe (pop,state,neurons):
/// (format!("{pop}.{state}"), neurons.map(|n| synth_probe(t_ms, n)))}   (private helper)
```

### 2.7 testing.rs (test fixtures of this crate; public so integration tests and bionet-cli tests can use them)
```rust
/// All Vec fields empty, name = id, version "0.1.0", rung 1, solver ExpEuler, max_dt_ms 0.5,
/// differentiable None, didactic Default.
pub fn minimal_component(id: &str, kind: Kind) -> ComponentIr;
/// dt_ms 1.0, seed, pops: [exc size 80 comp "test.lif", inh size 20 comp "test.lif"] (params empty),
/// projs: [ProjSpec{id:"e2i", pre:"exc", post:"inh", synapse:"test.syn", conn: FixedProb(0.1), weight 0.5, delay_ms 1.0, params []}]
pub fn sample_network(seed: u64) -> NetworkSpec;
/// RunInput{format:"bionet-run/1", components: [minimal_component("test.lif", Neuron), minimal_component("test.syn", Synapse)], network: sample_network(seed)}
pub fn sample_run_input(seed: u64) -> RunInput;
/// What a correct run of `steps` steps must record with the synthetic engine (pops in network order,
/// (step, neuron) ascending, only non-empty entries; pops with no spikes still appear with empty vectors).
pub fn expected_spikes(input: &RunInput, steps: u64, rate_hz: f64) -> Vec<PopSpikes>;
```

### 2.8 mock.rs
```rust
#[derive(Clone, Debug)]
pub struct MockConfig {
    pub rate_hz: f64,               // SYNTH_RATE_HZ
    pub max_frames_per_poll: usize, // 64
    pub engine_version: String,     // env!("CARGO_PKG_VERSION")
}
impl Default for MockConfig { .. }

pub struct MockEngine {
    cfg: MockConfig,
    core: SynthCore,                // engine name "mock"
    queue: std::collections::VecDeque<HostEvent>,
    state: ConnState,
    run: Option<(f64 /*speed*/, std::time::Instant /*started*/, u64 /*frames emitted since Run*/)>,
}
impl MockEngine {
    /// State Ready immediately; queue starts with [State(Ready)].
    pub fn new(cfg: MockConfig) -> Self;
    /// Push an arbitrary event (for app tests of restart/failure UI).
    pub fn inject(&mut self, ev: HostEvent);
    /// Current simulated step (test helper).
    pub fn current_step(&self) -> u64;
}
impl EngineClient for MockEngine { .. }
```
Behaviour:
- `wait_ready` -> Ok(ReadyInfo{protocol: PROTOCOL_VERSION, engine:"mock", engine_version: cfg.engine_version}) unless Stopped (Err(Closed)).
- `send(cmd)`: Stopped -> Err(Closed); validate; Shutdown -> shutdown(); otherwise `core.handle(&cmd)`, push every event as `HostEvent::Engine`. Run{speed} -> `run = Some((speed, now, 0))`; Pause/Step/Seek/Build -> `run = None`.
- `request(cmd)`: same as send, then the response = for LoadComponent/Build/Step/Seek: if the returned events contain an Error -> Err(EngineError{code,message}); else Ok(Some(last event that is ComponentLoaded/Built/Frame respectively)). Other commands -> Ok(None).
- `try_recv`/`recv_timeout`: first `pump()`: if `run = Some((speed, started, emitted))`: due = if speed == 0.0 { max_frames_per_poll } else { ((elapsed_ms * speed / dt_ms).floor() as u64).saturating_sub(emitted) capped at max_frames_per_poll }; push `core.tick(due)` events; emitted += frames produced. Then pop the queue. `recv_timeout` never sleeps longer than needed: if queue empty after pump and running with speed > 0, sleep min(timeout, 5 ms) once and pump again; if not running and queue empty return None immediately.
- `state()`: Ready or Stopped. `engine_info()`: Some(..) unless Stopped.
- `shutdown()`: state = Stopped, push State(Stopped), Ok. Second call Ok.

### 2.9 replay.rs
```rust
#[derive(Clone, Debug, Default)]
pub struct ReplayLog {
    components: Vec<ComponentIr>,                       // upsert by id, keeps first position
    build: Option<NetworkSpec>,
    probes: Vec<(String, String, Vec<u32>)>,            // upsert by (pop, state)
    params: Vec<(u64, String, String, f64)>,            // (step stamp, pop, name, value), in send order
    checkpoint_step: u64,
}
// Mirrors the engine's parameter log (julia-engine.md §10.3-10.4):
//  - the engine stamps each SetParam with its current step and keeps the log across Seek; a Seek back restores the
//    params of the ORIGINAL timeline at the target step, and a Seek forward re-applies log entries on the way;
//  - Run/Step/SetParam call maybe_branch!: if the engine is behind its furthest step (or the log has entries in the
//    future), entries with stamp > current step are deleted.
// Invariant (follows from on_branch being called before every on_set_param): stamps in `params` are non-decreasing.
impl ReplayLog {
    pub fn new() -> Self;
    /// Call when LoadComponent succeeded (ComponentLoaded matched), never for replay traffic.
    pub fn on_component_loaded(&mut self, ir: &ComponentIr);
    /// Build succeeded: build = Some, probes.clear(), params.clear(), checkpoint_step = 0.
    pub fn on_built(&mut self, net: &NetworkSpec);
    /// Run, Step or SetParam written (mirror of julia maybe_branch!): params.retain(stamp <= current_step);
    /// checkpoint_step = min(checkpoint_step, current_step). Equivalent to "if current_step < furthest step reached,
    /// drop the future": when the engine is at its furthest step no entry can have a later stamp, so it is a no-op.
    pub fn on_branch(&mut self, current_step: u64);
    /// SetParam written (only if build.is_some()): push (current_step, pop, name, value). The caller has already
    /// called on_branch(current_step) for this command.
    pub fn on_set_param(&mut self, current_step: u64, pop: &str, name: &str, value: f64);
    /// Probe written (only if build.is_some()): upsert.
    pub fn on_probe(&mut self, pop: &str, state: &str, neurons: &[u32]);
    /// Checkpoint written: checkpoint_step = current_step.
    pub fn on_checkpoint(&mut self, current_step: u64);
    /// Seek{s} succeeded: checkpoint_step = s. Param stamps are NOT changed (the engine restores the params of the
    /// original timeline at s and keeps later entries pending until a Run/Step/SetParam branches).
    pub fn on_seek(&mut self, s: u64);
    pub fn checkpoint_step(&self) -> u64;
    /// Commands that rebuild the engine's parameter log in a fresh engine and leave it at checkpoint_step:
    ///   LoadComponent(c) for each component in order;
    ///   if build: Build(net); Probe for each probe;
    ///     at = 0; for each param in order (stamps non-decreasing): if stamp > at { Seek{stamp}; at = stamp }; SetParam;
    ///     if checkpoint_step != at { Seek{checkpoint_step} }   (forward or backward; a Seek never branches)
    /// A fresh engine replaying this never branches (each SetParam is issued at its furthest step), so it ends with the
    /// same log as the lost one, including entries stamped after checkpoint_step.
    pub fn restore_plan(&self) -> Vec<Command>;
}
```

### 2.10 record.rs
```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunInput { pub format: String /* "bionet-run/1" */, pub components: Vec<ComponentIr>, pub network: NetworkSpec }
impl RunInput {
    /// format must equal "bionet-run/1"; component ids unique; every pop.component and proj.synapse
    /// is a component id; every proj.pre/post is a pop id; dt_ms finite and > 0; pop ids unique. Err(message).
    pub fn validate(&self) -> Result<(), String>;
    /// hash_string(serde_json::to_vec(self)) -- canonical because struct field order is fixed and
    /// serde_json prints f64 with ryu (deterministic). Whitespace/key order of the input file do not matter.
    pub fn input_hash(&self) -> String;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PopSpikes { pub pop: String, pub size: u32, pub steps: Vec<u64>, pub neurons: Vec<u32> } // parallel arrays, sorted by (step, neuron)

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunResult {
    pub format: String,          // "bionet-result/1"
    pub engine: String,
    pub engine_version: String,
    pub protocol: u32,
    pub host_version: String,    // env!("CARGO_PKG_VERSION")
    pub seed: u64,
    pub dt_ms: f64,
    pub steps: u64,
    pub input_hash: String,      // "sha256:<64 hex>"
    pub content_hash: String,    // "sha256:<64 hex>"
    pub restarts: u32,
    pub replay_divergences: u64,
    pub total_spikes: u64,
    pub spikes: Vec<PopSpikes>,
}
impl RunResult {
    /// hash_string(serde_json::to_vec(&HashedContent{format:"bionet-content/1", input_hash, seed, dt_ms, steps, spikes}))
    /// (private struct, fields in exactly that order). Excludes engine/version/host_version/restarts so that a
    /// restarted run and a mock run with the same spikes hash identically.
    pub fn compute_content_hash(input_hash: &str, seed: u64, dt_ms: f64, steps: u64, spikes: &[PopSpikes]) -> String;
    /// serde_json::to_vec_pretty + b'\n'
    pub fn to_json_bytes(&self) -> Vec<u8>;
}

pub struct SpikeRecorder {
    pops: Vec<(String, u32)>,                           // from the network, in order
    frames: std::collections::BTreeMap<u64, Vec<Vec<u32>>>, // step -> per pop sorted neurons
    steps: u64,
    divergences: u64,
    ignored: u64,
}
impl SpikeRecorder {
    pub fn new(net: &NetworkSpec, steps: u64) -> Self;
    /// Ignore (ignored += 1) if step == 0 or step > steps. Build per-pop sorted vectors (unknown pop names:
    /// ignored += 1, skip that entry; duplicate pop entries in one frame are merged). If the step is already
    /// present: identical -> nothing; different -> divergences += 1 and keep the FIRST version.
    pub fn record_frame(&mut self, step: u64, spikes: &[(String, Vec<u32>)]);
    /// Highest recorded step, 0 if none.
    pub fn max_step(&self) -> u64;
    pub fn divergences(&self) -> u64;
    pub fn ignored(&self) -> u64;
    /// Vec<PopSpikes> in network pop order (pops with no spikes included with empty vectors).
    pub fn finish(self) -> (Vec<PopSpikes>, u64 /*divergences*/);
}
```

### 2.11 limits.rs
```rust
//! Module docs MUST contain the enforceability table of section 6 verbatim.
/// Parse "VmRSS:   1234 kB" from /proc/<pid>/status text -> bytes.
pub fn parse_vmrss(status: &str) -> Option<u64>;
/// Parse ppid from /proc/<pid>/stat text: field after the state char that follows the LAST ')'.
pub fn parse_stat_ppid(stat: &str) -> Option<u32>;
/// Linux: pid plus all descendants (scan /proc/[0-9]*/stat, build ppid map, BFS). Other OS: vec![pid].
pub fn process_tree(pid: u32) -> Vec<u32>;
/// Linux: sum VmRSS over process_tree(pid); None if /proc/<pid>/status unreadable. Other OS: None.
pub fn tree_rss_bytes(pid: u32) -> Option<u64>;
/// Kill the child and its descendants, then reap the child:
///  Linux: let d = process_tree(pid) minus pid (collected BEFORE killing); child.kill(); if !d.is_empty()
///         run `kill -KILL <d...>` via std::process::Command (stdout/stderr null, ignore errors).
///  Windows: run `taskkill /PID <pid> /T /F` with creation_flags(CREATE_NO_WINDOW = 0x0800_0000),
///         stdout/stderr null, ignore errors; then child.kill() (ignore InvalidInput/already exited).
///  Other: child.kill().
///  Then child.wait() and return the exit code (status.code()).
pub fn kill_tree(child: &mut std::process::Child) -> Option<i32>;
```

### 2.12 supervisor.rs
```rust
pub struct ProcessClient {
    inbox: std::sync::mpsc::Sender<Inbox>,          // private enum, section 3
    events: std::sync::mpsc::Receiver<HostEvent>,
    shared: std::sync::Arc<(std::sync::Mutex<Shared>, std::sync::Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl ProcessClient {
    /// Never fails synchronously: starts the supervisor thread, which spawns the engine. Failures surface as
    /// state Failed + HostEvent::Failed and as Err from wait_ready/request.
    pub fn spawn(config: HostConfig) -> ProcessClient;
    /// spawn + wait_ready(startup_timeout + connect_timeout + handshake_timeout + 5 s).
    /// On error the client is shut down (thread joined, child killed) and the error returned.
    pub fn start(config: HostConfig) -> Result<ProcessClient, HostError>;
    /// PID of the current child, if any (diagnostics/tests).
    pub fn child_pid(&self) -> Option<u32>;
}
impl EngineClient for ProcessClient { .. }
impl Drop for ProcessClient { /* shutdown() ignoring errors; never panics */ }
```

### 2.13 runner.rs
```rust
#[derive(Clone, Debug)]
pub struct RunOptions {
    pub steps: u64,
    pub chunk: u32,             // 1000; steps per Step command
    pub checkpoint_every: u64,  // 10_000; send Checkpoint when (current - last_checkpoint) >= this
    pub restart_wait: Duration, // 600 s; max wait for Restarted/Failed after a recoverable error
}
impl Default for RunOptions { steps: 0, chunk: 1000, checkpoint_every: 10_000, restart_wait: 600 s }

#[derive(Debug)]
pub enum RunError { Input(String), Output(String), Host(HostError) }
impl std::fmt::Display for RunError; impl std::error::Error for RunError;

/// Precondition: client.wait_ready succeeded (or it is a MockEngine). `on_event` sees every HostEvent
/// the runner drains (for logging); the runner itself consumes Frames and Restarted/Failed.
pub fn run_headless(
    client: &mut dyn EngineClient,
    input: &RunInput,
    opts: &RunOptions,
    on_event: &mut dyn FnMut(&HostEvent),
) -> Result<RunResult, RunError>;
```

### 2.14 cli.rs
```rust
pub const EXIT_OK: i32 = 0;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_INPUT: i32 = 3;   // input read/parse/validate, output write
pub const EXIT_STARTUP: i32 = 4; // HostError::is_startup()
pub const EXIT_RUNTIME: i32 = 5; // any other HostError

#[derive(Clone, Debug, PartialEq)]
pub struct CliArgs {
    pub input: PathBuf, pub steps: u64, pub out: PathBuf,
    pub engine_program: Option<String>, pub engine_args: Vec<String>, pub engine_cwd: Option<PathBuf>,
    pub codegen: Option<PathBuf>, // --codegen; None -> config::codegen_path()
    pub startup_timeout_s: u64,   // 120
    pub chunk: u32,               // 1000
    pub checkpoint_every: u64,    // 10000
    pub max_restarts: u32,        // 3
    pub max_rss_mb: Option<u64>,
    pub mock: bool,
    pub quiet: bool,
}
pub enum CliCommand { Run(CliArgs), Help, Version }
/// args excludes argv[0]. Err(message) for usage errors.
pub fn parse_args(args: &[String]) -> Result<CliCommand, String>;
pub const USAGE: &str;  // text in section 7.2
/// Full program; returns the exit code. bin/bionet-cli.rs: std::process::exit(cli::main_with_args(std::env::args().collect())).
pub fn main_with_args(argv: Vec<String>) -> i32;
```

### 2.15 fake.rs
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FakeScenario {
    Normal, VersionMismatch, NoListen, ExitBeforeListen, MalformedListen, GarbageOnHello,
    CrashOnStepOnce, HangOnStepOnce, HangDuringRunOnce, BadJsonOnce, HugeLineOnce,
    ErrorOnBuild, AlwaysCrash, IgnoreShutdown, IdleExitOnce, AllocOnce,
}
impl FakeScenario { pub fn parse(s: &str) -> Option<Self>; pub fn name(self) -> &'static str; }
#[derive(Clone, Debug)]
pub struct FakeArgs {
    pub scenario: FakeScenario,
    pub state_dir: Option<PathBuf>,  // --state-dir
    pub crash_at: u64,               // --crash-at, default 150
    pub bad_lines: u32,              // --bad-lines, default 1
    pub alloc_mb: u64,               // --alloc-mb, default 512
}
pub fn parse_fake_args(args: &[String]) -> Result<FakeArgs, String>;
/// Returns the process exit code (bin calls std::process::exit with it).
pub fn main_with_args(argv: Vec<String>) -> i32;
```
Scenario names on the command line (kebab case): `normal`, `version-mismatch`, `no-listen`, `exit-before-listen`, `malformed-listen`, `garbage-on-hello`, `crash-on-step-once`, `hang-on-step-once`, `hang-during-run-once`, `bad-json-once`, `huge-line-once`, `error-on-build`, `always-crash`, `ignore-shutdown`, `idle-exit-once`, `alloc-once`.

---

## 3. Threading model (ProcessClient)

```
 app / CLI thread                     supervisor thread (owns Child, TcpStream writer, all state)
 ----------------                     -----------------------------------------------------------
 ProcessClient ──Inbox::Api(..)──▶  inbox: mpsc::Receiver<Inbox>   ◀── reader thread  (Inbox::Line / TooLong / WireClosed)
      ▲                                    │                         ◀── stdout drain  (Inbox::Log{Stdout} / StdoutEof)
      │  mpsc::Receiver<HostEvent>         │                         ◀── stderr drain  (Inbox::Log{Stderr})
      └────────────────────────────── events Sender<HostEvent>  (+ waker() after each push)
 Shared (Mutex+Condvar): state, ready info, fatal error, child pid   (read by state()/wait_ready())
 request(): creates a one-shot mpsc channel, sends Api::Request{cmd, reply}, blocks on reply.recv().
```
- Exactly one supervisor thread per ProcessClient; it is the only writer to the socket and the only owner of `Child`. It loops on `inbox.recv_timeout(min(time to nearest deadline, 100 ms))`; each wake-up runs `on_tick()` (child exit poll, deadlines, heartbeat, RSS every 500 ms).
- Per child session ("generation" `gen: u64`, incremented for every spawn) three helper threads: reader (socket), stdout drain, stderr drain. Every message they send carries `gen`; the supervisor drops messages whose gen != current gen. Helper threads are detached (never joined): they end on EOF/error; after `kill_tree` the pipes and socket close.
- The event channel to the client is unbounded (`mpsc::channel`). The app must poll it every frame; documented in NEEDS.md.
- Never hold the Shared mutex while sending on a channel or calling the waker.
- Every reply sender is answered exactly once: response, Err on deadline/crash/shutdown/failure. If the supervisor thread panics, dropped senders make `reply.recv()` fail -> `Err(Closed)`.

### 3.1 Private types (exact)
```rust
enum Inbox {
    Api(ApiMsg),
    Log { gen: u64, stream: LogStream, line: String },
    StdoutEof { gen: u64 },
    Line { gen: u64, result: Result<Option<Event>, String> },
    TooLong { gen: u64 },
    WireClosed { gen: u64, reason: String },
}
enum ApiMsg {
    Send(Command),
    Request(Command, mpsc::Sender<Result<Option<Event>, HostError>>),
    Shutdown(mpsc::Sender<Result<(), HostError>>),
}
struct Shared { state: ConnState, ready: Option<ReadyInfo>, fatal: Option<HostError>, child_pid: Option<u32> }

enum Expect {
    Ready,
    ComponentLoaded(String),
    Built,
    FrameAtLeast(u64),                                     // Step issued while not running
    StatsAfterFrame { target: u64, frame: Option<Event> }, // Step issued while running: `frame` = latest Frame with step >= target
    FrameExactly(u64),                                     // Seek
}
enum Origin { Api, Replay }
struct Pending {
    cmd: Command,            // clone kept for ReplayLog on success
    expect: Expect,
    deadline: Instant,
    started: Instant,
    reply: Option<mpsc::Sender<Result<Option<Event>, HostError>>>,  // None for send()
    origin: Origin,
}
enum Phase {
    Spawning { deadline: Instant },
    Handshaking { deadline: Instant },
    Replaying { plan: VecDeque<Command> },
    Ready,
    Backoff { until: Instant, attempt: u32 },
    ShuttingDown { deadline: Instant, reply: Option<mpsc::Sender<Result<(), HostError>>> },
    Stopped,
    Failed,
}
struct Supervisor {
    cfg: HostConfig,
    inbox_tx: mpsc::Sender<Inbox>,       // cloned into helper threads
    inbox: mpsc::Receiver<Inbox>,
    events: mpsc::Sender<HostEvent>,
    shared: Arc<(Mutex<Shared>, Condvar)>,
    phase: Phase,
    gen: u64,
    child: Option<Child>,
    stdin: Option<ChildStdin>,           // held open as lifeline, never written; dropped at kill
    stream: Option<TcpStream>,
    log_tail: LogTail,                   // VecDeque<String>, cap cfg.log_tail_lines, entries "stdout: .."/"stderr: .."
    pending: VecDeque<Pending>,
    deferred: VecDeque<ApiMsg>,          // API msgs received while not Ready
    replay: ReplayLog,
    current_step: u64,
    running: bool,
    last_event_at: Instant,
    bad_lines: u32,                      // reset per session
    ever_ready: bool,
    attempt: u32,                        // restart attempt counter of the current recovery, 0 when healthy
    restart_times: VecDeque<Instant>,
    lost_from_step: u64,                 // current_step when the session was lost
    last_rss_check: Instant,
}
```

### 3.2 Supervisor procedures (exact behaviour)

`launch()` (enter Spawning):
1. `gen += 1`; `bad_lines = 0`; `pending.clear()` (already failed by caller); `current_step = 0`; `running = false`.
2. `spawn::spawn_child(&cfg.engine, gen, inbox_tx.clone())` builds `std::process::Command`: program, args, `current_dir` if cwd, `envs`, `stdin(piped)`, `stdout(piped)`, `stderr(piped)`; on Windows `creation_flags(0x0800_0000)` (CREATE_NO_WINDOW, `std::os::windows::process::CommandExt`). Starts the two drain threads (read_line_capped with cap 1 MiB; TooLong -> line "[line truncated]"; lossy UTF-8; send Inbox::Log; stdout EOF -> Inbox::StdoutEof). Returns `(Child, ChildStdin)`.
3. Err -> `HostError::Spawn{program, message}` -> `session_failed(err)`.
4. Ok -> store child/stdin, set Shared.child_pid, phase Spawning{deadline: now + startup_timeout}, publish State(Spawning).

Inbox::Log handling (any phase): push to log_tail, emit `HostEvent::Log`. Additionally, if phase is Spawning and stream is Stdout: if `parse_listening(line)` = Some(port) -> `connect(port)`; else if `is_listen_attempt(line)` -> `session_failed(StartupFailed{message: format!("malformed LISTENING line: {line}"), log_tail})`.

StdoutEof in Spawning: poll `child.try_wait()` for up to 500 ms (10 ms sleeps); `session_failed(EngineExitedEarly{status, log_tail})`.

`connect(port)`: State(Connecting); `TcpStream::connect_timeout(127.0.0.1:port, connect_timeout)` (always 127.0.0.1, never another address); `set_nodelay(true)`; `set_write_timeout(Some(write_timeout))`; reader thread on `try_clone()` with `BufReader::with_capacity(64 KiB)` loop: `read_line_capped(cap = max_line_bytes)` -> Line => `Inbox::Line{gen, decode_line(..)}`, TooLong => `Inbox::TooLong{gen}` (continue), Eof/Err => `Inbox::WireClosed{gen, reason}` and exit. Write `Hello{protocol: PROTOCOL_VERSION}`; phase Handshaking{deadline: now + handshake_timeout}; State(Handshaking). Connect error -> `session_failed(Connect{port, message})`.

Inbox::Line (current gen): `last_event_at = now`.
- Ok(None) (blank): ignore.
- Err(desc): if Handshaking -> `fatal(Handshake{message: format!("unparsable first message: {desc}")})`. Else `bad_lines += 1`; emit `Warning(format!("unparsable engine line #{bad_lines}: {desc}"))`; if `bad_lines > max_bad_lines` -> `session_lost(Protocol{message: format!("more than {} unparsable lines", max_bad_lines)})`.
- Ok(Some(ev)) in Handshaking: Ready{protocol,engine,engine_version}: if protocol != PROTOCOL_VERSION -> `fatal(VersionMismatch{..})`; else store ReadyInfo in Shared, `start_replay()`. Error{code,message} -> `fatal(Handshake{message: format!("engine refused Hello: {code}: {message}")})`. Any other -> `fatal(Handshake{message: format!("expected Ready, got {variant}")})`.
- Ok(Some(ev)) in Replaying/Ready/ShuttingDown: `on_engine_event(ev)` below.

Inbox::TooLong -> `session_lost(Protocol{message: format!("engine line too long (> {} bytes)", max_line_bytes)})` (in Handshaking: `fatal(Handshake{..})` with same text).

Inbox::WireClosed (current gen) in Handshaking/Replaying/Ready: wait up to 500 ms for `try_wait`, then `session_lost(Crashed{status, log_tail last 20})`. In ShuttingDown: just note it (child exit is detected by tick).

`on_engine_event(ev)`:
1. If `ev` is Frame{step,..}: `current_step = step`.
2. Phase Replaying: do NOT forward Frame/ComponentLoaded/Built/Ready; forward Stats as `Engine(ev)`; forward Error as `Warning(format!("engine error during replay: {code}: {message}"))`.
   Phase Ready/ShuttingDown: forward `HostEvent::Engine(ev.clone())` FIRST (so the event is in the stream before any reply).
3. Match against `pending.front()` only (engine processes commands in order):
   - ComponentLoaded{id} with Expect::ComponentLoaded(x): x == id -> resolve Ok(Some(ev)); else Warning("unexpected ComponentLoaded id {id}, expected {x}") and do not resolve.
   - Built with Expect::Built -> resolve.
   - Frame{step} with FrameAtLeast(t) and step >= t, or FrameExactly(s) and step == s -> resolve.
   - Frame{step} with StatsAfterFrame{target, frame} and step >= target -> `frame = Some(ev.clone())` (no resolve yet).
   - Stats with StatsAfterFrame{frame: Some(f), ..} -> resolve Ok(Some(f)). (The engine always emits one Stats after a Step's last Frame; frames of the Run that were still in flight when the Step was written may already reach `target`, so the Step is only considered done at the following Stats.) Stats with `frame: None` -> no change.
   - Error{code,message} and a pending exists and `wire::error_belongs_to(&head.cmd, code)` -> resolve with Err(EngineError{code,message}).
     Error whose code is not in the head command's set (julia §3.3 table in `wire::error_codes_for`), or with no pending: not attributed; the pending stays. In Ready/ShuttingDown it has already been forwarded as `HostEvent::Engine(Event::Error{..})` (step 2); in Replaying it has already become a Warning and does NOT fail the replay. Typical sources: a fire-and-forget command written before the awaited one (SetParam `unknown_param`, Probe `unknown_state`), or `internal`/`bad_json`. A request whose own command failed with an unattributed code (e.g. `internal`) ends at its deadline (Timeout -> restart), which is the intended recovery for an engine in an unknown state.
   - Ready while connected -> Warning("unexpected Ready").
   - Anything else: no pending change.
   `resolve` pops the head; on Ok and origin Api it updates ReplayLog: LoadComponent -> on_component_loaded; Build -> on_built + `current_step = 0`; Seek{s} -> on_seek(s). Then sends the reply if any. If origin Replay: on Err -> `session_lost(..the error..)` (an Error during replay counts as a failed attempt); on Ok -> `advance_replay()`.

`write_cmd(cmd)`: `stream.write_all(&encode_command(cmd))` + flush. io error kind WouldBlock/TimedOut -> Err(Timeout{command:"write", after_ms}); any other -> Err(Io{message}). A write error always leads to `session_lost(err)` by the caller.

`dispatch(msg: ApiMsg)` (called for Inbox::Api):
- Phase Stopped -> reply Err(Closed). Phase Failed -> reply Err(fatal clone). (For Send messages there is no reply; ignore.)
- Shutdown -> `begin_shutdown(reply)` from any non-terminal phase (Stopped: reply Ok immediately).
- Phase not Ready (Spawning/Connecting/Handshaking/Replaying/Backoff) -> push to `deferred`.
- Phase Ready: `issue(cmd, reply)`:
  1. `write_cmd(&cmd)`; on error: reply that error (if reply), then `session_lost(err)`; return.
  2. Bookkeeping: first `was_running = running`. Run/Step/SetParam -> `replay.on_branch(current_step)` (mirror of julia maybe_branch!, before anything else); Run -> running = true; Pause/Step/Seek/Build -> running = false; SetParam -> replay.on_set_param(current_step, ..); Probe -> replay.on_probe(..); Checkpoint -> replay.on_checkpoint(current_step); when running becomes true set `last_event_at = now`.
  3. If `cfg.timeout_for(&cmd, current_step)` is Some(d): push Pending{expect from cmd (LoadComponent(ir) -> ComponentLoaded(ir.id); Build -> Built; Step{n} -> if was_running { StatsAfterFrame{target: base + n, frame: None} } else { FrameAtLeast(base + n) }; Seek{s} -> FrameExactly(s)), deadline now + d, reply, origin Api}. Else reply Ok(None) immediately.
     `base` = the step the engine will be at when it starts this command: the target of the LAST pending entry if it is a Step/Seek expectation (FrameAtLeast(t) / StatsAfterFrame{target: t} / FrameExactly(t)), 0 if it is Built, else `current_step`. (Without this, a Step queued behind another pending Step would resolve on the first Frame of its own output.)
  Pause never shortens a Step: the engine processes a Pause written after a Step only once the Step has emitted all its Frames and its Stats (julia §11.4), so a pending Step always resolves on its full output. Only Shutdown cuts a Step short, and `begin_shutdown` fails all pending requests with Closed before writing it. Nothing in the host may rely on a Step ending early.

`start_replay()`: plan = `replay.restore_plan()` into VecDeque; phase Replaying; State(Replaying); `advance_replay()`.
`advance_replay()`: loop: pop front; if none -> `become_ready()`; else write it (error -> session_lost); bookkeeping as in issue but WITHOUT ReplayLog updates (no on_branch either); if it has a timeout -> push Pending{origin: Replay} and return (wait for its response); else continue loop.
`become_ready()`: phase Ready; `ever_ready = true`; State(Ready) (Shared.state = Ready, notify Condvar); if `attempt > 0`: emit `Restarted{attempt, resumed_step: replay.checkpoint_step(), lost_steps: lost_from_step.saturating_sub(replay.checkpoint_step())}`, set `attempt = 0`. Then drain `deferred` in order through `dispatch` (stop draining if the phase leaves Ready).

`session_failed(err)` (failure while starting a session: Spawning/Connecting/Handshaking-timeout):
- `kill_current()`.
- If `!ever_ready` -> `fatal(err)`. Else (this was a restart attempt) -> `schedule_restart(err)`.

`session_lost(err)` (failure of a session in Replaying/Ready):
- If `attempt == 0` (healthy session lost, not a failed replay): `lost_from_step = current_step`. During a failed replay keep the old value.
- `kill_current()`; fail every pending with `Err(err.clone())` (pending.drain); `running = false`.
- emit `EngineLost(err.clone())`; `schedule_restart(err)`.

`schedule_restart(err)`:
- drop `restart_times` entries older than `restart.window`; if `restart_times.len() as u32 >= max_restarts` -> `fatal(RestartLimit{restarts: max_restarts, window_ms, last: Box::new(err)})`; return.
- push now; `attempt += 1`; delay = backoff[min(attempt-1, len-1)] (0 if empty); phase Backoff{until: now + delay, attempt}; State(Backoff{attempt}). When the tick sees `now >= until` -> `launch()`.

`fatal(err)`: `kill_current()`; fail all pending and all deferred Requests with `Err(err.clone())` (deferred Shutdown replies get Ok(())); Shared.fatal = Some(err), state Failed, notify; emit `Failed(err)` and `State(Failed)`. The thread keeps running (so later API calls get Err(fatal)) until it receives Shutdown or the client is dropped (inbox disconnected -> exit loop).

`kill_current()`: drop `stdin` (take), `stream.shutdown(Both)` and drop, if child: `limits::kill_tree(&mut child)`; Shared.child_pid = None.

`begin_shutdown(reply)`: fail all pending with Err(Closed); fail deferred Requests with Err(Closed); if a stream exists, write `Shutdown` (ignore errors); phase ShuttingDown{deadline: now + shutdown_grace, reply}; State(ShuttingDown). Tick: if child exited (try_wait Some) or no child -> finish; if now >= deadline -> `kill_tree` -> finish. finish: drop stdin/stream, child_pid None, state Stopped (notify), emit State(Stopped), reply Ok(()), then exit the supervisor loop (thread returns).

`on_tick()` (every wake-up):
- Spawning/Handshaking deadline passed -> Spawning: `session_failed(StartupTimeout{after_ms, log_tail})`; Handshaking: `session_failed(Timeout{command:"Hello", after_ms})`.
- Child exited (`try_wait` Some(status)) in Spawning -> `session_failed(EngineExitedEarly{..})`; in Handshaking/Replaying/Ready -> `session_lost(Crashed{status: status.code(), log_tail})`.
- Pending head deadline passed -> `session_lost(Timeout{command: command_name(&head.cmd), after_ms: elapsed})`.
- Ready && running && `now - last_event_at > heartbeat_timeout` -> `session_lost(Timeout{command:"heartbeat", after_ms})`.
- Linux, `limits.max_rss_mb` Some(limit), child present, every 500 ms: `tree_rss_bytes(pid)` > limit MiB -> `fatal(MemoryLimit{rss_mb, limit_mb})` (no restart: it would hit the limit again).
- Backoff until passed -> `launch()`; ShuttingDown handled as above.
- Inbox disconnected (client dropped without shutdown): `begin_shutdown(None)` and finish.

`ProcessClient::wait_ready(timeout)`: Condvar `wait_timeout_while` until state in {Ready, Failed, Stopped}. Ready -> Ok(shared.ready.clone().unwrap()); Failed -> Err(fatal.clone()); Stopped -> Err(Closed); timeout -> Err(Timeout{command:"wait_ready", after_ms}).
`send(cmd)`: validate; Shutdown -> `self.shutdown()`; state Stopped -> Err(Closed); Failed -> Err(fatal); `inbox.send(Api::Send(cmd))` (Err -> Closed).
`request(cmd)`: validate; Shutdown -> `self.shutdown().map(|_| None)`; Stopped/Failed as send; create channel; send Api::Request; `reply_rx.recv()` (Err -> Closed).
`shutdown()`: if thread is None -> Ok. Send Api::Shutdown(tx); `rx.recv()` (ignore Err); join thread; set thread None; Ok.
`try_recv` = `events.try_recv().ok()`; `recv_timeout` = `events.recv_timeout(t).ok()`.

### 3.3 Connection state machine

```
                          ProcessClient::spawn()
                                   │
                                   ▼
             ┌────────────── [Spawning] ──stdout "LISTENING p"──▶ [Connecting] ──TCP ok, Hello sent──▶ [Handshaking]
             │                │   │  malformed LISTENING /                 │ connect error                 │ │ │
             │                │   │  exit / stdout EOF / startup timeout   │                               │ │ └─ Ready{protocol!=1} / Error / garbage ──▶ [Failed]*
             │                ▼   ▼                                        ▼                               │ └─── handshake timeout / crash ──▶ session_failed
             │         session_failed(err) ◀───────────────────────────────┘                               │
             │           ever_ready? no ──▶ [Failed]                                                       ▼ Ready{protocol==1}
             │           ever_ready? yes ─┐                                                           [Replaying] ── plan empty / all responses ok ──▶ [Ready]
             │                            │                                                               │ crash/hang/Error/bad lines                 │
             │                            ▼                                                               ▼                                            │
             └──── timer ◀──── [Backoff{attempt}] ◀── schedule_restart ◀── session_lost(err) ◀────────────┴─────── crash | pending deadline | heartbeat ┘
                                                          │                                                           | write timeout | protocol violation
                                                          └─ restarts in window >= max ──▶ [Failed] (RestartLimit)
  [Ready] ── tree RSS > max_rss_mb (Linux) ──▶ [Failed] (MemoryLimit)
  any non-terminal ── shutdown() / client dropped ──▶ [ShuttingDown] ── child exited, or grace expired → kill_tree ──▶ [Stopped]
  [Failed] ── shutdown() ──▶ [Stopped]      (* = never retried: protocol incompatibility)
```

---

## 4. Fake engine (bionet-fake-engine) behaviour

`main_with_args(argv)`: parse args (argv[1] = scenario, then flags). Unknown -> print usage to stderr, return 2.

Launch bookkeeping (only with `--state-dir D`): read `D/launches` (missing = 0), write back n+1; `launch = n+1`. Write (overwrite) `D/codegen_env` with the value of env var `BIONET_CODEGEN_JULIA` (empty file if unset), so tests can check what the host passed. Without state dir, launch = 1. Command log: append `"{launch} {CommandName}[ {detail}]\n"` to `D/cmds.log` for every received command, BEFORE handling it (open/append/close per line so it survives `exit`). detail: LoadComponent -> ir.id; Step -> n; Seek -> s; others none. `first = launch == 1`; "Once" scenarios misbehave only when `first`, otherwise behave as Normal.

Startup (all scenarios):
- Print `fake engine starting` to stdout, flush.
- NoListen: sleep 600 s, return 0.
- ExitBeforeListen: eprintln `boom`, return 3.
- MalformedListen: println `LISTENING notaport`, flush, sleep 600 s.
- Else: bind `TcpListener` on `127.0.0.1:0`, println `LISTENING {port}`, flush stdout.
- Spawn a stdin watcher thread: read stdin to EOF, then `std::process::exit(0)` (lifeline; mirrors what the real engine must do).
- Accept one connection. Spawn a reader thread: BufReader lines -> `serde_json::from_str::<Command>` -> mpsc; on EOF exit(0) via sending a sentinel (main loop exits 0). Unparsable command line: write `{"Error":{"code":"bad_command","message":"..."}}` and continue.
- Main loop: `core = SynthCore::new("fake", "0.0.1", SYNTH_RATE_HZ)`; `rx.recv_timeout(10 ms)`:
  - On command: log it; apply scenario hooks below; else `events = core.handle(&cmd)`; write each as one JSON line (`serde_json::to_string(&ev)` + "\n"), flush. Shutdown -> (IgnoreShutdown: ignore and continue) else return 0.
  - On timeout: if `core.is_running()` write `core.tick(1)` events (one frame per 10 ms, Stats every 10 frames).

Scenario hooks:
| scenario | behaviour |
|---|---|
| Normal | none |
| VersionMismatch | reply to Hello with `Ready{protocol: 999, engine:"fake", engine_version:"0.0.1"}` |
| GarbageOnHello | reply to Hello with the raw line `hello world` |
| CrashOnStepOnce (first) | for Step{n}: loop n times calling `core.handle(&Step{steps:1})` and write only its Frame event (drop its Stats); after writing the frame whose step == crash_at, flush and `std::process::exit(101)`; if the loop ends without reaching crash_at, write one Stats line (as Normal does) |
| HangOnStepOnce (first) | on Step: sleep 600 s (writes nothing) |
| HangDuringRunOnce (first) | on Run: sleep 600 s |
| BadJsonOnce (first) | on each Step: before the normal output write `bad_lines` lines `{not json` |
| HugeLineOnce (first) | on Step: write one line of 8192 `x` characters, then normal output |
| ErrorOnBuild | on Build: write `Error{code:"build_failed", message:"fake build failure"}` (do not call core) |
| AlwaysCrash | after Ready, on the first command other than Hello: `exit(101)` (every launch) |
| IgnoreShutdown | Shutdown is ignored (process keeps running) |
| IdleExitOnce (first) | after answering Hello: sleep 300 ms then `exit(102)` |
| AllocOnce (first) | after answering Hello: allocate `alloc_mb` MiB `Vec<u8>`, write 1 byte every 4096 bytes, keep it alive, continue normal loop |

---

## 5. Headless runner and CLI

### 5.1 run_headless algorithm (exact)
1. `input.validate()` -> Err -> `RunError::Input`. `opts.steps == 0` or `opts.chunk == 0` -> `RunError::Input`.
2. `info = client.engine_info()` -> None -> `RunError::Host(HostError::Closed)`.
3. `recorder = SpikeRecorder::new(&input.network, opts.steps)`; `restarts = 0u32`; `current = 0u64`; `last_ckpt = 0u64`.
4. `drain()` helper: `while let Some(ev) = client.try_recv() { handle(ev) }` where handle: call `on_event(&ev)`; Engine(Frame{step, spikes,..}) -> `recorder.record_frame(step, &spikes)`; Restarted{resumed_step,..} -> `restarts += 1; current = resumed_step; last_ckpt = resumed_step`; Failed(e) -> remember `failed = Some(e)`.
5. `for c in &input.components`: `request(LoadComponent(c.clone()))`; Build: `request(Build(input.network.clone()))`. Errors: recoverable -> `wait_restart()` then retry the same command (the replay log does not contain an unanswered command); others -> `RunError::Host(e)`. After each request `drain()`; if `failed` -> return it.
6. Loop while `current < opts.steps`:
   - `n = min(opts.chunk as u64, steps - current) as u32`; `r = client.request(Step{steps:n})`; handle `r` as below, THEN `drain()` (so a Restarted that arrived after the final Frame overrides `current`); if failed -> return `RunError::Host`.
   - Ok(Some(Event::Frame{step,..})) -> `current = step`; if `current - last_ckpt >= checkpoint_every` -> `client.send(Checkpoint)` (Err -> handle like a request error); `last_ckpt = current`.
   - Ok(other) -> `RunError::Host(Protocol{"unexpected response to Step"})`.
   - Err(e) if e.is_recoverable() -> `wait_restart()` (sets current from Restarted).
   - Err(e) -> `RunError::Host(e)`.
   `wait_restart()`: loop `recv_timeout(min(remaining, 1 s))`, handle each event as in drain; return when a Restarted was handled; `Failed(e)` -> return Err(Host(e)); overall deadline `restart_wait` -> Err(Host(Timeout{command:"restart", ..})). Before looping, run `drain()` once (the Restarted may already be queued).
7. `drain()` once more. `(spikes, divergences) = recorder.finish()`; `total_spikes = sum neurons.len()`; `input_hash = input.input_hash()`; `content_hash = RunResult::compute_content_hash(..)`; fill `RunResult{format:"bionet-result/1", engine: info.engine, engine_version: info.engine_version, protocol: info.protocol, host_version, seed: network.seed, dt_ms: network.dt_ms, steps, input_hash, content_hash, restarts, replay_divergences: divergences, total_spikes, spikes}`. No timestamps anywhere (determinism).

### 5.2 CLI
```
USAGE:
  bionet-cli run <input.json> --steps N --out <result.json> [options]
  bionet-cli --help | --version
OPTIONS:
  --engine-program P      engine executable (default: $BIONET_JULIA or "julia")
  --engine-arg A          engine argument, repeatable; if given, replaces the default arguments
                          (default: --startup-file=no --project=engine-julia engine-julia/src/main.jl)
  --engine-cwd DIR        working directory of the engine (default: current directory)
  --codegen PATH          codegen CLI passed to the engine as BIONET_CODEGEN_JULIA
                          (default: $BIONET_CODEGEN_JULIA, else bionet-codegen-julia next to this executable)
  --startup-timeout-s S   default 120
  --chunk N               steps per Step command, default 1000
  --checkpoint-every N    default 10000
  --max-restarts N        default 3
  --max-rss-mb N          Linux only: kill the engine above this resident memory
  --mock                  use the in-process MockEngine instead of spawning an engine
  --quiet                 do not forward engine logs to stderr
EXIT CODES: 0 ok, 2 usage, 3 input/output, 4 engine startup/handshake, 5 engine runtime
```
Parsing: manual loop over args; every flag with a value errors if the value is missing or unparsable (message names the flag); unknown flag -> Err("unknown option X"); `run` requires exactly one positional (input), `--steps` (> 0) and `--out`. `--help`/`-h` -> Help; `--version`/`-V` -> Version (prints `bionet-cli <CARGO_PKG_VERSION> (protocol 1)`).

`main_with_args` flow:
1. parse; Err -> eprint message + USAGE, return 2. Help -> print USAGE, 0.
2. Read input file (Err -> eprint, 3); `serde_json::from_slice::<RunInput>` (Err -> 3); `validate` (Err -> 3).
3. Client: `--mock` -> `Box::new(MockEngine::new(MockConfig::default()))`. Else HostConfig::new(EngineCommand{program: engine_program.or(BIONET_JULIA).unwrap_or("julia"), args: if engine_args non-empty {engine_args} else default args, cwd: engine_cwd, env: []}) then `.with_codegen(p)` for `p = codegen.or_else(codegen_path)` if Some (nothing added if None), with startup_timeout, restart.max_restarts, limits.max_rss_mb set; `ProcessClient::spawn(cfg)`; `wait_ready(startup + connect + handshake + 5 s)`; Err(e) -> eprint `error: {e}`, shutdown, return `exit_code_for(&e)`.
4. `run_headless(client, &input, &RunOptions{steps, chunk, checkpoint_every, restart_wait: 600 s}, &mut log)` where `log` (unless quiet) prints to stderr: Log -> `[engine {stdout|stderr}] {line}`; Warning -> `[host] warning: {w}`; EngineLost -> `[host] engine lost: {e}`; Restarted -> `[host] engine restarted (attempt {a}), resumed at step {s}`. Progress after each chunk is NOT printed (keeps stderr deterministic for tests).
5. Err -> eprint, shutdown, return 3 for Input/Output, `exit_code_for(e)` for Host.
6. Write `result.to_json_bytes()` to `<out>.tmp`, then `std::fs::rename` to `<out>` (Err -> 3).
7. `client.shutdown()` (ignore error). Print to stdout: `ok steps={steps} spikes={total_spikes} restarts={restarts} content_hash={content_hash}`. Return 0.
`exit_code_for(e)`: `e.is_startup()` -> 4 else 5.

---

## 6. OS limits: what is and is not enforced (copy this table into limits.rs module docs and NEEDS.md)

| Protection | Linux | Windows | How |
|---|---|---|---|
| Wall-clock deadlines per command, startup, handshake, heartbeat while running | yes | yes | supervisor watchdog |
| Kill on hang/crash/limit | yes | yes | Child::kill + tree kill |
| Kill grandchildren (e.g. juliaup launcher -> real julia) | best effort: descendants found via /proc ppid scan, `kill -KILL`; PID reuse race possible; descendants that re-parent away (double fork) are missed | best effort: `taskkill /T /F` | no Job Objects / cgroups without extra deps |
| Orphan prevention if the host itself dies (kill -9, crash) | only with engine cooperation: engine must exit on stdin EOF and on TCP EOF | same | stdin pipe held open as lifeline |
| Memory cap | host-side polling of process-tree VmRSS every 500 ms -> kill + Failed; can overshoot between polls | NOT enforced (needs Job Objects or psapi) | /proc |
| Hard rlimits (RLIMIT_AS/DATA/CPU/NOFILE) | NOT enforced (needs libc/prlimit); RLIMIT_AS also breaks Julia's large virtual reservations | NOT enforced | |
| CPU time cap | NOT enforced (deadlines bound wall time instead) | NOT enforced | |
| Network isolation (engine opening other sockets) | NOT enforced; host only ever connects to 127.0.0.1 | NOT enforced | |
| Filesystem sandbox / seccomp / AppContainer | NOT enforced | NOT enforced | |
| Bounded memory from protocol | yes: max_line_bytes (64 MiB) per line, log lines capped at 1 MiB | yes | read_line_capped |
| Console window suppression | n/a | yes: CREATE_NO_WINDOW | std CommandExt |

Stance: the engine is trusted code (Julia, kernels generated only from whitelisted ComponentIr). These limits give robustness against bugs (hangs, leaks, crashes), not security against a malicious engine.

---

## 7. Failure matrix

All tests use the fake engine binary via `support::fake_config(scenario, extra_args, state_dir)` with these test timeouts: startup 10 s, connect 5 s, handshake 5 s, load_component 5 s, build 5 s, step_base 3 s, per_step 1 ms, heartbeat 1 s, write 2 s, shutdown_grace 2 s, max_bad_lines 3, restart {max_restarts 3, window 60 s, backoff [0, 100 ms, 100 ms]}.

| # | Failure | Detection | Expected behaviour | Test |
|---|---|---|---|---|
| F1 | Program missing | Command::spawn Err | Failed(Spawn), no restart | `startup::program_not_found` |
| F2 | Engine never prints LISTENING | startup deadline | kill, Failed(StartupTimeout) | `startup::startup_timeout` |
| F3 | Engine exits before LISTENING | stdout EOF / try_wait | Failed(EngineExitedEarly{status 3, tail has "boom"}) | `startup::exit_before_listen` |
| F4 | Malformed LISTENING line | is_listen_attempt | kill, Failed(StartupFailed) | `startup::malformed_listen` |
| F5 | Protocol version mismatch | Ready.protocol != 1 | kill, Failed(VersionMismatch{host 1, engine 999}), never retried | `startup::version_mismatch` |
| F6 | Garbage instead of Ready | decode error in Handshaking | kill, Failed(Handshake), never retried | `startup::garbage_on_hello` |
| F7 | Crash during Step | WireClosed / try_wait | pending request Err(Crashed{101}), EngineLost, Backoff, respawn, replay (Load, Build, Seek{checkpoint}), Restarted{resumed=checkpoint, lost} | `restart::crash_mid_step_restart_and_replay` |
| F8 | Crash while idle | try_wait/WireClosed with no pending | EngineLost + Restarted without any API call | `restart::crash_while_idle_detected` |
| F9 | Commands during restart | deferred queue | request issued after crash completes once Ready, from resumed step | `restart::commands_during_restart_are_deferred` |
| F10 | Crash loop | restart window | Failed(RestartLimit{restarts 2 when max 2}) after exactly 3 launches | `restart::restart_limit` |
| F11 | Hang during Step | pending deadline | Err(Timeout{"Step"}), child killed, restart, works after | `watchdog::hang_on_step` |
| F12 | Hang during Run | heartbeat (no event > 1 s while running) | EngineLost(Timeout{"heartbeat"}), restart, state Ready, not running | `watchdog::heartbeat_during_run` |
| F13 | Single bad JSON line | decode error | Warning, request still succeeds, no restart | `protocol::bad_json_tolerated` |
| F14 | Too many bad lines | bad_lines > max | Err(Protocol), restart | `protocol::bad_json_exceeds_limit` |
| F15 | Oversized line | read_line_capped TooLong | Err(Protocol "too long"), restart | `protocol::huge_line` |
| F16 | Engine Error reply | Event::Error with pending head and code in `wire::error_codes_for(head)` | Err(EngineError{"build_failed"}), still Ready, no restart | `session::engine_error_not_fatal` |
| F17 | Engine ignores Shutdown | grace deadline | kill_tree, Stopped, shutdown() Ok | `shutdown::shutdown_kill_if_ignored` |
| F18 | Client dropped | Drop -> shutdown | child gone | `shutdown::drop_kills_child` |
| F19 | Memory runaway (Linux) | tree RSS poll | kill, Failed(MemoryLimit), no restart | `limits_it::memory_limit` |
| F20 | Invalid command from caller | validate_command | Err(InvalidCommand) synchronously, nothing sent | unit `wire::tests::validate_rejects` + `session::invalid_command_rejected` |
| F21 | Engine Error from a fire-and-forget command while a request is pending | code not in `wire::error_codes_for(head)` | forwarded as `Engine(Error)` (Warning during replay), pending request unaffected, no restart | `session::unattributed_error_forwarded`, `restart::unattributed_error_during_replay_is_warning` |

---

## 8. Ordered steps (each with its tests)

Verification checkpoints V1..V5 are where you run commands (section 9). Between them, only edit.

### Step 1: crate skeleton
Create `Cargo.toml` (1.1), `lib.rs` (1.2) and one file per module. Steps 2-8 fill the pure modules before V1; modules not yet implemented at V1 (fake, spawn, supervisor, runner, cli) may contain only `// implemented in step N` and no items, with their `pub use` lines in lib.rs commented out until the step that implements them. Never leave `todo!()`/`unimplemented!()` in finished code. Write both bin files as one-liners (bin bodies `fn main() {}` until steps 9/12).
Test: none yet (compiles at V1).

### Step 2: sha256.rs
Unit tests (`#[cfg(test)] mod tests`):
- `empty`: `sha256_hex(b"")` == `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- `abc`: == `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`
- `two_block`: input `abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq` == `248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1`
- `million_a_incremental`: 1000 updates of 1000 `a` bytes == `cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0`; also odd chunking (updates of 1, 63, 64, 65 bytes cycling) of `two_block` input gives the same hash as one-shot.
- `hash_string_prefix`: `hash_string(b"abc")` starts with `sha256:` and has length 71.

### Step 3: error.rs, config.rs, client.rs, wire.rs
Unit tests:
- config `default_engine_command`: with BIONET_JULIA unset (do not set env vars in tests; just assert `program == std::env::var("BIONET_JULIA").ok().filter(|s| !s.is_empty()).unwrap_or("julia".into())`), args == `["--startup-file=no","--project=engine-julia","engine-julia/src/main.jl"]`; `env` has a `BIONET_CODEGEN_JULIA` entry iff `codegen_path()` is Some, with that value.
- config `resolve_codegen_cases` (temp dir `std::env::temp_dir().join(format!("bionet-host-cg-{}-{}", std::process::id(), nanos))`, removed at the end): `resolve_codegen(Some("/x/cg"), None)` == Some("/x/cg"); `Some("")` and no exe -> None; exe = `<dir>/app` with no sibling -> None; after creating the file `<dir>/bionet-codegen-julia{EXE_SUFFIX}` -> Some(that path) (also with env `Some("")`); env `Some("/x/cg")` wins over an existing sibling.
- config `with_codegen_replaces`: `EngineCommand{env: [("A","1"),("BIONET_CODEGEN_JULIA","/old")], ..}.with_codegen("/new")` -> env == [("A","1"),("BIONET_CODEGEN_JULIA","/new")]; on an empty env it adds the entry.
- config `timeout_for_values`: default cfg: Step{100} -> 30 s + 500 ms; Seek{2000} -> 30 s + 10 s; LoadComponent -> 120 s; Build -> 60 s; Pause/Run/SetParam/Probe/Checkpoint -> None.
- wire `parse_listening_cases`: "LISTENING 5000" -> Some(5000); "LISTENING 5000\r" -> Some(5000); "  LISTENING 1 " -> Some(1); "LISTENING 0" -> None; "LISTENING 70000" -> None; "LISTENING abc" -> None; "LISTENING  5" (two spaces) -> None; "listening 5" -> None; "Precompiling X" -> None. `is_listen_attempt("LISTENING abc")` true, `is_listen_attempt("Precompiling")` false.
- wire `encode_shapes`: Pause -> `"Pause"\n`; Hello{1} -> `{"Hello":{"protocol":1}}\n`; Step{5} -> `{"Step":{"steps":5}}\n`; `encode_command(&LoadComponent(minimal_component("a", Neuron)))` contains exactly one b'\n', at the end.
- wire `decode_cases`: Ready JSON -> Ok(Some(Ready{protocol:1,..})); Frame JSON with spikes [["exc",[1,2]]] -> fields match; `{not json` -> Err; Stats with `null` field -> Err; `"   \r"` -> Ok(None); invalid UTF-8 `[0xff,0xfe]` -> Err.
- wire `read_line_capped_cases`: "ab\ncd\n" cap 10 -> Line "ab", Line "cd", Eof; "abc" -> Line "abc", Eof; cap 4, "abcdefgh\nxy\n" -> TooLong, Line "xy", Eof; "ab\r\n" -> Line "ab". Use `std::io::Cursor` wrapped in `BufReader::with_capacity(3, ..)` for one case to exercise refills.
- wire `validate_rejects`: Hello, Step{0}, Run{speed:-1.0}, Run{speed:f64::INFINITY}, Run{speed:f64::NAN}, SetParam{value: NAN} -> Err(InvalidCommand{..}); Step{5}, Run{speed:0.0}, Pause, Shutdown -> Ok.
- wire `error_code_table`: `error_codes_for` matches the table in 2.4 exactly for one representative of every Command variant (assert full slices); `error_belongs_to(&Step{steps:1}, "kernel_runtime")` true, `(&Step{..}, "unknown_pop")` false, `(&Build(..), "codegen_error")` true, `(&Seek{step:3}, "seek_failed")` true, `(&LoadComponent(..), "not_built")` false; `"internal"`, `"bad_json"`, `"unknown_command"` belong to no command; Pause and Shutdown have empty sets.
- error `recoverable_classes`: Crashed/Timeout{"Step"}/Protocol/Io -> true; Timeout{"wait_ready"}, EngineError, VersionMismatch, RestartLimit, MemoryLimit, Closed -> false. `is_startup` true for VersionMismatch, Handshake, StartupTimeout, Timeout{"Hello"}; false for Crashed.

### Step 4: synth.rs and testing.rs
Unit tests:
- `synth_deterministic`: two calls with equal args are equal; output strictly ascending; seed 1 vs seed 2 differ for size 1000, rate 100 Hz, dt 1.
- `synth_rate`: size 10000, rate 20 Hz, dt 1 ms (p 0.02): count in 150..=250.
- `synth_zero_rate`: rate 0 -> empty; rate 1e6 -> all neurons (p clamps to 1, threshold 2^53, every h>>11 < 2^53).
- `estimate_synapses_sample`: sample_network -> 160.
- `fnv1a64_vectors`: `fnv1a64(b"")` == 0xcbf29ce484222325; `fnv1a64(b"a")` == 0xaf63dc4c8601ec8c; `fnv1a64(b"foobar")` == 0x85944171f73967e8.
- `component_loaded_hash_format`: SynthCore LoadComponent -> ComponentLoaded.hash has length 16, every char in `0-9a-f`, equals `format!("{:016x}", fnv1a64(&serde_json::to_vec(&ir).unwrap()))`; a different ir.version gives a different hash.
- `core_pause_after_step`: after Build, `handle(Step{50})` then `handle(Pause)` -> the Step output is 50 Frames + 1 Stats and Pause returns [] (a Pause never shortens a Step).
- `core_build_and_step`: SynthCore: Hello -> Ready{protocol 1, engine "fake"}; load both components; Build -> Built{neurons 100, synapses 160, bytes 8960}; Step{3} -> 3 Frames (steps 1,2,3, t_ms 1.0..3.0) + 1 Stats; frame spikes equal synth_spikes per pop (omitting empty pops).
- `core_errors`: Step before Build -> Error not_built; Build with missing "test.syn" -> Error unknown_component; SetParam pop "nope" -> Error unknown_pop.
- `core_seek_and_probe`: after Step{10}, Probe{exc, v, [0,3]}, Seek{4} -> one Frame{step 4, spikes empty, probes [("exc.v", [synth_probe(4.0,0), synth_probe(4.0,3)])]}; then Step{1} -> Frame step 5.
- `core_run_tick`: Run -> tick(25) gives 25 frames + 2 Stats; Pause -> tick(5) empty.
- `expected_spikes_matches_core`: expected_spikes(sample_run_input(7), 50, 20.0) equals what a SpikeRecorder fed with core Step{50} frames produces (finish()).

### Step 5: mock.rs
Unit tests:
- `mock_ready`: wait_ready -> Ok(engine "mock", protocol 1); first try_recv is State(Ready); state() Ready.
- `mock_request_flow`: request Load x2 -> Ok(Some(ComponentLoaded{id})); Build -> Built{neurons:100}; Step{10} -> Ok(Some(Frame{step:10})); drain: exactly 10 Frame events with steps 1..=10 in order, spikes equal synth.
- `mock_errors`: Step before Build -> Err(EngineError{code:"not_built",..}); Build with unknown component -> Err(EngineError{code:"unknown_component",..}).
- `mock_run_pause` (two parts):
  (a) load + build + drain; send Run{speed:0.0}; call try_recv exactly once (returns Some(Engine(Frame{step:1}))); send Pause; drain until None. Total Frames seen including the first: between 1 and 64 inclusive (one pump adds at most max_frames_per_poll). Then try_recv returns None twice in a row and current_step is unchanged between those calls.
  (b) fresh mock, load + build + drain; send Run{speed:0.0}; call try_recv 200 times collecting Frames: at least 64 Frames, steps strictly consecutive starting at 1.
- `mock_seek`: Step{10}, Seek{5} -> Ok(Some(Frame{step:5, spikes empty})); Step{1} -> Frame step 6 with synth spikes of step 6.
- `mock_shutdown`: shutdown Ok, state Stopped, send(Pause) -> Err(Closed), shutdown again Ok.
- `mock_inject`: inject(Restarted{attempt:1,resumed_step:3,lost_steps:2}) -> try_recv returns it (after the initial State(Ready)).
- `mock_is_object_safe`: `let mut c: Box<dyn EngineClient> = Box::new(MockEngine::new(Default::default()));` compiles and wait_ready Ok.

### Step 6: replay.rs
Unit tests (compare plans via `command_name` + key fields with a helper `fn sig(c:&Command)->String` producing e.g. "Load test.lif@0.1.0", "Build", "Probe exc.v", "Seek 100", "SetParam exc.tau=2"):
- `empty_plan`: new log -> [] and checkpoint 0.
- `component_upsert_keeps_position`: load A(v0.1.0), B, A(v0.2.0) -> ["Load A@0.2.0","Load B"].
- `build_probe_checkpoint`: load A; build; probe exc.v; checkpoint at 100 -> [Load A, Build, Probe exc.v, Seek 100].
(In these tests every `set_param at k` means `on_branch(k)` then `on_set_param(k, ..)`, as the supervisor does.)
- `params_piecewise`: build; set_param at 0 (p=1), at 40 (p=2), checkpoint 100, set_param at 150 (p=3) -> [Load, Build, SetParam p=1, Seek 40, SetParam p=2, Seek 150, SetParam p=3, Seek 100].
- `rebuild_clears`: after the previous state, on_built again -> plan == [Load.., Build]; checkpoint 0.
- `seek_keeps_stamps`: build; set_param at 40 (p=2); checkpoint 100; on_seek(30) -> checkpoint 30; plan [Load, Build, Seek 40, SetParam p=2, Seek 30].
- `seek_forward_keeps_log`: build; set_param at 40 (p=2); on_seek(200) -> plan [Load, Build, Seek 40, SetParam p=2, Seek 200].
- `branch_after_seek_drops_future`: build; set_param at 10 (p=1), at 40 (p=2); checkpoint 100; on_seek(30); on_branch(30) -> checkpoint 30; plan [Load, Build, Seek 10, SetParam p=1, Seek 30]; then set_param at 30 (p=5) -> [Load, Build, Seek 10, SetParam p=1, Seek 30, SetParam p=5].
- `branch_keeps_equal_stamp`: build; set_param at 30 (p=1); on_seek(30); on_branch(30) -> the p=1 entry stays (stamp == current step, like julia).
- `branch_at_head_is_noop`: build; set_param at 40 (p=2); checkpoint 60; on_branch(60) -> plan unchanged ([Load, Build, Seek 40, SetParam p=2, Seek 60]).
- `no_build_no_params`: on_set_param/on_probe before on_built are ignored.

### Step 7: record.rs
Unit tests:
- `sorts_within_step`: record (1, [("exc",[5,2])]) -> exc steps [1,1], neurons [2,5].
- `out_of_order_frames`: step 2 then step 1 -> steps ascending.
- `duplicates`: identical duplicate -> divergences 0 and no duplication; different duplicate -> divergences 1, first kept.
- `ignored_frames`: step 0, step > steps, unknown pop -> ignored() == 3, result unchanged.
- `empty_pops_present`: finish() has an entry for every pop, even without spikes.
- `content_hash_scope`: two RunResults differing only in engine/engine_version/restarts -> same compute_content_hash; flipping one neuron index -> different; seed change -> different.
- `input_hash_canonical`: `serde_json::to_string(&sample_run_input(1))` and `serde_json::to_string_pretty(..)` parse back to RunInputs with equal input_hash; also the hand-written text `{"network": <compact network json>, "components": <compact components json>, "format": "bionet-run/1"}` (keys in a different order, built with `format!`) gives the same input_hash. sample_run_input(2) gives a different one.
- `result_roundtrip`: RunResult -> to_json_bytes -> from_slice equals original; bytes end with '\n'.
- `validate_input`: wrong format, unknown component in pop, unknown proj.pre, dt 0, duplicate pop id -> Err containing the offending id/field; sample_run_input -> Ok.

### Step 8: limits.rs
Unit tests:
- `parse_vmrss_cases`: "Name:\tx\nVmRSS:\t  2048 kB\n" -> Some(2_097_152); no VmRSS line -> None.
- `parse_stat_ppid_cases`: "1234 (my (weird) proc) S 77 1 1" -> Some(77); "garbage" -> None.
- `#[cfg(target_os = "linux")] self_rss_positive`: `tree_rss_bytes(std::process::id())` is Some(x) with x > 1 MiB.
- `#[cfg(target_os = "linux")] process_tree_contains_child`: spawn `sleep 30` (std Command), `process_tree(std::process::id())` contains its pid; `kill_tree(&mut child)` returns; `/proc/<pid>` no longer exists.

**V1** (after steps 1-8): `dn1-build check`, then nextest filtered to unit tests: `cargo nextest run -p bionet-host --lib`.

### Step 9: fake.rs + bin/bionet-fake-engine.rs
Exactly as section 4. Unit test in fake.rs: `parse_fake_args_cases`: `["normal"]` -> Normal with defaults (crash_at 150, bad_lines 1, alloc_mb 512); `["crash-on-step-once","--state-dir","/x","--crash-at","20"]` parsed; `["nope"]` -> Err; every scenario round-trips through `name()`/`parse()`.

### Step 10: spawn.rs + supervisor.rs, part A (startup, handshake, requests, shutdown)
Implement section 3 fully except restart scheduling may initially call `fatal` (replace in step 11).
Integration test support (`tests/it/support.rs`):
- `pub fn fake_bin() -> &'static str { env!("CARGO_BIN_EXE_bionet-fake-engine") }`
- `pub struct TestDir(PathBuf)`: `new(name)` = `std::env::temp_dir().join(format!("bionet-host-it-{}-{}-{}", name, std::process::id(), nanos))`, create_dir_all; Drop removes recursively (ignore errors).
- `pub fn fake_config(scenario: &str, extra: &[&str], dir: &TestDir) -> HostConfig` (timeouts per section 7; args = [scenario, "--state-dir", dir] + extra).
- `pub fn cmd_log(dir: &TestDir) -> Vec<(u32, String)>` parses `cmds.log` lines into (launch, rest).
- `pub fn launches(dir) -> u32`.
- `pub fn wait_for(client, timeout, pred: impl FnMut(&HostEvent) -> bool) -> Option<HostEvent>` drains via recv_timeout(50 ms) until pred matches or timeout; returns the match.
- `#[cfg(target_os="linux")] pub fn pid_alive(pid: u32) -> bool` = `/proc/{pid}` exists and its `status` State line does not contain "Z".
- `pub fn wait_pid_gone(pid, timeout) -> bool` polling every 20 ms.
- `pub fn load_and_build(c: &mut dyn EngineClient)` using testing::sample_run_input(42).

Tests (`startup.rs`, `session.rs`, `shutdown.rs`):
- `startup::happy_path_handshake`: `ProcessClient::start(fake_config("normal"))` Ok; engine_info == ReadyInfo{1,"fake","0.0.1"}; state Ready; a `Log{Stdout, "fake engine starting"}` event is in the stream (wait_for 2 s); `child_pid()` Some.
- `startup::program_not_found`: program "/nonexistent/bionet-engine-xyz" -> start Err(Spawn{program,..}); elapsed < 2 s.
- `startup::startup_timeout`: no-listen, startup_timeout 1 s -> Err(StartupTimeout{..}); elapsed in [1 s, 5 s); launches == 1.
- `startup::exit_before_listen`: Err(EngineExitedEarly{status: Some(3), log_tail}) and `log_tail.iter().any(|l| l.contains("boom"))`.
- `startup::malformed_listen`: Err(StartupFailed{message,..}) with message containing "LISTENING"; elapsed < 5 s.
- `startup::version_mismatch`: Err(VersionMismatch{host:1, engine:999, ..}); launches == 1 after an extra 500 ms wait (never retried).
- `startup::garbage_on_hello`: Err(Handshake{..}); launches == 1.
- `session::load_build_step`: start normal; request Load x2 -> ComponentLoaded ids "test.lif","test.syn"; Build -> Built{neurons 100, synapses 160}; Step{20} -> Frame{step 20}; drain (try_recv until None, after the request returned) collects Frames with steps exactly 1..=20 once each, spikes == synth_spikes per pop.
- `session::engine_error_not_fatal`: error-on-build; Load x2 ok; Build -> Err(EngineError{code:"build_failed",..}); state Ready; an `Engine(Event::Error{..})` is in the stream; no EngineLost/Restarted within 500 ms; another request(LoadComponent) Ok.
- `session::step_error_attributed`: normal; Load x2 (no Build); request(Step{5}) -> Err(EngineError{code:"not_built",..}) (code in the Step set); state Ready.
- `session::unattributed_error_forwarded`: normal; load_and_build; drain; send(SetParam{pop:"nope", name:"x", value:1.0}); request(Step{5}) -> Ok(Some(Frame{step:5})) (the fake answers the SetParam with Error unknown_pop before the Step output; `unknown_pop` is not in the Step set, so it must not fail the Step); the drained stream contains `Engine(Event::Error{code:"unknown_pop",..})` before the Frame of step 1; no EngineLost within 300 ms.
- `session::step_while_running_resolves_on_stats`: normal; load_and_build; send(Run{speed:0.0}); wait_for(5 s) an `Engine(Frame{step >= 30})`; r = request(Step{5}) -> Ok(Some(Frame{step: k})); collect every event that was in the stream when request returned (try_recv until None): the last Frame among them has step k and is followed by a Stats; k >= 35; over the next 300 ms no Frame arrives (the engine is paused after the Step).
- `session::pause_does_not_cut_step`: normal; load_and_build; drain; send(Step{200}); send(Pause); request(Step{10}) -> Ok(Some(Frame{step:210})) (queued behind the first Step: target = 200 + 10, see `base` in 3.2); the drained Frames have steps exactly 1..=210, each once.
- `session::invalid_command_rejected`: request(Step{0}) -> Err(InvalidCommand); cmd_log has no "Step".
- `session::fire_and_forget_returns_none`: after build, request(Checkpoint) -> Ok(None); request(Probe{exc,v,[0]}) -> Ok(None); then Step{1} frame has probes [("exc.v",[..1 value])].
- `shutdown::clean_shutdown`: start normal; pid = child_pid; shutdown() Ok in < 1.5 s; state Stopped; last cmd_log entry is (1,"Shutdown"); linux: wait_pid_gone(pid, 2 s); send(Pause) -> Err(Closed); shutdown() again Ok.
- `shutdown::shutdown_kill_if_ignored`: ignore-shutdown, grace 500 ms; shutdown() Ok, elapsed in [500 ms, 3 s); linux: pid gone.
- `shutdown::drop_kills_child`: start normal, take pid, drop client; linux: wait_pid_gone(pid, 3 s).

**V2**: `dn1-build check`; `cargo nextest run -p bionet-host` (unit + startup/session/shutdown).

### Step 11: supervisor part B (restart, replay, watchdog, protocol, limits)
Implement `session_lost`, `schedule_restart`, Backoff, `start_replay`/`advance_replay`, Restarted, heartbeat, bad-line counting, TooLong, RSS polling.
Tests:
- `restart::crash_mid_step_restart_and_replay`: crash-on-step-once (crash_at 150). load_and_build; Step{100} -> Frame 100; send(Checkpoint); request(Step{100}) -> Err(Crashed{status: Some(101), ..}); wait_for(10 s) Restarted{attempt:1, resumed_step:100, lost_steps:50}; state Ready; launch-2 entries of cmd_log == ["Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "Seek 100"]; then request(Step{10}) -> Frame{step:110}; drained frames 101..=110 equal synth; an EngineLost(Crashed{..}) event preceded Restarted.
- `restart::unattributed_error_during_replay_is_warning`: crash-on-step-once (crash_at 150). load_and_build; send(SetParam{pop:"nope", name:"x", value:1.0}) (recorded at stamp 0); request(Step{100}) -> Frame 100 (the unknown_pop Error is forwarded unattributed); send(Checkpoint); request(Step{100}) -> Err(Crashed{..}); wait_for(10 s) Restarted{attempt:1, resumed_step:100, ..}; a `Warning` containing "unknown_pop" arrived between EngineLost and Restarted (the replayed SetParam fails while the replay Seek is pending; `unknown_pop` is not in the Seek set, so the replay continues); launches == 2; launch-2 cmd_log == ["Hello", "LoadComponent test.lif", "LoadComponent test.syn", "Build", "SetParam", "Seek 100"].
- `restart::crash_while_idle_detected`: idle-exit-once; start; wait_for(5 s) EngineLost(Crashed{status: Some(102),..}) then Restarted{attempt:1, resumed_step:0, ..}; launches == 2; no API calls made.
- `restart::commands_during_restart_are_deferred`: crash-on-step-once, crash_at 150: load_and_build; Step{100}; Checkpoint; Step{100} -> Err(Crashed); immediately request(Step{1}) (no waiting) -> Ok(Some(Frame{step:101})).
- `restart::restart_limit`: always-crash, max_restarts 2. `start` Ok (the fake crashes only on the first command after Hello). Replay plans are empty because nothing ever succeeded, so each relaunch reaches Ready and only crashes when given a command. Therefore: issue `request(LoadComponent(test.lif))` three times in a row; each returns Err(Crashed{status: Some(101), ..}) (requests made during Backoff are deferred and sent when the next launch is Ready). After the third crash, `schedule_restart` finds 2 restarts in the window -> Failed. Assert: wait_for(10 s) Failed(RestartLimit{restarts: 2, ..}); state Failed; request(Pause) -> Err(RestartLimit{..}); launches == 3.
- `watchdog::hang_on_step`: hang-on-step-once, step_base 1 s; pid1 = child_pid; load_and_build; t0; request(Step{10}) -> Err(Timeout{command:"Step",..}); elapsed in [1 s, 4 s); linux: wait_pid_gone(pid1, 2 s); wait_for Restarted{attempt:1, resumed_step:0}; request(Step{10}) -> Frame 10.
- `watchdog::heartbeat_during_run`: hang-during-run-once, heartbeat 1 s; load_and_build; send(Run{speed:0.0}); wait_for(5 s) EngineLost(Timeout{command:"heartbeat",..}); wait_for(5 s) Restarted{attempt:1,..}; state Ready; over the next 300 ms no Frame events arrive (host did not auto-resume Run).
- `watchdog::normal_run_keeps_alive`: normal, heartbeat 1 s; load_and_build; send(Run{speed:0.0}); collect events for 2.5 s: >= 50 Frames, no EngineLost; send(Pause); Ok.
- `protocol::bad_json_tolerated`: bad-json-once --bad-lines 1; load_and_build; Step{5} -> Frame 5; exactly 1 Warning containing "unparsable" in the stream; no Restarted within 300 ms.
- `protocol::bad_json_exceeds_limit`: bad-json-once --bad-lines 4; load_and_build; Step{5} -> Err(Protocol{..}); wait_for Restarted{attempt:1}; Step{5} -> Frame 5.
- `protocol::huge_line`: huge-line-once, max_line_bytes 4096; load_and_build; Step{5} -> Err(Protocol{message}) with message containing "too long"; Restarted follows.
- `limits_it::memory_limit` (`#[cfg(target_os = "linux")]`): alloc-once --alloc-mb 512, max_rss_mb Some(200); start; wait_for(10 s) Failed(MemoryLimit{limit_mb:200, rss_mb}) with rss_mb > 200; launches == 1 after 500 ms; state Failed.

**V3**: `dn1-build check`; full `cargo nextest run -p bionet-host`.

### Step 12: runner.rs, cli.rs, bin/bionet-cli.rs
Unit tests in cli.rs:
- `parse_full`: `run in.json --steps 300 --out r.json --engine-program /x --engine-arg a --engine-arg b --codegen /cg --chunk 50 --checkpoint-every 100 --max-restarts 1 --max-rss-mb 64 --quiet` -> all fields set, engine_args ["a","b"], codegen Some("/cg"). Without `--codegen` -> codegen None.
- `parse_errors`: missing --steps -> Err containing "--steps"; `--codegen` without a value -> Err containing "--codegen"; `--steps 0` -> Err; `--steps x` -> Err containing "--steps"; unknown `--frobnicate` -> Err containing "--frobnicate"; two positionals -> Err; `--help` -> Help; `--version` -> Version.
Unit test in runner.rs (MockEngine, no process):
- `runner_mock_matches_expected`: run_headless(mock, sample_run_input(42), steps 300, chunk 64, checkpoint_every 100) -> spikes == expected_spikes(input, 300, 20.0); engine "mock"; restarts 0; content_hash len 71.
- `runner_handles_injected_restart`: test struct `FlakyMock { inner: MockEngine, step_requests: u32 }` implementing EngineClient by delegating to `inner`, except `request(Step{..})`: increment `step_requests`; on the 3rd one (the inner engine is then at step 128 with chunk 64), do NOT forward it; instead call `inner.request(Seek{step: 64})`, discard every queued inner event (`while inner.try_recv().is_some() {}`; the runner has already drained everything before this request), then `inner.inject(HostEvent::Restarted{attempt: 1, resumed_step: 64, lost_steps: 64})` and return `Err(HostError::Crashed{status: Some(1), log_tail: vec![]})`. Run with steps 300, chunk 64, checkpoint_every 100. Assert: spikes == expected_spikes(input, 300, 20.0), restarts == 1, replay_divergences == 0.
Integration tests `tests/it/cli.rs` (run `env!("CARGO_BIN_EXE_bionet-cli")` via std::process::Command; write `sample_run_input(42)` as JSON into a TestDir):
- `cli_mock_run`: `run in.json --steps 300 --out r.json --mock` -> exit 0; stdout starts with "ok steps=300"; parsed RunResult: engine "mock", protocol 1, steps 300, seed 42, dt_ms 1.0, spikes == expected_spikes, input_hash == input.input_hash().
- `cli_fake_deterministic`: twice `--engine-program <fake_bin> --engine-arg normal --chunk 50` -> both exit 0 and result files byte-identical.
- `cli_fake_equals_mock_hash`: content_hash(fake run) == content_hash(mock run); engine fields differ ("fake" vs "mock").
- `cli_survives_crash`: `--engine-arg crash-on-step-once --engine-arg --state-dir --engine-arg <dir> --chunk 50 --checkpoint-every 100 --steps 300` -> exit 0; restarts 1; replay_divergences 0; content_hash == the normal fake run's; stderr contains "engine restarted".
- `cli_version_mismatch`: `--engine-arg version-mismatch` -> exit 4; stderr contains "protocol".
- `cli_usage_and_input_errors`: no args -> exit 2, stderr contains "USAGE"; missing input file -> exit 3; input file containing `{}` -> exit 3.
- `cli_engine_error`: `--engine-arg error-on-build` -> exit 5; stderr contains "build_failed".
- `cli_restart_limit`: `--engine-arg always-crash --max-restarts 1` -> exit 5; stderr contains "restart".
- `cli_no_partial_output`: in the version-mismatch case, neither `r.json` nor `r.json.tmp` exists.
- `cli_codegen_flag_passed`: `--engine-program <fake_bin> --engine-arg normal --engine-arg --state-dir --engine-arg <dir> --codegen /opt/cg/bionet-codegen-julia --steps 10` -> exit 0; `<dir>/codegen_env` == "/opt/cg/bionet-codegen-julia".
- `cli_codegen_default_discovery`: same without `--codegen` -> `<dir>/codegen_env` == `resolve_codegen(std::env::var("BIONET_CODEGEN_JULIA").ok().as_deref(), Some(Path::new(env!("CARGO_BIN_EXE_bionet-cli"))))` rendered with to_string_lossy, or "" if None.

**V4**: `dn1-build check`; full nextest.

### Step 13: docs/NEEDS.md (lane copy) and module docs
Write `docs/NEEDS.md` with these sections (content fixed below; adjust wording only):
1. **To julia-engine** (assumptions the host relies on; the fake engine implements them):
   - Bind `127.0.0.1:0`, print exactly `LISTENING <port>` + newline on stdout and flush; other stdout/stderr lines are fine before and after (host logs them).
   - One client; JSON lines; serde externally tagged shapes (give the examples from 0.1); never emit NaN/Inf (JSON null breaks the host decoder).
   - Process commands strictly in order. Exactly one response for: LoadComponent -> ComponentLoaded{id same as ir.id} or Error; Build -> Built or Error; Step{n} from step k -> exactly one Frame per step with steps k+1..=k+n, the last one always emitted even with no spikes, then exactly one Stats (the host resolves a Step issued while running on that Stats); Seek{s} -> exactly one Frame{step:s, spikes:[]} after seeking. An Error replaces the response of the failing command. Fire-and-forget commands (Run, Pause, SetParam, Probe, Checkpoint) send nothing unless they fail (then Error).
   - Error codes per command are exactly the julia-engine.md §3.3 table (copied into `wire::error_codes_for`); the host attributes an Error to the pending request only if its code is in that command's set. Adding a code to a command requires updating the host table.
   - A Pause arriving during a Step does not shorten it (processed after the Step's Frames and Stats). Only Shutdown may cut a Step short.
   - Param log semantics the host's ReplayLog mirrors (§10.3-10.4): SetParam stamped with the current step; Seek keeps the log and restores the original timeline's params; Run/Step/SetParam branch (drop entries stamped after the current step) when behind the furthest step.
   - Codegen: the host sets `BIONET_CODEGEN_JULIA` in the engine's environment when it knows the codegen CLI (its own env var, else `bionet-codegen-julia[.exe]` next to the host executable, or `bionet-cli --codegen PATH`); otherwise the variable is absent and the engine falls back to PATH.
   - Frame{step:k} carries spikes emitted while advancing from k-1 to k; t_ms = k*dt; probe keys `"<pop>.<state>"`.
   - While running (after Run until Pause/Step/Seek/Build): emit Frames continuously and Stats at least once per second (heartbeat; host kills after heartbeat_timeout, default 10 s, of silence).
   - Seek in a freshly started engine (state = step 0 after Build) must replay forward deterministically to the target step.
   - Exit when stdin reaches EOF and when the TCP connection closes (orphan prevention); exit 0 within 5 s of Shutdown.
   - Put the thread count in engine_version (e.g. `0.1.0+julia1.13.3+threads4`) since determinism is per thread count and the result file records engine_version.
2. **To coordinator (proto v2 wishlist)**: request ids on Command/Event (Error attribution is FIFO head + per-command code table today, ambiguous for shared codes), Ping/Pong for idle liveness, Checkpointed{step} ack, Stepped ack. Explain the current workarounds (sections 3.2 matching, heartbeat only while running).
3. **To app lane**: how to use `EngineClient` from egui: `ProcessClient::spawn(cfg)` with `cfg.waker = Some(Arc::new(move || ctx.request_repaint()))`; each frame `while let Some(ev) = client.try_recv()` with a budget (e.g. 2000 events), never call `request`/`wait_ready` on the UI thread (blocking), use `send` instead and react to responses in the stream; show HostEvent::EngineLost/Restarted/Failed; the event channel is unbounded so poll every frame; Run is not auto-resumed after a restart; `MockEngine` for app tests (the app writes its own fixtures; `testing::*` exists for this crate's tests and may be used but is not a maintained shared API); `MockEngine::inject` for failure-UI tests; Errors not attributed to a request (e.g. a rejected SetParam) arrive only as `HostEvent::Engine(Event::Error{..})`, so show them from the stream; after a Restarted the engine is at the checkpoint with the parameter log of the lost session, so the next Run/Step drops params stamped after the checkpoint (same as after a Seek back): re-send current slider values if they should hold.
4. **To installer/packaging**: do not ship `bionet-fake-engine`. Ship `bionet-codegen-julia[.exe]` in the same directory as the app and `bionet-cli` executables (the host's sibling discovery passes it to the engine as `BIONET_CODEGEN_JULIA`).
5. **OS limits table** (section 6, verbatim).

Module docs: lib.rs (threading model summary), limits.rs (table), supervisor.rs (state diagram from 3.3).

### Step 14: final verification
**V5**: in parallel: `dn1-build check`; clippy (`-D warnings`) on bionet-host; full nextest; Windows cfg check (section 9.4). Fix everything, rerun only what failed.

---

## 9. Verify commands

### 9.1 Check (sync + cargo check --workspace --all-targets)
```
cd /mnt/c/code/BioNet-host && dn1-build check
```

### 9.2 Tests (after 9.1 has synced the source)
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
export PATH=$HOME/tools/nextest:$PATH
cd ~/code/BioNet-host
CARGO_TARGET_DIR=~/code/targets/BioNet-host-test cargo nextest run -p bionet-host 2>&1 | tail -n 60
EOF
```
Unit tests only (V1): add `--lib`. A single test: append the filter, e.g. `restart::crash_mid_step`.
If nextest is missing: `cargo test -p bionet-host` with the same CARGO_TARGET_DIR.

### 9.3 Clippy (V5 only)
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-host
CARGO_TARGET_DIR=~/code/targets/BioNet-host-clippy cargo clippy -p bionet-host --all-targets --message-format=short -- -D warnings 2>&1 | tail -n 60
EOF
```

### 9.4 Windows cfg compile check (V5 only, once)
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-host
CARGO_TARGET_DIR=~/code/targets/BioNet-host-x86_64-pc-windows-msvc cargo check -p bionet-host --all-targets --target x86_64-pc-windows-msvc --message-format=short 2>&1 | tail -n 30
EOF
```
If this fails because the target's std is not installed on dn1, try `cargo xwin check` with the same arguments; if that also fails for environmental reasons, report it in one line and move on (do not install anything).

V5 runs 9.2, 9.3 and 9.4 as background ssh jobs at the same time (each has its own target dir), then `wait`.

### 9.5 Optional real-engine smoke test (only if engine-julia has landed in your copy; not part of done)
```
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh
cd ~/code/BioNet-host
BIONET_JULIA=$HOME/.juliaup/bin/julia CARGO_TARGET_DIR=~/code/targets/BioNet-host-test cargo run -p bionet-host --bin bionet-cli -- run <input.json> --steps 1000 --out /tmp/bionet-smoke.json --startup-timeout-s 600
EOF
```

---

## 10. Definition of done
- Every unit test of steps 2-9 and 12 and every integration test of steps 10-12 exists with the stated assertions and passes on dn1 (9.2), with no `#[ignore]`.
- `dn1-build check` passes for the whole workspace; clippy `-D warnings` clean for bionet-host; Windows check passes or its environmental failure is reported.
- Public API matches section 2 exactly (names, signatures, derives). The app lane codes against it.
- No dependencies beyond section 0.4. No `unsafe`. No tokio. No files changed outside `crates/bionet-host/**` and `docs/NEEDS.md`.
- No test leaves a fake engine process behind (all tests shut down or drop their clients; integration tests use TestDir cleanup).
- `docs/NEEDS.md` written per step 13; limits table present in limits.rs docs.
- Final report to the coordinator: test counts, any deviations (should be none), the Windows check result, and the NEEDS items.

---

## 11. Pitfalls (read before coding)
1. **Pipes must be drained** for the whole life of the child, or the engine blocks on a full stdout/stderr pipe. Drain threads start immediately at spawn.
2. **Blocking writes**: without `set_write_timeout` a hung engine that stops reading can freeze the supervisor, and with it the watchdog. Always set it before the first write.
3. **Stale messages**: helper threads of a killed child keep sending for a while. Every Inbox message carries `gen`; drop mismatches. Forgetting this produces phantom crashes after a restart.
4. **Forward before reply**: in `on_engine_event` push `HostEvent::Engine` before resolving the pending reply; the runner relies on all Frames of a Step being in the stream when `request` returns.
5. **Replay frames are swallowed** (Replaying phase). Otherwise the CLI recorder would see the seek Frame (empty spikes) as a divergence.
6. **serde shapes**: unit variants are bare strings (`"Pause"`). Do not hand-write JSON in the fake engine except the deliberate bad lines; use serde for everything else.
7. **NaN/Inf**: serde_json writes them as `null`, which then fails to parse as f64. Validate outgoing commands; treat incoming as bad lines.
8. **No `Event: PartialEq`**: tests use `matches!`/field access.
9. **Julia startup is slow** (seconds; first-time precompile can take minutes). Defaults are generous (120 s startup, 120 s LoadComponent). Tests use the fake engine, never Julia.
10. **juliaup launcher**: `julia` on PATH is often a juliaup shim that starts the real julia as a child. `Child::kill` alone would orphan it and RSS would measure the shim. kill_tree and tree RSS handle this best-effort; NEEDS.md recommends pointing `BIONET_JULIA` at the real binary for reliable limits.
11. **Windows console**: without CREATE_NO_WINDOW the GUI app would flash a console window for julia.exe.
12. **`env!("CARGO_BIN_EXE_...")`** only exists in integration tests (tests/), not in `src/` unit tests. All process-spawning tests live in `tests/it/`, except the `sleep 30` test in limits.rs (spawns a system binary, Linux only).
13. **Parallel tests**: nextest runs tests in parallel processes. Every test uses its own TestDir and its own fake engine on an ephemeral port; never fixed ports or shared files.
14. **Timing tests under load**: dn1 is shared. Use `wait_for` with generous upper bounds (seconds), never fixed sleeps as assertions; lower bounds only where the plan states them (deadline tests).
15. **Mutex + channel**: never hold the Shared lock while sending events, replying, or calling the waker (deadlock risk with the UI thread calling `state()`).
16. **Drop must not panic or hang**: `shutdown()` bounds its wait by shutdown_grace plus kill; joining the supervisor is then quick.
17. **Recorder dedupe** keeps the first frame of a step; a restarted deterministic engine must reproduce identical frames, and `replay_divergences` exposes it if not.
18. **`read_until` is unbounded**; use `read_line_capped` everywhere (wire and logs).
19. **Restart counting**: a failure during a restart attempt (startup failure or replay failure) consumes another restart; the window check happens before every attempt.
20. **Don't auto-resume Run** after a restart; report Restarted and let the caller decide.
21. **Error attribution uses the code table**, not just FIFO position: an Error resolves the head only if `wire::error_belongs_to(&head.cmd, code)`. Never fail a replay on an unattributed Error.
22. **Step while running** resolves on the Stats that follows a Frame >= target, not on the Frame itself (in-flight Run frames can reach the target first). Step targets are computed from the last pending Step/Seek target (`base`), not from `current_step` alone.
23. **ReplayLog branch**: call `on_branch(current_step)` for every Run/Step/SetParam written in Ready (before on_set_param), never for replay traffic; `on_seek` never changes stamps.

## 12. Uncertainties (record in final report; do not resolve by changing the design)
- Engine response semantics (one Frame per step, Seek ack Frame, ordered processing, Stats cadence) are host assumptions listed in NEEDS.md; the julia-engine lane may implement differently. The fake engine encodes the assumptions, so a mismatch shows up only in the real-engine smoke test (9.5).
- Error attribution without request ids uses the FIFO head plus the §3.3 code table: a code shared by a fire-and-forget command and the awaited one (e.g. `not_built` from a SetParam sent before a Step) is still attributed to the awaited command. `internal` is never attributed; a request whose command hit it ends by deadline and restart.
- Step issued while running: the implicit pause emits a Stats (if due), and a periodic Run Stats can arrive too; if in-flight Run frames already reached `target` before such a Stats, the Step resolves early on it. Rare in practice (needs >= n frames in flight); a proto Stepped ack would remove it.
- A SetParam the engine rejects (validation runs before maybe_branch!) does not branch in the engine, but the host has already called on_branch and recorded it; the replay then re-sends it (engine rejects it again -> Warning) and may lack future entries the engine kept. Only matters after a restart followed by a forward Seek.
- Idle hangs are only detected at the next awaited command (no Ping in proto v1).
- After a restart the engine has the full parameter log of the lost session but sits at the checkpoint; the next Run/Step branches and drops params stamped after the checkpoint (mirrors julia maybe_branch!), so those settings are lost unless the caller re-sends them.
- Checkpoints sent while Run is active are stamped with the host's view of the current step, which may lag the engine slightly; restore then lands a few steps earlier (still a valid deterministic state).
- Exact RSS and tree-kill behaviour on Windows through the juliaup launcher is untested (no Windows test runner in this lane).
- Whether dn1 has the `x86_64-pc-windows-msvc` std installed for `cargo check --target` is unverified.
