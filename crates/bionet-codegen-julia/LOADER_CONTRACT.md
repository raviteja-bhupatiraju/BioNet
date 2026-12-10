### 0.1 Delivery

- Rust library: `bionet_codegen_julia::generate(&ComponentIr, &GenOpts) -> Result<GeneratedModule, CodegenError>`.
- CLI binary `bionet-codegen-julia` (same crate). The engine finds it via env var `BIONET_CODEGEN_JULIA` (absolute path, set by the host when it spawns the engine), else on `PATH`.
  - Invocation: `bionet-codegen-julia [--solver exact_linear|exp_euler|euler|rk4] [--override NAME=VALUE]...`
  - stdin: one `ComponentIr` JSON object, exactly the serde-JSON form of `bionet_core::ir::ComponentIr` (the same object that arrives inside `Command::LoadComponent`).
  - Success: exit code 0, stdout = one line of JSON `GeneratedModule` (schema 0.2), then `\n`.
  - Codegen error: exit code 1, stdout = `{"error":{"code":"<CodegenError code>","message":"<text>"}}\n`.
  - Bad arguments / unparsable JSON: exit code 3, stdout = `{"error":{"code":"BadInput","message":"<text>"}}\n`.
  - `--override` may only name recompile-only (non-live) params. The engine passes a population's recompile-only overrides from `PopSpec.params` here; live overrides go into the `p` vector at runtime (0.6).

### 0.2 `GeneratedModule` JSON schema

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

### 0.3 Module naming and loading

- Module name: `BN_<sanitized component id>_<hash>`; sanitized id = component id with every char outside `[A-Za-z0-9]` replaced by `_`, truncated to 40 chars (`"component"` if empty). `hash` = 16 lowercase hex chars (FNV-1a 64 over the canonical IR minus didactic text, codegen version, effective solver and effective baked param values). Equal hash ⇒ identical source.
- Loading (engine side): `Base.include_string(Host, gm.source, gm.module_name * ".jl")` where `Host` is an engine-owned module dedicated to generated code; then `M = getglobal(Host, Symbol(gm.module_name))`. If `isdefined(Host, Symbol(gm.module_name))` already, reuse it and do not include again.
- World age (Julia ≥ 1.12 binding partitions): functions of a freshly included module are newer than already-compiled engine code. Call into `M` from compiled code only through `Base.invokelatest(kernel_fn, M.step!, ...)` once per batch, where `kernel_fn(f::F, ...) where {F}` is an engine function that receives the module function as an argument (function barrier). Inside that barrier, calls are statically dispatched and allocation-free.
- `ComponentLoaded.hash` in the protocol should be this `hash`.

### 0.4 Constants defined in every module (all `const`, all concrete types)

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

### 0.5 Buffers (all allocated by the engine, once, at build time)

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

### 0.6 Functions (all return `nothing`; argument types are exact)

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

### 0.7 Parameters

- Live param (`ParamDecl.live == true`): read from `p` at the start of each call; `Command::SetParam` just writes `p[k]` (k = index in `LIVE_PARAM_NAMES`). No recompile.
- Recompile-only param: baked into the source as `const K_<name> = <value>`. Changing it, or a population overriding it in `PopSpec.params`, means calling codegen again with `--override name=value`; a different value gives a different hash and module name. Overrides equal to the default produce the same hash as no override.

### 0.8 Guarantees of generated code

Allocation-free and type-stable `init!`, `step!`, `on_*!` (`@allocated == 0` after warm-up when called through a function barrier); no `eval`, `ccall`, `include`, `using`/`import`, IO, globals other than `const`s, threads or tasks; deterministic (the only randomness is the stateless counter-based RNG of 0.9; no other RNG, no reductions, IEEE arithmetic without `@fastmath`); spike lists ascending by instance index.

### 0.9 Instance variables and counter-based RNG (CONTRACT A1)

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

### 0.10 Plasticity instances (CONTRACT A4)

- For IR kind `Plasticity` an instance is **one synapse** (not lumped per post neuron, as kind `Synapse` is). Shape (codegen `PlasticityShape`, DSL E0212): a state named `w` (the per-synapse weight), no `Spikes` ports, at most one non-`Spikes` Out port (summed into the post population; zero = an observer rule).
- Buffers: the engine stores the synapses of one post chunk in **post-major order** (sorted by (post, pre)); row `i` of chunk `k` is post-major position `i0 + i` (1-based), `i0` = number of synapses of the earlier chunks. Context arguments (when `HAS_CTX_ARGS`): `i0` as above, `npop` = number of synapses of the projection, `nstep` = step index. So `idx` = 0-based post-major rank, `pop_size` = synapse count.
- `X[:, k]` = the post neuron's state named `IN_PORT_NAMES[k]` (bound by name; its dimension must equal the port type's), sampled at the start of the step (`t_n`) and held for all calls of step `n`.
- Schedule of step `n`: (S1) `on_pre!(…, i, t_n, dt)` for each synapse whose pre spike of step `n − d` arrives (CSR order); then the Out column is summed per post neuron in ascending pre order and fed to the post In port of the same name and type; (S2) post population update; (S3) `step!(…, t_n, dt)`, then `on_post!(…, i, t_{n+1}, dt)` on every synapse of each post neuron that spiked in step `n` (ascending pre). `on_pre!` sees synapse states at `t_n`, `on_post!` at `t_{n+1}` (the spike's time stamp).
- Initial weights: `init!` evaluates the IR init of `w` (and every state); by convention a live param `w0` receives `ProjSpec.weight`.
