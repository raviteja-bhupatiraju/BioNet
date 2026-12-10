# Plan: lane L-ch3syn — Chapter 3 synapses (no plasticity)

Spec: `docs/plans/book-gap.md` §5 L-ch3syn, §7. Book: Maida, *Brain Simulation*, Chapter 3, pp. 75-117
(read in full; the synapse part is pp. 79-95). Status: decision-complete; implemented in this lane.

## 1. Owned files
- Components (`components/`, ids `book.<stem>`): `alpha_cond`, `alpha_cond_inh`, `exp_cond_gen`,
  `dual_exp_cond`, `alpha_direct`, `exp_trace_euler`, `lif_cond`, `izh2007_cond`, `izh2007_cond_si`.
  `nmda_cond` (optional) is not done in this lane (no book formula; see §8).
- Examples `examples/book_ch03_<slug>/`: `alpha_waveform`, `exp_waveform`, `synaptic_delay`,
  `temporal_summation`, `trace_methods`, `converging_reversal`, `shunting`, `gaba_a_b`,
  `rs_three_synapses`, `semi_implicit_stability`.
- Lesson `lessons/11_book_ch3_synapses/lesson.json`. Plus `docs/NEEDS.md` (append) and this file.

## 2. Port convention (pins §7.3)
1. **Conductance neurons** (`lif_cond`, `izh2007_cond`, `izh2007_cond_si`) declare exactly
   `port in g_e : Conductance; port in g_i : Conductance; port in i_syn : Current;` (in this order) and
   params `e_e : mV = 0`, `e_i : mV = -80`. The membrane current is
   `I = g_e*(e_e - v) + g_i*(e_i - v) + i_syn + i_e` (I1: the reversal lives in the neuron; lumping is exact).
2. **Excitatory conductance synapses** output `port out g_e : Conductance`: `alpha_cond`, `exp_cond_gen`,
   `dual_exp_cond`, `alpha_direct`, `exp_trace_euler`. **Inhibitory:** `alpha_cond_inh` outputs `g_i`.
   Electrodes (L-stim, §7.2) and current synapses (`bionet.exp_curr`, ...) output `i_syn`.
   A second inhibitory reversal on the same cell is not expressible (one `e_i` per population);
   examples needing GABA_A and GABA_B use two cells.
3. **Weight = peak conductance of one event, in nS.** Every conductance synapse has
   `param w : nS` (live; set from `ProjSpec.weight`). α: `K = e*w/tau_alpha` (eq. 3.3), so
   book `K_syn` maps to `w = K*tau_alpha/e`. Exponential: `K = w`. Dual exponential: normalised so the
   single-event peak is `w`. The `exp_cond_gen`/`exp_trace_euler` jump is `w`.
4. **Monitor states** (projection probes do not exist before D2): `lif_cond` has algebraic states
   `g_e_obs`, `g_i_obs` (the conductances the cell used during the step); the Izhikevich cells have
   `i_tot` (= `i_e + i_syn + g_e(e_e-v) + g_i(e_i-v)`, the book's Itot, evaluated with the voltage at
   the end of the step). A probe frame at time `t_{n+1}` therefore shows `g(t_n)`: the step-start
   conductance, one `dt` behind the frame time. All checks use frame time and include this offset.

## 3. I3 rule order (event pass; codegen §11: rules in IR order, effects sequential, `t` = step end)
Pinned for every I3 component in this lane:
1. **Rule A — map rule** `on when t >= 0 ms { ... }`, declared first (only in components that have a map). Order inside: save old values
   (`v_old = v;`), then the explicit one-step map for the states that depend on old values, newest
   state last (`v` before `u` but `u` uses `v_old`: Jacobi, matching the engine `euler` solver and the
   book's Table 2.2 / eq. 2.48), then monitors.
2. **Rule B — threshold rule** `on when v >= v_peak { ...; emit spikes; }`, declared second, sees the
   new `v`. Spike-time interpolation (eq. 3.24) is the first effect of rule B:
   `t_spike = (t - dt) + dt*(v_peak - v_old)/(v - v_old)`, then reset `v = c; u += d;`.
   The U update is not re-done with `t_spike - t` (book p. 95 states Fig. 3.7 does not use it; D10:
   `t_spike` is a probed state only).
3. **Rule C — monitors** (`g_e_obs`, `g_i_obs`, `i_tot`), a separate always-true rule declared last, so
   they see the post-reset voltage.
4. Synapse maps (`alpha_cond*`, `alpha_direct`, `dual_exp_cond`) have only rule A. On-pre effects run
   before the step (engine schedule: deliver, neurons, synapse step), so a spike delivered at step m
   with on-pre time `t_m` enters the map of step m.

Component maps:
- `alpha_cond(_inh)`: states `x` (nS/ms) and `g_e`/`g_i`; `on pre { x += e*w/tau_alpha; }`;
  rule A: `g = (g + dt*x)*exp(-dt/tau_alpha); x = x*exp(-dt/tau_alpha);` (exact for the α kernel at
  any dt, so trace == direct at grid points). No ODE block.
- `alpha_direct` (eq. 3.11): ring `tsp1..tsp8` (init -1e9 ms), param `kernel` (0 = α, 1 = exponential),
  `on pre { tsp8 = tsp7; ... tsp2 = tsp1; tsp1 = t; g_e += kernel*w; }`; rule A:
  `g_e = Σ_i w*exp(-Δ_i/tau)*(kernel + (1-kernel)*e*Δ_i/tau)` with `Δ_i = t - tsp_i`. The on-pre jump
  makes the arrival step equal to the trace method for the exponential kernel (α is 0 at Δ = 0).
- `dual_exp_cond`: ODEs `d(a)/dt = -a/tau_decay`, `d(b)/dt = -b/tau_rise` (exact_linear);
  `on pre { a += w*N; b += w*N; }`; rule A `g_e = a - b`.
- `exp_cond_gen`: ODE `d(g_e)/dt = -g_e/tau_syn`, exact_linear (eq. 3.14-3.15). `exp_trace_euler`:
  same ODE, solver `euler` (Fig. 3.5 middle panel).
- `lif_cond`: ODE, exact_linear with the conductances in the coefficient (exact under zero-order hold,
  unconditionally stable; documented difference to the builtin, which holds the current). Rule B
  (threshold, `refractory t_ref`, v clamped to v_reset) then rule C (monitors).
- `izh2007_cond`: ODEs, solver `euler` (FE, Jacobi), max_dt 1 ms; rule B reset, rule C `i_tot`.
- `izh2007_cond_si`: no ODEs. States `v, u, v_old, t_spike, i_tot`. Rule A:
  `v_old = v; v = (v + dt/c_m*(f(v,u) + i_e + i_syn + g_e*e_e + g_i*e_i)) / (1 + dt/c_m*(g_e + g_i));`
  `u = u + dt*a*(b*(v_old - v_r) - u);` (eq. 3.23). Rule B as in item 2, rule C `i_tot`.
  With g = 0 it is bit-identical in structure to the `euler` variant.

Izhikevich units (Table 2.1, RS default): `c_m` 100 pF, `v_r` -60, `v_t` -40, `k` 0.7 nS/mV,
`a` 0.03 1/ms, `b` -2 nS, `c` -50 mV, `d` 100 pA, `v_peak` 35 mV, `i_e` 0 pA.

## 4. Examples (dt, what they show, checks)
All `example.json` carry the standard v1 fields plus `book` and `book_checks` in the L-harness schema
v0 (`docs/plans/l-harness.md` §1 in the harness lane: `trace_diff`, `probe_min/mean`, `ratio`,
`difference`, `crossing_time` are used; every example is a single run). Tags come from main's
`bionet-content` TAGS list (no `book`/`ch3` tags; the slug prefix identifies book examples). The
phase-locking measurement of Fig. 3.7 has no v0 metric and is verified by the lane script only.

| slug | items | dt | design |
|---|---|---|---|
| alpha_waveform | 3.4, 3.5, 3.9 | 0.01 | `alpha_cond` K = 1, τα = 0.5 (w = 0.5/e) onto `lif_cond`; cell `one` gets a spike at 1 ms, cell `two` at 1 and 2 ms (Fig. 3.3a/b) |
| exp_waveform | 3.6, 3.7, 3.9 | 0.01 | `exp_cond_gen` K = 1, τ = 0.5: one / two spikes; `dual_exp_cond` τr 0.2, τd 1, w = 1 |
| synaptic_delay | 3.8 | 0.01 | one source, `alpha_cond` with delays 0.01, 1, 2 ms; peaks shift by the delay |
| temporal_summation | 3.10 | 1 | Poisson 30 Hz (plain; refractory version is L-stoch's); `alpha_direct` α K = 1 τ = 2 vs `alpha_cond`; `alpha_direct` exp K = 1 τ = 2 (Fig. 3.4) |
| trace_methods | 3.11 | 1 | same train; exp kernel τ = 2, K = 1 by direct (`alpha_direct` kernel 1), FE (`exp_trace_euler`), EE (`exp_cond_gen`) (Fig. 3.5) |
| converging_reversal | 3.12 | 0.1 | regular 200 Hz trains: excitatory `exp_cond_gen` and inhibitory `alpha_cond_inh` onto three `lif_cond` cells (E, I, E+I); V settles near the conductance-weighted mean of the reversals (eq. 3.16-3.17) |
| shunting | 3.13 | 0.1 | `alpha_cond_inh` with e_i = v_rest: alone no PSP; with an EPSP, cuts it by ≥ 30% |
| gaba_a_b | 3.14 | 0.1 | GABA_A (τα 3 ms, e_i -70) vs GABA_B (τα 80 ms, e_i -90), at rest and depolarised |
| rs_three_synapses | 3.15 | 1 | `izh2007_cond` RS + `book.stim_sine` (dc 115, w 30 pA, 25 Hz) with and without 3 Poisson 30 Hz `alpha_direct` synapses (K = 2, τα = 2 -> w = 4/e) (Figs. 3.6-3.7) |
| semi_implicit_stability | 3.16, 3.17 | 1 | `izh2007_cond` vs `izh2007_cond_si`: strong inhibitory α (peak 2000 nS) and moderate input (identical spike steps) |

## 5. Deviations already known (from the book or the spec)
- **Fig. 3.4/3.5 input:** plain Poisson (`bionet.poisson`, p = 1 - e^{-rΔt}) instead of Poisson with a
  2 ms dead time (needs D1; L-stoch adds `_ref` variants).
- **Semi-implicit acceptance:** the spec expects the Euler variant to hit `nonfinite_state`. It cannot:
  the reset rule catches every positive overshoot, so FE with g·dt/C > 2 instead fires a spurious
  spike every one or two steps with |V| in the hundreds to thousands of mV. The check is restated:
  Euler variant ≥ 10 spurious spikes (and V outside [-90, 40] mV) while the semi-implicit cell stays in
  [-90, 40] mV with 0 spikes during the strong input.
- **Fig. 3.7 phase locking:** the spec's band (≥ 80% of spikes in the rising half-cycle) does not hold:
  RS at 115 pA DC fires at its own ~18 Hz rate and the 30 pA sine only modulates it (sine-only cell:
  2/7 spikes in the rising half). Not checked; the spike-shift band is.
- **Moderate input FE vs SI:** spike steps are identical for 4 of 7 spikes and within 2 steps for the
  rest (book: "identical graphs"). Checked as spike times within 2.5 ms.
- **1e-9 checks:** probe frames are Float32, so the strict trace-vs-direct checks (1e-9) are verified on
  Float64 engine state by this lane's script; `book_checks` use 1e-5 relative.
- **α trace method:** exact discrete map instead of RK4 (more accurate; identical to the direct sum).
- **`lif_cond` integration:** exact propagator with the conductance in the coefficient (the builtin
  `bionet.lif` holds the synaptic current over the step). Difference is O(dt) and documented.

## 6. Verification (dn1)
Scratch tool outside the repo (`dn1:~/code/ch3syn-tools`, path deps on this working copy's crates):
compiles every `components/*.bn` with `bionet_dsl::compile` (completeness required) and runs codegen
`generate` on each new IR; canonicalises `network.json`/`view.json` through `bionet_doc`; compiles each
example network against the catalog and writes engine bundles; validates the lesson with
`bionet_lesson`. A Julia script runs the bundles on `engine-julia` (BIONET_CODEGEN_JULIA set), reads
Float64 state, and evaluates `book_checks`, `book_checks_proposed` and the strict checks.
`book.stim_sine` (L-stim, not published yet) is provided to the scratch run by a local stand-in that
implements §7.2 exactly; it is not committed.

## 7. Lesson 11_book_ch3_synapses
Schema 1, `components` = the book ids used, network = the alpha/shunting/semi-implicit cells at
dt 0.1 / 1. Steps: α waveform (checkpoint on `v_max` of state `g_e_obs`), temporal summation
(prediction), excitatory vs shunting (checkpoints on `v_max`), semi-implicit stability (checkpoint on
`spike_count`). Checked by L-harness on Julia (`bionet-lessons-check` hard-codes 02-06).

## 8. Out of scope / not done
`nmda_cond` (optional 3.29: the book gives no Mg-block formula; it would add a `g_n` port beyond §7.3).
Plasticity items (L-ch3plast), quantal release and refractory Poisson (L-stoch).
