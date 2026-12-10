# Plan: lane `codegen` — `crates/bionet-codegen-julia`

Audience: a Sonnet executor with no other context. Follow this file literally. Every design decision is made here; if something seems ambiguous, re-read the relevant section before guessing. If you find a genuine contradiction or a golden text that is invalid Julia, fix it in the smallest possible way, and list the fix under "Deviations" in `docs/NEEDS.md` of your copy.

Inputs you must read first (frozen, do NOT edit): `docs/CONTRACT.md`, `crates/bionet-core/src/{ir.rs,ports.rs,units.rs,lib.rs}`. `ir.rs` is the input type `ComponentIr`.

Contents
- §0 Shared loader contract (copied verbatim into the julia-engine plan)
- §1 Scope, working copy, crate layout
- §2 Rust public API
- §3 Validation and analysis (`Model`)
- §4 Expression layer: simplifying constructors, dependency analysis
- §5 Symbolic linearity analysis
- §6 Julia expression printer, number and string formatting
- §7 Naming and mangling
- §8 Content hash and module name
- §9 Module template (section by section)
- §10 Solver templates
- §11 Event templates
- §12 Golden files (full expected text: LIF, exponential conductance synapse)
- §13 Rust tests
- §14 Julia-side check script
- §15 CLI binary
- §16 Ordered steps (each with its test)
- §17 Verify commands
- §18 Definition of done
- §19 Pitfalls and uncertainties

---

## §0 Shared loader contract (v0) — copied verbatim into the julia-engine plan

> This section is the single source of truth for how the Julia engine loads and calls generated component modules. The codegen lane implements it; the julia-engine lane consumes it. It is copied verbatim into `docs/plans/julia-engine.md` and into `crates/bionet-codegen-julia/LOADER_CONTRACT.md`. Changing it requires telling the coordinator.
>
> **Amendment A4 (lane L-plasticity, 2026-11-13, `docs/plans/l-plasticity.md`):** additive, no module text change: new 0.10 (IR kind `Plasticity` = one instance per synapse, post-major buffers, In ports = post-state reads, schedule of `on_pre!`/`step!`/`on_post!`). Codegen rejects plasticity IR without a state `w`, with spike ports or with more than one output port (`PlasticityShape`). `CODEGEN_VERSION` stays `0.1.0`.
>
> **Amendment A1 (lane L-whitelist, 2026-11-13, `docs/plans/l-whitelist.md`):** additive delta for `sin`, `cos`, `rand_*`, `idx`, `pop_size`: optional constant `HAS_CTX_ARGS` (0.4), context methods with `i0, npop, nstep` (0.6), the guarantee wording in 0.8, and the new 0.9. `GeneratedModule.interface` gains `has_ctx_args`, serialized only when true. Modules that do not use these names are byte-identical to before; `CODEGEN_VERSION` stays `0.1.0`. The copy in `docs/plans/julia-engine.md` is owned by the engine lane and must be synced by it (NEEDS L-whitelist W1).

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

---

## §1 Scope, working copy, crate layout

### 1.1 Working copy
- Work in `/mnt/c/code/BioNet-codegen`. If it does not exist: `cp -a /mnt/c/code/BioNet /mnt/c/code/BioNet-codegen`. All paths below are relative to this copy. The dn1 mirror is `~/code/BioNet-codegen` (created by `dn1-build check`).
- You own only `crates/bionet-codegen-julia/**` and `docs/NEEDS.md` of the copy. Never edit `crates/bionet-core`, `crates/bionet-proto`, `docs/CONTRACT.md`, root `Cargo.toml`.

### 1.2 Files to create

```
crates/bionet-codegen-julia/
  Cargo.toml
  LOADER_CONTRACT.md            # §0 copied verbatim (from "### 0.1" through the end of 0.8)
  src/lib.rs                    # pub API: GenOpts, GeneratedModule, generate, CODEGEN_VERSION, re-exports
  src/error.rs                  # CodegenError
  src/names.rs                  # identifier validation, mangling, string escaping, sanitize id
  src/expr.rs                   # simplifying constructors, normalize (pow), contains_var, Deps
  src/linear.rs                 # linearity decomposition
  src/emit.rs                   # f64 formatting, Julia expr/cond printer, Env
  src/hash.rs                   # FNV-1a 64, canonical input
  src/analyze.rs                # validation + Model
  src/interface.rs              # ModuleInterface + builder
  src/solver.rs                 # integration-loop line generation per Solver
  src/module.rs                 # whole-module text assembly (init!, step!, events, on_*)
  src/bin/bionet-codegen-julia.rs
  tests/all/main.rs             # single integration test binary: mod fixtures; mod golden; mod api; mod cli; mod emit_files;
  tests/all/fixtures.rs
  tests/all/golden.rs
  tests/all/api.rs
  tests/all/cli.rs
  tests/all/emit_files.rs
  tests/golden/lif.jl
  tests/golden/exp_cond.jl
  julia/check_generated.jl
docs/NEEDS.md
```

### 1.3 `Cargo.toml`

```toml
[package]
name = "bionet-codegen-julia"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
bionet-core = { path = "../bionet-core" }
serde = { workspace = true }
serde_json = { workspace = true }

[[bin]]
name = "bionet-codegen-julia"
path = "src/bin/bionet-codegen-julia.rs"

[[test]]
name = "all"
path = "tests/all/main.rs"
```
No other dependencies (no regex, no clap, no hashing crates).

---

## §2 Rust public API (`src/lib.rs`)

```rust
pub mod error; pub mod names; pub mod expr; pub mod linear; pub mod emit;
pub mod hash; pub mod analyze; pub mod interface; pub mod solver; pub mod module;

pub use error::CodegenError;
pub use interface::{ModuleInterface, LiveParamInfo, OutPortInfo};

pub const CODEGEN_VERSION: &str = "0.1.0";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GenOpts {
    /// Replace ir.solver. None = use ir.solver.
    pub solver_override: Option<bionet_core::ir::Solver>,
    /// Values for recompile-only params (baked constants). Live params are not allowed here.
    pub param_overrides: Vec<(String, f64)>,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GeneratedModule {
    pub module_name: String,
    pub hash: String,
    pub source: String,
    pub interface: ModuleInterface,
}

pub fn generate(ir: &ComponentIr, opts: &GenOpts) -> Result<GeneratedModule, CodegenError> {
    let model = analyze::analyze(ir, opts)?;          // §3: validates, computes hash + module name
    let source = module::emit_module(&model)?;        // §9-§11
    let interface = interface::build(&model);
    Ok(GeneratedModule { module_name: model.module_name.clone(), hash: model.hash.clone(), source, interface })
}
```
`generate` is pure and deterministic: same input ⇒ byte-identical output.

### 2.1 `src/error.rs`

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum CodegenError {
    BadIdentifier { name: String },
    ReservedName { name: String },
    DuplicateName { name: String },
    BadStringLiteral { field: &'static str },          // "id" | "version"
    UnknownVar { name: String, context: String },
    UnknownState { name: String, context: String },
    DuplicateOde { state: String },
    UnknownFunction { name: String },
    BadArity { name: String, expected: usize, got: usize },
    NonFiniteLiteral { context: String },
    NotExactLinear { state: String, reason: String },
    OutPortWithoutState { port: String },
    BadPort { name: String, context: String },
    EffectNotAllowed { effect: &'static str, trigger: &'static str },
    InitRef { state: String, name: String },
    BadMaxDt { value: f64 },
    BadOverride { name: String, reason: String },
}
impl CodegenError { pub fn code(&self) -> &'static str { /* the variant name, e.g. "NotExactLinear" */ } }
impl std::fmt::Display for CodegenError { /* "<code>: <field values in plain words>" */ }
impl std::error::Error for CodegenError {}
```
Context strings (exact formats): `"param <name>"`, `"init <state>"`, `"ode <state>"`, `"event <idx> condition"`, `"event <idx> effect <j>"` (0-based `idx` into `ir.events`, 0-based `j` into its effects). Effect names in `EffectNotAllowed`: `"Emit"`, `"Refractory"`; trigger names `"OnPre"`, `"OnPost"`, `"OnInputSpike"`.

---

## §3 Validation and analysis (`src/analyze.rs`)

### 3.1 `Model`

```rust
pub enum VarKind { State(usize), Live(usize), Baked(usize), Input(usize), Time, Dt } // usize = 1-based column/index

pub struct Model<'a> {
    pub ir: &'a ComponentIr,
    pub solver: Solver,                              // effective
    pub hash: String,
    pub module_name: String,
    pub states: Vec<String>,                         // decl order; column = position+1
    pub live: Vec<(String, f64, Option<f64>, Option<f64>)>, // name, default, min, max (decl order of live params)
    pub baked: Vec<(String, f64)>,                   // name, effective value (decl order of non-live params)
    pub in_ports: Vec<(String, PortType)>,           // In, ty != Spikes, decl order
    pub spike_in: Vec<String>,                       // In, ty == Spikes
    pub spike_out: Vec<String>,                      // Out, ty == Spikes
    pub out_ports: Vec<(String, PortType, usize)>,   // Out, ty != Spikes, bound state col
    pub vars: std::collections::HashMap<String, VarKind>, // resolvable names (states, params, in_ports, "t", "dt")
    pub odes: Vec<(String, Expr)>,                   // (state, normalized rhs) in STATE DECLARATION order
    pub inits: Vec<Expr>,                            // normalized init expr per state, decl order
    pub events: Vec<EventRule>,                      // normalized copies (pow-normalized exprs), IR order
    pub clamped: std::collections::BTreeSet<String>, // states assigned in a When rule that contains Refractory
    pub has_refractory: bool,
}
pub fn analyze<'a>(ir: &'a ComponentIr, opts: &GenOpts) -> Result<Model<'a>, CodegenError>
```

### 3.2 Validation order (first failure wins; tests rely on this order)

1. Strings: `ir.id` and `ir.version` must be non-empty and contain only printable ASCII `0x20..=0x7E` → else `BadStringLiteral{field:"id"|"version"}`.
2. Identifiers: every param name, state name, port name (in that order, decl order) must match `^[A-Za-z_][A-Za-z0-9_]*$` and be at most 64 chars → `BadIdentifier`. Then any of them equal to `t`, `dt`, `idx` or `pop_size` (A1) → `ReservedName`.
3. Uniqueness: build the set of names from params, states, and ports. A name may appear only once, except that a non-Spikes `Out` port must have the same name as a state (that pair counts once). Any other repeat → `DuplicateName{name}` (report the first repeated name in the order params, states, ports).
4. `max_dt_ms` must be finite and `> 0` → `BadMaxDt`.
5. Param literals: `default` finite, `min`/`max` finite when `Some` → `NonFiniteLiteral{context:"param <name>"}`.
6. Overrides (`opts.param_overrides`, in given order): unknown name → `BadOverride{reason:"unknown param"}`; live param → `BadOverride{reason:"live param"}`; duplicate → `BadOverride{reason:"duplicate"}`; non-finite → `BadOverride{reason:"not finite"}`; outside `[min, max]` (when bounds exist) → `BadOverride{reason:"out of range"}`.
7. Out ports: every non-Spikes `Out` port must have a state of the same name → `OutPortWithoutState{port}`.
8. Build `vars`: states → `State(col)`, live params → `Live(idx)`, baked params → `Baked(idx)`, non-Spikes `In` ports → `Input(col)`, `"t"` → `Time`, `"dt"` → `Dt`, `"idx"` → `Idx`, `"pop_size"` → `PopSize` (A1). Spikes ports and Out ports are not resolvable.
9. Expression checks (`check_expr(e, context)`), applied in this order: inits (state decl order, context `init <state>`), ODE rhs (in `ir.odes` order, context `ode <state>`), events (index order: When condition with context `event <idx> condition`, then each effect value with `event <idx> effect <j>`). `check_expr` recursively checks: `Num` finite (`NonFiniteLiteral`), `Var` resolvable (`UnknownVar`), `Call` name in the whitelist and arity correct (`UnknownFunction`/`BadArity`). Whitelist and arity: `exp 1, ln 1, sqrt 1, abs 1, tanh 1, sigmoid 1, heaviside 1, min 2, max 2, pow 2, clamp 3`, and (A1) `sin 1, cos 1, rand_uniform 1, rand_normal 1, rand_shared 1`. The argument of a `rand_*` call must be `Var(p)` with `p` a live or recompile-only parameter (the seed) → else `BadRngSeed{name, context}` (checked after the arity check, before recursing).
10. Init references: an init expr may reference params, `idx`, `pop_size` (A1) and states that come *earlier* in state declaration order. Referencing the same or a later state, an input port, `t`, or `dt` → `InitRef{state, name}`.
11. ODEs: `Ode.state` must be a state → `UnknownState{context:"ode <state>"}`; a state with two ODEs → `DuplicateOde`.
12. Effects: `Assign`/`AddTo` target must be a state → `UnknownState{context:"event <idx> effect <j>"}`. `Emit{port}` and `Refractory` are only allowed under `Trigger::When` → `EffectNotAllowed`. `Emit{port}` port must be in `spike_out` → `BadPort{context:"event <idx> effect <j>"}`. `Trigger::OnInputSpike(port)` port must be in `spike_in` → `BadPort{context:"event <idx> condition"}`.
13. Normalize: replace every `Call("pow",[a,b])` with `Bin(Pow,a,b)` (recursively, including inside `If` and `Cond`) in inits, ODE rhs, event conditions and effect values. A1: the same pass (`expr::normalize_sites`) rewrites every `Call(rand_f,[seed])` into the private form `Call(rand_f,[seed, Num(site)])`, numbering sites in the order of loader contract 0.9 (ODEs are normalized in `ir.odes` order, then placed in state declaration order). `Model.ctx` = any normalized expression calls a `rand_*` or references `idx`/`pop_size`.
14. Solver-specific: if effective solver is `ExactLinear`, run §5.3 check for each ODE (state decl order) → `NotExactLinear`.
15. `clamped` = union over `When` rules containing at least one `Refractory` effect of their `Assign` targets. `has_refractory` = any `Refractory` effect exists.
16. Compute baked effective values (override else default), then hash and module name (§8).

States without an ODE are allowed (held constant by `step!`, changed only by events). Components with zero states are allowed.

---

## §4 Expression layer (`src/expr.rs`)

### 4.1 Simplifying constructors (used only by §5; never applied to IR expressions that are printed directly)

`is_zero(e)` ⇔ `e == Num(c)` with `c == 0.0` (true for `-0.0`). `is_one(e)` ⇔ `Num(c)` with `c == 1.0`. `num(c)` returns `Num(0.0)` if `c == 0.0` else `Num(c)` (normalizes `-0.0`).

- `add(x,y)`: both `Num` → `num(a+b)`; `is_zero(x)` → `y`; `is_zero(y)` → `x`; else `Bin(Add,x,y)`.
- `sub(x,y)`: both `Num` → `num(a-b)`; `is_zero(y)` → `x`; `is_zero(x)` → `neg(y)`; else `Bin(Sub,x,y)`.
- `mul(x,y)`: both `Num` → `num(a*b)`; `is_zero(x) || is_zero(y)` → `Num(0.0)`; `is_one(x)` → `y`; `is_one(y)` → `x`; else `Bin(Mul,x,y)`.
- `div(x,y)`: both `Num` and `b != 0.0` → `num(a/b)`; `is_zero(x)` → `Num(0.0)`; `is_one(y)` → `x`; else `Bin(Div,x,y)`.
- `neg(x)`: `Num(c)` → `num(-c)`; `Neg(y)` → `*y`; else `Neg(x)`.

No folding of `Pow` or `Call` (Rust `powf` and Julia `^` may differ in the last ulp).

### 4.2 Other helpers
- `normalize(e) -> Expr` (pow → Bin(Pow)); `normalize_cond`.
- `contains_var(e, name) -> bool` (recurses into `If` conditions).
- `cond_contains_var`.
- `Deps`: `struct Deps { states: BTreeSet<String>, inputs: bool, live: bool, baked: bool, time: bool, dt: bool }` computed by `deps(e, &vars)`; `fn hoistable(&self) -> bool { self.states.is_empty() && !self.inputs }`.

---

## §5 Symbolic linearity analysis (`src/linear.rs`)

### 5.1 Purpose
For an ODE `dx/dt = f(...)`, decide whether `f` is affine in `x`: `f ≡ a·x + b` where `a` and `b` do not contain `x`. If so, return the coefficient expressions `(a, b)`.

### 5.2 Algorithm `lin(e: &Expr, x: &str) -> Option<(Expr, Expr)>`

Structural recursion on the (pow-normalized) `Expr`, building results only with the §4.1 constructors:

| `e` | result |
|---|---|
| `Num(c)` | `(Num(0.0), num(c))` |
| `Var(x)` | `(Num(1.0), Num(0.0))` |
| `Var(other)` | `(Num(0.0), Var(other))` |
| `Neg(u)` | `(neg(a_u), neg(b_u))` |
| `Bin(Add,u,v)` | `(add(a_u,a_v), add(b_u,b_v))` |
| `Bin(Sub,u,v)` | `(sub(a_u,a_v), sub(b_u,b_v))` |
| `Bin(Mul,u,v)` | if `is_zero(a_u)`: `(mul(b_u,a_v), mul(b_u,b_v))`; else if `is_zero(a_v)`: `(mul(a_u,b_v), mul(b_u,b_v))`; else `None` |
| `Bin(Div,u,v)` | if `!contains_var(v,x)`: `(div(a_u, v), div(b_u, v))`; else `None` |
| `Bin(Pow,u,v)` | if neither contains `x`: `(Num(0.0), e.clone())`; else `None` |
| `Call(..)` | if no arg contains `x`: `(Num(0.0), e.clone())`; else `None` |
| `If(c,u,v)` | if neither `c`, `u`, `v` contains `x`: `(Num(0.0), e.clone())`; else `None` |

Notes: (1) In `Div` the denominator `v` is used as-is (not its `b` part) because it does not contain `x`. (2) `a` is "symbolically zero" iff `is_zero(a)` after construction. (3) The analysis is conservative: `x*x/x`, `x^1` or `if` on `x` are reported nonlinear. (4) `a` may still depend on other states, inputs or params; §5.3/§10 classify that with `Deps`.

Worked results (these are unit tests, see §13):
- LIF `(v_rest - v)/tau_m + i_syn/c_m`, x=`v`: `a = Bin(Div, Num(-1.0), Var tau_m)`, `b = Bin(Add, Bin(Div, Var v_rest, Var tau_m), Bin(Div, Var i_syn, Var c_m))`.
- Synapse `-g / tau_syn` (`Bin(Div, Neg(Var g), Var tau_syn)`), x=`g`: `a = Bin(Div, Num(-1.0), Var tau_syn)`, `b = Num(0.0)`.
- Gating `(m_inf - m)/tau` (x=`m`): `a = Bin(Div, Num(-1.0), Var tau)`, `b = Bin(Div, Var m_inf, Var tau)`.
- Rate form `alpha*(1 - m) - beta*m` (x=`m`): `a = Bin(Sub, Bin(Mul, Var alpha, Num(-1.0)), Var beta)`, `b = Var alpha`.
- Izhikevich `u`: `a*(b*v - u)` (x=`u`, where `a`,`b` are params): `a = Bin(Mul, Var a, Num(-1.0))`, `b = Bin(Mul, Var a, Bin(Mul, Var b, Var v))`.
- Nonlinear (→ `None`): `v*v`, `exp(v)`, `v/v`, `v^2`, `If(Gt(v,0),1,0)`, `0.04*v^2 + 5*v`.

### 5.3 ExactLinear admissibility (validation step 14)
For each ODE state `x` (state decl order): `lin(rhs, x)` must be `Some((a,b))` else `NotExactLinear{state, reason:"rhs is not affine in <x>"}`. Then `Deps` of `a` and of `b` must have empty `states` (else reason `"coefficient depends on state <s>"` with the first state name in BTreeSet order) and `time == false` (else reason `"coefficient depends on time t"`). Inputs, params and `dt` are allowed (inputs are constant over a step, so the propagator is exact under zero-order hold).

### 5.4 The propagator (why it is exact)
With `a`, `b` constant over `[t, t+dt]`: `x(t+dt) = e^{a·dt} x(t) + φ(a,dt)·b`, `φ(a,dt) = (e^{a·dt} − 1)/a = expm1(a·dt)/a`, `φ(0,dt) = dt`. For LIF `a = −1/τ_m` so `E = exp(−dt/τ_m)`. The generated helper `_phi1(a, dt)` implements φ with the `a == 0.0` branch (avoids 0/0 when a live param makes `a` vanish at runtime). ExpEuler (Rush–Larsen) uses the same formula with `a`, `b` evaluated from step-start values of the *other* states.

---

## §6 Julia expression printer (`src/emit.rs`)

### 6.1 `Env`
`pub struct Env { map: HashMap<String, String> }` maps IR variable names to Julia tokens. Built per context by `module.rs`/`solver.rs` (§7.2). Looking up a name absent from the env is a programmer bug: `panic!` (validation guarantees presence).

### 6.2 f64 formatting `fn jl_f64(x: f64) -> String` (finite only; validation guarantees it)
1. If `x == 0.0` return `"0.0"` (drops the sign of `-0.0`).
2. `s = format!("{:?}", x)` (Rust shortest round-trip; e.g. `20.0`, `0.04`, `1e-7`, `1e16`, `-65.0`).
3. If `s` contains neither `'.'` nor `'e'`, append `".0"`.
Julia parses all of these as the identical `Float64`. In constants tuples and `const K_x = ...`, use `jl_f64` as is (negative without parens). In expressions, a negative literal is printed as `"(" + jl_f64(x) + ")"`.

### 6.3 Precedence printer
`prec(e)`: `Num` → 10, `Var` → 10, `Call` → 10, `If` → 10, `Neg` → 3, `Bin(Add|Sub)` → 1, `Bin(Mul|Div)` → 2, `Bin(Pow)` → 4.

`emit(e, env, ctx) = if prec(e) < ctx { "(" + raw(e) + ")" } else { raw(e) }`, top level uses `ctx = 0`.

`raw(e)`:
- `Num(c)`: `c >= 0` (or zero) → `jl_f64(c)`; `c < 0` → `"(" + jl_f64(c) + ")"`.
- `Var(n)` → `env[n]`.
- `Bin(Add,l,r)` → `emit(l,1) + " + " + emit(r,2)`; `Sub` → `emit(l,1) + " - " + emit(r,2)`.
- `Bin(Mul,l,r)` → `emit(l,2) + " * " + emit(r,3)`; `Div` → `emit(l,2) + " / " + emit(r,3)`.
- `Bin(Pow,l,r)` → `emit(l,5) + "^" + exp_str`, where `exp_str` = if `r == Num(k)` with `k.fract() == 0.0 && k.abs() <= 16.0`: `format!("{}", k as i64)` for `k >= 0`, `format!("({})", k as i64)` for `k < 0`; else `emit(r,4)`.
- `Neg(u)` → `"-" + emit(u,4)`.
- `Call(f,args)`: `exp→exp`, `ln→log`, `sqrt→sqrt`, `abs→abs`, `tanh→tanh`, `min→min`, `max→max`, `clamp→clamp`, `sigmoid→_sigmoid`, `heaviside→_heaviside`, `sin→sin`, `cos→cos` (A1); output `name + "(" + args.map(|a| emit(a,0)).join(", ") + ")"`. (`pow` never reaches here after normalization; if it does, print as `Bin(Pow)`.)
- A1, normalized `Call(rand_f,[seed, Num(site)])`: `rand_uniform`/`rand_normal` → `"_" + f + "(" + emit(seed,0) + ", " + site + ", i0 + i - 1, nstep)"`; `rand_shared` → `"_rand_shared(" + emit(seed,0) + ", " + site + ", nstep)"` (site printed as an integer).
- `If(c,u,v)` → `"(" + cond(c) + " ? " + emit(u,0) + " : " + emit(v,0) + ")"`.

`cond(c)`: `Lt(a,b)` → `emit(a,0) + " < " + emit(b,0)`; `Le` `" <= "`; `Gt` `" > "`; `Ge` `" >= "`; `And(x,y)` → `"(" + cond(x) + " && " + cond(y) + ")"`; `Or` → `"(" + cond(x) + " || " + cond(y) + ")"`; `Not(x)` → `"!(" + cond(x) + ")"`.

This printer preserves the IR tree exactly (no reassociation), which matters for bit-reproducibility: `a + (b + c)` keeps its parentheses.

Precedence test table (env maps `a,b,c` to themselves) — exact expected strings:

| Expr | Output |
|---|---|
| `Add(a, Add(b,c))` | `a + (b + c)` |
| `Add(Add(a,b), c)` | `a + b + c` |
| `Sub(a, Sub(b,c))` | `a - (b - c)` |
| `Mul(Add(a,b), c)` | `(a + b) * c` |
| `Div(a, Mul(b,c))` | `a / (b * c)` |
| `Div(Mul(a,b), c)` | `a * b / c` |
| `Pow(a, Pow(b,c))` | `a^b^c` |
| `Pow(Pow(a,b), c)` | `(a^b)^c` |
| `Neg(Pow(a, Num 2))` | `-a^2` |
| `Pow(Neg(a), Num 2)` | `(-a)^2` |
| `Neg(Add(a,b))` | `-(a + b)` |
| `Neg(Neg(a))` | `-(-a)` |
| `Mul(a, Neg(b))` | `a * -b` |
| `Sub(a, Neg(b))` | `a - -b` |
| `Num(-3)` | `(-3.0)` |
| `Num(-0.0)` | `0.0` |
| `Pow(a, Num 0.5)` | `a^0.5` |
| `Pow(a, Num -2)` | `a^(-2)` |
| `Pow(a, Num 17)` | `a^17.0` |
| `Pow(Num -2, Num 2)` | `(-2.0)^2` |
| `Mul(Num 2, a)` | `2.0 * a` |
| `Call exp(Add(a,b))` | `exp(a + b)` |
| `Call ln(a)` | `log(a)` |
| `Call sigmoid(a)` | `_sigmoid(a)` |
| `Call heaviside(a)` | `_heaviside(a)` |
| `Call clamp(a,b,c)` | `clamp(a, b, c)` |
| `normalize(Call pow(a,b))` | `a^b` |
| `If(And(Lt(a,b), Not(Ge(a,c))), a, Neg(b))` | `((a < b && !(a >= c)) ? a : -b)` |
| `Num(1e-7)` | `1e-7` |
| `Num(0.04)` | `0.04` |

### 6.4 Julia string literal `fn jl_str(s) -> String`
`"` + s with `\` → `\\`, `"` → `\"`, `$` → `\$` + `"`. (Validation already restricts to printable ASCII.) Tuples of strings: `("a", "b")`.

### 6.5 Tuple formatting `fn jl_tuple(items: &[String]) -> String`
0 items → `()`; 1 item → `(x,)`; n items → `(a, b, c)`.

---

## §7 Naming and mangling (`src/names.rs`)

### 7.1 Identifier prefixes (no collisions possible because IR names are unique and prefixes are disjoint)

| IR entity | Julia token |
|---|---|
| state `x`, current value | `s_x` |
| state `x`, new value | `n_x` |
| live param `k` | `p_k` (local loaded from `p[idx]`) |
| baked param `k` | `K_k` (module `const`) |
| continuous input port `q` | `x_q` (local loaded from `X[i, col]`) |
| linear coefficients / propagators for state `x` | `a_x`, `b_x`, `E_x`, `F_x` |
| RK4 stages for state `x` | `k1_x` … `k4_x`, `y2_x`, `y3_x`, `y4_x` |
| spike counter for out port index `k` | `nsp_k` (k = 1-based integer) |
| builtin `t` | `t` (integration, on_*), `te` (event pass of `step!`, defined as `te = t + dt`) |
| builtin `dt` | `dt` |
| `idx`, `pop_size` (A1) | `Float64(i0 + i - 1)`, `Float64(npop)` |
| fixed locals | `N`, `i`, `refr`, `port`; with `HAS_CTX_ARGS` also `i0`, `npop`, `nstep` |

### 7.2 Env construction
- Base env: every live param → `p_<n>`, every baked param → `K_<n>`, every input port → `x_<n>`, `dt` → `dt`, `t` → `t`, every state → `s_<n>`, `idx` → `Float64(i0 + i - 1)`, `pop_size` → `Float64(npop)`.
- A1 hoisting: `Deps.instance` is set by `idx` and by `rand_uniform`/`rand_normal` calls; `hoistable()` also requires `!instance`. `pop_size` and `rand_shared` are hoistable (they do not depend on the instance).
- A1 emission (only when `Model.ctx`): `const HAS_CTX_ARGS = true` after `HAS_ON_INPUT_SPIKE`; an RNG prelude after the standard prelude (`_GAMMA`, `_mix64`, `_sm64`, `_u53`, `_skey`, `_rand_uniform`, `_rand_shared`, `_rand_normal`, `_nstep`, `_ctxerr`, `_ctxcheck`); each entry point with the context signature (`init!` checks `_ctxcheck(i0, N, npop)` and sets `nstep = -1`; `step!` checks after the SPK check; `on_*!` with rules check after `_check`), each followed by a one-line legacy method. Goldens: `tests/golden/rng_events.jl`, `tests/golden/noisy_lif.jl` (fixtures `tests/fixtures/*.bn`, compiled by `bionet-dsl`, a dev-dependency).
- RK4 stage env j ∈ {2,3,4}: every ODE state `x` → `y{j}_x`; non-ODE states stay `s_x`; `t` → `(t + 0.5 * dt)` for j=2,3 and `(t + dt)` for j=4. (Stage 1 = base env.)
- Event-pass env in `step!`: base env with `t` → `te`.

### 7.3 Sanitized id: chars of `ir.id` outside `[A-Za-z0-9]` → `_`; truncate to 40 chars; empty → `component`. Examples: `bionet.test.lif` → `bionet_test_lif`; `bionet.syn.exp_cond` → `bionet_syn_exp_cond`.

### 7.4 Kind and solver text
Kind lowercase: `neuron synapse input plasticity adapter instrument`. Solver snake: `exact_linear exp_euler euler rk4`. Port type symbol: the `PortType` variant name, e.g. `:Current`, `:Conductance`.

---

## §8 Content hash and module name (`src/hash.rs`)

- FNV-1a 64: offset basis `0xcbf29ce484222325`, prime `0x100000001b3`; for each byte: `h ^= byte; h = h.wrapping_mul(prime)`.
- Canonical input bytes, concatenated:
  1. `b"bionet-codegen-julia\0"`
  2. `CODEGEN_VERSION` bytes, then `b"\0"`
  3. `serde_json::to_string(&ir_clone)` where `ir_clone` = `ir.clone()` with `didactic = Didactic::default()` (didactic text does not affect code), then `b"\0"`
  4. `format!("solver={:?};baked={}", effective_solver, baked.iter().map(|(n,v)| format!("{}={:?}", n, v)).collect::<Vec<_>>().join(","))` with baked in decl order and effective values.
- `hash = format!("{:016x}", h)`.
- `module_name = format!("BN_{}_{}", sanitized_id, hash)`.

Consequences (tested): override equal to default ⇒ same hash; `solver_override == Some(ir.solver)` ⇒ same hash as `None`; didactic edits ⇒ same hash; any param default change ⇒ different hash.

---

## §9 Module template (`src/module.rs`)

`emit_module(&Model) -> Result<String, CodegenError>` builds the text with `String` + `push_str`; lines end with `\n`; indentation is 4 spaces per level; no trailing spaces; file ends with `end # module\n`. Sections in this exact order, separated by exactly one blank line where shown in the golden files (§12 is authoritative for whitespace):

1. Header (3 comment lines):
   ```
   # Generated by bionet-codegen-julia {CODEGEN_VERSION}. DO NOT EDIT.
   # component: {id} v{version} ({kind}), solver: {solver_snake}
   # content hash: {hash}
   ```
   then `module {module_name}`, blank line.
2. Meta consts: `CODEGEN_VERSION`, `COMPONENT_ID`, `COMPONENT_VERSION`, `CONTENT_HASH`, `SOLVER`, `MAX_DT`; blank line.
3. Interface consts in this order: `NSTATE`, `STATE_NAMES`, `NLIVE`, `LIVE_PARAM_NAMES`, `LIVE_PARAM_DEFAULTS`, `LIVE_PARAM_MIN`, `LIVE_PARAM_MAX`, `NBAKED`, `BAKED_PARAM_NAMES`, `BAKED_PARAM_VALUES`, `NIN`, `IN_PORT_NAMES`, `IN_PORT_TYPES`, `NSPKIN`, `SPIKE_IN_PORT_NAMES`, `NSPKOUT`, `SPIKE_OUT_PORT_NAMES`, `NOUT`, `OUT_PORT_NAMES`, `OUT_PORT_TYPES`, `OUT_PORT_STATE_COLS`, `HAS_REFRACTORY`, `HAS_ON_PRE`, `HAS_ON_POST`, `HAS_ON_INPUT_SPIKE`; blank line. Unbounded min → `-Inf`, max → `Inf`. `OUT_PORT_STATE_COLS` holds integers (`(1,)`).
4. Baked consts block (only if `NBAKED > 0`): one line `const K_<name> = <jl_f64(value)>` per baked param, decl order; blank line.
5. Prelude (fixed text, verbatim):
   ```julia
   @inline _sigmoid(x::Float64) = 1.0 / (1.0 + exp(-x))
   @inline _heaviside(x::Float64) = ifelse(x >= 0.0, 1.0, 0.0)
   @inline _phi1(a::Float64, dt::Float64) = a == 0.0 ? dt : expm1(a * dt) / a
   @inline _steps(d::Float64, dt::Float64) = round(Int32, clamp(d / dt, 0.0, 1.0e9), RoundNearestTiesAway)
   @noinline _dimerr() = throw(DimensionMismatch("bionet: array shapes do not match the module interface"))

   @inline function _check(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64})
       N = size(S, 1)
       (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE && size(X, 1) == N && size(X, 2) == NIN) || _dimerr()
       return N
   end

   default_params() = Float64[LIVE_PARAM_DEFAULTS...]

   alloc_buffers(N::Int) = (S = zeros(Float64, N, NSTATE), R = zeros(Int32, N), X = zeros(Float64, N, NIN), SPK = zeros(Int32, N, NSPKOUT), nspk = zeros(Int, NSPKOUT))
   ```
   blank line.
6. `init!` (§9.1), blank line.
7. `step!` (§9.2, §10, §11), blank line.
8. `on_pre!`, blank, `on_post!`, blank, `on_input_spike!` (§11.3), blank line.
9. `end # module`.

"Live param loads" (used in several functions) = one line per live param in decl order: `    p_<name> = p[<idx>]` (indented to function-body level).

### 9.1 `init!`
```
function init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE) || _dimerr()
    <live param loads>
    @inbounds for i in 1:N
        for each state x (decl order):  s_x = <emit(init_x, base env, 0)>
        for each state x (decl order):  S[i, <col>] = s_x
        R[i] = Int32(0)
    end
    return nothing
end
```
(Order inside the loop: all `s_x = ...` lines first, then all stores, then `R[i] = Int32(0)`.)

### 9.2 `step!` skeleton
```
function step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64)
    N = _check(S, R, p, X)
    (size(SPK, 1) == N && size(SPK, 2) == NSPKOUT && length(nspk) == NSPKOUT) || _dimerr()
    <live param loads>
    [hoisted block]       # §10.1, only if it has at least one line
    [integration block]   # §10, only if the component has at least one ODE
    [event block]         # §11, only if the component has at least one When rule
    [else, for each spike out port k: "    nspk[k] = 0"]   # only when no When rules and NSPKOUT > 0
    return nothing
end
```

---

## §10 Solver templates (`src/solver.rs`)

Let `ode_states` = states that have an ODE, in state decl order. All new values `n_x` are computed from step-start values (`s_*`), then stored. `clamped(x)` ⇔ `x ∈ model.clamped`. `REFR` = `!model.clamped.is_empty()`.

### 10.1 Hoisted block (ExactLinear and ExpEuler only)
For each `x` in `ode_states` with `lin(rhs,x) = Some((a,b))` and `!is_zero(a)` (for ExpEuler: only states that are linear, see 10.4), if `deps(a).hoistable()`:
```
    a_x = <emit(a, base env, 0)>
    E_x = exp(a_x * dt)
    F_x = _phi1(a_x, dt)          # only if !is_zero(b)
```
then, if `!is_zero(b)` and `deps(b).hoistable()`: `    b_x = <emit(b, base env, 0)>`. If the block has ≥1 line, it is preceded by the line `    # hoisted step constants`. States are processed in `ode_states` order, all lines of one state before the next.

### 10.2 Integration block (common frame)
```
    # integrate
    @inbounds @simd for i in 1:N
        refr = R[i] > Int32(0)                    # only if REFR
        s_x = S[i, <col>]                         # every state, decl order
        x_q = X[i, <col>]                         # every continuous input port, decl order
        <per-solver lines>
        S[i, <col>] = n_x                         # every x in ode_states, decl order
    end
```

### 10.3 ExactLinear per-solver lines (for each `x` in `ode_states`, in order; `(a,b) = lin(rhs,x)` guaranteed Some)
- If `is_zero(a)`: `UPD = if is_zero(b) { "s_x" } else { "s_x + dt * " + emit(b, base, 3) }`.
- Else:
  - if `a` not hoistable: lines `a_x = ...`, `E_x = exp(a_x * dt)`, and `F_x = _phi1(a_x, dt)` if `!is_zero(b)`.
  - if `!is_zero(b)` and `b` not hoistable: line `b_x = <emit(b, base, 0)>`.
  - `UPD = if is_zero(b) { "E_x * s_x" } else { "E_x * s_x + F_x * b_x" }`.
- Final line: if `clamped(x)`: `n_x = refr ? s_x : (UPD)`; else `n_x = UPD`.

### 10.4 ExpEuler (Rush–Larsen)
Same as 10.3 for every `x` whose `lin(rhs,x)` is `Some`. If `lin` is `None` (nonlinear in `x`): forward-Euler line `UPD = "s_x + dt * " + emit(rhs, base, 3)`, then the clamp rule. The hoisted block only considers linear states. (So for a linear ODE ExpEuler emits the same code as ExactLinear; the difference is that ExpEuler permits `a`/`b` to depend on other states and `t`, evaluated at step start.)

### 10.5 Euler
For each `x`: `UPD = "s_x + dt * " + emit(rhs, base, 3)`; clamp rule. No hoisted block.

### 10.6 Rk4
No hoisted block. Lines, grouped by stage over all `x` in `ode_states`:
```
k1_x = RHS1            (for every x)
y2_x = s_x + (0.5 * dt) * k1_x      (for every x)
k2_x = RHS2            (for every x; env stage 2)
y3_x = s_x + (0.5 * dt) * k2_x
k3_x = RHS3            (env stage 3)
y4_x = s_x + dt * k3_x
k4_x = RHS4            (env stage 4)
n_x = s_x + (dt / 6.0) * (k1_x + 2.0 * k2_x + 2.0 * k3_x + k4_x)
```
`RHSj` = `emit(rhs, env_j, 0)`; if `clamped(x)`: `refr ? 0.0 : (` + that + `)` (stages then see a constant clamped state and `n_x` equals `s_x` exactly). No clamp wrapper on `n_x` for Rk4.

### 10.7 Expected lines for the LIF fixture under each solver (integration test `solver_variants`)
Each line below must appear verbatim (with 8 leading spaces inside the loop, 4 in the hoisted block) in the generated LIF source with `solver_override` set:
- ExactLinear and ExpEuler: `    a_v = (-1.0) / p_tau_m`, `    E_v = exp(a_v * dt)`, `    F_v = _phi1(a_v, dt)`, `        b_v = p_v_rest / p_tau_m + x_i_syn / K_c_m`, `        n_v = refr ? s_v : (E_v * s_v + F_v * b_v)`; and `const SOLVER = :exp_euler` for ExpEuler.
- Euler: `        n_v = refr ? s_v : (s_v + dt * ((p_v_rest - s_v) / p_tau_m + x_i_syn / K_c_m))`; source does not contain `# hoisted`.
- Rk4:
  ```
          k1_v = refr ? 0.0 : ((p_v_rest - s_v) / p_tau_m + x_i_syn / K_c_m)
          y2_v = s_v + (0.5 * dt) * k1_v
          k2_v = refr ? 0.0 : ((p_v_rest - y2_v) / p_tau_m + x_i_syn / K_c_m)
          y3_v = s_v + (0.5 * dt) * k2_v
          k3_v = refr ? 0.0 : ((p_v_rest - y3_v) / p_tau_m + x_i_syn / K_c_m)
          y4_v = s_v + dt * k3_v
          k4_v = refr ? 0.0 : ((p_v_rest - y4_v) / p_tau_m + x_i_syn / K_c_m)
          n_v = s_v + (dt / 6.0) * (k1_v + 2.0 * k2_v + 2.0 * k3_v + k4_v)
  ```

### 10.8 Expected lines for the Izhikevich fixture (§13.1 `izh`)
- Rk4 (its own solver): contains `        k1_v = 0.04 * s_v^2 + 5.0 * s_v + 140.0 - s_u + x_i_in`, `        k1_u = p_a * (p_b * s_v - s_u)`, `        k2_v = 0.04 * y2_v^2 + 5.0 * y2_v + 140.0 - y2_u + x_i_in`, `        n_u = s_u + (dt / 6.0) * (k1_u + 2.0 * k2_u + 2.0 * k3_u + k4_u)`; no `refr`.
- ExpEuler: hoisted `    a_u = p_a * (-1.0)`, `    E_u = exp(a_u * dt)`, `    F_u = _phi1(a_u, dt)`; loop lines in this order:
  ```
          s_v = S[i, 1]
          s_u = S[i, 2]
          x_i_in = X[i, 1]
          n_v = s_v + dt * (0.04 * s_v^2 + 5.0 * s_v + 140.0 - s_u + x_i_in)
          b_u = p_a * (p_b * s_v)
          n_u = E_u * s_u + F_u * b_u
          S[i, 1] = n_v
          S[i, 2] = n_u
  ```
- ExactLinear: `generate` returns `Err(NotExactLinear{state:"v", reason:"rhs is not affine in v"})`.
- init lines: `        s_v = (-65.0)`, `        s_u = p_b * s_v`.

---

## §11 Event templates

### 11.1 Event block in `step!` (only if ≥1 `When` rule)
```
    # events
    te = t + dt                                   # only if any When condition or effect value references "t"
    nsp_k = 0                                     # for each spike out port k = 1..NSPKOUT
    @inbounds for i in 1:N
        refr = R[i] > Int32(0)                    # only if has_refractory
        if refr                                   # only if has_refractory
            R[i] -= Int32(1)
        end
        s_x = S[i, <col>]                         # every state, decl order
        x_q = X[i, <col>]                         # every continuous input port, decl order
        <for each When rule in IR order: rule block>
    end
    nspk[k] = nsp_k                               # for each spike out port k
```
Rule block (event-pass env, `t` → `te`):
```
        if <cond(c)>                       # rule has no Refractory effect
        if !refr && (<cond(c)>)            # rule has a Refractory effect
            <effect lines, in order>
            S[i, <col>] = s_x              # for each state that is an Assign/AddTo target in this rule, state decl order, deduplicated
        end
```

### 11.2 Effect lines (indentation = inside the `if`)
- `Assign{state:x, value}` → `s_x = <emit(value, env, 0)>`
- `AddTo{state:x, value}` → `s_x = s_x + <emit(value, env, 2)>`
- `Emit{port}` (k = 1-based index in `spike_out`) → two lines: `nsp_k += 1` and `SPK[nsp_k, k] = Int32(i)`
- `Refractory{duration}` → `R[i] = _steps(<emit(duration, env, 0)>, dt)`

### 11.3 `on_pre!`, `on_post!`, `on_input_spike!`
Signatures (exact):
```
function on_pre!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
function on_post!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
function on_input_spike!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, port::Int, i::Int, t::Float64, dt::Float64)
```
If the function has no rules, its body is the single line `    return nothing`. Otherwise (base env, `t` → `t`):
```
    _check(S, R, p, X)
    <live param loads>
    s_x = S[i, <col>]          # every state
    x_q = X[i, <col>]          # every continuous input port
    <effect lines of all matching rules, IR order>     (on_pre!/on_post!)
    S[i, <col>] = s_x          # every state targeted by any of these rules, decl order, dedup
    return nothing
```
For `on_input_spike!` the effect lines and stores are grouped per spike-in port index `k` that has rules (ascending `k`): first group `    if port == k`, subsequent groups `    elseif port == k`, closed by `    end`; inside each group: effect lines (8 spaces) then that group's stores (8 spaces). Ports with no rules get no branch.

---

## §12 Golden files

Golden files contain the literal placeholder `{{HASH}}`; the golden test replaces every occurrence with the generated `hash` before comparing, and normalizes `\r\n` → `\n` in the golden text (the repo lives on a Windows mount). The golden text is the spec; do not add a "bless" mode. Copy each block below verbatim into the file (the file ends with a single `\n` after `end # module`).

### 12.1 Fixture `lif` (Rust, in `tests/all/fixtures.rs`)
```
id "bionet.test.lif", name "lif", kind Neuron, version "0.1.0", rung 4,
params (decl order; dim, unit_label, default, min, max, live, doc ""):
  tau_m   Dim::TIME        "ms" 20.0   Some(1.0)   Some(200.0)  live
  v_rest  Dim::VOLTAGE     "mV" -70.0  Some(-90.0) Some(-40.0)  live
  v_reset Dim::VOLTAGE     "mV" -65.0  Some(-90.0) Some(-40.0)  live
  v_th    Dim::VOLTAGE     "mV" -50.0  Some(-70.0) Some(-20.0)  live
  c_m     Dim::CAPACITANCE "pF" 250.0  Some(10.0)  Some(1000.0) recompile (live=false)
  t_ref   Dim::TIME        "ms" 2.0    Some(0.0)   Some(20.0)   live
states: v Dim::VOLTAGE "mV" init Var("v_rest")
ports: In i_syn Current; Out spikes Spikes
odes: v: Bin(Add, Bin(Div, Bin(Sub, Var v_rest, Var v), Var tau_m), Bin(Div, Var i_syn, Var c_m))
solver ExactLinear, max_dt_ms 0.5
events: [ When(Ge(Var v, Var v_th)) -> [Assign{v, Var v_reset}, Emit{spikes}, Refractory{Var t_ref}] ]
differentiable None, didactic: one_sentence "Leaky integrate-and-fire neuron." (other fields default)
```

### 12.2 `tests/golden/lif.jl`
```julia
# Generated by bionet-codegen-julia 0.1.0. DO NOT EDIT.
# component: bionet.test.lif v0.1.0 (neuron), solver: exact_linear
# content hash: {{HASH}}
module BN_bionet_test_lif_{{HASH}}

const CODEGEN_VERSION = "0.1.0"
const COMPONENT_ID = "bionet.test.lif"
const COMPONENT_VERSION = "0.1.0"
const CONTENT_HASH = "{{HASH}}"
const SOLVER = :exact_linear
const MAX_DT = 0.5

const NSTATE = 1
const STATE_NAMES = ("v",)
const NLIVE = 5
const LIVE_PARAM_NAMES = ("tau_m", "v_rest", "v_reset", "v_th", "t_ref")
const LIVE_PARAM_DEFAULTS = (20.0, -70.0, -65.0, -50.0, 2.0)
const LIVE_PARAM_MIN = (1.0, -90.0, -90.0, -70.0, 0.0)
const LIVE_PARAM_MAX = (200.0, -40.0, -40.0, -20.0, 20.0)
const NBAKED = 1
const BAKED_PARAM_NAMES = ("c_m",)
const BAKED_PARAM_VALUES = (250.0,)
const NIN = 1
const IN_PORT_NAMES = ("i_syn",)
const IN_PORT_TYPES = (:Current,)
const NSPKIN = 0
const SPIKE_IN_PORT_NAMES = ()
const NSPKOUT = 1
const SPIKE_OUT_PORT_NAMES = ("spikes",)
const NOUT = 0
const OUT_PORT_NAMES = ()
const OUT_PORT_TYPES = ()
const OUT_PORT_STATE_COLS = ()
const HAS_REFRACTORY = true
const HAS_ON_PRE = false
const HAS_ON_POST = false
const HAS_ON_INPUT_SPIKE = false

const K_c_m = 250.0

@inline _sigmoid(x::Float64) = 1.0 / (1.0 + exp(-x))
@inline _heaviside(x::Float64) = ifelse(x >= 0.0, 1.0, 0.0)
@inline _phi1(a::Float64, dt::Float64) = a == 0.0 ? dt : expm1(a * dt) / a
@inline _steps(d::Float64, dt::Float64) = round(Int32, clamp(d / dt, 0.0, 1.0e9), RoundNearestTiesAway)
@noinline _dimerr() = throw(DimensionMismatch("bionet: array shapes do not match the module interface"))

@inline function _check(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE && size(X, 1) == N && size(X, 2) == NIN) || _dimerr()
    return N
end

default_params() = Float64[LIVE_PARAM_DEFAULTS...]

alloc_buffers(N::Int) = (S = zeros(Float64, N, NSTATE), R = zeros(Int32, N), X = zeros(Float64, N, NIN), SPK = zeros(Int32, N, NSPKOUT), nspk = zeros(Int, NSPKOUT))

function init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE) || _dimerr()
    p_tau_m = p[1]
    p_v_rest = p[2]
    p_v_reset = p[3]
    p_v_th = p[4]
    p_t_ref = p[5]
    @inbounds for i in 1:N
        s_v = p_v_rest
        S[i, 1] = s_v
        R[i] = Int32(0)
    end
    return nothing
end

function step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64)
    N = _check(S, R, p, X)
    (size(SPK, 1) == N && size(SPK, 2) == NSPKOUT && length(nspk) == NSPKOUT) || _dimerr()
    p_tau_m = p[1]
    p_v_rest = p[2]
    p_v_reset = p[3]
    p_v_th = p[4]
    p_t_ref = p[5]
    # hoisted step constants
    a_v = (-1.0) / p_tau_m
    E_v = exp(a_v * dt)
    F_v = _phi1(a_v, dt)
    # integrate
    @inbounds @simd for i in 1:N
        refr = R[i] > Int32(0)
        s_v = S[i, 1]
        x_i_syn = X[i, 1]
        b_v = p_v_rest / p_tau_m + x_i_syn / K_c_m
        n_v = refr ? s_v : (E_v * s_v + F_v * b_v)
        S[i, 1] = n_v
    end
    # events
    nsp_1 = 0
    @inbounds for i in 1:N
        refr = R[i] > Int32(0)
        if refr
            R[i] -= Int32(1)
        end
        s_v = S[i, 1]
        x_i_syn = X[i, 1]
        if !refr && (s_v >= p_v_th)
            s_v = p_v_reset
            nsp_1 += 1
            SPK[nsp_1, 1] = Int32(i)
            R[i] = _steps(p_t_ref, dt)
            S[i, 1] = s_v
        end
    end
    nspk[1] = nsp_1
    return nothing
end

function on_pre!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
    return nothing
end

function on_post!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
    return nothing
end

function on_input_spike!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, port::Int, i::Int, t::Float64, dt::Float64)
    return nothing
end

end # module
```

### 12.3 Fixture `exp_cond` (exponential conductance synapse)
```
id "bionet.syn.exp_cond", name "exp_cond", kind Synapse, version "0.1.0", rung 3,
params:
  tau_syn Dim::TIME        "ms" 5.0  Some(0.1) Some(100.0) live
  w       Dim::CONDUCTANCE "nS" 1.0  Some(0.0) Some(100.0) live
states: g Dim::CONDUCTANCE "nS" init Num(0.0)
ports: Out g Conductance          (bound to state g)
odes: g: Bin(Div, Neg(Var g), Var tau_syn)
solver ExactLinear, max_dt_ms 1.0
events: [ OnPre -> [AddTo{g, Var w}] ]
differentiable None, didactic: one_sentence "Exponentially decaying synaptic conductance."
```

### 12.4 `tests/golden/exp_cond.jl`
```julia
# Generated by bionet-codegen-julia 0.1.0. DO NOT EDIT.
# component: bionet.syn.exp_cond v0.1.0 (synapse), solver: exact_linear
# content hash: {{HASH}}
module BN_bionet_syn_exp_cond_{{HASH}}

const CODEGEN_VERSION = "0.1.0"
const COMPONENT_ID = "bionet.syn.exp_cond"
const COMPONENT_VERSION = "0.1.0"
const CONTENT_HASH = "{{HASH}}"
const SOLVER = :exact_linear
const MAX_DT = 1.0

const NSTATE = 1
const STATE_NAMES = ("g",)
const NLIVE = 2
const LIVE_PARAM_NAMES = ("tau_syn", "w")
const LIVE_PARAM_DEFAULTS = (5.0, 1.0)
const LIVE_PARAM_MIN = (0.1, 0.0)
const LIVE_PARAM_MAX = (100.0, 100.0)
const NBAKED = 0
const BAKED_PARAM_NAMES = ()
const BAKED_PARAM_VALUES = ()
const NIN = 0
const IN_PORT_NAMES = ()
const IN_PORT_TYPES = ()
const NSPKIN = 0
const SPIKE_IN_PORT_NAMES = ()
const NSPKOUT = 0
const SPIKE_OUT_PORT_NAMES = ()
const NOUT = 1
const OUT_PORT_NAMES = ("g",)
const OUT_PORT_TYPES = (:Conductance,)
const OUT_PORT_STATE_COLS = (1,)
const HAS_REFRACTORY = false
const HAS_ON_PRE = true
const HAS_ON_POST = false
const HAS_ON_INPUT_SPIKE = false

@inline _sigmoid(x::Float64) = 1.0 / (1.0 + exp(-x))
@inline _heaviside(x::Float64) = ifelse(x >= 0.0, 1.0, 0.0)
@inline _phi1(a::Float64, dt::Float64) = a == 0.0 ? dt : expm1(a * dt) / a
@inline _steps(d::Float64, dt::Float64) = round(Int32, clamp(d / dt, 0.0, 1.0e9), RoundNearestTiesAway)
@noinline _dimerr() = throw(DimensionMismatch("bionet: array shapes do not match the module interface"))

@inline function _check(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE && size(X, 1) == N && size(X, 2) == NIN) || _dimerr()
    return N
end

default_params() = Float64[LIVE_PARAM_DEFAULTS...]

alloc_buffers(N::Int) = (S = zeros(Float64, N, NSTATE), R = zeros(Int32, N), X = zeros(Float64, N, NIN), SPK = zeros(Int32, N, NSPKOUT), nspk = zeros(Int, NSPKOUT))

function init!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64})
    N = size(S, 1)
    (size(S, 2) == NSTATE && length(R) == N && length(p) == NLIVE) || _dimerr()
    p_tau_syn = p[1]
    p_w = p[2]
    @inbounds for i in 1:N
        s_g = 0.0
        S[i, 1] = s_g
        R[i] = Int32(0)
    end
    return nothing
end

function step!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, SPK::Matrix{Int32}, nspk::Vector{Int}, t::Float64, dt::Float64)
    N = _check(S, R, p, X)
    (size(SPK, 1) == N && size(SPK, 2) == NSPKOUT && length(nspk) == NSPKOUT) || _dimerr()
    p_tau_syn = p[1]
    p_w = p[2]
    # hoisted step constants
    a_g = (-1.0) / p_tau_syn
    E_g = exp(a_g * dt)
    # integrate
    @inbounds @simd for i in 1:N
        s_g = S[i, 1]
        n_g = E_g * s_g
        S[i, 1] = n_g
    end
    return nothing
end

function on_pre!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
    _check(S, R, p, X)
    p_tau_syn = p[1]
    p_w = p[2]
    s_g = S[i, 1]
    s_g = s_g + p_w
    S[i, 1] = s_g
    return nothing
end

function on_post!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, i::Int, t::Float64, dt::Float64)
    return nothing
end

function on_input_spike!(S::Matrix{Float64}, R::Vector{Int32}, p::Vector{Float64}, X::Matrix{Float64}, port::Int, i::Int, t::Float64, dt::Float64)
    return nothing
end

end # module
```

---

## §13 Rust tests

All unit tests live in `#[cfg(test)] mod tests` at the bottom of each `src/*.rs`; integration tests live in the single binary `tests/all/`. Use helpers in each test module to build `Expr` concisely (e.g. `fn v(n:&str)->Expr`, `fn n(c:f64)->Expr`, `fn bin(op, l, r)`).

### 13.1 Fixtures (`tests/all/fixtures.rs`, `pub fn lif() -> ComponentIr`, `pub fn exp_cond() -> ComponentIr`, `pub fn izh() -> ComponentIr`)
`lif` and `exp_cond` as in §12.1/§12.3. `izh` (Izhikevich, multi-state test fixture):
```
id "bionet.test.izh", name "izh", kind Neuron, version "0.1.0", rung 2,
params: a Dim::RATE "1/ms" 0.02 None None live; b Dim::NONE "" 0.2 None None live;
        c Dim::VOLTAGE "mV" -65.0 None None recompile; d Dim::VOLTAGE "mV" 8.0 None None recompile;
        v_peak Dim::VOLTAGE "mV" 30.0 None None live
states: v Dim::VOLTAGE "mV" init Num(-65.0); u Dim::VOLTAGE "mV" init Bin(Mul, Var b, Var v)
ports: In i_in Current; Out spikes Spikes
odes: v: Bin(Add, Bin(Sub, Bin(Add, Bin(Add, Bin(Mul, Num 0.04, Bin(Pow, Var v, Num 2.0)), Bin(Mul, Num 5.0, Var v)), Num 140.0), Var u), Var i_in)
      u: Bin(Mul, Var a, Bin(Sub, Bin(Mul, Var b, Var v), Var u))
solver Rk4, max_dt_ms 0.1
events: [ When(Ge(Var v, Var v_peak)) -> [Assign{v, Var c}, AddTo{u, Var d}, Emit{spikes}] ]
```
Expected event block lines for `izh` (test in `api.rs`):
```
        if s_v >= p_v_peak
            s_v = K_c
            s_u = s_u + K_d
            nsp_1 += 1
            SPK[nsp_1, 1] = Int32(i)
            S[i, 1] = s_v
            S[i, 2] = s_u
        end
```

### 13.2 Unit tests per module (names are binding)
- `names.rs`: `valid_identifiers` (`v`, `_x`, `tau_m2` ok; `2x`, `a-b`, `é`, `""`, 65-char name rejected); `sanitize_id_examples` (§7.3 examples, `"..."` → `"___"`, empty → `component`, 50-char id truncated to 40); `jl_str_escapes` (`a"b$c\d` → `"a\"b\$c\\d"`).
- `expr.rs`: `add_sub_mul_div_neg_rules` (one assertion per rule in §4.1, incl. `neg(Num(0.0)) == Num(0.0)` bitwise positive: check `.is_sign_positive()`); `normalize_pow`; `deps_classification` (LIF rhs: states {v}, inputs, live, baked, !time; `a` of LIF hoistable; `b` of LIF not hoistable).
- `linear.rs`: `lin_lif`, `lin_exp_syn`, `lin_gating`, `lin_rate_form`, `lin_izh_u`, `lin_nonlinear_cases` — exact `Expr` equality with §5.2 worked results.
- `emit.rs`: `f64_format` (`20.0→"20.0"`, `0.1→"0.1"`, `-65.0→"-65.0"`, `-0.0→"0.0"`, `1e-7→"1e-7"`, `0.04→"0.04"`, `1e16` → string that contains `e`, `250.0→"250.0"`); `precedence_table` (every row of §6.3); `tuple_format` (0/1/3 items).
- `hash.rs`: `fnv_known_vectors` (`fnv1a64(b"") == 0xcbf29ce484222325`, `fnv1a64(b"a") == 0xaf63dc4c8601ec8c`, `fnv1a64(b"foobar") == 0x85944171f73967e8`).
- `analyze.rs` (one test per error, each built by mutating a fixture): put `lif()`, `exp_cond()`, `izh()` constructors in `#[cfg(test)] pub(crate) mod test_fixtures` inside `src/lib.rs` (used by all unit tests); `tests/all/fixtures.rs` holds its own identical copy (integration tests cannot see `cfg(test)` items). Tests: `err_bad_identifier` (param `"2x"`), `err_reserved` (state `"t"`), `err_duplicate` (param and state both `"v"`), `err_bad_string` (id with `\n`), `err_unknown_var` (rhs references `"foo"`; context `"ode v"`), `err_unknown_state` (Assign to `"w"`), `err_duplicate_ode`, `err_unknown_function` (`Call("sin",..)`), `err_bad_arity` (`exp` with 2 args), `err_non_finite` (`Num(f64::NAN)` in rhs; param default `INFINITY` → context `"param tau_m"`), `err_not_exact_linear_nonlinear` (izh), `err_not_exact_linear_state_dep` (rhs `-v*g` with state g → reason `"coefficient depends on state g"`), `err_not_exact_linear_time` (rhs `(v_rest - v)/tau_m + t` → reason mentions time), `err_out_port_without_state`, `err_bad_port_emit` (Emit on `i_syn`), `err_emit_in_on_pre`, `err_refractory_in_on_post`, `err_init_ref_forward` (state u init references later state), `err_init_ref_input`, `err_bad_max_dt` (0.0 and NaN), `err_override_*` (unknown, live, duplicate, NaN, out of range); `ok_clamped_set` (LIF clamped = {v}); `ok_izh_clamped_empty`.

### 13.3 Integration tests (`tests/all/*.rs`)
- `golden.rs`: `golden_lif`, `golden_exp_cond`: load `tests/golden/<name>.jl` via `concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/<name>.jl")` with `std::fs::read_to_string`, normalize CRLF, replace `{{HASH}}` with `gm.hash`, `assert_eq!` against `gm.source`. On mismatch, print a line-by-line diff of the first differing line (line number, expected, actual) before panicking.
- `api.rs`:
  - `solver_variants` (§10.7 lines), `izh_variants` (§10.8 and §13.1 event block), `izh_exact_linear_rejected`.
  - `deterministic` (two calls ⇒ identical `GeneratedModule`).
  - `hash_properties`: 16 lowercase hex; module name `BN_bionet_test_lif_<hash>`; didactic change ⇒ same hash; `tau_m` default 20→21 ⇒ different; override `c_m=250.0` ⇒ same as none; override `c_m=300.0` ⇒ different hash and source contains `const K_c_m = 300.0` and `const BAKED_PARAM_VALUES = (300.0,)`; `solver_override=Some(ExactLinear)` ⇒ same as None; `Some(Euler)` ⇒ different.
  - `interface_lif`: assert every field of `gm.interface` for LIF (state_names `["v"]`, live params incl. min/max, baked `[("c_m",250.0)]`, in_ports `[("i_syn", Current)]`, spike_out `["spikes"]`, out_ports empty, has_refractory true, solver ExactLinear, max_dt 0.5); `interface_exp_cond`: out_ports `[{name:"g", ty:Conductance, state_col:1}]`, has_on_pre true; `interface_json_roundtrip`: `serde_json::to_string` then `from_str` equals original, and the JSON of LIF's interface contains `"min":1.0`.
  - `forbidden_tokens`: for sources of lif, exp_cond, izh under all four solvers where valid: none of `eval`, `ccall`, `llvmcall`, `include`, `import`, `using`, `Core.`, `Base.`, `unsafe_`, `@generated`, `Meta.`, `print`, `open(`, `read(`, `write(`, `run(`, `Libc`, `pointer`, `ENV`, `@async`, `Threads`, `Task`, `getfield`, `Symbol(` appears as a substring.
  - `on_input_spike_branches`: IR = lif plus port `In ext Spikes` and `In ext2 Spikes` and rules `OnInputSpike("ext2") -> [AddTo{v, Num 1.0}]`, `OnInputSpike("ext") -> [AddTo{v, Num 2.0}]`; source contains, in order: `    if port == 1`, `        s_v = s_v + 2.0`, `        S[i, 1] = s_v`, `    elseif port == 2`, `        s_v = s_v + 1.0`, `        S[i, 1] = s_v`, `    end`; and `const SPIKE_IN_PORT_NAMES = ("ext", "ext2")`, `const HAS_ON_INPUT_SPIKE = true`.
  - `time_in_event`: lif with an extra rule `When(Gt(Var t, Num 100.0)) -> [Assign{v, Var v_rest}]` ⇒ source contains `    te = t + dt` and `        if te > 100.0`.
  - `no_when_but_spike_port`: lif with events emptied ⇒ source contains `    nspk[1] = 0` and not `# events`; `has_refractory` false; no `refr` in source.
- `cli.rs`: `cli_ok` (spawn `env!("CARGO_BIN_EXE_bionet-codegen-julia")`, write `serde_json::to_string(&lif())` to stdin, exit 0, parse stdout as `GeneratedModule`, equals `generate(&lif(), &GenOpts::default())`); `cli_solver_and_override` (`--solver euler --override c_m=300` ⇒ equals `generate` with the same opts); `cli_codegen_error` (izh with `--solver exact_linear` ⇒ exit 1, stdout JSON `error.code == "NotExactLinear"`); `cli_bad_input` (stdin `"not json"` ⇒ exit 3, code `BadInput`; `--solver bogus` ⇒ exit 3).
- `emit_files.rs`: `emit_fixture_files` — if env var `BIONET_CODEGEN_OUT` is unset, return immediately (test passes). Otherwise create that directory and write: `lif_exact_linear.jl`, `lif_exp_euler.jl`, `lif_euler.jl`, `lif_rk4.jl` (lif with each solver override), `exp_cond.jl`, `izh_rk4.jl`, `izh_euler.jl`, `izh_exp_euler.jl` (each file = `gm.source`), plus `lif.ir.json`, `exp_cond.ir.json`, `izh.ir.json` (serde JSON of the IR).

---

## §14 Julia-side check script (`crates/bionet-codegen-julia/julia/check_generated.jl`)

Run as `~/.juliaup/bin/julia --startup-file=no check_generated.jl <dir>`; uses only the `Test` stdlib; exits non-zero on any failure (wrap everything in one top-level `@testset "bionet codegen" begin ... end`).

Structure:
1. `load(path)`: `host = Module(:Host); Base.include(host, path); nm = only(filter(n -> startswith(String(n), "BN_"), names(host; all=true))); return getglobal(host, nm)`. (The script may use `include`; generated code may not.)
2. All numerics run inside functions that receive module functions as arguments (function barrier), called through `Base.invokelatest`, e.g. `run_lif(step!::F1, init!::F2, p, bufs, I, dt, nsteps) where {F1,F2}`. Read constants via `M.NSTATE` etc. at the top level only.
3. Allocation helper: `measure(f::F, args...) where {F} = (f(args...); @allocated f(args...))`; called as `Base.invokelatest(measure, M.step!, S, R, p, X, SPK, nspk, 0.0, 0.1)`.

Test sets and tolerances:
- **interface** (each module): `M.NSTATE == length(M.STATE_NAMES)`, `length(M.default_params()) == M.NLIVE`, `eltype(M.default_params()) == Float64`, `M.SOLVER` matches file name; buffers from `M.alloc_buffers(4)` have the §0.5 shapes and types.
- **LIF subthreshold vs analytic** (files `lif_exact_linear`, `lif_exp_euler`, `lif_euler`, `lif_rk4`): N = 3, `X[:,1] = [0.0, 100.0, 200.0]` pA, `p = default_params()`, `init!`, dt = 0.1, 1000 steps with `t = (k-1)*dt`. Analytic: `v_inf = v_rest + tau_m*I/c_m` (c_m = 250: −70, −62, −54 mV), `v(t) = v_inf + (v0 - v_inf)*exp(-t/tau_m)`, v0 = −70. Compare after every step at `t = k*dt`; also `nspk[1] == 0` every step. Max abs error tolerance: exact_linear and exp_euler `1e-9` mV; rk4 `1e-8` mV; euler `0.05` mV.
- **Convergence order**: neuron with I = 200 pA. Euler: dt ∈ (0.4, 0.2, 0.1, 0.05), T = 20 ms (50/100/200/400 steps); RK4: dt ∈ (1.6, 0.8, 0.4, 0.2), T = 32 ms (20/40/80/160 steps). `err(dt) = |v_num(T) - v_exact(T)|`; observed orders `log2(err(dt)/err(dt/2))` for the 3 consecutive pairs must lie in `[0.9, 1.1]` (Euler) and `[3.7, 4.3]` (RK4). ExactLinear: `err(dt) <= 1e-10` for dt ∈ (0.4, 0.2, 0.1, 0.05) (order test not applicable: exact).
- **LIF spiking / refractory** (`lif_exact_linear`): N = 1, I = 500 pA (v_inf = −30 mV), dt = 0.1, 2000 steps. Record spike step indices `k` (1-based step count). Expected first spike step `k1 = ceil(Int, tau_m*log((v_inf - v0)/(v_inf - v_th))/dt)` (= 139); expected inter-spike steps `round(Int, t_ref/dt) + ceil(Int, tau_m*log((v_inf - v_reset)/(v_inf - v_th))/dt)` (= 20 + 112 = 132), exactly, for every ISI. After each spike step, `S[1,1] == v_reset` exactly and stays exactly `v_reset` for the next 20 steps. Analytic continuous ISI = `t_ref + tau_m*log(35/20)` = 13.19 ms; measured 13.2 ms (state the dt-quantization in a comment).
- **Allocation and inference** (every module): after warm-up, `measure(step!, …) == 0`, `measure(init!, …) == 0`, `measure(on_pre!, …, 1, 0.0, 0.1) == 0`; `@inferred` on `step!` call returns `nothing`.
- **exp_cond**: N = 2, `p = default_params()` (tau_syn = 5, w = 1), `init!`, `on_pre!(…, 1, 0.0, 0.1)` once, then 100 steps dt = 0.1: `g1(k) = exp(-k*dt/5)` with rel. error `<= 1e-12`; instance 2 stays exactly 0.0. Linearity: a second `on_pre!` on instance 1 at step 50 ⇒ `g1 = exp(-k dt/5) + exp(-(k-50) dt/5)` for k ≥ 50, same tolerance. `M.OUT_PORT_STATE_COLS == (1,)`.
- **izh** (rk4, euler, exp_euler): N = 1, I = 10, dt = 0.1, 2000 steps: ≥ 3 spikes for each; at each spike step `S[1,1] == -65.0` exactly; no NaN in `S`. First spike time of `izh_rk4` at dt = 0.1 (2000 steps) and at dt = 0.025 (8000 steps) differ by ≤ 1.0 ms.
- **dimension errors**: calling `step!` with `p` of wrong length throws `DimensionMismatch` (`@test_throws`).

Print a one-line summary per file (`max err`, `orders`) with `println` (the script may print; generated code may not).

---

## §15 CLI binary (`src/bin/bionet-codegen-julia.rs`)

- Parse `std::env::args().skip(1)` by hand: `--solver <s>` (`exact_linear|exp_euler|euler|rk4`), `--override <NAME=VALUE>` (repeatable; `VALUE` parsed with `str::parse::<f64>`), `--help` (print usage to stdout, exit 0). Unknown flag, missing value, bad solver, bad override syntax ⇒ exit 3 with `BadInput` JSON.
- Read all of stdin; `serde_json::from_str::<ComponentIr>`; failure ⇒ exit 3 `BadInput`.
- Call `generate`; Ok ⇒ print `serde_json::to_string(&gm)` + `\n`, exit 0; Err(e) ⇒ print `{"error":{"code":e.code(),"message":e.to_string()}}` built with `serde_json::json!`, exit 1.
- Use `std::process::exit` only after flushing stdout.

---

## §16 Ordered steps (each ends with its verification)

Verification commands are in §17 (`CHECK` = `dn1-build check` from the copy root; `TEST <filter>` = nextest on dn1 for this crate with a filter).

1. **Working copy + skeleton.** Create the copy (§1.1), `Cargo.toml` (§1.3), `src/lib.rs` with module declarations, all modules as empty files except `error.rs` (full §2.1), `GenOpts`, `GeneratedModule`, `generate` returning `todo!()`; empty `src/bin` main that prints usage; `tests/all/main.rs` with empty submodules. Verify: `CHECK` passes.
2. **names.rs + emit.rs formatting helpers** (`valid_identifier`, `sanitize_id`, `jl_str`, `jl_tuple`, `jl_f64`). Verify: `TEST names::` and `TEST emit::tests::f64_format`, `tuple_format`.
3. **expr.rs** (§4). Verify: `TEST expr::`.
4. **linear.rs** (§5.2). Verify: `TEST linear::`.
5. **emit.rs printer** (§6.3, `Env`). Verify: `TEST emit::`.
6. **hash.rs** (§8 FNV + canonical input function taking `(&ComponentIr, Solver, &[(String,f64)])`). Verify: `TEST hash::`.
7. **analyze.rs** (§3 including §5.3, hash, module name) + `test_fixtures` module. Verify: `TEST analyze::`.
8. **interface.rs** (`ModuleInterface`, `LiveParamInfo{name,default,min:Option<f64>,max:Option<f64>}`, `OutPortInfo{name,ty:PortType,state_col:usize}`, fields exactly as §0.2, `build(&Model)`). Verify: `CHECK`.
9. **solver.rs + module.rs** (§9–§11), wire up `generate`. Create `tests/golden/lif.jl` and `exp_cond.jl` from §12 verbatim, write `tests/all/fixtures.rs` and `golden.rs`. Verify: `TEST golden` — must pass byte-exact; fix the generator, not the golden (unless the golden is invalid Julia; then record under Deviations).
10. **api.rs integration tests** (§13.3). Verify: `TEST api::`.
11. **CLI** (§15) + `cli.rs`. Verify: `TEST cli::`.
12. **emit_files.rs + Julia script** (§13.3, §14). Verify: §17 step "Julia check" passes; paste the per-file summary lines into your final report.
13. **Docs**: `LOADER_CONTRACT.md` (copy of §0.1–0.8 verbatim) and `docs/NEEDS.md` (§19.2 items, plus any Deviations). Verify: none (text only).
14. **Final batch**: clippy and full crate test suite concurrently, then the Julia check once more. Verify: §17 "Final".

---

## §17 Verify commands

Copy root: `/mnt/c/code/BioNet-codegen`; dn1 dir: `~/code/BioNet-codegen`.

- CHECK (local): `cd /mnt/c/code/BioNet-codegen && dn1-build check` (syncs source to dn1 and runs `cargo check --workspace --all-targets`). Always run CHECK before any ssh command so dn1 has the current source.
- TEST (after CHECK):
  ```bash
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh
  export PATH=$HOME/tools/nextest:$PATH
  export CARGO_TARGET_DIR=$HOME/code/targets/BioNet-codegen-test
  cd ~/code/BioNet-codegen && cargo nextest run -p bionet-codegen-julia <filter>
  EOF
  ```
  (omit `<filter>` for the whole crate).
- Julia check (after CHECK):
  ```bash
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh
  export PATH=$HOME/tools/nextest:$PATH
  export CARGO_TARGET_DIR=$HOME/code/targets/BioNet-codegen-test
  OUT=$HOME/code/targets/BioNet-codegen-julia-out
  rm -rf "$OUT"
  cd ~/code/BioNet-codegen && BIONET_CODEGEN_OUT="$OUT" cargo nextest run -p bionet-codegen-julia emit_fixture_files
  ls "$OUT"
  ~/.juliaup/bin/julia --startup-file=no crates/bionet-codegen-julia/julia/check_generated.jl "$OUT"
  EOF
  ```
- Final (after CHECK): run clippy and the full crate suite at the same time:
  ```bash
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh
  export PATH=$HOME/tools/nextest:$PATH
  cd ~/code/BioNet-codegen
  (CARGO_TARGET_DIR=$HOME/code/targets/BioNet-codegen-clippy cargo clippy -p bionet-codegen-julia --all-targets --message-format=short -- -D warnings > /tmp/bn-cg-clippy.log 2>&1; echo "clippy exit $?" >> /tmp/bn-cg-clippy.log) &
  (CARGO_TARGET_DIR=$HOME/code/targets/BioNet-codegen-test cargo nextest run -p bionet-codegen-julia > /tmp/bn-cg-test.log 2>&1; echo "test exit $?" >> /tmp/bn-cg-test.log) &
  wait
  tail -n 30 /tmp/bn-cg-clippy.log; tail -n 30 /tmp/bn-cg-test.log
  EOF
  ```
  then the Julia check again. Summarize failures; never paste full logs.

---

## §18 Definition of done

- `crates/bionet-codegen-julia` builds (`dn1-build check` clean), clippy `-D warnings` clean.
- All unit and integration tests in §13 pass, including byte-exact golden tests for `lif` and `exp_cond`.
- Julia check script passes on dn1 with Julia 1.13.3: analytic LIF within stated tolerances for all four solvers, observed orders Euler ∈ [0.9, 1.1] and RK4 ∈ [3.7, 4.3], exact ISI step counts, exp_cond analytic within 1e-12 relative, zero allocations for `init!`, `step!`, `on_pre!`, `@inferred` passes.
- CLI behaves per §0.1/§15.
- `LOADER_CONTRACT.md` equals §0.1–0.8; `docs/NEEDS.md` lists the cross-lane items of §19.2.
- No files edited outside owned paths; no new dependencies beyond §1.3.
- Final report lists: files created, test counts, Julia summary lines, any Deviations.

---

## §19 Pitfalls and uncertainties

### 19.1 Pitfalls
- **Floating-point reassociation**: never "simplify" IR expressions before printing (only §5 coefficient expressions go through §4.1 constructors). The printer must keep `a + (b + c)` parenthesized.
- **`format!("{:?}", f64)`** is used deliberately (shortest round-trip). Do not use `{}` with precision. Append `.0` only when there is no `.`/`e`.
- **`-0.0`** must print as `0.0` (both as literal and after folding), otherwise goldens drift.
- **Julia strings**: `$` interpolates — escape it. Only printable ASCII ids/versions are accepted.
- **Negative literals** in expressions are always parenthesized `(-1.0)`; in const tuples they are not.
- **Integer exponents** print as Julia integer literals (`x^2` → `literal_pow`, i.e. `x*x`), which can differ from Rust `powf` by 1 ulp; the Rust reference engine comparison needs a tolerance, not bit equality, for components with powers.
- **`@simd`** is only on the integration loop (iterations independent, no reductions, so results stay bit-exact). Never on the event loop (spike counter carries a dependency).
- **World age (Julia 1.12+/1.13)**: the check script must call into loaded modules via `Base.invokelatest` and pass module functions as arguments to typed helper functions; calling `M.step!` inside a function with `M::Module` dispatches dynamically, boxes `Float64` args and makes `@allocated` non-zero.
- **`collect(())`** has eltype `Union{}` — that is why `default_params()` exists.
- **`round(Int32, x, RoundNearestTiesAway)`** rounds ties away from zero (2.5 → 3), matching the builtin kernels (BNSS); plain `round(Int32, x)` would round ties to even, so never drop the rounding mode. It throws `InexactError` for NaN; `_steps` clamps to `[0, 1e9]` first, NaN still throws (desired: surfaces bad params).
- **DomainError**: `sqrt`/`log` of negatives and `(-x)^0.5` throw inside the kernel; this blocks SIMD vectorization only for loops that contain them, which is acceptable.
- **CRLF**: the repo is on `/mnt/c`; normalize golden text line endings in tests; write generated files with `\n` only.
- **Golden first**: write the golden files from §12 before implementing `module.rs`, then iterate until byte-exact. Typical mismatches: missing blank line, `p_` loads missing in `init!`, extra `F_g` line for zero `b`, `refr` line emitted when the clamped set is empty.
- **nextest env**: `BIONET_CODEGEN_OUT` is inherited by test processes; when it is unset the test must silently pass.
- **dn1 sharing**: run CHECK once per batch of edits; never `cargo clean` outside `~/code/targets/BioNet-codegen-*` / `~/code/BioNet-codegen/target`.

### 19.2 Uncertainties (record in `docs/NEEDS.md` of the copy, addressed to the named lane)
1. **dsl**: non-Spikes `Out` ports have no value expression in `ComponentIr`; codegen binds such a port to the state with the *same name* (so the DSL must allow `state g` and `port out g : Conductance` to coexist). Names must match `^[A-Za-z_][A-Za-z0-9_]*$`; `t` and `dt` are reserved.
2. **dsl / library**: whitelist semantics fixed by codegen: `heaviside(0) = 1`, `sigmoid(x) = 1/(1+exp(-x))`, `ln` = natural log, `clamp(x, lo, hi)`; `pow` with integral exponent |k| ≤ 16 uses integer power. `bionet-ref` should match these.
3. **julia-engine / host**: who runs codegen. This plan provides the CLI with `BIONET_CODEGEN_JULIA` env var lookup (§0.1); the host must set it when spawning the engine (or the engine finds the binary on PATH).
4. **julia-engine**: live params are per population (one `p` vector), not per instance; per-instance heterogeneity is out of scope for v0. Per-population recompile-only overrides require one generated module per distinct override set.
5. **library**: Poisson/random inputs are not expressible in `ComponentIr` (no RNG function in the whitelist); they must be engine built-in kernels, not generated modules.
6. **julia-engine / refengine**: refractory semantics (§0.6: clamped states, counter in steps, rule skipped while refractory, event-time `t + dt`) must be mirrored by `bionet-ref` for bit-level comparisons.
7. **all**: ExactLinear is strict (coefficients may not depend on any state or `t`); a component whose ODE couples states must use `exp_euler`, `euler` or `rk4`. The error message tells the author this.
8. **future**: threaded `step!` over instance ranges is not provided in v0 (spike order determinism would need per-thread buffers merged in index order).
9. **julia-engine / library**: in v0 the julia engine sums a generated synapse's continuous `Out` port into the post neuron's `In` port of the *same name*, so practical generated synapses are current-based (out port `i_syn: Current`, matching the LIF fixture's `In i_syn Current`). The `exp_cond` fixture (out port `g: Conductance`) exercises codegen only; conductance synapses with reversal potentials use the builtin `bionet.exp_cond` kernel, not a generated module.
