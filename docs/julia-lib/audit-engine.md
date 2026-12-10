# Audit: BioNetEngine vs bionet-ref (read-only, 2026-11-30)

Scope: make `engine-julia` (BioNetEngine) the single simulation library, with bionet-ref kept as an oracle. Nothing was built or run. Every claim below comes from reading the code.

## 1. Component inventory (68 files in `components/`)

bionet-ref runs only a fixed list of 9 ids, matched by id in `crates/bionet-ref/src/engine.rs:96-103` (pops) and `:182-191` (projs). Any other id gives `UnsupportedComponent`. The Julia native ids are `BUILTIN_IDS` (`engine-julia/src/registry.jl:84`) plus `CABLE_IDS` (`cable.jl:4`). Julia sends every other id to codegen (`loader.jl:191`).

| Group | Components | bionet-ref | Julia native | Julia via codegen |
|---|---|---|---|---|
| BNSS-1 core (4) | lif, poisson, exp_cond, exp_cond_stdp | yes | **yes** (step.jl, bit-exact) | no (intercepted) |
| Redesign D8 neurons/inputs (3) | adaptive_lif, single_spike, regular_input | yes (engine.rs:117-160, 312-357) | no | yes (GenPop) |
| Current synapses (2) | exp_curr, exp_curr_inh | yes (engine.rs:185-186, sign at :409) | no | yes (GenProj, post must be generated/cable) |
| Cable (2) | cable_passive, cable_hh | no | **yes** (cable.jl, CONTRACT A3, no parity required) | no |
| Neurons (28) | adex, damped_spring, fhn, hh, hh_book, hh_vclamp, izh2007_cond, izh2007_cond_si, izhikevich, izhikevich2007, izhikevich2007_gs, lif_analytic, lif_cond, lif_curr, lif_noise, lif_norm_euler, lif_norm_exact, linear_osc, lorenz, lotka_volterra, nernst, perfect_if, qif, rate_unit, rc_circuit, resonate_fire, surrogate_lif, vanderpol | no | no | yes |
| Inputs (4) | burst_input, poisson_corr, poisson_inhom, poisson_ref | no | no | yes |
| Synapses (17) | alpha_cond, alpha_cond_inh, alpha_cond_inh_site, alpha_cond_site, alpha_curr, alpha_direct, delta_curr, dual_exp_cond, exp_cond_gen, exp_trace_euler, quantal_syn, stim_alpha, stim_dc, stim_pulse_train, stim_ramp, stim_sine, stim_step | no | no | yes (one out port, no in ports: build.jl:284) |
| Plasticity (8) | bcm, hebb_rate, ltp_early_late, nmda_cond, stdp_inverted, stdp_mult_alpha, stdp_mult_direct, stp_tm | no | no | yes (PlastProj, plasticity.jl) |

Totals: bionet-ref 9; Julia native 6; Julia only through codegen 57 (and 62 of the 68 depend on the codegen binary). None of the 5 parts bionet-ref added beyond BNSS-1 has a Julia parity test (`docs/redesign/lanes/engine.md:135`).

**Pairing rules (Julia `build.jl`):**
- A builtin synapse may target only a builtin `bionet.lif` (`:267`).
- A generated synapse may target only a generated or cable pop (`:288`).
- A builtin LIF sums only `BuiltinProjRef` conductances (`step.jl:180`, `build.jl:392`).
- A plasticity projection whose output feeds the post pop needs a generated post pop (`plasticity.jl:131`).

bionet-ref is more permissive in two places. It accepts exp_curr/exp_curr_inh into `lif` and exp_cond(_stdp) into `adaptive_lif` (engine.rs:206, 341-346). The app encodes this asymmetry in `crates/bionet-app/src/snap.rs:39-45`.

## 2. Semantic differences that change results

The BNSS-1 spec lives in `docs/plans/refengine.md:235-447` and is copied verbatim into `docs/plans/julia-engine.md:225-437`. It covers **only** lif, poisson, exp_cond and exp_cond_stdp. Both engines claim conformance: `docs/guide/architecture.md:62-64` says they agree "bit for bit". Cable is exempt from parity (CONTRACT.md:59).

**Tests that prove conformance.** The same golden constants are asserted on both sides:

| Golden | Julia test | Rust test |
|---|---|---|
| G2 (`0xE711DDABAD73EE93`, `0x1BEF1AEEF06329C1`) | `engine-julia/test/test_golden.jl:11-39` | `crates/bionet-ref/tests/suite/golden.rs:79-81` |
| N1 Brunel | `test_golden.jl:41` | `brunel.rs:39-40` |
| T1 STDP (`0x6D8B5995032FED28`) | `test_golden.jl:57` | `stdp.rs:20` |
| K1 checkpoint replay | `test_golden.jl:74` | `checkpoint.rs:4` |

The BNSS primitives are checked in `test_bnss.jl`. `test_content.jl` claims bit-exactness for builtin-only examples, but it is manual: it needs environment variables and is not part of ALL_STEMS. No test runs the same network on both engines.

| Area | bionet-ref | BioNetEngine | Effect |
|---|---|---|---|
| Step order S1-S6 | engine.rs:316-446 | `cpu_step!` step.jl:20; region1 = deliver, update, decay per chunk; then deposit, STDP | Identical for builtins (goldens prove it) |
| Arithmetic | `bn_exp`, `round_ties_away`, no FMA (math.rs) | Same in bnss.jl for builtins. **Generated code uses library `exp`/`expm1`** (`codegen solver.rs:65,142`; `_phi1`, module.rs:13) and Julia `round(...,RoundNearestTiesAway)` (module.rs:14) | Generated parts are not bit-portable and differ from ref by ulps |
| LIF-family update | `v_inf + (v - v_inf)*p_m` | Generated exp_euler: `E*v + F*b` with `F = expm1(a dt)/a` | adaptive_lif agrees only to tolerance; threshold-edge spikes can flip |
| Refractory | `refr>0 → refr-=1; v=v_reset` (engine.rs:356-358) | Generated: state held (`refr ? s : upd`), decrement in the event loop (module.rs:248-251) | Same counts. Differs only if `v_reset` is changed live during refractory |
| Synaptic delivery | Ring: deposits summed in the slot, then `g += Σw` (S1/S4) | GenProj: `on_pre!` per arrival in S1 (step.jl:120-160): `((g+w1)+w2)` | Rounding differs when several spikes arrive in the same step. Generated synapses also read the weight at arrival, not at emission |
| Weights | Per-synapse `w[S]` | Generated synapses: one live param `w` per projection, state lumped per post neuron | Same for static weights |
| RNG | Poisson: `sm64_at(stream_key(seed,"pop:id"), n*N+j)` | Same for builtin poisson. Generated RNG is keyed by a `seed` param and a call-site number (module.rs:30-49), not by pop id. Box-Muller uses libm `log/cos/sqrt` | Stochastic generated parts have no ref counterpart and are not cross-platform exact |
| Connectivity | connect.rs: generate, sort, CSR | connect.jl: direct CSR, threaded FixedProb. FixedInDegree fills in j order, which is already sorted | Identical. Edge case: all_to_all synapse limit counts `n_pre*n_post` (rs:29) vs `n_pre*(n_post-same)` (jl:16) |
| Delays | `round_ties_away`, 1..2^20 | `_delay_steps` build.jl:104 | Identical |
| Plasticity | BNSS S5 after S4 (engine.rs:449-487) | Builtin `stdp_step!` (step.jl:398) is identical. Generated PlastProj runs on_pre in S1 and on_post in S3 (plasticity.jl:5-10) | Generated rules follow a different schedule (no ref counterpart) |
| Probes | f64 in memory, converted to f32 for the app (refclient.rs:64); states v, i_syn, refr, a, w | f32 at sample time (probes.jl:3). For GenPop only state columns can be probed, so the adaptive_lif `i_syn` input cannot be | Same values on the wire. Probe set differs |
| state_hash | Extended layout: lif(+`a`), single `done`, regular `phase` (checkpoint.rs:382-421) | GenPop: column-major S plus R (Int32) plus spike-history ring (hash.jl:65,100-122) | Equal for the BNSS-1 core only. For the other 5 ref parts the hashes can never match |
| Checkpoints | Own byte format with magic (checkpoint.rs:40-160) | Own format (checkpoint.jl:189+) | Not interchangeable (acceptable). Only state_hash can be compared |

## 3. bionet-codegen-julia

The crate (~2.5k lines; analyze.rs 790, module.rs 381, expr.rs 352, emit.rs 236, solver.rs 179, linear.rs 152) turns one `ComponentIr` (JSON on stdin) into one Julia module. The module source contains:
- interface constants, `init!`, `step!`, `on_pre!` and `on_post!`;
- one fixed solver: ExactLinear/ExpEuler with hoisted `exp`, Euler, or RK4;
- baked (recompile-only) params, which produce override modules.

The engine runs the CLI as a subprocess (`loader.jl:28`), `include_string`s the result into `GeneratedHost` (`loader.jl` `load_generated!`) and JIT-compiles it on first use.

The output can become library code. The best target is not a generic interpreter: a per-instance tree walk would be 10-100x slower and could not keep the allocation-free kernels. Two better options:
- **(a) Prebuilt library.** Generate the 68 shipped components at package build time into `engine-julia/src/library/` and precompile them into the package image. Runtime codegen stays only for user-edited `.bn` files. This is cheap and removes JIT latency.
- **(b) Port codegen to Julia.** An IR-to-`Expr` compiler (`@eval` into a module), about 1.2-1.5k Julia lines. It removes the Rust CLI dependency and the subprocess, and it lets the engine own the numerics (bn_exp, summation order).

Recommended: (a) now, (b) as the long-term single-library form. The generated-module ABI (`GenModule`, registry.jl:29-53) is already the right internal interface.

## 4. Why Tiring neuron + Excite/Inhibit fails on Julia

1. `bionet.exp_cond` and `exp_cond_stdp` are always intercepted as builtins (`loader.jl:191`, registry.jl:84). `bionet.adaptive_lif` is not a builtin, so it becomes a generated `GenPop`.
2. The Julia builder lets a builtin synapse target only a builtin LIF: `build.jl:266-267` raises "a builtin synapse must target a bionet.lif population". The builtin LIF kernel is the only place that computes `g*(e_rev - v)` (step.jl:180).
3. A generated stand-in for exp_cond is impossible. Its current `g*(e_rev-v_post)` is engine semantics that "contract v0 IR cannot bind" (`components/exp_cond.bn:4`). Generated synapses also may not have in ports such as `v_post` (build.jl:284-286), so no conductance-to-current synapse can feed a generated neuron's `i_syn`.
4. In the app, any Julia-only part makes `runs_on_builtin` false (`problems.rs:16`, `app.rs:588-593`), so the whole network is routed to Julia. A link snapped under `Pairing::BuiltIn` (`snap.rs:43`, exp_cond into adaptive_lif) then fails the Julia build. The same happens to exp_curr/exp_curr_inh into a plain `lif` (build.jl:288). Under `Pairing::Julia` the app substitutes exp_curr (snap.rs:298), which changes the physics: a current instead of a conductance with a -80 mV floor.

## 5. Ordered work items

| # | Item | Size |
|---|---|---|
| 1 | **Spec BNSS-2**: add the 5 ref extras (adaptive LIF, single, regular, current synapses with sign) and their state_hash layout. Define generated-part semantics: bn_exp-only arithmetic, solver formulas, arrival summation order, RNG keying `stream_key(seed,"pop:"*id)` + site, refractory under live `v_reset` | 2 d |
| 2 | **Native Julia ports of the 5 ref parts**. LifPop gets an optional adaptation vector and per-incoming mode (cond, or current ±1). Add SinglePop and RegularPop. Add them to `BUILTIN_IDS`/`load_builtin`. Update hash, checkpoint and probe (`a`, `i_syn`). Builtin syn → `lif`/`adaptive_lif`; current syn → `lif`. Port `bionet-ref/tests/suite/parts.rs` goldens to Julia. This fixes §4 | 300-400 LOC, 3-4 d |
| 3 | **Cross-family coupling**. (a) Builtin cond synapse into a generated pop: compute `g*(e_rev - S[:,v])` into the pop's `i_syn` X column. (b) Generated current/conductance synapse into builtin LIF: X-style input on LifPop. Removes both pairing walls (build.jl:267,288) | 2-3 d |
| 4 | **Oracle diff harness**. A Rust test runs the same `NetworkSpec` on bionet-ref and on Julia (host protocol, dn1), comparing `spikes_hash`/`state_hash` exactly for all REF_BUILTINS pairings, plus property-based random networks (sizes, connectivity, delays, live SetParam, checkpoint/seek). Put `test_content.jl` into regular CI | 3 d |
| 5 | **Portable codegen numerics**. Emit `bn_exp` and `round_ties_away` in generated code. Use the ref's `v_inf + (v-v_inf)*p` form for linear 1-state ODEs. Make on_pre arrivals accumulate like the ring. Regenerate goldens. Gives bit-agreement where a ref twin exists and platform-exact results elsewhere | 3-4 d |
| 6 | **Prebuilt component library** (§3a): build step, precompile workload, registry entries keyed by content hash | 2-3 d |
| 7 | **Portable stochastic parts**: id-keyed streams; replace libm Box-Muller with a bn_exp/bn_log variant, or accept a tolerance and document it | 2 d |
| 8 | **Codegen in Julia** (§3b), then retire the CLI subprocess | 1.5-2 wk |
| 9 | **App switch**: drop the `Pairing::Julia` restriction (snap.rs:42) and the routing on `REF_SUPPORTED`. Julia becomes the default and bionet-ref a fallback | 1 d |
| 10 | Tolerance policy for parts without a ref twin: analytic and reference-trace tests per component, building on bionet-analysis `codegen_parity.rs` (1e-12 expression parity) | ongoing, ~1 d per 10 parts |

Critical path to "Julia ⊇ bionet-ref, bit-exact": 1 → 2 → 3 → 4, about 2 weeks. Items 5-8 make the rest of the library deterministic and self-contained.
