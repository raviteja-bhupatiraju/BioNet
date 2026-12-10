# Plan: lane L-host (protocols, sweeps, export)

Spec: `docs/plans/book-gap.md` §5 L-host, rulings D2/D5 (CONTRACT A2, A5). Context: `docs/plans/host.md` §2.3, §10.
Owned: `crates/bionet-host/**`, `docs/NEEDS.md`, this file. No new dependencies, no proto change, PROTOCOL_VERSION 1.
Existing behaviour and file formats stay byte-compatible: every new field is optional, is omitted when empty, and is left out of the hashes when empty. Old inputs give the same `input_hash` and `content_hash` as before.

## 1. Semantics (fixed)
- **Stamp of a timed step:** `k = step_at(at_ms, dt_ms) = (at_ms / dt_ms).round()` in f64 (`f64::round` rounds ties away from zero). The host sends `SetParam` while the engine sits at step `k`, after the frame for step `k` and before any update from k to k+1. This is the engine's own rule (julia `ParamChange(sim.n)`, host `ReplayLog` stamp). So **frame k still shows the old value, and frame k+1 is the first one computed with the new value.** "Takes effect in step 1000" (at 100 ms, dt 0.1) means the parameter is in force from step 1000 on and drives the update from step 1000 to 1001; nothing reaches frames ≤ 1000.
- Steps with the same stamp are sent in input order (stable sort by stamp). Steps with stamp ≥ the run length are not sent. Targets may be population or projection ids, as in `Command::SetParam.pop`.
- **Step slicing:** each `Step{n}` uses `n = min(chunk, steps − current, next_stamp − current)`.
- **Restart:** after `Restarted{resumed_step: r}` the protocol cursor rewinds to the first step with stamp ≥ r. Entries with stamp < r are already in the restored engine parameter log. Entries at r are re-sent; that is harmless because SetParam is idempotent. Entries after r were dropped when the engine branched, and are re-sent as the run reaches them again.
- **Restart resync (added during implementation):** a Step or SetParam that the runner sends before it sees `Restarted` can be deferred by the supervisor. It then runs on the resumed engine, moving the engine past r or giving an entry the wrong stamp r. So after any `Restarted` the runner does the following:
  - it ignores frames until its own next Step;
  - it sends `Seek{r}` (a no-op when the engine is already at r);
  - it re-sends, at step r, each protocol parameter's value in force at r: the last entry with stamp ≤ r, else the PopSpec/ProjSpec param, else the component default.
- **Seek:** a Step after a backward Seek branches the engine and drops later params. A Step-driven player must rewind the cursor on Seek. `ProtocolCursor` exposes this for the app.
- **Errors:** if the runner sent SetParam or Probe commands, then an unattributed `Engine(Error)` whose code belongs to the SetParam or Probe code table fails the run with `HostError::EngineError`. A silently ignored protocol step would give wrong science.

## 2. API (new, public)
`record.rs`:
- `ProtocolStep { at_ms: f64, target: String, name: String, value: f64 }`
- `ProbeSpec { pop: String, state: String, neurons: Vec<u32> }`. Frame key is `"{pop}.{state}"`; D2 projection probes work unchanged.
- `RunInput` gains `protocol: Vec<ProtocolStep>` and `probes: Vec<ProbeSpec>`, both `#[serde(default, skip_serializing_if = "Vec::is_empty")]`. The format stays `"bionet-run/1"`. `validate` checks these rules:
  - `at_ms` is finite and ≥ 0, and `value` is finite;
  - the target is a pop or proj id, and the name is non-empty;
  - probe pops are pop or proj ids, and the state is non-empty.
- `ProbeTrace { pop, state, neurons, steps: Vec<u64>, values: Vec<Vec<f32>> }` holds one row per recorded step, in ascending order.
- `RunResult` gains `probes: Vec<ProbeTrace>` (omitted when empty). `compute_content_hash_full(.., spikes, probes)` hashes the probes only when they are non-empty. `compute_content_hash` is unchanged.
- `ProbeRecorder` mirrors `SpikeRecorder`: it keeps the first copy of each frame, and a different copy counts as a divergence.
- `step_at(at_ms, dt_ms) -> u64`.

`protocol.rs`:
- `ProtocolCursor::new(&[ProtocolStep], dt_ms)`
- `.due(current_step) -> Vec<Command>`: every unsent SetParam with stamp ≤ current
- `.next_stamp() -> Option<u64>`
- `.rewind(step)`: the next due entry becomes the first with stamp ≥ step
- `.stamps()`

`runner.rs`:
- `run_headless` signature unchanged.
- It sends the probes right after Build, then the protocol entries due at step 0, and slices Steps at the stamps.
- It records probes and fills `RunResult.probes`, and counts probe divergences in `replay_divergences`.

`summary.rs`:
- `summarize(&RunResult, window_from_ms) -> RunSummary`
- `RunSummary { content_hash, restarts, replay_divergences, pops: Vec<PopSummary>, probes: Vec<ProbeSummary> }`
- `PopSummary { pop, size, spikes, rate_hz, mean_isi_ms, cv_isi, isi_rate_hz, first_spike_ms }`. The window covers steps k with `from < k ≤ steps`, where `from = step_at(window_from_ms)`. `rate_hz = spikes / (size · (steps − from)·dt) · 1000`. ISIs are taken between consecutive spikes of the same neuron, both inside the window, and pooled across neurons. `isi_rate_hz = 1000 / mean_isi_ms`. `first_spike_ms` is the first spike time in the window. The optional fields are `None` when there is no data.
- `ProbeSummary { key: "pop.state[n]", min, max, mean, last }`, computed over the window, `None` when there are no samples.

`sweep.rs`:
- `SweepAxis { target, param, values }`, `SweepMode { Grid (default, last axis fastest), Zip (equal lengths) }`.
- `SweepSpec { format: "bionet-sweep/1", input: RunInput, duration_ms, axes, mode, window_from_ms (default 0) }`.
- **Axis targets:**
  - `"network"` with `dt_ms` | `seed` (the seed must be an integer in [0, 2^53]).
  - A pop id: upserts `PopSpec.params[param]`.
  - A proj id: `weight` sets `ProjSpec.weight`, `delay_ms` sets `delay_ms`, any other name upserts `ProjSpec.params`.
  - `"protocol[i]"` with `value` | `at_ms`, for amplitude, paired-pulse and pairing-interval sweeps.
  - A name that is both a pop and a proj id is rejected.
- `expand(&SweepSpec) -> Result<Vec<SweepPointInput{index, values, input, steps}>, String>`, where `steps = step_at(duration_ms, dt)` and must be ≥ 1.
- `SweepOptions { run: RunOptions (steps ignored), jobs: usize (≥ 1) }`.
- `run_sweep(spec, opts, make_client: &(dyn Fn() -> Result<Box<dyn EngineClient>, HostError> + Sync), on_event: &(dyn Fn(usize, &HostEvent) + Sync)) -> Result<SweepResult, String>`.
  - It starts `jobs` worker threads (`thread::scope`), each with its own client, reused across points; points are taken from an atomic counter.
  - A failed point records its `error` and the sweep goes on. After a Host error the worker shuts its client down and creates a new one.
  - The result is deterministic whatever `jobs` is: points are ordered by index, and there are no timestamps.
- `SweepResult { format: "bionet-sweep-result/1", axes: Vec<SweepAxisInfo{target,param}>, duration_ms, window_from_ms, points: Vec<SweepPoint{index, values, dt_ms, steps, error: Option<String>, summary: Option<RunSummary>, result: Option<RunResult> (skipped in JSON when None)}> }`.
- `sweep_summary_csv(&SweepResult, &RunInput)`: the columns are `index`, one per axis (`target.param`), `error`, then per pop `pop.spikes,pop.rate_hz,pop.isi_rate_hz,pop.mean_isi_ms,pop.cv_isi,pop.first_spike_ms`, then per probe column `key.min,key.max,key.mean,key.last`. Columns come from the base input, so they are stable even when points fail.

`export.rs`:
- `spikes_to_csv(&RunResult)`: header `pop,neuron,step,t_ms`, rows in stored order.
- `spikes_from_csv(text, pops: &[(String,u32)])`.
- `probes_to_csv(&RunResult)`: header `step,t_ms,pop.state[n]...`. Rows are the ascending union of steps; a missing cell is empty.
- `probes_from_csv(text)`.
- Floats are written with `Display` (shortest round-trip form), so export → import is bit-exact. `t_ms = step · dt_ms`. The JSON export is the `RunResult` file itself.

`synth.rs` (fake engine, mock):
- It keeps a parameter log with the julia branch rule (Step, Run and SetParam drop entries stamped after the current step when behind the horizon).
- The `rate_hz` param (from PopSpec params or SetParam) sets a population's synthetic rate.
- Probing a state whose name matches a set parameter returns that value.
- Frame k uses entries stamped ≤ k−1. SetParam also accepts proj ids.
- The existing tests are unaffected because nothing sets `rate_hz`.

## 3. CLI
- `bionet-cli sweep <sweep.json> --out <summary.json> [--csv F] [--results-dir D] [--jobs N]` plus all engine options of `run`. It writes `point_NNNN.json` files to D. The exit code is 0 when every point is ok, 5 when any point failed (outputs are still written), and 3 for input errors.
- `bionet-cli export <result.json> [--spikes F] [--probes F]`. At least one output is required; the exit code is 3 on I/O or parse errors.
- `run` is unchanged, apart from now honouring `protocol` and `probes` in the input.

## 4. Tests
1. **Unit:**
   - `step_at` rounding;
   - `ProtocolCursor` (due, rewind, next_stamp, ties, out-of-range entries);
   - validation;
   - synth param log (stamp k−1 rule, branch on Seek+Step);
   - runner on the mock: the protocol changes rate exactly from frame stamp+1 against an independent oracle; chunks are cut at stamps; probes are recorded; an unknown target fails;
   - the old hashes are unchanged;
   - the summary metrics on a hand-built result;
   - sweep expansion (grid order, zip, every target kind, errors), sequential and `jobs = 3` giving identical results on the mock;
   - CSV round-trips (spikes, probes, NaN-free shortest floats).
2. **Integration (fake engine process):**
   - a protocol step at 100 ms with dt 0.1 takes effect at stamp 1000: no spikes in frames ≤ 1000, all neurons spike from 1001, and the probe value switches at frame 1001;
   - a crash mid-run after a protocol step and before the next checkpoint gives the same spikes as a clean run, with restarts = 1 and divergences = 0;
   - Seek plus cursor rewind reproduces the original frames (replay log consistent with Seek);
   - a parallel sweep (`jobs` 2) over `ProcessClient` equals a sequential one;
   - the CLI sweep and export commands.
3. **Julia (manual, dn1, not in the suite):**
   - `lif_curr` (v_reset = v_rest = −65, t_ref 2) swept over i_e from 150 to 1000 pA in 18 points at dt 0.1: `isi_rate_hz` agrees with `1/(t_ref − τ ln(1 − (v_th−v_rest)/(R·I)))` to within one ISI step (|ISI − T| ≤ dt);
   - a protocol step of i_e at 100 ms with dt 0.1 and a v probe: v equals v_rest in frames ≤ 1000 and has risen at frame 1001.

## 5. Deviations allowed
None planned. Recorded in NEEDS: the doc protocol must be mapped to host `ProtocolStep` by the caller (group nodes expand to member pops); `Run`-mode playback can apply steps only late, so exact timing needs Step-driven playback.
