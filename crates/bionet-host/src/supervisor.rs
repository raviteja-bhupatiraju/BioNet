//! The supervisor thread behind `ProcessClient`.
//!
//! Connection state machine:
//! ```text
//!                           ProcessClient::spawn()
//!                                    |
//!                                    v
//!   +------------ [Spawning] --stdout "LISTENING p"--> [Connecting] --TCP ok, Hello sent--> [Handshaking]
//!   |                 |  malformed LISTENING / exit /        | connect error                  |  |  |
//!   |                 |  stdout EOF / startup timeout        |                                |  |  +- Ready{protocol!=1} / Error / garbage --> [Failed]*
//!   |                 v                                      v                                |  +---- handshake timeout / crash --> session_failed
//!   |          session_failed(err) <-------------------------+                                v  Ready{protocol==1}
//!   |            ever_ready? no  --> [Failed]                                           [Replaying] -- plan empty / all responses ok --> [Ready]
//!   |            ever_ready? yes --+                                                       | crash/hang/Error/bad lines                   |
//!   |                              v                                                       v                                              |
//!   +---- timer <---- [Backoff{attempt}] <-- schedule_restart <-- session_lost(err) <------+------ crash | pending deadline | heartbeat -----+
//!                                                  |                                              write timeout | protocol violation
//!                                                  +- restarts in window >= max --> [Failed] (RestartLimit)
//!   [Ready] -- tree RSS > max_rss_mb (Linux) --> [Failed] (MemoryLimit)
//!   any non-terminal -- shutdown() / client dropped --> [ShuttingDown] -- child exited, or grace expired -> kill_tree --> [Stopped]
//!   [Failed] -- shutdown() --> [Stopped]      (* = never retried: protocol incompatibility)
//! ```
use crate::client::{ConnState, EngineClient, HostEvent, LogStream, ReadyInfo};
use crate::config::HostConfig;
use crate::error::HostError;
use crate::limits;
use crate::replay::ReplayLog;
use crate::spawn::{spawn_child, LogTail};
use crate::wire::{
    command_name, decode_line, encode_command, error_belongs_to, event_name, is_listen_attempt, parse_listening,
    read_line_capped, validate_command, LineRead,
};
use bionet_proto::{Command, Event, PROTOCOL_VERSION};
use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::process::{Child, ChildStdin};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

type Reply = mpsc::Sender<Result<Option<Event>, HostError>>;
type ShutdownReply = mpsc::Sender<Result<(), HostError>>;

#[allow(clippy::large_enum_variant)]
pub(crate) enum Inbox {
    Api(ApiMsg),
    Log { gen: u64, stream: LogStream, line: String },
    StdoutEof { gen: u64 },
    Line { gen: u64, result: Result<Option<Event>, String> },
    TooLong { gen: u64 },
    WireClosed { gen: u64, reason: String },
}

pub(crate) enum ApiMsg {
    Send(Command),
    Request(Command, Reply),
    Shutdown(ShutdownReply),
}

pub(crate) struct Shared {
    state: ConnState,
    ready: Option<ReadyInfo>,
    fatal: Option<HostError>,
    child_pid: Option<u32>,
}

type SharedRef = Arc<(Mutex<Shared>, Condvar)>;

fn lock(m: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

enum Expect {
    ComponentLoaded(String),
    Built,
    /// Step issued while not running.
    FrameAtLeast(u64),
    /// Step issued while running: `frame` = latest Frame with step >= target; resolves on the following Stats.
    StatsAfterFrame { target: u64, frame: Option<Event> },
    /// Seek.
    FrameExactly(u64),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Api,
    Replay,
}

struct Pending {
    cmd: Command,
    expect: Expect,
    deadline: Instant,
    started: Instant,
    reply: Option<Reply>,
    origin: Origin,
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Spawning { deadline: Instant },
    Handshaking { deadline: Instant },
    Replaying,
    Ready,
    Backoff { until: Instant },
    ShuttingDown { deadline: Instant },
    Stopped,
    Failed,
}

enum Decision {
    Resolve(Result<Option<Event>, HostError>),
    Warn(String),
    Nothing,
}

struct Supervisor {
    cfg: HostConfig,
    inbox_tx: mpsc::Sender<Inbox>,
    inbox: mpsc::Receiver<Inbox>,
    events: mpsc::Sender<HostEvent>,
    shared: SharedRef,
    phase: Phase,
    gen: u64,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stream: Option<TcpStream>,
    log_tail: LogTail,
    pending: VecDeque<Pending>,
    deferred: VecDeque<ApiMsg>,
    replay: ReplayLog,
    replay_plan: VecDeque<Command>,
    current_step: u64,
    running: bool,
    last_event_at: Instant,
    bad_lines: u32,
    ever_ready: bool,
    attempt: u32,
    restart_times: VecDeque<Instant>,
    lost_from_step: u64,
    last_rss_check: Instant,
    last_child_poll: Instant,
    fatal_err: Option<HostError>,
    shutdown_reply: Option<ShutdownReply>,
    stash: VecDeque<Inbox>,
    finished: bool,
}

fn ms(d: Duration) -> u64 {
    d.as_millis() as u64
}

impl Supervisor {
    // ---------------------------------------------------------------- plumbing

    fn emit(&self, ev: HostEvent) {
        let _ = self.events.send(ev);
        if let Some(w) = &self.cfg.waker {
            w();
        }
    }

    fn set_state(&self, st: ConnState) {
        {
            let (m, cv) = &*self.shared;
            lock(m).state = st.clone();
            cv.notify_all();
        }
        self.emit(HostEvent::State(st));
    }

    fn tail(&self) -> Vec<String> {
        self.log_tail.snapshot()
    }

    fn run(mut self) {
        self.launch();
        while !self.finished {
            let msg = match self.stash.pop_front() {
                Some(m) => Some(m),
                None => self.inbox.recv_timeout(self.next_timeout()).ok(),
            };
            if let Some(m) = msg {
                self.handle(m);
            }
            if self.finished {
                break;
            }
            self.on_tick();
        }
    }

    fn next_timeout(&self) -> Duration {
        let now = Instant::now();
        let mut t = Duration::from_millis(100);
        let mut consider = |at: Instant| {
            t = t.min(at.saturating_duration_since(now));
        };
        match self.phase {
            Phase::Spawning { deadline } | Phase::Handshaking { deadline } | Phase::ShuttingDown { deadline } => consider(deadline),
            Phase::Backoff { until } => consider(until),
            _ => {}
        }
        if let Some(p) = self.pending.front() {
            consider(p.deadline);
        }
        t.max(Duration::from_millis(1))
    }

    fn handle(&mut self, msg: Inbox) {
        match msg {
            Inbox::Api(m) => self.dispatch(m),
            Inbox::Log { gen, stream, line } if gen == self.gen => self.on_log(stream, line),
            Inbox::StdoutEof { gen } if gen == self.gen => self.on_stdout_eof(),
            Inbox::Line { gen, result } if gen == self.gen => self.on_line(result),
            Inbox::TooLong { gen } if gen == self.gen => {
                let text = format!("engine line too long (> {} bytes)", self.cfg.max_line_bytes);
                if self.phase_is_handshaking() {
                    self.fatal(HostError::Handshake { message: text });
                } else if self.phase_is_session() {
                    self.session_lost(HostError::Protocol { message: text });
                }
            }
            Inbox::WireClosed { gen, reason } if gen == self.gen => self.on_wire_closed(reason),
            _ => {}
        }
    }

    fn phase_is_handshaking(&self) -> bool {
        matches!(self.phase, Phase::Handshaking { .. })
    }

    fn phase_is_session(&self) -> bool {
        matches!(self.phase, Phase::Replaying | Phase::Ready)
    }

    // ---------------------------------------------------------------- launch / connect

    fn launch(&mut self) {
        self.gen += 1;
        self.bad_lines = 0;
        self.current_step = 0;
        self.running = false;
        self.replay_plan.clear();
        match spawn_child(&self.cfg.engine, self.gen, self.inbox_tx.clone()) {
            Err(e) => {
                let err = HostError::Spawn { program: self.cfg.engine.program.clone(), message: e.to_string() };
                self.session_failed(err);
            }
            Ok((child, stdin)) => {
                lock(&self.shared.0).child_pid = Some(child.id());
                self.child = Some(child);
                self.stdin = Some(stdin);
                self.phase = Phase::Spawning { deadline: Instant::now() + self.cfg.startup_timeout };
                self.set_state(ConnState::Spawning);
            }
        }
    }

    fn on_log(&mut self, stream: LogStream, line: String) {
        self.log_passive(stream, line.clone());
        if matches!(self.phase, Phase::Spawning { .. }) && stream == LogStream::Stdout {
            if let Some(port) = parse_listening(&line) {
                self.connect(port);
            } else if is_listen_attempt(&line) {
                let tail = self.tail();
                self.session_failed(HostError::StartupFailed {
                    message: format!("malformed LISTENING line: {line}"),
                    log_tail: tail,
                });
            }
        }
    }

    fn log_passive(&mut self, stream: LogStream, line: String) {
        let tag = if stream == LogStream::Stdout { "stdout" } else { "stderr" };
        self.log_tail.push(format!("{tag}: {line}"));
        self.emit(HostEvent::Log { stream, line });
    }

    /// Keep reading log lines for a short while so the tail of a dying child is complete.
    fn settle_logs(&mut self, window: Duration) {
        let end = Instant::now() + window;
        loop {
            let now = Instant::now();
            if now >= end {
                break;
            }
            match self.inbox.recv_timeout(end - now) {
                Ok(Inbox::Log { gen, stream, line }) if gen == self.gen => self.log_passive(stream, line),
                Ok(other) => self.stash.push_back(other),
                Err(_) => break,
            }
        }
    }

    /// The child has exited: process what it already wrote (frames before a crash) until the
    /// socket closes, so `current_step`/`lost_from_step` and delivered events do not depend on
    /// whether the exit poll or the reader thread wins the race. Returns false if handling a
    /// message already ended the session.
    fn drain_wire(&mut self, max: Duration) -> bool {
        let end = Instant::now() + max;
        while self.phase_is_session() {
            let now = Instant::now();
            if now >= end {
                break;
            }
            match self.inbox.recv_timeout(end - now) {
                Ok(Inbox::WireClosed { gen, .. }) if gen == self.gen => break,
                Ok(m @ Inbox::Line { .. }) | Ok(m @ Inbox::TooLong { .. }) => self.handle(m),
                Ok(Inbox::Log { gen, stream, line }) if gen == self.gen => self.log_passive(stream, line),
                Ok(other) => self.stash.push_back(other),
                Err(_) => break,
            }
        }
        self.phase_is_session()
    }

    fn wait_child_exit(&mut self, max: Duration) -> Option<i32> {
        let end = Instant::now() + max;
        loop {
            let c = self.child.as_mut()?;
            if let Ok(Some(st)) = c.try_wait() {
                return st.code();
            }
            if Instant::now() >= end {
                return None;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn on_stdout_eof(&mut self) {
        if matches!(self.phase, Phase::Spawning { .. }) {
            let status = self.wait_child_exit(Duration::from_millis(500));
            self.settle_logs(Duration::from_millis(150));
            let tail = self.tail();
            self.session_failed(HostError::EngineExitedEarly { status, log_tail: tail });
        }
    }

    fn connect(&mut self, port: u16) {
        self.set_state(ConnState::Connecting);
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        let stream = match TcpStream::connect_timeout(&addr, self.cfg.connect_timeout) {
            Ok(s) => s,
            Err(e) => {
                self.session_failed(HostError::Connect { port, message: e.to_string() });
                return;
            }
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_write_timeout(Some(self.cfg.write_timeout));
        let reader = match stream.try_clone() {
            Ok(r) => r,
            Err(e) => {
                self.session_failed(HostError::Connect { port, message: e.to_string() });
                return;
            }
        };
        let (gen, tx, cap) = (self.gen, self.inbox_tx.clone(), self.cfg.max_line_bytes);
        let _ = thread::Builder::new().name("bionet-reader".into()).spawn(move || {
            let mut rd = BufReader::with_capacity(64 * 1024, reader);
            let mut buf = Vec::new();
            loop {
                let msg = match read_line_capped(&mut rd, cap, &mut buf) {
                    Ok(LineRead::Line) => Inbox::Line { gen, result: decode_line(&buf) },
                    Ok(LineRead::TooLong) => Inbox::TooLong { gen },
                    Ok(LineRead::Eof) => {
                        let _ = tx.send(Inbox::WireClosed { gen, reason: "connection closed by engine".into() });
                        return;
                    }
                    Err(e) => {
                        let _ = tx.send(Inbox::WireClosed { gen, reason: e.to_string() });
                        return;
                    }
                };
                if tx.send(msg).is_err() {
                    return;
                }
            }
        });
        self.stream = Some(stream);
        self.last_event_at = Instant::now();
        if let Err(e) = self.write_cmd(&Command::Hello { protocol: PROTOCOL_VERSION }) {
            self.session_failed(e);
            return;
        }
        self.phase = Phase::Handshaking { deadline: Instant::now() + self.cfg.handshake_timeout };
        self.set_state(ConnState::Handshaking);
    }

    fn write_cmd(&mut self, cmd: &Command) -> Result<(), HostError> {
        let Some(stream) = self.stream.as_mut() else {
            return Err(HostError::Io { message: "no connection".into() });
        };
        let started = Instant::now();
        let bytes = encode_command(cmd);
        match stream.write_all(&bytes).and_then(|_| stream.flush()) {
            Ok(()) => Ok(()),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {
                Err(HostError::Timeout { command: "write".into(), after_ms: ms(started.elapsed()) })
            }
            Err(e) => Err(HostError::Io { message: e.to_string() }),
        }
    }

    // ---------------------------------------------------------------- incoming lines

    fn on_line(&mut self, result: Result<Option<Event>, String>) {
        self.last_event_at = Instant::now();
        match result {
            Ok(None) => {}
            Err(desc) => {
                if self.phase_is_handshaking() {
                    self.fatal(HostError::Handshake { message: format!("unparsable first message: {desc}") });
                } else if matches!(self.phase, Phase::Replaying | Phase::Ready | Phase::ShuttingDown { .. }) {
                    self.bad_lines += 1;
                    self.emit(HostEvent::Warning(format!("unparsable engine line #{}: {desc}", self.bad_lines)));
                    if self.bad_lines > self.cfg.max_bad_lines && self.phase_is_session() {
                        self.session_lost(HostError::Protocol {
                            message: format!("more than {} unparsable lines", self.cfg.max_bad_lines),
                        });
                    }
                }
            }
            Ok(Some(ev)) => match self.phase {
                Phase::Handshaking { .. } => match ev {
                    Event::Ready { protocol, engine, engine_version } => {
                        if protocol != PROTOCOL_VERSION {
                            self.fatal(HostError::VersionMismatch {
                                host: PROTOCOL_VERSION,
                                engine: protocol,
                                engine_name: engine,
                                engine_version,
                            });
                        } else {
                            lock(&self.shared.0).ready = Some(ReadyInfo { protocol, engine, engine_version });
                            self.start_replay();
                        }
                    }
                    Event::Error { code, message } => {
                        self.fatal(HostError::Handshake { message: format!("engine refused Hello: {code}: {message}") })
                    }
                    other => self.fatal(HostError::Handshake {
                        message: format!("expected Ready, got {}", event_name(&other)),
                    }),
                },
                Phase::Replaying | Phase::Ready | Phase::ShuttingDown { .. } => self.on_engine_event(ev),
                _ => {}
            },
        }
    }

    fn on_wire_closed(&mut self, reason: String) {
        match self.phase {
            Phase::Handshaking { .. } | Phase::Replaying | Phase::Ready => {
                let status = self.wait_child_exit(Duration::from_millis(500));
                self.settle_logs(Duration::from_millis(150));
                let log_tail = self.log_tail.last(20);
                if log_tail.is_empty() {
                    self.emit(HostEvent::Warning(format!("engine connection lost: {reason}")));
                }
                let err = HostError::Crashed { status, log_tail };
                if self.phase_is_handshaking() {
                    self.session_failed(err);
                } else {
                    self.session_lost(err);
                }
            }
            _ => {}
        }
    }

    fn on_engine_event(&mut self, ev: Event) {
        if let Event::Frame { step, .. } = &ev {
            self.current_step = *step;
        }
        if matches!(self.phase, Phase::Replaying) {
            match &ev {
                Event::Stats { .. } => self.emit(HostEvent::Engine(ev.clone())),
                Event::Error { code, message } => {
                    self.emit(HostEvent::Warning(format!("engine error during replay: {code}: {message}")))
                }
                _ => {}
            }
        } else {
            self.emit(HostEvent::Engine(ev.clone()));
        }
        let decision = match (self.pending.front_mut(), &ev) {
            (Some(p), Event::ComponentLoaded { id, .. }) => match &p.expect {
                Expect::ComponentLoaded(x) if x == id => Decision::Resolve(Ok(Some(ev.clone()))),
                Expect::ComponentLoaded(x) => Decision::Warn(format!("unexpected ComponentLoaded id {id}, expected {x}")),
                _ => Decision::Nothing,
            },
            (Some(p), Event::Built { .. }) if matches!(p.expect, Expect::Built) => Decision::Resolve(Ok(Some(ev.clone()))),
            (Some(p), Event::Frame { step, .. }) => match &mut p.expect {
                Expect::FrameAtLeast(t) if *step >= *t => Decision::Resolve(Ok(Some(ev.clone()))),
                Expect::FrameExactly(s) if *step == *s => Decision::Resolve(Ok(Some(ev.clone()))),
                Expect::StatsAfterFrame { target, frame } if *step >= *target => {
                    *frame = Some(ev.clone());
                    Decision::Nothing
                }
                _ => Decision::Nothing,
            },
            (Some(p), Event::Stats { .. }) => match &mut p.expect {
                Expect::StatsAfterFrame { frame: Some(f), .. } => Decision::Resolve(Ok(Some(f.clone()))),
                _ => Decision::Nothing,
            },
            (Some(p), Event::Error { code, message }) if error_belongs_to(&p.cmd, code) => {
                Decision::Resolve(Err(HostError::EngineError { code: code.clone(), message: message.clone() }))
            }
            (_, Event::Ready { .. }) => Decision::Warn("unexpected Ready".to_string()),
            _ => Decision::Nothing,
        };
        match decision {
            Decision::Resolve(res) => self.resolve_head(res),
            Decision::Warn(w) => self.emit(HostEvent::Warning(w)),
            Decision::Nothing => {}
        }
    }

    fn resolve_head(&mut self, res: Result<Option<Event>, HostError>) {
        let Some(p) = self.pending.pop_front() else { return };
        if let Some(h) = self.pending.front_mut() {
            let dur = h.deadline.saturating_duration_since(h.started);
            h.started = Instant::now();
            h.deadline = h.started + dur;
        }
        if res.is_ok() {
            if let Command::Build(_) = &p.cmd {
                self.current_step = 0;
            }
            if p.origin == Origin::Api {
                match &p.cmd {
                    Command::LoadComponent(ir) => self.replay.on_component_loaded(ir),
                    Command::Build(net) => self.replay.on_built(net),
                    Command::Seek { step } => self.replay.on_seek(*step),
                    _ => {}
                }
            }
        }
        if let Some(r) = &p.reply {
            let _ = r.send(res.clone());
        }
        if p.origin == Origin::Replay {
            match res {
                Err(e) => self.session_lost(e),
                Ok(_) => self.advance_replay(),
            }
        }
    }

    // ---------------------------------------------------------------- API dispatch

    fn dispatch(&mut self, msg: ApiMsg) {
        match self.phase {
            Phase::Stopped => match msg {
                ApiMsg::Request(_, r) => {
                    let _ = r.send(Err(HostError::Closed));
                }
                ApiMsg::Shutdown(r) => {
                    let _ = r.send(Ok(()));
                }
                ApiMsg::Send(_) => {}
            },
            Phase::Failed => match msg {
                ApiMsg::Request(_, r) => {
                    let _ = r.send(Err(self.fatal_err.clone().unwrap_or(HostError::Closed)));
                }
                ApiMsg::Shutdown(r) => self.begin_shutdown(Some(r)),
                ApiMsg::Send(_) => {}
            },
            _ => match msg {
                ApiMsg::Shutdown(r) => self.begin_shutdown(Some(r)),
                m if !matches!(self.phase, Phase::Ready) => {
                    if matches!(self.phase, Phase::ShuttingDown { .. }) {
                        if let ApiMsg::Request(_, r) = m {
                            let _ = r.send(Err(HostError::Closed));
                        }
                    } else {
                        self.deferred.push_back(m);
                    }
                }
                ApiMsg::Send(cmd) => self.issue(cmd, None),
                ApiMsg::Request(cmd, r) => self.issue(cmd, Some(r)),
            },
        }
    }

    /// The step the engine will be at when it starts the next command: the target of the last pending
    /// Step/Seek, 0 behind a pending Build, else `current_step`.
    fn base_step(&self) -> u64 {
        match self.pending.back().map(|p| &p.expect) {
            Some(Expect::FrameAtLeast(t)) | Some(Expect::FrameExactly(t)) => *t,
            Some(Expect::StatsAfterFrame { target, .. }) => *target,
            Some(Expect::Built) => 0,
            _ => self.current_step,
        }
    }

    fn make_pending(&self, cmd: &Command, reply: Option<Reply>, origin: Origin, was_running: bool) -> Result<Pending, Option<Reply>> {
        let Some(d) = self.cfg.timeout_for(cmd, self.current_step) else { return Err(reply) };
        let expect = match cmd {
            Command::LoadComponent(ir) => Expect::ComponentLoaded(ir.id.clone()),
            Command::Build(_) => Expect::Built,
            Command::Step { steps } => {
                let target = self.base_step() + *steps as u64;
                if was_running {
                    Expect::StatsAfterFrame { target, frame: None }
                } else {
                    Expect::FrameAtLeast(target)
                }
            }
            Command::Seek { step } => Expect::FrameExactly(*step),
            _ => return Err(reply),
        };
        let now = Instant::now();
        Ok(Pending { cmd: cmd.clone(), expect, deadline: now + d, started: now, reply, origin })
    }

    /// Update running flag and (for Api commands) the replay log. Call BEFORE pushing the pending entry.
    fn bookkeep(&mut self, cmd: &Command, record: bool) {
        if record && matches!(cmd, Command::Run { .. } | Command::Step { .. } | Command::SetParam { .. }) {
            // mirror of the engine's maybe_branch!
            self.replay.on_branch(self.current_step);
        }
        match cmd {
            Command::Run { .. } => {
                self.running = true;
                self.last_event_at = Instant::now();
            }
            Command::Pause | Command::Step { .. } | Command::Seek { .. } | Command::Build(_) => self.running = false,
            Command::SetParam { pop, name, value } if record => self.replay.on_set_param(self.current_step, pop, name, *value),
            Command::Probe { pop, state, neurons } if record => self.replay.on_probe(pop, state, neurons),
            Command::Checkpoint if record => self.replay.on_checkpoint(self.current_step),
            _ => {}
        }
    }

    fn issue(&mut self, cmd: Command, reply: Option<Reply>) {
        if let Err(e) = validate_command(&cmd) {
            if let Some(r) = reply {
                let _ = r.send(Err(e));
            }
            return;
        }
        if let Err(e) = self.write_cmd(&cmd) {
            if let Some(r) = reply {
                let _ = r.send(Err(e.clone()));
            }
            self.session_lost(e);
            return;
        }
        let was_running = self.running;
        let pending = self.make_pending(&cmd, reply, Origin::Api, was_running);
        self.bookkeep(&cmd, true);
        match pending {
            Ok(p) => self.pending.push_back(p),
            Err(Some(r)) => {
                let _ = r.send(Ok(None));
            }
            Err(None) => {}
        }
    }

    // ---------------------------------------------------------------- replay / ready

    fn start_replay(&mut self) {
        self.replay_plan = self.replay.restore_plan().into();
        self.phase = Phase::Replaying;
        self.set_state(ConnState::Replaying);
        self.advance_replay();
    }

    fn advance_replay(&mut self) {
        loop {
            let Some(cmd) = self.replay_plan.pop_front() else {
                self.become_ready();
                return;
            };
            if let Err(e) = self.write_cmd(&cmd) {
                self.session_lost(e);
                return;
            }
            let pending = self.make_pending(&cmd, None, Origin::Replay, false);
            self.bookkeep(&cmd, false);
            if let Ok(p) = pending {
                self.pending.push_back(p);
                return;
            }
        }
    }

    fn become_ready(&mut self) {
        self.phase = Phase::Ready;
        self.ever_ready = true;
        self.set_state(ConnState::Ready);
        if self.attempt > 0 {
            let ck = self.replay.checkpoint_step();
            self.emit(HostEvent::Restarted {
                attempt: self.attempt,
                resumed_step: ck,
                lost_steps: self.lost_from_step.saturating_sub(ck),
            });
            self.attempt = 0;
        }
        while matches!(self.phase, Phase::Ready) {
            let Some(m) = self.deferred.pop_front() else { break };
            self.dispatch(m);
        }
    }

    // ---------------------------------------------------------------- failure handling

    fn kill_current(&mut self) {
        self.gen += 1;
        self.stdin = None;
        if let Some(s) = self.stream.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
        if let Some(mut c) = self.child.take() {
            limits::kill_tree(&mut c);
        }
        lock(&self.shared.0).child_pid = None;
    }

    fn fail_pending(&mut self, err: &HostError) {
        for p in self.pending.drain(..) {
            if let Some(r) = p.reply {
                let _ = r.send(Err(err.clone()));
            }
        }
    }

    fn session_failed(&mut self, err: HostError) {
        self.kill_current();
        self.fail_pending(&err);
        if !self.ever_ready {
            self.fatal(err);
        } else {
            self.schedule_restart(err);
        }
    }

    fn session_lost(&mut self, err: HostError) {
        if self.attempt == 0 {
            self.lost_from_step = self.current_step;
        }
        self.kill_current();
        self.fail_pending(&err);
        self.running = false;
        self.replay_plan.clear();
        self.emit(HostEvent::EngineLost(err.clone()));
        self.schedule_restart(err);
    }

    fn schedule_restart(&mut self, err: HostError) {
        let now = Instant::now();
        let window = self.cfg.restart.window;
        while let Some(t) = self.restart_times.front() {
            if now.duration_since(*t) > window {
                self.restart_times.pop_front();
            } else {
                break;
            }
        }
        if self.restart_times.len() as u32 >= self.cfg.restart.max_restarts {
            self.fatal(HostError::RestartLimit {
                restarts: self.cfg.restart.max_restarts,
                window_ms: ms(window),
                last: Box::new(err),
            });
            return;
        }
        self.restart_times.push_back(now);
        self.attempt += 1;
        let b = &self.cfg.restart.backoff;
        let delay = if b.is_empty() { Duration::ZERO } else { b[(self.attempt as usize - 1).min(b.len() - 1)] };
        self.phase = Phase::Backoff { until: now + delay };
        self.set_state(ConnState::Backoff { attempt: self.attempt });
    }

    fn fatal(&mut self, err: HostError) {
        self.kill_current();
        self.fail_pending(&err);
        for m in self.deferred.drain(..) {
            match m {
                ApiMsg::Request(_, r) => {
                    let _ = r.send(Err(err.clone()));
                }
                ApiMsg::Shutdown(r) => {
                    let _ = r.send(Ok(()));
                }
                ApiMsg::Send(_) => {}
            }
        }
        self.running = false;
        self.phase = Phase::Failed;
        self.fatal_err = Some(err.clone());
        {
            let (m, cv) = &*self.shared;
            let mut g = lock(m);
            g.fatal = Some(err.clone());
            g.state = ConnState::Failed;
            drop(g);
            cv.notify_all();
        }
        self.emit(HostEvent::Failed(err));
        self.emit(HostEvent::State(ConnState::Failed));
    }

    // ---------------------------------------------------------------- shutdown

    fn begin_shutdown(&mut self, reply: Option<ShutdownReply>) {
        self.fail_pending(&HostError::Closed);
        for m in self.deferred.drain(..) {
            match m {
                ApiMsg::Request(_, r) => {
                    let _ = r.send(Err(HostError::Closed));
                }
                ApiMsg::Shutdown(r) => {
                    let _ = r.send(Ok(()));
                }
                ApiMsg::Send(_) => {}
            }
        }
        self.shutdown_reply = reply;
        if self.child.is_none() {
            self.finish_shutdown();
            return;
        }
        if self.stream.is_some() {
            let _ = self.write_cmd(&Command::Shutdown);
        } else {
            self.kill_current();
            self.finish_shutdown();
            return;
        }
        self.phase = Phase::ShuttingDown { deadline: Instant::now() + self.cfg.shutdown_grace };
        self.set_state(ConnState::ShuttingDown);
    }

    fn finish_shutdown(&mut self) {
        self.stdin = None;
        if let Some(s) = self.stream.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
        self.child = None;
        lock(&self.shared.0).child_pid = None;
        self.phase = Phase::Stopped;
        self.set_state(ConnState::Stopped);
        if let Some(r) = self.shutdown_reply.take() {
            let _ = r.send(Ok(()));
        }
        self.finished = true;
    }

    // ---------------------------------------------------------------- tick

    fn on_tick(&mut self) {
        let now = Instant::now();
        match self.phase {
            Phase::Spawning { deadline } if now >= deadline => {
                self.settle_logs(Duration::from_millis(50));
                let tail = self.tail();
                self.session_failed(HostError::StartupTimeout { after_ms: ms(self.cfg.startup_timeout), log_tail: tail });
                return;
            }
            Phase::Handshaking { deadline } if now >= deadline => {
                self.session_failed(HostError::Timeout { command: "Hello".into(), after_ms: ms(self.cfg.handshake_timeout) });
                return;
            }
            Phase::Backoff { until } if now >= until => {
                self.launch();
                return;
            }
            Phase::ShuttingDown { deadline } => {
                let exited = match self.child.as_mut() {
                    None => true,
                    Some(c) => matches!(c.try_wait(), Ok(Some(_))),
                };
                if exited {
                    self.finish_shutdown();
                } else if now >= deadline {
                    if let Some(mut c) = self.child.take() {
                        limits::kill_tree(&mut c);
                    }
                    self.finish_shutdown();
                }
                return;
            }
            _ => {}
        }

        if matches!(self.phase, Phase::Spawning { .. } | Phase::Handshaking { .. } | Phase::Replaying | Phase::Ready)
            && now.duration_since(self.last_child_poll) >= Duration::from_millis(10)
        {
            self.last_child_poll = now;
            let exited = match self.child.as_mut() {
                Some(c) => match c.try_wait() {
                    Ok(Some(st)) => Some(st.code()),
                    _ => None,
                },
                None => None,
            };
            if let Some(status) = exited {
                if matches!(self.phase, Phase::Replaying | Phase::Ready) && !self.drain_wire(Duration::from_millis(500)) {
                    return;
                }
                self.settle_logs(Duration::from_millis(150));
                match self.phase {
                    Phase::Spawning { .. } => {
                        let tail = self.tail();
                        self.session_failed(HostError::EngineExitedEarly { status, log_tail: tail });
                    }
                    Phase::Handshaking { .. } => {
                        let log_tail = self.log_tail.last(20);
                        self.session_failed(HostError::Crashed { status, log_tail });
                    }
                    _ => {
                        let log_tail = self.log_tail.last(20);
                        self.session_lost(HostError::Crashed { status, log_tail });
                    }
                }
                return;
            }
        }

        if self.phase_is_session() {
            if let Some(p) = self.pending.front() {
                if now >= p.deadline {
                    let err = HostError::Timeout { command: command_name(&p.cmd).into(), after_ms: ms(now.duration_since(p.started)) };
                    self.session_lost(err);
                    return;
                }
            }
        }
        if matches!(self.phase, Phase::Ready) && self.running && now.duration_since(self.last_event_at) > self.cfg.heartbeat_timeout {
            let after = ms(now.duration_since(self.last_event_at));
            self.session_lost(HostError::Timeout { command: "heartbeat".into(), after_ms: after });
            return;
        }
        if let Some(limit) = self.cfg.limits.max_rss_mb {
            if now.duration_since(self.last_rss_check) >= Duration::from_millis(500) {
                self.last_rss_check = now;
                if let Some(pid) = self.child.as_ref().map(|c| c.id()) {
                    if let Some(bytes) = limits::tree_rss_bytes(pid) {
                        let rss_mb = bytes / (1024 * 1024);
                        if rss_mb > limit {
                            self.fatal(HostError::MemoryLimit { rss_mb, limit_mb: limit });
                        }
                    }
                }
            }
        }
    }
}

// -------------------------------------------------------------------- client handle

pub struct ProcessClient {
    inbox: mpsc::Sender<Inbox>,
    events: mpsc::Receiver<HostEvent>,
    shared: SharedRef,
    thread: Option<thread::JoinHandle<()>>,
}

impl ProcessClient {
    /// Never fails synchronously: starts the supervisor thread, which spawns the engine. Failures surface as
    /// state Failed + HostEvent::Failed and as Err from wait_ready/request.
    pub fn spawn(config: HostConfig) -> ProcessClient {
        let (inbox_tx, inbox_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        let shared: SharedRef = Arc::new((
            Mutex::new(Shared { state: ConnState::Spawning, ready: None, fatal: None, child_pid: None }),
            Condvar::new(),
        ));
        let now = Instant::now();
        let sup = Supervisor {
            log_tail: LogTail::new(config.log_tail_lines),
            cfg: config,
            inbox_tx: inbox_tx.clone(),
            inbox: inbox_rx,
            events: ev_tx,
            shared: shared.clone(),
            phase: Phase::Backoff { until: now },
            gen: 0,
            child: None,
            stdin: None,
            stream: None,
            pending: VecDeque::new(),
            deferred: VecDeque::new(),
            replay: ReplayLog::new(),
            replay_plan: VecDeque::new(),
            current_step: 0,
            running: false,
            last_event_at: now,
            bad_lines: 0,
            ever_ready: false,
            attempt: 0,
            restart_times: VecDeque::new(),
            lost_from_step: 0,
            last_rss_check: now,
            last_child_poll: now,
            fatal_err: None,
            shutdown_reply: None,
            stash: VecDeque::new(),
            finished: false,
        };
        let thread = thread::Builder::new()
            .name("bionet-supervisor".into())
            .spawn(move || sup.run())
            .ok();
        if thread.is_none() {
            let mut g = lock(&shared.0);
            g.state = ConnState::Failed;
            g.fatal = Some(HostError::Io { message: "cannot start supervisor thread".into() });
        }
        ProcessClient { inbox: inbox_tx, events: ev_rx, shared, thread }
    }

    /// spawn + wait_ready(startup_timeout + connect_timeout + handshake_timeout + 5 s).
    /// On error the client is shut down (thread joined, child killed) and the error returned.
    pub fn start(config: HostConfig) -> Result<ProcessClient, HostError> {
        let t = config.startup_timeout + config.connect_timeout + config.handshake_timeout + Duration::from_secs(5);
        let mut c = ProcessClient::spawn(config);
        match EngineClient::wait_ready(&mut c, t) {
            Ok(_) => Ok(c),
            Err(e) => {
                let _ = EngineClient::shutdown(&mut c);
                Err(e)
            }
        }
    }

    /// PID of the current child, if any (diagnostics/tests).
    pub fn child_pid(&self) -> Option<u32> {
        lock(&self.shared.0).child_pid
    }

    fn terminal_error(&self) -> Option<HostError> {
        let g = lock(&self.shared.0);
        match g.state {
            ConnState::Stopped => Some(HostError::Closed),
            ConnState::Failed => Some(g.fatal.clone().unwrap_or(HostError::Closed)),
            _ => None,
        }
    }
}

impl EngineClient for ProcessClient {
    fn wait_ready(&mut self, timeout: Duration) -> Result<ReadyInfo, HostError> {
        let started = Instant::now();
        let (m, cv) = &*self.shared;
        let g = lock(m);
        let (g, res) = cv
            .wait_timeout_while(g, timeout, |s| !matches!(s.state, ConnState::Ready | ConnState::Failed | ConnState::Stopped))
            .unwrap_or_else(|e| e.into_inner());
        match g.state {
            ConnState::Ready => g.ready.clone().ok_or(HostError::Closed),
            ConnState::Failed => Err(g.fatal.clone().unwrap_or(HostError::Closed)),
            ConnState::Stopped => Err(HostError::Closed),
            _ if res.timed_out() => Err(HostError::Timeout { command: "wait_ready".into(), after_ms: ms(started.elapsed()) }),
            _ => Err(HostError::Closed),
        }
    }

    fn send(&mut self, cmd: Command) -> Result<(), HostError> {
        validate_command(&cmd)?;
        if matches!(cmd, Command::Shutdown) {
            return EngineClient::shutdown(self);
        }
        if let Some(e) = self.terminal_error() {
            return Err(e);
        }
        self.inbox.send(Inbox::Api(ApiMsg::Send(cmd))).map_err(|_| HostError::Closed)
    }

    fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError> {
        validate_command(&cmd)?;
        if matches!(cmd, Command::Shutdown) {
            return EngineClient::shutdown(self).map(|_| None);
        }
        if let Some(e) = self.terminal_error() {
            return Err(e);
        }
        let (tx, rx) = mpsc::channel();
        self.inbox.send(Inbox::Api(ApiMsg::Request(cmd, tx))).map_err(|_| HostError::Closed)?;
        rx.recv().map_err(|_| HostError::Closed)?
    }

    fn try_recv(&mut self) -> Option<HostEvent> {
        self.events.try_recv().ok()
    }

    fn recv_timeout(&mut self, timeout: Duration) -> Option<HostEvent> {
        self.events.recv_timeout(timeout).ok()
    }

    fn state(&self) -> ConnState {
        lock(&self.shared.0).state.clone()
    }

    fn engine_info(&self) -> Option<ReadyInfo> {
        lock(&self.shared.0).ready.clone()
    }

    fn shutdown(&mut self) -> Result<(), HostError> {
        let Some(handle) = self.thread.take() else { return Ok(()) };
        let (tx, rx) = mpsc::channel();
        if self.inbox.send(Inbox::Api(ApiMsg::Shutdown(tx))).is_ok() {
            let _ = rx.recv();
        }
        let _ = handle.join();
        let mut g = lock(&self.shared.0);
        g.state = ConnState::Stopped;
        g.child_pid = None;
        self.shared.1.notify_all();
        Ok(())
    }
}

impl Drop for ProcessClient {
    fn drop(&mut self) {
        let _ = EngineClient::shutdown(self);
    }
}
