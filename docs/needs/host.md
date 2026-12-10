# NEEDS (lane `host`)

## 1. To julia-engine (assumptions the host relies on; `bionet-fake-engine` implements them)
- Bind `127.0.0.1:0`, print exactly `LISTENING <port>` + newline on stdout and flush. Other stdout/stderr lines are fine before and after (the host logs them).
- One client; JSON lines; serde externally tagged shapes: `"Pause"`, `{"Hello":{"protocol":1}}`, `{"Step":{"steps":5}}`, `{"Frame":{"step":3,"t_ms":3.0,"spikes":[["exc",[1,2]]],"probes":[]}}`. Never emit NaN/Inf (JSON null breaks the host decoder).
- Process commands strictly in order. Exactly one response for: LoadComponent -> `ComponentLoaded{id same as ir.id}` or `Error`; Build -> `Built` or `Error`; `Step{n}` from step k -> exactly one `Frame` per step with steps k+1..=k+n, the last one always emitted even with no spikes; `Seek{s}` -> exactly one `Frame{step:s, spikes:[]}` after seeking. An `Error` replaces the response of the failing command. Fire-and-forget commands (Run, Pause, SetParam, Probe, Checkpoint) send nothing unless they fail (then `Error`).
- `Frame{step:k}` carries spikes emitted while advancing from k-1 to k; `t_ms = k*dt`; probe keys `"<pop>.<state>"`.
- While running (after Run until Pause/Step/Seek/Build): emit Frames continuously and Stats at least once per second (heartbeat; the host kills the engine after `heartbeat_timeout`, default 10 s, of silence).
- Seek in a freshly started engine (state = step 0 after Build) must replay forward deterministically to the target step.
- Exit when stdin reaches EOF and when the TCP connection closes (orphan prevention); exit 0 within 5 s of `Shutdown`.
- Put the thread count in `engine_version` (e.g. `0.1.0+julia1.13.3+threads4`): determinism is per thread count and the result file records `engine_version`.
- Launch line used by the host (coordinator ruling): `<julia> --project=<engine dir> -t auto <engine dir>/src/main.jl`. Julia lookup: `BIONET_JULIA`, then `<exe dir>/julia/bin/julia(.exe)`, then `julia` on PATH. Engine dir: `BIONET_ENGINE_DIR`, then `<exe dir>/engine-julia`, then `./engine-julia`. Pointing `BIONET_JULIA` at the real julia binary (not the juliaup shim) makes tree kill and RSS limits reliable.

## 2. To coordinator (proto v2 wishlist)
- Request ids on Command/Event (Error attribution is FIFO-head guesswork today), Ping/Pong for idle liveness, `Checkpointed{step}` ack, `Stepped` ack.
- Current workarounds: responses are matched FIFO against the head pending command; the watchdog heartbeat only runs while Run is active, so an idle hang is only detected at the next awaited command; checkpoint bookkeeping is host-side (the host stamps the step it last saw).
- An Error caused by a fire-and-forget command (e.g. SetParam) sent just before an awaited command is attributed to that awaited command.

## 3. To app lane
- Trait `EngineClient { fn send(&mut self, Command); fn try_recv(&mut self) -> Option<Event>; }` (coordinator ruling) is implemented by `ProcessClient` and `MockEngine`. A rejected `send` (invalid command, client closed) surfaces as an `Event::Error` with code `host_send_failed`. Host-level conditions arrive from `try_recv` as `Event::Error` with codes `engine_lost`, `engine_restarted`, `host_failed`.
- For the full host stream (State, Log, Warning, EngineLost, Restarted, Failed) use `HostClient` (`try_recv() -> Option<HostEvent>`, `request`, `wait_ready`, `state`). Do not import both traits in one scope when calling `send`/`try_recv` on a concrete type (ambiguous method names); call through `Box<dyn ...>` or a qualified path.
- egui: `ProcessClient::spawn(cfg)` with `cfg.waker = Some(Arc::new(move || ctx.request_repaint()))`; each frame loop `try_recv` with a budget (e.g. 2000 events); never call `request`/`wait_ready` on the UI thread (they block), use `send` and react to responses in the stream. The event channel is unbounded: poll it every frame. Run is NOT auto-resumed after a restart; show `Restarted` and let the user decide.
- Tests: `MockEngine` plus `bionet_host::testing::*` fixtures; `MockEngine::inject` pushes arbitrary `HostEvent`s for failure-UI tests.

## 4. To installer/packaging
- Do not ship `bionet-fake-engine` (test helper). Ship `engine-julia/` next to the executables (or set `BIONET_ENGINE_DIR`) and optionally a bundled Julia in `<exe dir>/julia/bin/`.

## 5. OS limits: what is and is not enforced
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

## 6. Deviations from the plan
- Trait naming: the plan's `EngineClient` (blocking/result API) is named `HostClient`; `EngineClient` is the coordinator's two-method trait (ruling 4).
- Default engine command follows coordinator rulings 1 and 2 (no `--startup-file=no`; `-t auto` added; bundled-Julia and engine-dir lookup). `default_engine_command` and the CLI usage text changed accordingly.
- `ProcessClient` got an extra private field (`local_errors`) and the supervisor extra private fields (`stash`, `shutdown_reply`, `replay_plan`, `fatal_err`, ...); `Phase` carries no payload beyond deadlines (plan's `Replaying{plan}`, `ShuttingDown{reply}`, `Backoff{attempt}` moved into supervisor fields).
- `Expect::Ready` omitted (unused).
- Crash/startup errors wait up to 150 ms (`settle_logs`) after the child dies so the stderr tail (e.g. "boom") is complete in `log_tail`.
- Runner: after a recoverable request error the runner calls `wait_restart` (which drains first) instead of draining separately, otherwise an already queued `Restarted` would be consumed and the wait would hang.
- Client-dropped without shutdown: `Drop for ProcessClient` always runs shutdown; supervisor does not separately watch for inbox disconnect.
