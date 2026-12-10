# Cross-lane NEEDS (merged from lane copies, round 2)

---
<!-- from BioNet-app/docs/NEEDS.md -->
# Cross-lane needs (lane `app`)

1. **host:** the app's own trait is `trait EngineClient { fn send(&mut self, cmd: Command); fn try_recv(&mut self) -> Option<Event>; fn wants_hello(&self) -> bool { true } }` (non-blocking both ways). Integration with host's `EngineClient` (`send -> Result<(), HostError>`, `try_recv -> Option<HostEvent>`) is an adapter newtype written at merge time (sketch in `docs/plans/app.md` section 17): `wants_hello() == false`, so the app never sends `Hello` (host does the handshake, consumes the engine's `Ready`, and `validate_command` rejects `Hello`); the adapter emits a synthetic `Event::Ready` from `engine_info()` / `HostEvent::State(ConnState::Ready)` (-> app status Ready); `HostEvent::Failed` / `EngineLost` become `Event::Error{code: "fatal"}` (-> app status Failed; a later successful restart announces Ready again); `send` errors become `Event::Error{code: "host_send"}`. Please confirm `engine_info()` is Some as soon as the state is Ready, including after a restart.
2. **host / julia-engine:** probe frame layout. The app assumes `Event::Frame.probes` entries are keyed `"{pop}.{state}"` (e.g. `"p2.v"`) and the `Vec<f32>` holds one sample per probed neuron for this frame's step, in the order of the neuron list of the latest `Probe` command for that pop/state, and that a new `Probe` for the same pop/state replaces the previous list (empty list = stop probing).
3. **host / julia-engine:** one `Frame` per simulation step (`spikes` = indices that spiked at `step`). If frames will batch several steps, the protocol needs per-step grouping; please flag before PROTOCOL_VERSION 2.
4. **host / julia-engine:** `Seek{T}` is acknowledged by one `Frame{step: T, t_ms: T*dt, spikes: [], probes: <current>}` and leaves the engine paused (julia-engine 10.4, 3.3). The app sets `running = false` on SeekTo, truncates history to T at once, and treats any `Frame` with `step <= latest` as that acknowledgement: `truncate_after(step)`, keep the stored spikes of step T (the ack's empty spike list is not ingested). Please keep the ack shape stable (in particular: never a Frame with `step <= latest` for any other reason).
5. **contract (`bionet-proto`):** `ProjSpec` has no port names. The app keeps `pre_port`/`post_port` locally and assumes a neuron has one spike out port and the synapse targets its single matching in port. Components with several in ports of the same type (e.g. separate excitatory/inhibitory current inputs) need `pre_port`/`post_port` fields in `ProjSpec`.
6. **contract:** `Run { speed }` semantics assumed: biological ms per wall-clock ms; 0 = as fast as possible. Step while running: the app sends `Pause` then `Step`.
7. **doc:** the app keeps its own `NetworkModel` (PopId/ProjId monotonic u32, never reused) until `bionet-doc` merges; `Action::CommitMove` and the structural edits are the hook points for the doc command log and undo. When `bionet-doc` merges, its document ids replace these through a mapping table; this crate keeps PopId/ProjId as the UI-local key.
8. **dsl / library / refengine:** the palette uses three built-in `ComponentIr` (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`) copied from the refengine 5.2 fixtures until components load from `components/*.bn`; ids, param names, order, defaults, ranges, units and `live` flags match refengine 3.5/5.2 and library `lif.bn`/`poisson.bn`/`exp_cond.bn`. If refengine exports its fixture builders (`bionet_ref::builtin::all()`), the app could use them instead of its copy once a dependency is allowed.
9. **refengine / julia-engine / library:** inhibition is expressed as `exp_cond` with `e_rev = -80` mV and a positive weight; the app never sends `weight < 0` (inspector range 0..=100 nS) and colours a link inhibitory when `e_rev < v_th` of the post pop. Please confirm no engine expects negative weights for inhibition.

---
<!-- from BioNet-codegen/docs/NEEDS.md -->
# Cross-lane needs and notes (lane `codegen`)

## Needs (from the plan, section 19.2)
1. **dsl**: non-Spikes `Out` ports have no value expression in `ComponentIr`; codegen binds such a port to the state with the same name (so `state g` and `port out g : Conductance` must coexist; coordinator ruling: the DSL accepts this without a warning). Names must match `^[A-Za-z_][A-Za-z0-9_]*$`, at most 64 chars; `t` and `dt` are reserved.
2. **dsl / library**: whitelist semantics fixed by codegen: `heaviside(0) = 1`, `sigmoid(x) = 1/(1+exp(-x))`, `ln` = natural log, `clamp(x, lo, hi)`; `pow` with integral exponent |k| <= 16 uses integer power. `bionet-ref` should match these.
3. **julia-engine / host**: who runs codegen. The CLI `bionet-codegen-julia` is found via env var `BIONET_CODEGEN_JULIA` (absolute path, set by the host when it spawns the engine) or on `PATH`.
4. **julia-engine**: live params are per population (one `p` vector), not per instance. Per-population recompile-only overrides need one generated module per distinct override set.
5. **library**: Poisson/random inputs are not expressible in `ComponentIr` (no RNG function in the whitelist); coordinator ruling: they are engine built-in kernels, not generated modules. Codegen implements no random functions.
6. **julia-engine / refengine**: refractory semantics (loader contract 0.6: clamped states, counter in steps, ties-away-from-zero rounding (RoundNearestTiesAway), rule skipped while refractory, event-time `t + dt`) must be mirrored by `bionet-ref` for bit-level comparisons.
7. **all**: ExactLinear is strict (coefficients may not depend on any state or `t`); a component whose ODE couples states must use `exp_euler`, `euler` or `rk4`. The error message says so.
8. **future**: threaded `step!` over instance ranges is not provided in v0.
9. **julia-engine / library**: in v0 the julia engine sums a generated synapse's continuous `Out` port into the post neuron's `In` port of the same name, so practical generated synapses are current-based (out port `i_syn: Current`). The `exp_cond` fixture (out port `g: Conductance`) exercises codegen only; conductance synapses with reversal potentials use the builtin `bionet.exp_cond` kernel.
10. **julia-engine**: loading a module from a script or engine must go through `Base.invokelatest` for anything that looks up bindings created by the include (e.g. `names(host; all=true)`, `getglobal`), see `julia/check_generated.jl` `load`.

## Deviations from the plan
- Test `err_not_exact_linear_state_dep` is built on the `exp_cond` fixture with an extra state `g2` and rhs `-g*g2` (expected reason `coefficient depends on state g2`) instead of `-v*g` on LIF; same code path.
- `names(host; all=true)` / `getglobal` in the Julia check script's `load` are wrapped in `Base.invokelatest` (world age: the include creates the binding after the function started). The plan's literal code returned an empty list on Julia 1.13.
- Clippy is run with `--no-deps` (coordinator ruling: bionet-core fails clippy and must not be edited).
- `nextest` has no `--message-format=short`; used the default human output.
- `Option::is_none_or` is used in analyze.rs (requires Rust >= 1.82; fine on dn1).

---
<!-- from BioNet-doc/docs/NEEDS.md -->
# NEEDS from lane `doc`
- dsl/library/codegen: synapse shape convention used by bionet-doc (D11): exactly one `Out` port whose type is not `Spikes` (post side); pre spikes are accepted if the component has an `OnPre` rule or an `In` port of type `Spikes`. An `In Spikes` port is not required, so codegen-style synapses with only `Out g` pass; extra `In` ports (e.g. `v_post`, a post-spike port) are allowed.
- refengine/julia-engine: bionet-doc compile rejects projections with `round_ties_away(delay_ms / dt_ms) < 1` (same rounding as BNSS) and negative weights for `bionet.exp_cond` / `bionet.exp_cond_stdp`, both as `InvalidValue`. It does not check `d > 2^20` or STDP `w_min <= weight <= w_max`.
- host: rasters are compiled as `RasterPlan {instrument, pop, port}`; assumes Event::Frame.spikes includes all pops. Probes are compiled to `bionet_proto::Command::Probe` via `ProbePlan::to_proto`.
- host/lesson: protocol steps (`set_param` at `at_ms`) are validated but not yet emitted; need a schedule format.
- contract: unit of `ProjSpec.weight` is unspecified.

---
<!-- from BioNet-dsl/docs/NEEDS.md -->
## dsl

1. **Contract (coordinator): document the output-port binding convention.** dsl, codegen (§3.2
   steps 3/7) and julia-engine (D3) all use: a non-Spikes `out` port's value is the state with the
   same name and dimension (both appear in the IR). CONTRACT.md should state this. An out port with
   no such state gets dsl warning W0703 and is rejected by codegen. Still open (optional): a port
   whose value is a derived expression (e.g. `out i : Current = g * (e_rev - v_post)`) needs a state
   today; a future `value: Option<Expr>` on `PortDecl` would remove that.
2. **Contract / library: no randomness in the whitelist.** A Poisson input component cannot be
   expressed (`ir.rs` allows only deterministic functions). Proposal: `Trigger::Poisson(Expr /*rate*/)`
   or a builtin counter-based `rand_uniform()` keyed per CONTRACT determinism rules.
3. **Contract: projection weight vs synapse params.** `ProjSpec.weight` has no defined link to a
   synapse component parameter (the CONTRACT example uses `g += w`). Proposal: convention "a synapse
   param named `w` receives ProjSpec.weight", documented in CONTRACT.
4. **app lane:** `ParamDecl.unit_label` is display-only and values are internal. Convert for display
   with `bionet_dsl::units::from_internal(value, &unit_label)` and back with `to_internal`.
5. **codegen lane:** call `bionet_dsl::validate_ir(&ir)` (or re-check `Expr::Call` names against
   `bionet_dsl::ALLOWED_FUNCTIONS`) before emitting Julia, for IR that did not come straight from
   `compile` (JSON files, documents). dsl mirrors three codegen rules (identifier length <= 64, the
   out-port/state binding, and the ExactLinear `lin` + coefficient check of §5.2/§5.3); if codegen
   changes any of them, tell the dsl lane so both stay identical.
6. **julia-engine / refengine:** refractory semantics (which states are clamped, whether ODEs are
   integrated during refractoriness) are not defined by the contract; dsl only checks the duration is
   a time.
7. **Contract (optional):** IR keeps no source units for literals, so rendered equations show internal
   numbers. If wanted, add `Expr::Qty { value, unit_label }` or keep `.bn` text as the doc source.
8. **Contract:** `solver` and `max_dt` are mandatory in IR even for event-only components; dsl
   therefore requires them in every `.bn` file.

---
<!-- from BioNet-host/docs/NEEDS.md -->
# NEEDS (lane `host`)

## 1. To julia-engine (assumptions the host relies on; `bionet-fake-engine` implements them)
- Bind `127.0.0.1:0`, print exactly `LISTENING <port>` + newline on stdout and flush. Other stdout/stderr lines are fine before and after (the host logs them).
- One client; JSON lines; serde externally tagged shapes: `"Pause"`, `{"Hello":{"protocol":1}}`, `{"Step":{"steps":5}}`, `{"Frame":{"step":3,"t_ms":3.0,"spikes":[["exc",[1,2]]],"probes":[]}}`. Never emit NaN/Inf (JSON null breaks the host decoder).
- Process commands strictly in order. Exactly one response for: LoadComponent -> `ComponentLoaded{id same as ir.id}` or `Error`; Build -> `Built` or `Error`; `Step{n}` from step k -> exactly one `Frame` per step with steps k+1..=k+n, the last one always emitted even with no spikes, then exactly one `Stats` (the host resolves a Step issued while running on that Stats); `Seek{s}` -> exactly one `Frame{step:s, spikes:[]}` after seeking. An `Error` replaces the response of the failing command. Fire-and-forget commands (Run, Pause, SetParam, Probe, Checkpoint) send nothing unless they fail (then `Error`).
- Error codes per command are exactly the julia-engine.md section 3.3 table (copied into `wire::error_codes_for`); the host attributes an Error to the pending request only if its code is in that command's set. Adding a code to a command requires updating the host table.
- A Pause arriving during a Step does not shorten it (processed after the Step's Frames and Stats). Only Shutdown may cut a Step short. NOTE: `docs/needs/julia-engine.md` currently says the julia engine stops a Step early on Pause/Shutdown (its plan 11.4). The host (and its fake engine) assume the opposite for Pause: with the early stop, `request(Step)` would wait for a Frame that never comes and end in a Step timeout + restart.
- Param log semantics the host's ReplayLog mirrors (10.3-10.4): SetParam stamped with the current step; Seek keeps the log and restores the original timeline's params; Run/Step/SetParam branch (drop entries stamped after the current step) when behind the furthest step.
- Codegen: the host sets `BIONET_CODEGEN_JULIA` in the engine's environment when it knows the codegen CLI (its own env var, else `bionet-codegen-julia[.exe]` next to the host executable, or `bionet-cli --codegen PATH`); otherwise the variable is absent and the engine falls back to PATH.
- `Frame{step:k}` carries spikes emitted while advancing from k-1 to k; `t_ms = k*dt`; probe keys `"<pop>.<state>"`.
- While running (after Run until Pause/Step/Seek/Build): emit Frames continuously and Stats at least once per second (heartbeat; the host kills the engine after `heartbeat_timeout`, default 10 s, of silence).
- Seek in a freshly started engine (state = step 0 after Build) must replay forward deterministically to the target step.
- Exit when stdin reaches EOF and when the TCP connection closes (orphan prevention); exit 0 within 5 s of `Shutdown`.
- Put the thread count in `engine_version` (e.g. `0.1.0+julia1.13.3+threads4`): determinism is per thread count and the result file records `engine_version`.
- Default launch line (plan): `julia --startup-file=no --project=engine-julia engine-julia/src/main.jl` with cwd = repo root, program from `BIONET_JULIA` else `julia`. This has no `-t`, so Julia runs single-threaded; pass `--engine-arg -t --engine-arg auto ...` (full replacement) or set `JULIA_NUM_THREADS` in the environment for threads. Pointing `BIONET_JULIA` at the real julia binary (not the juliaup shim) makes tree kill and RSS limits reliable.

## 2. To coordinator (proto v2 wishlist)
- Request ids on Command/Event (Error attribution is FIFO head + a per-command code table today, ambiguous for shared codes such as `not_built`), Ping/Pong for idle liveness, `Checkpointed{step}` ack, `Stepped` ack.
- Current workarounds: responses are matched FIFO against the head pending command (an Error resolves it only if its code is in that command's set; a Step issued while running resolves on the Stats after a Frame >= target); the watchdog heartbeat only runs while Run is active, so an idle hang is only detected at the next awaited command; checkpoint bookkeeping is host-side (the host stamps the step it last saw).
- Conflict to resolve: `docs/needs/app.md` item 1 asks for `EngineClient { fn send(&mut self, cmd: Command); fn try_recv(&mut self) -> Option<Event>; }`. The host plan (section 2.3) defines `EngineClient` as the blocking/result trait (`wait_ready`, `send -> Result`, `request`, `try_recv -> Option<HostEvent>`, `recv_timeout`, `state`, `engine_info`, `shutdown`). This lane follows the plan; the app lane must adapt (a thin wrapper over `Box<dyn EngineClient>` is a few lines).

## 3. To app lane
- Use `Box<dyn EngineClient>` (`ProcessClient` or `MockEngine`). egui: `ProcessClient::spawn(cfg)` with `cfg.waker = Some(Arc::new(move || ctx.request_repaint()))`; each frame `while let Some(ev) = client.try_recv()` with a budget (e.g. 2000 events). Never call `request`/`wait_ready` on the UI thread (they block); use `send` and react to responses in the stream. Show `HostEvent::EngineLost`/`Restarted`/`Failed`. The event channel is unbounded: poll it every frame. Run is NOT auto-resumed after a restart.
- `MockEngine` for app tests (the app writes its own fixtures; `testing::*` exists for this crate's tests and may be used but is not a maintained shared API); `MockEngine::inject` pushes arbitrary `HostEvent`s for failure-UI tests.
- Errors not attributed to a request (e.g. a rejected SetParam) arrive only as `HostEvent::Engine(Event::Error{..})`, so show them from the stream.
- After a `Restarted` the engine is at the checkpoint with the parameter log of the lost session, so the next Run/Step drops params stamped after the checkpoint (same as after a Seek back): re-send current slider values if they should hold.

## 4. To installer/packaging
- Do not ship `bionet-fake-engine` (test helper). Ship `bionet-codegen-julia[.exe]` in the same directory as the app and `bionet-cli` executables (the host's sibling discovery passes it to the engine as `BIONET_CODEGEN_JULIA`). Ship `engine-julia/` where the engine cwd expects it (repo-root layout), or launch with explicit `--engine-arg`/`EngineCommand`.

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
- `HostConfig` Seek timeout and others follow the plan; one addition: when a pending request resolves, the next pending request's deadline restarts from that moment (a request queued behind a long Step is not charged for the wait).
- Crash/startup errors wait up to 150 ms after the child dies so the stderr tail (e.g. "boom") is complete in `log_tail`.
- Runner: after a recoverable request error the runner calls `wait_restart` (which drains first) instead of draining separately, otherwise an already queued `Restarted` would be consumed and the wait would hang.
- `ProcessClient`/supervisor carry a few extra private fields; `Phase` carries only deadlines (the plan's `Replaying{plan}`, `ShuttingDown{reply}`, `Backoff{attempt}` payloads live in supervisor fields).

---
<!-- from BioNet-julia/docs/NEEDS.md -->
## julia-engine

1. **To host:** launch command as planned works (`--startup-file=no --project=engine-julia engine-julia/src/main.jl`); pass `-t N` (or `JULIA_NUM_THREADS`) to get threads, default is 1; set `BIONET_CODEGEN_JULIA` to the codegen binary; first start precompiles (up to ~2 min cold). All host assumptions of `docs/plans/host.md` step 13 are implemented: one Frame per step, Seek Frame with empty spikes, Stats every second while running and after each Step, exit on stdin EOF / socket close / Shutdown. A `Pause` that arrives during a `Step{n}` does not cut it short (all Frames up to k+n are sent, then the Step's Stats); a `Shutdown` does. Frames omit pops without spikes. Error codes: `bad_json`, `bad_command`, `unknown_command`, `protocol_mismatch`, `not_built`, `unknown_component`, `unsupported`, `ir_invalid`, `codegen_unavailable`, `codegen_error`, `codegen_bad_input`, `kernel_compile`, `kernel_mismatch`, `kernel_alloc`, `kernel_runtime`, `nonfinite_state`, `build_failed`, `unknown_pop`, `unknown_param`, `param_not_live`, `param_out_of_range`, `unknown_state`, `bad_neuron_index`, `probe_too_large`, `bad_value`, `seek_failed`, `internal`.
2. **To codegen:** the engine implements loader contract §0 exactly; it rejects a module whose warm-up allocates (`kernel_alloc`) or whose `COMPONENT_ID` differs from the IR id (`kernel_mismatch`). Generated synapses are used lumped per post neuron (`on_pre!` with `i` = post index); their single non-Spikes out port must match the post neuron's In port name and type. A live param `w` receives `ProjSpec.weight` (a `w` entry in `ProjSpec.params` is ignored with a stderr note). Limit, stated so library/app do not design around codegen's golden `exp_cond`: a generated synapse output is summed into the post neuron's In port of the same name, so in practice generated synapses must be current-based (out port `i_syn: Current` matching the neuron's `i_syn` input); conductance synapses with a reversal potential should use the builtin `bionet.exp_cond[_stdp]` with `bionet.lif`.
3. **To refengine:** the Julia builtins implement BNSS-1 verbatim and assert every golden value of refengine §6 R, C, A, S, P, T, G, N, K as copied into the julia-engine plan §15; `state_hash` equals `bionet-ref` for builtin-only networks (G1, G2, N1, T1 golden hashes pass bit-exactly, also with 1, 3, 4 and 7 chunks, serial and threaded).
4. **To library/dsl:** builtin ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` are reserved for the BNSS-1 native implementations (param names per refengine §3.5); Poisson stays an engine intrinsic (no randomness in IR). Synapse/neuron coupling for generated components: synapse out port name == post neuron In port name, same PortType.
5. **To coordinator (proto v2 wishlist):** `Checkpointed{step}` ack, request ids, a `ProjSpec` target-port field, Frame batching for high step rates, per-synapse state for generated plasticity.

### Uncertainties carried over from the plan (not resolved)
- Library `.bn` components with other ids/param names than the BNSS builtin tables go through codegen and are then not bit-exact with `bionet-ref`.
- Generated synapse lumping (D3) is exact only for linear dynamics with an `on_pre` effect linear in the weight.
- One Frame per step can flood the host for tiny networks at `speed = 0`.
- `bn_exp`/`round_ties_away` bit-exactness verified on dn1 (x86_64) only. Generated modules use Julia's `exp`/`expm1`, so they are bit-exact per machine, not across machines.
- Benchmark B2 (builtin synaptic event, 1 thread) measures 10.7 ns/event against a 10 ns target on a shared dn1 (load ~3); the loop is `@inbounds`, type-stable, allocation-free and scatter/memory bound; BNSS arithmetic was not changed to gain speed.

### Deviations
Smallest possible deviations from the plan; none changes a golden value or test expectation.
- Working copy is `/mnt/c/code/BioNet-julia` and the dn1 mirror is `~/code/BioNet-julia/engine-julia` (coordinator instruction; plan said `BioNet-julia-engine`). `tools/dn1.sh` uses the new path.
- `Engine` (server.jl) has one extra field `ch::Union{Nothing,Channel{String}}` so `run_slice!`/Step slices can reach the command channel (the plan's pseudo-code uses a free variable `ch`).
- `sm64_at`, `stream_key`, `uniform_index` also accept plain `Integer` arguments (needed by the plan's test literals such as `uniform_index(0, 10)`).
- The abstract command type is named `Cmd` as in the plan, which shadows `Base.Cmd` inside the module; the loader uses `Base.Cmd` explicitly.
- Test-only: the plan's json writer example `[true,nothing,1.5f0]` is written as `Any[...]` (a Julia array literal would promote `true` to `1.0`); `ProbeCmd` equality is checked field by field.
- `snapshot_bytes` encodes the kind tags as u8 for pops/projs but the fingerprint feeds them as u32; the format is engine-specific and only compared for equality.
- `tools/latency.jl` serves two fixture modules through one dispatching fake codegen script (the plan's `write_fake_codegen` serves one).

---
<!-- from BioNet-library/docs/NEEDS.md -->
# Cross-lane needs: lane `library`

Plan: docs/plans/library.md (revision 2). Items are numbered L1..L12. "Owner" is who decides or acts.

## L1. Builtin IR equals the engine tables (owner: refengine, julia-engine; informational)
components/lif.bn, poisson.bn, exp_cond.bn and exp_cond_stdp.bn compile to IR whose ids, kinds, rungs,
solver, max_dt, parameter lists (order, name, dim, unit label, default, min, max, live), LIF v init,
odes and events equal docs/plans/refengine.md 3.5 and 5.2 (checked against bionet_ref::builtin in the
library's Phase B tests). A LoadComponent of these IRs therefore leaves BNSS-1 behaviour and every
golden value unchanged. Differences are limited to doc strings, didactic text and items L4/L5 (which
the refengine plan is removing by aligning its fixtures).

## L2. Poisson stays an engine intrinsic (owner: coordinator; ruling applied)
poisson.bn declares only the interface and parameter; its IR has no states, odes or events. The dsl
warns W0701 (rate unused); expected.

## L3. Continuous out-port values are engine semantics (owner: coordinator, dsl, codegen)
exp_cond and exp_cond_stdp declare `port out i_syn : Current`; i_syn = g*(e_rev - v_post) is not
expressible in contract v0 (dsl W0703, plus W0701 e_rev and W0702 pre, v_post). Fine for builtins
(engines intercept the ids). If the coordinator adds algebraic outputs (dsl NEEDS item 1), the library
will bind i_syn and the warnings disappear. The dsl binding rule (a non-Spikes out-port binds to a
same-named state of the same dimension, no W0703) does not apply: neither synapse has a state named
i_syn. Codegen would reject these IRs (OutPortWithoutState); they must never be sent to codegen, which
julia-engine D1 already guarantees. The only generated component, surrogate_lif, has no non-Spikes
out-port.

## L4. Weight convention (owner: coordinator; resolved)
Coordinator decision: builtin synapses take ProjSpec.weight into a per-synapse weight at build; the
`state w : nS = 0 nS` that both builtin synapse files declare documents that weight and is ignored by
the engines. Generated synapses receive ProjSpec.weight through a live parameter named w (julia-engine
D4). A `w` entry in ProjSpec.params is ignored by the engines. The builtin files therefore keep w as a
state and never as a parameter (a parameter w would be a non-canonical name in every document-built
network, doc plan D18). The refengine plan is aligning its section 5.2 fixtures to declare `state w`
in both synapses; the library's Phase B tests accept the old and the aligned fixture.

## L5. exp_cond_stdp has no `In post : Spikes` port (owner: refengine; being resolved by the refengine plan)
The doc lane (D11, as revised) accepts a synapse that receives pre spikes via `OnPre` or an In Spikes port and has exactly one non-Spikes Out port; a `post` Spikes port is unnecessary. Postsynaptic
spikes reach `on post` from the projection's post population. The refengine plan is removing the extra
`In post: Spikes` from its exp_cond_stdp fixture to match this file; engines do not read builtin ports,
so nothing breaks in the meantime. The library's Phase B tests accept the old and the aligned fixture.

## L6. app palette fallbacks differ from the library (owner: app)
docs/plans/app.md section 4 builds its own fallback IRs: `bionet.exp_syn` (ruled: bionet.exp_cond),
Poisson `rate` with unit label "Hz" and default 0.02 and solver Euler (library: "1/ms", 0.01,
exact_linear), LIF solver ExpEuler (library: exact_linear), and negative weights for inhibition (engines
reject weight < 0; inhibition is e_rev = -80 mV with a positive weight). Please load components/*.bn
through bionet-dsl, or mirror these IRs exactly.

## L7. Frame convention used by bionet-lesson (owner: host, julia-engine; confirm)
SimResults::from_frames assumes: one Frame per step; Frame{step:k} has t_ms = k*dt and the spikes of
BNSS step k-1; silent populations may be omitted; probe keys "<pop>.<state>", one f32 per neuron in
Command::Probe order, sampled at the end of the step after the reset. This matches the host plan,
julia-engine D6/D9 and refengine 3.4.

## L8. Lesson runner integration (owner: host, app)
Run a lesson with: Lesson::from_json; validate_with_components(lesson, IRs compiled from
components/*.bn); per step: network_for_step(step, learner changes), LoadComponent every id in
lesson.components, Build, lesson.probe_commands(), Step{steps: lesson.run_steps(step)}, collect frames,
SimResults::from_frames; record answers; check(). Lessons use a frozen NetworkSpec, not a bionet-doc
Document (doc plan D16 leaves lesson protocols for later).

## L9. surrogate_lif needs a generated synapse to receive spikes (owner: julia-engine, codegen)
bionet.surrogate_lif is generated by codegen. julia-engine D2 forbids builtin synapses onto generated
populations, so in v0 it can be driven only by i_e (or by a future generated current synapse). Expected
forward behaviour for engine tests (no refractory period, reset -70 mV, dt 0.1 ms): first spike at
200 pA 55.5 ms, 300 pA 19.7 ms, 500 pA 9.5 ms; rate over [200, 1000) ms: 16.25, 42.5 and 83.75 Hz
(theory 16.42, 42.73, 85.06 Hz). Generated code may differ from BNSS-1 by one step at near-ties.

## L10. Meaning of rung (owner: coordinator)
Values follow refengine 5.2 (lif 4, poisson 1, exp_cond 3, exp_cond_stdp 4); surrogate_lif is 5, one
rung above lif on the biology-to-ML ladder. Please define the scale in CONTRACT.md.

## L11. Phase B dev-dependencies (owner: coordinator; approved)
crates/bionet-lesson has dev-dependencies on bionet-dsl and bionet-ref (path dependencies inside this
repo, no external crates) to compile the .bn files and run lesson 1 on the reference engine in tests.
Approved by the coordinator. Phase B is skipped only if the two crates are missing or do not compile.
Phase B result in this copy: passed (10 Phase B tests).

## L12. Clippy on frozen bionet-core (owner: coordinator; ruling applied)
Clippy runs with --no-deps because bionet-core does not pass clippy.

---
<!-- from BioNet-ref/docs/NEEDS.md -->
# Cross-lane needs: lane `refengine` (crate `bionet-ref`)

## library lane
- Component ids, param names, units and defaults must match `docs/plans/refengine.md` sections 3.5 and 5.2. bionet-ref matches params by name and reads defaults, ranges and the `live` flag from the `ComponentIr` it is given (`builtin::all()` provides fixtures).
- The STDP synapse is the combined id `bionet.exp_cond_stdp`, because `ProjSpec` has a single `synapse` field.
- Ids kept: `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`. Poisson spike probability is `1 - e^(-rate*dt)`.
- DEFAULT MISMATCH resolved: library.md now uses c_m 250 pF and v_reset -70 mV (section 3 / D9), matching the plan; no action needed.

## julia-engine lane
- Implement BNSS-1 (plan section 3) exactly, including `bn_exp` and `round_ties_away`. Cross-check against the G1, G2 and N1 golden hashes in the plan (all reproduced by bionet-ref).

## contract / coordinator
- (a) Poisson randomness cannot be expressed in `ComponentIr`, so it is an engine intrinsic keyed by component id.
- (b) The protocol has no command for poking a conductance or forcing a spike; bionet-ref exposes `add_conductance` and `set_state` as Rust API only.
- (c) Spike time convention: a spike detected in step n has time (n+1)*dt (end of step).

## Executor notes (small deviations from the plan)
- Clippy is run with `--no-deps` (coordinator ruling 3); `bionet-core` does not pass clippy.
- `lib.rs` carries `#![allow(clippy::assign_op_pattern, clippy::needless_range_loop)]`: the step code deliberately spells every operation as BNSS-1 writes it (`a = a + b`, index loops) so it can be compared line by line with the spec and the Julia engine.
- STDP step S5 is a private method `RefEngine::plasticity` (called from `step`) so that test T4 can drive it directly.
- `bytes()` counts the persistent state vectors only; per-step spike lists, the spike record and probe buffers are excluded.
- Poisson `p_spike` is checked in the tests by recomputing `1.0 - bn_exp(-(rate*dt))` (the engine does not expose it).
- Work copy is `/mnt/c/code/BioNet-ref`; the remote checkout is `~/code/BioNet-ref`; test and clippy target dirs are `~/code/targets/BioNet-ref-test` and `...-clippy`.
- Round 2: rule 5.3 ignored overrides implemented (a name declared as a `ParamDecl` but not canonical is ignored with warning `ignored param override <name> of <owner>`; undeclared names give `UnknownParamOverride`; duplicates checked first for every name). Fixtures aligned to library.md D3/D4: `w` state added to `exp_cond` and `exp_cond_stdp`, `x_pre`/`y_post` unit_label `"1"`, no `In post` port on `exp_cond_stdp`. Test `build::ignored_param_override` added.

---
<!-- content lane -->
3. **To refengine:** the Julia builtins implement BNSS-1 verbatim and assert every golden value of refengine §6 R, C, A, S, P, T, G, N, K as copied into the julia-engine plan §15; `state_hash` equals `bionet-ref` for builtin-only networks (G1, G2, N1, T1 golden hashes pass bit-exactly, also with 1, 3, 4 and 7 chunks, serial and threaded).
4. **To library/dsl:** builtin ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` are reserved for the BNSS-1 native implementations (param names per refengine §3.5); Poisson stays an engine intrinsic (no randomness in IR). Synapse/neuron coupling for generated components: synapse out port name == post neuron In port name, same PortType.
5. **To coordinator (proto v2 wishlist):** `Checkpointed{step}` ack, request ids, a `ProjSpec` target-port field, Frame batching for high step rates, per-synapse state for generated plasticity.

### Uncertainties carried over from the plan (not resolved)
- Library `.bn` components with other ids/param names than the BNSS builtin tables go through codegen and are then not bit-exact with `bionet-ref`.
- Generated synapse lumping (D3) is exact only for linear dynamics with an `on_pre` effect linear in the weight.
- One Frame per step can flood the host for tiny networks at `speed = 0`.
- `bn_exp`/`round_ties_away` bit-exactness verified on dn1 (x86_64) only. Generated modules use Julia's `exp`/`expm1`, so they are bit-exact per machine, not across machines.
- Benchmark B2 (builtin synaptic event, 1 thread) measures 10.7 ns/event against a 10 ns target on a shared dn1 (load ~3); the loop is `@inbounds`, type-stable, allocation-free and scatter/memory bound; BNSS arithmetic was not changed to gain speed.

### Deviations
Smallest possible deviations from the plan; none changes a golden value or test expectation.
- Working copy is `/mnt/c/code/BioNet-julia` and the dn1 mirror is `~/code/BioNet-julia/engine-julia` (coordinator instruction; plan said `BioNet-julia-engine`). `tools/dn1.sh` uses the new path.
- `Engine` (server.jl) has one extra field `ch::Union{Nothing,Channel{String}}` so `run_slice!`/Step slices can reach the command channel (the plan's pseudo-code uses a free variable `ch`).
- `sm64_at`, `stream_key`, `uniform_index` also accept plain `Integer` arguments (needed by the plan's test literals such as `uniform_index(0, 10)`).
- The abstract command type is named `Cmd` as in the plan, which shadows `Base.Cmd` inside the module; the loader uses `Base.Cmd` explicitly.
- Test-only: the plan's json writer example `[true,nothing,1.5f0]` is written as `Any[...]` (a Julia array literal would promote `true` to `1.0`); `ProbeCmd` equality is checked field by field.
- `snapshot_bytes` encodes the kind tags as u8 for pops/projs but the fingerprint feeds them as u32; the format is engine-specific and only compared for equality.
- `tools/latency.jl` serves two fixture modules through one dispatching fake codegen script (the plan's `write_fake_codegen` serves one).

---
<!-- from BioNet-library/docs/NEEDS.md -->
# Cross-lane needs: lane `library`

Plan: docs/plans/library.md (revision 2). Items are numbered L1..L12. "Owner" is who decides or acts.

## L1. Builtin IR equals the engine tables (owner: refengine, julia-engine; informational)
components/lif.bn, poisson.bn, exp_cond.bn and exp_cond_stdp.bn compile to IR whose ids, kinds, rungs,
solver, max_dt, parameter lists (order, name, dim, unit label, default, min, max, live), LIF v init,
odes and events equal docs/plans/refengine.md 3.5 and 5.2 (checked against bionet_ref::builtin in the
library's Phase B tests). A LoadComponent of these IRs therefore leaves BNSS-1 behaviour and every
golden value unchanged. Differences are limited to doc strings, didactic text and items L4/L5 (which
the refengine plan is removing by aligning its fixtures).

## L2. Poisson stays an engine intrinsic (owner: coordinator; ruling applied)
poisson.bn declares only the interface and parameter; its IR has no states, odes or events. The dsl
warns W0701 (rate unused); expected.

## L3. Continuous out-port values are engine semantics (owner: coordinator, dsl, codegen)
exp_cond and exp_cond_stdp declare `port out i_syn : Current`; i_syn = g*(e_rev - v_post) is not
expressible in contract v0 (dsl W0703, plus W0701 e_rev and W0702 pre, v_post). Fine for builtins
(engines intercept the ids). If the coordinator adds algebraic outputs (dsl NEEDS item 1), the library
will bind i_syn and the warnings disappear. The dsl binding rule (a non-Spikes out-port binds to a
same-named state of the same dimension, no W0703) does not apply: neither synapse has a state named
i_syn. Codegen would reject these IRs (OutPortWithoutState); they must never be sent to codegen, which
julia-engine D1 already guarantees. The only generated component, surrogate_lif, has no non-Spikes
out-port.

## L4. Weight convention (owner: coordinator; resolved)
Coordinator decision: builtin synapses take ProjSpec.weight into a per-synapse weight at build; the
`state w : nS = 0 nS` that both builtin synapse files declare documents that weight and is ignored by
the engines. Generated synapses receive ProjSpec.weight through a live parameter named w (julia-engine
D4). A `w` entry in ProjSpec.params is ignored by the engines. The builtin files therefore keep w as a
state and never as a parameter (a parameter w would be a non-canonical name in every document-built
network, doc plan D18). The refengine plan is aligning its section 5.2 fixtures to declare `state w`
in both synapses; the library's Phase B tests accept the old and the aligned fixture.

## L5. exp_cond_stdp has no `In post : Spikes` port (owner: refengine; being resolved by the refengine plan)
The doc lane (D11, as revised) accepts a synapse that receives pre spikes via `OnPre` or an In Spikes port and has exactly one non-Spikes Out port; a `post` Spikes port is unnecessary. Postsynaptic
spikes reach `on post` from the projection's post population. The refengine plan is removing the extra
`In post: Spikes` from its exp_cond_stdp fixture to match this file; engines do not read builtin ports,
so nothing breaks in the meantime. The library's Phase B tests accept the old and the aligned fixture.

## L6. app palette fallbacks differ from the library (owner: app)
docs/plans/app.md section 4 builds its own fallback IRs: `bionet.exp_syn` (ruled: bionet.exp_cond),
Poisson `rate` with unit label "Hz" and default 0.02 and solver Euler (library: "1/ms", 0.01,
exact_linear), LIF solver ExpEuler (library: exact_linear), and negative weights for inhibition (engines
reject weight < 0; inhibition is e_rev = -80 mV with a positive weight). Please load components/*.bn
through bionet-dsl, or mirror these IRs exactly.

## L7. Frame convention used by bionet-lesson (owner: host, julia-engine; confirm)
SimResults::from_frames assumes: one Frame per step; Frame{step:k} has t_ms = k*dt and the spikes of
BNSS step k-1; silent populations may be omitted; probe keys "<pop>.<state>", one f32 per neuron in
Command::Probe order, sampled at the end of the step after the reset. This matches the host plan,
julia-engine D6/D9 and refengine 3.4.

## L8. Lesson runner integration (owner: host, app)
Run a lesson with: Lesson::from_json; validate_with_components(lesson, IRs compiled from
components/*.bn); per step: network_for_step(step, learner changes), LoadComponent every id in

---
<!-- learn lane -->
LN1 (library): DONE in lane learn (coordinator grant): lessons/01_lif step `hit_40hz` now carries `"solution": [{"pop": "cell_a", "name": "i_e", "value": 303.5}]`. Optional for the library lane: add `demo`, `recap` and `quiz` to lesson 1 (formats in docs/plans/learn.md section 5).
LN2 (doc): lane learn added `NodeView.flipped: bool` (`#[serde(default, skip_serializing_if = "is_false")]`) and `ViewState::set_flipped` under a scoped coordinator grant. Layout only: never in the Document, never hashed; existing view JSON is byte-identical.
LN3 (content): the examples loader follows docs/plans/content.md: examples/<slug>/{network.json, example.json, view.json}. The embedded `ExampleMeta` is tolerant (extra fields such as `schema` and `expected` are ignored). Examples without a view are laid out with Tidy.
LN4 (host/app integration): the binary's default engine is the real Julia engine through bionet-host (`HostAdapter`, feature `julia`, in `bionet_app::hostclient`). When Julia or `engine-julia/` cannot be found, or the host gives up (fatal error), `FallbackClient` switches to the in-process `RefClient` (engine name "bionet-ref") with the toast "Using the built-in practice engine (Julia not found). Some components are unavailable." `--engine ref` forces it, `--engine mock` keeps the mock. Lesson experiments are allowed on any engine whose Ready.engine is not "mock". Problem P009 only fires for "bionet-ref". The Julia root is found through $BIONET_ROOT, then the exe folder and its parents, then the current folder and its parents (needs `engine-julia/src/main.jl`).
LN5 (refengine): RefEngine has no API to remove or replace a probe; RefClient reads `state()` each step instead of `add_probe`. A `remove_probe` or `replace_probe` would let it use the native probe path.
LN6 (coordinator): Flip is bound to H, not F, because F is "Fit" (app plan section 25, PiSim convention).
LN7 (refengine/lesson authors): the app's engine ids are p1, p2, ... (not the lesson's pop ids), so Poisson and connectivity streams differ from a run of the lesson spec as written. Lesson conditions must not depend on one random realisation (lesson 0's do not).
LN8 (library/content): bionet-lesson test `lint::components_directory_is_exact` was renamed `components_directory_contains_library` (coordinator request): it asserts the five library files are present and allows more .bn files.

---
<!-- lessons lane -->
## S1. Adopt the sidecar extras (owner: learn)
Main's bionet-lesson rejects unknown fields, so lessons 02-06 carry no learn-lane fields. Each
`lessons/NN_x/extras.json` holds `recap`, `quiz`, `layout` (every pop) and `steps.<id>.solution`
for every manipulation and challenge, in the learn.md 5.1 shapes. When the fields land, move them
into the lesson files (or have the app read the sidecar). `crates/bionet-lessons-check` uses the
solutions as the simulated learner; switch it to `Step.solution` at that point. No demos or UI
tasks were written (they depend on app geometry).

## S2. Projection parameters in setup and controls (owner: lesson format / learn)
`network_for_step` and the L3xx rules only know population parameters, so a lesson cannot let the
learner change a synapse's weight, e_rev, tau_syn or STDP rates, nor set them per step. Lesson 02
needs three fixed projections where one e_rev slider would teach the point directly; lessons 04
and 06 must "switch off" inhibitory populations with v_th = 20 mV instead of setting the
inhibitory weight to 0. Proposal: `ParamRef`/`ParamSet`/`ParamControl` gain an optional `proj`
(exactly one of pop/proj), applied to `ProjSpec.params`, plus a pseudo-parameter `weight` for
`ProjSpec.weight`; L4xx checks against the synapse IR.

## S3. Metrics for synapses and comparisons (owner: lesson format)
(a) No probe or metric for synapse state: STDP learning can only be read from spike times
(lesson 05). A `weight_mean` metric over a projection (engines have `weights(proj)`) would let a
checkpoint say "early weights grew to 3 nS". (b) No `v_min`/`v_mean`: an IPSP is measured as
`v_max` in a window around its trough. (c) Conditions are absolute; "A fires at least 3x B" is not
expressible, so Poisson lessons use generous absolute bands.

## S4. Protocol steps inside a run (owner: host / lesson format; same as doc's "schedule format")
Every run starts from the base network and parameters cannot change at a time inside a run, so a
learn-then-test protocol (train with the teacher, then switch it off and test the cue alone) is
impossible. Lesson 05 shows learning within one run instead.

## S5. Poisson checkpoints depend on population ids (owner: app / learn; informational)
Poisson streams are keyed by seed and pop id (BNSS-1 3.3). If the app renames lesson populations
(learn.md section 6 mentions engine ids p1/p2), Poisson realisations differ from bionet-ref's. The
band conditions of lessons 03, 04 and 06 hold for seeds 1..=20, so they should pass with any ids,
but the pinned exact values in bionet-lessons-check only hold with the lesson's own ids and seed.
Keeping lesson pop ids in the engine would make app runs reproduce the documented numbers.

## S6. Stale library lint (owner: library / coordinator; informational)
`crates/bionet-lesson/tests/suite/lint.rs::components_directory_is_exact` expects exactly five
files in components/, but main now has 21 (content lane). Not touched by this lane.

---
<!-- gpu lane -->
## gpu
<!-- gpu lane -->
G1. **To host / app:** GPU support is opt-in per machine with `julia --project=engine-julia/gpu -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()'` (about 3.5 GB of CUDA artifacts), followed by one engine start to precompile the extension (the first `using CUDA` plus extension precompile took about 3.5 minutes on dn1). The environment variables are:
- `BIONET_BACKEND=cpu|gpu|auto` (default `auto`);
- `BIONET_GPU_MIN_NEURONS` (auto threshold, default 54000, from the dn1 P100 sweep below);
- `BIONET_GPU_ENV` (path of the gpu environment, default `engine-julia/gpu`).

With the gpu environment installed, Ready arrives about 5.2 s after connect (CUDA loads after LISTENING, measured 5.1 s), and the first GPU Build compiles kernels in about 10.3 s (N1 x300, 54 000 neurons; 0.3 s for a second Build), well inside the 60 s Build timeout. `engine_version` gains `+gpu-<device>` (for example `+gpu-P100-PCIE-16GB`, `+gpu-RTX4090`) when a functional GPU is available. The backend used per Build is logged on stderr (`backend: gpu ...` / `backend: cpu (reason)`). The protocol is unchanged. Observed side effect (not in the plan): after CUDA.jl loads, the first CPU-path Build and first Step in that process are slower (latency-gpu on dn1: Build(G2) 2.2 s, first Step->Frame 2.0 s, versus 0.08 s and 0.06 s with `BIONET_BACKEND=cpu`), most likely method invalidation and recompilation caused by loading CUDA.jl. Hosts that care should set a longer first-Build timeout or use `BIONET_BACKEND=cpu` for small networks.
G2. **To refengine / app:** GPU results are bit-identical to the CPU engine and `bionet-ref`: same `state_hash`, `spikes_hash` and Frames, verified on the P100 for G1, P2, N1, N3, N4, A1-A5, S1-S3, K1 (G2ns), the planner references G2ns/MIX/DENSE, seek and live params, non-finite rollback, server Frames, and every benchmark case up to the 10^9-synapse network (all `hash_equal=true`). Only networks made of `bionet.lif`, `bionet.poisson` and `bionet.exp_cond` run on the GPU. `bionet.exp_cond_stdp` and generated components force the CPU for the whole network. Delivery relies on uniform weights within an `exp_cond` projection (count table); per-synapse weights would need the pull-based path (plan 17.1).
G3. **Deviation:** a GPU step allocates at most `384 x (pops + 2 x projs) + 512` bytes of host memory (CUDA.jl launch internals; measured 4224 B/step on N1, bound 6272). The CPU path is still allocation-free (test `cpu unchanged with gpu loaded`: 0 B).
G4. **Deviation (small):** `isfinite(vn)` in `lif_kernel!` compiled to a plain `sub.f64` (x - x), which tripped the plan's PTX audit regex. Replaced by an exponent-bit test (`isfinite_bits`), which is the same predicate with no float op. The PTX tests are unchanged and pass.
G5. **Note:** the engine `Manifest.toml` was regenerated (new `project_hash`); it still lists only `BioNetEngine` and `Sockets` (no weakdeps table was written by Julia 1.13.3). `tools/latency.jl` reports Hello->Ready 0.12 s (target 0.1) and exits 1 on dn1, with or without this lane (identical on unmodified main; dn1 load), so `latency` in CPU mode is not a regression signal here.
G6. **Benchmarks (dn1 Tesla P100 vs CPU 8 threads, dt 0.1, all hash_equal=true):**

| case | neurons | synapses | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|---|
| GB1 lif N=1e5 | 1e5 | 0 | 29 163 | 50 064 | 1.72 |
| GB1 lif N=1e6 | 1e6 | 0 | 131 577 | 325 757 | 2.48 |
| GB1 lif N=1e7 | 1e7 | 0 | 1 099 599 | 9 220 519 | 8.39 |
| GB2 N=1e5 K=100 | 2e5 | 1e7 | 63 397 | 161 783 | 2.55 |
| GB2 N=1e5 K=1000 | 2e5 | 1e8 | 93 439 | 237 936 | 2.55 |
| GB2 N=1e6 K=100 | 2e6 | 1e8 | 372 893 | 1 800 783 | 4.83 |
| GB2 N=1e6 K=1000 | 2e6 | 1e9 | 552 914 | 2 842 182 | 5.14 |
| GB2hi N=1e5 K=100 rate 0.1 | 2e5 | 1e7 | 91 833 | 341 907 | 3.72 |

GB1 ns/neuron-step (gpu / cpu): 0.292 / 0.501 (1e5), 0.132 / 0.326 (1e6), 0.110 / 0.922 (1e7). GB2 ns/syn-event (gpu / cpu): 2.87 / 8.77 (1e5, K=100), 0.588 / 1.64 (1e5, K=1000), 1.70 / 11.7 (1e6, K=100), 0.350 / 2.21 (1e6, K=1000); GB2hi 0.450 / 2.61. Build of the 10^9-synapse network took 154 s. GPU first step is 1.3 s for the first case of a process (kernel compile) and under 1 ms afterwards.

Sweep (N1 x scale, GPU vs CPU-8T):

| scale | neurons | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|
| 10 | 1 800 | 67 648 | 16 462 | 0.24 |
| 30 | 5 400 | 68 137 | 40 325 | 0.59 |
| 100 | 18 000 | 69 228 | 55 587 | 0.80 |
| 300 | 54 000 | 82 054 | 95 437 | 1.16 |
| 1000 | 180 000 | 125 932 | 289 194 | 2.30 |
| 3000 | 540 000 | 252 027 | 943 132 | 3.74 |

`suggested_gpu_min_neurons=54000`, now `GPU_MIN_NEURONS_DEFAULT`. The GPU floor is about 68 us per step (launch bound, 6 pops/projs x 2 launches plus the bitmap copy). Full results: `engine-julia/bench/results-gpu-2026-11-13-p100.txt`. The 4090 sweep (plan section 14) is for the coordinator and may replace the threshold.

---
<!-- ui-polish lane -->
UI1 (lesson): UiTask::describe() texts contain the symbols ▶ and ⏸ ("Press ▶ Run", "Press ⏸ Pause"). They render through egui's emoji faces (enabled by lane ui), but the rest of the UI uses painted icons. Consider plain words ("Press Run") in a later lesson-crate change.
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).

---
<!-- L-ch7 -->
<!-- from lane L-ch7 -->
# NEEDS from lane L-ch7
1. L-harness: no `trace_diff`-style check can express the Lorenz "1e-8 apart separate to O(10) by t = 40" criterion for two populations; `trace_diff` (probes [a, b]) fits and should be used in book_checks once the checker runs (measured: separation 1.8e-8 at t=10, 0.24 at t=30, 21 at t=40; max over run 42). The example currently checks only that both traces agree to 5e-3 at t = 5, 10, 20 and that |x1| <= 25.
2. L-harness / L-lessonfmt: lesson 13_book_ch7_dynamics uses only generated components (book.*); it is graded on the Julia engine (a scratch playthrough passed all 18 steps). `bionet-lessons-check` (bionet-ref) cannot run it.
3. L-harness: the lesson metric vocabulary has only v_max for probed states; `v_min`/`v_at` would let the lesson test decay (damped spring) and Hopf onset directly.
4. Convention note: spec 7.1 asks for tags "book" and "ch7"; main's TAGS list does not allow them, so examples use tags oscillation, dynamics, single_neuron. The coordinator may add the tags.
5. L-instruments: phase-plane views want x1 vs x2 plots for book_ch07_* (probes `x1`, `x2` are declared as state_probe instruments in every example); fhn also exposes the diagnostic state `i_in` (total input) for Fig 7.7a.
6. Book errata: FHN Jacobian entry -b/c is printed as -(1/3)(0.08) instead of -(0.8)/3 in eq. 7.53 and 7.58, which is why the printed tau/Delta (-1.34, 1.04; 0.51, 0.99) differ from the exact (-1.58, 1.35; 0.268, 0.857). Equilibria and stability types agree.

---
<!-- L-ch2 -->
<!-- from BioNet-book-ch2 (lane L-ch2) -->
# Needs from lane L-ch2
1. **L-harness / metrics:** book checks use `trace_diff` (ee.v vs exact.v, 1e-3 mV; probes are f32, so 1e-9 is not reachable), `isi_mean`, `isi_cv`, `rate_hz`, `first_spike_ms`, `probe_at`, `spike_times`, `spike_count`. Probe values of `V`-unit states are internal mV (0.632 V is 632).
2. **Examples with `book.runs`:** `book_ch02_stepsize` uses `book.runs` = dt 1.0 and 0.01 (network.json is at dt 1.0); its checks use `run` 0 and 1.
3. **Tags:** example.json tags omit `book`/`ch1`/`ch2` because main's TAGS list does not allow them; add them to TAGS if the spec wants them.
4. **Lesson `10_book_ch2`** is Julia-only (generated components); it is not checked by `bionet-lessons-check`. Validated with `Lesson::from_json` and `validate_with_components`; all prediction/checkpoint/manipulation/challenge conditions were replayed on the Julia engine and pass.
5. **Book typos recorded in component docs:** C = 3e-19 F (should be 3e-9 F); V_th 1 - 1/e^2 is 0.8647 but 0.864 is used (0.8647 is not reached at step 100 because 1 - e^-2 = 0.864665).
6. **Electrodes:** examples depend on `book.stim_step` from main (L-stim merged); `components/stim_*.bn` are not part of this lane.

---
<!-- L-ch4 -->
| GB1 lif N=1e6 | 1e6 | 0 | 131 577 | 325 757 | 2.48 |
| GB1 lif N=1e7 | 1e7 | 0 | 1 099 599 | 9 220 519 | 8.39 |
| GB2 N=1e5 K=100 | 2e5 | 1e7 | 63 397 | 161 783 | 2.55 |
| GB2 N=1e5 K=1000 | 2e5 | 1e8 | 93 439 | 237 936 | 2.55 |
| GB2 N=1e6 K=100 | 2e6 | 1e8 | 372 893 | 1 800 783 | 4.83 |
| GB2 N=1e6 K=1000 | 2e6 | 1e9 | 552 914 | 2 842 182 | 5.14 |
| GB2hi N=1e5 K=100 rate 0.1 | 2e5 | 1e7 | 91 833 | 341 907 | 3.72 |

GB1 ns/neuron-step (gpu / cpu): 0.292 / 0.501 (1e5), 0.132 / 0.326 (1e6), 0.110 / 0.922 (1e7). GB2 ns/syn-event (gpu / cpu): 2.87 / 8.77 (1e5, K=100), 0.588 / 1.64 (1e5, K=1000), 1.70 / 11.7 (1e6, K=100), 0.350 / 2.21 (1e6, K=1000); GB2hi 0.450 / 2.61. Build of the 10^9-synapse network took 154 s. GPU first step is 1.3 s for the first case of a process (kernel compile) and under 1 ms afterwards.

Sweep (N1 x scale, GPU vs CPU-8T):

| scale | neurons | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|
| 10 | 1 800 | 67 648 | 16 462 | 0.24 |
| 30 | 5 400 | 68 137 | 40 325 | 0.59 |
| 100 | 18 000 | 69 228 | 55 587 | 0.80 |
| 300 | 54 000 | 82 054 | 95 437 | 1.16 |
| 1000 | 180 000 | 125 932 | 289 194 | 2.30 |
| 3000 | 540 000 | 252 027 | 943 132 | 3.74 |

`suggested_gpu_min_neurons=54000`, now `GPU_MIN_NEURONS_DEFAULT`. The GPU floor is about 68 us per step (launch bound, 6 pops/projs x 2 launches plus the bitmap copy). Full results: `engine-julia/bench/results-gpu-2026-11-13-p100.txt`. The 4090 sweep (plan section 14) is for the coordinator and may replace the threshold.

---
<!-- ui-polish lane -->
UI1 (lesson): UiTask::describe() texts contain the symbols ▶ and ⏸ ("Press ▶ Run", "Press ⏸ Pause"). They render through egui's emoji faces (enabled by lane ui), but the rest of the UI uses painted icons. Consider plain words ("Press Run") in a later lesson-crate change.
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).

---
<!-- L-ch4 lane (book chapter 4 content) -->
CH4-1 (L-harness): f32 probe frames cannot meet `reference_trace` max_abs 1e-6 mV on a -65..+40 mV trace (float32 spacing near 40 mV is 3.8e-6). The `rheobase` example uses max_abs 1e-4 against `book/reference/out/fig4_11.csv`. Against f64 engine state the book scheme matches an independent Python implementation to 5e-11 mV.
CH4-2 (L-harness / book-gap §7.1): example `tags` must come from the content crate TAGS; "book" and "ch4" are not in it, so the ch4 examples carry only allowed tags (biophysics, ion_channels, single_neuron, f_i_curve, refractoriness). The book/chapter marker is the `book` key and the `book_ch04_` slug.
CH4-3 (L-harness): AP width is not an available metric. The `temperature` example checks peaks, `crossing_time` at -40 mV and `probe_at` instead. Proposal: `width_ms` (probe, level_mv, window_ms). Measured widths at -40 mV: 2.27 ms (phi 1), 0.65 ms (phi 3.82). At the half-amplitude level between rest and peak the width is 1.44 ms (phi 1), slightly below the plan band 1.5-2.5.
CH4-4 (L-stim): `stim_step` w range is +-10000 pA, so the largest pulse in `refractory_pairs` is 10000 pA (100 uA/cm2). The Fig 4.4 pulse (10 nA) is exactly at the limit.
CH4-5 (L-lessonfmt / L-harness): `lessons/12_book_ch4_hh` uses only constant i_e (schema-1 steps). Its conditions (spike_count, first_spike_time, mean_rate, v_max of probed e_ion) were checked by hand against Julia-engine results; it is not run by bionet-lessons-check.
CH4-6 (book errata, informational): Fig 4.8 line 9 sets alpha_n = 1.0 at V' = 10 mV, the true limit is 0.1 (the MATLAB listing has no special case); hh_book uses 0.1. Text p.124 says E_K about -80 mV, Table 4.1 and eq. 4.4 give -75.9 (formula gives -76.0). Text p.141 says about 60 Hz; the scheme gives 52 Hz.
CH4-7 (borrowed for testing only): components/stim_*.bn from main (L-stim), copied to dn1 temporarily; not in this lane copy. Examples current_steps, ap_conductances, refractory_pairs and temperature need them (book.stim_step).

---
<!-- L-whitelist -->
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).

---
<!-- from BioNet-book-whitelist/docs/NEEDS.md -->
# Cross-lane needs: lane `L-whitelist` (CONTRACT A1; plan `docs/plans/l-whitelist.md`)

## W1. Engine must pass the instance range and step index to ctx modules (owner: L-cable now, then L-plasticity; engine-julia)
Generated modules that use `idx`, `pop_size` or `rand_*` define `const HAS_CTX_ARGS = true` and context methods with three trailing `Int` arguments `(i0, npop, nstep)` (loader contract 0.4/0.6/0.9 in `crates/bionet-codegen-julia/LOADER_CONTRACT.md`). Their legacy signatures still work but assume one chunk (`i0 = 0`, `npop = size(S,1)`, `nstep = round(Int, t/dt)`), so with P > 1 threads `idx` and the per-instance streams are chunk-local and results depend on the thread count. Exact change:
1. `loader.jl` `read_module_interface`: `ctx = isdefined(M, :HAS_CTX_ARGS) && Bool(getglobal(M, :HAS_CTX_ARGS))`; add `ctx_args::Bool` to `GenModule` (do not add `:HAS_CTX_ARGS` to the required-symbol list: absent means false).
2. `build.jl` `gen_init!`: if ctx, `pop.kernel.init!(pop.S[k], pop.R[k], pop.p, pop.lo[k] - 1, pop.n)`; `gen_proj_init!`: `q.kernel.init!(q.G[k], q.R[k], q.p, q.post_lo[k] - 1, q.n_post)`.
3. `step.jl`: `gen_pop_update!` → `pop.kernel.step!(S, pop.R[k], pop.p, X, pop.SPK[k], pop.NSPK[k], ctx.t, ctx.dt, pop.lo[k] - 1, pop.n, ctx.n)`; `gen_proj_decay!` → `q.kernel.step!(G, q.R[k], q.p, q.X[k], q.SPK[k], q.NSPK[k], ctx.t, ctx.dt, q.post_lo[k] - 1, q.n_post, ctx.n)`; `deliver_chunk!(::GenProj)` → `kern.on_pre!(G, R, p, X, j - lo + 1, t, dt, lo - 1, q.n_post, ctx.n)`; `gen_on_pre_one!` likewise. Non-ctx modules keep today's calls (branch on the stored Bool or carry it as a type parameter; the untaken branch never runs, so it is safe for modules without the context methods).
4. `warmup_and_measure`: exercise the ctx form for ctx modules (set `ctx.n` with `ctx.t = n*dt`); the allocation check must stay 0.
5. Nothing else: the RNG is stateless (pure function of seed, site, instance, step), so checkpoint, seek, the state hash and the protocol are unchanged; `ctx.n` is already the step index with `t = n*dt`.
6. `test_threads.jl`: add a generated component using `rand_uniform`, `rand_normal`, `rand_shared` and `idx` (e.g. `crates/bionet-codegen-julia/tests/fixtures/rng_events.bn`) and assert bit-identical spikes and states for P = 1, 3, 7. The codegen-side equivalent already passes (`julia/check_generated.jl`, "bit-identical across chunkings 1/3/7").
7. Sync the verbatim copy of codegen §0 in `docs/plans/julia-engine.md` (owned by the engine lane) with the A1 delta.
Until W1 lands, ctx components are exact only with one engine thread (`P = 1`); the `HAS_CTX_ARGS` constant lets the engine refuse or serialise them meanwhile.

## W2. IR evaluator must mirror A1 (owner: L-harness, `bionet-analysis`)
Implement `sin`, `cos`, `idx`, `pop_size` and the RNG of loader contract 0.9 exactly: `sbits = bits(seed + 0.0)`, `k_site = sm64_at(sbits, site)`, `k = sm64_at(k_site, j)` (not for `rand_shared`), uniform/shared `u53(sm64_at(k, n))`, normal Box-Muller with `u1 = (Float64(sm64_at(k, 2n) >> 11) + 0.5)*2^-53`, `u2 = u53(sm64_at(k, 2n+1))`, `sqrt(-2 ln u1)*cos(6.283185307179586*u2)`; `n = -1` in inits; site ordinals in the 0.9 traversal order. Uniform draws are bit-exact across languages; normal draws match to libm accuracy (Julia's `log`/`cos` vs Rust's).

## W3. `stim_sine` can use `sin()` now (owner: L-stim; book-gap 7.2)
The one-line switch of `components/stim_sine.bn` from the RK4 rotation pair to `sin(...)` is not done here (outside this lane's paths in this round). `freq` in Hz is stored as 1/ms internally, so `dc + w * sin(2 * 3.141592653589793 * freq * (t - t_on))` is dimensionless and needs no conversion. `sin` needs no engine change (it is not a ctx feature).

## W4. Using the RNG in content (owner: L-stoch, L-ch3plast; informational)
- Convention: `param seed : 1 = 1 [0 .. 1e9] live "Random seed.";` and `rand_uniform(seed)`. A literal, an expression, a state or a dimensioned parameter as seed is rejected (dsl E0303, codegen `BadRngSeed`).
- Populations using the same component, the same seed value and the same call site draw identical streams. Give independent populations different seeds; equal seeds with `rand_shared` give a shared mother process across populations (correlated inputs).
- One call site evaluated several times in one step returns one value: RK4 stages (noise held over the step, like an input) and repeated `on_pre!` calls for the same post neuron in one step (two pre spikes onto one lumped synapse row). Per-event independent draws need distinct call sites or per-synapse instances (L-plasticity, `Kind::Plasticity`).
- In `step!` the step index is the same in the integration and the event pass (event rules see `t + dt` but draw with `n`).
- Bernoulli-per-step sources: `on when rand_uniform(seed) < rate * dt { emit spikes; }` caps the rate at one spike per step, like `bionet.poisson`.

## W5. Frozen doc comment (owner: coordinator)
`crates/bionet-core/src/ir.rs:12` (doc comment of `Expr::Call`) still lists only the original 11 functions. Text-only change in a frozen crate; the authoritative list is now `bionet_dsl::ALLOWED_FUNCTIONS` (16 entries) and codegen §3.2 step 9. `docs/CONTRACT.md` A1 needed no edit.

## W6. Deviations / decisions (informational)
- `CODEGEN_VERSION` stays `0.1.0`: modules without the A1 names are byte-identical (all existing goldens unchanged, hashes unchanged); A1 text only arises from IR the old codegen rejected.
- `GeneratedModule.interface.has_ctx_args` is serialized only when true (old JSON unchanged).
- `bionet-codegen-julia` gained a dev-dependency on `bionet-dsl` for end-to-end fixture tests (`tests/fixtures/*.bn`).
- Tests changed by the contract change (not goldens): dsl render/validate tests and the codegen `err_unknown_function` test use `tan` instead of `sin` as the non-whitelisted example; the dsl property generator skips `rand_*`.

---
<!-- L-host -->
| GB2 N=1e5 K=1000 | 2e5 | 1e8 | 93 439 | 237 936 | 2.55 |
| GB2 N=1e6 K=100 | 2e6 | 1e8 | 372 893 | 1 800 783 | 4.83 |
| GB2 N=1e6 K=1000 | 2e6 | 1e9 | 552 914 | 2 842 182 | 5.14 |
| GB2hi N=1e5 K=100 rate 0.1 | 2e5 | 1e7 | 91 833 | 341 907 | 3.72 |

GB1 ns/neuron-step (gpu / cpu): 0.292 / 0.501 (1e5), 0.132 / 0.326 (1e6), 0.110 / 0.922 (1e7). GB2 ns/syn-event (gpu / cpu): 2.87 / 8.77 (1e5, K=100), 0.588 / 1.64 (1e5, K=1000), 1.70 / 11.7 (1e6, K=100), 0.350 / 2.21 (1e6, K=1000); GB2hi 0.450 / 2.61. Build of the 10^9-synapse network took 154 s. GPU first step is 1.3 s for the first case of a process (kernel compile) and under 1 ms afterwards.

Sweep (N1 x scale, GPU vs CPU-8T):

| scale | neurons | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|
| 10 | 1 800 | 67 648 | 16 462 | 0.24 |
| 30 | 5 400 | 68 137 | 40 325 | 0.59 |
| 100 | 18 000 | 69 228 | 55 587 | 0.80 |
| 300 | 54 000 | 82 054 | 95 437 | 1.16 |
| 1000 | 180 000 | 125 932 | 289 194 | 2.30 |
| 3000 | 540 000 | 252 027 | 943 132 | 3.74 |

`suggested_gpu_min_neurons=54000`, now `GPU_MIN_NEURONS_DEFAULT`. The GPU floor is about 68 us per step (launch bound, 6 pops/projs x 2 launches plus the bitmap copy). Full results: `engine-julia/bench/results-gpu-2026-11-13-p100.txt`. The 4090 sweep (plan section 14) is for the coordinator and may replace the threshold.

---
<!-- ui-polish lane -->
UI1 (lesson): UiTask::describe() texts contain the symbols ▶ and ⏸ ("Press ▶ Run", "Press ⏸ Pause"). They render through egui's emoji faces (enabled by lane ui), but the rest of the UI uses painted icons. Consider plain words ("Press Run") in a later lesson-crate change.
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).

---
<!-- L-host lane (book target: protocols, sweeps, export; plan docs/plans/l-host.md) -->
# NEEDS (lane L-host)
- **LH1 (doc, app, L-harness, L-lessonfmt): map document protocols to host steps.** `bionet-host` does not depend on `bionet-doc`. Callers convert `doc.protocol.steps` (`{at_ms, action: set_param{node, name, value}}`) into `RunInput.protocol` (`ProtocolStep{at_ms, target, name, value}`). The target is a population or projection id, as in `SetParam.pop`. A `Group` node must be expanded into its member populations by the caller. `CompiledNetwork` carries no protocol today; consider adding `protocol: Vec<(f64, String, String, f64)>` there (doc lane).
- **LH2 (app): exact timing needs Step-driven playback.** Timed steps are exact only when playback advances with `Step` cut at the stamps; use `ProtocolCursor` (`due`, `next_stamp`, `rewind` on Seek and on Restarted). With free `Run`, a step can be applied only when the frame at or after its stamp arrives, which is late by the frames still in flight.
- **LH3 (app): a Step after a backward Seek drops later SetParams.** The engine branches on the Step that follows a backward Seek, and the parameter changes stamped later are lost (julia `maybe_branch!`). A player must call `ProtocolCursor::rewind(seek_step)` so they are sent again.
- **LH4 (julia-engine, informational): the host relies on this timing rule.** A `SetParam` written while the engine sits at step k is stamped k, and the update from k to k+1 is the first to use it. This was verified on Julia: `lif_curr`, i_e set at 100 ms with dt 0.1 gives v = v_rest in frames ≤ 1000 and v rising from frame 1001.
- **LH5 (L-instruments, L-harness): sweeps and summaries are host API.**
  - Sweeps: `bionet_host::sweep::{SweepSpec, run_sweep, expand, sweep_summary_csv}`, or `bionet-cli sweep` (`--csv`, `--results-dir`, `--jobs`).
  - Per-run metrics: `bionet_host::summarize`, giving rate, ISI mean and CV, `isi_rate_hz`, first spike, and probe min/max/mean/last.
  - Richer analysis (PSTH, phase plane and so on) stays in `bionet-analysis`.
- **LH6 (coordinator, informational): restart semantics changed slightly.** After any `Restarted`, `run_headless` now seeks back to the resumed step. It ignores frames that arrive before its own next Step, because they come from commands the supervisor deferred across the restart. It then re-sends the protocol state that was in force at that step. Results of runs without a protocol are unchanged, apart from one extra `Seek` (a no-op) after a restart.

---
<!-- L-lessonfmt -->
LF1 (L-harness, `bionet-book-check`): l-harness.md §1.6 runs lessons with `network_for_step` + `probe_commands` + `check`. That stays correct for plain lessons only. For book lessons use the contract in l-lessonfmt.md §4: `Lesson::learner_solution(step)` -> `Overrides`; `lesson.run_plan(step, &ov, None | Some(point))` (Build `plan.network`, send `plan.probes`, then per segment `Step{steps}` followed by `then[i].command()`); `SimResults::from_frames(events, &lesson.probe_specs(), plan.params(), plan.duration_ms)` then `plan.stamp(&mut r)`; sweep points go into `LessonResults.sweeps[step.id]` in point order; grade with `check_with(&lesson, &results, &CheckContext::load(&lesson, root)?)`. Discover lessons by `lessons/1N_book_*` or `lesson.engine == Engine::Julia`; the harness supports `Feature::ALL`. Protocol slicing (`k = round_ties_away(at_ms/dt)`, value first visible in frame k+1), frame timing and the CSV format are the same as in l-harness.md §1.2/§4; `trace_at`, `crossing_*`, `isi_mean`, `reference` and `first_above` use the harness definitions.
LF2 (L-instruments): the lesson `Instrument` kinds (`trace`, `raster`, `phase` with `nullclines`/`vector_field`/`fixed_points`, `space_time`, `profile`, `histogram` (`isi` | `trace_last`), `rate`, `difference`, `sweep_curve`, `bifurcation`) and `Overlay {csv, x_col, y_col, label, figure?}` are the contract (l-lessonfmt.md D-F11). New kinds are additive (`#[non_exhaustive]`); ask this crate's owner to add a variant rather than overloading one.
LF3 (app, L-tutorial-ui): (a) the app embeds every `lessons/*/lesson.json` (build.rs). Once content lanes add `lessons/1N_book_*`, the lesson menu will offer lessons that use protocols, sweeps, projection knobs or Julia-only components, and the current runner would run them wrongly. Until the app supports them, filter with `lesson.unsupported(&APP_FEATURES)` (non-empty = hide or mark "needs a newer BioNet") and never run `engine == Julia` lessons on the RefClient fallback. App tests that iterate all embedded lessons should apply the same filter. (b) To support them: run with `run_plan`/`probe_specs`/`stamp`, show `controls.proj_visible`/`proj_changeable`, use `proj_solution` for "Show me the answer", render `instruments_for(step)`, `step.equations` via `EquationRef::resolve` + `bionet_dsl::render::{ode_latex, event_latex}`, and `StepReport.sweep`.
LF4 (L-host): lesson protocols are sent as `Command::SetParam{pop: <pop or projection id>, ...}`. engine-julia's `resolve_param` already accepts projection ids; bionet-ref's `set_param` does not (pops only). The `weight` pseudo-parameter (ProjSpec.weight) is build-time only and rejected in protocols (L357).
LF5 (L-plasticity): lesson projection probes (`record.proj_probes`) are sent exactly as A2 (`Probe{pop: proj, state, neurons: synapse indices}`, frame key `"<proj>.<state>"`). Synapse indices follow the engine's projection order; please document that order (for AllToAll and FixedProb) in the plasticity plan so lessons can pick synapses.
LF6 (coordinator, lessons/learn): NEEDS S2 (projection parameters: `proj_setup`, `controls.proj_*`, `expect_proj`, `proj_solution`), S3a (weights: `trace_last`/`trace_mean`/`frac_in` on a projection probe), S3b (`trace_min`, `trace_mean`), S3c (`ratio`/`difference` conditions) and S4 (learn-then-test: `protocol`) are now expressible. Lessons 02–06 can adopt them (lesson 05 weight checkpoint, lesson 02 e_rev slider, lessons 04/06 inhibitory weight 0) once the app supports the features (LF3). library.md §6.1 lists only the original codes; the new codes (L013, L014, L206–L209, L350–L384, L409–L414) are in l-lessonfmt.md §3.
LF7 (content lanes writing `lessons/1N_book_*`): set `"engine": "julia"` (L013 rejects non-builtin components otherwise) and give each lesson a `book` ref; run `validate_with_components` against the compiled `components/*.bn` IRs.
LF8 (tutorial.md author): docs/plans/tutorial.md did not exist while this lane ran. The format covers the book-gap §6 list (protocols, sweeps with curve conditions, projection knobs, weight metrics, instruments with figure overlays, equation refs, per-step dt, `engine: julia`). If the curriculum needs more, extensions are additive optional fields; ask this crate's owner.
LF9 (ui-polish UI1): not done here. Changing `UiTask::describe` texts would break app and lesson tests that pin them; do it together with the app lane.

---
<!-- L-cable -->
C1. **To library / owner of `components/**` (book-gap assigns these to L-cable, outside this lane's grant):** add `components/cable_passive.bn` (`id "bionet.cable_passive"`) and `components/cable_hh.bn` (`id "bionet.cable_hh"`), kind neuron, intrinsic interface only like `poisson.bn`: ports `in i_syn : Current`, `in g_e : Conductance`, `in g_i : Conductance`, `out spikes : Spikes`; states `v : mV`, `m`, `h`, `n : 1`; the global params of l-cable.md §3 with their units/ranges (rL Ω·cm, cm µF/cm², gL/gna/gk mS/cm², e_* mV, theta, active, scheme, heat_mode, spike_thresh, spike_comp, input_comp). Segment (`segK_*`, K = 1..32) and injection (`injJ_*`, J = 1..4) params need not be declared: the engine accepts undeclared cable params in `PopSpec.params`; declared ones override default/min/max inside the engine range. A third id `bionet.cable` (generic, `active` default 0) is also registered. UI5 applies (icons).
C2. **To bionet-ref / host / app:** `bionet.cable*` is Julia-only (CONTRACT A3). bionet-ref must refuse it as an unknown component; the GPU backend falls back to CPU with `backend: cpu (… network contains bionet.cable (cpu only))`. Population size = number of compartments (≤ 4096); probes `v`, `m`, `h`, `n` per compartment (population index = segment-table order, each segment proximal→distal unless `segK_rev = 1`).
C3. **To L-ch56 (content on the cable):** conventions and verified settings in l-cable.md §2–§3, §7, §11. Book-equivalent values: passive physiology a = 2 µm, rL = 200 Ω·cm, gL = 0.05 mS/cm² (rm = 2 Ω·m²), e_l = 0, v_init = 0; the book's α input `30·alphaFun(t, 0.5)` (units 1e-10 A) is `injJ_kind = 1, injJ_amp = 551.8 pA, injJ_tau = 0.5`; the book's point current 1e-10 A is `injJ_amp = 100`; Fig. 5.4's 1e-7 A/m is `segK_iline = 0.1` pA/µm; the book grid of N nodes spacing Δx is one segment of N compartments of length N·Δx with Dirichlet (`bc = 1`) end compartments; sealed ends in the book are `bc = 2` (ghost point), AP initiation of Figs. 5.16/6.10 is `bc = 3`; heat mode reads `len_um` and `dt_ms` as dimensionless (triangle IC = two segments with `vi0/vi1`). Fig. 6.15 with the book's compartment numbers: seg1 root; seg2 parent 3 attach 0 rev 1; seg3 parent 1 attach 1; seg4 parent 3 attach 1 (free ends seg1 bc0, seg2 bc1, seg4 bc1). Measured bands to use (the book-gap 0.40 ± 0.04 mm/ms is not what the book's algorithm gives): Fig. 5.16 arrival at 1 mm 2.4 ± 0.25 ms, speed 0.47 ± 0.05 mm/ms; FE heat instability at Δt = 0.0013 exceeds the IC maximum by step 80, not 40. Electrodes (L-stim §7.2) onto a cable inject into every compartment (lumped time-driven rows are identical); set `input_comp` to put one into a single compartment, or use the built-in `injJ_*` sites.
C4. **To L-harness:** reference numbers for book/reference (l-cable.md §11): Fig. 5.12 V(0) = 5.86, V(±1 mm) = 9.03 mV at 150 ms; Fig. 5.16 (staggered gating) t(1 mm) = 2.347 ms, t(2 mm) = 4.262 ms, peaks 37.9 / 42.1 mV; book-listing scheme (bug-fixed, `scheme = 1`) t(1 mm) = 2.418 ms; the verbatim Fig. 5.22 listing (stale γ, frozen end rows) gives t(1 mm) = 2.407 ms, speed 0.46 mm/ms, collision peak 48.9 mV. Fig. 6.10 fronts 1.34 / 17.12 / 21.85 mm at 2 / 4 / 6 ms.
C5. **To coordinator (L-whitelist W1, done):** the engine reads `HAS_CTX_ARGS` (absent = false) into `GenModule.ctx_args` and calls the context methods for `init!` (`i0, npop`; two ints, as codegen §0.6 defines it — the coordinator message's third `0` argument does not exist in the contract), `step!`, `on_pre!` (`i0, npop, nstep = ctx.n`) in populations, synapse groups, delivery and warm-up. Zero allocation and P = 1/3/4/7 bit-identity verified with main's `rng_events` through the real codegen binary. `docs/plans/julia-engine.md` (not in this lane's grant) could mention `GenModule.ctx_args`.
C6. **Deviation note (engine):** `tools/dn1.sh` takes `BIONET_DN1_DIR` (default unchanged `code/BioNet-julia`) so other lanes can test in their own dn1 directory.

---
<!-- L-harness -->
# Cross-lane needs (lane L-harness)

1. **coordinator / bionet-content (resolved in main):** `example.json` passes `book` and `book_checks` through, and V7 allows protocol steps when `book` is present. Book runs and sweeps live inside `book` (`book.runs`, `book.sweeps`); no other top-level keys are needed. Optional later step: `bionet-content` could validate `book`/`book_checks` with the typed structs in `bionet_book_check::schema` (`ExampleJson::parse`) instead of passing raw JSON through.
2. **L-ch4:** `examples/book_ch04_rheobase` check 5 (`rate_hz` of `i_6_3` in [20, 100] ms, band [48, 56]) measures 62.5 Hz (5 spikes in 80 ms). The band is 1000/ISI. Use `{"metric": "isi_mean", "pop": "i_6_3", "window_ms": [0, 100], "between": [18, 21]}` or a count band.
3. **L-cable / coordinator (book-gap acceptance):** Fig 5.16 velocity from the literal Fig 5.22 program is 0.505 mm/ms (arrival at 1 mm: 2.41 ms, at 2 mm: 4.39 ms; `book/reference/out/fig5_16.csv`), not 0.40 ± 0.04. Table 5.1 order ratios must be measured against the time-exact semi-discrete solution (`table5_1.csv` column `err_vs_semidiscrete`), not the Fourier series: at Δx = 0.05 the spatial error dominates.
4. **L-ch7:** under a downward ramp of 0.0005 per time unit, the FHN oscillation starts at I ≈ −0.459 (`ch7_numbers.csv`, `fhn_ramp_onset_I`). That is slow passage through the Hopf point at −0.3465. The band [−0.45, −0.33] fails for that rate; use a slower ramp or widen the band to −0.5.
5. **content lanes (all):** frames time a spike at the end of its step; the book times it at the start (Table 2.2 = Jacobi update + `t − dt`). With book numbers in `spike_times.expect`, add `dt` or use `tol_ms ≥ dt`.
6. **L-plasticity (wave 3):** `weight_mean` checks and the v1 `expected.weights` lines report `skipped` until the engine answers `Probe{pop: <proj>, state: "w"}` (D2). The checker already requests `"<proj>.w"` probes; once frames carry `"<proj>.w"`, the checks run with no checker change.
7. **L-instruments / L-tutorial-ui:** use `bionet-analysis` (`Plane`, `FixedPoint::readout`, `scan_fixed_points`, `hopf_crossings`, spike/trace metrics, `Csv`) for the phase-plane readout and overlays; the API is in docs/plans/l-harness.md §2. Overlay CSVs are in `book/reference/out/`.
8. **L-lessonfmt:** `bionet-book-check` runs `lessons/1N_book_*` with the current `bionet-lesson` schema 1 (solution/guided values as the simulated learner). When `engine: "julia"` and timed protocols land in the lesson format, the protocol slicing in `bionet_book_check::session` (`RunPlan.schedule`) can be reused as is.

---
<!-- L-ch3syn -->
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.
UI3 (coordinator/installer): Inter 4.1 (SIL OFL 1.1) is embedded; installers must ship crates/bionet-app/assets/fonts/OFL-Inter.txt.
UI5 (content/library): every new component file needs a painted icon in crates/bionet-app/src/icons.rs (`every_library_component_has_icon` fails otherwise); until then it shows its kind's fallback icon only if that test is relaxed.
UI4 (coordinator): the canvas and plots stay dark in the Light theme by design (data colours are tuned for a dark ground).

---
<!-- from lane L-ch3syn (book chapter 3 synapses), 2026-11-13 -->
## L-ch3syn

1. **bionet-app (info):** this working copy's `lesson::playthrough::every_embedded_lesson_has_a_playthrough`
   asserts exactly 7 lessons and fails with `lessons/11_book_ch3_synapses/`; main's version no longer
   has that assertion, and the lane's files pass main's bionet-content, bionet-lesson and bionet-app
   suites. Nothing to do once merged on current main.
2. **L-harness:** the Fig. 3.7 "phase in the rising half-cycle" measurement needs a metric such as
   `spike_phase_fraction {pop, period_ms, phase_ms: [lo, hi], t0_ms}`; not used in `book_checks`.
3. **L-harness:** strict equality checks (direct sum vs trace, 1e-9 relative) cannot be expressed on
   Float32 probe frames; `book_checks` use `trace_diff <= 1e-5`. The lane verified 1.1e-16 (exp) and
   2.8e-16 (alpha) relative on Float64 engine state. A Float64 probe option (or a checker-side
   in-process run) would allow the spec's 1e-9 bands.
4. **julia-engine (info):** generated synapse params named `w` appear in `ProjSpec.params` because
   bionet-doc resolves every declared param; the engine prints `ignored param w of proj ...:
   ProjSpec.weight wins` once per projection. Harmless, but noisy for book examples (every conductance
   synapse here has a live `w`). bionet-doc could skip `w` for synapses, or the engine could stay quiet
   when the value equals the default.
5. **coordinator (spec correction, book-gap §5 L-ch3syn acceptance):** (a) the forward-Euler
   Izhikevich cell cannot reach `nonfinite_state` under a huge conductance: the reset rule catches each
   positive overshoot, so it fires a spurious spike every other step instead (48 spikes in 100 ms,
   V down to -660 mV); `book_ch03_semi_implicit_stability` checks that. (b) Fig. 3.7: RS at 115 pA
   DC fires at its own ~18 Hz and the 30 pA sine only modulates it, so "80% of spikes in the rising
   half-cycle" is false (2/7 sine-only); dropped. (c) moderate input: FE and semi-implicit spike steps
   agree for 4 of 7 spikes, the rest within 2 steps (book: "identical graphs").
6. **L-stoch:** the `_ref` variants of `book_ch03_temporal_summation` / `book_ch03_rs_three_synapses`
   can reuse the components unchanged; the alpha weight convention is w = peak = K*tau_alpha/e
   (book K = 2, tau_alpha = 2 ms -> w = 1.4715 nS).
7. **L-ch3plast:** `book.alpha_cond` uses an exact two-state map (identical to the direct sum at the
   grid for any dt), and `book.alpha_direct` is the eq. 3.11 ring of 8 spike times; both expose the
   conductance only to the post neuron (monitor `g_e_obs` in `book.lif_cond`). Port convention and
   I3 rule order: `docs/plans/l-ch3syn.md` §2-3.
8. **app icons (info):** main's icon test skips `book.*` ids; the nine new components have no painted
   icon.

---
<!-- L-stoch -->
- **ST1 (coordinator, merge order): merge after L-ch3syn.** `examples/book_ch03_temporal_summation_ref` and `book_ch03_rs_three_synapses_ref` use `book.lif_cond`, `book.alpha_direct`, `book.alpha_cond` and `book.izh2007_cond` (now in main). This lane copy predates that merge; everything was verified on dn1 in a tree = current main + the L-stoch files.
- **ST2 (L-cable / engine, NEEDS W1): thread-count independence.** All five components are ctx modules (`rand_*`). Verified with the Julia engine at `--threads=1` (one chunk, exact). Until W1 lands, runs with P > 1 give chunk-local streams; the `expected` bands of the random examples are ±4 SD wide, so they should still pass, but the bit-exact numbers below hold only for P = 1 (and for any P after W1).
- **ST3 (L-harness, book_checks schema): metrics the schema lacks.** No `isi_min`, KS, chi-square, folded PSTH or per-neuron-averaged probe metrics. The acceptance numbers for these were computed by a scratch verifier (not committed) on the same runs: KS of ISI - dead time against the exponential (grid points), chi-square of release counts against the binomial, PSTH vs r(t). Suggested additions: `isi_min`, `isi_ks_exp {shift_ms, rate}`, `psth {bin_ms, period_ms, expect_fn}` and a `probe_mean` over neurons.
- **ST4 (L-plasticity, D2): synapse-state probes.** `quantal_syn.k_last` (quanta of the last spike) cannot be probed until projection probes exist; the examples count quanta with `bionet.perfect_if` charge counters instead (one quantum = 0.0820 mV at c_m 250 pF, K 10 pA, tau_syn 2 ms, dt 0.1 ms).
- **ST5 (coordinator, deviation): `quantal_syn` has a current output only.** A generated synapse has one non-spike out port (julia-engine D3). A conductance twin (`quantal_cond.bn`, out `g_e`) would be a new file outside this lane's list.
- **ST6 (DSL, informational): input components cannot use `refractory`** (E0209, neurons only). `poisson_ref` implements the dead time as the condition `t - t_last > t_ref + 0.5*dt`, which skips exactly round(t_ref/dt) steps like the refractory counter would.
- **ST7 (author guidance for L-ch3plast, informational):** correlated groups: `book.poisson_corr` with equal `seed_mother` and different `seed` across populations; measured count correlation 0.211 (c 0.2, within-population) and 0.203 (across populations), rate 9.9-10.0 Hz. `quantal_syn` on a lumped projection reuses one draw when two spikes reach the same post neuron in the same step (W4); use OneToOne or low total input rate when per-event independence matters.
- **ST8 (app, informational):** the five `book.*` components use the per-kind fallback icon (UI5 exemption for book ids).

---
<!-- L-plasticity -->
- `BIONET_GPU_MIN_NEURONS` (auto threshold, default 54000, from the dn1 P100 sweep below);
- `BIONET_GPU_ENV` (path of the gpu environment, default `engine-julia/gpu`).

With the gpu environment installed, Ready arrives about 5.2 s after connect (CUDA loads after LISTENING, measured 5.1 s), and the first GPU Build compiles kernels in about 10.3 s (N1 x300, 54 000 neurons; 0.3 s for a second Build), well inside the 60 s Build timeout. `engine_version` gains `+gpu-<device>` (for example `+gpu-P100-PCIE-16GB`, `+gpu-RTX4090`) when a functional GPU is available. The backend used per Build is logged on stderr (`backend: gpu ...` / `backend: cpu (reason)`). The protocol is unchanged. Observed side effect (not in the plan): after CUDA.jl loads, the first CPU-path Build and first Step in that process are slower (latency-gpu on dn1: Build(G2) 2.2 s, first Step->Frame 2.0 s, versus 0.08 s and 0.06 s with `BIONET_BACKEND=cpu`), most likely method invalidation and recompilation caused by loading CUDA.jl. Hosts that care should set a longer first-Build timeout or use `BIONET_BACKEND=cpu` for small networks.
G2. **To refengine / app:** GPU results are bit-identical to the CPU engine and `bionet-ref`: same `state_hash`, `spikes_hash` and Frames, verified on the P100 for G1, P2, N1, N3, N4, A1-A5, S1-S3, K1 (G2ns), the planner references G2ns/MIX/DENSE, seek and live params, non-finite rollback, server Frames, and every benchmark case up to the 10^9-synapse network (all `hash_equal=true`). Only networks made of `bionet.lif`, `bionet.poisson` and `bionet.exp_cond` run on the GPU. `bionet.exp_cond_stdp` and generated components force the CPU for the whole network. Delivery relies on uniform weights within an `exp_cond` projection (count table); per-synapse weights would need the pull-based path (plan 17.1).
G3. **Deviation:** a GPU step allocates at most `384 x (pops + 2 x projs) + 512` bytes of host memory (CUDA.jl launch internals; measured 4224 B/step on N1, bound 6272). The CPU path is still allocation-free (test `cpu unchanged with gpu loaded`: 0 B).
G4. **Deviation (small):** `isfinite(vn)` in `lif_kernel!` compiled to a plain `sub.f64` (x - x), which tripped the plan's PTX audit regex. Replaced by an exponent-bit test (`isfinite_bits`), which is the same predicate with no float op. The PTX tests are unchanged and pass.
G5. **Note:** the engine `Manifest.toml` was regenerated (new `project_hash`); it still lists only `BioNetEngine` and `Sockets` (no weakdeps table was written by Julia 1.13.3). `tools/latency.jl` reports Hello->Ready 0.12 s (target 0.1) and exits 1 on dn1, with or without this lane (identical on unmodified main; dn1 load), so `latency` in CPU mode is not a regression signal here.
G6. **Benchmarks (dn1 Tesla P100 vs CPU 8 threads, dt 0.1, all hash_equal=true):**

| case | neurons | synapses | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|---|
| GB1 lif N=1e5 | 1e5 | 0 | 29 163 | 50 064 | 1.72 |
| GB1 lif N=1e6 | 1e6 | 0 | 131 577 | 325 757 | 2.48 |
| GB1 lif N=1e7 | 1e7 | 0 | 1 099 599 | 9 220 519 | 8.39 |
| GB2 N=1e5 K=100 | 2e5 | 1e7 | 63 397 | 161 783 | 2.55 |
| GB2 N=1e5 K=1000 | 2e5 | 1e8 | 93 439 | 237 936 | 2.55 |
| GB2 N=1e6 K=100 | 2e6 | 1e8 | 372 893 | 1 800 783 | 4.83 |
| GB2 N=1e6 K=1000 | 2e6 | 1e9 | 552 914 | 2 842 182 | 5.14 |
| GB2hi N=1e5 K=100 rate 0.1 | 2e5 | 1e7 | 91 833 | 341 907 | 3.72 |

GB1 ns/neuron-step (gpu / cpu): 0.292 / 0.501 (1e5), 0.132 / 0.326 (1e6), 0.110 / 0.922 (1e7). GB2 ns/syn-event (gpu / cpu): 2.87 / 8.77 (1e5, K=100), 0.588 / 1.64 (1e5, K=1000), 1.70 / 11.7 (1e6, K=100), 0.350 / 2.21 (1e6, K=1000); GB2hi 0.450 / 2.61. Build of the 10^9-synapse network took 154 s. GPU first step is 1.3 s for the first case of a process (kernel compile) and under 1 ms afterwards.

Sweep (N1 x scale, GPU vs CPU-8T):

| scale | neurons | gpu ns/step | cpu ns/step | speedup |
|---|---|---|---|---|
| 10 | 1 800 | 67 648 | 16 462 | 0.24 |
| 30 | 5 400 | 68 137 | 40 325 | 0.59 |
| 100 | 18 000 | 69 228 | 55 587 | 0.80 |
| 300 | 54 000 | 82 054 | 95 437 | 1.16 |
| 1000 | 180 000 | 125 932 | 289 194 | 2.30 |
| 3000 | 540 000 | 252 027 | 943 132 | 3.74 |

`suggested_gpu_min_neurons=54000`, now `GPU_MIN_NEURONS_DEFAULT`. The GPU floor is about 68 us per step (launch bound, 6 pops/projs x 2 launches plus the bitmap copy). Full results: `engine-julia/bench/results-gpu-2026-11-13-p100.txt`. The 4090 sweep (plan section 14) is for the coordinator and may replace the threshold.

---
<!-- ui-polish lane -->
UI1 (lesson): UiTask::describe() texts contain the symbols ▶ and ⏸ ("Press ▶ Run", "Press ⏸ Pause"). They render through egui's emoji faces (enabled by lane ui), but the rest of the UI uses painted icons. Consider plain words ("Press Run") in a later lesson-crate change.
UI2 (content/lessons): lesson prose may name colours: groups are coloured by role (inputs orange, then yellow; excitatory sky blue, then bluish green; inhibitory — every outgoing link inhibitory — reddish purple, then vermillion). Lesson 0's "orange drive / blue cells" matches.

---
<!-- L-instruments -->
- **LI1 (doc lane, coordinator): document-level instrument kinds.** `bionet-doc` D15 still knows only `spike_raster` and `state_probe`; this lane did not edit `bionet-doc` (not in its ownership). App instruments are session state (`BioNetApp.instruments`), not saved in `.bionet.json`. To persist them, add the D-F11 kinds (plus `gating`) to the doc instrument enum; `instruments::spec::Instrument` already (de)serialises that JSON, so the doc can store it as is.
- **LI2 (L-plasticity, app): live projection-weight probes.** Weight views (`trace` with `proj` + state `w`, `histogram` with `source: trace_last`) work on run and lesson data (`InstrumentData` traces keyed `(proj, "w")`). The live app neither sends D2 projection probes nor ingests `"<proj>.w"` frame keys (`SimHistory::ingest_frame` maps keys to populations only). Once an engine answers D2 probes, the app needs: send `Probe{pop: proj, state: "w", ...}` after Build, and keep those frames (a tap next to `history.ingest_frame` in `app.rs`).
- **LI3 (L-lessonfmt): optional fields this lane reads beyond D-F11.** All additive and optional: `phase.{x_range, y_range, seeds, hybrid}`, `sweep_curve.{pop, name, values, range, measure, duration_ms, window_from_ms}` (a self-contained sweep for the f-I panel), `bifurcation.{param, range, y}` (IR scan instead of simulated sweep), and a new kind `gating {pop, x?, x_range?, tau?}` (item 4.7). The app tolerates unknown fields; lessonfmt's `deny_unknown_fields` would reject these in lesson files until they are added there (or lessons simply do not use them).
- **LI4 (L-cable / L-ch56): compartment positions.** Space-time and profile plots use the neuron (compartment) index as x. For mm on the axis the instrument needs the geometry: either a helper in the cable interface (`compartment_x_mm(params) -> Vec<f64>`) or a `positions` field on the instrument.
- **LI5 (L-tutorial-ui): embedding API.** `InstrumentPanel::new(spec)` + `panel.show(ui, rect, &Env, data_rev)` draws one instrument with caller data; `Env { data: &InstrumentData, models: &BTreeMap<pop, PopModel>, sweep: Option<&SweepData>, refs: &RefStore, pop_colors }`. Convert lesson `SimResults` into `InstrumentData` (`add_pop`, `add_trace`) and lesson sweep results into `SweepData { param, points: Vec<(x, InstrumentData)> }`. With feature `julia`, `InstrumentData::from_run_result` and `sweep::sweep_data_from_result` convert host results. Overlay CSVs: `RefStore::load(path)` before computing (paths repository-relative).
- **LI6 (app/learn, informational): bottom panel.** The bottom panel now has a 26 px tab strip (`Scope` + instruments) above the unchanged Scope; `plots_ui` is called from `instruments::bottom_panel_ui`. Space-time and profile instruments pin all neurons of their group (at most 4096) through `ProbeSet::pinned` while open and no lesson runs; they only remove the pins they added.
- **LI7 (L-harness, informational):** `Plane::fixed_points`/`scan_fixed_points` drop roots outside the seed box; the instruments use their own Newton grid (`instruments::phase::find_fixed_points`) that keeps them (needed when a start box is degenerate, e.g. Izhikevich at rest finds the saddle at v_thresh). Nullcline vertices are refined by Newton projection so they are exact to ~1e-12; consider moving both into `bionet-analysis`.

---
<!-- L-ch56 -->
CH56-1 (content lane / coordinator, `crates/bionet-content`): `components_directory_is_library_plus_content` requires every extra component to use a `book.*` id, but `components/cable_passive.bn` and `components/cable_hh.bn` must keep the engine-intercepted ids `bionet.cable_passive` / `bionet.cable_hh` (NEEDS C1). Add `"cable_passive", "cable_hh"` to `LIBRARY_STEMS` (src/library.rs) or exempt `bionet.cable*` ids. This is the only failing bionet-content test with this lane's files (16/17 pass, including `examples_validate` and `examples_are_canonical_json` for all 17 new examples).
CH56-2 (app, UI5): `icons::tests::every_library_component_has_icon` fails for the two new components; they need painted icons in `crates/bionet-app/src/icons.rs` (suggest a cable/cylinder glyph, the HH one with a spike).
CH56-3 (coordinator, correction of C1): `bionet-doc` rejects population parameters that a component does not declare (`validate.rs::check_param_overrides`), so "segment and injection params need not be declared" does not hold for documents. The two `.bn` files therefore declare all 585 engine parameters (21 globals, `seg1..32_*` x 17, `inj1..4_*` x 5) with the engine's defaults and ranges; structural ones without `live`. They are generated (generator described in l-ch56.md Appendix A); regenerate rather than hand-edit if `engine-julia/src/cable.jl` changes its parameter table. App: the palette/inspector will list 585 parameters; consider hiding `segK_*` for K > nseg and `injJ_*` with `injJ_comp = -1`.
CH56-4 (coordinator, informational): `bionet.cable_passive` declares `active` with range [0 .. 1] (doc string: fixed at 0) because the DSL rejects an empty range [0 .. 0] (E BadRange). The engine still intersects it to [0, 0] at LoadComponent, so active = 1 is refused there.
CH56-5 (L-harness, bug): `bionet-book-check` `lessons.rs::to_results` never sets `SimResults.dt_ms` (nor `seed`, `applied`), so every lesson step that uses the L-lessonfmt `dt_ms` field fails with "dt_ms not recorded in results" although the run itself used the right step. Fix: stamp the results (`plan.stamp(&mut r)` per l-lessonfmt §4.3, or at least `r.dt_ms = Some(net.dt_ms)`). With that one line (scratch patch on dn1 only) `lessons/14_book_ch5_cable` passes all conditions; without it its 4 dt-override steps (heat-equation stability, AP speed at the book's dt 0.02 ms) report that error.
CH56-6 (L-harness, reference data): `book/reference/out/fig5_14.csv`, `fig6_19.csv` and `fig6_15_{dirichlet,sealed}.csv` use an alpha input 1.839 times smaller than L-cable C3's book-equivalent 551.8 pA peak (3000 pA x 0.5/e for `30*alphaFun(t, 0.5)` in 1e-10 A); e.g. Fig 5.14 centre peak 4.86 mV vs 8.93 mV here. The book's figure axes (Fig 5.14a 0-10 mV with the 0 mm curve near the top, Fig 5.14b 0-7 mV with the 2.5 ms curve at about 6) support 551.8 pA. Until the two lanes agree, `book_ch05_alpha_input` and `book_ch06_branched_passive` carry no overlay and no `reference_trace` check against these CSVs; their checks use this lane's independent oracle (ref56.py).
CH56-7 (L-harness, informational): Fig 5.16 numbers asserted here are for the engine default `scheme = 0` (staggered gates): t(1 mm) = 2.347 ms, speed 0.4726 mm/ms between 0.5 and 1.5 mm, peaks 37.9 / 42.1 mV (= L-cable C4); `scheme = 1` (bug-fixed book listing order) gives 2.418 ms and 0.459 mm/ms; BE 2.383 / 0.469; CN at dt 0.1 2.388 / 0.463; FE at 0.02 ms diverges, at 0.01 ms 2.327 / 0.475. L-harness's 0.505 mm/ms comes from a different gating order/measuring points; `fig5_16.csv` is still used as the overlay of `book_ch05_colliding_aps` (small time offset expected).
CH56-8 (L-harness / coordinator): this lane's oracle and generator scripts (`ref56.py` = independent sparse theta-method + book BC rows + HH, `gen56.py` = the 17 examples with oracle values, `gen_lessons56.py`, `gen_cable_bn.py`) are not in an owned path. They are kept on dn1 in `~/code/BioNet-book-ch56-run/ch56/`. Suggest committing them under `book/reference/` (L-harness) so the examples can be regenerated.
CH56-9 (L-instruments): every cable example declares `state_probe` instruments over all (or every k-th) compartment for space-time and V(x) views; lesson 14 step `speed_check` declares a lesson `space_time` instrument. Example instrument kinds are still only `state_probe` / `spike_raster` (doc D15).
CH56-10 (book errata found, informational): Fig 5.13 caption "steady state ... after 100 sec" means ms; Fig 5.18 Python line 27 sets A[20,20] = -2 eta theta (the MATLAB Fig 5.19 has 1, followed here); Fig 5.22 line 36 uses sigma1 at step n for gamma(n+1) and lines 38-39 the stale gamma (not reproduced; scheme 1 is the bug-fixed order); p. 186 "about 1 mm per 2.5 msec" is the arrival time at 1 mm including initiation, the propagation speed itself is 0.47 mm/ms; eq. 6.24 repeats g(mu, mu+1) instead of g_m; Fig 6.23 line 6 lacks the minus sign; "Figure 6.23" caption says sealed-end but shows the Dirichlet A matrix.

---
<!-- L-tutorial-core -->
TC0. **coordinator (merge, blocking for Linux/dn1):** main has the folder `Tutorial/` (capital T, holds `SimTut.html`); the plan, the schemas, the checker and every unit lane use `tutorial/`. On the case-insensitive Windows drive both names are the same folder, but `dn1-build` copies it to dn1 as `Tutorial/` and the checker (and later the app's `build.rs`) cannot find `tutorial/`. This copy renamed it to `tutorial/` (so `SimTut.html` is now `tutorial/SimTut.html`). At merge do a case-only rename in main (`git mv Tutorial tutorial_tmp && git mv tutorial_tmp tutorial`), otherwise copying this lane's files into main lands them in `Tutorial/`. Unit lanes must do the same in their copies before running the checker on dn1.
TC1. **L-lessonfmt (optional, later):** the tutorial fields bionet-lesson lacks (`tier`, `prerequisites`, step `requires`, `reader_anchor`, widgets, figure links, pins) live in a per-lesson `meta.json` sidecar (docs/plans/l-tutorial-core.md §3). If they ever move into `Lesson`/`Step`, keep the same names and shapes.
TC2. **L-lessonfmt:** plan §10.3 `expected_error {code, run?}` is not in bionet-lesson, so a step whose run is meant to blow up (t02_11 S5 big steps, t05_06 FE instability) cannot be graded: the runner reports an engine error. The harness already has `run_error`; please add an optional `Step.expected_error` (a run that stops with that code passes; the frames before the error stay usable for conditions). Also plan §10.3.4 `widget_answer` is not a metric; widget questions are graded by the UI only.
TC3. **L-harness or dsl owner:** widgets carry expressions as text, and nothing public parses text into `bionet_core::ir::Expr` (`bionet-analysis` evaluates IR only; `bionet_dsl::parser::parse_expr_str` is crate-private). The checker has a reference parser (`crates/bionet-tutorial-check/src/expr.rs`, grammar in l-tutorial-core.md §5.1). Please export one (`bionet_analysis::parse_expr` or `bionet_dsl::parse_expr`) with that grammar so L-tutorial-ui and the checker share it; the checker will switch.
TC4. **L-harness (LF1 still open):** `bionet_book_check::lessons::run_lesson` uses `network_for_step` + `check` and only finds `lessons/1N_book_*`. The tutorial checker therefore drives `bionet_book_check::session::Session` itself with `Lesson::run_plan` plans, `probe_specs`, `stamp`, sweeps and `check_with` (`crates/bionet-tutorial-check/src/run_julia.rs`; verified on `lessons/10_book_ch2`). If run_lesson is upgraded to l-lessonfmt.md §4 and takes a lesson path, the checker can call it instead.
TC5. **L-tutorial-ui:** the data contract is `tutorial/schema/**` + l-tutorial-core.md §1–§6: manifest lists all 78 lessons (a lesson without a folder = "coming in a later update"); `meta.json` per lesson (tier, prerequisites, `requires` tokens `component:|instrument:|widget:|feature:|lane:`, `reader_anchor`, widgets, figures); five widget kinds with JSON specs and the expression grammar above; `reader.md` directives in `tutorial/schema/reader.md` (block syntax `:::name key=value` ... `:::`, `{{figure|widget|try X}}`, `[[term]]`, `$$ ... $$ {eq=N.M}`); glossary/coverage/figures wrapped as `{"schema": 1, ...}`. Unmet step requirements hide the step (T-D5); the checker skips steps with unmet `component:`/`lane:` requirements.
TC6. **L-harness (reference CSVs, plan §9.1):** 17 S figures have no reference CSV yet (`csv_planned` in `tutorial/figures.json`): 1.17, 2.4, 2.5, 2.7, 2.8, 3.3, 3.5, 3.8, 3.9, 3.11, 4.3, 5.2, 5.3, 5.4, 6.8, 6.10, 7.6. Several are closed-form (2.4, 2.5, 2.7, 2.8, 3.3, 5.2–5.4) and cheap to add with the scaling header of §9.1.
TC7. **plan author / coordinator (deviations in unit 0):** t00_01 adds a prediction (`predict_firing`, before the first run, plan §1.1) and moves plan S5 (`predict_reading`) before the first run because bionet-lesson L322 needs a run after every prediction; plan S3/S4 are checkpoints (a manipulation needs a changed parameter, L323). Coverage rows "5.8.1-5.8.4" and "7.7.1-7.7.2" also carry the umbrella sections 5.8 and 7.7 (the lesson list cites them).
TC8. **unit lanes (how to run the checker):** see l-tutorial-core.md §7. Julia lessons need `BIONET_JULIA=$HOME/.juliaup/bin/julia` and a built `bionet-codegen-julia` (`BIONET_CODEGEN_JULIA=$CARGO_TARGET_DIR/debug/bionet-codegen-julia`); without them the Julia tests print SKIPPED and pass. bionet-ref cannot apply protocols to projections (LF4): put projection protocols in `engine: julia` lessons.

---
<!-- L-tutorial-ui -->
TU1. **app/learn (LF3(b), open):** the app's lesson runner still runs a step with `network_for_step` + `check` (no `run_plan`, protocols, sweeps, projection knobs, per-step `dt_ms`, `extra_conditions`/`extra_observe`, `CheckContext`). L-tutorial-ui therefore plays a *filtered copy* of each tutorial lesson: steps using those features (or with an unmet `meta.json` `requires`) are hidden with "This part arrives in a later update" and never block completion (`tutorial::avail::gate`). Builtin lessons with unsupported semantic features (`lessons/1N_book_*`) become "This lesson needs a newer BioNet (uses: …)" entries (LF3(a), done in `app.rs` via `tutorial::avail::gate_builtin`), and `engine: julia` lessons never run on bionet-ref (Run is refused with the banner text; the lesson still opens for reading). Implementing `run_plan` in `lesson/run.rs` (owner: app/learn) makes every hidden step playable without tutorial changes: drop the filter in `avail::step_unsupported` per feature as it lands.
TU2. **unit lanes u3, u47 (data, reported by the app):** 30 widget files do not parse with the published widget types (`tutorial/schema/widgets/*`, l-tutorial-core §5): sliders with `id` instead of `name` (w_alpha, w_heaviside, w_nrec, w_stp, w_delta, w_mg_block, w_binomial, w_efficacy, w_nernst, w_units, w_rates, w_limit), widgets without `schema` (w_graph, w_stability_1d, w_protocol, w_timescales, w_leapfrog, w_field, w_matrix2, w_trace_det), diagram `hotspots` given as plain strings (w_diffusion, w_circuit, w_gate, w_flow), hotspot without `svg_id` (w_synapse_steps), stepper predictions without `prompt`/`at_step` (w_trace, w_interp), `w_paired_pulse` without `kind`, `w_code` with a null string, `w_trap` region without `x`. The app shows "Widget … could not be read" in place; `bionet-tutorial-check::widget_specs_valid` should catch the same files. Several stepper widgets (w_trace, w_interp, w_stability_1d, w_leapfrog) also use data keys other than l-tutorial-core §5.3.
TU3. **L-tutorial-core (format questions):** (a) `:::book pages=120-125,143` (comma lists, t04_02, t07_06) is not in `schema/reader.md`; the app accepts lists (display "pp. 120–125, 143"), the checker's `parse_pages` rejects them: allow or ask the lanes to split. (b) stepper algorithm `matrix2` (t07_06 `w_matrix2`) is not one of the 14 ids; the app shows "This widget arrives in a later update". (c) `outer_product_memory` accepts an optional `"mode": "pairs"` (hetero-associative pairs as in the t01_07 script); add it to the stepper schema if wanted. (d) There is no reader directive for tables, so `TutorialOut::TableOpened` (game §15.2) is never emitted; a `{{table 2.2}}` directive (card with the table's original summary) would close that.
TU4. **L-game-app (hooks ready):** `tutorial::TutorialState` is `app.tutorial`; drain `app.take_tutorial_out()` (`TutorialOut`, game §15.2) and `app.take_lesson_signals()` (`LessonSignal`: LessonStarted, StepEntered, PredictionLocked, PredictionGraded, HintShown, AnswerShown, ExperimentFinished, StepDone, LessonCompleted{stats: LessonStats}, QuizAnswered, LessonLeft) once per frame after `frame()`'s panels. The signals come from `tutorial::events::LessonWatcher`, which diffs `app.lesson` each frame (no edits in `lesson/run.rs` were needed; the game may still add the direct hooks of game §14.4 and keep the enum). Set `app.tutorial.decor = Some(CourseDecor{..})` (game §15.1; `RowDecor` has an extra optional `boss_id` for `OpenGameLevel`). Open API: `tutorial::{open_lesson, open_reference, open_figure, lesson_availability, glossary_terms, figures, manifest, next_lesson}`; headless `debug_open_tutorial`, `debug_open_lesson` (feature mock). The top-bar `Tutorial` button is the last item of the menu bar (`filemenu.rs`), so `Play` goes directly after it. Both queues are capped at 256 entries until drained.
TU5. **coordinator (scoped edits outside the grant):** `filemenu.rs` (one `MenuAction::ToggleTutorial` variant, its apply arm and the `tutorial::topbar_button` call inside the menu bar) and `onboarding.rs` (`EmptyEvent::StartCourse` + a "Start the course" button; "Start lesson 1" unchanged). `lesson/playthrough.rs`: `every_embedded_lesson_has_a_playthrough` now asserts only the non-book lessons load (book lessons with unsupported features are gated off, LF3(a)). Otherwise `lesson/**` and `storage.rs` are untouched.
TU6. **L-harness (CSV scaling header, tutorial §9.1):** figure mode reads optional `#` lines before the header: `# t_scale_to_bionet = 20` (or `t_scale`), `# y_scale`, `# y_offset`, `# t_unit`, `# y_unit` (`=` or `:`); a first column named `t_s` means seconds (× 1000). No reference CSV has the header yet; please use exactly these keys when adding it.
TU7. **storage / game G-D6 (informational):** tutorial-only progress (last step, seconds, predictions, quiz score, hard steps, notes, reproduced figures) is `<config>/tutorial.json` (`tutorial::progress::TutorialStore`, schema 1), not a key in learn's `progress.json` (its `Progress` struct would drop unknown keys when rewritten). Lesson completion stays in `progress.json`. A per-profile config folder moves the file with it.
TU8. **coordinator (merge):** the working copy `BioNet-tutui` contains copies of the unit lanes' `tutorial/u0{1,2,3,4,7}_*/**` for testing only; merge only this lane's paths (`crates/bionet-app/src/tutorial/**`, `icons.rs`, `build.rs`, the registration lines in `app.rs`/`lib.rs`/`sidedock.rs`, TU5's lines, `docs/plans/l-tutorial-ui.md`, this section). `build.rs` embeds only `tutorial.json`, `glossary.json`, `coverage.json`, `figures.json` and `u*/unit.json`, `u*/<lesson>/{lesson.json, meta.json, reader.md, widgets/*.json, assets/*.svg}` — never the PDF, `SimTut.html` or `schema/**` (test `tutorial::data::tests::never_embeds_pdf_or_html`).
TU9. **dsl owner (informational):** the app's TeX layout (`tutorial::math`) renders every `ode_latex`/`event_latex` output of every component in `components/` without falling back to text (test `tutorial::math::tests` catalog test). New LaTeX constructs in `bionet-dsl::render` must stay inside the subset listed in docs/plans/l-tutorial-ui.md U10 or extend `math.rs`.
TU10. **deviation (sim_mini):** `sim_mini` widgets show a "Try this" card that opens `examples/<slug>` in the lab (after leaving the lesson) instead of a second embedded engine; ungraded as specified.

---
<!-- L-game-content -->
GC1. **L-game-app (step 1, bionet-game-data):** the checker's own serde types are in `crates/bionet-game-check/src/data.rs` (deny_unknown_fields, field names of game.md §13) and the JSON Schemas in `game/schema/*.schema.json`; please copy them into `bionet-game-data` so the checker can switch to your crate. Additions to §13 found while authoring: `World.unit` optional (absent for `summit.json` and fixtures), `World.badge_title`, `Node.prerequisites`; bonus kinds are a tagged enum `{kind, id, medal, text, …}` with one extra kind `first_try_all` (Finale); `Badge.level` (the "Try the level" target of discovery cards); `CoverageItem.steps` (`<boss id>#<step prefix>`) and `note`; `MiniGame` is tagged by `kind` and the `spot_the_slip` question carries its own `prompt`. Lab lesson ids are `bionet.game.lab_<name>` in `game/labs/lab_<name>/`; generated badges are `world:w1…w7` and `boss:b1…b7`, `boss:finale`.
GC2. **L-game-app (review rule, ambiguity in game.md):** §10.1 reads "due = today + INTERVALS[box]; box = min(box+1, 4)", which moves box 0 to due D+2, but §10.2 (entry "box 1, due +3") and the §16.3 table ("box 1 with due D+4") need `box = min(box+1, 4)` first and then `due = today + INTERVALS[new box]`. The reference model `crates/bionet-game-check/src/score.rs` uses the second reading and reproduces every number of §16.3 exactly (P1 1130 XP, P2 340, P3 1050, decks 0/18, 39/0, 3/18, P2 next day 5 items → box 1 due D+4, +25 XP, Grew(2), replay keeps 3 stars and XP). Expected values: `crates/bionet-game-check/fixtures/personas.json` (copy it into `game/testdata/`).
GC3. **L-game-app (boss/lab step requires):** bosses and labs carry tier, step `requires` and pins in `game/{bosses,labs}/<id>/meta.json`, the same format as tutorial `meta.json` (l-tutorial-core §3); the app must read it to hide unmet steps (T-D5). All 8 bosses use only components in `components/` today, so no step is hidden now; `instrument:*` requirements are display-only.
GC4. **L-lessonfmt (metrics):** no metric for spike width, a downward crossing or the time of a maximum, and no fixed-point classification. The Finale's case 2 (game.md §7 "half-width grows") therefore checks "mean voltage higher and more spikes" instead, case 3 times the arrival by an upward crossing of 0.2 mV, and B7's proof shows an unstable spiral by starting next to the rest point and spiralling out. Please consider XMetrics `crossing_time_down`, `t_of_max`, `width_at {level}` and `fixed_point_kind`.
GC5. **Unit lanes u12, u3, u47 (hotspot diagrams):** the three `hotspot_hunt` mini-games expect diagram widgets with these `svg_id` hotspots: `tutorial/u01_brain_as_computer/t01_05_columns_maps/widgets/w_cortex_layers.json` (`layer_3`, `layer_5`, `layer_6`, `column`, `minicolumn`), `tutorial/u03_idealized_synapses/t03_02_synaptic_biology/widgets/w_synapse_steps.json` (`vesicle`, `cleft`, `receptor`, `terminal`), `tutorial/u04_conductance_models/t04_04_hh_circuit/widgets/w_hh_circuit.json` (`c_m`, `g_na`, `g_k`, `g_l`, `e_na`). Until they exist `minigames_valid` warns (fails under `GAME_CHECK_STRICT=1`). Tell me if you name them differently and I will follow.
GC6. **Plan author / unit lanes (numbers measured on the engines, deviations from game.md §7):** B2 M2: at dt = 1 ms the RS spikes are 203/350/499/649 ms (exactly Table 2.2's top row) and differ from the fine-step 200.05…643.55 ms by up to 5.45 ms (the book says "less than 5 ms"); "within 1.5 ms" holds only against the book's dt-1 row, so the boss checks both (±1.5 ms vs the dt-1 row, ±6 ms vs fine). B4 (book.hh_book): rheobase 230 pA (220 → no spike, first spike at 7.24 ms); 6.3 µA/cm² gives 6 spikes in the first 100 ms, which is the book's "60 Hz", but the steady ISI is 19.06 ms (≈52 Hz), so M2 checks "6 spikes in [0, 100) and still firing" instead of 60 ± 5 Hz; the type II jump lies between 620 and 625 pA (625 → 40 Hz, 630 → 50 Hz after 50 ms). B7 (book.fhn, start (1, 0)): the big cycle survives up to I = −0.34 (bistable just past the Hopf point −0.3465), so the 0.01-grid edge is −0.34 (period 13.09) and −0.33 rests; period at −0.4 = 11.228; a ramp of −0.002/ms passes the Hopf point at t = 178 but the first upstroke comes at 290.3. B5: CN at dt 0.2 ms keeps 0.440 mm/ms, BE drops to 0.424, FE fails with `nonfinite_state` at step 3. B1 (bionet-ref, 200 E/50 I/200 drive): inhibitory weight 5 nS gives 8.1–9.5 Hz over seeds 1..20, 4 nS overshoots once the drive is raised 25 %; without inhibition 295 Hz. The E/I network is bursty: a whole-group count in 10 ms windows ranges 0–93 spikes, so M3 uses 50 ms windows.
GC7. **L-game-content (open, next rounds):** B3 The Learning Synapse is not authored (needs a calibrated Song et al. network with `proj_probes w` over tens of seconds; per-step frames make long probed runs heavy, so it waits for t03_12–t03_14 and L-ch3plast); stub labs S2 Circuit Detective, S3 Shrink the Cable and S4 Myelin Wrap wait for their explorer widgets (W-efficacy, W-cable-units, myelin factor) from the unit lanes / L-tutorial-ui. World nodes for unauthored tutorial levels have no `stars`/`bonus`/`time_trial` yet (G2 per world; time-trial thresholds come from L-game-qa).
GC8. **Coordinator (informational):** `crates/bionet-game-check` depends on `bionet-tutorial-check` as a library (runners, Meta type, writing lint) instead of copying them. Suite on dn1: 23 tests, about 17 s for the R0 bosses (seeds in parallel) and 55 s for the Julia bosses; Julia tests skip with a message when `BIONET_JULIA`/codegen are missing. `game-measure` (bin in the same crate) prints min..max per condition over seeds for pinning.

---
<!-- L-game-app -->
GA1. **L-game-content (schema sync; types are in `crates/bionet-game-data/src/data.rs`, all `deny_unknown_fields`, `"schema": 1`).** Decisions your schemas must match: world `unit` and `pages` are optional (the summit has neither); the summit is either `worlds/summit.json` (id `summit`) or `campaign.json` `summit` (then synthesized); node fields `id, kind, attach_to?, stars?{scientist_ratio?, hint_allowance?, master_extra[]}, bonus[], time_trial[]{step, gold_s, silver_s, bronze_s, reference_s?}, prerequisites[]` (labs/mini-games only); a bonus is one flat object `{id, kind, step?, n?, condition?, tol_factor?, medal, text}` (`rule()` checks the fields of its kind); badges have optional `riddle, page, world, lesson` (lesson = "Try the level"); `review/distractors.json` = `{"schema":1,"items":[{"lesson","step","values":[a,b,c]}]}`; `spot_the_slip.question` = `{kind: choice, prompt?, options, correct}` or `{kind: numeric, prompt?, answer, tol, unit}`, `quote_words` default 0; estimate `range` = `[lo, hi]` with 0 < lo. Generated badges: `world:<id>` for every world with a boss except the summit (title `badge_title` or "{title} Cleared"), `boss:<short>` with short = the part of `bionet.game.boss.<short>_...` before the first `_` (b1..b7, finale), else the world id. `bionet_game_data::GameData::load_dir`, `validate`, `DETECTOR_IDS`, `EVENT_TRIGGERS`, and `sim::{Learner, play}` (the simulated reference learner, for `boss_reference_earns_three_stars`) are public for bionet-game-check. Fixture files: `crates/bionet-game-data/testdata/` (not under `src/game/testdata/` as the plan said, so both crates can include them).
GA2. **coordinator (plan ambiguity, resolved):** §10.1 says "Right: due = today + INTERVALS[box], box = box+1" but §16.3 expects a box-0 card answered right at D+1 to be due at D+4. Implemented: box = min(box+1, 4) first, then due = today + INTERVALS[new box] (wrong: box 0, due +1); quiz cards entering in box 1 are due +3 as §10.2 says.
GA3. **coordinator (lesson/playthrough.rs, one-line edit outside the grant, please acknowledge):** game bosses and labs are appended to `app.lessons` (dir `game/<bosses|labs>/<id>`, before `tutorial.n_builtin`, gated by `tutorial::avail::gate` with their meta.json, GC3); `every_embedded_lesson_has_a_playthrough` now also skips `game/` entries (they are played by bionet-game-check).
GA4. **L-tutorial-ui (requests, not blocking):** (a) hotspot hunts need a way to draw a tutorial `diagram` widget spec with clickable hotspots returning the hotspot id (`tutorial::widgets::diagram_hotspots(ui, spec) -> Option<String>` or similar); until then the mini-game shows the hotspot ids as buttons. (b) `LessonSignal::ExperimentFinished` has no measured values; the game reads them from the step report in the same frame (fine while signals are drained every frame); an optional `measured: Vec<Option<f64>>` would remove that coupling. (c) The watcher reports a quick-check answer only when the feedback index changes, so only the first click per question arrives; that is all the game needs (first click decides).
GA5. **informational (hooks):** no game hooks in `lesson/run.rs` besides `fast_forward_lesson` (daily experiment); the game uses the tutorial's watcher signals (TU4). Signature changes in granted files: `celebration_ui(.., game: Option<CelebrateGame>)` (title, back label, game section), `settings_window(.., game_features: Option<&mut bool>)`, `empty_canvas_ui(.., play_the_book: bool)`, `LessonUiCtx.game`, `HudCtx.game`, `Paths.profile` + `Paths::with_profile` (learn's progress.json and the tutorial's tutorial.json live in `<config>/profiles/<id>/`). Also one line each in `lib.rs` and `Cargo.toml` of bionet-app (path dep on bionet-game-data).
GA6. **informational (not built yet in G1):** Time Trial replay mode (the card hides the button; data, medals and XP are implemented), Figure Album lists only figures the learner viewed/reproduced (the full 114-card grid from `tutorial::figures` is a follow-up), imported student files live in memory for the session (not yet persisted under `<config>/imports/`), real-world scenes (`game_map_fresh` on W2, `game_coming_soon` on W5) run on the fixture world until `game/**` content is embedded. Detector `limit_cycle` requires only x1 (the app records one state per probed neuron).

---
<!-- L-runplan -->
RP1. **TU1 / LF3(b) done (informational):** the app's lesson runner builds every run from `Lesson::run_plan` (network, `probe_specs` incl. projection probes, per-step `dt_ms`, Step chunks cut at protocol stamps with `SetParam` written at stamp k), runs in-lesson sweeps point by point over the app's engine (progress, Stop, restore of the swept value), stamps results (`RunPlan::stamp`) and grades with `check_with` + a `CheckContext` read from the repository. `tutorial::avail::APP_FEATURES = Feature::ALL`; `step_unsupported` hides nothing for runner reasons now (only unmet `meta.json` `requires`, T-D5). Learner projection knobs (`proj_visible`/`proj_changeable`, `LessonEvent::SetProjControl`), `expect_proj` marks and `proj_solution` in "Show me the answer" are in the Lesson tab. Plan: docs/plans/l-runplan.md.
RP2. **L-instruments:** the `sweep_curve` instrument computes its own y (`measure` = rate/count of a population) from `SweepData`; a lesson sweep whose `y` is a trace metric (t05_06 `trace_max` vs `dt_ms`) is drawn correctly only in the Lesson tab's curve plot. Please add an optional precomputed series to `SweepData` (e.g. `y: Option<Vec<Option<f64>>>` + label) that `sweep_fig` plots when present; the runner would fill it from `StepReport.sweep`.
RP3. **L-game-app (`game/seam.rs` ExperimentFinished.measured):** report conditions are `integrity, expect, body, extra_conditions` (lessonfmt order) and sweep steps end with their curve conditions; `seam` takes the last `body_conditions(s)` entries, which for steps with `extra_conditions` are the wrong ones. Use `crate::lesson::run::n_live_of(step)` entries ending at the report's end (the same slice the Lesson tab marks use), or the body slice `[len - n_live .. len - n_live + body]`.
RP4. **installer / packaging:** `reference` and `reference_curve` conditions read `book/reference/out/*.csv` at run time under `instruments::overlay::locate_repo_root()` (`BIONET_ROOT`, the exe folder or cwd and parents). The installer must ship that folder (or the app must embed it, build.rs); otherwise those conditions fail with "reference data not loaded" and the Lesson tab says "the book's data file was not found".
RP5. **L-tutorial-ui (`tutorial/events.rs`, minor):** `LessonWatcher` treats a prediction with an empty `observe` as graded when it is locked; predictions that observe only through `extra_observe` or a `sweep` are now run before they count as done (`lesson::run::prediction_observes`), so their `PredictionGraded` arrives early. Use `prediction_observes(step)` instead of `observe.is_empty()`.
RP6. **coordinator (scoped edits outside lesson/**, informational):** `app.rs` gets four lines (run_transport intercept, the `SetProjControl` arm, the id-mapping hooks in `flush` and `pump_engine`); `refclient.rs` keys probes by (pop, state) so one population can be probed in two states; `tutorial/shots.rs` scene `tut_coming_soon` falls back to a coming-soon lesson (no step is hidden for runner reasons any more). Live lesson-control SetParams go only into a network the running lesson built (`built_hash`), not into the previous lesson's network that may still be loaded (game P1-P3 hit this). During a lesson the engine sees the lesson's own population/projection ids (`lesson::plan::IdMap`): BNSS-1 random streams are keyed by id, so the app's stochastic runs now equal the checkers' (before, t01_03 `crowd_reads_fast` failed in the app at 30 Hz). Lesson runs no longer use free `Run`; transport Pause/Run pause and resume the experiment, Step/Seek/Build stop it.

---
<!-- L-ch3plast -->
- **CP1 (coordinator, doc lane, L-lessonfmt; MERGE BLOCKER): documents and lessons cannot use `Kind::Plasticity` yet.** `crates/bionet-doc/src/validate.rs` (`check_projection`: `if syn.kind != Kind::Synapse`) rejects every generated plasticity rule with `WrongComponentKind`, and `crates/bionet-lesson/src/validate.rs` rejects it with L407. L-plasticity enabled the engine (CONTRACT A4) but not these two checks. Fix (verified in a scratch tree, all lane checks pass with it): `if !matches!(syn.kind, Kind::Synapse | Kind::Plasticity)` in bionet-doc and `if !matches!(c.kind, Kind::Synapse | Kind::Plasticity)` in bionet-lesson (L407 message: "projections need a Synapse or Plasticity component"). `synapse_ports` already accepts plasticity components with one non-spike out port (observer rules with zero out ports would still be refused; none is used here). Until this lands, main's `bionet-content` (`examples_validate`, `examples_are_canonical`) and the lesson validation fail on `book_ch03_stdp_window`, `book_ch03_stdp_single`, `book_ch03_song_balanced`, `book_ch03_anti_hebbian`, `book_ch03_tetanus_ltp_ltd` and `lessons/16_book_ch3_plasticity`. Merge the two-line change before or together with this lane.
- **CP2 (L-harness): metrics the v0 schema lacks.** (a) `weight_frac_in {proj, neurons, ranges}` (fraction of synapses whose final weight lies in the ranges; bimodality of Song et al.) — graded in the lesson with the L-lessonfmt `frac_in` instead; (b) `trace_steps_aligned {probe, up_at: pop, down_at: pop}` — expressed today as one `difference` of `probe_at` per spike; (c) Float64 probe values (as L-ch3syn NEEDS 3): the direct-vs-trace equality (7e-16 on engine state) can only be checked to 1e-5 on Float32 frames.
- **CP3 (L-harness, book/reference):** reference CSVs `fig3_8.csv` (Delta w(Delta t) of eq. 3.27, Delta t = -100..100 ms) and `fig3_9.csv` would let L-instruments overlay the window; the examples carry the same values as sweep `expect` lists.
- **CP4 (L-plasticity, docs):** the L-plasticity NEEDS items P1-P6 referred to by the coordinator are not in this NEEDS.md (the "<!-- L-plasticity -->" block contains GPU text, apparently a merge slip); this lane used l-plasticity.md §6 and §8 instead.
- **CP5 (L-plasticity, informational): timing conventions confirmed.** With delay = dt the pairing lag of a generated rule equals the difference of spike stamps exactly (41 of 41 window points within 1e-6 of eq. 3.27); same-step pairs are excluded with `tp > t - 0.5*dt`. A 1000-synapse generated rule (`book.stdp_mult_alpha`) next to two builtin `exp_cond_stdp` columns of the same size ran 400 s of simulated time in about 120 s wall (dn1, one engine thread, shared machine): Song-sized generated plasticity is practical; the builtin stays preferable for larger networks (l-plasticity §8).
- **CP6 (coordinator, spec deviations, book-gap §5 L-ch3plast acceptance):** (a) Song balanced needs w_max = 0.045 g_leak (3x Song), a_plus = 0.01 w_max, a_minus/a_plus = 1.11 and 400 s instead of 200 s (see l-ch3plast.md §9); the 10 Hz column reaches 64-71 % of weights within 10 % of a bound at 400 s depending on the seed (still rising), the 20 Hz column 85-88 %; the output-rate ratio for doubled input is 1.5-1.94 depending on the random streams (example 1.62, lesson 1.94; tutorial.md pinned < 1.6): both rates stay in 5-20 Hz (the book-gap criterion) but Song's 'insensitive to input rate' holds only partially in this model; the example checks <= 1.9, the lesson checks the weight compensation (mean weight 20 Hz / 10 Hz < 0.8) instead of the rate ratio. (b) Correlation: 100 of 1000 inputs correlated at c = 0.1 (500 at c = 0.2 overdrives the neuron to about 200 Hz). (c) LTP/LTD protocols use the rate rule, not pair STDP. (d) Eq. 3.37 is implemented as K + K*trace (multiplicative, = eq. 3.28).
- **CP7 (tutorial curriculum lane, unit 3):** t03_10-t03_14 can use these examples and components: `book.hebb_rate` (theta = 0 is eq. 3.25), `book.bcm`, `book.stdp_mult_alpha` (K in nS/ms, Fig. 3.8 defaults), `book.stdp_mult_direct`, `book.stdp_inverted`. Pairing sweep recipe: pre single_spike + teacher single_spike through a strong `book.exp_cond_gen` (100 nS, tau 0.5 ms) fires `book.lif_cond` exactly one step after the teacher; delay = dt on the plastic projection. `book.latency_volley` (tutorial.md) is not needed: groups of `bionet.regular_input` with staggered `phase0` give the latency volleys. Optional items 3.20 (short-term plasticity) and 1.10 (associative memory) have no owned file in book-gap §5 and are not done.
- **CP8 (app icons, informational):** the five `book.*` components use the per-kind fallback icon (UI5 exemption for book ids); kind Plasticity has no palette section in the app yet (`catalog.rs` lists Kind::Synapse only for projections).
- **CP9 (L-harness; blocks grading of every lesson that uses L-lessonfmt extensions): `bionet-book-check` still runs lessons the plain way.** `crates/bionet-book-check/src/lessons.rs` builds `network_for_step`, records only `record.probes`, never calls `run_plan`/`probe_specs`/`stamp`, runs no sweep points and grades with `check` instead of `check_with` — NEEDS LF1 was not implemented. Consequence for `lessons/16_book_ch3_plasticity`: every condition on a projection probe reads "no probe recorded", every step with `dt_ms` fails "dt_ms not recorded", the sweep step is "missing", and steps with `dt_ms` are even run at the network's dt. This lane graded the lesson with a scratch runner that follows LF1 exactly on top of the harness's own `Library` and `Session` (about 120 lines: per step `Lesson::learner_solution`, `run_plan(step, ov, point)` for every sweep point, Probe commands from `plan.probes`, the segment schedule, `SimResults` from `lesson.probe_specs()`, `plan.stamp`, `LessonResults.sweeps`, `check_with(CheckContext::load)`); porting it into `lessons.rs` is the fix.

---
<!-- L-plastfin -->
- **PF1 = CP9 / LF1 resolved (L-harness):** `bionet-book-check` now grades lessons by the l-lessonfmt.md §4 contract
  (`crates/bionet-book-check/src/lessons.rs`): `Lesson::learner_solution` -> `run_plan(step, ov, None)` for every run
  step and `run_plan(step, ov, Some(i))` for every sweep point (stored in `LessonResults.sweeps`), probes =
  `lesson.probe_specs()` (population and projection probes), the session cuts `Step` at every protocol stamp and sends the
  stamp's `SetParam`s, results stamped with `plan.stamp`, graded with `check_with(CheckContext::load)`. Lessons are found
  as `lessons/1N_book_*` plus every `lessons/*` with `"engine": "julia"` (symlinked dirs are followed). The JSON report's
  lesson entries gain `items` (lesson.book items), per-step `observed` and `sweep`, and the full `report`
  (`bionet_lesson::Report`, every condition with its measured value). Public helpers for other checkers:
  `lessons::{harness_plan, sim_results, play, grade_lesson, needs_plain_run}`.
- **PF2 (L-tutorial-core, informational; TC4):** `bionet_tutorial_check::run_julia` can now call
  `bionet_book_check::lessons::{harness_plan, sim_results}` instead of its own copy of the plan conversion; its doc comment
  ("book-check still uses network_for_step, NEEDS LF1") is stale. Not changed here (not this lane's files).
- **PF3 (docs, informational):** l-ch3plast.md §9 / CP9 text still describes the old harness; the lesson-16 numbers there
  were measured with the scratch LF1 runner and are what the harness now computes.
- **PF4 (tutorial unit 3):** t03_12_stdp_rule and t03_13_stdp_implementation are R0j (needs []), built on the lesson-16
  window and Fig 3.9 setups (dt 0.5 ms, plastic delay 0.5 ms = one step, teacher 0.5 ms exp_cond_gen at 100 nS). The
  `weight_steps_aligned` and `trace_rmse` metrics the plan names do not exist; replaced by `trace_at` differences and
  `difference` conditions (notes in meta.json).
- **PF5 (game):** boss B3 `game/bosses/b3_learning_synapse` (R0j, seed_count 5) uses Song's correlation column of lesson 16
  at dt 0.5 ms for 100 s per learning run (about 30 s wall time each on dn1). Missions: M1 GABA weight with learning frozen,
  M2 a_minus (LTD height), M3 tau_minus (LTD width). The plan's "3 synapse types (exc, inh, shunting)" for M1 is not used.
- **PF6 (L-instruments / lesson format / host; probe decimation):** with LF1 every lesson step records every
  `record.proj_probes` entry at every step. `lessons/16_book_ch3_plasticity` (Song step: 400 s at dt 0.1 ms with about a
  thousand probed synapses) peaks at about 85 GB RSS in `bionet-book-check` and the whole `--all` run takes 74 min on dn1.
  A per-probe decimation (`every_ms`) or per-step probe subsets in the lesson format would cut this by orders of
  magnitude; metrics like `trace_last`/`frac_in` only need the last sample.
  **Done (lane L-decim):** optional `sample_every_ms` on `record` (lesson default), on each probe and projection
  probe, and on a step; L210-L212; automatic 5e7-sample cap with a note; runners decimate (book-check `Session` also
  gates probes at the engine with `Probe{neurons: []}`, frozen proto unchanged); docs/plans/l-lessonfmt.md §8. Lesson 16
  now peaks at 1.1 GB and runs in 456 s (`--only 16_book_ch3_plasticity`); values bit-identical (24 conditions on a
  tenth-length copy). Follow-ups below (PF7-PF9).
- **PF7 (app, informational; lesson/run.rs capture):** the capture now drops decimated probe values on arrival, but
  the engine still sends the lesson's extra probes at every step (the app does not gate them like book-check does), and
  the capture keeps one `Event::Frame` per step that carries spikes. For the Song step (4e6 steps, spikes in most
  steps) that is a few hundred MB to about 1.5 GB of frames, not the old ~85 GB. Gating the extra probes in the
  `Player` (send `Probe{neurons: []}` between kept stretches, as `bionet_book_check::session` does) and folding spikes
  into a running `SimResults` instead of storing frames would remove both; `update_live` and `panel.rs` read
  `frames.last()` for the time, so a separate `last_t_ms` would be needed.
- **PF8 (L-tutorial owners, `tutorial/tutorial.json` and `tutorial/u03_idealized_synapses/core_requests.json`):** the
  t03_14 `tier_note` "weight-histogram and correlation steps wait for probe decimation" is stale: the weight split (S4)
  is graded now (step `balanced`); only the correlation step (S5, `book.poisson_corr`) and latency remain, and they wait
  for authoring, not for the format. Not edited here (not this lane's files).
- **PF9 (bionet-ref, informational):** `RefExecutor` now decimates after each 10 000-step chunk, but `RefEngine` itself
  records every probe at every step between clears; a `RefEngine::add_probe` stride would avoid the per-chunk buffer.
- **Results (dn1, Julia 1.13.3, 2026-11-14):** `bionet-book-check --all`: examples 85/85 pass, lessons 8/8 pass
  (10-17 incl. 16 with the LF1 grader); `bionet-book-check` tests 11/11, clippy clean; `bionet-tutorial-check` 23/23
  (BIONET_JULIA + BIONET_CODEGEN_JULIA set); `bionet-game-check` 23/23 (julia_bosses_pass 511 s); with
  `GAME_CHECK_STRICT=1` no B3/w3-boss warnings remain (the remaining strict items are other lanes': lab_circuit_detective,
  lab_shrink_cable, lab_myelin_wrap, two diagram widgets).

---
<!-- Polish-A -->
PA1. **coordinator (scoped edits outside `game/**`, please acknowledge):** (a) `filemenu.rs`: one `MenuAction::TeacherView` variant, its Help-menu entry `Teacher view…` and one `apply_menu` arm calling `game_open_teacher()` (P2-13). (b) `lesson/celebrate.rs`: the recap shows `RECAP_SHOWN = 3` bullets and the first sentence of `Remember:`; the other bullets and the rest of `correct_view` fold under a closed `Read more` header (`recap_parts`, unit-tested; learn's card and the game card share it; no new animation, reduce motion unchanged) (P2-12). (c) `bionet-game-data`: `copy::plural`, `CRIT_MASTER{,_ONE,_NONE}`, `STREAK_SAVED{,_ONE}` replace the `hint(s)` / `day(s)` texts (P3-25; its playthrough asserts `at most 1 hint`).
PA2. **L-tutorial-ui / Polish-B (P3-25, not done here: `tutorial/**` is yours):** `tutorial/reader/view.rs:408` still says `"{n} part(s) of this lesson arrive in a later update"`; use `crate::game::copy::plural`-style one/many texts.
PA3. **learn (lesson runner, request; P2-17 done as a game-layer workaround):** lessonfmt requires a reflection step (L007) and the runner requires text before a reflection counts as done, so a reflection cannot be made optional in data. The game layer now offers `The debrief is optional. [Skip it]` in the level strip for the open reflection of a boss or lab (`game_skip_reflection` submits `(skipped)`). A runner-level `Skip` next to `Done` (or an optional reflection flag in lessonfmt) would put the button next to the text box and serve tutorial lessons too. B1 also got a plain run step `watch_crowd` (prediction with observe, no projection features; pinned 25.72 Hz, seed 1).
PA4. **docs/plans/game.md (owner of the plan):** §3.3 table row `later` still says "painted *open* padlock"; the map now draws a dotted "suggested later" ring with the level number (G-D3: never show a block). §14.5: banners sit top-centre below the menu and transport bars (they slide 20 px and fade; never over the bars); the level card's play buttons are pinned under the card on the map; the map header has a `More` menu (Profile, Teacher view) instead of a `Teacher` button, and Help > Teacher view opens it too; teacher exports go to a folder picked in an in-app folder browser and imports are picked there (no typed path); the class table counts done/total over the same campaign lesson nodes (levels, bosses, labs) and hides the teacher's own `Me` profile (nickname `Me`, no class code, not imported); world star totals include lab stars.

---
<!-- Polish-B -->
PB1. **Polish-A (game/**, informational):** the empty canvas now has one primary entry point, `BioNetApp::start_learning()` ("Start learning" / "Continue"): it opens `GameScreen::Map` when `game.enabled()`, else the course map (`TutAction::Continue`). `onboarding::empty_canvas_ui(ctx, canvas, n_examples, started)` lost its `play_the_book` parameter and `EmptyEvent::{StartLesson1, StartCourse, PlayTheBook}` became `StartLearning`. The top-bar "Lessons" menu is now "Extra labs" (the stand-alone lessons, without the tutorial slot); the "Tutorial" button is "Course" and keeps its label in narrow windows. The game's own "Play" button and the welcome modal (already dimmed by `game::ui::modal`) are untouched. The Help menu was not edited (Polish-A's teacher entry). New `MenuAction::UsePracticeEngine` sits right after `Play` in the enum.
PB2. **Polish-A / game copy (request):** `tutorial::avail::Availability::badge()` now says "Read only" instead of "Needs Julia" (info colour), and the reader shows one friendly `READ_ONLY_CALLOUT`. `game/copy.rs` `NEEDS_JULIA_CARD` ("BioNet could not start Julia ...") is still developer-facing; suggested: "The experiments of this level need BioNet's full engine, which is not running on this computer. You can read the level in the Reference."
PB3. **L-tutorial content (practice versions, new file kind):** a lesson folder may carry `practice.json` = `{"about", "lesson": <lesson JSON>, "pins": [{step, condition, value, tol}]}`: a version of an `engine: julia` lesson for the practice engine (engine any, builtin components only, same lesson id and step ids, so meta.json and the reader anchors apply). The app embeds it (build.rs, `data::wanted`) and `avail::with_practice` plays it instead of the authored lesson only when the full engine is not running (`TutorialState::regate`); progress counts for the lesson. Pins are measured on bionet-ref by the app test `tutorial::practice::tests::practice_variants_play_on_ref`. bionet-tutorial-check ignores the file (it reads lesson.json/meta.json/reader.md/widgets only); if it should lint practice versions too (writing level, copyright, pins on bionet-ref), it needs a small addition there. First one: `t01_01_computing_element` (LIF, 400/600 pA, 5 vs 8 spikes, below threshold at 150 pA). t01_02 and t01_03 already run on the practice engine.
PB4. **packaging (P1-3 a):** `installer/bionet.iss` bundles Julia by default (`BundleJulia` unless `/DSlim=1`; `#error` without `JuliaDir`), `scripts/make-installer.ps1 -Flavor bundled|slim|both` defaults to `bundled` (`BioNet-Setup-<ver>.exe`), slim is `BioNet-Setup-<ver>-slim.exe`. The app now finds the bundled runtime itself (`hostclient::bundled_julia`: `<root>/julia/bin/julia(.exe)` when `BIONET_JULIA` is unset; before, a bundled runtime was never used unless julia was on PATH). Tutorial, game, lessons, examples and components are embedded in the exe (nothing extra to ship); `book/reference/out` and the Inter font licence (`licenses/OFL-Inter.txt`) are installed. Not verified: a first start of the bundled Julia on a clean Windows machine (engine-julia needs only the `Sockets` stdlib, so no package download is expected; the first start compiles for up to a minute, covered by the new 60 s handshake timeout).
PB5. **engine trait (informational):** `EngineClient` got two defaulted methods, `can_fall_back()` and `fall_back_now()`; `FallbackClient` switches to the practice engine when the primary has not answered within `HANDSHAKE_TIMEOUT` (60 s) or on the top-bar button "Use the practice engine now" (offered after 8 s of "Starting engine...").
PB6. **coordinator (scoped edits outside the grant, please acknowledge):** `build.rs` (one word: embed `practice.json`), `lib.rs` (one line: `polish_shots` module, feature mock), `engine.rs` (the two defaulted trait methods), `shot.rs` (the `empty` scene expects "Start learning"), `tutorial/data.rs` (`TutorialData.practice`, `wanted`). After syncing main (Polish-A's game, game-data, game-check, icons.rs, filemenu.rs Teacher view entry, tutorial.json, t03_12/t03_13) everything is green; `tutorial/shots.rs` scene `tut_coming_soon` now simulates a lesson without a playable part, because all 78 lessons are authored.

---
<!-- Gap-B (new components, engine, their lessons; gaps 3.3, 3.20, 3.29, 3.30, 3.31) -->
GB1. **Gap-A (owner of `tutorial/coverage.json`, please map):** new graded steps. (a) gap 3.3 (book pp. 77-78, "strategic
placement of synapses", planned in t03_01 `veto`): the hands-on lab is `t03_15_nmda_plasticity` steps `predict_veto` and
`veto` (plan label S5); please point the 3.1/p.77-78 row (and any figure-less "veto" target) at them. (b) gap 3.20
(p. 99, 108-109, short-term facilitation/depression): `t03_11_plasticity_types` steps `predict_ppr`, `paired_pulse`,
`turn_around` (S2). (c) gap 3.29 (pp. 109-111): `t03_15` `coincidence`, `mg_free` (S4). (d) gap 3.30 (p. 110):
`t03_15` `predict_bpap`, `bpap_dendrite` (S5). (e) gap 3.31 (pp. 110-111): `t03_15` `predict_late`, `early_late_lab`
(S6). Examples: `book_ch03_dendritic_veto`, `book_ch03_short_term_plasticity`, `book_ch03_nmda_mg_block`,
`book_ch03_bpap`, `book_ch03_early_late_ltp`. gaps.json: only the five item rows and the `t03_15_nmda_plasticity:S4`
entry of `unauthored_plan_steps` were edited.
GB2. **Coordinator / L-tutorial-core (scoped edit outside the grant, please acknowledge):** `tutorial/tutorial.json`, the
rows of t03_11 and t03_15 only: tier `R0` -> `R0j` with a new `tier_note`, and `also_pages` [[108, 109]] (t03_11) and
[[77, 78]] (t03_15), because the lessons now run generated components on Julia and cite those pages (the suite checks
meta tier = manifest tier and book pages within the manifest pages).
GB3. **App / L-tutorial-ui (practice engine, informational):** t03_11 was R0 (bionet-ref) and is now `engine: julia`.
Without Julia its STDP steps `bounds_as_brake`/`lower_ceiling` are no longer playable. A `practice.json` (PB3) with
the previous builtin-only lesson would restore them, but it would lack the new step ids (`predict_ppr`, `paired_pulse`,
`turn_around`); not added here because the app test owns the practice format.
GB4. **Engine (julia-engine / L-plasticity, request, not needed for the labs):** (a) per-compartment synapse placement on
`bionet.cable*` is done in content: `book.alpha_cond_site` / `book.alpha_cond_inh_site` gate a lumped synapse by
`idx == site` (the cable is one chunk, so idx is the compartment). No engine change was needed. Engine-side per-port
input compartments (`g_e_comp`, `g_i_comp`, `i_syn_comp`) would avoid the n-fold synapse rows, but they would need new
params in `components/cable_hh.bn` / `cable_passive.bn`. (b) A plasticity projection cannot target a cable
(l-plasticity 3.2 rule 2), so an NMDA synapse on a dendritic compartment that reads the local voltage (BPAP unblocking
NMDA at the synapse) is not expressible yet; the t03_15 BPAP lab therefore shows the dendritic spike, and the unblock
is shown on point neurons (`coincidence`).
GB5. **Deviations (informational):** the book gives no formulas for any of the five items. NMDA block = Jahr-Stevens
(1990); STP = Tsodyks-Markram (1998); early/late LTP = tag-trigger-consolidation in the spirit of Clopath et al. (2008)
with compressed time (1 s of simulation ~ 1 h). The t03_15 plan check "slow NMDA PSP >= 3x larger in the depolarised
twin" cannot hold with the Jahr-Stevens block at 1 mM (the current ratio -V B(V) is at most about 2.7 because the
driving force shrinks); the step grades the conductance ratio B(-30)/B(-65) = 5.98 instead (pinned 5.9796).
GB6. **App (owner of `crates/bionet-app`, request; its catalog tests fail until done):** five new library components need
a display name (`palette.rs` `DISPLAY_NAMES`, test `friendly_names_for_every_library_component`) and an icon of the
matching kind (`icons.rs` `book_comp_icon`, tests `every_library_component_has_icon`, `book_icon_kinds_match`).
Suggested: `("alpha_cond_site", "Alpha synapse at a site")` -> `CompIcon::AlphaCond`; `("alpha_cond_inh_site",
"Inhibitory alpha synapse at a site")` -> `CompIcon::AlphaCondInh` (both kind synapse); `("nmda_cond", "NMDA synapse
(magnesium block)")`, `("stp_tm", "Short-term plasticity synapse")`, `("ltp_early_late", "Early and late LTP")` ->
`CompIcon::PlasticRule` (kind plasticity), or bespoke icons.

Polish-C (scripts/installer): `scripts/run.ps1` no longer stops without Julia (prints a note; the app falls back to the practice engine) and sets `BIONET_ROOT` (read by `hostclient::locate_engine_root`) instead of the never-read `BIONET_ENGINE_DIR`. `docs/needs/host.md` still mentions `BIONET_ENGINE_DIR` (host lane: the variable does not exist in code). `installer/bionet.iss` installs `docs\guide\**` to `{app}\docs\guide`. `make-installer.ps1 -WithGpu` (bundled only) instantiates `engine-julia/gpu` with the bundled Julia into `dist\gpu-stage` and ships its Manifest plus packages in `{app}\julia\local\share\julia` (default DEPOT_PATH of the bundled Julia). Not run: needs the Windows host, internet and a few GB; unverified that CUDA.jl's lazy CUDA runtime artifacts are fetched at build time on a GPU-less build machine.

Polish-C (app, informational): `bionet_game_data::teacher::summarize` takes the `BadgeCatalog` as a last argument and counts badges with `BadgeCatalog::earned_count` (the same number as the cabinet and map header; stale ids no longer count); `BadgeCatalog::{total, earned_count}` are the one badge count. `hostclient::FALLBACK_TEXT` is now generic; the fallback reasons are `NO_ENGINE_FOLDER_TEXT`, `stopped_text(msg)` ("Julia was not found on this computer (...)" for a spawn failure), `TIMEOUT_TEXT`, `ASKED_TEXT`; `BioNetApp::fallback_reason` feeds the engine pill tooltip. Time Trials now run in the app (`game_emit` starts the clock on `StepEntered` of a `time_trial` step when the class setting is on, a hint/answer voids it, `StepDone` emits `TimeTrialFinished`); the level card shows them. No world defines `time_trial` yet (game content lane). `game/copy.rs` `NEEDS_JULIA_CARD` uses PB2's suggested wording. New test in `bionet-game-check` (tests/suite/guide.rs, `guide_images_exist`, game.md §19), outside this lane's grant: please acknowledge. `game_boss_b1` scene runs on the practice engine.

---
<!-- Gap-A -->
GA1. **lesson format / instruments (book item 2.17, open):** lessons cannot measure compute cost. `SimResults` and `XMetric` expose spikes and traces only, so "IF 5, Izhikevich 13, HH 1200 flops per ms" (p. 69) stays a minigame estimate. An engine-stats field in `SimResults` (ns or operations per neuron-step) plus an `XMetric` or instrument would let `t04_08#costs` become a graded race (IF < Izhikevich << HH). Recorded as an exception on gaps.json item 2.17.
GA2. **coverage schema (done):** section, figure and table rows of `tutorial/coverage.json` take an optional `exception` (>= 8 words). `bionet-tutorial-check::coverage_complete` requires one on every `reading_card` row (user mandate) and checks that each exception justifies itself.
GA3. **app (informational):** t01_05, t01_07 and t02_12 are now `engine: julia` (R0j): t01_05 for the 3,560-cell `big_column` (too slow for bionet-ref over the seeds), t01_07 for `book.hebb_rate` (`outer_product`), t02_12 for `book.poisson_ref` / `book.poisson_inhom`. t01_05 and t01_07 carry `practice.json` (the former R0 lesson plus the new step ids; `big_column` and `outer_product` are narratives there; t01_05's centre-surround row runs on bionet-ref), so they stay playable without Julia. t02_12 has no practice version yet: without Julia it is read-only.
GA4. **L-tutorial-core (informational):** `t02_12_poisson_trains` no longer needs L-stoch; the drafted `book.poisson_ref` / `book.poisson_inhom` requests for it are closed.
