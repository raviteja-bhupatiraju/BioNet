# Plan: lane `julia-engine` (`engine-julia/`)

Audience: a Sonnet executor with no other context. Follow this file literally, top to bottom. Every design decision is made here. If something turns out to be impossible or contradictory, do the smallest fix that keeps every test in section 15 meaningful and record it under "Deviations" in `docs/NEEDS.md` of your copy. Never redesign.

Read first (frozen, never edit): `docs/CONTRACT.md`, `crates/bionet-core/src/{ir.rs,ports.rs,units.rs,lib.rs}`, `crates/bionet-proto/src/lib.rs`.

Contents
- §0 What you are building, ownership, working copy, how code runs
- §1 Binding cross-lane contracts (two verbatim copies + host assumptions)
- §2 Engine decisions where the contracts are silent
- §3 Wire protocol: exact JSON for every variant, response table, error codes
- §4 File layout
- §5 Data structures (fields, types, units)
- §6 Component registry and loading (builtins, codegen CLI, hot load, world age)
- §7 Build algorithm
- §8 The step algorithm (BNSS-1 schedule extended to generated components)
- §9 Threading and determinism
- §10 Checkpoint, parameter log, Seek, rollback
- §11 Server: process, sockets, main loop, Run pacing, Stats, Frames
- §12 Compile-latency tactics
- §13 Error handling
- §14 State hash and checkpoint byte format
- §15 Tests (files, cases, exact expectations)
- §16 Benchmark protocol
- §17 Ordered steps (each ends with its verification)
- §18 Verify commands
- §19 Definition of done
- §20 Pitfalls
- §21 Uncertainties and `docs/NEEDS.md` content

---

## §0 What you are building

`engine-julia/` is a Julia 1.13 package `BioNetEngine` plus an entry script. It runs as a separate process started by the host lane:

```
julia --startup-file=no --project=engine-julia engine-julia/src/main.jl
```
(cwd = repo root; the host may add `-t N` or set `JULIA_NUM_THREADS`; without either, Julia runs 1 thread). The process binds `127.0.0.1:0`, prints exactly `LISTENING <port>` on stdout, accepts one TCP client, then exchanges JSON lines (`bionet-proto` `Command` in, `Event` out).

It simulates networks described by `NetworkSpec` using:
1. **Builtin components** implemented by hand in Julia, bit-exact with the Rust oracle `bionet-ref` (shared step semantics BNSS-1, §1.2): `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp`. These work with no codegen binary present, so the engine runs before the codegen lane exists.
2. **Generated components**: for any other `ComponentIr`, the engine runs the codegen CLI `bionet-codegen-julia` (codegen lane), which returns Julia source for one module that follows the loader contract (§1.1). The engine `include_string`s it at runtime ("hot load") and calls its `init!`/`step!`/`on_pre!` through function barriers.

Hard requirements: zero heap allocation per step in serial mode (verified with `@allocated`), deterministic and bit-exact results for a given platform and any thread count, Checkpoint/Seek by snapshot + deterministic replay, a bad kernel produces `Event::Error` and never kills the process.

### 0.1 Ownership and working copy
- Working copy: `/mnt/c/code/BioNet-julia-engine`. If it does not exist: `rsync -a --exclude target /mnt/c/code/BioNet/ /mnt/c/code/BioNet-julia-engine/`. All paths below are relative to this copy.
- You may create/modify only `engine-julia/**` and `docs/NEEDS.md` (append a section, §21.3). Never edit `crates/**`, `docs/CONTRACT.md`, `docs/plans/**`, root `Cargo.toml`.
- No Rust is built in this lane. All Julia runs on dn1 (never on this WSL host). dn1 mirror: `~/code/BioNet-julia-engine/engine-julia` (rsync, §18).
- Julia on dn1: `~/.juliaup/bin/julia` = 1.13.3. dn1 is shared (56 slow cores): tests use `-t 4`, benchmarks run under `nice -n 19`.

### 0.2 Dependencies: stdlib only
- `Project.toml` `[deps]`: `Sockets` only. `Test` is a stdlib and is always loadable from `@stdlib` in `LOAD_PATH`, so it goes in `[extras]` only.
- JSON is hand-rolled (`src/json.jl`, ~300 lines). Justification: zero installs, exact control of float formatting (Julia `show(Float32)` prints `0.1f0`, invalid JSON), NaN/Inf rejection, and no registry access on dn1. Do not use `JSON`/`JSON3` even though `~/.julia/packages/JSON` exists on dn1: it is not in any resolved environment, and resolving it would need registry access. (Offline-safe availability check, for the record only: `ssh dn1 'ls ~/.julia/packages | grep -E "^JSON3?$"'`; do not act on it.)
- Hashes are FNV-1a 64 (BNSS-1), so `SHA` is not needed.

---

## §1 Binding cross-lane contracts

### 1.1 Loader contract (copied verbatim from `docs/plans/codegen.md` §0; the codegen lane implements it, this lane consumes it)

> This section is the single source of truth for how the Julia engine loads and calls generated component modules. The codegen lane implements it; the julia-engine lane consumes it. It is copied verbatim into `docs/plans/julia-engine.md` and into `crates/bionet-codegen-julia/LOADER_CONTRACT.md`. Changing it requires telling the coordinator.
>
> **Amendment A1 (lane L-whitelist, 2026-11-13, `docs/plans/l-whitelist.md`):** additive delta for `sin`, `cos`, `rand_*`, `idx`, `pop_size`: optional constant `HAS_CTX_ARGS` (0.4), context methods with `i0, npop, nstep` (0.6), the guarantee wording in 0.8, and the new 0.9. `GeneratedModule.interface` gains `has_ctx_args`, serialized only when true. Modules that do not use these names are byte-identical to before; `CODEGEN_VERSION` stays `0.1.0`. The copy in `docs/plans/julia-engine.md` is owned by the engine lane and must be synced by it (NEEDS L-whitelist W1).

#### 0.1 Delivery

- Rust library: `bionet_codegen_julia::generate(&ComponentIr, &GenOpts) -> Result<GeneratedModule, CodegenError>`.
- CLI binary `bionet-codegen-julia` (same crate). The engine finds it via env var `BIONET_CODEGEN_JULIA` (absolute path, set by the host when it spawns the engine), else on `PATH`.
  - Invocation: `bionet-codegen-julia [--solver exact_linear|exp_euler|euler|rk4] [--override NAME=VALUE]...`
  - stdin: one `ComponentIr` JSON object, exactly the serde-JSON form of `bionet_core::ir::ComponentIr` (the same object that arrives inside `Command::LoadComponent`).
  - Success: exit code 0, stdout = one line of JSON `GeneratedModule` (schema 0.2), then `\n`.
  - Codegen error: exit code 1, stdout = `{"error":{"code":"<CodegenError code>","message":"<text>"}}\n`.
  - Bad arguments / unparsable JSON: exit code 3, stdout = `{"error":{"code":"BadInput","message":"<text>"}}\n`.
  - `--override` may only name recompile-only (non-live) params. The engine passes a population's recompile-only overrides from `PopSpec.params` here; live overrides go into the `p` vector at runtime (0.6).

#### 0.2 `GeneratedModule` JSON schema

```json
{
  "module_name": "BN_bionet_lif_0123456789abcdef",
  "hash": "0123456789abcdef",
  "source": "<full Julia source text of one module>",
  "interface": {
    "codegen_version": "0.1.0",
    "module_name": "BN_bionet_lif_0123456789abcdef",
    "content_hash": "0123456789abcdef",
    "component_id": "bionet.lif",
    "component_version": "0.1.0",
    "solver": "ExactLinear",
    "max_dt_ms": 0.5,
    "state_names": ["v"],
    "live_params": [{"name": "tau_m", "default": 20.0, "min": 1.0, "max": 200.0}],
    "baked_params": [["c_m", 250.0]],
    "in_ports": [["i_syn", "Current"]],
    "spike_in_ports": [],
    "spike_out_ports": ["spikes"],
    "out_ports": [{"name": "g", "ty": "Conductance", "state_col": 1}],
    "has_refractory": true,
    "has_on_pre": false,
    "has_on_post": false,
    "has_on_input_spike": false
  }
}
```
`min`/`max` are `null` when unbounded. `solver` is the serde name of `bionet_core::ir::Solver` (effective solver after `--solver`). All index-valued fields (`state_col`) are 1-based Julia indices. The same information is embedded in the module as constants (0.4), so the engine may ignore `interface` and read the constants instead.

#### 0.3 Module naming and loading

- Module name: `BN_<sanitized component id>_<hash>`; sanitized id = component id with every char outside `[A-Za-z0-9]` replaced by `_`, truncated to 40 chars (`"component"` if empty). `hash` = 16 lowercase hex chars (FNV-1a 64 over the canonical IR minus didactic text, codegen version, effective solver and effective baked param values). Equal hash ⇒ identical source.
- Loading (engine side): `Base.include_string(Host, gm.source, gm.module_name * ".jl")` where `Host` is an engine-owned module dedicated to generated code; then `M = getglobal(Host, Symbol(gm.module_name))`. If `isdefined(Host, Symbol(gm.module_name))` already, reuse it and do not include again.
- World age (Julia ≥ 1.12 binding partitions): functions of a freshly included module are newer than already-compiled engine code. Call into `M` from compiled code only through `Base.invokelatest(kernel_fn, M.step!, ...)` once per batch, where `kernel_fn(f::F, ...) where {F}` is an engine function that receives the module function as an argument (function barrier). Inside that barrier, calls are statically dispatched and allocation-free.
- `ComponentLoaded.hash` in the protocol should be this `hash`.

#### 0.4 Constants defined in every module (all `const`, all concrete types)

| Name | Julia type | Meaning |
|---|---|---|
| `CODEGEN_VERSION` | `String` | `"0.1.0"` |
| `COMPONENT_ID`, `COMPONENT_VERSION` | `String` | from IR |
| `CONTENT_HASH` | `String` | 16 hex chars |
| `SOLVER` | `Symbol` | `:exact_linear`, `:exp_euler`, `:euler`, `:rk4` |
| `MAX_DT` | `Float64` | ms; engine must use `dt <= MAX_DT` |
| `NSTATE` | `Int` | number of state columns |
| `STATE_NAMES` | `NTuple{NSTATE,String}` | column order of `S` (IR declaration order) |
| `NLIVE` | `Int` | length of `p` |
| `LIVE_PARAM_NAMES`, `LIVE_PARAM_DEFAULTS`, `LIVE_PARAM_MIN`, `LIVE_PARAM_MAX` | tuples | order of `p` (IR declaration order of live params); unbounded min/max = `-Inf`/`Inf` |
| `NBAKED`, `BAKED_PARAM_NAMES`, `BAKED_PARAM_VALUES` | `Int`, tuples | recompile-only params, baked as constants `K_<name>` |
| `NIN`, `IN_PORT_NAMES`, `IN_PORT_TYPES` | `Int`, tuples (`Symbol` types e.g. `:Current`) | continuous input ports = columns of `X` (IR order of `In` ports whose type is not `Spikes`) |
| `NSPKIN`, `SPIKE_IN_PORT_NAMES` | `Int`, tuple | `In` ports of type `Spikes`; index used by `on_input_spike!` |
| `NSPKOUT`, `SPIKE_OUT_PORT_NAMES` | `Int`, tuple | `Out` ports of type `Spikes`; columns of `SPK` |
| `NOUT`, `OUT_PORT_NAMES`, `OUT_PORT_TYPES`, `OUT_PORT_STATE_COLS` | `Int`, tuples | `Out` ports not of type `Spikes`; each is bound to the state with the same name; its value is `S[:, OUT_PORT_STATE_COLS[k]]` after `step!` |
| `HAS_REFRACTORY`, `HAS_ON_PRE`, `HAS_ON_POST`, `HAS_ON_INPUT_SPIKE` | `Bool` | which features are used |
| `HAS_CTX_ARGS` | `Bool` | **optional** (CONTRACT A1, lane L-whitelist): defined, as `true`, exactly when the component uses `idx`, `pop_size` or a `rand_*` function; then every entry point also has a context method (0.6). Absent = `false`; such modules are byte-identical to modules generated before A1. |

Empty tuples are `()`. Never `collect` an empty tuple (gives `Vector{Union{}}`); use `default_params()`.

#### 0.5 Buffers (all allocated by the engine, once, at build time)

For a population (or synapse group) of `N` instances:

| Buffer | Type | Shape | Content |
|---|---|---|---|
| `S` | `Matrix{Float64}` | `N × NSTATE` | struct-of-arrays state: column `j` = state `STATE_NAMES[j]` for all instances (contiguous) |
| `R` | `Vector{Int32}` | `N` | refractory counter in steps (always allocated, even if `HAS_REFRACTORY == false`) |
| `p` | `Vector{Float64}` | `NLIVE` | live params, one value per population (not per instance) |
| `X` | `Matrix{Float64}` | `N × NIN` | continuous inputs for this step: column `k` = port `IN_PORT_NAMES[k]` (current in pA, conductance in nS, ...). Held constant over the step (zero-order hold). Engine zeroes and re-accumulates it every step. |
| `SPK` | `Matrix{Int32}` | `N × NSPKOUT` | output spike lists: after `step!`, `SPK[1:nspk[k], k]` are the 1-based instance indices that emitted on port `k`, ascending |
| `nspk` | `Vector{Int}` | `NSPKOUT` | spike counts written by `step!` (overwritten each call) |

`alloc_buffers(N::Int)` returns `(S=…, R=…, X=…, SPK=…, nspk=…)` with these shapes (zeros); `default_params()::Vector{Float64}` returns a fresh copy of `LIVE_PARAM_DEFAULTS`.

#### 0.6 Functions (all return `nothing`; argument types are exact)

```julia
init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64})
step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64},
      SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64)
on_pre!(S, R, p, X, i::Int, t::Float64, dt::Float64)            # same S,R,p,X types as step!
on_post!(S, R, p, X, i::Int, t::Float64, dt::Float64)
on_input_spike!(S, R, p, X, port::Int, i::Int, t::Float64, dt::Float64)
default_params()::Vector{Float64}
alloc_buffers(N::Int)
```

Context methods (only when `HAS_CTX_ARGS`; CONTRACT A1). Same as above with three trailing `Int` arguments:
```julia
init!(S, R, p, i0::Int, npop::Int)
step!(S, R, p, X, SPK, nspk, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
on_pre!(S, R, p, X, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
on_post!(S, R, p, X, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
on_input_spike!(S, R, p, X, port::Int, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
```
- `i0`: 0-based global instance index of row 1 of these buffers (engine: `lo[k] - 1` for chunk `k` of a population; `post_lo[k] - 1` for a generated synapse group, whose instances are post neurons). `npop`: total number of instances (population size; post population size for a synapse group). `nstep`: the step index `n` with `t = n*dt` (for `step!`, the step that advances `t_n` to `t_{n+1}`; for `on_*!`, the step during which the call happens).
- `0 <= i0` and `i0 + size(S, 1) <= npop` are checked (`DimensionMismatch`).
- The legacy signatures above remain defined in such modules and forward `i0 = 0`, `npop = size(S, 1)`, `nstep = round(Int, t/dt)`. That is exact only when the buffers hold the whole population (one chunk). **An engine that splits a population into chunks must call the context methods whenever `HAS_CTX_ARGS` is true**, otherwise `idx`, `pop_size` and the per-instance random streams are chunk-local and results depend on the thread count.

- `init!`: sets every instance's states to the IR init expressions (evaluated with `p`), `R .= 0`.
- `step!` advances all `N` instances from time `t` to `t + dt`:
  1. Integration pass (`@inbounds @simd`, one loop): every ODE state updated from step-start values of all states (Jacobi style), inputs `X` held constant. A state is *clamped* if it is assigned in a `When` rule that also contains `Refractory`; clamped states are not integrated while `R[i] > 0`.
  2. Event pass (`@inbounds`, one loop, only if the component has `When` rules): per instance, `refr = R[i] > 0`; if `refr`, `R[i] -= 1`; then `When` rules are evaluated in IR order on the post-integration values; a rule containing `Refractory` is skipped while `refr`. Effects apply sequentially; `Emit` appends `i` to that port's list; `Refractory(d)` sets `R[i] = round(Int32, clamp(d/dt, 0, 1e9), RoundNearestTiesAway)` (ties away from zero). Inside event rules, builtin `t` means `t + dt`.
  3. `nspk[k]` is set for every spike out port (0 if none).
  - A refractory duration of `n` steps holds clamped states for exactly the `n` steps following the spike step.
- `on_pre!` / `on_post!`: apply all `OnPre` / `OnPost` rules' effects (in IR order) to instance `i`. `on_input_spike!`: apply all `OnInputSpike(port)` rules for `SPIKE_IN_PORT_NAMES[port]` to instance `i`. Builtin `t` = the `t` argument. No-op if there are no such rules. Bounds-checked (no `@inbounds`).
- Shape mismatch throws `DimensionMismatch`; out-of-range `i` throws `BoundsError`. A `sqrt`/`log` of a negative number throws `DomainError` (the engine must catch around its run loop and report `Event::Error`).
- Recommended per-step schedule for the engine (engine owns it): (a) deliver spikes arriving at step `n` via `on_pre!`/`on_input_spike!` with `t = t_n`; (b) fill each population's `X` from upstream out-port columns; (c) `step!(…, t_n, dt)`; spikes in `SPK` are stamped `t_{n+1}`.

#### 0.7 Parameters

- Live param (`ParamDecl.live == true`): read from `p` at the start of each call; `Command::SetParam` just writes `p[k]` (k = index in `LIVE_PARAM_NAMES`). No recompile.
- Recompile-only param: baked into the source as `const K_<name> = <value>`. Changing it, or a population overriding it in `PopSpec.params`, means calling codegen again with `--override name=value`; a different value gives a different hash and module name. Overrides equal to the default produce the same hash as no override.

#### 0.8 Guarantees of generated code

Allocation-free and type-stable `init!`, `step!`, `on_*!` (`@allocated == 0` after warm-up when called through a function barrier); no `eval`, `ccall`, `include`, `using`/`import`, IO, globals other than `const`s, threads or tasks; deterministic (the only randomness is the stateless counter-based RNG of 0.9; no other RNG, no reductions, IEEE arithmetic without `@fastmath`); spike lists ascending by instance index.

#### 0.9 Instance variables and counter-based RNG (CONTRACT A1)

- `idx` = `Float64(i0 + i - 1)` (0-based global instance index), `pop_size` = `Float64(npop)`. `sin`, `cos` are Julia `Base.sin`, `Base.cos`.
- A draw is a pure function of (seed, call site, instance, step); there is no RNG state, so checkpoint, seek and the state hash need nothing new. BNSS-1 primitives (refengine 3.3): `mix64`, `sm64_at(s, i) = mix64(s + GAMMA*(i+1))` (wrapping), `u53(x) = Float64(x >> 11) * 2^-53`; signed integers are reinterpreted as `UInt64` (two's complement).
  ```
  sbits  = bits(seed + 0.0)                  # current value of the seed parameter (live: p, recompile-only: K_)
  k_site = sm64_at(sbits, site)
  k      = sm64_at(k_site, j)                # rand_uniform, rand_normal; j = i0 + i - 1
  k      = k_site                            # rand_shared (not keyed by instance)
  rand_uniform = rand_shared = u53(sm64_at(k, n))                    # [0, 1)
  rand_normal  = sqrt(-2 ln u1) * cos(6.283185307179586 * u2)        # Box-Muller
      u1 = (Float64(sm64_at(k, 2n) >> 11) + 0.5) * 2^-53,  u2 = u53(sm64_at(k, 2n + 1))
  ```
  `n` = `nstep` in `step!` and `on_*!` (the same `n` in the integration and the event pass, although event rules see `t + dt`); `n = -1` in `init!`.
- Call-site ordinal `site` (0-based; counts only `rand_uniform`/`rand_normal`/`rand_shared` calls) follows this traversal of the IR as stored: (1) state init expressions in state declaration order; (2) ODE right-hand sides in `ir.odes` order; (3) events in `ir.events` order: the `When` condition, then each effect (`Assign`/`AddTo` value, `Refractory` duration). Inside an expression: pre-order, left to right (`Neg(u)`: u; `Bin(l, r)`: l, r; `Call`: the call, then its arguments; `If(c, u, v)`: c, u, v; comparison `(a, b)`: a, b; `And`/`Or(x, y)`: x, y; `Not(x)`: x).
- Consequences: one site evaluated several times in one step gives one value (RK4 stages; repeated `on_pre!` for the same row in one step). Populations with the same component, the same seed value and the same site draw identical streams; independent populations need different seeds.

#### 0.10 Plasticity instances (CONTRACT A4)

- For IR kind `Plasticity` an instance is **one synapse** (not lumped per post neuron, as kind `Synapse` is). Shape (codegen `PlasticityShape`, DSL E0212): a state named `w` (the per-synapse weight), no `Spikes` ports, at most one non-`Spikes` Out port (summed into the post population; zero = an observer rule).
- Buffers: the engine stores the synapses of one post chunk in **post-major order** (sorted by (post, pre)); row `i` of chunk `k` is post-major position `i0 + i` (1-based), `i0` = number of synapses of the earlier chunks. Context arguments (when `HAS_CTX_ARGS`): `i0` as above, `npop` = number of synapses of the projection, `nstep` = step index. So `idx` = 0-based post-major rank, `pop_size` = synapse count.
- `X[:, k]` = the post neuron's state named `IN_PORT_NAMES[k]` (bound by name; its dimension must equal the port type's), sampled at the start of the step (`t_n`) and held for all calls of step `n`.
- Schedule of step `n`: (S1) `on_pre!(…, i, t_n, dt)` for each synapse whose pre spike of step `n − d` arrives (CSR order); then the Out column is summed per post neuron in ascending pre order and fed to the post In port of the same name and type; (S2) post population update; (S3) `step!(…, t_n, dt)`, then `on_post!(…, i, t_{n+1}, dt)` on every synapse of each post neuron that spiked in step `n` (ascending pre). `on_pre!` sees synapse states at `t_n`, `on_post!` at `t_{n+1}` (the spike's time stamp).
- Initial weights: `init!` evaluates the IR init of `w` (and every state); by convention a live param `w0` receives `ProjSpec.weight`.

### 1.2 Shared step semantics BNSS-1 (copied verbatim from `docs/plans/refengine.md` §3; the builtin components MUST implement it exactly)

> This section is the cross-lane specification. It is copied verbatim into the julia-engine plan. Both engines MUST implement it exactly. Everything is stated with 0-based indices and counters. Julia must use the 0-based values in every counter, hash and RNG formula (for example `idx = n*size + (j-1)` for Julia's 1-based `j`).

#### 3.1 Arithmetic rules
- All real state and parameters are IEEE-754 binary64. Every expression below is evaluated exactly as written, left to right, with the parenthesisation shown, one rounding per operation.
- **No fused multiply-add.** Rust: never `mul_add`. Julia: never `muladd`, `fma`, `@fastmath` or `@simd` on any loop that accumulates (i_syn sum, ring deposits, STDP). Elementwise loops without accumulation may use `@inbounds`.
- **No library `exp`.** Every exponential is `bn_exp` (3.2). Library exps differ in the last bit between platforms: glibc and CPython give `exp(1.0) = 0x4005bf0a8b145769` while `bn_exp(1.0) = 0x4005bf0a8b14576a`, and the two also differ at `exp(-10.0)`.
- All 64-bit integer arithmetic wraps mod 2^64. Rust uses `wrapping_add` and `wrapping_mul` (otherwise debug builds panic on overflow). Julia `UInt64` wraps natively. `>>` is a logical shift on u64.
- `round_ties_away(x)` (rounds to nearest, ties away from zero, result is an i64):
  ```
  a = if x < 0.0 { -x } else { x }
  t = trunc(a) as i64          // Rust: `a as i64`; Julia: unsafe_trunc(Int64, a) or trunc(Int64, a)
  fr = a - (t as f64)          // exact
  if fr >= 0.5 { t = t + 1 }
  return if x < 0.0 { -t } else { t }
  ```
  Do not use `(x + 0.5).floor()`, which gives 1 for `0.49999999999999994`. Do not use Julia's default `round`, which rounds ties to even.
- `clamp(x, lo, hi) = if x < lo { lo } else if x > hi { hi } else { x }` (exactly this; not `f64::clamp`).
- `u53(x: u64) = ((x >> 11) as f64) * 2^-53`, where `2^-53 = f64::from_bits(0x3CA0000000000000)`. Both operations are exact. The result lies in [0, 1).

#### 3.2 `bn_exp(x)`: the portable exponential
Domain: `-700.0 <= x <= 700.0`. Engines validate every argument at build/set-param time and report `ExpDomain` if it falls outside. Algorithm:
```
LOG2E  = f64::from_bits(0x3FF71547652B82FE)   // 1.4426950408889634
LN2_HI = f64::from_bits(0x3FE62E42FEE00000)   // 0.6931471803691238
LN2_LO = f64::from_bits(0x3DEA39EF35793C76)   // 1.9082149292705877e-10
C[0..=13] = bits:
  C0  0x3FF0000000000000   C1  0x3FF0000000000000   C2  0x3FE0000000000000
  C3  0x3FC5555555555555   C4  0x3FA5555555555555   C5  0x3F81111111111111
  C6  0x3F56C16C16C16C17   C7  0x3F2A01A01A01A01A   C8  0x3EFA01A01A01A01A
  C9  0x3EC71DE3A556C734   C10 0x3E927E4FB7789F5C   C11 0x3E5AE64567F544E4
  C12 0x3E21EED8EFF8D898   C13 0x3DE6124613A86D09    // Ck = 1/k! rounded to nearest
k  = round_ties_away(x * LOG2E)          // i64
kf = k as f64
r  = (x - kf * LN2_HI) - kf * LN2_LO
p  = C13
for i in (0..=12).rev() { p = p * r + C[i] }   // Horner: multiply then add, two roundings
return p * f64::from_bits(((k + 1023) as u64) << 52)   // exact power of two; k in [-1010, 1010]
```
Test vectors (input -> output bits):

| x | bn_exp(x) bits | value |
|---|---|---|
| 0.0 | 0x3FF0000000000000 | 1.0 |
| -0.005 | 0x3FEFD7246927D28B | 0.9950124791926823 |
| -0.02 | 0x3FEF5DC99BADEC5B | 0.9801986733067553 |
| -0.1/3.0 (= -0.03333333333333333) | 0x3FEEF36F2DF78404 | 0.9672161004820059 |
| -1.0 | 0x3FD78B56362CEF38 | 0.36787944117144233 |
| 1.0 | 0x4005BF0A8B14576A | 2.7182818284590455 |
| -10.0 | 0x3F07CD79B5647C9A | 4.539992976248485e-05 |
| 0.5 | 0x3FFA61298E1E069C | 1.6487212707001282 |
| -700.0 | 0x00D14F2B0FB9307F | 9.85967654375977e-305 |
| 700.0 | 0x7F0D945DF4F8EC8E | 1.0142320547350045e+304 |
| -1e-300 | 0x3FF0000000000000 | 1.0 |

Accuracy: within 1 ulp of glibc over 200 000 random x in [-50, 5].

`round_ties_away` vectors: 0.0->0, 0.49999999999999994->0, 0.5->1, 1.5->2, 2.5->3, -0.5->-1, -2.5->-3, 19.999999999999996->20, 3.4999->3.

#### 3.3 RNG: counter-based SplitMix64
```
GAMMA = 0x9E3779B97F4A7C15
mix64(z):  z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9   (wrapping)
           z = (z ^ (z >> 27)) * 0x94D049BB133111EB   (wrapping)
           return z ^ (z >> 31)
sm64_at(s, i) = mix64(s + GAMMA * (i + 1))           (all wrapping)
```
`sm64_at(s, i)` is exactly the i-th (0-based) output of the standard SplitMix64 generator seeded with state `s`.

Vectors:
- seed 0: outputs i=0..3 are `0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC`
- seed 1234567: `0x599ED017FB08FC85, 0x2C73F08458540FA5, 0x883EBCE5A3F27C77, 0x3FBEF740E9177B3F` (decimal 6457827717110365317, 3203168211198807973, 9817491932198370423, ...; these match Vigna's reference)
- `mix64(0) = 0`, `mix64(1) = 0x5692161D100B05E5`

**FNV-1a 64** over bytes: `h = 0xCBF29CE484222325; for b in bytes { h = h ^ b; h = h * 0x100000001B3 (wrapping) }`.
Vectors: `"" -> 0xCBF29CE484222325`, `"a" -> 0xAF63DC4C8601EC8C`, `"pop:in" -> 0x9453A4C0A99711A1`, `"pop:exc" -> 0xC4EF896040405068`, `"proj:ee" -> 0x45E2213CBC51EE02`, `"proj:in_exc" -> 0xEE57B133B941C87E`.

**Stream keys.** Streams are keyed by id, so adding or reordering pops does not change any other pop's noise:
- population stream: `key = sm64_at(seed, fnv1a64(utf8("pop:" + pop.id)))`
- projection stream: `key = sm64_at(seed, fnv1a64(utf8("proj:" + proj.id)))`
- draw number `idx` of a stream: `x = sm64_at(key, idx)`

Vectors: `stream_key(42, "pop:in") = 0x63A7AC071DF502E1`; `stream_key(12345, "pop:in") = 0x9396D42511C0F4E5`. The draws at idx 0, 1, 2 of key `0x9396D42511C0F4E5` are `0x743CDE915B4B7129, 0xC11F3BE2100E3F08, 0xB315A75B0303CD76`.

**Uniform index** in [0, n) for n < 2^32: `uniform_index(x, n) = (((x >> 32) * (n as u64)) >> 32) as u32` (Lemire multiply-shift; bias < n/2^32, accepted).

#### 3.4 Discretisation of times
- `dt` = `NetworkSpec.dt_ms`. Requirements: finite, `> 0`, and `<= max_dt_ms` of every component used, when that component's `max_dt_ms > 0`.
- Refractory steps: `n_ref = round_ties_away(t_ref / dt)` (requires `t_ref >= 0`).
- Delay steps: `d = round_ties_away(delay_ms / dt)`. If `d < 1`, the build fails (`DelayTooShort`); it is not clamped. If `d > 2^20`, the build fails (`InvalidDelay`). Note that `0.15/0.1 = 1.4999999999999998`, which gives 1 step; `0.25/0.1 = 2.5`, which gives 3; `1.5/0.1 = 15.0` exactly.
- Step `n` (0-based) advances time from `n*dt` to `(n+1)*dt`. A spike detected in step `n` is labelled `step = n`, and its time is `(n+1)*dt` (end of step). `t_ms() = step_index as f64 * dt` is computed as a product, not accumulated. Probe samples taken at the end of step `n` belong to time `(n+1)*dt`.

#### 3.5 Parameters and derived constants
Parameter values come from the component's `ParamDecl.default`, overridden by `PopSpec.params` or `ProjSpec.params` (by name). Derived constants are computed at build time, and again whenever a live param changes:

| Owner | Derived | Formula (exact op order) |
|---|---|---|
| LIF | `p_m` | `bn_exp(-(dt / tau_m))` |
| LIF | `rm` | `tau_m / c_m` (units mV/pA) |
| LIF | `n_ref` | `round_ties_away(t_ref / dt)` |
| Poisson | `p_spike` | `1.0 - bn_exp(-(rate * dt))` |
| synapse | `p_syn` | `bn_exp(-(dt / tau_syn))` |
| STDP | `p_plus`, `p_minus` | `bn_exp(-(dt / tau_plus))`, `bn_exp(-(dt / tau_minus))` |

Canonical param names, defaults and units (internal units: ms, mV, pA, nS, pF, 1/ms):

| Component | Param | Default | Unit | Validation (BuildError::InvalidParam if violated) |
|---|---|---|---|---|
| bionet.lif | tau_m | 20.0 | ms | > 0 |
| | c_m | 250.0 | pF | > 0 |
| | v_rest | -65.0 | mV | finite |
| | v_reset | -70.0 | mV | finite, `v_reset < v_th` |
| | v_th | -50.0 | mV | finite |
| | t_ref | 2.0 | ms | >= 0 |
| | i_e | 0.0 | pA | finite |
| bionet.poisson | rate | 0.01 | 1/ms | >= 0 |
| bionet.exp_cond | tau_syn | 5.0 | ms | > 0 |
| | e_rev | 0.0 | mV | finite |
| bionet.exp_cond_stdp | tau_syn | 5.0 | ms | > 0 |
| | e_rev | 0.0 | mV | finite |
| | tau_plus | 20.0 | ms | > 0 |
| | tau_minus | 20.0 | ms | > 0 |
| | a_plus | 0.01 | nS | >= 0 |
| | a_minus | 0.012 | nS | >= 0 |
| | w_min | 0.0 | nS | >= 0, `w_min <= w_max` |
| | w_max | 5.0 | nS | finite |

Every value must also be finite, and must lie inside the IR `ParamDecl` `[min, max]` where those are `Some` (`ParamOutOfRange`). The canonical param order (used in checkpoints) is the table order. LIF state `v` is initialised from the IR `StateDecl` named `v`, whose `init` expression is evaluated against the resolved params (the default fixture uses `Var("v_rest")`).

Projection-level values: every synapse of a projection starts with weight `w0 = ProjSpec.weight`. The weight must be finite and `>= 0`; for STDP it must also satisfy `w_min <= w0 <= w_max` (`InvalidWeight`). Every synapse has delay `d` (3.4).

#### 3.6 Connectivity (build time, uses the projection stream)
`N_pre` and `N_post` are pop sizes. `same = (pre pop id == post pop id)`. Autapses (`i == j` when `same`) are excluded for AllToAll, FixedProb and FixedInDegree. OneToOne always connects i to i.
- **AllToAll**: all `(i, j)` except autapses.
- **OneToOne**: requires `N_pre == N_post` (`SizeMismatch`); pairs `(i, i)`.
- **FixedProb(p)**: requires `0 <= p <= 1` (`InvalidProbability`). For `i` in `0..N_pre`, `j` in `0..N_post`: `x = sm64_at(key, i*N_post + j)` (u64, wrapping). Include the pair iff `u53(x) < p` and it is not an autapse. The draw index is consumed even for autapse pairs.
- **FixedInDegree(K)**: `available = N_pre - (same ? 1 : 0)`. Requires `K <= available` (`InDegreeTooLarge`). For each `j` in `0..N_post` ascending: `chosen = []`, `a = 0`. Then loop: `x = sm64_at(key, (j << 32) | a)`; `a += 1`; `c = uniform_index(x, N_pre)`. If `(same && c == j) || c in chosen`, continue; otherwise push `c`. Stop when `len(chosen) == K`. No multapses.
- **Canonical synapse order**: collect all pairs, sort ascending by `(pre, post)`, and give each synapse its position in that order as its id `s`. CSR: `row_ptr[N_pre+1]` (u32) and `targets[S]` (u32). For STDP, also build `sources[S]` (u32), and a CSC `col_ptr[N_post+1]` (u32) plus `col_syn[S]` (u32 synapse ids). Within a column the ids are ascending, which means ascending pre. (Build it with a counting sort that iterates synapses in id order.)

#### 3.7 Dynamic state
- LIF pop: `v[N]` f64, `refr[N]` u32 (remaining refractory steps, initially 0), `i_syn[N]` f64 (last computed, initially 0.0; diagnostic only).
- Poisson pop: no state.
- Projection q: `g[N_post]` f64 (initially 0.0), weights `w[S]` f64 (initially `w0`), ring `ring[D * N_post]` f64 (initially 0.0) with `D = d + 1` and linear layout `ring[slot * N_post + j]` (slot-major; in Julia a `N_post x D` column-major matrix has the same linear order).
- STDP projection additionally: `x_pre[N_pre]`, `y_post[N_post]` f64, initially 0.0.
- Global: `n` (u64, completed steps, initially 0).

#### 3.8 THE STEP: exact order of operations for step `n`
Pops and projections are always iterated in `NetworkSpec` order. Neurons always go in ascending index order. "Spikes of pop P in step n" is an ascending list built during S2.

```
S0  (between steps only) apply any pending live-param changes; recompute derived constants.
S1  DELIVERY. For each projection q:
        slot = n mod D_q
        for j in 0..N_post: g_q[j] = g_q[j] + ring_q[slot*N_post + j];  ring_q[slot*N_post + j] = 0.0
S2  POPULATION UPDATE. For each pop P (spec order); clear P's spike list first:
    LIF: for j in 0..N:
        i_syn = 0.0
        for each projection q with post == P, in spec order:
            i_syn = i_syn + g_q[j] * (e_rev_q - v[j])
        i_syn_store[j] = i_syn
        if refr[j] > 0:
            refr[j] = refr[j] - 1
            v[j] = v_reset                       // clamped; no threshold test
        else:
            i_tot = i_syn + i_e
            v_inf = v_rest + i_tot * rm
            v[j]  = v_inf + (v[j] - v_inf) * p_m
            if v[j] >= v_th:
                v[j] = v_reset; refr[j] = n_ref; push j to P's spike list
    Poisson: for j in 0..N:
        x = sm64_at(key_P, n*N + j)              // u64 wrapping
        if u53(x) < p_spike: push j to P's spike list
S3  SYNAPTIC DECAY. For each projection q: for j: g_q[j] = g_q[j] * p_syn_q
S4  SPIKE PROPAGATION. For each projection q (spec order):
        slot = (n + d_q) mod D_q
        for each spiking pre neuron i (ascending) of q's pre pop in this step:
            for s in row_ptr[i] .. row_ptr[i+1]:
                ring_q[slot*N_post + targets[s]] = ring_q[slot*N_post + targets[s]] + w[s]
        (Deposits use the weight BEFORE this step's plasticity.)
S5  PLASTICITY. For each STDP projection q (spec order):
    a) for i: x_pre[i] = x_pre[i] * p_plus;  for j: y_post[j] = y_post[j] * p_minus
    b) for each spiking pre neuron i (ascending): for s in row i (CSR order):
           w[s] = clamp(w[s] - a_minus * y_post[targets[s]], w_min, w_max)
    c) for each spiking post neuron j (ascending): for s in col_syn[col_ptr[j] .. col_ptr[j+1]]:
           w[s] = clamp(w[s] + a_plus * x_pre[sources[s]], w_min, w_max)
    d) for each spiking pre i: x_pre[i] = x_pre[i] + 1.0
       for each spiking post j: y_post[j] = y_post[j] + 1.0
S6  RECORD. Append spikes to the record: pops in spec order, each pop's list ascending, as (step=n, pop index, neuron).
    Then sample every probe in registration order.
    n = n + 1
```

Consequences, stated so that nobody "fixes" them:
- A spike emitted in step n with delay d is added to g at the start of step n+d, affects v in step n+d with its full weight, and is then decayed.
- Refractory: a spike in step n clamps v to v_reset during steps n+1 .. n+n_ref. Integration resumes in step n+n_ref+1.
- Conductance input uses the current frozen at the start of the step. The scheme is exact for constant current and first-order accurate for conductance input (measured in section 6, test A3).
- STDP: when pre and post spike in the same step, there is no pairing in either direction (traces are read after decay, before this step's increments). Pairing is all-to-all, through the traces. Bounds are hard. A live change of `w_min` or `w_max` does not re-clamp existing weights immediately.
- Live change of `v_reset` while a neuron is refractory: the new value is used from the next refractory step on. A live change of `t_ref` does not alter running counters.
- Each ring slot receives deposits from exactly one step, so float summation order inside a slot is (pre ascending, CSR order) and nothing else.

#### 3.9 `state_hash`
FNV-1a 64 over this byte stream (all little-endian; f64 as `to_bits()` u64):
1. `n` as u64.
2. For each pop in spec order: LIF: `v[0..N]` (8 bytes each), then `refr[0..N]` (u32, 4 bytes each). Poisson: nothing.
3. For each projection in spec order: `g[0..N_post]`, then `ring[0..D*N_post]` in linear order, then `w[0..S]` in synapse-id order; for STDP also `x_pre[0..N_pre]`, then `y_post[0..N_post]`.

`i_syn` and params are not hashed. Vector: a network with only Poisson pops after 200 steps hashes to `fnv1a64(200u64.to_le_bytes()) = 0xDCB37742B30C238D`.

#### 3.10 `spikes_hash`
FNV-1a 64 over each spike in record order: `step` u64 LE, `pop` u32 LE, `neuron` u32 LE (16 bytes per spike). The empty list hashes to `0xCBF29CE484222325`.

#### ===== END SHARED STEP SEMANTICS (BNSS-1) =====

### 1.3 Host assumptions (based on `docs/plans/host.md` step 13; where this list is stricter than the host requires, the stricter rule applies to this engine)
- Bind `127.0.0.1:0`; print exactly `LISTENING <port>` + `\n` on stdout and flush. The host tolerates other stdout lines, but this engine prints nothing else to stdout before that line; after it, stdout is redirected to stderr (§11.1).
- One client, JSON lines, serde externally-tagged shapes (§3). Never emit NaN/Inf (the host rejects `null` in f64 fields).
- Process commands strictly in order. Exactly one response for: LoadComponent -> `ComponentLoaded{id == ir.id}` or `Error`; Build -> `Built` or `Error`; `Step{n}` from step k -> exactly one Frame per step with steps k+1..=k+n (the last always emitted even with no spikes), followed by one `Stats`; `Seek{s}` -> exactly one `Frame{step:s, spikes:[]}`. An `Error` replaces the response of the failing command. Run, Pause, SetParam, Probe, Checkpoint send nothing unless they fail.
- `Frame{step:k}` carries spikes emitted while advancing from k-1 to k (BNSS step index n = k-1); `t_ms = k*dt` (product, not accumulated); probe keys `"<pop>.<state>"`.
- While running: Frames continuously and `Stats` at least once per second (heartbeat; the host kills after 10 s of silence).
- Seek in a freshly built engine must replay forward deterministically to the target.
- Exit when stdin reaches EOF and when the TCP connection closes; exit with code 0 within 5 s of `Shutdown`.
- `engine_version` contains the thread count: `"0.1.0+julia1.13.3+threads<N>"` (N = `Threads.threadpoolsize(:default)`, Julia version from `VERSION`).

---

## §2 Engine decisions (binding for this lane; listed again in NEEDS.md where other lanes are affected)

D1. **Builtin ids are intercepted.** The ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` always use the native BNSS-1 implementation, never codegen. They are registered at startup from the default tables in §6.1, so `Build` works without any `LoadComponent`. A `LoadComponent` with one of these ids replaces only the parameter metadata (defaults, min, max, live), the `v` init expression (LIF) and `max_dt_ms`, exactly as `bionet-ref` reads them (§6.2).

D2. **Two families, no mixing on the post side.** A builtin synapse (`bionet.exp_cond[_stdp]`) must target a `bionet.lif` pop. A generated synapse must target a generated pop. Any other combination is `Error{code:"build_failed"}`. Any pop type may be a *pre* pop of any projection (spikes are spikes).

D3. **Generated synapse = lumped per post neuron.** A projection with a generated synapse component owns one synapse-group buffer set with `N = N_post` instances (row `j` = everything arriving at post neuron `j`). A synaptic event (pre `i` -> post `j`) calls `on_pre!(..., j_local, t, dt)`. The group's single non-Spikes Out port (state column `OUT_PORT_STATE_COLS[1]`) feeds the post pop's In port with the same name and type.

D4. **Weight of a generated synapse.** If the module has a live param named `w`, its value is set to `ProjSpec.weight` at Build. If `ProjSpec.params` also names `w`, that entry is ignored (log `ignored param w of proj <id>: ProjSpec.weight wins` to stderr), because doc/app send every ParamDecl in `params`. If `w` is a baked param, Build fails. If there is no param `w`, `ProjSpec.weight` is ignored.

D5. **Generated delivery timing equals BNSS-1:** a spike of pre neuron `i` in step `n` reaches `on_pre!` in S1 of step `n + d` (d = `round_ties_away(delay_ms/dt)`, `d >= 1`, else Build fails).

D6. **Frames:** one Frame after every step (Step and Run); spikes list omits pops with no spikes in that step; pops appear in spec order; neuron indices are 0-based ascending. Spikes of a pop come from its first spike-out port (builtins: their only one). The Seek Frame always has `"spikes":[]`.

D7. **Checkpoint is in memory, no ack event.** Auto snapshots plus pinned ones (§10). Seek = restore nearest snapshot <= target + deterministic replay.

D8. **Thread count is fixed at process start;** `P = Threads.threadpoolsize(:default)` chunks; results are identical for every P (§9).

D9. **Probes:** (Amendment A2: `pop` may also be a projection id — states and index domains in `docs/plans/l-plasticity.md` §3.4, frame key `"<proj>.<state>"`) `Probe{pop, state, neurons}` upserts by `(pop, state)`; empty `neurons` removes that probe; at most 4096 neurons per probe. Valid states: `bionet.lif`: `v`, `i_syn`, `refr` (refr sent as Float32 of the counter); generated pops: any name in `STATE_NAMES`; Poisson pops have none (`unknown_state`).

D10. **SetParam** targets a pop id first, then a projection id. Names are component param names (BNSS canonical names for builtins; `LIVE_PARAM_NAMES` for generated). Baked (recompile-only) params and IR `live=false` params give `param_not_live`. There is no `weight` param for builtin projections (per-synapse weights are dynamic state).

D11. **Generated component restrictions in v0** (Amendment A4, lane L-plasticity: these synapse restrictions apply to IR kind `Synapse`; kind `Plasticity` is supported per loader contract 0.10 and `docs/plans/l-plasticity.md` §3; `GenModule.ctx_args` holds `HAS_CTX_ARGS`, L-cable W1) (else `Error{code:"unsupported"}` at Build): pops: `NSPKIN == 0`, `HAS_ON_INPUT_SPIKE == false`, `HAS_ON_PRE == false`, `HAS_ON_POST == false`, IR kind `Neuron` or `Input`. Synapses: IR kind `Synapse`, `NOUT == 1`, `NIN == 0`, `NSPKOUT == 0`, `HAS_ON_POST == false`, `HAS_ON_INPUT_SPIKE == false`. A pop used as a pre pop needs `NSPKOUT >= 1` (else `build_failed`). IR kinds `Plasticity`, `Adapter`, `Instrument` give `unsupported` at LoadComponent.

D12. **Codegen discovery:** env `BIONET_CODEGEN_JULIA` (non-empty, `isfile`), else `Sys.which("bionet-codegen-julia")`, else unavailable (`LoadComponent` of a non-builtin id -> `Error{code:"codegen_unavailable"}`).

D13. **Hashes:** `ComponentLoaded.hash` = codegen `hash` (16 hex) for generated components; for builtins `string(fnv1a64(codeunits(json_string(ir_tree))), base=16, pad=16)`.

---

## §3 Wire protocol

Framing: each message is one line of UTF-8 JSON terminated by `\n` (the engine also accepts `\r\n` and ignores empty lines). Shapes are serde's externally tagged enums: unit variants are bare strings, newtype variants `{"Name":value}`, struct variants `{"Name":{...}}`. Tuples are arrays. `Option::None` is `null`. Field order in objects does not matter when parsing; the engine writes fields in declaration order. Numbers: the engine accepts integers where f64 is expected (e.g. `"speed":0`), and integers up to 2^64-1 for u64.

### 3.1 Commands (host -> engine), one example each
```json
{"Hello":{"protocol":1}}
{"LoadComponent":{"id":"bionet.syn.exp_cond","name":"exp_cond","kind":"Synapse","version":"0.1.0","rung":3,"params":[{"name":"tau_syn","dim":[1,0,0],"unit_label":"ms","default":5.0,"min":0.1,"max":100.0,"live":true,"doc":""},{"name":"w","dim":[0,-1,1],"unit_label":"nS","default":1.0,"min":0.0,"max":100.0,"live":true,"doc":""}],"states":[{"name":"g","dim":[0,-1,1],"unit_label":"nS","init":{"Num":0.0},"doc":""}],"ports":[{"name":"g","dir":"Out","ty":"Conductance"}],"odes":[{"state":"g","rhs":{"Bin":["Div",{"Neg":{"Var":"g"}},{"Var":"tau_syn"}]}}],"solver":"ExactLinear","max_dt_ms":1.0,"events":[{"trigger":"OnPre","effects":[{"AddTo":{"state":"g","value":{"Var":"w"}}}]}],"differentiable":"None","didactic":{"one_sentence":"Exponentially decaying synaptic conductance.","paragraph":"","derivation":"","grounding":"","references":[],"simplifies":[],"elaborates":[],"misconceptions":[],"experiments":[],"status":""}}}
{"Build":{"dt_ms":0.1,"seed":2026,"pops":[{"id":"in","size":20,"component":"bionet.poisson","params":[["rate",0.05]]},{"id":"exc","size":10,"component":"bionet.lif","params":[["i_e",120.0]]}],"projs":[{"id":"in_exc","pre":"in","post":"exc","synapse":"bionet.exp_cond","conn":{"FixedProb":0.3},"weight":2.0,"delay_ms":1.5,"params":[]}]}}
{"Run":{"speed":0.0}}
"Pause"
{"Step":{"steps":10}}
{"SetParam":{"pop":"exc","name":"i_e","value":300.0}}
{"Probe":{"pop":"exc","state":"v","neurons":[0,3]}}
"Checkpoint"
{"Seek":{"step":1000}}
"Shutdown"
```
IR sub-shapes the engine must parse (only for decoding `id`, `version`, `kind`, `params`, `states`, `max_dt_ms`; the whole tree is re-serialized for codegen):
- `Expr`: `{"Num":1.0}`, `{"Var":"v"}`, `{"Neg":<Expr>}`, `{"Bin":["Add"|"Sub"|"Mul"|"Div"|"Pow",<Expr>,<Expr>]}`, `{"Call":["exp",[<Expr>,...]]}`, `{"If":[<Cond>,<Expr>,<Expr>]}`.
- `Cond`: `{"Lt":[<Expr>,<Expr>]}` (also `Le`, `Gt`, `Ge`), `{"And":[<Cond>,<Cond>]}`, `{"Or":[<Cond>,<Cond>]}`, `{"Not":<Cond>}`.
- `Trigger`: `{"When":<Cond>}`, `"OnPre"`, `"OnPost"`, `{"OnInputSpike":"port"}`. `Effect`: `{"Assign":{"state":"v","value":<Expr>}}`, `{"AddTo":{...}}`, `{"Emit":{"port":"spikes"}}`, `{"Refractory":{"duration":<Expr>}}`.
- `Kind`: `"Neuron"|"Synapse"|"Input"|"Plasticity"|"Adapter"|"Instrument"`; `Solver`: `"ExactLinear"|"ExpEuler"|"Euler"|"Rk4"`; `PortDir`: `"In"|"Out"`; `PortType`: `"Spikes"|"Voltage"|"Current"|"Conductance"|"Rate"|"Modulator"|"Error"|"Reward"|"Data"`; `Dim`: `[t,v,i]` array of 3 ints; `Differentiable`: `"None"|"Surrogate"|"Exact"`.
- `Connectivity`: `"AllToAll"`, `{"FixedProb":0.1}`, `"OneToOne"`, `{"FixedInDegree":100}`.

### 3.2 Events (engine -> host), exact byte shapes
```json
{"Ready":{"protocol":1,"engine":"bionet-julia","engine_version":"0.1.0+julia1.13.3+threads4"}}
{"ComponentLoaded":{"id":"bionet.syn.exp_cond","hash":"0123456789abcdef","compile_ms":812.5}}
{"Built":{"neurons":35,"synapses":165,"bytes":123456}}
{"Frame":{"step":10,"t_ms":1.0,"spikes":[["exc",[0,5]]],"probes":[["exc.v",[-65.5,-70.0]]]}}
{"Error":{"code":"unknown_pop","message":"no population or projection with id \"x\""}}
{"Stats":{"ns_per_neuron_step":3.2,"ns_per_syn_event":4.5,"realtime_factor":0.8}}
```
Writer rules: integers via `print(io, ::Integer)`; Float64 via `print(io, x)` (gives `1.0`, `0.30000000000000004`, `1.0e-5`: valid JSON); Float32 via `print(io, x::Float32)` (gives `-65.5`; never `show`, which appends `f0`); any non-finite value is a programming error: Stats fields are sanitized to `0.0`, probe values are guaranteed finite by the nonfinite check (§8.6). Strings escaped per §5.1. No spaces anywhere.

### 3.3 Response table
| Command | Success output | Error codes possible |
|---|---|---|
| Hello{protocol} | `Ready` (also on repeated Hello) | `protocol_mismatch` (protocol != 1; engine keeps waiting for a good Hello) |
| any command before a successful Hello | none | `protocol_mismatch` ("expected Hello") |
| LoadComponent(ir) | `ComponentLoaded` | `bad_command`, `ir_invalid`, `unsupported`, `codegen_unavailable`, `codegen_error`, `codegen_bad_input`, `kernel_compile`, `kernel_mismatch`, `kernel_alloc`, `kernel_runtime` |
| Build(spec) | `Built` (old network discarded only on success) | `unknown_component`, `build_failed`, `unsupported`, `codegen_*`, `kernel_*` |
| Run{speed} | Frames + Stats/s until stopped | `not_built`, `bad_value` (speed < 0 or not finite) |
| Pause | `Stats` if ≥1 step ran since the last Stats, else nothing | none |
| Step{steps} | `steps` Frames then 1 `Stats` (steps = 0: nothing) | `not_built`, `kernel_runtime`, `nonfinite_state` (Frames of the good steps, then the Error, and no Stats) |
| SetParam | nothing | `not_built`, `unknown_pop`, `unknown_param`, `param_not_live`, `param_out_of_range`, `bad_value` |
| Probe | nothing | `not_built`, `unknown_pop`, `unknown_state`, `bad_neuron_index`, `probe_too_large` |
| Checkpoint | nothing | `not_built` |
| Seek{step} | one Frame (spikes `[]`) | `not_built`, `seek_failed` |
| Shutdown | nothing; exit(0) | none |
| unparsable line | none | `bad_json` |
| valid JSON, wrong shape | none | `bad_command` (known variant, bad fields) / `unknown_command` (unknown variant name) |
| any unexpected exception in a handler | none | `internal` |

Run while running updates the speed. Step, Seek, Build while running first pause (emitting the Pause Stats if due), then execute. Error `message` = `sprint(showerror, e)` of the root exception, truncated to 4000 characters; the full stacktrace goes to stderr.

---

## §4 File layout (create exactly these)

```
engine-julia/
  Project.toml
  src/
    main.jl              entry script (NOT included by the package): using BioNetEngine; exit(BioNetEngine.main(ARGS))
    BioNetEngine.jl      module BioNetEngine: consts, includes in the order below, `module GeneratedHost end`, exports none
    json.jl              JSONError, parse_json, write_json, json_string, write_json_string
    bnss.jl              GAMMA, mix64, sm64_at, fnv1a64, stream_key, uniform_index, u53, round_ties_away, bn_clamp, bn_exp, ExpDomainError
    proto.jl             Command structs, NetworkSpec structs, ProtoError, decode_command, IR decoding helpers, event writers
    registry.jl          ParamInfo, BuiltinEntry, GenModule, GenEntry, GenKernel, default_registry(), builtin LoadComponent handling
    loader.jl            codegen CLI invocation, load_generated!, const validation, warm-up + allocation check
    types.jl             SpikeList, SpikeHist, ChunkCtx, ParamChange, ProbeSpec, Snapshot, pop/proj structs, Sim
    connect.jl           BNSS-1 connectivity -> CSR (+ CSC for STDP), part_ptr
    build.jl             build_sim(spec, registry; P, threaded) and all validation
    step.jl              sim_step!, region functions, per-type chunk kernels, merge, nonfinite check, STDP
    params.jl            set_param validation/apply, derived constants, parameter log
    checkpoint.jl        take_snapshot, restore!, auto/pinned policy, seek!, rollback!, snapshot_bytes
    hash.jl              state_hash, spikes_hash
    probes.jl            add_probe!, sample_probes!
    server.jl            Engine, handle_line!, process_command!, Run pacing, Stats, frame writer, main(args)
    precompile.jl        precompile workload (guarded by jl_generating_output)
  test/
    runtests.jl          includes the files below (ARGS filter by stem, e.g. `json bnss`)
    common.jl            spec helpers, golden module fixtures, fake codegen writer, record helpers
    test_json.jl
    test_bnss.jl
    test_proto.jl
    test_connect.jl
    test_builtin.jl      BNSS analytic + golden (A1-A5, S1-S3, G1, P2-P4)
    test_golden.jl       G2, N1, T1, K1 hashes
    test_generated.jl    loader, golden modules, generated pipeline, errors
    test_threads.jl      P-invariance in process + subprocess -t 1 / -t 4
    test_checkpoint.jl   snapshots, seek, log, branch, rollback, bytes
    test_alloc.jl        zero-allocation checks
    test_server.jl       in-process Engine with IOBuffer + subprocess TCP smoke test
    child_hash.jl        subprocess helper: builds G2, runs 2000 steps, prints state_hash
  bench/
    bench.jl             B1-B5 (§16)
  tools/
    dn1.sh               rsync + run on dn1 (§18)
    latency.jl           spawn-to-ready / first-frame / compile latency measurement (§16.4)
```

`Project.toml` (exact):
```toml
name = "BioNetEngine"
uuid = "3f6e2a1c-8d4b-4c7e-9a52-6b1d0f9e7c31"
version = "0.1.0"

[deps]
Sockets = "6462fe0b-24de-5631-8697-dd941f90decc"

[compat]
julia = "1.13"

[extras]
Test = "8dfed614-e22c-5e08-85e1-65c5234f0b40"

[targets]
test = ["Test"]
```

`BioNetEngine.jl` include order: `json.jl, bnss.jl, proto.jl, registry.jl, types.jl, connect.jl, params.jl, build.jl, step.jl, hash.jl, checkpoint.jl, probes.jl, loader.jl, server.jl, precompile.jl`. Constants in the module: `const ENGINE_NAME = "bionet-julia"`, `const ENGINE_VERSION = "0.1.0"`, `const PROTOCOL_VERSION = 1`, and `module GeneratedHost end` (the `Host` module of §1.1; generated modules are included into it at runtime).

---

## §5 Data structures

Units everywhere: time ms, voltage mV, current pA, conductance nS, capacitance pF, rate 1/ms. Indices: Julia-internal neuron indices are 1-based `Int32`/`Int`; every wire value, hash input, RNG counter and record entry uses 0-based values (`j0 = j - 1`).

### 5.1 JSON (`json.jl`)
- Parsed values: object -> `Dict{String,Any}`, array -> `Vector{Any}`, string -> `String`, number -> `Int64` (integer literal that fits), `UInt64` (integer literal > typemax(Int64) and <= typemax(UInt64)), else `Float64`; `true/false` -> `Bool`; `null` -> `nothing`.
- `struct JSONError <: Exception; msg::String; pos::Int; end`.
- `parse_json(s::AbstractString)::Any`: recursive descent on `codeunits(s)`; max nesting depth 256 (deeper -> JSONError); strict grammar: numbers `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`, floats via `parse(Float64, String(view))`; no NaN/Infinity/leading `+`/leading zeros/trailing commas; strings: escapes `\" \\ \/ \b \f \n \r \t \uXXXX` with surrogate pairs combined (lone surrogate -> JSONError); raw control chars (< 0x20) inside strings -> JSONError; whitespace = space, tab, `\n`, `\r`; anything after the top value except whitespace -> JSONError.
- `write_json(io, x)`: `nothing`->`null`; `Bool`; `Integer`->`print`; `Float64`/`Float32`: `isfinite` else throw `ArgumentError("non-finite number in JSON output")`, then `print`; `AbstractString` -> `write_json_string`; `AbstractVector`/`Tuple` -> `[a,b]`; `AbstractDict` -> `{"k":v}` with keys sorted (`sort(collect(keys(d)))`) for determinism.
- `write_json_string(io, s)`: `"`, then each char: `"`->`\"`, `\`->`\\`, `\n`->`\n`, `\r`->`\r`, `\t`->`\t`, `\b`->`\b`, `\f`->`\f`, other `< '\x20'` -> `\u00XX` (4 lowercase hex digits), everything else written as UTF-8 unchanged; then `"`. Never write a raw newline.
- `json_string(x) = sprint(write_json, x)`.

### 5.2 BNSS primitives (`bnss.jl`)
Exactly §1.2 3.1-3.3 in Julia:
```julia
const GAMMA = 0x9e3779b97f4a7c15
@inline function mix64(z::UInt64)
    z = (z ⊻ (z >> 30)) * 0xbf58476d1ce4e5b9
    z = (z ⊻ (z >> 27)) * 0x94d049bb133111eb
    return z ⊻ (z >> 31)
end
@inline sm64_at(s::UInt64, i::UInt64) = mix64(s + GAMMA * (i + one(UInt64)))
function fnv1a64(bytes)::UInt64   # bytes: AbstractVector{UInt8}
    h = 0xcbf29ce484222325
    for b in bytes; h = (h ⊻ UInt64(b)) * 0x00000100000001b3; end
    return h
end
stream_key(seed::UInt64, name::String) = sm64_at(seed, fnv1a64(codeunits(name)))
@inline uniform_index(x::UInt64, n::UInt32) = UInt32(((x >> 32) * UInt64(n)) >> 32)
@inline u53(x::UInt64) = Float64(x >> 11) * reinterpret(Float64, 0x3CA0000000000000)
@inline function round_ties_away(x::Float64)::Int64
    a = x < 0.0 ? -x : x
    t = unsafe_trunc(Int64, a)        # caller guarantees finite and |x| < 2^62
    fr = a - Float64(t)
    if fr >= 0.5; t += 1; end
    return x < 0.0 ? -t : t
end
@inline bn_clamp(x::Float64, lo::Float64, hi::Float64) = x < lo ? lo : (x > hi ? hi : x)
struct ExpDomainError <: Exception; x::Float64; end
const LOG2E  = reinterpret(Float64, 0x3FF71547652B82FE)
const LN2_HI = reinterpret(Float64, 0x3FE62E42FEE00000)
const LN2_LO = reinterpret(Float64, 0x3DEA39EF35793C76)
const EXP_C = (reinterpret(Float64, 0x3FF0000000000000), reinterpret(Float64, 0x3FF0000000000000),
    reinterpret(Float64, 0x3FE0000000000000), reinterpret(Float64, 0x3FC5555555555555),
    reinterpret(Float64, 0x3FA5555555555555), reinterpret(Float64, 0x3F81111111111111),
    reinterpret(Float64, 0x3F56C16C16C16C17), reinterpret(Float64, 0x3F2A01A01A01A01A),
    reinterpret(Float64, 0x3EFA01A01A01A01A), reinterpret(Float64, 0x3EC71DE3A556C734),
    reinterpret(Float64, 0x3E927E4FB7789F5C), reinterpret(Float64, 0x3E5AE64567F544E4),
    reinterpret(Float64, 0x3E21EED8EFF8D898), reinterpret(Float64, 0x3DE6124613A86D09))
function bn_exp(x::Float64)::Float64
    (-700.0 <= x && x <= 700.0) || throw(ExpDomainError(x))   # NaN fails too
    k = round_ties_away(x * LOG2E)
    kf = Float64(k)
    r = (x - kf * LN2_HI) - kf * LN2_LO
    p = EXP_C[14]
    for i in 13:-1:1
        p = p * r + EXP_C[i]          # two roundings; NEVER muladd/fma
    end
    return p * reinterpret(Float64, UInt64(k + 1023) << 52)
end
```
(The planner verified on dn1 with Julia 1.13.3 that this code reproduces every `bn_exp` vector, the stream keys, the G1 spike record and `spikes_hash = 0xFDBDAE50FEB8B92C`.) `bn_exp` is called only at build/set-param time (derived constants), never per neuron per step.

### 5.3 Protocol structs (`proto.jl`)
```julia
struct ProtoError <: Exception; code::String; msg::String; end
struct ConnSpec; kind::Symbol; p::Float64; k::Int; end            # :all_to_all, :fixed_prob (p), :one_to_one, :fixed_indegree (k)
struct PopSpecJ;  id::String; size::Int; component::String; params::Vector{Tuple{String,Float64}}; end
struct ProjSpecJ; id::String; pre::String; post::String; synapse::String; conn::ConnSpec;
                  weight::Float64; delay_ms::Float64; params::Vector{Tuple{String,Float64}}; end
struct NetworkSpecJ; dt_ms::Float64; seed::UInt64; pops::Vector{PopSpecJ}; projs::Vector{ProjSpecJ}; end
abstract type Cmd end
struct HelloCmd <: Cmd; protocol::Int; end
struct LoadComponentCmd <: Cmd; tree::Dict{String,Any}; ir_json::String; id::String; version::String; kind::Symbol; end
struct BuildCmd <: Cmd; spec::NetworkSpecJ; end
struct RunCmd <: Cmd; speed::Float64; end
struct PauseCmd <: Cmd end
struct StepCmd <: Cmd; steps::Int; end
struct SetParamCmd <: Cmd; target::String; name::String; value::Float64; end
struct ProbeCmd <: Cmd; pop::String; state::String; neurons::Vector{Int}; end   # 0-based as received
struct CheckpointCmd <: Cmd end
struct SeekCmd <: Cmd; step::Int64; end
struct ShutdownCmd <: Cmd end
```
`decode_command(line::String)::Cmd`: `parse_json` (JSONError -> `ProtoError("bad_json", msg)`); a `String` value must be `"Pause"|"Checkpoint"|"Shutdown"`; a `Dict` must have exactly one key naming a variant; unknown names -> `unknown_command`; missing/ill-typed fields -> `bad_command`. Coercions: `as_f64` accepts Int64/UInt64/Float64; `as_u64` accepts Int64 >= 0 or UInt64; `as_u32` = `as_u64` <= 0xffffffff; `size`, `steps`, `FixedInDegree` are u32; `seed`, `Seek.step` are u64 (`Seek.step` must be <= typemax(Int64), else `bad_command`). `ir_json = json_string(tree)` (the re-serialized IR object; this is what codegen receives and what builtin hashes are computed from). `kind` is `Symbol(tree["kind"])`.

Event writers (each writes one complete line incl. `\n` into an `IO`): `write_ready(io)`, `write_component_loaded(io, id, hash, ms)`, `write_built(io, neurons, synapses, bytes)`, `write_error(io, code, msg)`, `write_stats(io, a, b, c)` (each arg replaced by `0.0` if not finite), `write_frame(io, sim, seek::Bool)` (§11.6).

### 5.4 Registry types (`registry.jl`)
```julia
struct ParamInfo; name::String; default::Float64; min::Float64; max::Float64; live::Bool; end   # unbounded: -Inf / Inf
abstract type ComponentEntry end
struct BuiltinEntry <: ComponentEntry
    id::String                 # one of the 4 builtin ids
    kind::Symbol               # :lif | :poisson | :exp_cond | :exp_cond_stdp
    ir_kind::Symbol            # :Neuron | :Input | :Synapse
    params::Vector{ParamInfo}  # BNSS canonical order (§1.2 3.5)
    v_init::Any                # LIF: parsed init Expr tree (Dict/Num) evaluated by eval_init (§6.2); nothing otherwise
    max_dt::Float64            # ms
    hash::String               # 16 hex
end
struct GenKernel{FI,FS,FP}; init!::FI; step!::FS; on_pre!::FP; end
struct GenModule
    mod::Module; module_name::String; hash::String; component_id::String
    max_dt::Float64
    state_names::Vector{String}
    live::Vector{ParamInfo}                 # LIVE_PARAM_NAMES/DEFAULTS/MIN/MAX, all live=true
    baked_names::Vector{String}; baked_values::Vector{Float64}
    in_names::Vector{String}; in_types::Vector{Symbol}
    nspkin::Int; nspkout::Int
    out_names::Vector{String}; out_types::Vector{Symbol}; out_cols::Vector{Int}
    has_refractory::Bool; has_on_pre::Bool; has_on_post::Bool; has_on_input_spike::Bool
    kernel::Any                             # a GenKernel{...} (concrete type only known at runtime)
end
struct GenEntry <: ComponentEntry
    id::String; version::String; ir_kind::Symbol
    ir_json::String                          # for codegen calls with --override at Build
    base::GenModule                          # module generated with no overrides
    modules::Dict{String,GenModule}          # cache: canonical override string -> module ("" -> base)
end
const Registry = Dict{String,ComponentEntry}
```

### 5.5 Simulation types (`types.jl`)
```julia
mutable struct SpikeList; idx::Vector{Int32}; n::Int; end          # 1-based ascending, capacity = pop size; spikes of the LAST step
struct SpikeHist                                                     # spike history of a pre pop for generated delivery
    D::Int                       # slots = 1 + max delay (steps) of generated projections from this pop
    buf::Matrix{Int32}           # n × D, column q+1 holds slot q (1-based neuron indices)
    cnt::Vector{Int32}           # D
    step::Vector{Int64}          # D; BNSS step index stored in the slot, -1 = empty
end
mutable struct ChunkCtx
    k::Int; P::Int
    n::Int64                     # BNSS step index being computed (0-based)
    t::Float64                   # n * dt (step start time), ms
    dt::Float64
    nonfinite::Bool; bad_owner::Int   # bad_owner: pop index (>0) or -(proj index) that produced a non-finite value
    syn_events::Int64
    _pad::NTuple{12,Int64}       # keeps each ctx >= 128 bytes (false sharing)
end
struct ParamChange; step::Int64; kind::UInt8; target::Int; idx::Int; value::Float64; end   # kind 1 = pop, 2 = proj
struct ProbeSpec; key::String; pop::Int; state::String; idx::Vector{Int}; vals::Vector{Float32}; end  # idx 1-based global

abstract type AbstractPop end
abstract type AbstractProj end
struct BuiltinProjRef; g::Vector{Float64}; e_rev::Base.RefValue{Float64}; end    # g of an incoming builtin projection and its e_rev

mutable struct LifPop <: AbstractPop
    id::String; index::Int; n::Int
    info::Vector{ParamInfo}       # 7 canonical: tau_m, c_m, v_rest, v_reset, v_th, t_ref, i_e
    par::Vector{Float64}          # current values, canonical order
    p_m::Float64; rm::Float64; n_ref::UInt32          # derived (§1.2 3.5)
    v::Vector{Float64}            # mV
    refr::Vector{UInt32}          # remaining refractory steps
    i_syn::Vector{Float64}        # pA, last computed (diagnostic, not hashed)
    inc::Vector{BuiltinProjRef}   # concrete references (see below)
    lo::Vector{Int}; hi::Vector{Int}                     # chunk bounds, length P
    cspk::Vector{Vector{Int32}}; ccnt::Vector{Int}       # per-chunk spike buffers (capacity hi-lo+1) and counts
    spikes::SpikeList
    hist::Union{Nothing,SpikeHist}
end
mutable struct PoissonPop <: AbstractPop
    id::String; index::Int; n::Int
    info::Vector{ParamInfo}; par::Vector{Float64}      # [rate]
    p_spike::Float64              # derived
    key::UInt64                   # stream_key(seed, "pop:" * id)
    lo::Vector{Int}; hi::Vector{Int}; cspk::Vector{Vector{Int32}}; ccnt::Vector{Int}
    spikes::SpikeList; hist::Union{Nothing,SpikeHist}
end
mutable struct GenPop{K} <: AbstractPop
    id::String; index::Int; n::Int
    gm::GenModule; kernel::K
    p::Vector{Float64}                                 # live params, LIVE_PARAM_NAMES order
    lo::Vector{Int}; hi::Vector{Int}                   # shard k holds rows lo[k]:hi[k]
    S::Vector{Matrix{Float64}}                         # shard k: (hi-lo+1) × NSTATE
    R::Vector{Vector{Int32}}
    X::Vector{Matrix{Float64}}                         # shard k: (hi-lo+1) × NIN
    SPK::Vector{Matrix{Int32}}                         # shard k: (hi-lo+1) × NSPKOUT
    NSPK::Vector{Vector{Int}}                          # shard k: NSPKOUT
    in_src::Vector{Tuple{Int,Vector{Matrix{Float64}},Int}}   # (X column, G shards of an incoming GenProj, G out column), spec order
    spikes::SpikeList; hist::Union{Nothing,SpikeHist}
end
mutable struct BuiltinProj <: AbstractProj
    id::String; index::Int; pre::Int; post::Int; n_pre::Int; n_post::Int
    stdp::Bool
    info::Vector{ParamInfo}; par::Vector{Float64}      # canonical: [tau_syn, e_rev] or the 8 STDP params
    p_syn::Float64; e_rev::Base.RefValue{Float64}      # derived / shared with LifPop.inc
    p_plus::Float64; p_minus::Float64                  # STDP derived
    row_ptr::Vector{Int64}                             # n_pre+1, 1-based offsets into targets
    targets::Vector{Int32}                             # 1-based post indices, canonical (pre,post) order
    w::Vector{Float64}                                 # nS per synapse
    part_ptr::Matrix{Int64}                            # (P+1) × n_pre (§7.4)
    d::Int; D::Int                                     # delay steps, ring slots (D = d+1)
    ring::Matrix{Float64}                              # n_post × D (column slot+1), nS
    g::Vector{Float64}                                 # n_post, nS
    pre_spikes::SpikeList                              # the pre pop's SpikeList (same object)
    post_lo::Vector{Int}; post_hi::Vector{Int}
    # STDP only (empty vectors otherwise)
    sources::Vector{Int32}; col_ptr::Vector{Int64}; col_syn::Vector{Int64}
    x_pre::Vector{Float64}; y_post::Vector{Float64}
    post_spikes::SpikeList
end
mutable struct GenProj{K} <: AbstractProj
    id::String; index::Int; pre::Int; post::Int; n_pre::Int; n_post::Int
    gm::GenModule; kernel::K
    p::Vector{Float64}
    row_ptr::Vector{Int64}; targets::Vector{Int32}; part_ptr::Matrix{Int64}
    d::Int
    G::Vector{Matrix{Float64}}; R::Vector{Vector{Int32}}; X::Vector{Matrix{Float64}}   # X shards are (rows × 0)
    SPK::Vector{Matrix{Int32}}; NSPK::Vector{Vector{Int}}                             # (rows × 0), length-0
    pre_hist::SpikeHist
    post_lo::Vector{Int}; post_hi::Vector{Int}
    out_col::Int
end
mutable struct Snapshot   # §10.1
    step::Int64; log_len::Int; pinned::Bool
    pops::Vector{Any}; projs::Vector{Any}; hists::Vector{Any}
end
mutable struct Sim
    spec::NetworkSpecJ
    dt::Float64; seed::UInt64
    P::Int; threaded::Bool
    pops::Vector{AbstractPop}; projs::Vector{AbstractProj}
    builtin_projs::Vector{BuiltinProj}; stdp_projs::Vector{BuiltinProj}
    hist_pops::Vector{Int}                 # pop indices that own a SpikeHist
    pop_by_id::Dict{String,Int}; proj_by_id::Dict{String,Int}
    ctxs::Vector{ChunkCtx}
    n::Int64                               # completed steps
    horizon::Int64                         # furthest completed step of the current timeline
    log::Vector{ParamChange}; log_cursor::Int
    auto::Vector{Snapshot}; pinned::Vector{Snapshot}
    ckpt_interval::Int; max_auto::Int
    probes::Vector{ProbeSpec}
    neurons::Int; synapses::Int; bytes::Int
    ctr_neuron_steps::Int64; ctr_syn_events::Int64
end
```
`e_rev` is a `Base.RefValue{Float64}` shared between the `BuiltinProj` and every `BuiltinProjRef` pointing at it, so a live change of `e_rev` is seen by the LIF loop without searching. All per-step code reads only concretely typed fields.

---

## §6 Component registry and loading

### 6.1 Default builtin table (registered by `default_registry()` at startup)
All params `live = true`. Columns: name, default, min, max. `hash` of a default entry = `fnv1a64(codeunits("builtin:" * id))` as 16 hex.

| id | kind / ir_kind | max_dt | params (canonical order) |
|---|---|---|---|
| bionet.lif | :lif / Neuron | 0.5 | tau_m 20.0 [1.0, 200.0]; c_m 250.0 [1.0, 10000.0]; v_rest -65.0 [-100.0, 0.0]; v_reset -70.0 [-100.0, 0.0]; v_th -50.0 [-100.0, 20.0]; t_ref 2.0 [0.0, 50.0]; i_e 0.0 [-5000.0, 5000.0] |
| bionet.poisson | :poisson / Input | 1.0 | rate 0.01 [0.0, 1.0] |
| bionet.exp_cond | :exp_cond / Synapse | 0.5 | tau_syn 5.0 [0.1, 100.0]; e_rev 0.0 [-100.0, 50.0] |
| bionet.exp_cond_stdp | :exp_cond_stdp / Synapse | 0.5 | tau_syn 5.0 [0.1, 100.0]; e_rev 0.0 [-100.0, 50.0]; tau_plus 20.0 [1.0, 200.0]; tau_minus 20.0 [1.0, 200.0]; a_plus 0.01 [0.0, 1.0]; a_minus 0.012 [0.0, 1.0]; w_min 0.0 [0.0, 100.0]; w_max 5.0 [0.0, 100.0] |

Default LIF `v_init` = `Dict("Var" => "v_rest")`.

### 6.2 LoadComponent of a builtin id
Following `bionet-ref` §5.3: (1) `kind` must match the table (else `ir_invalid`, "wrong kind"). (2) For each canonical name, find the IR `ParamDecl` with that name (else `ir_invalid`, "missing param <name>"); take `default`, `min` (null -> -Inf), `max` (null -> Inf), `live`. IR params not in the canonical list are ignored (log `ignored param <name> of <id>` to stderr); their names are stored in the entry as `extra_params::Vector{String}` (add this field to `BuiltinEntry`; empty for the default tables). (3) Each default must be finite and inside [min, max] (else `ir_invalid`). (4) LIF: the IR state named `v` must exist (else `ir_invalid`); its `init` tree is stored and must pass `eval_init` with the default params (evaluator: `Num`, `Var` of a canonical LIF param, `Neg`, `Bin` Add/Sub/Mul/Div, evaluated recursively; anything else -> `ir_invalid`, "unsupported init expression"). (5) `max_dt_ms` finite and > 0 is stored; otherwise store 0.0 (meaning "no limit", per BNSS 3.4). Replace the registry entry; respond `ComponentLoaded{id, hash = fnv16(ir_json), compile_ms}` (compile_ms = wall ms of this handler).

### 6.3 LoadComponent of any other id
1. `kind` in {Neuron, Input, Synapse} else `unsupported`.
2. Codegen path (D12) else `codegen_unavailable`.
3. Run codegen with no overrides (§6.4) -> `GeneratedModule` JSON.
4. `load_generated!(gm_name, hash, source)` (§6.5) -> `GenModule`.
5. `COMPONENT_ID == id` else `kernel_mismatch`.
6. Warm-up + allocation check (§6.6).
7. Registry entry `GenEntry(id, version, kind, ir_json, base, Dict("" => base))`; respond `ComponentLoaded{id, hash = gm.hash, compile_ms}` (wall ms for steps 2-6).

### 6.4 Codegen invocation (`loader.jl`)
```julia
function run_codegen(path::String, ir_json::String, overrides::Vector{Tuple{String,Float64}})
    args = String[]
    for (k, v) in overrides; push!(args, "--override"); push!(args, string(k, "=", repr(v))); end
    out = IOBuffer(); err = IOBuffer()
    proc = run(pipeline(ignorestatus(`$path $args`); stdin = IOBuffer(ir_json), stdout = out, stderr = err))
    ...
end
```
`repr(v)` of a Float64 prints the shortest round-trip form (`250.0`, `1.0e-5`). Exit code 0: parse the first line of stdout as JSON; require string fields `module_name` (must match `^BN_[A-Za-z0-9_]+_[0-9a-f]{16}$`), `hash` (`^[0-9a-f]{16}$`), `source`; else `codegen_error` ("malformed codegen output"). Exit 1: `codegen_error` with message `"<code>: <message>"` from `{"error":{...}}` (or the raw stdout+stderr text, truncated, if unparsable). Exit 3: `codegen_bad_input` (same message rule). Other exit codes or a spawn failure: `codegen_error` with the exit code and stderr tail. Overrides are passed in `PopSpec.params` order; the cache key is `join(["$k=$(repr(v))" for (k,v) in overrides], ",")`.

### 6.5 Hot load (`load_generated!`)
Called inside a command handler that was itself entered through `Base.invokelatest` (§11.4).
```julia
function load_generated!(name::String, hash::String, source::String)::GenModule
    sym = Symbol(name)
    if !isdefined(GeneratedHost, sym)
        Base.include_string(GeneratedHost, source, name * ".jl")     # parse/eval errors -> kernel_compile
    end
    M = Base.invokelatest(getglobal, GeneratedHost, sym)
    return Base.invokelatest(read_module_interface, M, name, hash)   # validation errors -> kernel_mismatch
end
```
`read_module_interface(M, name, hash)` reads with `getglobal` every const of §1.1 0.4 plus `init!`, `step!`, `on_pre!`, checks: all names defined (`isdefined`), `NSTATE == length(STATE_NAMES)`, `NLIVE == length(LIVE_PARAM_NAMES) == length(LIVE_PARAM_DEFAULTS) == length(LIVE_PARAM_MIN) == length(LIVE_PARAM_MAX)`, `NBAKED == length(BAKED_PARAM_NAMES)`, `NIN == length(IN_PORT_NAMES) == length(IN_PORT_TYPES)`, `NSPKOUT == length(SPIKE_OUT_PORT_NAMES)`, `NOUT == length(OUT_PORT_NAMES) == length(OUT_PORT_TYPES) == length(OUT_PORT_STATE_COLS)`, each out col in 1:NSTATE, `CONTENT_HASH == hash`, `MAX_DT > 0`. It converts tuples with comprehensions (`String[s for s in STATE_NAMES]`, `Float64[x for x in LIVE_PARAM_DEFAULTS]`; never `collect` an empty tuple) and builds `GenKernel(getglobal(M,:init!), getglobal(M,:step!), getglobal(M,:on_pre!))`. Any thrown exception other than `kernel_mismatch` checks is mapped to `kernel_compile`.

### 6.6 Warm-up and allocation check
After loading, through `Base.invokelatest(warmup_and_measure, gm)`:
- Neuron/Input module: build a 2-row `GenPop` (P = 1, params = defaults, no inputs connected) with the same constructor `build.jl` uses (`make_gen_pop(id, 1, n=2, gm, p, P=1)`), make a `ChunkCtx`, call `gen_pop_update!(pop, ctx)` 3 times (t = 0.0, dt = min(0.1, MAX_DT)), then `a = @allocated gen_pop_update!(pop, ctx)`.
- Synapse module: build a 2-row `GenProj` buffer set the same way, call `on_pre!` (through `gen_on_pre_one!(proj, ctx, 1)`) and `gen_proj_decay!(proj, ctx)` 3 times, then measure both.
- Any exception -> `kernel_runtime` (component not registered). `a > 0` -> `kernel_alloc` ("kernel allocates <a> bytes per call").

### 6.7 Build-time override modules
For a generated pop/proj whose `params` contain names in `BAKED_PARAM_NAMES` of the base module: collect `(name, value)` pairs in spec order, look up `GenEntry.modules[key]`; on miss run codegen with `--override` pairs (§6.4), `load_generated!`, warm-up (§6.6), insert. Codegen errors at Build use the codegen error codes; the message is prefixed with `"pop <id>: "` or `"proj <id>: "`.

### 6.8 World age (Julia >= 1.12)
- The server loop never calls into generated code directly. Every command handler and every Run slice is entered with `Base.invokelatest(process_command!, eng, cmd)` / `Base.invokelatest(run_slice!, eng)`. Inside, all engine code runs in the newest world, and generated functions arrive as values (`GenKernel` fields), so calls through `pop.kernel.step!(...)` are statically dispatched in the specialized method `gen_pop_update!(pop::GenPop{K}, ctx) where {K}`.
- Inside the LoadComponent / Build handlers, code that touches a module included *in the same handler* must go through `Base.invokelatest` (see 6.5, 6.6), because the handler's world predates the include.
- Never call `eval`/`include_string` anywhere else. Never call generated code from a `@generated` function or a closure created before the include.

---

## §7 Build algorithm (`build.jl`)

`build_sim(spec::NetworkSpecJ, reg::Registry; P = Threads.threadpoolsize(:default), threaded = nothing)::Sim`. Throws `BuildError(code, msg)` (code `unknown_component` | `build_failed` | `unsupported` | codegen/kernel codes from 6.7). `threaded === nothing` means `P > 1 && total neurons >= 4096 && get(ENV, "BIONET_FORCE_SERIAL", "") != "1"`.

### 7.1 Validation order (first failure wins; messages lowercase, name the offending id and value)
1. `dt`: finite and > 0, else `build_failed` ("invalid dt").
2. Ids: pop ids unique among pops; proj ids unique among projs (`build_failed`, "duplicate id").
3. For each pop (spec order): component in registry (else `unknown_component`); builtin: kind must be `:lif` or `:poisson` (synapse id -> `build_failed`, "wrong role"); generated: `ir_kind` in (Neuron, Input) and D11 pop rules; `size >= 1` (else `build_failed`, "empty pop"); `dt <= max_dt` when `max_dt > 0` (builtin) / `dt <= MAX_DT` (generated) else `build_failed` ("dt exceeds max_dt").
4. Pop params: start from defaults; overrides in spec order; duplicate name -> `build_failed`; builtin: a name that is not canonical but is in the entry's `extra_params` is ignored (stderr warning), any other non-canonical name -> `build_failed` ("unknown param"); canonical names: value finite and in [min, max] (else `build_failed`, "param out of range"), then BNSS 3.5 semantic rules (tau_m > 0, c_m > 0, t_ref >= 0, v_reset < v_th, rate >= 0); generated: live name -> range check; baked name -> override module (6.7); else `build_failed` "unknown param". LIF: `v0 = eval_init(v_init, par)`. Compute derived constants (§8.2) with `bn_exp` domain checks (ExpDomainError -> `build_failed`, "exp domain").
5. For each proj (spec order): synapse in registry (else `unknown_component`); pre and post pops exist (`build_failed`, "pop not found"); builtin synapse kind must be `:exp_cond`/`:exp_cond_stdp` (a `:lif`/`:poisson` id -> `build_failed`, "wrong role"); generated: `ir_kind == Synapse` + D11 synapse rules; D2 family rule; generated port rule: post module has an In port named `OUT_PORT_NAMES[1]` with type `OUT_PORT_TYPES[1]` (else `build_failed`, "port mismatch: ..."); pre pop can emit spikes (generated pre needs `NSPKOUT >= 1`); `dt <= max_dt`; params as in step 4 (builtin semantic rules: tau_syn > 0, tau_plus > 0, tau_minus > 0, a_plus >= 0, a_minus >= 0, w_min <= w_max); D4 weight rule for generated; builtin weight: finite and >= 0, and for STDP `w_min <= weight <= w_max` (else `build_failed`, "invalid weight").
6. Delay: `x = delay_ms / dt` must be finite and `0 < x < 2^62`; `d = round_ties_away(x)`; `d < 1` -> `build_failed` ("delay too short"); `d > 2^20` -> `build_failed` ("invalid delay").
7. Memory estimate before allocating: `est = Σ pops (n × 64) + Σ builtin projs (n_post × (d+1) × 8 + n_post × 8) + Σ gen projs (n_post × (NSTATE+1) × 8) + Σ hist (n × (dmax+1) × 4)`; synapse arrays are added after connectivity (per synapse 4 + 8 bytes builtin, 4 bytes generated, plus part_ptr). If `est > max_bytes` where `max_bytes = parse(Int, get(ENV, "BIONET_MAX_BYTES", "8589934592"))` -> `build_failed` ("network too large: <est> bytes"). Re-check after connectivity, before allocating synapse arrays.
8. Connectivity (§7.3) per projection, spec order; errors: OneToOne size mismatch, FixedProb p not in [0,1], FixedInDegree K > available -> `build_failed`; total synapses of a projection > 2^32 - 2 -> `build_failed`.

### 7.2 Allocation
- Chunk bounds for any population of size n: `lo[k] = div((k-1)*n, P) + 1`, `hi[k] = div(k*n, P)`, k = 1..P (empty chunks allowed).
- LifPop: `v = fill(v0, n)`, `refr = zeros(UInt32, n)`, `i_syn = zeros(n)`, `cspk[k] = Vector{Int32}(undef, hi[k]-lo[k]+1)`, `ccnt = zeros(Int, P)`, `spikes = SpikeList(Vector{Int32}(undef, n), 0)`.
- PoissonPop: `key = stream_key(seed, "pop:" * id)`, chunk buffers as above.
- GenPop: per shard k with `r = hi[k]-lo[k]+1`: `S[k] = zeros(r, NSTATE)`, `R[k] = zeros(Int32, r)`, `X[k] = zeros(r, NIN)`, `SPK[k] = zeros(Int32, r, NSPKOUT)`, `NSPK[k] = zeros(Int, NSPKOUT)`; then `kernel.init!(S[k], R[k], p)` for every shard (through the specialized helper `gen_init!(pop)`).
- BuiltinProj: `ring = zeros(n_post, d+1)`, `g = zeros(n_post)`, `w = fill(weight, S)`; STDP: CSC (§7.3), `x_pre = zeros(n_pre)`, `y_post = zeros(n_post)`, `post_spikes` = post pop's SpikeList. Non-STDP: empty STDP vectors and `post_spikes = SpikeList(Int32[], 0)`.
- GenProj: shards follow the post pop's bounds: `G[k] = zeros(r, NSTATE)`, `R[k] = zeros(Int32, r)`, `X[k] = zeros(r, 0)`, `SPK[k] = zeros(Int32, r, 0)`, `NSPK[k] = Int[]`; `init!` per shard; `out_col = OUT_PORT_STATE_COLS[1]`. The post GenPop gets `in_src` entry `(x_col, proj.G, out_col)` where `x_col` = index of the matching In port; entries are appended in projection spec order.
- SpikeHist: for every pop that is the pre pop of ≥1 GenProj: `D = 1 + max d` over those projections; `buf = zeros(Int32, n, D)`, `cnt = zeros(Int32, D)`, `step = fill(-1, D)`. GenProj `pre_hist` references it.
- LifPop `inc`: for each BuiltinProj with `post == pop` in spec order: `BuiltinProjRef(proj.g, proj.e_rev)`.
- `ctxs[k] = ChunkCtx(k, P, 0, 0.0, dt, false, 0, 0, ntuple(_ -> 0, 12))`.
- `n = 0`, `horizon = 0`, `log = ParamChange[]`, `log_cursor = 1`, `ckpt_interval = 1000`, `max_auto` per §10.2, then take the step-0 auto snapshot.
- `bytes` = Σ over every array allocated above of `sizeof(array)`; `neurons` = Σ pop sizes; `synapses` = Σ `length(targets)`.

### 7.3 Connectivity (`connect.jl`) = BNSS-1 3.6 exactly
Key: `key = stream_key(seed, "proj:" * proj.id)`. All counters are UInt64 with 0-based `i`, `j`. `same = (pre pop id == post pop id)`.
- AllToAll: rows i = 0..N_pre-1, posts j ascending, skipping `same && i == j`.
- OneToOne: `N_pre == N_post` else error; row i = [i].
- FixedProb(p): two passes. Pass 1 (count): for each row i, `cnt[i] = #{ j : u53(sm64_at(key, UInt64(i)*UInt64(N_post) + UInt64(j))) < p && !(same && i == j) }`. Pass 2 (fill) with the same predicate into `targets[row_ptr[i]...]`. Both passes may run rows in parallel with `Threads.@threads :static for i in ...` (each row is independent and written to its own slice, so the result is identical for any thread count). Cost is O(N_pre × N_post) draws (10^10 for 10^5 × 10^5: tens of seconds); document, do not "optimize" with geometric skipping (breaks BNSS).
- FixedInDegree(K): `available = N_pre - (same ? 1 : 0)`; K <= available else error. Per post j ascending: `a = 0`, chosen count 0; loop: `x = sm64_at(key, (UInt64(j) << 32) | UInt64(a))`; `a += 1`; `c = uniform_index(x, UInt32(N_pre))`; reject if `same && c == j` or `stamp[c+1] == j+1` (stamp: `Vector{Int64}` of length N_pre, initially 0; a membership test equivalent to "c in chosen"); else `stamp[c+1] = j+1`, record pair (c, j), count += 1; stop at K. Then counting-sort the pairs by pre (stable, iterating j ascending), which yields CSR rows with posts ascending = canonical (pre, post) order.
- CSR: `row_ptr[i+1]` 1-based start of row i (`row_ptr[1] = 1`, `row_ptr[N_pre+1] = S+1`), `targets` 1-based post (Int32).
- STDP CSC: counting sort of synapse ids by target, iterating s = 1..S ascending: `col_ptr` (N_post+1, 1-based), `col_syn` (synapse ids, ascending within each column), `sources[s]` = pre (1-based Int32).

### 7.4 `part_ptr` (both projection types)
`part_ptr` is `(P+1) × N_pre`, 1-based synapse offsets. For row i (1-based): `part_ptr[k, i] = searchsortedfirst(view(targets, row_ptr[i]:row_ptr[i+1]-1), post_lo[k]) + row_ptr[i] - 1` for k = 1..P, and `part_ptr[P+1, i] = row_ptr[i+1]`. Chunk k owns synapses `part_ptr[k,i] : part_ptr[k+1,i]-1` of row i, exactly those with target in `post_lo[k]:post_hi[k]` (requires ascending targets per row).

---

## §8 The step algorithm (`step.jl`)

Notation: `n = sim.n` (BNSS 0-based index of the step being computed), `t = n*dt`. `sim_step!(sim)` performs exactly one BNSS step and returns `nothing`. Pops and projections always go in spec order; neurons in ascending index order.

### 8.1 Top level
```
function sim_step!(sim::Sim)
    n = sim.n
    apply_pending_log!(sim)                                  # S0 (§10.3), recomputes derived constants of touched owners
    for c in sim.ctxs: c.n = n; c.t = n * sim.dt; c.nonfinite = false; c.bad_owner = 0; c.syn_events = 0
    region1!(sim)                                            # S1 + S2 + S3, per chunk (§8.3)
    for pop in sim.pops: merge_spikes!(pop, sim)             # serial; builds pop.spikes for step n (§8.4)
    check_nonfinite!(sim)                                    # throws NonFiniteError (§8.6)
    isempty(sim.builtin_projs) || region2!(sim)              # S4 per chunk (§8.5)
    for q in sim.stdp_projs: stdp_step!(q)                   # S5, serial (§8.5)
    for pi in sim.hist_pops: write_hist!(sim.pops[pi], n)    # spike history for generated delivery
    sim.n = n + 1; sim.horizon = max(sim.horizon, sim.n)
    sim.ctr_neuron_steps += sim.neurons; sim.ctr_syn_events += Σ c.syn_events
    return nothing
end
region1!(sim) = sim.threaded ? region1_threaded!(sim) : (for c in sim.ctxs; region1_chunk!(sim, c); end)
function region1_threaded!(sim)
    Threads.@threads :static for k in 1:sim.P
        region1_chunk!(sim, sim.ctxs[k])
    end
end
function region1_chunk!(sim, ctx)
    for q in sim.projs; deliver_chunk!(q, ctx); end          # S1
    for p in sim.pops;  update_chunk!(p, ctx);  end          # S2
    for q in sim.projs; decay_chunk!(q, ctx);   end          # S3
end
```
`region2!` mirrors `region1!` with `deposit_chunk!(q, ctx)` over `sim.builtin_projs`. RULE: every dynamically dispatched call (`deliver_chunk!`, `update_chunk!`, `decay_chunk!`, `merge_spikes!`, `write_hist!`) passes only heap references (pop/proj/ctx/sim objects), never an isbits value: dynamic dispatch boxes isbits arguments and allocates (the planner measured 16 bytes per boxed Float64 per call, and 0 bytes with only references).

### 8.2 Derived constants (BNSS 3.5, recomputed at build and when a param of that owner changes)
- LIF: `p_m = bn_exp(-(dt / tau_m))`, `rm = tau_m / c_m`, `n_ref = UInt32(round_ties_away(t_ref / dt))`.
- Poisson: `p_spike = 1.0 - bn_exp(-(rate * dt))`.
- exp_cond(_stdp): `p_syn = bn_exp(-(dt / tau_syn))`, `e_rev[] = par[2]`; STDP: `p_plus = bn_exp(-(dt / tau_plus))`, `p_minus = bn_exp(-(dt / tau_minus))`.

### 8.3 Region 1 kernels (chunk k; `lo:hi` = the chunk of the relevant pop)
S1 `deliver_chunk!`:
- `BuiltinProj`: `slot = n % D`; for j in post_lo[k]:post_hi[k]: `g[j] = g[j] + ring[j, slot+1]; ring[j, slot+1] = 0.0`.
- `GenProj`: `src = n - d`; if `src >= 0`: `q = src % pre_hist.D`; assert `pre_hist.step[q+1] == src` (else throw `ErrorException("internal: spike history slot mismatch")`); for m in 1:cnt[q+1] (ascending pre i = `buf[m, q+1]`): for s in `part_ptr[k,i] : part_ptr[k+1,i]-1`: `j = targets[s]`; `kernel.on_pre!(G[k], R[k], p, X[k], Int(j) - post_lo[k] + 1, ctx.t, ctx.dt)`; `ctx.syn_events += 1`.

S2 `update_chunk!`:
- `LifPop` (BNSS S2 verbatim per j in lo:hi):
  ```
  vj = v[j]; isyn = 0.0
  for r in inc: isyn = isyn + r.g[j] * (r.e_rev[] - vj)
  i_syn[j] = isyn
  if refr[j] > 0: refr[j] -= 1; v[j] = v_reset
  else:
      i_tot = isyn + i_e; v_inf = v_rest + i_tot * rm
      vn = v_inf + (vj - v_inf) * p_m
      if vn >= v_th: vn = v_reset; refr[j] = n_ref; cspk[k][cnt += 1] = j
      v[j] = vn; isfinite(vn) || (ctx.nonfinite = true; ctx.bad_owner = pop.index)
  ccnt[k] = cnt
  ```
  (`for r in inc` iterates a `Vector{BuiltinProjRef}`: concrete, no dispatch. No `@simd`, no `muladd`.)
- `PoissonPop`: for j in lo:hi: `x = sm64_at(key, UInt64(n) * UInt64(N) + UInt64(j - 1))`; if `u53(x) < p_spike`: record j. `ccnt[k] = cnt`.
- `GenPop` (`gen_pop_update!`): shard k: `fill!(X[k], 0.0)`; for `(col, Gs, ocol)` in `in_src`: for r in 1:rows: `X[k][r, col] += Gs[k][r, ocol]`; then `kernel.step!(S[k], R[k], p, X[k], SPK[k], NSPK[k], ctx.t, ctx.dt)`; then non-finite scan of `S[k]` (any non-finite -> flag, bad_owner = pop.index).

S3 `decay_chunk!`:
- `BuiltinProj`: for j in post chunk: `g[j] = g[j] * p_syn`.
- `GenProj` (`gen_proj_decay!`): `kernel.step!(G[k], R[k], p, X[k], SPK[k], NSPK[k], ctx.t, ctx.dt)`; non-finite scan of `G[k]` (bad_owner = -proj.index).

### 8.4 Merge (serial, `merge_spikes!`)
- LifPop/PoissonPop: concatenate `cspk[k][1:ccnt[k]]` for k = 1..P into `spikes.idx`, set `spikes.n` (ascending because chunks are ascending contiguous ranges).
- GenPop: for k = 1..P, if `NSPKOUT >= 1`: append `Int32(lo[k] - 1) + SPK[k][m, 1]` for m in 1:NSPK[k][1].

### 8.5 Region 2 and plasticity
S4 `deposit_chunk!(q::BuiltinProj, ctx)`: `slot = (n + d) % D`; for m in 1:pre_spikes.n (ascending i): for s in `part_ptr[k,i] : part_ptr[k+1,i]-1`: `j = targets[s]; ring[j, slot+1] = ring[j, slot+1] + w[s]`; `ctx.syn_events += (part range length)`. (Per (slot, j) the summation order is pre ascending then CSR order, as BNSS requires, independent of P.)
S5 `stdp_step!(q)` (serial, BNSS S5 a-d verbatim): a) `x_pre .*= p_plus` as an explicit loop `x_pre[i] = x_pre[i] * p_plus`, same for `y_post` with `p_minus`; b) for each spiking pre i (pre_spikes, ascending): for s in row i: `w[s] = bn_clamp(w[s] - a_minus * y_post[targets[s]], w_min, w_max)`; c) for each spiking post j (post_spikes, ascending): for e in col_ptr[j]:col_ptr[j+1]-1: `s = col_syn[e]`; `w[s] = bn_clamp(w[s] + a_plus * x_pre[sources[s]], w_min, w_max)`; d) `x_pre[i] += 1.0` for spiking pre, `y_post[j] += 1.0` for spiking post.
`write_hist!(pop, n)`: `q = n % D`; copy `spikes.idx[1:spikes.n]` into `buf[:, q+1]`; `cnt[q+1] = spikes.n`; `step[q+1] = n`.

### 8.6 Non-finite check
`check_nonfinite!`: if any `ctx.nonfinite`, take the first such ctx in chunk order and `throw(NonFiniteError(owner_id, n))` after setting `sim.n = n + 1` (the state is now the broken step n). The engine layer rolls back (§10.5). Builtin synapse state cannot become non-finite with validated params, so only LIF `v`, generated `S` and `G` are scanned.

### 8.7 Engine layer around a step (`server.jl`)
`advance!(eng)`: `t0 = time_ns()`; `sim_step!(sim)` inside `try`; on exception -> §10.5 rollback + Error; else `eng.win_step_ns += time_ns() - t0`; `sample_probes!(sim)`; `write_frame(eng.out, sim, false)`; `maybe_auto_snapshot!(sim)`; window counters (steps, syn events, neuron steps).

---

## §9 Threading and determinism

- P chunks per pop, fixed at Build. Region 1 and region 2 are `Threads.@threads :static for k in 1:P` loops (two parallel regions per step, one if there are no builtin projections). Everything else (merge, non-finite check, STDP, history, probes, frames) is serial on the main task.
- Every write inside a region goes to data owned by chunk k: post-neuron ranges `post_lo[k]:post_hi[k]` (g, ring, G shards, X shards) or pop ranges `lo[k]:hi[k]` (v, refr, i_syn, S/R/SPK shards, cspk[k]). Reads of other chunks' data are only of data finished in a previous region or step (spike lists, histories). So there are no races and no locks.
- Determinism: every floating-point value is computed by the same operations in the same order regardless of P: elementwise updates are per-neuron; the only accumulations are (a) LIF `i_syn` over incoming projections in spec order (per neuron), (b) ring deposits per (slot, j) in pre-ascending, CSR order (each chunk iterates all spiking pres in order but only its own targets), (c) generated `X` gathers per neuron in spec order, (d) `on_pre!` calls per post neuron in (pre ascending, CSR) order. No reduction crosses neurons. Counter-based RNG depends only on (key, n, j). Hence results are bit-identical for every P and for serial vs threaded execution (stronger than the contract's "same thread count"), and `test_threads.jl` asserts it.
- Forbidden in `step.jl`, `connect.jl`, builtin kernels: `@simd`, `@fastmath`, `muladd`, `fma`, `sum`/`mapreduce` over state, `Threads.@spawn`, atomics on floats, library `exp` in builtin math. (Generated modules use `@simd` on elementwise loops: allowed, no reductions.)
- Allocation: the serial path performs zero allocations per step. Each `@threads` invocation allocates task objects (measured 448 B at 1 thread, 2976 B at 8 threads); the threaded path is bounded by `2 × (1024 + 512 × P)` bytes per step. `region1_threaded!` is a separate function so the closure exists only in the threaded path.
- The main task runs on the interactive thread when Julia starts with `-t N` (N >= 2 gives `threadpoolsize(:interactive) == 1`); `@threads :static` from it runs on the default pool threads (verified on dn1). While the main task waits in `@threads`, the socket reader task (same interactive thread) can run.
- Tiny networks: `threaded` defaults to false below 4096 neurons (thread spawn overhead dominates). Tests force `threaded = true` to cover the path.

---

## §10 Checkpoint, parameter log, Seek, rollback (`checkpoint.jl`, `params.jl`)

### 10.1 Snapshot contents (in memory, deep copies)
`step = sim.n`, `log_len = sim.log_cursor - 1`, `pinned`; per pop (spec order): LifPop `(par, v, refr, i_syn)`; PoissonPop `(par,)`; GenPop `(p, S shards, R shards)`; per proj: BuiltinProj `(par, g, ring, w, x_pre, y_post)`; GenProj `(p, G shards, R shards)`; per hist pop: `(buf, cnt, step)`. Not stored: connectivity, part_ptr, X/SPK scratch, chunk buffers, last-step spike lists, probes. `restore!(sim, snap)` copies every array back in place (`copyto!`, no reallocation, so all shared references stay valid), sets `sim.n = snap.step`, `sim.log_cursor = snap.log_len + 1`, recomputes all derived constants, sets every `spikes.n = 0`.

### 10.2 Policy
- Auto: after each completed step with `sim.n % ckpt_interval == 0` and no auto snapshot with that step exists, take one (also step 0 at Build). `ckpt_interval` starts at 1000. `max_auto = clamp(div(2^31, snapshot_size_bytes), 2, 64)`. When `length(auto) > max_auto`: keep the step-0 snapshot and those with `step % (2*ckpt_interval) == 0`, then `ckpt_interval *= 2`.
- Pinned: `Checkpoint` command takes one at the current `sim.n` (pinned = true), at most 16 kept (oldest dropped).
- Base for Seek/rollback to target T: the snapshot (auto or pinned) with the largest `step <= T`; if `sim.n <= T` and `sim.n >= that step`, the current state is the base (no restore).

### 10.3 Parameter log
- `SetParam` validated (§13.2), then `maybe_branch!(sim)`, then `apply_pending_log!(sim)`, then applied immediately (between steps) and appended as `ParamChange(sim.n, kind, target, idx, value)`; `log_cursor = length(log) + 1`.
- `apply_pending_log!(sim)` (start of every `sim_step!`, and before applying a new SetParam): while `log_cursor <= length(log) && log[log_cursor].step == sim.n`: apply that entry (set value, recompute derived constants of its owner), `log_cursor += 1`. Allocation-free.
- `maybe_branch!(sim)` (called by Run, Step, SetParam; NOT by Seek, Probe, Checkpoint): if `sim.n < sim.horizon` or any log entry has `step > sim.n`: delete log entries with `step > sim.n` (they are at the tail since the log is sorted by step), delete auto and pinned snapshots with `step > sim.n`, set `sim.horizon = sim.n`. Entries with `step == sim.n` stay and will be applied at the next step (they were set at this point in the original timeline).

### 10.4 Seek{T}
1. If not built: `not_built`. If `T == sim.n`: emit the Seek Frame (no state change).
2. Choose base (10.2). If base is a snapshot: `restore!`.
3. Replay: `while sim.n < T: sim_step!(sim)` (applies log entries via S0; no Frames, no Stats, no probes); after each replayed step with `sim.n > old_horizon`, apply the auto snapshot policy (new territory only).
4. Emit `Frame{step:T, t_ms:T*dt, spikes:[], probes:<current>}`. Running state becomes paused.
5. Any exception during replay -> `Error{code:"seek_failed"}`, then rollback to the last good step (10.5 with target = sim.n - 1 for a NonFiniteError, else sim.n). Limit: `T - base.step > 100_000_000` -> `seek_failed` ("seek too far").
Result: the state equals the original timeline at completed step T, with all log entries of step < T applied and those of step == T pending.

### 10.5 Rollback after a failed step
When `sim_step!` throws during Step/Run (kernel exception: the step was partially applied; NonFiniteError: the step completed with bad values): `target = n` (the last good completed step = value of `sim.n` before the failed call). Restore the base snapshot <= target and replay to target (as 10.4 step 2-3, no Frame). Pause. Emit `Error{code, message}` (`kernel_runtime` with the root exception message, or `nonfinite_state` with "non-finite value in <owner id> at step <n>"). The Frames of steps before the failure have already been sent.

---

## §11 Server (`server.jl`, `src/main.jl`)

### 11.1 Process start (`main(args)::Int`)
1. Parse args: `--port N` (default 0), `--ignore-stdin-eof` (for manual runs). Unknown args: print usage to stderr, return 2.
2. `server = Sockets.listen(Sockets.IPv4("127.0.0.1"), port)`; `_, p = Sockets.getsockname(server)` (p is UInt16; print `Int(p)`).
3. `println(stdout, "LISTENING ", Int(p)); flush(stdout)`; then `redirect_stdout(stderr)` inside `try ... catch end` (any later accidental print goes to stderr).
4. Unless `--ignore-stdin-eof`: `@async` stdin watcher: `try; while !eof(stdin); readavailable(stdin); end; catch; end; exit(0)`.
5. `sock = accept(server)`; `close(server)`; `Sockets.nagle(sock, false)`.
6. `ch = Channel{String}(typemax(Int))`; `@async` reader: `try; while !eof(sock); line = readline(sock); put!(ch, line); end; catch; end; put!(ch, "\0EOF")`.
7. `eng = Engine(sock)`; `run_loop!(eng, ch)`; `return 0`.

### 11.2 `Engine` state
```julia
mutable struct Engine
    io::IO                    # socket (or IOBuffer in tests)
    out::IOBuffer             # pending output, flushed with write(io, take!(out)) + flush(io)
    hello::Bool
    reg::Registry
    sim::Union{Nothing,Sim}
    running::Bool; speed::Float64; pace_wall0::UInt64; pace_n0::Int64
    pending::Vector{Any}      # decoded commands (Cmd or ProtoError) not yet processed
    win_t0::UInt64; win_steps::Int64; win_step_ns::Int64; win_neuron_steps::Int64; win_syn_events::Int64
    shutdown::Bool
end
```

### 11.3 Main loop
```
while !eng.shutdown
    drain: while isready(ch): push!(eng.pending, decode_or_error(take!(ch)))   ("\0EOF" -> exit(0))
    if !isempty(eng.pending): cmd = popfirst!(eng.pending); Base.invokelatest(process_command!, eng, cmd); flush_out!(eng); continue
    if eng.running: Base.invokelatest(run_slice!, eng); flush_out!(eng); yield(); continue
    line = take!(ch)            # blocks while idle
    push!(eng.pending, decode_or_error(line))
end
```
`decode_or_error` skips empty lines (`strip(line) == ""` -> nothing pushed) and strips a trailing `\r`. Socket write failure (`IOError`, `Base.IOError`, `EOFError`) anywhere -> `exit(0)`.

### 11.4 `process_command!(eng, cmd)` 
Wraps every handler in `try/catch`: `ProtoError`/`BuildError`/`EngineError` -> `write_error(code, msg)`; anything else -> `internal`. Before Hello only `HelloCmd` is accepted. Handlers follow §3.3; when a Step fails (§10.5) the Error is its last output (no Stats). Step runs in slices of 10 ms wall: after each slice, flush output, drain the channel into `pending`; if `pending` contains a `ShutdownCmd`, stop the Step early (leave the `ShutdownCmd` in place; no further Frames or Stats). A pending `PauseCmd` does NOT interrupt a Step: it is processed after the Step finishes (the host expects every Frame up to k+n). Step frames are emitted per step as they are computed.

### 11.5 Run pacing and Stats
- `Run{speed}`: `maybe_branch!`; `running = true`; `pace_wall0 = time_ns()`; `pace_n0 = sim.n`; start a Stats window if none is open.
- `run_slice!`: `deadline = time_ns() + 10_000_000`. If `speed == 0`: `advance!` until the deadline. Else: `target = pace_n0 + floor(Int64, (time_ns() - pace_wall0) / 1e6 * speed / dt)`; if `target - sim.n > ceil(200 * speed / dt)` (more than 200 ms wall behind): re-anchor `pace_wall0 = time_ns(); pace_n0 = sim.n; target = sim.n`; `advance!` while `sim.n < target` and before the deadline; if no step was due, wait `timedwait(() -> isready(ch), 0.002; pollint = 0.001)` (Julia requires `pollint >= 0.001`; a smaller value throws `ArgumentError` and kills the engine).
- Stats window: emitted every 1 s of wall time while running, after each Step command, and on Pause if the window has ≥1 step. Values: `ns_per_neuron_step = win_step_ns / max(1, win_neuron_steps)`; `ns_per_syn_event = win_syn_events == 0 ? 0.0 : win_step_ns / win_syn_events`; `realtime_factor = (win_steps * dt) / max(1e-9, wall_ms_since_window_start)`. Reset the window after each Stats.

### 11.6 Frame writer
`write_frame(io, sim, seek)`: `{"Frame":{"step":<sim.n>,"t_ms":<sim.n * dt>,"spikes":[...],"probes":[...]}}`. `t_ms` is computed as `Float64(sim.n) * sim.dt`. Spikes: unless `seek`, for each pop in spec order with `spikes.n > 0`: `["<id>",[j0,...]]` with `j0 = idx - 1`. Probes: for each probe in insertion order: `["<pop>.<state>",[v1,...]]` with Float32 values sampled after the step (`sample_probes!`). Writes go straight into `eng.out` (no intermediate strings).

---

## §12 Compile-latency tactics

1. Everything hot lives in the precompiled package; `eval`/`include_string` happen only for generated modules at LoadComponent/Build.
2. `src/precompile.jl` runs a workload at package top level, only during precompilation:
   ```julia
   if ccall(:jl_generating_output, Cint, ()) == 1
       let
           ccall(:jl_tag_newly_inferred_enable, Cvoid, ())
           try
               _precompile_workload()
           finally
               ccall(:jl_tag_newly_inferred_disable, Cvoid, ())
           end
       end
   end
   ```
   (`jl_tag_newly_inferred_enable/disable` is what PrecompileTools uses internally; verified present in 1.13.3. It caches runtime-dispatched callees too.) `_precompile_workload()`: create `Engine(IOBuffer())`, feed lines through `handle_line!`: Hello; LoadComponent of `bionet.lif` with the default IR JSON; Build of a 3-pop network (Poisson 50 -> LIF 40 via exp_cond FixedProb 0.2; LIF -> LIF exp_cond_stdp FixedInDegree 5; LIF -> LIF exp_cond AllToAll); Probe `v` and `i_syn`; Step 20; SetParam; Checkpoint; Step 5; Seek 3; Seek 25; a bad JSON line; Pause; also `build_sim` with `P = 2, threaded = true` and 3 steps (compiles the threaded closures); `state_hash`, `snapshot_bytes`; `parse_json`/`json_string` round trip of the G2 Build line. It must not create modules, open sockets, spawn processes or touch `GeneratedHost`.
3. Explicit `precompile(...)` statements for anything `--trace-compile=stderr` still shows during the latency measurement (§16.4) after a first Step; add them to `precompile.jl`.
4. Generated code: warm-up at load (§6.6) compiles `gen_pop_update!`/`gen_proj_decay!`/`deliver_chunk!` for the new kernel type before the first Step.
5. `@nospecialize` on the JSON-tree arguments of `decode_*` functions and `read_module_interface` (generic code, not hot).
6. Launch flags: `--startup-file=no` (host already passes it). Do not use `--compile=min` or `-O0`.
7. First package load precompiles (can take 1-2 min on dn1); `tools/dn1.sh instantiate` precompiles once; the host's 120 s startup timeout covers a cold start.

---

## §13 Error handling

### 13.1 Error codes (exhaustive)
`bad_json`, `bad_command`, `unknown_command`, `protocol_mismatch`, `not_built`, `unknown_component`, `unsupported`, `ir_invalid`, `codegen_unavailable`, `codegen_error`, `codegen_bad_input`, `kernel_compile`, `kernel_mismatch`, `kernel_alloc`, `kernel_runtime`, `nonfinite_state`, `build_failed`, `unknown_pop`, `unknown_param`, `param_not_live`, `param_out_of_range`, `unknown_state`, `bad_neuron_index`, `probe_too_large`, `bad_value`, `seek_failed`, `internal`.

### 13.2 SetParam validation
Target lookup: `pop_by_id` then `proj_by_id`, else `unknown_pop`. Name: canonical/live list of that owner, else `unknown_param` (a baked name of a generated module -> `param_not_live`). `live == false` -> `param_not_live`. Value finite, in [min, max] -> else `param_out_of_range`. Builtin semantic rules (BNSS 3.5, using the other current values, e.g. `v_reset < v_th`, `w_min <= w_max`) and `bn_exp` domain of the new derived constant -> `bad_value`.

### 13.3 Exceptions in kernels
- Generated code may throw (`DomainError` from `log`/`sqrt` of a negative number, `BoundsError`, `DimensionMismatch`). Inside a region, `@threads` wraps it in `TaskFailedException`/`CompositeException`: unwrap with `root_exception(e)` (loop: `CompositeException` -> first element; `TaskFailedException` -> `e.task.exception`; stop otherwise).
- Handling: §10.5 rollback, then `Error{kernel_runtime}`; the process continues. A kernel that never returns cannot be caught (the host watchdog kills the process); this is documented, not handled.
- At LoadComponent, exceptions during include/validation/warm-up map to `kernel_compile` / `kernel_mismatch` / `kernel_runtime` / `kernel_alloc`, and the component is not registered.

---

## §14 State hash and checkpoint byte format (`hash.jl`, `checkpoint.jl`)

### 14.1 `state_hash(sim)::UInt64`
FNV-1a 64 over (all little-endian, f64 as `reinterpret(UInt64, x)`): exactly BNSS-1 3.9 for builtins, extended in place for generated parts:
1. `sim.n` as u64.
2. Pops in spec order: LifPop: `v[1:N]` (8 bytes each) then `refr[1:N]` (u32); PoissonPop: nothing; GenPop: for each state column c = 1..NSTATE, for each shard k = 1..P, `S[k][:, c]` (logical column-major order of the full N × NSTATE matrix), then all `R` shards concatenated (Int32 bits as u32).
3. Projections in spec order: BuiltinProj: `g[1:N_post]`, then `ring` in linear (column-major = slot-major) order, then `w[1:S]`; STDP also `x_pre`, then `y_post`. GenProj: `G` logical column-major as for GenPop, then `R`.
4. For each pop in `hist_pops` (spec order): `D` as u32, then for q = 0..D-1: `step[q+1]` as i64, `cnt[q+1]` as u32, then the `cnt` indices as u32 0-based.
For networks with only builtin components, items 2-3 reduce to BNSS 3.9 and item 4 is empty, so the hash equals `bionet-ref`'s `state_hash()`. Implement with a small streaming hasher (`mutable struct Fnv; h::UInt64; end`, `feed!(f, x::UInt64)` writes 8 bytes LE, `feed!(f, x::UInt32)` 4 bytes) without allocating.

### 14.2 `spikes_hash(record)::UInt64`
BNSS 3.10 over `(step::UInt64, pop::UInt32, neuron::UInt32)` with 0-based values (test helper; the engine itself does not keep a record).

### 14.3 `snapshot_bytes(sim)::Vector{UInt8}` (engine-specific, not cross-engine)
```
magic  b"BNJCK001" (8 bytes)
u64 fingerprint      FNV-1a 64 over: dt bits, seed, for each pop: size u32 + kind tag u8 (0 LIF, 1 Poisson, 2 Gen), for each proj: pre u32, post u32, d u32, kind tag u8 (0 exp_cond, 1 stdp, 2 gen), every row_ptr entry as u64, every target as u32
u64 step, u64 log_len
u32 n_pops; per pop: u8 kind; farr params; LIF: farr v, uarr refr, farr i_syn; Gen: u32 n_shards, per shard: u32 rows, u32 cols, rows*cols f64 (column-major), iarr R
u32 n_projs; per proj: u8 kind; farr params; builtin: farr g, farr ring (linear), farr w, u8 has_stdp, if 1: farr x_pre, farr y_post; gen: shards as for Gen pops
u32 n_hists; per hist: u32 pop index (0-based), u32 D, u32 rows, D*rows i32 buf (column-major), D × u32 cnt, D × i64 step
farr = u32 len + len × f64 bits; uarr = u32 len + len × u32; iarr = u32 len + len × i32
```
Used by tests (byte-equality after replay) and for `max_auto` sizing. `restore_bytes!` is NOT implemented (in-memory snapshots only).

---

## §15 Tests

Run with `tools/dn1.sh test [stems...]` (§18). `runtests.jl` wraps each file in `@testset "<stem>"`. Shared helpers in `common.jl`:
- `spec_json(dt, seed, pops, projs)` builds the Build JSON (pops: `(id, size, comp, params::Vector{Pair})`, projs: `(id, pre, post, syn, conn, weight, delay, params)`, conn as Julia values `:all`, `:one`, `(:prob, p)`, `(:indeg, k)`), then `decode_command` -> `BuildCmd.spec`.
- `build(specargs...; P = 1, threaded = false)` = `build_sim(spec, default_registry(); P, threaded)`.
- `run_record!(sim, steps)` -> `Vector{NTuple{3,Int}}` of `(n, pop_index0, j0)` appended after each `sim_step!` from each pop's `spikes`.
- Network builders exactly as in refengine §6: `G1()`, `G2()`, `N1(; wI = 4.0, ext_rate = 0.02)`, `T0(; kw...)`, `S1net(; e_rev = 0.0)`, `S3net()`.
- Golden module fixtures (§15.10) and `write_fake_codegen(dir; mode)` (§15.10).

All numbers below marked "bits" are compared with `===`/`reinterpret(UInt64, x) == ...`; hashes with `==`.

### 15.1 `test_json.jl`
- Round trip: every Command example of §3.1 parses; `json_string(parse_json(s))` re-parses to an equal tree.
- Numbers: `1` -> Int64 1; `-0.5`; `1e-5` -> 1.0e-5; `1.5E+3` -> 1500.0; `18446744073709551615` -> `typemax(UInt64)`; `-0` -> Int64 0; `0.1` -> 0.1.
- Strings: `"a\"b\\c\n"`; `"é"` -> `"é"`; `"😀"` -> `"😀"`; raw UTF-8 passes through.
- Errors (JSONError): `{not json`, `[1,]`, `01`, `NaN`, `"\ud800"`, `"a` (unterminated), `{"a":1} x`, 300 nested `[`.
- Writer: `json_string(Dict("b"=>1,"a"=>[true,nothing,1.5f0]))` == `{"a":[true,null,1.5],"b":1}`; `json_string("x\ny\u0001")` == `"x\ny\u0001"` with the escapes `\n` and `\u0001` (i.e. the 13-char string `"x\\ny\\u0001"` quoted); `json_string(NaN)` throws `ArgumentError`.

### 15.2 `test_bnss.jl` (refengine R1-R6 in Julia)
- `sm64_at(0, 0..3)` = `0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F, 0xF88BB8A8724C81EC`; seed 1234567: `0x599ED017FB08FC85, 0x2C73F08458540FA5, 0x883EBCE5A3F27C77, 0x3FBEF740E9177B3F`; `mix64(0) == 0`, `mix64(1) == 0x5692161D100B05E5`.
- FNV: `"" -> 0xCBF29CE484222325`, `"a" -> 0xAF63DC4C8601EC8C`, `"pop:in" -> 0x9453A4C0A99711A1`, `"pop:exc" -> 0xC4EF896040405068`, `"proj:ee" -> 0x45E2213CBC51EE02`, `"proj:in_exc" -> 0xEE57B133B941C87E`; `stream_key(42,"pop:in") = 0x63A7AC071DF502E1`; `stream_key(12345,"pop:in") = 0x9396D42511C0F4E5`; draws 0..2 of that key `0x743CDE915B4B7129, 0xC11F3BE2100E3F08, 0xB315A75B0303CD76`.
- Every `bn_exp` vector of §1.2 3.2 (bits); `bn_exp(701.0)` throws ExpDomainError; for 10 000 x evenly spaced in [-50, 5]: `abs(Int64(reinterpret(UInt64, bn_exp(x))) - Int64(reinterpret(UInt64, exp(x)))) <= 1`.
- `round_ties_away`: 0.0->0, 0.49999999999999994->0, 0.5->1, 1.5->2, 2.5->3, -0.5->-1, -2.5->-3, 19.999999999999996->20, 3.4999->3. `bn_clamp(1.0,0.0,0.5)==0.5`, `bn_clamp(-1.0,0.0,0.5)==0.0`, `bn_clamp(0.25,0.0,0.5)==0.25`.
- `u53(0) == 0.0`; `reinterpret(UInt64, u53(typemax(UInt64))) == 0x3FEFFFFFFFFFFFFF`; `uniform_index(typemax(UInt64), 10) == 9`, `uniform_index(0, 10) == 0`, `uniform_index(UInt64(1) << 63, 10) == 5`.

### 15.3 `test_proto.jl`
- Every §3.1 example decodes to the right struct with the right field values (`seed` 2026 as UInt64, conn kinds, params tuples, `neurons == [0,3]`).
- `{"Run":{"speed":0}}` -> speed 0.0; `{"Seek":{"step":18446744073709551615}}` -> ProtoError `bad_command`; `{"Frobnicate":{}}` -> `unknown_command`; `{"Step":{}}` -> `bad_command`; `"Pause"` -> PauseCmd; `"Nope"` -> `unknown_command`; `{"Hello":{"protocol":1},"x":1}` -> `bad_command` (two keys).
- Writers produce exactly the strings in §3.2 (Ready with `engine_version` computed; Frame from a hand-made 1-pop sim state: step 10, dt 0.1 -> `"t_ms":1.0`, spikes `[["exc",[0,5]]]`, probes `[["exc.v",[-65.5,-70.0]]]`); `write_stats(io, NaN, Inf, 1.0)` writes `0.0,0.0,1.0`.

### 15.4 `test_connect.jl` (refengine C on G2, seed 2026)
- `in_exc` (FixedProb 0.3, 20 -> 10): S = 61, d = 15; 0-based `row_ptr = [0,3,5,9,11,16,18,20,20,21,26,29,35,38,42,43,47,50,55,58,61]`, `targets = [0,1,9,1,8,3,4,5,8,3,8,0,1,2,5,6,5,7,6,8,4,0,1,3,6,9,1,4,8,0,2,5,6,7,9,0,4,6,1,2,3,5,6,2,4,7,9,1,2,4,3,4,5,7,9,2,7,9,4,6,9]` (compare `row_ptr .- 1` and `targets .- 1`).
- `exc_exc` (FixedProb 0.2, same pop 10): S = 24, d = 20; `row_ptr = [0,2,3,4,5,8,10,14,16,21,24]`, `targets = [2,9,4,1,2,3,5,6,0,2,1,3,4,7,0,5,0,2,3,5,7,3,5,6]`; no autapse.
- `exc_inh` (AllToAll 10 -> 5): S = 50, d = 10, every row `[0,1,2,3,4]`.
- `inh_exc` (FixedInDegree 3, 5 -> 10): S = 30, d = 8; `row_ptr = [0,6,13,21,25,30]`, `targets = [0,1,2,5,6,8,1,2,3,5,6,7,9,0,3,4,5,6,7,8,9,0,2,4,8,1,3,4,7,9]`; in-degree 3 everywhere.
- AllToAll same pop size 4: S = 12, no autapses. OneToOne same pop 3: targets `[0,1,2]`. FixedProb(0.0): S = 0; FixedProb(1.0) 3 -> 4: S = 12.
- CSC (for an STDP projection of G2): every s appears in column `targets[s]`, ids ascending within columns, `sources[s]` = row of s.
- `part_ptr` with P = 3: for every i and k, all targets in the chunk range lie in `post_lo[k]:post_hi[k]` and the ranges tile the row.
- Errors: OneToOne 5 -> 4, FixedProb(1.5), FixedInDegree(5) same pop size 5 (available 4) -> `BuildError` code `build_failed`.

### 15.5 `test_builtin.jl` (refengine A, S, P; dt 0.1; LIF defaults unless stated)
- A1: LIF size 1, 10 000 steps: `v[1] === -65.0` after every step; no spikes.
- A2: LIF size 1, `i_e = 100`, `v_th = 0.0`, probe v, 2000 steps: for sample k (after step index k, t = (k+1)*0.1): `abs(v - (-65 + 8*(1 - exp(-t/20)))) <= 1e-10`; bits: `v` after step index 0 = `-64.96009983354146`, index 199 = `-59.943035529371535`, index 1999 = `-57.00036319943809`; `p_m` bits `0x3FEFD7246927D28B`.
- A3: pops `src` (Poisson 1, rate 0.0), `n` (LIF 1, v_th 0.0); proj `s` exp_cond OneToOne weight 1.0 delay 1.0; before stepping `add_conductance!(sim, "s", 0, 10.0)` (test helper: `g[1] = g[1] + 10.0`); run `round_ties_away(10.0/dt)` steps; v bits: dt 0.4 -> `-57.142163248277534`, 0.2 -> `-57.2978406694658`, 0.1 -> `-57.374549369813906`, 0.05 -> `-57.41262485926519`, 0.025 -> `-57.43159333893836`. (All dt values are <= the default max_dt 0.5. Delay 1.0 at dt 0.4 gives d = round_ties_away(2.5) = 3.)
- A4 f-I table (10 000 steps, `i_e = I`): (I, spikes, first spike step, ISI): (150,0,-,-), (187.5,0,-,-), (190,10,866,944), (200,16,554,629), (250,29,277,342), (300,39,196,255), (400,57,126,176), (500,72,94,138), (1000,135,41,74); all ISIs equal.
- A5: `i_e = 1000`, probes `v` and `refr`: first spike at step 41; samples 42..=61 have `v === -70.0`, `refr` 19,18,...,0 (sample 42 shows 19); sample 62 has `v > -70.0`.
- S1: pops `a` (LIF 1, i_e 250), `b` (LIF 1); proj `ab` exp_cond OneToOne weight 3.0 delay 1.0; run 287: `g[1] == 0.0` and record == `[(277,0,0)]`; one more step: `g[1]` bits = `2.9405960199202656`.
- S2: S1 with proj params `e_rev = -80`; probe `b.i_syn`: sample of step index 287 == `3.0 * (-80.0 - (-65.0))` (negative).
- S3: `a` (LIF 1, i_e 1000) -> `b` exp_cond OneToOne weight 1.0 delay 0.2 (d 2, D 3); for m in 0:999: step, push `g[1]`; with `gs[-1] = 0`, `p_syn = bn_exp(-(0.1/5.0))`: `gs[m] === (gs[m-1] + dep_m) * p_syn`, `dep_m = 1.0` iff `a` spiked at step m-2; `a` spiked >= 13 times.
- G1: seed 12345, pop `in` (Poisson 5, rate 0.2), 200 steps: `p_spike` bits `0x3F9446CC8A4274A0`; record == `[(8,0,4),(42,0,0),(52,0,2),(52,0,3),(72,0,4),(74,0,3),(77,0,2),(77,0,4),(92,0,0),(101,0,4),(144,0,0),(147,0,3),(148,0,4),(176,0,3),(181,0,1),(198,0,1)]` (as (step, pop, neuron)); `spikes_hash == 0xFDBDAE50FEB8B92C`; `state_hash == 0xDCB37742B30C238D`.
- P2: seed 42, `in` Poisson 1000 rate 0.02, 10 000 steps: count == 20103, `spikes_hash == 0x275FFC9E34FFEFF4`, `abs(count - 19980.01) < 5*141.2`.
- P3: rate 0.0, size 10, 10 000 steps: 0 spikes. Rate 1.0: count within 5 sd of `N*steps*p`.
- P4: pops `[a: Poisson 5, in: Poisson 5 rate 0.2]`, seed 12345: spikes of `in` equal G1's.
- Builtin validation (BuildError codes): dt 0.0 -> build_failed; dt 0.6 with LIF -> build_failed; component "nope" -> unknown_component; pop with `bionet.exp_cond` -> build_failed; proj with `bionet.lif` -> build_failed; duplicate pop id; size 0; LIF `("tau_x",1.0)`; `("tau_m",0.5)`; `v_reset=-40` with `v_th=-50`; proj post = Poisson pop; delay 0.04 at dt 0.1; weight -1; STDP weight 6.0 -> all build_failed.

### 15.6 `test_golden.jl`
- G2 (dt 0.1, seed 2026; pops in (Poisson 20, rate 0.05), exc (LIF 10, i_e 120), inh (LIF 5, tau_m 10, c_m 100, i_e 120); projs in this order: in_exc in->exc exp_cond_stdp FixedProb(0.3) w 2.0 delay 1.5; exc_exc exc->exc exp_cond FixedProb(0.2) w 0.5 delay 2.0; exc_inh exc->inh exp_cond AllToAll w 2.0 delay 1.0; inh_exc inh->exc exp_cond FixedInDegree(3) w 2.0 delay 0.8 params e_rev -80, tau_syn 10):
  - stream keys: `pop:in` `0xF421EB8D5FB477F9`, `proj:in_exc` `0xBA4FB9860112E46B`, `proj:exc_exc` `0xF92E5CE16D3E6D67`, `proj:exc_inh` `0x5624013E8A43ADDA`, `proj:inh_exc` `0x0889E4F8385702D4`.
  - `state_hash` before any step `0x5ABE490AEED3E6E5`; after 1000 steps `0xE711DDABAD73EE93`, record length 116, `spikes_hash 0x1BEF1AEEF06329C1`; after 2000 total `0x03CDD1FB45399207`, record length 261 (pop 0: 182, pop 1: 29, pop 2: 50), `spikes_hash 0x45F5C37FDAB1F675` (hash of the whole 2000-step record).
  - first 15 non-input spikes: `(212,1,4),(264,1,1),(266,1,3),(280,2,0),(280,2,1),(280,2,2),(280,2,3),(280,2,4),(399,1,9),(400,1,5),(401,1,2),(403,1,7),(423,2,0),(423,2,1),(423,2,2)`.
  - at 2000: `w` of in_exc [1:4] bits `1.995208008304719, 1.9902977967962752, 1.9905660418327689, 1.990572701574358`; min `1.9588602090447185`; max `2.042756478081383`; exc `v[1] = -55.37722123852709`; inh `v[1] = -63.57262447472594`; inh_exc `g[1] = 4.825920526784884`.
  - `neurons == 35`, `synapses == 165`.
- N1 (dt 0.1, seed 7; pops ext (Poisson 80, rate 0.02), E (LIF 80), I (LIF 20); all exp_cond FixedInDegree delay 1.5: ext_E ext->E K40 w1.0; ext_I ext->I K40 w1.0; E_E E->E K8 w0.5; E_I E->I K8 w0.5; I_E I->E K5 w4.0 e_rev -80 tau_syn 10; I_I I->I K5 w4.0 e_rev -80 tau_syn 10): synapse counts 3200, 800, 640, 160, 400, 100; 5000 steps: counts E 446, I 110, ext 832; `state_hash 0x92E00A1BD9C8055D`; `spikes_hash 0x6ECAA09204E23947`; first non-ext spikes `(302,1,37),(308,2,9),(311,1,72),(317,1,66),(318,1,79)`; E `v[1] = -53.56970626037274`. N3: wI = 0.0 -> E count 1168. N4: ext rate 0.03 -> E count 974.
- T1 (T0: seed 99, dt 0.1; pops in (Poisson 1, rate 0.05), post (LIF 1, i_e 190); proj syn exp_cond_stdp OneToOne weight 2.0 delay 1.0 params a_plus 0.05, a_minus 0.06; 5000 steps): pre spikes 23, post spikes 9, final `w[1]` bits `2.3407086674271413`, `state_hash 0x6D8B5995032FED28`. T3: weight 0.5, a_plus 0, a_minus 1.0 -> final w `0.0`; a_plus 1.0, a_minus 0, w_max 3.0 -> `3.0`; w_min = w_max = 2.0 -> `2.0`.
- K1 (snapshot replay): G2 run 1000; `s = take_snapshot(sim)`; run 1000 -> `h_a`, record `rec_a`; `restore!(sim, s)`; `sim.n == 1000`; `state_hash == 0xE711DDABAD73EE93`; run 1000 -> `state_hash == h_a == 0x03CDD1FB45399207` and record equals `rec_a`. K4: after `s`, `set_param!(sim, "exc", "i_e", 300.0)`; `restore!` -> param back to 120.0 and the hashes above still hold.

### 15.7 `test_threads.jl`
- In process: for each of G2 (2000 steps) and N1 (5000 steps): build with (P=1, serial), (P=3, serial), (P=4, serial), (P=4, threaded=true), (P=7, threaded=true); all give the golden `state_hash` and `spikes_hash` of 15.6.
- Generated network GEN1 (§15.10) for 2000 steps: same five configurations give identical `state_hash` and record.
- Subprocess: `run(`$(Base.julia_cmd()) --startup-file=no --project=$(pkgdir) -t 1 test/child_hash.jl`)` and the same with `-t 4`, capturing stdout: both print `0x03cdd1fb45399207` (`child_hash.jl` builds G2 with default P and default threaded flag forced to `true` when P > 1, runs 2000 steps, prints `repr(state_hash(sim))`).

### 15.8 `test_checkpoint.jl`
- Seek and log on N1 with SetParam: build N1; record `state_hash` after steps {0, 1, 999, 1000, 1001, 1233, 1234, 1235, 1700, 2999, 3000} while running 3000 steps through the engine-level helpers, with `set_param!(sim, "E", "i_e", 50.0)` applied when `sim.n == 1234` (before step index 1234). Then `seek!(sim, T)` for T in `[3000, 1700, 1235, 1234, 1, 0, 2999, 1000, 3000]` in that order: each gives the recorded hash. After `seek!(sim, 1234)`: `param(sim,"E","i_e") == 0.0` (the change at 1234 is pending); after one more `sim_step!`: equals 50.0 and hash == recorded at 1235.
- Branch: from the end, `seek!(sim, 1000)`, `maybe_branch!(sim)`, run to 3000: hash equals a fresh N1 run of 3000 steps without SetParam; the log is empty; no snapshot has step > 1000 right after the branch.
- Fresh-engine Seek: fresh N1, `seek!(sim, 2000)`: hash equals the hash after running 2000 steps.
- Pinned + thinning: build N1, set `sim.ckpt_interval = 10`, `sim.max_auto = 4` and reset `sim.auto` to the step-0 snapshot (test override); run 55 steps; `checkpoint!(sim)` (pinned at 55); run to 200: auto steps == `[0, 80, 160]`. Then `seek!(sim, 60)` uses the pinned snapshot at 55 and replays exactly 5 steps (count them with a test-only counter `REPLAY_STEPS::Base.RefValue{Int}` incremented in the replay loop of `seek!`).

  Exact thinning sequence to assert: snapshots at 0,10,20,30,40 -> 5 > 4 -> keep 0,20,40, interval 20; then 60,80 -> keep 0,40,80, interval 40; then 120 -> [0,40,80,120] (4, ok); 160 -> 5 > 4 -> keep 0,80,160, interval 80; 200 is not a multiple of 80 -> final `[0, 80, 160]`.
- `snapshot_bytes` equality: G2 at 1000 bytes == bytes after restore of the 1000 snapshot + replay from 0 via `seek!(sim, 1000)` on a fresh build.
- Rollback: GEN-ERR network (GEN1 with `post` using `test.lif_err`, §15.10; the module throws `DomainError` when `t >= 1.0`) through the Engine with an IOBuffer: `Step{20}` -> exactly 10 Frames (steps 1..10; step index 10 has t = 1.0) followed by `Error{code:"kernel_runtime"}` and nothing else (no Stats); `sim.n == 10` afterwards and `state_hash` equals that of a GEN1-with-ERR network stepped 10 times directly; a following `Step{1}` errors again (deterministic). Same with `threaded = true, P = 4`.
- Non-finite: GEN-NAN network (GEN1 with `post` using `test.lif_nan`; the module writes NaN at step index 5): `Step{10}` -> 5 Frames, then `Error{code:"nonfinite_state"}` naming pop `post`, no Stats; `sim.n == 5`.

### 15.9 `test_alloc.jl`
Measure inside a function after 3 warm-up steps; for networks containing generated modules, call through `Base.invokelatest(alloc_steps, sim, n)` where `alloc_steps(sim, n) = @allocated (for _ in 1:n; sim_step!(sim); end)`.
- G2 serial P=1, 2000 steps: 0 bytes. N1 serial P=1, 1000 steps: 0. N1 serial P=4: 0. GEN1 serial P=1 and P=3: 0.
- Threaded P=4 (N1, 200 steps): `<= 200 * 2 * (1024 + 512*4)` bytes.
- `apply_pending_log!` with 3 pending entries: 0 bytes (`@allocated` around a step that applies them).
- Warm-up check (§6.6) rejects the allocating fixture module (15.10 ALLOC) with `kernel_alloc`.

### 15.10 `test_generated.jl` and fixtures (`common.jl`)
Fixtures (strings in `common.jl`; `{{HASH}}` replaced by `"0123456789abcdef"` for LIF and `"fedcba9876543210"` for the synapse):
- `GOLDEN_LIF`: the text of `docs/plans/codegen.md` §12.2 verbatim (id `bionet.test.lif`, module `BN_bionet_test_lif_0123456789abcdef`), then `replace` `const COMPONENT_ID = "bionet.test.lif"` with `const COMPONENT_ID = "test.lif"` so the shorter id `test.lif` is used throughout these tests.
- `GOLDEN_EXPCOND`: §12.4 verbatim (id `bionet.syn.exp_cond`, out port `g` Conductance).
- `CURR_SYN`: §12.4 transformed: `exp_cond` -> `exp_curr` in the header/module name/COMPONENT_ID (`"test.syn.exp_curr"`), state/port `g` -> `i_syn` (`STATE_NAMES = ("i_syn",)`, `OUT_PORT_NAMES = ("i_syn",)`, locals `s_g`/`n_g`/`a_g`/`E_g` -> `s_i_syn`/`n_i_syn`/`a_i_syn`/`E_i_syn`), `OUT_PORT_TYPES = (:Current,)`, module name `BN_test_syn_exp_curr_fedcba9876543210`, `CONTENT_HASH = "fedcba9876543210"`. Write the full resulting text into `common.jl` (do it by hand, then load it in a test and check the consts).
- `ERR_LIF`: `GOLDEN_LIF` with id `test.lif_err`, module name `BN_test_lif_err_0123456789abcdee`, hash `0123456789abcdee`, and the line `    # integrate` replaced by `    t >= 1.0 && throw(DomainError(t, "test kernel failure"))\n    # integrate`.
- `NAN_LIF`: id `test.lif_nan`, name `BN_test_lif_nan_0123456789abcded`, hash `0123456789abcded`, `    # integrate` replaced by `    if t >= 0.5 - 1e-9 && t < 0.5 + 1e-9\n        S[1, 1] = 0.0 / 0.0\n    end\n    # integrate` (step index 5 has t = 0.5).
- `ALLOC_LIF`: id `test.lif_alloc`, name `BN_test_lif_alloc_0123456789abcdec`, hash `0123456789abcdec`, `    # integrate` replaced by `    tmp = zeros(Float64, N)\n    tmp[1] = 0.0\n    # integrate`.
- `write_fake_codegen(dir; mode = :ok, source, module_name, hash)` writes `dir/gm.json` (`json_string(Dict("module_name"=>..., "hash"=>..., "source"=>..., "interface"=>Dict()))` + `"\n"`) and an executable `dir/codegen.sh` (`chmod(path, 0o755)`): mode `:ok`: `#!/usr/bin/env bash\ncat > /dev/null\ncat "<dir>/gm.json"\n`; mode `:fail`: `cat > /dev/null; echo '{"error":{"code":"UnknownVar","message":"unknown variable q"}}'; exit 1`; mode `:badinput`: same with `BadInput` and `exit 3`; mode `:garbage`: `echo hello; exit 0`. Tests set `ENV["BIONET_CODEGEN_JULIA"]` inside `withenv`.
- `GEN1` network: dt 0.1, seed 5; pops `src` (bionet.poisson 200, rate 0.05), `pre` (bionet.lif 1, i_e 1000), `post` (test.lif 300); projs `ps` src->post test.syn.exp_curr FixedInDegree(10) weight 50.0 delay 1.0; `pp` pre->post test.syn.exp_curr AllToAll weight 100.0 delay 1.0.

Cases:
1. Direct module tests (no engine): `load_generated!` of GOLDEN_LIF; consts read back (`NLIVE == 5`, baked `c_m = 250.0`, `IN_PORT_NAMES == ["i_syn"]`); buffers N = 1, `X = 600.0` constant, call `step!` 400 times with `t = n*0.1`: spike step indices `[107, 213, 319]` (planner-verified; closed form: first `ceil(20 ln(48/28)/0.1) - 1 = 107`, ISI `20 + ceil(20 ln(43/28)/0.1) = 106`).
2. Loading the same name twice does not re-include (counter: `isdefined` path taken; no error).
3. Through the Engine (IOBuffer) with the fake codegen `:ok` serving GOLDEN_LIF: `LoadComponent` of an IR with id `test.lif` -> `ComponentLoaded{id:"test.lif", hash:"0123456789abcdef"}`; serving GOLDEN_EXPCOND for an IR with id `test.lif` -> `kernel_mismatch`; `:fail` -> `codegen_error` with message containing `UnknownVar`; `:badinput` -> `codegen_bad_input`; `:garbage` -> `codegen_error`; env unset and no binary on PATH -> `codegen_unavailable`. After every failure, `Hello` still gets `Ready` (process state intact).
4. ERR_LIF syntax variant: source with `function step!(` truncated -> `kernel_compile`. ALLOC_LIF -> `kernel_alloc`.
5. Generated timing: GEN1 with `src` rate 0.0: `pre` spikes first at step index 41 (A5); `pp` delivers at step index 51: `post` row 1 `v` after step index 50 satisfies `abs(v + 70) < 1e-12`; after step index 51 `v` equals (`===`) the value computed in the test by iterating the golden formulas (`a = -1/20`, `E = exp(a*0.1)`, `F = expm1(a*0.1)/a`, `b = -70/20 + x/250`; 51 steps with x = 0 then one with x = 100.0); `G` of `pp` after step index 51 equals `100.0 * exp((-1.0/5.0)*0.1)` (`===`).
6. Port mismatch: projection with GOLDEN_EXPCOND (out `g` Conductance) onto `test.lif` -> `build_failed` containing "port mismatch". Builtin synapse onto `test.lif` -> `build_failed`; CURR_SYN onto `bionet.lif` -> `build_failed`.
7. Weight rule: GEN1 `ps` with params `[("w", 1.0)]` builds, and CURR_SYN `w` equals the projection weight (`proj.p[2] == 50.0`), not 1.0. Builtin ignore rule: after LoadComponent of a `bionet.exp_cond` IR that declares an extra param `tau_rise` (ms, 0.5, [0.1, 100], live), a Build whose proj params contain `("tau_rise", 500.0)` succeeds (ignored, not range-checked); `("tau_x", 1.0)` (undeclared) still gives `build_failed`.
8. SetParam on generated: `SetParam{post, tau_m, 10.0}` ok; `c_m` -> `param_not_live`; `tau_m = 500` -> `param_out_of_range`.
9. Override module: Build with `post` params `[("c_m", 500.0)]` and fake codegen `:ok` serving a variant of GOLDEN_LIF with `K_c_m = 500.0`, name `BN_bionet_test_lif_0123456789abcdea`, hash `0123456789abcdea` (and `COMPONENT_ID = "test.lif"`): build succeeds, the pop uses that module; the fake script logs its argv to `dir/args.txt` (add `echo "$@" > "<dir>/args.txt"` in a mode `:ok_log`), which must equal `--override c_m=500.0`.

### 15.11 `test_server.jl`
In-process (Engine with `io = IOBuffer()`; helper `feed(eng, line)` calls `handle_line!` and returns the new output lines parsed with `parse_json`):
- `Step{1}` before Hello -> `protocol_mismatch`; `Hello{2}` -> `protocol_mismatch`; `Hello{1}` -> Ready (exact string per §3.2 with computed version).
- Build G2 JSON -> `Built{neurons:35, synapses:165, bytes:>0}`.
- `Probe{exc, v, [0,3]}`; `Step{5}` -> 5 Frames with `step` 1..5, `t_ms == step*0.1` (`===` after parsing), probe key `"exc.v"` with 2 values each, then one Stats with finite numbers.
- `Probe{exc, nope, [0]}` -> `unknown_state`; `Probe{exc, v, [10]}` -> `bad_neuron_index`; `Probe{in, v, [0]}` -> `unknown_state`; `Probe{zzz, v, [0]}` -> `unknown_pop`.
- `{not json` -> `bad_json`; `{"Frobnicate":{}}` -> `unknown_command`.
- `Checkpoint` -> no output; `Step{10}`; `Seek{3}` -> exactly one Frame `{"step":3,"t_ms":0.30000000000000004,"spikes":[],...}`; `Step{1}` -> Frame step 4 whose spikes equal the spikes of the original step-4 frame (recorded earlier).
- SetParam errors: unknown pop, unknown param, out of range.
- Pause does not cut a Step short: push a decoded `Step{3000}` and a `Pause` into `eng.pending`, run the loop body until `pending` is empty: output is exactly 3000 Frames (consecutive steps), then the Step's Stats, and nothing for the Pause (no steps ran after the Step's window was reported).
- Build failure keeps the old network: after a bad Build (`unknown_component`), `Step{1}` still works and continues from the previous step.
Subprocess TCP smoke test (skipped with a `@test_skip` note if `ENV["BIONET_SKIP_SUBPROCESS"] == "1"`):
- `proc = open(`$(Base.julia_cmd()) --startup-file=no --project=$(pkgdir) -t 2 $(pkgdir)/src/main.jl`, "r+")` (stdin stays open); read stdout lines until one matches `^LISTENING (\d+)$` (timeout 180 s via a `Timer`); `connect(ip"127.0.0.1", port)`.
- Hello -> Ready (engine_version ends with `+threads2`); Build G2 -> Built; `Run{speed:0.0}`; read until ≥ 50 Frames; `Pause`; drain until a Stats arrives after the Pause; Frame steps strictly consecutive from 1.
- `Shutdown` -> process exits with code 0 within 10 s.
- Second process: close its stdin (`close(proc.in)`) after LISTENING -> exits with code 0 within 10 s. Third: connect then close the socket -> exits 0 within 10 s.

---

## §16 Benchmark protocol (`bench/bench.jl`)

Usage: `tools/dn1.sh bench <case|all>` with `THREADS=1` and `THREADS=8` (both under `nice -n 19`). The script uses the library API directly (`build_sim`, `sim_step!`), never sockets. Per case: build (report build seconds), 200 warm-up steps, then 3 timed repetitions of `T_STEPS` steps with `time_ns()`, report the median. Also report `@allocated` per step (100 steps / 100), `Sys.maxrss()` MB, `sim.synapses`, events per step (`ctr_syn_events` delta / steps). Output: one line per case, `key=value` pairs, captured to `engine-julia/bench/results-<YYYY-MM-DD>-t<THREADS>.txt` by `tools/dn1.sh` (`| tee`).

| case | network (dt 0.1, seed 1) | T_STEPS | metric |
|---|---|---|---|
| B1 | `n` bionet.lif 100 000, i_e 1000 | 2000 | ns/neuron-step = t / (1e5 × steps) |
| B2 | `src` bionet.poisson 100 000 rate 0.1 (p_spike ≈ 0.00995); `dst` bionet.lif 100 000; `p` src->dst bionet.exp_cond FixedInDegree(100) weight 0.1 delay 1.0 (10^7 synapses, ≈ 99 500 events/step) | 1000 | ns/syn-event = (t_B2 - t_B2base) / events |
| B2base | B2 without the projection | 1000 | baseline for B2 |
| B3 | B2 with rate 0.01 (≈ 9 950 events/step) | 2000 | realtime factor = steps×dt / wall ms; ns/step |
| B4 | GEN-scale: `src` bionet.poisson 100 000 rate 0.1; `post` test.lif (GOLDEN_LIF) 100 000; `p` CURR_SYN FixedInDegree(100) weight 1.0 delay 1.0 | 1000 | generated ns/neuron-step (B4base without projection) and ns/on_pre! event ((t_B4 - t_B4base)/events) |
| B5 | N1 scaled ×100 (ext 8000, E 8000, I 2000; K unchanged) | 5000 | realtime factor (didactic-size network) |

Targets (dn1, E5-2660 v4):
- `THREADS=1`: B1 <= 10 ns/neuron-step; B2 <= 10 ns/syn-event; B4 neuron <= 15 ns/neuron-step; B4 <= 25 ns/on_pre! event; B2 build <= 10 s.
- `THREADS=8`: B2 total time per step at least 3× faster than at `THREADS=1`; B1 at least 3× faster.
- Allocation per step: 0 at THREADS=1; <= `2 × (1024 + 512 × 8)` at THREADS=8.
If a target is missed: check `@code_warntype` of `update_chunk!`, `deliver_chunk!`, `deposit_chunk!`, `gen_pop_update!` for `Any`/`Union` (fix instabilities), and confirm no bounds checks remain in builtin loops (`@inbounds` on every builtin per-element loop). If still missed, record the numbers and the `@profile` top-10 in the final report (do not change BNSS arithmetic to gain speed).

### 16.4 Latency (`tools/latency.jl`)
Spawns the engine like the host does (`--startup-file=no --project=... src/main.jl`, `-t 4`) with a fake codegen serving GOLDEN_LIF, measures and prints: spawn -> LISTENING; Hello -> Ready; Build(G2) -> Built; first `Step{1}` -> Frame; `LoadComponent(test.lif)` -> ComponentLoaded (and its `compile_ms`); Build(GEN1) + first Step -> Frame. Targets (precompiled package): LISTENING <= 3 s; Ready <= 0.1 s; Built(G2) <= 0.5 s; first Frame <= 0.3 s; compile_ms <= 3000; GEN1 first Frame <= 1.0 s after Built. Exit code 1 if any target is missed. Run it once with `JULIA_DEBUG=` unset and once with `--trace-compile=stderr` added to the engine args to find missing precompile statements (§12.3).

---

## §17 Ordered steps (edit everything in a step, then verify once)

1. **Skeleton.** Working copy (§0.1). Create `Project.toml`, `src/BioNetEngine.jl` (consts, includes of empty files, `module GeneratedHost end`), all files of §4 as stubs, `test/runtests.jl` with the stem filter, `tools/dn1.sh`. Verify: `tools/dn1.sh instantiate` then `tools/dn1.sh julia -e 'using BioNetEngine; println(BioNetEngine.ENGINE_VERSION)'` prints `0.1.0`.
2. **JSON.** `json.jl` + `test_json.jl`. Verify: `tools/dn1.sh test json`.
3. **BNSS primitives.** `bnss.jl` + `test_bnss.jl`. Verify: `tools/dn1.sh test bnss`.
4. **Protocol.** `proto.jl` (decoders + event writers; `write_frame` against a stub sim built by hand in the test) + `test_proto.jl`. Verify: `test proto`.
5. **Registry, types, connectivity.** `registry.jl` (builtins only), `types.jl`, `connect.jl`, the parts of `build.jl` needed to build builtin networks; `test_connect.jl`. Verify: `test connect`.
6. **Builtin step (serial).** `params.jl` derived constants, `step.jl` for LifPop/PoissonPop/BuiltinProj incl. STDP, `hash.jl`, test helpers (`run_record!`, `add_conductance!`, probes minimal); `test_builtin.jl`, `test_golden.jl` except K1/K4. Verify: `test bnss builtin golden`. Debug order on mismatch: rng vectors -> bn_exp -> stream keys -> row_ptrs -> G1 -> A4 -> G2 hash0 -> G2@1000.
7. **Threads.** `region1_threaded!`, `region2_threaded!`, `test_threads.jl` (builtin parts; GEN1 parts are added in step 10). Verify: `test threads`.
8. **Checkpoint + log + seek.** `checkpoint.jl`, `params.jl` (set_param!, log, branch), K1/K4 in `test_golden.jl`, `test_checkpoint.jl` without the GEN-ERR/GEN-NAN cases. Verify: `test golden checkpoint`.
9. **Allocation.** `test_alloc.jl` builtin cases. Fix any allocation (typical causes in §20). Verify: `test alloc`.
10. **Generated components.** `registry.jl` GenEntry, `loader.jl`, GenPop/GenProj in `build.jl`/`step.jl`/`checkpoint.jl`/`hash.jl`, fixtures in `common.jl`, `test_generated.jl`, the GEN1 parts of `test_threads.jl` and `test_alloc.jl`, GEN-ERR/GEN-NAN in `test_checkpoint.jl` (needs the Engine from step 11 for the Frame-count asserts: write those two cases in step 11). Verify: `test generated threads alloc`.
11. **Server.** `probes.jl`, `server.jl`, `src/main.jl`, `test_server.jl`, the rollback cases of `test_checkpoint.jl`. Verify: `test server checkpoint`.
12. **Precompile + latency.** `precompile.jl`; `tools/latency.jl`. Verify: `tools/dn1.sh instantiate` (re-precompiles), then `tools/dn1.sh julia tools/latency.jl` exits 0 (add `precompile` statements until it does or until only generated-code compilation remains).
13. **Benchmarks.** `bench/bench.jl`. Verify: `THREADS=1 tools/dn1.sh bench all` and `THREADS=8 tools/dn1.sh bench all` (results files written).
14. **NEEDS.md + final.** Append §21.3 to `docs/NEEDS.md`. Final verification (§18 final). Hygiene grep (§18).

---

## §18 Verify commands

`engine-julia/tools/dn1.sh` (exact content; `chmod +x`):
```bash
#!/usr/bin/env bash
# Usage: tools/dn1.sh instantiate | test [stems...] | bench [cases...] | julia [args...]
set -euo pipefail
HERE="$(cd "$(dirname "$0")/.." && pwd)"
REMOTE="code/BioNet-julia-engine/engine-julia"
THREADS="${THREADS:-4}"
ssh dn1 "mkdir -p ~/$REMOTE"
rsync -a --delete --exclude 'Manifest.toml' --exclude 'bench/results-*' "$HERE/" "dn1:$REMOTE/"
mode="${1:-test}"; shift || true
ARGS="$*"
ssh dn1 'bash -s' <<EOF
set -euo pipefail
cd ~/$REMOTE
export JULIA_PKG_OFFLINE=true
J=\$HOME/.juliaup/bin/julia
case "$mode" in
  instantiate) \$J --project=. --startup-file=no -e 'using Pkg; Pkg.instantiate(); Pkg.precompile()' ;;
  test)        \$J --project=. --startup-file=no -t $THREADS test/runtests.jl $ARGS ;;
  bench)       nice -n 19 \$J --project=. --startup-file=no -t $THREADS bench/bench.jl $ARGS ;;
  julia)       \$J --project=. --startup-file=no -t $THREADS $ARGS ;;
  *) echo "unknown mode $mode"; exit 2 ;;
esac
EOF
```
Bench results capture: `THREADS=8 engine-julia/tools/dn1.sh bench all | tee engine-julia/bench/results-$(date +%F)-t8.txt`.

Final verification (run from the copy root):
```bash
engine-julia/tools/dn1.sh instantiate
THREADS=4 engine-julia/tools/dn1.sh test            # full suite
THREADS=1 engine-julia/tools/dn1.sh test threads alloc golden
engine-julia/tools/dn1.sh julia tools/latency.jl
```
Hygiene grep (must print nothing):
```bash
cd /mnt/c/code/BioNet-julia-engine/engine-julia && grep -rnE '@simd|@fastmath|muladd|fma\(|\beval\(|Meta\.parse|include_string' src/ | grep -v 'src/loader.jl:.*include_string'
grep -rnE '\bexp\(|\blog\(' src/step.jl src/params.jl src/connect.jl src/bnss.jl | grep -v bn_exp
```
Summarize failures; never paste full logs.

---

## §19 Definition of done
- [ ] Every file of §4 exists; no other files in `engine-julia/` except `Manifest.toml` (generated on dn1, not synced back) and `bench/results-*.txt`.
- [ ] Full test suite passes on dn1 with `-t 4`; `threads`, `alloc`, `golden` also pass with `-t 1`. Every golden value of §15 unchanged.
- [ ] Zero allocations per serial step (test_alloc); threaded bound holds.
- [ ] `tools/latency.jl` exits 0 (or the report names the remaining compile hot spots with `--trace-compile` evidence).
- [ ] Benchmarks run at THREADS=1 and 8; results files written; targets met or the gap reported with profile evidence (§16).
- [ ] Hygiene greps empty.
- [ ] `docs/NEEDS.md` has the julia-engine section (§21.3). No files outside `engine-julia/**` and `docs/NEEDS.md` changed.
- [ ] Final report: test counts, benchmark table, latency numbers, deviations (if any), NEEDS items.

---

## §20 Pitfalls
1. **World age.** A module included during a handler is invisible to that handler's world: use `Base.invokelatest` there (§6.5-6.8). The main loop must enter every handler and Run slice with `invokelatest`, otherwise loads only work after a restart ("method too new" `MethodError`).
2. **Dynamic dispatch boxes isbits arguments** (allocation). Pass only references to per-pop/per-proj dispatched functions; read `n`, `t`, `dt` from `ChunkCtx`.
3. **`@threads` allocates** per call; zero-allocation assertions apply to the serial path only.
4. **Empty tuples**: `collect(())` is `Vector{Union{}}`; use typed comprehensions. `NSPKOUT == 0` -> `SPK` is `N × 0`, `NSPK` is empty: never index column 1.
5. **0- vs 1-based**: wire, hashes, RNG counters, records are 0-based (`UInt64(j - 1)`); Julia arrays are 1-based.
6. **Rounding**: BNSS uses `round_ties_away` (delays, n_ref); generated code uses `round(Int32, ..., RoundNearestTiesAway)` for its own refractory (same results). Never use Julia's default `round` in builtin code.
7. **No FMA / reassociation / library exp** in builtin code: `p * r + c` is two roundings in Julia unless `muladd`/`@fastmath`; keep it. `v_inf + (v - v_inf) * p_m` exactly as written.
8. **Float printing**: `show(1.5f0)` = `1.5f0` (invalid JSON); use `print`. Never write NaN/Inf.
9. **`t_ms` = `Float64(step) * dt`**, never an accumulated sum.
10. **stdout is reserved** for the LISTENING line; log with `println(stderr, ...)`/`@info` (stderr) only; redirect stdout after LISTENING.
11. **Cooperative scheduling**: the reader task only runs when the main task yields; keep slices at 10 ms and `yield()` after each.
12. **Precompile workload** must not create modules, sockets, processes, or `include_string` (closed modules during precompilation).
13. **FixedProb is O(N_pre·N_post)** by spec; large FixedProb builds are slow; do not switch algorithm.
14. **`part_ptr` requires ascending targets per row**: always build CSR in canonical (pre, post) order.
15. **Memory**: ring = N_post × (d+1) × 8 bytes per builtin projection; check the budget before allocating (§7.1.7).
16. **rsync `--delete` would remove `Manifest.toml`** on dn1: it is excluded.
17. **Kernel infinite loops** cannot be interrupted; the host watchdog handles them.
18. **Socket backpressure**: if the host stops reading, writes block; acceptable (host owns pacing).
19. **GC and threads**: tight loops have no safepoints; chunks are short (< 1 ms at 10^5 neurons), so GC pauses only wait briefly.
20. **`redirect_stdout(stderr)`** may fail on unusual stream types; wrap in try/catch.
21. **Generated names**: never construct Julia identifiers from IR names in the engine; only `Symbol(module_name)` after the regex check.
22. **`exit(0)` from an `@async` task** is fine in Julia; make sure pending output was flushed before exiting on Shutdown.

---

## §21 Uncertainties and NEEDS

### 21.1 Uncertainties (flag; do not resolve unilaterally)
- The library lane may ship `.bn` components with different ids/param names than the BNSS builtin tables (§6.1). The builtin intercept matches by id; a library LIF with another id goes through codegen (and is then not bit-exact with `bionet-ref`).
- Generated synapse lumping (D3) is exact only for synapses whose `on_pre` effect is linear in the weight and whose dynamics are linear; codegen does not tell the engine. Per-synapse state (STDP in generated code) is unsupported in v0.
- The protocol has no ack for Checkpoint and no request ids; the engine follows the host's FIFO assumptions.
- One Frame per step can flood the host for tiny networks at `speed = 0`; no decimation in v0.
- Thread count comes from how the host starts Julia (default 1). Bit-exactness holds across thread counts here, but `engine_version` still reports it as the host asked.
- `bn_exp`/`round_ties_away` bit-exactness was verified on dn1 only (x86_64). Other CPUs should match (no FMA used), but untested.
- Refractory rounding is now ties-away in both builtins and generated code (codegen updated). Generated modules use Julia's `exp`/`expm1`, which may use FMA through `muladd` depending on the CPU: generated results are bit-exact per machine, not across machines.

### 21.2 Deviations
Record any deviation here in NEEDS.md (none planned).

### 21.3 Text to append to `docs/NEEDS.md` (heading `## julia-engine`)
1. **To host:** launch command as planned works (`--startup-file=no --project=engine-julia engine-julia/src/main.jl`); pass `-t N` (or `JULIA_NUM_THREADS`) to get threads, default is 1; set `BIONET_CODEGEN_JULIA` to the codegen binary; first start precompiles (up to ~2 min). All host assumptions of `docs/plans/host.md` step 13 are implemented: one Frame per step, Seek Frame with empty spikes, Stats every second while running and after each Step, exit on stdin EOF / socket close / Shutdown. Frames omit pops without spikes. Error codes: list of §13.1.
2. **To codegen:** the engine implements loader contract §0 exactly; it rejects a module whose warm-up allocates (`kernel_alloc`) or whose `COMPONENT_ID` differs from the IR id (`kernel_mismatch`). Generated synapses are used lumped per post neuron (`on_pre!` with `i` = post index); their single non-Spikes out port must match the post neuron's In port name and type. A live param `w` receives `ProjSpec.weight` (a `w` entry in `ProjSpec.params` is ignored). Limit, stated so library/app do not design around codegen's golden `exp_cond`: a generated synapse output is summed into the post neuron's In port of the same name, so in practice generated synapses must be current-based (out port `i_syn: Current` matching the neuron's `i_syn` input); conductance synapses with a reversal potential should use the builtin `bionet.exp_cond[_stdp]` with `bionet.lif`.
3. **To refengine:** the Julia builtins implement BNSS-1 verbatim and assert every golden value of refengine §6 R, C, A, S, P, T, G, N, K; `state_hash` equals `bionet-ref` for builtin-only networks.
4. **To library/dsl:** builtin ids `bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` are reserved for the BNSS-1 native implementations (param names per refengine §3.5); Poisson stays an engine intrinsic (no randomness in IR). Synapse/neuron coupling for generated components: synapse out port name == post neuron In port name, same PortType.
5. **To coordinator (proto v2 wishlist):** `Checkpointed{step}` ack, request ids, a `ProjSpec` target-port field, Frame batching for high step rates, per-synapse state for generated plasticity.
