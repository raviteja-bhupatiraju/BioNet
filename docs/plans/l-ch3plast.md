# Plan: lane L-ch3plast — Chapter 3 plasticity content

Status: decision-complete plan, implemented in the same lane. Spec: `docs/plans/book-gap.md` §5 L-ch3plast, §7,
Appendix A items 3.18, 3.19, 3.22, 3.23, 3.25–3.28 (optional 1.5, 3.21), coordinator rulings; tutorial.md
t03_10–t03_14 and the user mandate (every book section a hands-on lab). Book: Maida, *Brain Simulation*,
§3.4–3.5, pp. 95–111 (read in full). Inputs from merged lanes: `l-plasticity.md` (§1, §3.3 timing, §3.4 probe
index order, §8 cost note), `l-stoch.md` + NEEDS ST7, `l-ch3syn.md` §2–3 (port and I3 conventions),
`l-lessonfmt.md` (sweeps, `proj_probes`, `frac_in`), `l-harness` (`bionet-book-check`, schema v0, 20 metrics).

## 1. Owned files
- `components/stdp_mult_alpha.bn`, `stdp_mult_direct.bn`, `stdp_inverted.bn`, `hebb_rate.bn`, `bcm.bn` (ids `book.<stem>`).
- `examples/book_ch03_stdp_window`, `book_ch03_stdp_single`, `book_ch03_song_balanced`, `book_ch03_song_latency`,
  `book_ch03_song_correlation`, `book_ch03_tetanus_ltp_ltd`, `book_ch03_anti_hebbian` (each `example.json`,
  `network.json`, `view.json`; canonical JSON; `"engines": "julia"`).
- `lessons/16_book_ch3_plasticity/lesson.json` (`"engine": "julia"`, rule L013).
- `docs/NEEDS.md` (append a section), this file. Nothing else.

## 2. Conventions (all five components)
- Kind `plasticity` (CONTRACT A4): one instance per synapse, state `w`, at most one non-spike out port.
  `param w0` (live) receives `ProjSpec.weight`; `state w = w0`. All params live; full didactic `doc` half
  (one, paragraph, derivation, grounding, status, ≥ 3 ref, ≥ 2 misconception, ≥ 2 experiment, a ladder link);
  ASCII; `ref` cites book pages. Solver `exact_linear` for the trace ODEs, `max_dt 1 ms`.
- Timing (l-plasticity §3.3): `on pre` runs at the arrival step with `t = t_n` (step start), `on post` after the
  step with `t = t_{n+1}` (the post spike's stamp), `when` rules at the step end. With delay = 1 step the pre
  time equals the presynaptic spike's stamp, so Δt = t_post − t_pre is exact on the grid. Every example uses
  `delay_ms = dt` for plastic projections.
- Same-step pairs (Δt = 0, eq. 3.27 is defined only for Δt ≠ 0) produce no change: the post spike of step m
  is applied before a pre spike of step m arrives (no LTP); the LTD read subtracts the post increment of the
  same stamp (`tp > t - 0.5*dt`), as `stdp_add.bn` does.
- Output: the α and exponential synapses output `g_e : Conductance` (ch3syn §2), so the post population is
  `book.lif_cond`. Conductance follows the current `w` immediately (book p. 104: "the LTP event took effect
  immediately"): `g_e = w*s` is refreshed in every rule that changes `w`.

## 3. Components
### 3.1 `stdp_mult_alpha` — book STDP, trace method (eqs. 3.26–3.27, 3.30–3.37), α conductance
- `w` = the book's K_syn in nS/ms (the α amplitude: G(t) = K·t·e^{−t/τα}, peak K·τα/e; K = 2, τα = 2 → 1.4715 nS).
- Params: `w0` (nS/ms, 2), `tau_alpha` (2 ms), `a_ltp` (103, percent), `tau_ltp` (14 ms), `a_ltd` (51, percent,
  ≤ 100), `tau_ltd` (34 ms), `k_min` (0), `k_max` (1000 nS/ms, "no clear limit"), `soft` (0..1, 0 = book).
- States: `w`, `ltp` (pre trace, proportion), `ltd` (post trace), `y` (α helper, 1), `s` (α kernel, ms),
  `g_e` (nS), `tp` (last post stamp, init −1e9 ms).
- Dynamics: `d(ltp)/dt = -ltp/tau_ltp; d(ltd)/dt = -ltd/tau_ltd; d(y)/dt = -y/tau_alpha` (exact, eq. 3.35).
  When rule (every step): `s = s*exp(-dt/tau_alpha) + dt*y; g_e = w*s` (exact α map: after n steps
  s = n·dt·e^{−n·dt/τα}, so it equals the direct sum at grid points for any dt).
- `on pre`: `w = clamp(w - w*(ltd - (if tp > t - 0.5*dt then a_ltd/100 else 0)), k_min, k_max); ltp += a_ltp/100; y += 1; g_e = w*s;`
- `on post`: `w = clamp(w + ltp*((1 - soft)*w + soft*(k_max - w)), k_min, k_max); ltd += a_ltd/100; tp = t; g_e = w*s;`
- Deviation (documented): eq. 3.37 adds the trace to K (K += ltp); that is additive and contradicts the
  multiplicative rule 3.26/3.28. We use K += K·ltp, which equals 3.28/3.29 exactly (the direct method).
  `soft = 1` makes potentiation proportional to (k_max − K) (soft bound, weight-dependent STDP; book p. 107
  "hard or soft bounds"), used for the additive-vs-multiplicative lab.

### 3.2 `stdp_mult_direct` — direct method (eqs. 3.28–3.29), same params minus `soft`
- Rings `tpre1..tpre8`, `tpost1..tpost8` (init −1e9 ms) instead of traces; `sk` (ms) = Σ_i (t − tpre_i)e^{−(t−tpre_i)/τα}
  evaluated in the when rule (direct α sum, eq. 3.11), `g_e = w*sk`.
- `on post`: `w = clamp(w + w*Σ_i a_ltp/100·exp(-(t - tpre_i)/tau_ltp), ...)`, shift post ring, `tpost1 = t`, `g_e = w*sk`.
- `on pre`: `w = clamp(w - w*Σ_j a_ltd/100·exp(-(t - tpost_j)/tau_ltd)·(if t - tpost_j > 0.5*dt then 1 else 0), ...)`,
  shift pre ring, `tpre1 = t`, `g_e = w*sk`.
- Exact (= trace method to rounding) while ≤ 8 spikes of each side lie within the window; older spikes are
  dropped (documented truncation; < 1e-9 relative after 705 ms for τ 34 ms).

### 3.3 `stdp_inverted` — anti-Hebbian window (p. 107–108)
Same machinery as 3.1 with the window mirrored in time: post-before-pre potentiates
(+a_ltp·e^{Δt/τ_ltp}, applied on pre from a post trace), pre-before-post depresses (−a_ltd·e^{−Δt/τ_ltd},
applied on post from a pre trace). Defaults as Fig. 3.8, so Δw_inv(Δt) = Δw(−Δt). Same-step exclusion on the
pre side. No `soft`.

### 3.4 `hebb_rate` — rate Hebb (eq. 3.25), with an optional LTD threshold
- Rate traces `r_pre`, `r_post` (Hz; +1/tau_r per spike, decay tau_r = 200 ms: "several hundred ms").
- When rule: `w = clamp(w + dt*eta*r_pre*(r_post - theta), w_min, w_max)`. `theta = 0` is eq. 3.25 (pure LTP,
  runaway); `theta > 0` is the book's "LTD rule along similar lines" (p. 98): low post rate weakens.
- Output: exponential conductance `g_e` (tau_syn 5 ms, jump w per pre spike, eq. 3.38). Params `w0` (nS),
  `eta` (nS·ms; rates in 1/ms), `theta` (Hz), `tau_r`, `tau_syn`, `w_min`, `w_max`.

### 3.5 `bcm` — BCM sliding threshold (opt. 1.5; homeostatic flavour of 3.21, p. 99/109)
`w += dt*eta*r_pre*r_post*(r_post - theta_m)` (clamped), `theta_m += dt*(r_post^2/r_target - theta_m)/tau_theta`
(Euler, dt ≪ tau_theta), same traces and output as 3.4. Fixed point r_post = r_target.

## 4. Examples (dt, design, `book_checks`; bands measured on Julia and pinned with margin)
All plastic projections: delay = dt. Probe/weight checks use projection probes `"<proj>.w[i]"` (D2; index = canonical
synapse id = pre index for one post neuron, l-plasticity §3.4).

| slug | items | dt / T | design | checks |
|---|---|---|---|---|
| stdp_window | 3.22, 3.28 | 1 ms / 400 ms | `pre` single_spike 200 ms; `post` lif_cond fired one step after `drive` (single_spike → exp_cond_gen, strong, short τ); observer-like weak plastic projections `hebb` (stdp_mult_alpha) and `anti` (stdp_inverted), w0 = 1 so Δw = w_end − 1. Sweep `pairing`: drive.t_spike so that Δt = −100..100 step 5 (41 points) | `sweep` of `weight_mean hebb` pointwise = 1 + Δw(Δt) (eq. 3.27, Δw(0) = 0), tol 0.02 (2 points); same for `anti` mirrored; default run Δt = +10: w = 1.5056; post fires once |
| stdp_single | 3.23, 3.24 | 1 ms / 200 ms | `pre` regular_input period 29 ms (first spike 10 ms); `drive` regular_input period 37 ms → two cells `post_trace`, `post_direct` (each fired 1 step after drive); `trace` (stdp_mult_alpha) and `direct` (stdp_mult_direct), K0 = 2, τα = 2 | G peak before the first post spike = 1.4715 ± 0.01 (projection probe `trace.g_e`, and `post_trace.g_e_obs`); w rises at each post spike, falls at each pre spike except the first (= 0) (`difference` of `probe_at` around each stamp); `trace_diff` w and g_e direct vs trace ≤ 1e-5 (Float32 frames; 1e-9 on Float64 by the lane script) |
| song_balanced | 3.25, (3.24) | 0.1 ms / 400 s (§9) | Song et al.: `col10`, `col20`: `post` bionet.lif (τm 20, c_m 250 → g_L 12.5 nS, v_rest −70, v_th −54, v_reset −60, t_ref 1) ← 1000 bionet.poisson at 10 / 20 Hz via exp_cond_stdp (τ 5, w_max = 0.015 g_L, a_plus ∝ w_max, a_minus = 1.05 a_plus, τ± 20) + 200 Poisson 10 Hz via exp_cond (e_rev −70, 0.05 g_L); `mult` column: lif_cond ← 1000 Poisson 10 Hz via stdp_mult_alpha (scaled amplitudes, `soft` per calibration) + 200 inhibitory alpha_cond_inh | post rates in last 50 s ∈ [5, 20] Hz both columns; ratio rate20/rate10 ≤ 1.9 (§9); mean weight col20 < col10; (bimodality: lesson `frac_in`) |
| song_correlation | 3.27 | 0.1 ms / 200 s | as col10, excitatory = 100 `book.poisson_corr` c 0.1 + 900 poisson_corr c 0 (different seeds, ST7; §9) | weight_mean(corr) / weight_mean(uncorr) ≥ 2 (100 sampled synapses each) |
| song_latency | 3.26 | 0.1 ms / 50 s | 10 groups × 20 bionet.regular_input at 4 Hz, group k fires 3k ms after volley onset (phase0), exp_cond_stdp onto one bionet.lif; 200 volleys | post first-spike latency (relative to group 0) in the last volley ≤ 0.7 × first volley (`ratio` of `difference`s of `first_spike_ms`) |
| tetanus_ltp_ltd | 3.18, 3.19, 1.5, 3.21 | 1 ms / 300 s | `tet`: 10 fibres regular 100 Hz for 1 s (t 1–2 s) → lif_cond via hebb_rate (θ > 0); `lf`: 10 fibres 1 Hz for 300 s, same rule; `run`: 20 Poisson 10 Hz via hebb_rate θ = 0 (runaway); `bcm`: 20 poisson_inhom 10 Hz, +10 Hz at 150 s, via bcm | tet: w(3 s) > 1.2 w0 (LTP); lf: w(300 s) < 0.8 w0 (LTD); run: w rises monotonically (3 differences > 0) and ends at w_max; bcm: post rate ≈ r_target before and after the input step, w inside the bounds |
| anti_hebbian | 3.28 | 1 ms / 20 s | `teacher` regular 5 Hz fires `hebb_cell` and `anti_cell` (exp_cond_gen, strong); `early` (10 ms before teacher) and `late` (10 ms after) groups of 20 regular_input; stdp_mult_alpha onto hebb_cell, stdp_inverted onto anti_cell, same params | hebb: w(early)/w(late) ≥ 3; anti: w(late)/w(early) ≥ 3 |

## 5. Calibration (Song)
Order (tutorial.md t03_14, risk 5): start from Song's values in BioNet units (w_max 0.1875 nS, a_plus 0.005·w_max,
a_minus 1.05·a_plus, initial w = w_max/2); if 200 s does not converge, raise a_plus (×2, ×4) keeping the ratio;
then adjust w_max (first knob of tutorial.md) until both columns fire in 5–20 Hz with ≥ 70 % of weights within
10 % of a bound. Fallback if no setting reaches bimodality: check only "rate ratio < input ratio" (risk 5) and
record it here and in NEEDS. The multiplicative column is calibrated (amplitudes, k_max, soft) so that its
weights stay unimodal (< 30 % near the bounds) at a comparable output rate; the measured result for the book's
own rule (soft = 0) is recorded either way.

## 6. Lesson `16_book_ch3_plasticity` (schema 1, engine julia)
One network = the sub-networks of §4 (window, single synapse, tetanus/LF/runaway, Song col10/col20 + mult +
correlation + latency, anti-Hebbian), with per-step `dt_ms`/`run_ms` so short steps stay short. Heavy Song
measurements share one checkpoint run. Steps: narrative (Hebb, Bliss–Lømo) → prediction (tetanus vs 1 Hz) →
checkpoint `tetanus` (dt 1, 300 s) → narrative (STDP window) → prediction (Δt = +10 ms → +50 %) → checkpoint
`window` (sweep, `max_dev` vs eq. 3.27, `proj_probes`) → prediction (first peak K·τα/e = 1.47) → checkpoint
`single_synapse` (G peak, direct = trace) → prediction (doubling the input rate) → checkpoint `song` (400 s:
rates, ratio, `frac_in` near bounds ≥ 0.7 (20 Hz) / ≥ 0.6 (10 Hz, §9) additive, ≤ 0.3 multiplicative, correlated ≥ 2× uncorrelated,
latency ratio) → checkpoint `anti_hebbian` → reflection (competition). Misconception: "Any activity strengthens
a synapse / learning makes all synapses grow". Validated with `validate_with_components`; graded by
`bionet-book-check`.

## 7. Verification (dn1 only)
1. Scratch tool `dn1:~/code/ch3plast-tools` (path deps on this copy; not committed): compile every `.bn`
   (no warnings for the five, `validate_ir`, codegen), canonicalise example JSON, `validate_example`, lesson
   `validate_with_components`, write engine bundles.
2. Julia scratch runner (Float64 state of plastic projections): STDP window vs eq. 3.27 at all 41 points,
   direct = trace to 1e-9 (w and g_e), Song weight histograms (bimodality, fraction near bounds), calibration sweeps.
3. Main's `bionet-book-check` built from this copy (with `bionet-codegen-julia`), Julia `~/.juliaup/bin/julia`,
   `--only` each new slug and the lesson; then the whole book set once. `bionet-content` + `bionet-lesson` tests
   in `~/code/targets/BioNet-book-ch3plast-test`. No Rust changes → no clippy needed.

## 8. Known deviations (spec / book)
- Eq. 3.37 replaced by K += K·trace (§3.1).
- Bimodality and "weight steps aligned" are not v0 `book_checks` metrics: bimodality is graded in the lesson
  (`frac_in`), alignment by per-spike `difference` checks; a `weight_frac_near_bounds` metric is a NEEDS item.
- 1e-9 direct-vs-trace only on Float64 (lane script); frames are Float32 (as ch3syn NEEDS 3).
- Tetanus/LTD use the rate rule (book p. 98 explicitly reasons with rates for these protocols); pair STDP
  cannot produce LTD at 1 Hz when each pre spike causes the post spike.
- 3.20 short-term plasticity and 1.10 associative memory: no owned file (book-gap §5 lists none); NEEDS.
- No figure-overlay CSVs (book/reference is L-harness's); sweep `expect` lists carry eq. 3.27 instead.

## 9. Results (dn1, Julia 1.13.3, main's `bionet-book-check` built from this copy + the CP1 patch, 2026-11-14)

Blocker found: main's bionet-doc and bionet-lesson (L407) accept only `Kind::Synapse` in projections, so no
document can use a plasticity rule. Verification ran in a scratch tree = this copy + the two-line relaxation
(NEEDS CP1). Without it the five examples with generated rules and the lesson fail to compile.

Calibrated values (pinned in the files):
- Song (balanced, correlation): bionet.lif τm 20, c_m 250, v_rest −70, v_th −54, v_reset −60, t_ref 1;
  exp_cond_stdp τ_syn 5, τ± 20, **w_max 0.5625 nS (0.045 g_L, 3× Song)**, a_plus 0.01·w_max,
  **a_minus/a_plus 1.11**, initial w 0.3·w_max; inhibition 200 × 10 Hz, 0.625 nS, e_rev −70; **400 s**.
  Song's own values (w_max 0.015 g_L, a+ 0.005, ratio 1.05) balance the rates (11 / 16.5 Hz after 1000 s)
  but reach only 50–72 % of weights near a bound after 1000 s. Ratios ≥ 1.13 silence the neuron, 1.05–1.07
  with large w_max overdrive it (30–60 Hz): the balance point is very sensitive to the LTD excess.
- Multiplicative column: stdp_mult_alpha with the book window at 1/100 scale (1.03 / 0.51 %, τ 14 / 34),
  τα 2 ms, soft = 1, k_max 0.27, K0 0.135.
- Correlation: 100 of 1000 inputs correlated (poisson_corr c 0.1), 200 s (500 at c 0.2 drives ~200 Hz).
- Latency: 10 groups × 20 regular_input at 4 Hz, 3 ms apart; exp_cond_stdp w0 0.22, w_max 0.4, a_plus 0.002, ratio 1.05; 50 s.
- Tetanus: hebb_rate θ 30 Hz, η 0.15 nS·ms, w0 2 nS (10 fibres); runaway η 0.2, w0 2.5; BCM η 50 nS·ms²,
  τθ 2 s, r_target 10 Hz, w0 2.5.

Measured (examples, `bionet-book-check`; Float64 lane script where noted):

| check | book / spec | measured |
|---|---|---|
| Fig 3.8 window, 41 lags −100..100 ms | eq. 3.27 ± 2 points | all 41 within tolerance, both rules (inverted = mirror) |
| Δt = +10 ms | +50.4 % | K 1 → 1.5042 (anti: 0.6200) |
| Fig 3.9 first G peak (K0 2, τα 2) | 1.47 | 1.47152 |
| LTP at each post spike / LTD at each pre spike except the first | yes | 6/6 up, 6/6 down, first pre 0 |
| direct = trace | 1e-9 | 7.2e-16 (w), 9.0e-16 (g) relative, Float64 |
| Song rates (last 50 s), 10 / 20 Hz inputs | 5–20 Hz | example 9.3 / 15.0 Hz (ratio 1.62, CV 0.98); lesson streams 9.4 / 18.2 Hz (ratio 1.94) |
| bimodality (within 10 % of a bound) | ≥ 70 % | 20 Hz column 85–88.5 %; 10 Hz column 64–71 % (seed dependent, still rising at 400 s; lesson 71 %) |
| multiplicative (soft bound) | unimodal | 0 % near bounds, 10.0 Hz; book rule (soft 0): all K decay together, cell falls to 0.4 Hz |
| correlated / independent mean weight | ≥ 2 | 15.7 (post 21.5 Hz) |
| latency after 200 volleys | ≤ 0.7× | 15.8 → 9.1 ms (0.58×) |
| tetanus 100 Hz 1 s | potentiates | +36.5 %, kept to 300 s |
| 1 Hz 5 min | depresses | −67 % |
| runaway (θ = 0) | grows to w_max | accelerating (3.5× faster growth later), hits 10 nS at ~115 s |
| BCM | (opt) | 10.1 Hz before and after doubling the input rate |
| anti-Hebbian | inverted | hebb early/late 152×, anti late/early 121× |

Lesson 16 (graded with the LF1 scratch runner, NEEDS CP9; main's harness cannot grade extension lessons):
tetanus +35 %, 1 Hz −67 %, runaway at 10 nS, BCM 9.5 Hz; window max deviation 4.8e-5 over 41 points;
G peak 1.4715, direct − trace 0; Song step see above (frac_in 0.885 / 0.71 / 0.0, latency 16.2 → 9.5 ms);
anti-Hebbian 145× / 121×. Lesson dt per step: 0.5 ms (tetanus, window, single, anti; all lesson
projections have delay 0.5 ms), 0.1 ms (Song). Run time on dn1 (shared): tetanus step 212 s, Song step 21 min.

Lane tools (scratch, not committed, as in L-ch3syn/L-stoch): `dn1:~/code/ch3plast-tools` (canonicaliser,
bundle writer, Float64 Julia runner, calibration driver, LF1 lesson grader `lgrade`) and the example/lesson
generators `gen.py`/`lesson.py` (examples and lesson JSON are generated, then canonicalised by bionet-doc).
