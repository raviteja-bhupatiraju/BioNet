//! Client-facing types and traits.
use crate::error::HostError;
use bionet_proto::{Command, Event};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyInfo {
    pub protocol: u32,
    pub engine: String,
    pub engine_version: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogStream {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnState {
    /// child started, waiting for LISTENING
    Spawning,
    Connecting,
    /// Hello sent, waiting for Ready
    Handshaking,
    /// re-sending LoadComponent/Build/Probe/SetParam/Seek after a restart
    Replaying,
    Ready,
    Backoff { attempt: u32 },
    ShuttingDown,
    /// terminal: shutdown() completed
    Stopped,
    /// terminal: fatal error (see HostEvent::Failed)
    Failed,
}

#[derive(Clone, Debug)]
pub enum HostEvent {
    /// Every engine event outside Replaying (Frames, Stats, responses, Errors).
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
    /// (ComponentLoaded / Built / final Frame / seek Frame) or an attributed Error (-> Err(EngineError)),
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
