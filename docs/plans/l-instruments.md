# Plan: lane L-instruments (analysis instruments and plots, app side)

Status: plan, then executed in the same lane. Author: L-instruments agent, 2026-11-13.
Spec: `docs/plans/book-gap.md` §5 (L-instruments), §6 (tutorial capability mapping), §7, Appendix A items marked (d)
(1.3, 2.8, 2.12, 4.7, 4.12, 7.1, 7.3–7.5, 7.8–7.12, 7.14; histogram views for 3.32, weight views for 3.25), coordinator
rulings D1–D10. Inputs: `docs/plans/l-host.md` (merged), L-harness `bionet-analysis` (published API, code still in the
harness lane), L-lessonfmt D-F11 (instrument/plot declarations), `ui-polish.md` (tokens, hand-painted plots, sizing rule),
`learn.md`.

Owned: `crates/bionet-app/src/instruments/**` (new), `crates/bionet-app/src/plots.rs`, minimal registration in
`crates/bionet-app/src/{app.rs,lib.rs}` and `crates/bionet-app/Cargo.toml` (one dependency line), `docs/NEEDS.md`
(append), this file. `crates/bionet-analysis/**` and `book/**` are main's (L-harness merged; pulled into the working
copy unchanged, read-only here). `sidedock.rs`, `shot.rs`, `main.rs`, `bionet-doc` are not touched (see §6).

## 1. Decisions

**I1 Where instruments live.** The bottom panel (`egui::Panel::bottom("plots")`) gets a 26 px tab strip:
`Scope` (today's raster + voltage, `plots_ui`, unchanged) followed by one tab per open instrument (title, close icon),
and an `Add instrument` menu on the right. The side dock stays as is (its 280–360 px width is too narrow for plots).
Registration in `app.rs` is: one field, its default, the panel call, and one probe-pin call (§5).

**I2 Instrument kinds = L-lessonfmt D-F11, plus `gating`.** `instruments::spec::Instrument` deserialises exactly the
D-F11 JSON (`kind` tag, snake_case, same field names: `trace`, `raster`, `phase`, `space_time`, `profile`, `histogram`,
`rate`, `difference`, `sweep_curve`, `bifurcation`) so L-tutorial-ui can pass a lesson's instrument JSON straight
through. Additive optional fields (ignored by L-lessonfmt today; NEEDS LI3):
- `phase`: `x_range`, `y_range` (`[lo, hi]`), `seeds` (`[[x, y], ...]` trajectory starts), `hybrid` (default true:
  apply `when` event rules, needed for 7.14).
- `sweep_curve`: `pop`, `name`, `values` | `range {from, to, n}`, `measure` (`isi_rate` default | `rate` | `count`),
  `duration_ms`, `window_from_ms` — a self-contained live sweep (f-I panel). Without them the curve comes from
  externally supplied sweep data (lesson sweep, `bionet-cli sweep` result).
- `bifurcation`: `param`, `range {from, to, n}`, `x`, `y` — an IR scan; without them, a simulated diagram from sweep
  data (min/max of `state` per sweep point within `window`).
- new kind `gating {pop, x?, states?, tau?}`: steady states s∞(x) and time constants τ_s(x) of every state whose ODE is
  affine in itself (HH gates, item 4.7), x defaults to the first state.
Unknown fields are tolerated (no `deny_unknown_fields`), so later lessonfmt fields do not break the app.

**I3 Three layers, all pure except the last.**
1. *Data* (`data.rs`): `InstrumentData` = spikes per population name (`size`, `(neuron, t_ms)`), traces per
   `(target, state)` → neuron → `bionet_analysis::Trace`, `dt_ms`, `t_end_ms`. Built from the live app
   (`from_live`, model + `SimHistory`), from `bionet_host::RunResult` (`from_run_result`, feature `julia`), or by
   callers (lessons, tests). `PopModel {component: ComponentIr, params}` gives instruments that need equations the IR of
   a population. `SweepData {param, points: Vec<(x, InstrumentData)>}` carries sweeps.
2. *Compute* (`compute.rs`, `phase.rs`, `sweep.rs`): `compute(spec, &Env) -> Figure`, a theme-free description:
   lines (style solid/dashed/dotted, role or palette colour), bars, arrows, point markers with shape, heatmap, reference
   lines, readout text, empty-state message, axis labels and optional fixed ranges.
3. *Paint* (`plots.rs::paint_figure`): one hand-painted renderer for every figure, using `Bench` tokens, `PlotXf`,
   `nice_ticks`, `format_tick`, the readout chip and the card frame of the Scope; heatmaps are a cached texture.
Figures are cached per panel by a key (spec, data revision, model parameters, view); live data is re-read at most every
0.25 s while running and immediately when paused, so painting is the only per-frame cost.

**I4 Colour.** Bench stays dark in Dark and Light (ui-polish D3). Series palette = Okabe-Ito
`[SKY_BLUE, ORANGE, BLUISH_GREEN, REDDISH_PURPLE, YELLOW, VERMILLION]`; series k ≥ 3 also get a dash pattern, so no
series relies on hue alone. Roles: x-nullcline ORANGE solid, y-nullcline SKY_BLUE dashed, trajectories palette from
BLUISH_GREEN, reference (book CSV) overlays `card_title` white dotted with a `book` legend chip, analytic curves
`highlight` dashed, vector field `axis_text` at alpha 150. Fixed points: filled disc = stable, hollow ring = unstable,
square = saddle (shape carries stability, colour does not). Heatmap colormap: viridis (10 anchors, linear interpolation),
monotone luminance. Population-bound series use the population colour (`pop_colors`).

**I5 Phase plane.** `bionet_analysis::Plane` on the two states (other states frozen at the initial state, parameters
= population parameters). Grid 121 × 121 for nullclines (marching squares), each vertex then refined by Newton
projection onto the zero set (`p -= f ∇f / |∇f|²`, ≤ 8 iterations), so nullcline points are exact to ~1e-12.
Vector field 21 × 15 arrows, length normalised in screen space (log-scaled magnitude to alpha). Fixed points:
`fixed_points(range, 12)`, each with `readout()` ("unstable spiral (τ = 0.268, Δ = 0.857)") and eigenvalues in the
readout box. Trajectories: RK4 at the component's `max_dt_ms` (≤ 0.05 time units), 2000 time units cap, starting at
the initial state plus every seed; with `hybrid`, `when` rules are applied after each step (Assign/AddTo, sequential,
as codegen §11), reset jumps drawn dotted. Clicking the plane adds a seed (max 6, `Clear` resets). Probed traces of
the same pop are overlaid when both states are recorded. Auto range: extents of trajectory and fixed points, padded by
25 % (min half-width 0.5 in state units).

**I6 Sweeps (f-I, type II f-I, rheobase).** `sweep.rs::SweepRequest {network, components, target pop, param,
values, duration_ms, window_from_ms, measure pop}`. Backends:
- `RefBackend` (feature `mock`): in-process `bionet_ref::RefEngine`, one build per point; BNSS-1 builtins only.
- `HostBackend` (feature `julia`): `bionet_host::run_sweep` with `ProcessClient` per job (jobs = min(4, cores)),
  engine root from `hostclient::locate_engine_root`, result converted by `sweep_data_from_result` (pure, tested).
A `SweepJob` runs a backend on a thread and reports progress through a channel; the panel polls it and requests a
repaint only while a job runs (idle repaint policy unchanged). The f-I figure plots `measure` vs parameter, and for
LIF-shaped components (`tau_m, c_m, v_rest, v_reset, v_th, t_ref`) the closed form
`f = 1000 / (t_ref + τ ln((R I + v_rest − v_reset)/(R I + v_rest − v_th)))`, `R = τ/C`, as a dashed analytic curve.

**I7 Bifurcation.** IR scan: `scan_fixed_points` over `range`, branches drawn solid where stable and dashed where
unstable, attractor envelope (min and max of `x` after a transient, RK4 from the initial state) as a shaded band and
two thin lines, Hopf points from `hopf_crossings` as vertical reference lines labelled `Hopf ≈ -0.347`. Sweep-data
variant: min/max of the probed `state` per point within `window`.

**I8 Spike instruments.** `histogram {source: isi}`: pooled ISIs of a population (window = spec window or everything
recorded), bins from 0 to the 99th percentile; readout `n`, mean ISI, CV (`isi_cv`), rate. `histogram {source:
trace_last}`: last sample in the window of every trace of the target (weights, D2). `rate`: PSTH bars (Hz per bin, all
neurons of each listed pop) plus the population rate line; readout of mean rate. Raster instrument = scatter of spikes.

**I9 Traces, difference, overlays, profile, space-time.** `trace`: one line per selected trace (projection `w` traces
are the weight-evolution view, 3.25). `difference`: `a − b` or `|a − b|` on the common samples (2.12), with max |Δ| in
the readout. Overlays: CSV (`bionet_analysis::Csv`) loaded from the repository root (`$BIONET_ROOT`, the executable's
folders, the current folder: first folder containing `book/` or `components/`), cached by path; a missing file shows an
inline note, not an error dialog. `space_time {pop, state}`: heatmap time × neuron index, time binned to at most 800
columns (min/max preserving: the sample with the largest |deviation from the column mean| is kept), colour range = data
min/max; `profile`: V(x) lines at the samples nearest to each `t_ms`. Live space-time pins all neurons of the pop
(≤ 4096) through `ProbeSet::pinned` while the instrument is open and no lesson runs; pins added by instruments are
tracked and removed again.

**I10 Embedding API for L-tutorial-ui.** `instruments::InstrumentPanel::new(spec)` +
`instrument_ui(ui, &mut panel, &Env) -> InstrumentOut` draws one instrument (toolbar + figure) into the current ui with
caller-supplied data; `compute(spec, &Env)` for pure use; `Env {data, data_rev, models, sweep, refs, pop_colors}`.

## 2. Files
| File | Content |
|---|---|
| `instruments/mod.rs` | `InstrumentsState`, `BottomTab`, `bottom_panel_ui`, `instrument_ui`, `InstrumentPanel`, `Env`, add menu, `sync_pins`, live binding |
| `instruments/spec.rs` | D-F11 serde types + `gating`, labels, `default_for(kind, pop)` |
| `instruments/data.rs` | `InstrumentData`, `PopModel`, `SweepData`, `from_live`, `from_run_result` (julia) |
| `instruments/figure.rs` | `Figure` and parts, `SeriesColor`, `LineStyle`, `Marker`, `Heatmap`, viridis, palette |
| `instruments/compute.rs` | per-kind computation, spike/trace/heatmap helpers |
| `instruments/phase.rs` | phase plane, hybrid RK4, nullcline refinement, auto range, gating curves, bifurcation |
| `instruments/sweep.rs` | `SweepRequest`, backends, `SweepJob`, `sweep_data_from_result`, LIF closed form |
| `instruments/overlay.rs` | repo-root lookup, CSV cache, overlay → line series |
| `instruments/shots.rs` | headless instrument scenes (feature `mock`), PNG output, tests |
| `plots.rs` | `paint_figure`, `FigureLayout`, heatmap texture cache, y-axis helper (Scope unchanged) |

## 3. Acceptance mapping (tests in `instruments/*::tests` and `instruments/shots.rs`)
| Acceptance (book-gap §5) | Test |
|---|---|
| FHN I = −0.4 shows the cycle; nullclines match x2 = x1³/3 − x1 − I to 1e-9 at sample points | `phase::tests::fhn_cycle_and_nullclines` (catalog `book.fhn`): trajectory amplitude in x1 > 2 after transient; every refined x-nullcline vertex inside the box satisfies the closed form to 1e-9; y-nullcline x2 = (a − x1)/b likewise |
| Readout prints "unstable spiral (τ = 0.268, Δ = 0.857)" | same test, `figure.readout` contains the string; I = 0 gives "stable spiral" |
| Fig. 5.16 heatmap from 400 compartment probes in a headless screenshot | `shots::tests::space_time_400` (synthetic colliding APs, 400 neurons) + scene `instr_space_time` |
| f-I panel reproduces the closed-form LIF curve | `sweep::tests::ref_fi_matches_closed_form` (RefEngine, `bionet.lif`, 200–1000 pA, measured ISI within 1.5 dt of the closed form) |
| CSV overlay aligns with the trace to the pixel at default zoom | `plots::tests::overlay_aligns` (same samples as data series and CSV overlay → identical screen points, < 0.5 px) |
| 60 fps with 4 plots | `shots::tests::four_plots_frame_time` (4 instruments on screen, cached; asserted < 16.7 ms per frame in release, printed in debug; run once in release on dn1) |
| Van der Pol J(0) eigenvalues and "unstable node" (7.10) | `phase::tests::vanderpol_origin` |
| Hopf scan (7.12) | `phase::tests::fhn_hopf_scan`: a Hopf line within 0.01 of −0.3465 |
| Izhikevich hybrid (7.14) | `phase::tests::izhikevich_hybrid`: resets present at i_e = 70; 2 fixed points (stable node + saddle) at i_e = 0 |
| Gating curves (4.7) | `phase::tests::hh_gating_at_rest`: m∞ 0.0529, h∞ 0.596, n∞ 0.318 at −65 mV (± 0.001) |
| ISI/CV, PSTH, population rate (1.3, 3.32) | `compute::tests::isi_hist_cv`, `psth_rate` |
| Difference trace (2.12) | `compute::tests::difference_abs` |
| Weight views (3.25) | `compute::tests::weights_trace_and_hist` (synthetic `proj.w` traces) |
| D-F11 JSON compatibility | `spec::tests::lessonfmt_fixture_shapes` (the instrument objects of L-lessonfmt's `book_ext.json`, copied inline) |
| Colour-blind safety | `figure::tests::palette_cvd` (min pairwise ΔE76 of the first 4 series colours ≥ 15 under all four visions; dash patterns for k ≥ 3), `viridis_monotone` |
| Host sweep mapping | `sweep::tests::sweep_result_mapping` (hand-built `SweepResult`, feature julia) |
| Existing app tests stay green | `panel_sizes_stable`, `idle_requests_no_repaint`, glyph coverage, `all_scenes*`, `theme_pixels_present` unchanged |

Screenshots: `shots::tests::instrument_scenes` renders every scene in Dark and Light to
`$TMPDIR/bionet-instrument-shots/{dark,light}/<scene>.png` (expected texts checked, non-blank); scenes:
`instr_phase_fhn`, `instr_phase_izh`, `instr_bifurcation`, `instr_fi`, `instr_isi`, `instr_rate`, `instr_space_time`,
`instr_profile`, `instr_weights`, `instr_difference`, `instr_gating`, `instr_overlay`, plus `instr_app` (the whole app
with the bottom panel on a phase-plane tab).

## 4. Sizing and repaint rules
- Bottom panel: `let area = ui.available_rect_before_wrap()` once; tab strip 26 px; content rect = the rest; every
  child gets an exact rect (`new_child(max_rect)`); finish with `ui.allocate_rect(area, Sense::hover())`. No size is
  derived from `available_*` ± a constant. Instrument toolbar 28 px, figure card = remaining rect.
- Repaint: nothing animates; a running `SweepJob` asks `request_repaint_after(100 ms)`; live figures update when the
  app repaints anyway (running).

## 5. Registration edits outside owned files
- `lib.rs`: `pub mod instruments;`
- `app.rs`: field `pub instruments: crate::instruments::InstrumentsState` + default; the bottom panel closure calls
  `crate::instruments::bottom_panel_ui(ui, &mut cx, &mut self.instruments, &live)` instead of `plots_ui`;
  before `sync_probes()`: `crate::instruments::sync_pins(&mut self.instruments, &self.model, &mut self.probes, locked)`.
- `Cargo.toml` (bionet-app): `bionet-analysis = { path = "../bionet-analysis" }`.

## 6. Out of scope / deviations (recorded in NEEDS)
- Doc-level instrument kinds (`bionet-doc` D15 enum) are not edited: the scoped grant was not part of this lane's
  ownership; documents keep `spike_raster`/`state_probe`; app instruments are session-only (NEEDS LI1).
- Live projection-weight probes: the live engines do not answer D2 probes yet (L-plasticity); weight views work on run
  and lesson data (NEEDS LI2).
- Optional items 4.8 (equation-flow graph), Hines matrix view and 7.13 trapping region: not built.
- Space-time x axis is the neuron (compartment) index; distances need the cable geometry (NEEDS LI4).

## 7. Implementation record (2026-11-13)
- Delivered as planned: `instruments/{mod,spec,data,figure,compute,phase,sweep,overlay,shots}.rs`, `plots::paint_figure`
  (+ `figure_layout`, `screen_polyline`, `HeatTex`), registration in `app.rs` (field, default, bottom-panel call, pin
  sync), `lib.rs` (`pub mod instruments`), `Cargo.toml` (`bionet-analysis`).
- Deviations:
  1. Fixed points use `instruments::phase::find_fixed_points` (Newton on a 12 x 12 grid, roots outside the seed box
     kept) instead of `Plane::fixed_points`/`scan_fixed_points`, which drop roots outside the box (Izhikevich at rest
     lost its saddle; the FHN scan lost the branch for I < -0.8). NEEDS LI7.
  2. Reference overlays are drawn under the simulated curves (on top they hid an exactly matching trajectory).
  3. Screenshots are written by the test `instruments::shots::tests::instrument_scenes` (to `$BIONET_SHOTS_DIR`, default
     `$TMPDIR/bionet-instrument-shots`), not through `bionet-app --shots` (`main.rs`/`shot.rs` untouched).
  4. Readout box shows at most as many lines as fit in 45 % of the plot height.
