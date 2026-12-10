# Plan: lane L-stoch — stochastic book content (book-gap.md §5, items 2.19, 2.20, 3.10, 3.15, 3.27, 3.32, 3.33, opt 3.34)

Status: decision-complete plan, implemented in the same lane. Inputs: `docs/plans/book-gap.md` (§2, §3 D1, §5 L-stoch, §7, Appendix A), `docs/plans/l-whitelist.md` (§3 keying, NEEDS W1/W4), codegen.md §0.9, harness schema `BioNet-book-harness/docs/plans/l-harness.md` §1, the book pp. 70-73 and 111-117.

Owned: `components/{poisson_ref,poisson_inhom,poisson_corr,quantal_syn,lif_noise}.bn`, `examples/book_ch02_poisson_refractory`, `book_ch02_inhom_poisson`, `book_ch03_quantal`, `book_ch03_efficacy`, `book_ch03_temporal_summation_ref`, `book_ch03_rs_three_synapses_ref`, `lessons/17_book_noise/`, `docs/NEEDS.md` (my section), this file.

## 1. Conventions used by every component
- Every random component has `param seed : 1 = 1 [0 .. 1e9] live "Random seed."` (W4). Examples give every population and every quantal projection its own seed value.
- Bernoulli per step uses the book's rule `u < r*dt` (p. 72), not `1 - exp(-r dt)` of `bionet.poisson`: the expected count per step is then exactly `r*dt`, so PSTHs and mean rates are unbiased for any dt with `r*dt <= 1`. At most one spike per step.
- Event rules see `t = t_n + dt` (codegen §0.6); time-varying rates are evaluated at the step midpoint `t - 0.5*dt`.
- One call site gives one value per (instance, step) (W4). Where several independent draws are needed in one step (binomial release), every draw is its own call site.
- All params live; ids `book.<stem>`; full didactic half (same text lint as content components); ASCII; `ref` cites book pages.

## 2. Components
| file | kind, solver, max_dt | model |
|---|---|---|
| `poisson_ref.bn` | input, exact_linear, 1 ms | `rate` (Hz, the **mean output rate**), `t_ref` (ms, dead time), `seed`. Rule `t - t_last > t_ref + 0.5*dt and u < rate*dt/max(1 - rate*t_ref, 1e-6)` then `isi = t - t_last; t_last = t; emit` (inputs may not use `refractory`, dsl E0209, so the dead time is a condition on `t_last`). The generator is off for `n = round(t_ref/dt)` steps after a spike (the book's "turn the generator off", p. 73). ISI = `n*dt + G*dt`, G geometric with `p = r_on*dt`, `r_on = rate/(1 - rate*t_ref)`, so the mean ISI is exactly `1/rate` for any dt (when t_ref is a multiple of dt). Without the compensation 30 Hz with 2 ms would give 28.3 Hz (outside the 30 ± 1.5 band). States `t_last` (init -1e9 ms), `isi`. |
| `poisson_inhom.bn` | input, exact_linear, 1 ms | `r(t) = max(0, r0 + r1*sin(2 pi freq t_mid) + r_step*heaviside(t_mid - t_step))`, `t_mid = t - dt/2`; monitor state `r`; second rule `u < r*dt`. Covers the sine and the step forms (p. 73). |
| `poisson_corr.bn` | input, exact_linear, 1 ms | Thinned shared mother process: `m = max(c, max(rate*dt, 1e-12))`; rule 1 sets state `mother = rand_shared(seed_mother) < rate*dt/m`; rule 2 `mother > 0.5 and rand_uniform(seed) < m` emits. Child rate = `rate`, pairwise count correlation = `(m - rate dt)/(1 - rate dt)` ≈ c; c = 0 degenerates to independent Bernoulli. Populations with equal `seed_mother` share one mother (correlated groups across populations); `seed` must differ per population. |
| `quantal_syn.bn` | synapse, exact_linear, 1 ms, out `i_syn : Current` | Binomial release (eq. 3.42): `w` = quantal amplitude K (pA, projection weight), `n_sites` N (1..20, rounded), `p_rel` s, `tau_syn`, `seed`. On pre: `k_last = sum_{i=1..20} (if n_sites > i - 0.5 and rand_uniform(seed) < p_rel then 1 else 0)` (20 call sites), `i_syn += w*k_last`; `d(i_syn)/dt = -i_syn/tau_syn`. Mean PSC peak per spike = N·s·K (eq. 3.39). **Deviation:** current output only (a generated synapse has exactly one non-spike out port, julia-engine D3); a conductance twin is a NEEDS item. |
| `lif_noise.bn` | neuron, euler, 1 ms | LIF + Euler-Maruyama: `d(v)/dt = (v_rest - v)/tau_m + (i_syn + i_e)/c_m + sigma*sqrt(2/(tau_m*dt))*rand_normal(seed)`; stationary sd of v = sigma (exactly `sigma/sqrt(1 - dt/(2 tau_m))` for EM). Threshold, reset, refractory as `lif_curr`. Optional item 3.34 (channel-noise fluctuations of Fig. 3.10). |

## 3. Examples (all `engines: julia`, `book` + `book_checks` schema v0)
1. `book_ch02_poisson_refractory` (2.19, Fig. 2.15): `trials` 6 × poisson_ref 30 Hz / 2 ms (the figure, seed 3), `stats` 100 × poisson_ref (seed 2); 10 s; runs dt 1 ms (book) and 0.1 ms. Checks: rate 30 ± 1.5 on both runs, isi_mean 33.3 ± 1.7, isi_cv ≈ 1 − rate·t_ref (dt 0.1: 0.94 ± 0.03).
2. `book_ch02_inhom_poisson` (2.20): `sine` 500 × r0 30, r1 20 Hz, 2 Hz; `step` 500 × 10 Hz + 30 Hz from 1 s; 10 s, dt 0.1. Checks: rate_hz in windows at sine peak/trough and before/after the step vs the analytic window mean of r(t) (±10 %), whole-run rate = r0.
3. `book_ch03_quantal` (3.32, 3.34; Fig. 3.11, 3.10): `pre` 100 × `bionet.regular_input` 10 Hz, OneToOne quantal synapses (N 10, p 0.5 and p 0.2, K 10 pA, tau 2 ms) onto two groups of 100 `bionet.perfect_if` charge counters (never spike; each quantum raises v by a fixed step, so the staircase counts quanta); `psp`: 4 `lif_noise` cells (sigma 0.3 mV) receiving one presynaptic train through a quantal synapse: four different PSPs per spike (Fig. 3.10). 10 s, dt 0.1 → 10^4 release events per group.
4. `book_ch03_efficacy` (3.33): one `pre` 100 × `bionet.poisson` 10 Hz, AllToAll quantal projections onto four single perfect_if counters: (N 10, s 0.2, K 10), (N 2, s 1, K 10), (N 20, s 0.5, K 2) all E = 20 pA, and (N 10, s 0.5, K 10) E = 50 pA. Same spike train for all, so counter ratios = efficacy ratios: 1 ± 2 % and 2.5 ± 2 %; reliable group gives the absolute scale.
5. `book_ch03_temporal_summation_ref` (3.10): L-ch3syn's `book_ch03_temporal_summation` with `train` = poisson_ref 30 Hz / 2 ms.
6. `book_ch03_rs_three_synapses_ref` (3.15): L-ch3syn's `book_ch03_rs_three_synapses` with `inputs` = 3 × poisson_ref 30 Hz / 2 ms (seed per population). Examples 5 and 6 use `book.lif_cond`, `book.alpha_direct`, `book.alpha_cond`, `book.izh2007_cond` of lane L-ch3syn (not yet in main): they are verified with those files borrowed into the dn1 test tree only and must merge after L-ch3syn (NEEDS).
Bands in `book_checks` are measured once on Julia (seeded, deterministic) and set with margin where the quantity is random; analytic bands where the book gives the number.

## 4. Lesson `lessons/17_book_noise/lesson.json` (schema 1, metrics mean_rate / spike_count / isi_cv / v_max)
Top-level `"engine": "julia"` (L-lessonfmt L013). Misconception: "random spiking cannot be reproduced or controlled; noise just blurs a signal". Steps: narrative (Poisson, dead time) → prediction (CV with a 2 ms dead time) → checkpoint (rate 30 Hz, CV) → manipulation (t_ref 10 ms: rate stays 30 Hz, CV drops to 0.7) → narrative (quantal release) → prediction (failure probability for N 10, s 0.2 = 0.107) → checkpoint (a release detector neuron fires on 89 % of the spikes) → challenge (correlated inputs: raise c so a coincidence-detecting lif_curr fires at >= 5 Hz, 0.4 Hz at c = 0, 9.5 Hz at c = 0.5, input rate 10 ± 1.5 Hz) → reflection. Checked by L-harness (`bionet-book-check`), not by `bionet-lessons-check`.

## 5. Verification (dn1; Julia engine at `-t 1` until NEEDS W1 lands, single chunk = exact)
- `dn1-build check` on this copy; `bionet-content` tests (target `~/code/targets/BioNet-book-stoch-test`), clippy not needed (no Rust changes).
- A test tree on dn1 = this copy + harness crates `bionet-analysis`, `bionet-book-check` (from `BioNet-book-harness`) + a scratch bin `stoch-stats` (not committed) + the L-ch3syn components (for examples 5-6 only). `bionet-book-check` evaluates every `book_checks` entry and the lesson; `stoch-stats` computes what the schema cannot express:
  - KS of `ISI - n*dt` against the exponential with `lambda = -ln(1 - p)/dt` (exact at grid points; ECDF compared at support points), p > 0.01; min ISI ≥ 2 ms; rate 30 ± 1.5 Hz.
  - PSTH (folded over cycles, 25 ms bins) vs r(t) within 10 % per bin; step pop before/after.
  - per-event quanta from the counter staircases: χ² vs Binomial(10, p) (bins with expectation < 5 pooled), p > 0.01, P(0 | 0.2) = 0.107 ± 0.01, P(5 | 0.2) = 0.026 ± 0.005; mean = N·p·K ± 2 %.
  - poisson_corr: rate ± 5 %, count correlation (100 ms bins) c ± 0.03 for c 0 and 0.2.
  - lif_noise: subthreshold sd = sigma ± 3 %, mean = v_rest + i_e·tau/c_m ± 0.1 mV.
  - bit-exact: every example run twice gives identical spikes and probes; another seed differs.
- Every `.bn` compiles via `bionet-dsl` with no warnings and passes codegen (content tests compile the whole directory; the stats bin also asserts zero warnings for the five files).

## 6. Implementation record (2026-11-13)
Verified on dn1 in a tree = current main (L-ch3syn, L-lessonfmt, L-harness merged) + the L-stoch files, Julia engine `--threads=1`:
- `bionet-book-check` (main): 6/6 examples and lesson 17 pass. `bionet-content`, `bionet-lesson`, `bionet-lessons-check`, `bionet-book-check` suites: 138 passed.
- Five components: no warnings, complete, `validate_ir` clean, codegen OK.
- poisson_ref (stats, 100 × 10 s): dt 1: 29.92 Hz, min ISI 3.0 ms, KS (grid) D 0.0068 p 0.12; dt 0.1: 29.83 Hz, min ISI 2.1 ms, KS D 0.0042 p 0.68. Seed sweep 1-10 at dt 0.1: p-values 0.008, 0.68, 0.40, 0.28, 0.16, 0.34, 0.78, 0.61, 0.08, 0.49 (uniform as expected; seed 1 is the one in ten below 0.01, so the example uses seed 2 and this is recorded here). Against the continuous exp(r_on) at dt 1 the KS fails (p 0.004): that is the dt = 1 ms discretisation, not the dead time.
- inhom: folded PSTH (25 ms bins, 20 cycles, 1000 neurons) within 2.0 % of r(t); step 10 → 40 Hz.
- quantal (10^4 events per group): p 0.5: chi2 2.58 df 10 p 0.99, mean 49.91 pA (N p K 50, -0.18 %); p 0.2: chi2 4.82 df 7 p 0.68, P(0) 0.110, P(5) 0.0266, mean 19.93 pA (-0.37 %).
- efficacy (10272 events): E 9.98, 9.98, 25.09 pA vs 10, 10, 25 (within 0.4 %).
- poisson_corr (100 s): rates 10.03 / 9.88 Hz, correlation 0.002 (c 0) and 0.211 (c 0.2, theory 0.199), across populations 0.203.
- lif_noise: sd 0.999 / 1.007 mV (sigma 1, EM theory 1.0013), means -65.005 / -57.000 mV; sigma 3 at 3.8 mV below threshold fires, sigma 0 does not.
- Bit-exact reruns for every example and network; changing one seed changes only that population or projection.
