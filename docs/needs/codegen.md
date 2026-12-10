# Cross-lane needs and notes (lane `codegen`)

## Needs (from the plan, section 19.2)
1. **dsl**: non-Spikes `Out` ports have no value expression in `ComponentIr`; codegen binds such a port to the state with the same name (so `state g` and `port out g : Conductance` must coexist; coordinator ruling: the DSL accepts this without a warning). Names must match `^[A-Za-z_][A-Za-z0-9_]*$`, at most 64 chars; `t` and `dt` are reserved.
2. **dsl / library**: whitelist semantics fixed by codegen: `heaviside(0) = 1`, `sigmoid(x) = 1/(1+exp(-x))`, `ln` = natural log, `clamp(x, lo, hi)`; `pow` with integral exponent |k| <= 16 uses integer power. `bionet-ref` should match these.
3. **julia-engine / host**: who runs codegen. The CLI `bionet-codegen-julia` is found via env var `BIONET_CODEGEN_JULIA` (absolute path, set by the host when it spawns the engine) or on `PATH`.
4. **julia-engine**: live params are per population (one `p` vector), not per instance. Per-population recompile-only overrides need one generated module per distinct override set.
5. **library**: Poisson/random inputs are not expressible in `ComponentIr` (no RNG function in the whitelist); coordinator ruling: they are engine built-in kernels, not generated modules. Codegen implements no random functions.
6. **julia-engine / refengine**: refractory semantics (loader contract 0.6: clamped states, counter in steps, ties-to-even rounding, rule skipped while refractory, event-time `t + dt`) must be mirrored by `bionet-ref` for bit-level comparisons.
7. **all**: ExactLinear is strict (coefficients may not depend on any state or `t`); a component whose ODE couples states must use `exp_euler`, `euler` or `rk4`. The error message says so.
8. **future**: threaded `step!` over instance ranges is not provided in v0.
9. **julia-engine**: loading a module from a script or engine must go through `Base.invokelatest` for anything that looks up bindings created by the include (e.g. `names(host; all=true)`, `getglobal`), see `julia/check_generated.jl` `load`.

## Deviations from the plan
- Test `err_not_exact_linear_state_dep` is built on the `exp_cond` fixture with an extra state `g2` and rhs `-g*g2` (expected reason `coefficient depends on state g2`) instead of `-v*g` on LIF; same code path.
- `names(host; all=true)` / `getglobal` in the Julia check script's `load` are wrapped in `Base.invokelatest` (world age: the include creates the binding after the function started). The plan's literal code returned an empty list on Julia 1.13.
- Clippy is run with `--no-deps` (coordinator ruling: bionet-core fails clippy and must not be edited).
- `nextest` has no `--message-format=short`; used the default human output.
- `Option::is_none_or` is used in analyze.rs (requires Rust >= 1.82; fine on dn1).
