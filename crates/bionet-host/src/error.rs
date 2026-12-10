//! Host error type.
use std::fmt;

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
    /// "write", "heartbeat", "wait_ready", "restart".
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
    pub fn is_recoverable(&self) -> bool {
        match self {
            HostError::Crashed { .. } | HostError::Protocol { .. } | HostError::Io { .. } => true,
            HostError::Timeout { command, .. } => command != "wait_ready",
            _ => false,
        }
    }

    /// Spawn | StartupTimeout | StartupFailed | EngineExitedEarly | Connect | VersionMismatch | Handshake
    /// | Timeout{command == "Hello" or "wait_ready"} => true.
    pub fn is_startup(&self) -> bool {
        match self {
            HostError::Spawn { .. }
            | HostError::StartupTimeout { .. }
            | HostError::StartupFailed { .. }
            | HostError::EngineExitedEarly { .. }
            | HostError::Connect { .. }
            | HostError::VersionMismatch { .. }
            | HostError::Handshake { .. } => true,
            HostError::Timeout { command, .. } => command == "Hello" || command == "wait_ready",
            _ => false,
        }
    }
}

fn tail_suffix(tail: &[String]) -> String {
    if tail.is_empty() {
        return String::new();
    }
    let start = tail.len().saturating_sub(5);
    format!(" [log: {}]", tail[start..].join(" | "))
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostError::Spawn { program, message } => write!(f, "cannot start engine program {program}: {message}"),
            HostError::StartupTimeout { after_ms, log_tail } => {
                write!(f, "engine did not print LISTENING within {after_ms} ms{}", tail_suffix(log_tail))
            }
            HostError::StartupFailed { message, log_tail } => {
                write!(f, "engine startup failed: {message}{}", tail_suffix(log_tail))
            }
            HostError::EngineExitedEarly { status, log_tail } => match status {
                Some(s) => write!(f, "engine exited before LISTENING (exit status {s}){}", tail_suffix(log_tail)),
                None => write!(f, "engine exited before LISTENING (exit status unknown){}", tail_suffix(log_tail)),
            },
            HostError::Connect { port, message } => write!(f, "cannot connect to engine on port {port}: {message}"),
            HostError::VersionMismatch { host, engine, engine_name, engine_version } => write!(
                f,
                "engine protocol version {engine} does not match host protocol version {host} ({engine_name} {engine_version})"
            ),
            HostError::Handshake { message } => write!(f, "engine handshake failed: {message}"),
            HostError::Timeout { command, after_ms } => write!(f, "timeout waiting for {command} after {after_ms} ms"),
            HostError::Crashed { status, log_tail } => match status {
                Some(s) => write!(f, "engine crashed (exit status {s}){}", tail_suffix(log_tail)),
                None => write!(f, "engine crashed (exit status unknown){}", tail_suffix(log_tail)),
            },
            HostError::Protocol { message } => write!(f, "protocol violation: {message}"),
            HostError::EngineError { code, message } => write!(f, "engine error {code}: {message}"),
            HostError::Io { message } => write!(f, "i/o error: {message}"),
            HostError::RestartLimit { restarts, window_ms, last } => write!(
                f,
                "engine restart limit reached: {restarts} restarts within {window_ms} ms; last error: {last}"
            ),
            HostError::MemoryLimit { rss_mb, limit_mb } => {
                write!(f, "engine memory {rss_mb} MiB exceeds limit {limit_mb} MiB")
            }
            HostError::InvalidCommand { message } => write!(f, "invalid command: {message}"),
            HostError::Closed => write!(f, "engine client is closed"),
        }
    }
}

impl std::error::Error for HostError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeout(c: &str) -> HostError {
        HostError::Timeout { command: c.into(), after_ms: 1 }
    }

    #[test]
    fn recoverable_classes() {
        assert!(HostError::Crashed { status: None, log_tail: vec![] }.is_recoverable());
        assert!(timeout("Step").is_recoverable());
        assert!(HostError::Protocol { message: String::new() }.is_recoverable());
        assert!(HostError::Io { message: String::new() }.is_recoverable());
        assert!(!timeout("wait_ready").is_recoverable());
        assert!(!HostError::EngineError { code: String::new(), message: String::new() }.is_recoverable());
        assert!(!HostError::VersionMismatch { host: 1, engine: 2, engine_name: String::new(), engine_version: String::new() }
            .is_recoverable());
        let last = Box::new(timeout("Step"));
        assert!(!HostError::RestartLimit { restarts: 1, window_ms: 1, last }.is_recoverable());
        assert!(!HostError::MemoryLimit { rss_mb: 2, limit_mb: 1 }.is_recoverable());
        assert!(!HostError::Closed.is_recoverable());

        assert!(HostError::VersionMismatch { host: 1, engine: 2, engine_name: String::new(), engine_version: String::new() }
            .is_startup());
        assert!(HostError::Handshake { message: String::new() }.is_startup());
        assert!(HostError::StartupTimeout { after_ms: 1, log_tail: vec![] }.is_startup());
        assert!(timeout("Hello").is_startup());
        assert!(!HostError::Crashed { status: None, log_tail: vec![] }.is_startup());
    }

    #[test]
    fn display_wording() {
        let e = HostError::Crashed { status: Some(101), log_tail: vec!["a".into(), "b".into()] };
        let s = e.to_string();
        assert!(s.contains("engine crashed (exit status 101)") && s.contains("a | b"), "{s}");
        assert!(timeout("Step").to_string().contains("timeout waiting for Step after 1 ms"));
    }
}
