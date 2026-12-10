//! Headless runner: drive an engine through a `RunInput` and record spikes into a `RunResult`.
use crate::client::{EngineClient, HostEvent};
use crate::error::HostError;
use crate::protocol::ProtocolCursor;
use crate::record::{step_at, ProbeRecorder, RunInput, RunResult, SpikeRecorder};
use crate::wire::error_belongs_to;
use bionet_proto::{Command, Event};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct RunOptions {
    pub steps: u64,
    /// steps per Step command
    pub chunk: u32,
    /// send Checkpoint when (current - last_checkpoint) >= this
    pub checkpoint_every: u64,
    /// max wait for Restarted/Failed after a recoverable error
    pub restart_wait: Duration,
}

impl Default for RunOptions {
    fn default() -> Self {
        RunOptions { steps: 0, chunk: 1000, checkpoint_every: 10_000, restart_wait: Duration::from_secs(600) }
    }
}

#[derive(Debug)]
pub enum RunError {
    Input(String),
    Output(String),
    Host(HostError),
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Input(m) => write!(f, "invalid input: {m}"),
            RunError::Output(m) => write!(f, "output error: {m}"),
            RunError::Host(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for RunError {}

impl From<HostError> for RunError {
    fn from(e: HostError) -> Self {
        RunError::Host(e)
    }
}

struct State {
    recorder: SpikeRecorder,
    probes: ProbeRecorder,
    cursor: ProtocolCursor,
    /// The runner sent SetParam/Probe commands: their (unattributed) engine errors fail the run.
    strict: bool,
    restarts: u32,
    current: u64,
    last_ckpt: u64,
    failed: Option<HostError>,
    /// Set by Restarted: frames are ignored until the runner sends its own next Step. Frames arriving after a
    /// Restarted but before that come from commands issued before the restart was seen (deferred by the
    /// supervisor and executed on the resumed engine, possibly without protocol entries the branch dropped).
    stale: bool,
    /// Set by Restarted: seek back to this step and restore the protocol parameter state before stepping on.
    resync: Option<u64>,
}

/// Value of `name` on `target` before any protocol step: PopSpec/ProjSpec param, else the component default.
fn base_value(input: &RunInput, target: &str, name: &str) -> Option<f64> {
    let net = &input.network;
    let (params, comp) = if let Some(p) = net.pops.iter().find(|p| p.id == target) {
        (&p.params, &p.component)
    } else {
        let p = net.projs.iter().find(|p| p.id == target)?;
        (&p.params, &p.synapse)
    };
    if let Some((_, v)) = params.iter().find(|(n, _)| n == name) {
        return Some(*v);
    }
    let ir = input.components.iter().find(|c| &c.id == comp)?;
    ir.params.iter().find(|p| p.name == name).map(|p| p.default)
}

/// SetParams that put every protocol-touched parameter at its value in force at step `r` (the last protocol
/// entry stamped <= r, else the base value; skipped when neither is known). Sent at `r` after a restart, they
/// override any SetParam that was deferred across the restart and stamped at `r` by mistake.
fn restore_commands(input: &RunInput, r: u64) -> Vec<Command> {
    let dt = input.network.dt_ms;
    let mut order: Vec<(usize, u64)> = input.protocol.iter().enumerate().map(|(i, s)| (i, step_at(s.at_ms, dt))).collect();
    order.sort_by_key(|e| e.1);
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for s in &input.protocol {
        if !pairs.contains(&(s.target.as_str(), s.name.as_str())) {
            pairs.push((s.target.as_str(), s.name.as_str()));
        }
    }
    pairs
        .into_iter()
        .filter_map(|(target, name)| {
            let last = order
                .iter()
                .rev()
                .map(|(i, k)| (&input.protocol[*i], *k))
                .find(|(s, k)| *k <= r && s.target == target && s.name == name)
                .map(|(s, _)| s.value);
            let value = last.or_else(|| base_value(input, target, name))?;
            Some(Command::SetParam { pop: target.to_string(), name: name.to_string(), value })
        })
        .collect()
}

fn is_param_or_probe_error(code: &str) -> bool {
    let sp = Command::SetParam { pop: String::new(), name: String::new(), value: 0.0 };
    let pr = Command::Probe { pop: String::new(), state: String::new(), neurons: Vec::new() };
    error_belongs_to(&sp, code) || error_belongs_to(&pr, code)
}

impl State {
    /// Returns true if a Restarted event was handled.
    fn handle(&mut self, ev: &HostEvent) -> bool {
        match ev {
            HostEvent::Engine(Event::Frame { .. }) if self.stale => {}
            HostEvent::Engine(Event::Frame { step, spikes, probes, .. }) => {
                self.recorder.record_frame(*step, spikes);
                self.probes.record_frame(*step, probes);
            }
            HostEvent::Engine(Event::Error { code, message }) if self.strict && is_param_or_probe_error(code) => {
                if self.failed.is_none() {
                    self.failed = Some(HostError::EngineError { code: code.clone(), message: message.clone() });
                }
            }
            HostEvent::Restarted { resumed_step, .. } => {
                self.restarts += 1;
                self.current = *resumed_step;
                self.last_ckpt = *resumed_step;
                // The engine dropped protocol entries stamped after the checkpoint; send them again.
                self.cursor.rewind(*resumed_step);
                self.stale = true;
                self.resync = Some(*resumed_step);
                return true;
            }
            HostEvent::Failed(e) => self.failed = Some(e.clone()),
            _ => {}
        }
        false
    }
}

fn drain(client: &mut dyn EngineClient, st: &mut State, on_event: &mut dyn FnMut(&HostEvent)) -> bool {
    let mut restarted = false;
    while let Some(ev) = client.try_recv() {
        on_event(&ev);
        restarted |= st.handle(&ev);
    }
    restarted
}

fn check_failed(st: &mut State) -> Result<(), RunError> {
    match st.failed.take() {
        Some(e) => Err(RunError::Host(e)),
        None => Ok(()),
    }
}

fn wait_restart(
    client: &mut dyn EngineClient,
    st: &mut State,
    opts: &RunOptions,
    on_event: &mut dyn FnMut(&HostEvent),
) -> Result<(), RunError> {
    let deadline = Instant::now() + opts.restart_wait;
    if drain(client, st, on_event) {
        return check_failed(st);
    }
    check_failed(st)?;
    loop {
        let now = Instant::now();
        if now >= deadline {
            return Err(RunError::Host(HostError::Timeout {
                command: "restart".into(),
                after_ms: opts.restart_wait.as_millis() as u64,
            }));
        }
        let wait = (deadline - now).min(Duration::from_secs(1));
        if let Some(ev) = client.recv_timeout(wait) {
            on_event(&ev);
            let restarted = st.handle(&ev);
            check_failed(st)?;
            if restarted {
                return Ok(());
            }
        }
    }
}

/// Fire-and-forget send with retry after recoverable errors (Probe after Build).
fn send_retry(
    client: &mut dyn EngineClient,
    st: &mut State,
    opts: &RunOptions,
    on_event: &mut dyn FnMut(&HostEvent),
    cmd: Command,
) -> Result<(), RunError> {
    loop {
        match client.send(cmd.clone()) {
            Ok(()) => return Ok(()),
            Err(e) if e.is_recoverable() => wait_restart(client, st, opts, on_event)?,
            Err(e) => return Err(RunError::Host(e)),
        }
    }
}

/// Request with retry after recoverable errors (used for LoadComponent/Build).
fn request_retry(
    client: &mut dyn EngineClient,
    st: &mut State,
    opts: &RunOptions,
    on_event: &mut dyn FnMut(&HostEvent),
    cmd: Command,
) -> Result<(), RunError> {
    loop {
        match client.request(cmd.clone()) {
            Ok(_) => {
                drain(client, st, on_event);
                return check_failed(st);
            }
            Err(e) if e.is_recoverable() => {
                // wait_restart drains first, so an already queued Restarted is seen.
                wait_restart(client, st, opts, on_event)?;
            }
            Err(e) => {
                drain(client, st, on_event);
                check_failed(st)?;
                return Err(RunError::Host(e));
            }
        }
    }
}

/// Precondition: client.wait_ready succeeded (or it is a MockEngine). `on_event` sees every HostEvent
/// the runner drains (for logging); the runner itself consumes Frames and Restarted/Failed.
///
/// `input.probes` are sent right after Build and recorded into `RunResult::probes`. `input.protocol` steps are
/// sent as `SetParam` at their stamps (see `protocol` module docs); `Step` commands are cut at the stamps.
/// After a restart, protocol entries stamped at or after the resumed step are sent again.
pub fn run_headless(
    client: &mut dyn EngineClient,
    input: &RunInput,
    opts: &RunOptions,
    on_event: &mut dyn FnMut(&HostEvent),
) -> Result<RunResult, RunError> {
    input.validate().map_err(RunError::Input)?;
    if opts.steps == 0 {
        return Err(RunError::Input("steps must be > 0".into()));
    }
    if opts.chunk == 0 {
        return Err(RunError::Input("chunk must be > 0".into()));
    }
    let info = client.engine_info().ok_or(RunError::Host(HostError::Closed))?;
    let mut st = State {
        recorder: SpikeRecorder::new(&input.network, opts.steps),
        probes: ProbeRecorder::new(&input.probes, opts.steps),
        cursor: ProtocolCursor::new(&input.protocol, input.network.dt_ms),
        strict: !input.protocol.is_empty() || !input.probes.is_empty(),
        restarts: 0,
        current: 0,
        last_ckpt: 0,
        failed: None,
        stale: false,
        resync: None,
    };

    for c in &input.components {
        request_retry(client, &mut st, opts, on_event, Command::LoadComponent(c.clone()))?;
    }
    request_retry(client, &mut st, opts, on_event, Command::Build(input.network.clone()))?;
    for p in &input.probes {
        let cmd = Command::Probe { pop: p.pop.clone(), state: p.state.clone(), neurons: p.neurons.clone() };
        send_retry(client, &mut st, opts, on_event, cmd)?;
    }

    'outer: while st.current < opts.steps {
        if let Some(r) = st.resync.take() {
            // Commands sent before the Restarted was seen may have moved the engine past r: seek back
            // (a no-op when it sits at r), then restore the protocol parameter state at r.
            match client.request(Command::Seek { step: r }) {
                Ok(_) => {}
                Err(e) if e.is_recoverable() => {
                    wait_restart(client, &mut st, opts, on_event)?;
                    continue 'outer;
                }
                Err(e) => {
                    drain(client, &mut st, on_event);
                    check_failed(&mut st)?;
                    return Err(RunError::Host(e));
                }
            }
            if drain(client, &mut st, on_event) {
                check_failed(&mut st)?;
                continue 'outer; // another restart: resync again
            }
            check_failed(&mut st)?;
            st.current = r;
            for cmd in restore_commands(input, r) {
                match client.send(cmd) {
                    Ok(()) => {}
                    Err(e) if e.is_recoverable() => {
                        wait_restart(client, &mut st, opts, on_event)?;
                        continue 'outer;
                    }
                    Err(e) => return Err(RunError::Host(e)),
                }
            }
        }
        for cmd in st.cursor.due(st.current) {
            match client.send(cmd) {
                Ok(()) => {}
                Err(e) if e.is_recoverable() => {
                    // Restarted rewinds the cursor and resets current; start the iteration again.
                    wait_restart(client, &mut st, opts, on_event)?;
                    continue 'outer;
                }
                Err(e) => return Err(RunError::Host(e)),
            }
        }
        let mut n = (opts.chunk as u64).min(opts.steps - st.current);
        if let Some(next) = st.cursor.next_stamp() {
            n = n.min(next.saturating_sub(st.current).max(1));
        }
        st.stale = false;
        let r = client.request(Command::Step { steps: n as u32 });
        let mut checkpoint_err: Option<HostError> = None;
        let mut recoverable: Option<HostError> = None;
        match r {
            Ok(Some(Event::Frame { step, .. })) => {
                st.current = step;
                if st.current.saturating_sub(st.last_ckpt) >= opts.checkpoint_every {
                    if let Err(e) = client.send(Command::Checkpoint) {
                        checkpoint_err = Some(e);
                    }
                    st.last_ckpt = st.current;
                }
            }
            Ok(_) => {
                return Err(RunError::Host(HostError::Protocol { message: "unexpected response to Step".into() }));
            }
            Err(e) if e.is_recoverable() => recoverable = Some(e),
            Err(e) => {
                drain(client, &mut st, on_event);
                check_failed(&mut st)?;
                return Err(RunError::Host(e));
            }
        }
        if let Some(e) = checkpoint_err {
            if e.is_recoverable() {
                recoverable = Some(e);
            } else {
                return Err(RunError::Host(e));
            }
        }
        if recoverable.is_some() {
            // wait_restart drains first, so an already queued Restarted is seen.
            wait_restart(client, &mut st, opts, on_event)?;
        } else {
            // Drain AFTER handling the response so a Restarted that arrived after the final Frame wins.
            drain(client, &mut st, on_event);
            check_failed(&mut st)?;
        }
    }

    drain(client, &mut st, on_event);
    check_failed(&mut st)?;
    let (spikes, spike_div) = st.recorder.finish();
    let (probes, probe_div) = st.probes.finish();
    let divergences = spike_div + probe_div;
    let total_spikes: u64 = spikes.iter().map(|p| p.neurons.len() as u64).sum();
    let input_hash = input.input_hash();
    let content_hash = RunResult::compute_content_hash_full(
        &input_hash,
        input.network.seed,
        input.network.dt_ms,
        opts.steps,
        &spikes,
        &probes,
    );
    Ok(RunResult {
        format: "bionet-result/1".to_string(),
        engine: info.engine,
        engine_version: info.engine_version,
        protocol: info.protocol,
        host_version: env!("CARGO_PKG_VERSION").to_string(),
        seed: input.network.seed,
        dt_ms: input.network.dt_ms,
        steps: opts.steps,
        input_hash,
        content_hash,
        restarts: st.restarts,
        replay_divergences: divergences,
        total_spikes,
        spikes,
        probes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::{ConnState, ReadyInfo};
    use crate::mock::{MockConfig, MockEngine};
    use crate::testing::*;

    fn opts(steps: u64, chunk: u32, ck: u64) -> RunOptions {
        RunOptions { steps, chunk, checkpoint_every: ck, restart_wait: Duration::from_secs(5) }
    }

    #[test]
    fn runner_mock_matches_expected() {
        let input = sample_run_input(42);
        let mut m = MockEngine::new(MockConfig::default());
        let r = run_headless(&mut m, &input, &opts(300, 64, 100), &mut |_| {}).unwrap();
        assert_eq!(r.spikes, expected_spikes(&input, 300, 20.0));
        assert_eq!(r.engine, "mock");
        assert_eq!(r.restarts, 0);
        assert_eq!(r.content_hash.len(), 71);
    }

    struct FlakyMock {
        inner: MockEngine,
        step_requests: u32,
    }

    impl EngineClient for FlakyMock {
        fn wait_ready(&mut self, t: Duration) -> Result<ReadyInfo, HostError> {
            self.inner.wait_ready(t)
        }
        fn send(&mut self, cmd: Command) -> Result<(), HostError> {
            self.inner.send(cmd)
        }
        fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError> {
            if matches!(cmd, Command::Step { .. }) {
                self.step_requests += 1;
                if self.step_requests == 3 {
                    self.inner.request(Command::Seek { step: 64 }).unwrap();
                    while self.inner.try_recv().is_some() {}
                    self.inner.inject(HostEvent::Restarted { attempt: 1, resumed_step: 64, lost_steps: 64 });
                    return Err(HostError::Crashed { status: Some(1), log_tail: vec![] });
                }
            }
            self.inner.request(cmd)
        }
        fn try_recv(&mut self) -> Option<HostEvent> {
            self.inner.try_recv()
        }
        fn recv_timeout(&mut self, t: Duration) -> Option<HostEvent> {
            self.inner.recv_timeout(t)
        }
        fn state(&self) -> ConnState {
            self.inner.state()
        }
        fn engine_info(&self) -> Option<ReadyInfo> {
            self.inner.engine_info()
        }
        fn shutdown(&mut self) -> Result<(), HostError> {
            self.inner.shutdown()
        }
    }

    #[test]
    fn runner_handles_injected_restart() {
        let input = sample_run_input(42);
        let mut f = FlakyMock { inner: MockEngine::new(MockConfig::default()), step_requests: 0 };
        let r = run_headless(&mut f, &input, &opts(300, 64, 100), &mut |_| {}).unwrap();
        assert_eq!(r.spikes, expected_spikes(&input, 300, 20.0));
        assert_eq!(r.restarts, 1);
        assert_eq!(r.replay_divergences, 0);
    }

    use crate::record::{ProbeSpec, ProtocolStep};

    fn rate_step(at: f64, target: &str, v: f64) -> ProtocolStep {
        ProtocolStep { at_ms: at, target: target.into(), name: "rate_hz".into(), value: v }
    }

    /// Mock wrapper that logs Step sizes and SetParams, optionally rejects SetParams, and can simulate a crash
    /// on the n-th Step request that resumes at `resume_at` (like FlakyMock).
    struct Recording {
        inner: MockEngine,
        log: Vec<String>,
        reject_set_param: bool,
        crash_on_step: Option<(u32, u64)>,
        /// (n, resume): the n-th Step completes, then the engine "crashes"; the next Step request is executed as
        /// a deferred command on the engine resumed at `resume` (Restarted queued before its frames).
        crash_after_step: Option<(u32, u64)>,
        pending_restart: Option<u64>,
        step_requests: u32,
    }

    impl Recording {
        fn new() -> Self {
            Recording {
                inner: MockEngine::new(MockConfig::default()),
                log: Vec::new(),
                reject_set_param: false,
                crash_on_step: None,
                crash_after_step: None,
                pending_restart: None,
                step_requests: 0,
            }
        }
    }

    impl EngineClient for Recording {
        fn wait_ready(&mut self, t: Duration) -> Result<ReadyInfo, HostError> {
            self.inner.wait_ready(t)
        }
        fn send(&mut self, cmd: Command) -> Result<(), HostError> {
            match &cmd {
                Command::SetParam { pop, value, .. } => {
                    self.log.push(format!("Set {pop}={value}@{}", self.inner.current_step()));
                    if self.reject_set_param {
                        self.inner.inject(HostEvent::Engine(Event::Error {
                            code: "param_not_live".into(),
                            message: "nope".into(),
                        }));
                        return Ok(());
                    }
                }
                Command::Probe { pop, state, .. } => self.log.push(format!("Probe {pop}.{state}")),
                _ => {}
            }
            self.inner.send(cmd)
        }
        fn request(&mut self, cmd: Command) -> Result<Option<Event>, HostError> {
            if let Command::Step { steps } = cmd {
                self.step_requests += 1;
                if let Some((n, resume)) = self.crash_on_step {
                    if n == self.step_requests {
                        self.log.push(format!("crash->{resume}"));
                        self.inner.request(Command::Seek { step: resume }).unwrap();
                        while self.inner.try_recv().is_some() {}
                        self.inner.inject(HostEvent::Restarted { attempt: 1, resumed_step: resume, lost_steps: 0 });
                        return Err(HostError::Crashed { status: Some(1), log_tail: vec![] });
                    }
                }
                if let Some(resume) = self.pending_restart.take() {
                    self.log.push(format!("restart->{resume}"));
                    self.inner.request(Command::Seek { step: resume }).unwrap();
                    while self.inner.try_recv().is_some() {}
                    self.inner.inject(HostEvent::Restarted { attempt: 1, resumed_step: resume, lost_steps: 0 });
                }
                self.log.push(format!("Step {steps}"));
                if let Some((n, resume)) = self.crash_after_step {
                    if n == self.step_requests {
                        self.pending_restart = Some(resume);
                    }
                }
            }
            if let Command::Seek { step } = cmd {
                self.log.push(format!("Seek {step}"));
            }
            self.inner.request(cmd)
        }
        fn try_recv(&mut self) -> Option<HostEvent> {
            self.inner.try_recv()
        }
        fn recv_timeout(&mut self, t: Duration) -> Option<HostEvent> {
            self.inner.recv_timeout(t)
        }
        fn state(&self) -> ConnState {
            self.inner.state()
        }
        fn engine_info(&self) -> Option<ReadyInfo> {
            self.inner.engine_info()
        }
        fn shutdown(&mut self) -> Result<(), HostError> {
            self.inner.shutdown()
        }
    }

    fn protocol_input() -> RunInput {
        let mut input = sample_run_input(42);
        input.protocol = vec![rate_step(100.0, "exc", 1e9), rate_step(0.0, "exc", 0.0), rate_step(150.4, "inh", 0.0)];
        input.probes = vec![ProbeSpec { pop: "exc".into(), state: "rate_hz".into(), neurons: vec![0] }];
        input
    }

    #[test]
    fn protocol_slices_steps_and_applies_at_stamp() {
        let input = protocol_input();
        let mut c = Recording::new();
        let r = run_headless(&mut c, &input, &opts(300, 64, 1_000_000), &mut |_| {}).unwrap();
        assert_eq!(
            c.log,
            [
                "Probe exc.rate_hz", "Set exc=0@0", "Step 64", "Step 36", "Set exc=1000000000@100", "Step 50",
                "Set inh=0@150", "Step 64", "Step 64", "Step 22"
            ]
        );
        assert_eq!(r.spikes, expected_spikes_with_rates(&input, 300, 20.0));
        // nothing early: no exc spike up to frame 100, every exc neuron fires in every frame from 101
        let exc = &r.spikes[0];
        assert!(exc.steps.iter().all(|&k| k > 100));
        assert_eq!(exc.steps.len(), 200 * 80);
        assert!(r.spikes[1].steps.iter().all(|&k| k <= 150));
        let tr = &r.probes[0];
        assert_eq!(tr.steps.len(), 300);
        assert_eq!(tr.values[99], vec![0.0]); // frame 100
        assert_eq!(tr.values[100], vec![1e9]); // frame 101
        assert_ne!(r.content_hash, run_headless(&mut MockEngine::new(MockConfig::default()), &sample_run_input(42), &opts(300, 64, 100), &mut |_| {}).unwrap().content_hash);
    }

    #[test]
    fn protocol_beyond_end_not_sent_and_dt_rounding() {
        let mut input = sample_run_input(42);
        input.network.dt_ms = 0.1;
        input.protocol = vec![rate_step(100.0, "exc", 0.0), rate_step(500.0, "exc", 5.0)];
        let mut c = Recording::new();
        let r = run_headless(&mut c, &input, &opts(1500, 400, 1_000_000), &mut |_| {}).unwrap();
        assert_eq!(c.log, ["Step 400", "Step 400", "Step 200", "Set exc=0@1000", "Step 400", "Step 100"]);
        assert_eq!(r.spikes, expected_spikes_with_rates(&input, 1500, 20.0));
        assert!(r.spikes[0].steps.iter().all(|&k| k <= 1000));
    }

    #[test]
    fn rejected_set_param_fails_run() {
        let mut c = Recording::new();
        c.reject_set_param = true;
        let e = run_headless(&mut c, &protocol_input(), &opts(300, 64, 100), &mut |_| {}).unwrap_err();
        assert!(matches!(e, RunError::Host(HostError::EngineError { ref code, .. }) if code == "param_not_live"), "{e}");
    }

    #[test]
    fn restart_rewinds_protocol() {
        let input = protocol_input();
        let mut c = Recording::new();
        c.crash_on_step = Some((3, 64)); // the Step after the SetParam at 100 crashes; resume at 64
        let r = run_headless(&mut c, &input, &opts(300, 64, 1_000_000), &mut |_| {}).unwrap();
        assert_eq!(r.restarts, 1);
        assert_eq!(r.replay_divergences, 0);
        assert_eq!(r.spikes, expected_spikes_with_rates(&input, 300, 20.0));
        let tail: Vec<&str> = c.log.iter().map(String::as_str).skip(5).take(6).collect();
        // after the resync Seek the parameter state at 64 is restored (exc from the step at 0; inh has no
        // entry <= 64 and no known base value), then the dropped step at 100 is sent again
        assert_eq!(tail, ["crash->64", "Seek 64", "Set exc=0@64", "Step 36", "Set exc=1000000000@100", "Step 50"]);
    }

    #[test]
    fn deferred_step_after_restart_is_resynced() {
        let input = protocol_input();
        let mut c = Recording::new();
        c.crash_after_step = Some((3, 64)); // Step 100->150 completes, then the engine is lost
        let r = run_headless(&mut c, &input, &opts(300, 64, 1_000_000), &mut |_| {}).unwrap();
        assert_eq!(r.restarts, 1);
        assert_eq!(r.replay_divergences, 0);
        assert_eq!(r.spikes, expected_spikes_with_rates(&input, 300, 20.0));
        let tail: Vec<&str> = c.log.iter().map(String::as_str).skip(7).take(7).collect();
        assert_eq!(
            tail,
            ["restart->64", "Step 64", "Seek 64", "Set exc=0@64", "Step 36", "Set exc=1000000000@100", "Step 50"]
        );
    }

    #[test]
    fn restore_commands_use_protocol_then_base_values() {
        use bionet_core::ir::ParamDecl;
        use bionet_core::units::Dim;
        let mut input = protocol_input();
        input.components[0].params.push(ParamDecl {
            name: "rate_hz".into(),
            dim: Dim([0, 0, 0]),
            unit_label: "Hz".into(),
            default: 7.0,
            min: None,
            max: None,
            live: true,
            doc: String::new(),
        });
        input.network.pops[1].params.push(("other".into(), 1.0));
        input.protocol.push(ProtocolStep { at_ms: 10.0, target: "inh".into(), name: "other".into(), value: 2.0 });
        input.protocol.push(ProtocolStep { at_ms: 10.0, target: "e2i".into(), name: "tau".into(), value: 3.0 });
        let sig = |cmds: Vec<Command>| -> Vec<String> {
            cmds.iter()
                .map(|c| match c {
                    Command::SetParam { pop, name, value } => format!("{pop}.{name}={value}"),
                    other => format!("{other:?}"),
                })
                .collect()
        };
        // r = 5: exc from the step at 0; inh.rate_hz from the component default; inh.other from PopSpec; e2i.tau unknown
        assert_eq!(sig(restore_commands(&input, 5)), ["exc.rate_hz=0", "inh.rate_hz=7", "inh.other=1"]);
        assert_eq!(
            sig(restore_commands(&input, 200)),
            ["exc.rate_hz=1000000000", "inh.rate_hz=0", "inh.other=2", "e2i.tau=3"]
        );
    }
}
