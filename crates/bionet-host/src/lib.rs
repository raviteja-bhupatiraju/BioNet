#![forbid(unsafe_code)]
//! Host side of the BioNet engine protocol: spawn and supervise the engine process, a typed client,
//! a watchdog with restart and replay, and the headless runner behind `bionet-cli`.
//!
//! Threading model (see `supervisor` for the state diagram): `ProcessClient` is a thin handle. One
//! supervisor thread owns the child process and the socket writer; it is the only writer. Per child
//! session three helper threads (socket reader, stdout drain, stderr drain) feed the supervisor
//! through one mpsc inbox, tagged with a session generation so stale messages are dropped.
//! The supervisor enforces deadlines (startup, handshake, per command, heartbeat while running),
//! kills hung or crashed engines, restarts them with backoff and replays the session up to the last
//! checkpoint. All results reach the caller as `HostEvent`s on an unbounded channel (poll it every
//! frame) or as the reply of a blocking `request`.
//!
//! Book target (docs/plans/l-host.md): `protocol` applies timed `SetParam` steps by slicing `Step`, `sweep` runs
//! batches of runs over parameter grids (optionally in parallel engine processes), `summary` computes per-run
//! metrics and `export` writes spikes and probes as CSV.
//!
//! `EngineClient` is the object-safe client trait (blocking `request`, non-blocking `send`/`try_recv`);
//! it is implemented by `ProcessClient` (real engine process) and `MockEngine` (in-process synthetic engine).
pub mod cli;
pub mod client;
pub mod config;
pub mod error;
pub mod export;
pub mod fake;
pub mod limits;
pub mod mock;
pub mod protocol;
pub mod record;
pub mod replay;
pub mod runner;
pub mod sha256;
pub mod summary;
pub mod sweep;
pub mod synth;
pub mod testing;
pub mod wire;
mod spawn;
mod supervisor;

pub use client::{ConnState, EngineClient, HostEvent, LogStream, ReadyInfo};
pub use config::{codegen_path, EngineCommand, HostConfig, Limits, RestartPolicy, Waker, CODEGEN_ENV};
pub use error::HostError;
pub use mock::{MockConfig, MockEngine};
pub use protocol::ProtocolCursor;
pub use record::{step_at, PopSpikes, ProbeRecorder, ProbeSpec, ProbeTrace, ProtocolStep, RunInput, RunResult, SpikeRecorder};
pub use summary::{summarize, PopSummary, ProbeSummary, RunSummary};
pub use sweep::{run_sweep, SweepAxis, SweepMode, SweepOptions, SweepPoint, SweepResult, SweepSpec};
pub use runner::{run_headless, RunError, RunOptions};
pub use supervisor::ProcessClient;
