# Plan: lane L-whitelist — expression whitelist, counter-based RNG, index variables (D1 / CONTRACT A1)

Status: decision-complete plan, implemented in the same lane. Inputs: `docs/plans/book-gap.md` §2–§5 and the coordinator rulings (D1 accepted), `docs/CONTRACT.md` Amendment A1, `docs/plans/dsl.md`, `docs/plans/codegen.md` §0/§3/§6/§7, `docs/plans/refengine.md` §3.3 (BNSS-1 SplitMix64), `engine-julia/src/{step,build,loader}.jl` (read only).

Owned paths: `crates/bionet-dsl/**`, `crates/bionet-codegen-julia/**`, amendments to `docs/plans/dsl.md` and `docs/plans/codegen.md`, `docs/NEEDS.md`, this file. Not edited: `engine-julia/**` (lane L-cable owns it now), `components/**` (the `stim_sine` switch is a NEEDS item for L-stim), `docs/CONTRACT.md` (A1 already says everything this plan needs), frozen `bionet-core`/`bionet-proto`.

## 1. What is added (language level)

| Name | Kind | Arity | Argument rule | Result dim | Semantics |
|---|---|---|---|---|---|
| `sin(x)` | function | 1 | `x` dimensionless | NONE | Julia `Base.sin` |
| `cos(x)` | function | 1 | `x` dimensionless | NONE | Julia `Base.cos` |
| `rand_uniform(seed)` | function | 1 | `seed` is a bare identifier naming a **parameter of dimension NONE** (unit `1`/`dimensionless`) | NONE | uniform on [0, 1), §3 |
| `rand_normal(seed)` | function | 1 | same | NONE | standard normal N(0, 1), §3 |
| `rand_shared(seed)` | function | 1 | same | NONE | uniform on [0, 1), identical for every instance, §3 |
| `idx` | reserved variable | – | – | NONE | 0-based instance index within the population (global, not chunk-local), as Float64 |
| `pop_size` | reserved variable | – | – | NONE | number of instances of the population, as Float64 |

- No Rust type changes: `Expr::Call(String, ..)` and `Expr::Var(String)` already carry these.
- All five functions and both variables may appear anywhere an expression may appear: state inits, ODE right-hand sides, `when` conditions, effect values, refractory durations.
- `idx` and `pop_size` are allowed in state init expressions (unlike `t`/`dt`), so per-instance initial conditions work (`state v : mV = v_rest + idx * 0.1 mV`). `rand_*` are allowed in inits too (random initial conditions).
- For a lumped generated synapse (julia-engine D3) the instance is the post neuron: `idx` = post neuron index, `pop_size` = post population size.
- `idx`, `pop_size`, `sin`, `cos`, `rand_uniform`, `rand_normal`, `rand_shared` become reserved names (cannot be declared). No existing component, example or lesson uses any of them (checked by grep). `seed` is **not** reserved; it is a convention.

## 2. DSL (`crates/bionet-dsl`)

1. `names.rs`
   - `ALLOWED_FUNCTIONS: [(&str, usize); 16]`: the existing 11 in their existing order, then `sin 1, cos 1, rand_uniform 1, rand_normal 1, rand_shared 1`.
   - `pub const RNG_FUNCTIONS: [&str; 3] = ["rand_uniform", "rand_normal", "rand_shared"]`; `pub fn is_rng_function(name) -> bool`.
   - `pub const INSTANCE_VARS: [&str; 2] = ["idx", "pop_size"]`.
   - `KEYWORDS` gains `idx`, `pop_size` (so `is_reserved` rejects declaring them, E0109). Function names are already reserved via `function_arity`.
   - `validate_ir`: `idx`, `pop_size` are known variables; a `rand_*` call whose single argument is not `Var(p)` with `p` a declared parameter of `Dim::NONE` adds the message `seed of '<f>' must be a dimensionless parameter name`.
2. `dims.rs`
   - `SymKind::Instance` for `idx` and `pop_size` (dim NONE). Allowed in inits (only `State`, ports and `Builtin` = `t`/`dt` stay forbidden by E0210). Included in the "did you mean" pool.
   - `synth_call`: `sin`/`cos` join `exp ln tanh sigmoid` (E0404 if the argument is not dimensionless, same help text). `rand_*`: before generic argument synthesis, the argument must be `ExprKind::Var(n)` resolving to `SymKind::Param` whose dim is NONE; otherwise new error **E0303 `BadSeed`** on the argument span, message `the seed of '<f>' must be a dimensionless parameter name, got <what>` where `<what>` is `a literal`, `an expression`, `<kind> '<n>'` or `parameter '<n>' of dimension <dim>`; help `declare e.g. param seed : 1 = 1 "Random seed." and write <f>(seed)`. The parameter is marked used. Result dim NONE.
3. `lower.rs`: inserts `idx`, `pop_size` into the symbol table next to `t`, `dt` (kind `Instance`). The ExactLinear verdict is unchanged (it already treats calls without the state as constants and `idx` as a non-state). Draws are held constant over a step (zero-order hold, like inputs), so `rand_*` in an ExactLinear coefficient is admissible in both dsl and codegen.
4. `diag.rs`: `Code::BadSeed => "E0303"`.
5. `render.rs`
   - Text: unchanged generic `name(args)` (round-trips).
   - LaTeX: `sin` → `\sin\left(x\right)`, `cos` → `\cos\left(x\right)`, `rand_uniform(s)` → `\mathcal{U}_{[0,1)}\left(s\right)`, `rand_normal(s)` → `\mathcal{N}_{(0,1)}\left(s\right)`, `rand_shared(s)` → `\mathcal{U}^{\mathrm{shared}}_{[0,1)}\left(s\right)`; `var_latex("idx")` → `\mathrm{idx}`, `var_latex("pop_size")` → `N_{\mathrm{pop}}`.
6. Tests (new): valid compile of a component using all seven names (IR shape asserted); E0303 for `rand_uniform(3)`, for a seed with unit `mV`, for a state as seed, for an expression; E0404 for `sin(v)` with `v` in mV; E0109 for `param idx`; `idx`/`pop_size` allowed in init, `t` still rejected; LaTeX strings; `validate_ir` seed message. Updated (contract change): the render test that used `sin` as an example of an unknown function now uses `tan`; `validate_ir_catches_foreign_ir` uses `tan`; the unit test `arity` uses `tan`; the property generator skips `rand_*` (their argument must be a parameter name, which random expressions are not). No existing golden or fixture changes.

## 3. RNG keying spec (normative; codegen implements it, `bionet-analysis` must mirror it)

Primitives are BNSS-1 (refengine §3.3): `mix64`, `sm64_at(s, i) = mix64(s + GAMMA*(i+1))` (wrapping), `u53(x) = Float64(x >> 11) * 2^-53`. All integers below are `UInt64`; signed values are reinterpreted two's complement (`n % UInt64` in Julia, `n as u64` in Rust).

Inputs of one draw:
- `seed`: the current value of the seed parameter (live: from `p`; recompile-only: the baked constant). `sbits = bits(seed + 0.0)` (IEEE-754 bit pattern; `+ 0.0` maps `-0.0` to `0.0`). So seeds 1 and 2 differ; any finite value is a valid seed.
- `site`: the call-site ordinal (below).
- `j`: the 0-based global instance index (`idx`).
- `n`: the step index. In `step!` it is the index of the step being computed, the one that advances `t_n = n*dt` to `t_{n+1}`; it is the same `n` in the integration pass and in the event pass (even though event rules see `t = t + dt`). In `on_pre!`/`on_post!`/`on_input_spike!` it is the step during which the call happens (the engine calls them at `t = t_n`, so the same `n`). In `init!` it is `-1` (bits `0xFFFF_FFFF_FFFF_FFFF`).

Keys and draws:
```
k_site = sm64_at(sbits, site)
k      = sm64_at(k_site, j)          # rand_uniform, rand_normal
k      = k_site                      # rand_shared (not keyed by instance)
rand_uniform = u53(sm64_at(k, n))                                   # [0, 1)
rand_shared  = u53(sm64_at(k, n))                                   # [0, 1), same for all j
rand_normal  = sqrt(-2 * ln(u1)) * cos(6.283185307179586 * u2)      # Box-Muller, cosine branch
    with u1 = (Float64(sm64_at(k, 2n) >> 11) + 0.5) * 2^-53         # (0, 1), never 0
         u2 = u53(sm64_at(k, 2n + 1))
```
Call-site ordinals (0-based, counting only `rand_uniform`/`rand_normal`/`rand_shared` calls) follow one fixed traversal of the IR as stored (before any normalisation): (1) state init expressions in state declaration order; (2) ODE right-hand sides in `ir.odes` order; (3) events in `ir.events` order: the `When` condition, then each effect in order (`Assign`/`AddTo` value, `Refractory` duration). Inside an expression: pre-order, left to right (`Neg(u)`: u; `Bin(l, r)`: l, r; `Call`: the call itself if it is a `rand_*`, then its arguments; `If(c, u, v)`: c, u, v; comparisons `(a, b)`: a, b; `And/Or(x, y)`: x, y; `Not(x)`: x).

Consequences (all intended and documented):
- A draw is a pure function of (seed, site, j, n): no state, so checkpoint/seek/hash need nothing, and results are independent of thread count and chunking as long as `j` is global.
- One site evaluated several times in one step gives one value: RK4 stages see the same draw (noise held over the step), and repeated `on_pre!` calls for the same post neuron in one step (two pre spikes onto one lumped synapse row) see the same draw. Content that needs independent per-event draws must use distinct sites or per-synapse instances (L-plasticity, `Kind::Plasticity`).
- Two populations with the same component, the same seed value and the same site draw identical streams (`rand_shared` across populations = a shared mother process). Independent populations need different seeds (CONTRACT "stream per population" holds when each population carries its own `seed`).

## 4. Codegen (`crates/bionet-codegen-julia`)

### 4.1 Validation (`analyze.rs`)
- Whitelist/arity (step 9): `exp ln sqrt abs tanh sigmoid heaviside sin cos rand_uniform rand_normal rand_shared` 1; `min max pow` 2; `clamp` 3.
- New `CodegenError::BadRngSeed { name: String, context: String }` (code `BadRngSeed`): a `rand_*` argument that is not `Var(p)` with `p` a (live or recompile-only) parameter. Checked inside `check_expr` after the arity check, before recursing. (No dimension check in codegen, as everywhere else.)
- Reserved names (step 2): `t`, `dt`, `idx`, `pop_size` → `ReservedName`.
- `VarKind` gains `Idx`, `PopSize`; `vars` maps `"idx"`, `"pop_size"`. Init references (step 10) may use them.
- Normalisation (step 13) also rewrites every `Call(rand_f, [seed])` into the private form `Call(rand_f, [seed, Num(site)])` with the §3 ordinal. ODEs are normalised in `ir.odes` order (for numbering) and then placed in state declaration order as before.
- `Model.ctx: bool` = any expression references `idx`/`pop_size` or calls a `rand_*`. Modules with `ctx == false` are byte-identical to today (including every existing golden), and their hash is unchanged. `CODEGEN_VERSION` stays `"0.1.0"`: old IR produces old text; new text only arises from IR the old codegen rejected, so "equal hash ⇒ identical source" still holds.
- `Deps` gains `instance: bool` (set by `idx` and by `rand_uniform`/`rand_normal` calls); `hoistable()` additionally requires `!instance`. `pop_size` and `rand_shared` are hoistable.

### 4.2 Emission
- Printer: `sin`, `cos` print as Julia `sin`, `cos`. `rand_uniform(seed)` (normalised) prints `_rand_uniform(<seed token>, <site>, i0 + i - 1, nstep)`, `rand_normal` likewise with `_rand_normal`, `rand_shared` prints `_rand_shared(<seed token>, <site>, nstep)`. Env: `idx` → `Float64(i0 + i - 1)`, `pop_size` → `Float64(npop)`. New fixed locals: `i0`, `npop`, `nstep`.
- Only when `ctx`:
  - constant `const HAS_CTX_ARGS = true` after `HAS_ON_INPUT_SPIKE`;
  - an RNG prelude block after the standard prelude (`_GAMMA`, `_mix64`, `_sm64`, `_u53`, `_rkey`, `_rand_uniform`, `_rand_normal`, `_rand_shared`, `_nstep`, `_ctxcheck`), all `@inline`, `UInt64`/`Float64` only;
  - every entry point gets the extended signature (§5), and the old signature remains as a one-line legacy method that forwards with `i0 = 0`, `npop = size(S, 1)`, `nstep = _nstep(t, dt) = round(Int, t / dt)`;
  - `init!` defines `nstep = -1` locally.
- `ModuleInterface` gains `has_ctx_args: bool`, serialised only when true (`skip_serializing_if`), `#[serde(default)]` on input, so the JSON of existing modules is unchanged.

### 4.3 Tests
- Unit: whitelist/arity for the five new names; `BadRngSeed` for a literal, a state and an unknown name; `ReservedName` for `idx`; ordinal numbering order across inits/ODEs/events and nested expressions; `Deps.instance`; printer cases.
- Integration: end-to-end `.bn` → dsl → codegen for two new fixture components (`bionet-dsl` becomes a dev-dependency):
  - `rng_events` (input kind, events only): draws `u = rand_uniform`, `z = rand_normal`, `sh = rand_shared`, `sn = sin(freq*t)`, `cs = cos(freq*t)` every step, `ix = idx` init, `np = pop_size` init, emits spikes on `rand_uniform(seed) < rate*dt`.
  - `noisy_lif` (neuron, exp_euler; exact_linear is impossible because `v` couples to the state `w`): `d(v)/dt = (v_rest + spread*idx + sigma*rand_normal(seed) + w - v)/tau_m + i_syn/c_m` (per-instance, non-hoisted `b_v`) and `d(w)/dt = (drive*rand_shared(seed)*100/pop_size - w)/tau_m` (hoisted `b_w` with `rand_shared` and `pop_size`), plus `rand_normal` in the init and `rand_uniform` in the reset.
  - Golden files `tests/golden/rng_events.jl` and `tests/golden/noisy_lif.jl` (new; generated once, reviewed line by line, then frozen). Existing `lif.jl` / `exp_cond.jl` byte-identical (unchanged golden test).
  - `emit_fixture_files` writes the two new modules for the Julia check.
- Julia (`julia/check_generated.jl`, new testsets):
  1. allocation 0 and type inference for the extended and legacy `init!`/`step!`/`on_pre!`;
  2. `sin`/`cos` states equal `Base.sin`/`Base.cos` of the same argument bit-for-bit (≤ 1 ulp trivially);
  3. statistics over 1e6 draws (1000 instances × 1000 steps): uniform mean 0.5 ± 0.002, uniform in [0, 1), normal mean 0 ± 0.005 and variance 1 ± 0.01, `rand_shared` equal across instances and varying across steps;
  4. a script-side SplitMix64 reference reproduces the module's `rand_uniform` value for (seed, site, j, n) bit-exactly (keying spec check);
  5. chunking: the population split into 1, 3 and 7 row chunks (exactly `engine-julia` `chunk_bounds`) with the extended signature reproduces the unsplit run bit-for-bit (all states, spike lists) for both fixtures, for seeds 7 and 8; seeds 7 and 8 differ;
  6. the legacy signature equals the extended one with `i0 = 0, npop = N, nstep = n` for a single chunk.

## 5. Loader-contract delta (codegen §0, `LOADER_CONTRACT.md`)

Additive; modules that do not use the new names are unchanged.
- 0.4: optional constant `HAS_CTX_ARGS::Bool`. Absent means `false`. Defined (as `true`) exactly when the module uses `idx`, `pop_size` or a `rand_*` function.
- 0.6: when `HAS_CTX_ARGS`, every entry point also has a context method with three trailing `Int` arguments:
  ```julia
  init!(S, R, p, i0::Int, npop::Int)
  step!(S, R, p, X, SPK, nspk, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
  on_pre!(S, R, p, X, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
  on_post!(S, R, p, X, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
  on_input_spike!(S, R, p, X, port::Int, i::Int, t::Float64, dt::Float64, i0::Int, npop::Int, nstep::Int)
  ```
  `i0` = 0-based global index of row 1 of these buffers (engine: `lo[k] - 1`, for a generated synapse `post_lo[k] - 1`), `npop` = total instances (pop size; post pop size for a synapse), `nstep` = step index `n` with `t = n*dt`. `0 <= i0` and `i0 + size(S, 1) <= npop` are checked (`DimensionMismatch`). The legacy signatures keep working and mean `i0 = 0, npop = size(S, 1), nstep = round(Int, t/dt)`; that is exact only if the buffers hold the whole population (one chunk). The engine must call the context form whenever `HAS_CTX_ARGS` is true (NEEDS item for L-cable).
- 0.8: "deterministic (no RNG ...)" becomes "deterministic: the only randomness is the stateless counter-based RNG of §3; no other RNG, no reductions, ...".
- `GeneratedModule.interface.has_ctx_args` (present only when true).

## 6. Engine (NEEDS, not implemented here)

Exact change for the engine owner (L-cable now, then L-plasticity), written into `docs/NEEDS.md`:
1. `loader.jl` `read_module_interface`: `ctx = isdefined(M, :HAS_CTX_ARGS) && Bool(getglobal(M, :HAS_CTX_ARGS))`, store as `GenModule.ctx_args::Bool`.
2. `build.jl` `gen_init!`: ctx → `init!(S[k], R[k], p, pop.lo[k] - 1, pop.n)`; `gen_proj_init!`: `init!(G[k], R[k], p, q.post_lo[k] - 1, q.n_post)`.
3. `step.jl` `gen_pop_update!`: ctx → `step!(…, ctx.t, ctx.dt, pop.lo[k] - 1, pop.n, ctx.n)`; `gen_proj_decay!`: `(…, q.post_lo[k] - 1, q.n_post, ctx.n)`; `deliver_chunk!(::GenProj)`: `on_pre!(G, R, p, X, j - lo + 1, t, dt, lo - 1, q.n_post, ctx.n)`; `gen_on_pre_one!` likewise. Non-ctx modules keep the current calls (branch on the stored Bool, or a type parameter).
4. Warm-up: unchanged except that it must exercise the ctx form for ctx modules (allocation check).
5. No checkpoint, hash or protocol change (the RNG is stateless; `ctx.n` is already the step index with `t = n*dt`).
6. `test_threads.jl`: a generated component using `rand_uniform`, `rand_normal`, `rand_shared` and `idx` is bit-identical for P = 1, 3, 7.
Until this lands, ctx components run correctly with one chunk (one engine thread) only; with P > 1 `idx` and the per-instance keys are chunk-local. The `HAS_CTX_ARGS` constant lets the engine detect such modules.

## 7. Other NEEDS
- L-harness (`bionet-analysis` IR evaluator): implement `sin`, `cos`, `idx`, `pop_size` and the §3 RNG exactly (site numbering included) to match codegen.
- L-stim: switch `components/stim_sine.bn` to `sin()` (one line), now that the whitelist has it; book-gap §7.2 formula `dc + w*sin(2*pi*freq*(t - t_on))` with `freq` in Hz needs `freq` converted: the DSL stores Hz as 1/ms internally, so `sin(2*3.141592653589793*freq*(t - t_on))` is dimensionless.
- L-stoch: seed convention `param seed : 1 = 1 "Random seed." live`; independent populations need different seeds; repeated `on_pre!` in one step for one post neuron reuse one draw per site (§3).
- Coordinator: `bionet-core` `ir.rs:12` doc comment still says the whitelist is the old 11 functions (frozen crate; text-only change for the coordinator). The julia-engine plan's verbatim copy of §0 needs the §5 delta when L-cable syncs.

## 8. Order of work and verification
1. dsl edits + tests → `dn1-build check`, `cargo nextest run -p bionet-dsl`.
2. codegen edits, fixtures, goldens, Julia check → `cargo nextest run -p bionet-codegen-julia`, Julia check script.
3. Docs (dsl.md, codegen.md §0/§3/§6/§7, LOADER_CONTRACT.md, NEEDS.md).
4. Final: clippy (`--no-deps -D warnings` on both crates) and both crate suites concurrently, plus `bionet-content` and `bionet-lesson` suites (they call `validate_ir` on every library component).
